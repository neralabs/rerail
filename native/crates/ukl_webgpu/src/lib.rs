//! UglyKL kernels on WebGPU (decision 0765): a kernel's WGSL (`rerail_ukl_vec::wgsl::write`) checked by naga's
//! validator, and run by wgpu on the machine's device, its buffers read back for the CPU path's to be compared with.

use rerail_ukl_vec::wgsl::Shader;
use std::sync::OnceLock;

/// `text` parsed and validated as WGSL (naga's, every capability allowed): its first error, with its place.
pub fn validate(text: &str) -> Result<(), String> {
    let module = naga::front::wgsl::parse_str(text).map_err(|e| e.emit_to_string(text))?;
    naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
        .validate(&module)
        .map_err(|e| e.emit_to_string(text))?;
    Ok(())
}

/// The machine's device, once: the adapter's own limits asked for (more storage buffers than WebGPU's default 8,
/// where it has them).
pub struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub name: String,
    /// Its subgroups' sizes, where it has the feature (`None`: it has not).
    pub subgroups: Option<(u32, u32)>,
}

pub fn gpu() -> Result<&'static Gpu, String> {
    static GPU: OnceLock<Result<Gpu, String>> = OnceLock::new();
    GPU.get_or_init(|| {
        pollster::block_on(async {
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
            let adapter = instance
                .request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() })
                .await
                .map_err(|e| format!("no adapter: {e}"))?;
            let info = adapter.get_info();
            let has = adapter.features().contains(wgpu::Features::SUBGROUP);
            let required_features = if has { wgpu::Features::SUBGROUP } else { wgpu::Features::empty() };
            let name = info.name;
            let (device, queue) = adapter
                .request_device(&wgpu::DeviceDescriptor { label: Some("ukl"), required_features, required_limits: adapter.limits(), ..Default::default() })
                .await
                .map_err(|e| format!("no device: {e}"))?;
            // The device's subgroup size as a kernel sees it (an adapter of Metal's reports 4 to 64, its width
            // being a pipeline's): a probe's.
            let subgroups = if has { Some(probe(&device, &queue)?).map(|s| (s, s)) } else { None };
            Ok(Gpu { device, queue, name, subgroups })
        })
    })
    .as_ref()
    .map_err(Clone::clone)
}

/// A kernel of 64 invocations' subgroup size.
fn probe(d: &wgpu::Device, q: &wgpu::Queue) -> Result<u32, String> {
    let text = "@group(0) @binding(0) var<storage, read_write> out: array<u32>;\n@compute @workgroup_size(64)\nfn main(@builtin(subgroup_size) s: u32, @builtin(local_invocation_index) i: u32) { if (i == 0u) { out[0] = s; } }\n";
    let buf = d.create_buffer(&wgpu::BufferDescriptor { label: Some("probe"), size: 4, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
    let read = d.create_buffer(&wgpu::BufferDescriptor { label: Some("probe read"), size: 4, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    let module = d.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("probe"), source: wgpu::ShaderSource::Wgsl(text.into()) });
    let pipeline = d.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some("probe"), layout: None, module: &module, entry_point: Some("main"), compilation_options: Default::default(), cache: None });
    let group = d.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("probe"), layout: &pipeline.get_bind_group_layout(0), entries: &[wgpu::BindGroupEntry { binding: 0, resource: buf.as_entire_binding() }] });
    let mut enc = d.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("probe") });
    {
        let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("probe"), timestamp_writes: None });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    enc.copy_buffer_to_buffer(&buf, 0, &read, 0, 4);
    q.submit([enc.finish()]);
    read.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    d.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| format!("wgpu: {e}"))?;
    let v = read.slice(..).get_mapped_range().map_err(|e| format!("wgpu: {e:?}"))?;
    Ok(u32::from_le_bytes(v[..4].try_into().unwrap()))
}

/// `shader` run once over `grid` groups of `block` threads: `args` its arguments' words (`Shader::arguments`), and
/// `buffers` its pointer parameters' bytes in order, the ones it writes read back into them.
pub fn run(shader: &Shader, args: &[u32], buffers: &mut [Vec<u8>], grid: [u32; 3], block: [u32; 3]) -> Result<(), String> {
    if buffers.len() != shader.buffers.len() {
        return Err(format!("{} buffers, given {}", shader.buffers.len(), buffers.len()));
    }
    validate(&shader.text)?;
    let g = gpu()?;
    // UglyKL's SIMD group is 32 lanes: a subgroup of 32 invocations, on a device whose subgroups are that size.
    if shader.subgroups && g.subgroups != Some((32, 32)) {
        return Err(format!("{}: subgroups of {:?}, not 32", g.name, g.subgroups));
    }
    let d = &g.device;
    use wgpu::util::DeviceExt;
    let storage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST;
    let padded = |b: &[u8]| {
        let mut v = b.to_vec();
        v.resize(b.len().next_multiple_of(4).max(4), 0);
        v
    };
    let words: Vec<u8> = args.iter().flat_map(|w| w.to_le_bytes()).collect();
    let argb = d.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("args"), contents: &padded(&words), usage: storage });
    let bufs: Vec<wgpu::Buffer> = buffers
        .iter()
        .enumerate()
        .map(|(i, b)| d.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(&format!("b{i}")), contents: &padded(b), usage: storage }))
        .collect();
    let scope = d.push_error_scope(wgpu::ErrorFilter::Validation);
    let module = d.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("ukl"), source: wgpu::ShaderSource::Wgsl(shader.text.as_str().into()) });
    let constants = [("WX", f64::from(block[0])), ("WY", f64::from(block[1])), ("WZ", f64::from(block[2]))];
    let pipeline = d.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("ukl"),
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: wgpu::PipelineCompilationOptions { constants: &constants, ..Default::default() },
        cache: None,
    });
    let layout = pipeline.get_bind_group_layout(0);
    let mut entries = vec![wgpu::BindGroupEntry { binding: 0, resource: argb.as_entire_binding() }];
    for (i, b) in bufs.iter().enumerate() {
        entries.push(wgpu::BindGroupEntry { binding: i as u32 + 1, resource: b.as_entire_binding() });
    }
    let group = d.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("ukl"), layout: &layout, entries: &entries });
    if let Some(e) = pollster::block_on(scope.pop()) {
        return Err(format!("wgpu: {e}"));
    }
    let mut enc = d.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("ukl") });
    {
        let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("ukl"), timestamp_writes: None });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(grid[0], grid[1], grid[2]);
    }
    let reads: Vec<(usize, wgpu::Buffer)> = shader
        .buffers
        .iter()
        .enumerate()
        .filter(|(_, (_, ro))| !ro)
        .map(|(i, _)| {
            let size = bufs[i].size();
            let r = d.create_buffer(&wgpu::BufferDescriptor { label: Some("read"), size, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
            enc.copy_buffer_to_buffer(&bufs[i], 0, &r, 0, size);
            (i, r)
        })
        .collect();
    g.queue.submit([enc.finish()]);
    for (_, r) in &reads {
        r.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    }
    d.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| format!("wgpu: {e}"))?;
    for (i, r) in reads {
        let data = r.slice(..).get_mapped_range().map_err(|e| format!("wgpu: {e:?}"))?;
        let n = buffers[i].len();
        buffers[i].copy_from_slice(&data[..n]);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
