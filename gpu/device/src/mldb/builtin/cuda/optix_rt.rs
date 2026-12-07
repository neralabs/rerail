//! Dynamically-loaded NVIDIA OptiX 9 (ABI 105) runtime for `<ukl/rt.h>` kernels on CUDA.
//!
//! Zero build-time OptiX SDK dependency: opens `libnvoptix.so.1` (Linux) / `nvoptix.dll` (Windows) at run time,
//! queries the 52-entry ABI 105 function table (`optixQueryFunctionTable`), builds opaque-triangle GASes on the
//! CUDA device, compiles NVRTC PTX into an OptiX pipeline using inline Hit-Object traversal (`optixTraverse` +
//! `optixHitObjectGetPrimitiveIndex`), and launches via `optixLaunch` timed with CUDA events.

#![allow(non_camel_case_types, non_snake_case, dead_code)]

use std::ffi::{c_char, c_int, c_uint, c_void, CStr, CString};
use std::sync::{Arc, OnceLock};

use crate::compute_kernel_cuda::{alloc_private, transfer_to_device_immutable, CudaBuffer, CudaDevice};

type OptixResult = c_int;
type OptixDeviceContext = *mut c_void;
type OptixModule = *mut c_void;
type OptixProgramGroup = *mut c_void;
type OptixPipeline = *mut c_void;
type OptixTraversableHandle = u64;
type CUcontext = *mut c_void;
type CUstream = *mut c_void;
type CUdeviceptr = u64;

const OPTIX_ABI_VERSION: c_int = 105;
const OPTIX_SBT_RECORD_HEADER_SIZE: usize = 32;
const OPTIX_BUILD_INPUT_TYPE_TRIANGLES: u32 = 0x2141;
const OPTIX_VERTEX_FORMAT_FLOAT3: u32 = 0x2121;
const OPTIX_INDICES_FORMAT_UNSIGNED_INT3: u32 = 0x2103;
const OPTIX_GEOMETRY_FLAG_DISABLE_ANYHIT: u32 = 1;
const OPTIX_BUILD_FLAG_ALLOW_COMPACTION: u32 = 1 << 1;
const OPTIX_BUILD_FLAG_PREFER_FAST_TRACE: u32 = 1 << 2;
const OPTIX_BUILD_OPERATION_BUILD: u32 = 0x2161;
const OPTIX_PROPERTY_TYPE_COMPACTED_SIZE: u32 = 0x2181;
const OPTIX_COMPILE_OPTIMIZATION_LEVEL_3: u32 = 0x2343;
const OPTIX_COMPILE_DEBUG_LEVEL_NONE: u32 = 0x2350;
const OPTIX_TRAVERSABLE_GRAPH_FLAG_ALLOW_SINGLE_GAS: u32 = 1 << 0;
const OPTIX_PRIMITIVE_TYPE_FLAGS_TRIANGLE: u32 = 1 << 31;
const OPTIX_PROGRAM_GROUP_KIND_RAYGEN: u32 = 0x2421;
const OPTIX_PROGRAM_GROUP_KIND_MISS: u32 = 0x2422;
const OPTIX_PROGRAM_GROUP_KIND_HITGROUP: u32 = 0x2424;

#[repr(C)]
struct OptixDeviceContextOptions {
    log_cb: *const c_void,
    log_data: *mut c_void,
    log_level: c_int,
    validation_mode: u32,
}

#[repr(C)]
struct OptixModuleCompileOptions {
    max_register_count: c_int,
    opt_level: u32,
    debug_level: u32,
    bound_values: *const c_void,
    num_bound_values: c_uint,
    num_payload_types: c_uint,
    payload_types: *const c_void,
}

#[repr(C)]
struct OptixPipelineCompileOptions {
    uses_motion_blur: c_int,
    traversable_graph_flags: c_uint,
    num_payload_values: c_int,
    num_attribute_values: c_int,
    exception_flags: c_uint,
    pipeline_launch_params_variable_name: *const c_char,
    uses_primitive_type_flags: c_uint,
    allow_opacity_micromaps: c_int,
    allow_clustered_geometry: c_int,
}

#[repr(C)]
struct OptixPipelineLinkOptions {
    max_trace_depth: c_uint,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct OptixProgramGroupSingleModule {
    module: OptixModule,
    entry_function_name: *const c_char,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct OptixProgramGroupHitgroup {
    module_ch: OptixModule,
    entry_ch: *const c_char,
    module_ah: OptixModule,
    entry_ah: *const c_char,
    module_is: OptixModule,
    entry_is: *const c_char,
}

#[repr(C)]
union OptixProgramGroupPayload {
    raygen: OptixProgramGroupSingleModule,
    miss: OptixProgramGroupSingleModule,
    hitgroup: OptixProgramGroupHitgroup,
}

#[repr(C)]
struct OptixProgramGroupDesc {
    kind: u32,
    flags: c_uint,
    payload: OptixProgramGroupPayload,
}

#[repr(C)]
struct OptixProgramGroupOptions {
    payload_type: *const c_void,
}

#[repr(C)]
struct OptixShaderBindingTable {
    raygen_record: CUdeviceptr,
    exception_record: CUdeviceptr,
    miss_record_base: CUdeviceptr,
    miss_record_stride: c_uint,
    miss_record_count: c_uint,
    hitgroup_record_base: CUdeviceptr,
    hitgroup_record_stride: c_uint,
    hitgroup_record_count: c_uint,
    callables_record_base: CUdeviceptr,
    callables_record_stride: c_uint,
    callables_record_count: c_uint,
}

#[repr(C)]
struct OptixMotionOptions {
    num_keys: u16,
    flags: u16,
    time_begin: f32,
    time_end: f32,
}

#[repr(C)]
struct OptixAccelBuildOptions {
    build_flags: c_uint,
    operation: u32,
    motion_options: OptixMotionOptions,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct OptixBuildInputTriangleArray {
    vertex_buffers: *const CUdeviceptr,
    num_vertices: c_uint,
    vertex_format: u32,
    vertex_stride_in_bytes: c_uint,
    index_buffer: CUdeviceptr,
    num_index_triplets: c_uint,
    index_format: u32,
    index_stride_in_bytes: c_uint,
    pre_transform: CUdeviceptr,
    flags: *const c_uint,
    num_sbt_records: c_uint,
    sbt_index_offset_buffer: CUdeviceptr,
    sbt_index_offset_size_in_bytes: c_uint,
    sbt_index_offset_stride_in_bytes: c_uint,
    primitive_index_offset: c_uint,
    transform_format: u32,
    _rest: [u8; 880],
}

#[repr(C)]
union OptixBuildInputUnion {
    triangle_array: OptixBuildInputTriangleArray,
    pad: [u8; 1024],
}

#[repr(C)]
struct OptixBuildInput {
    kind: u32,
    _pad: u32,
    u: OptixBuildInputUnion,
}

#[repr(C)]
#[derive(Default)]
struct OptixAccelBufferSizes {
    output_size_in_bytes: usize,
    temp_size_in_bytes: usize,
    temp_update_size_in_bytes: usize,
}

#[repr(C)]
struct OptixAccelEmitDesc {
    result: CUdeviceptr,
    kind: u32,
    _pad: u32,
}

/// Exact 52-slot OptiX 9 (ABI 105) function table.
#[repr(C)]
struct OptixFnTable105 {
    fns: [*const c_void; 52],
}

struct OptixApi {
    _lib: crate::os::Lib,
    tbl: OptixFnTable105,
}

// SAFETY: loaded function pointers are immutable and thread-safe.
unsafe impl Send for OptixApi {}
unsafe impl Sync for OptixApi {}

#[allow(clippy::too_many_arguments)]
impl OptixApi {
    fn open() -> Result<Self, String> {
        let names: &[String] = if cfg!(windows) {
            &["nvoptix.dll".to_owned()]
        } else {
            &["libnvoptix.so.1".to_owned(), "libnvoptix.so".to_owned()]
        };
        let lib = crate::os::Lib::open(names, crate::os::Scope::Local)
            .ok_or_else(|| "libnvoptix.so.1 not found".to_owned())?;
        let sym = lib.sym("optixQueryFunctionTable");
        if sym.is_null() {
            return Err("optixQueryFunctionTable symbol missing".into());
        }
        let query: unsafe extern "C" fn(c_int, c_uint, *mut c_void, *mut *const c_void, *mut c_void, usize) -> OptixResult =
            unsafe { std::mem::transmute(sym) };
        let mut tbl = OptixFnTable105 { fns: [std::ptr::null(); 52] };
        let r = unsafe {
            query(
                OPTIX_ABI_VERSION,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                (&mut tbl as *mut OptixFnTable105).cast(),
                std::mem::size_of::<OptixFnTable105>(),
            )
        };
        if r != 0 {
            return Err(format!("optixQueryFunctionTable(ABI {OPTIX_ABI_VERSION}) failed with error {r}"));
        }
        Ok(OptixApi { _lib: lib, tbl })
    }

    fn err_name(&self, code: OptixResult) -> String {
        let f: unsafe extern "C" fn(OptixResult) -> *const c_char = unsafe { std::mem::transmute(self.tbl.fns[0]) };
        let p = unsafe { f(code) };
        if p.is_null() {
            format!("OptixResult({code})")
        } else {
            unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
        }
    }

    fn ck(&self, code: OptixResult, what: &str) -> Result<(), String> {
        if code == 0 {
            Ok(())
        } else {
            Err(format!("{what}: {} ({code})", self.err_name(code)))
        }
    }

    unsafe fn device_context_create(&self, cu_ctx: CUcontext, opts: *const OptixDeviceContextOptions, out: *mut OptixDeviceContext) -> OptixResult {
        unsafe {
            let f: unsafe extern "C" fn(CUcontext, *const OptixDeviceContextOptions, *mut OptixDeviceContext) -> OptixResult = std::mem::transmute(self.tbl.fns[2]);
            f(cu_ctx, opts, out)
        }
    }

    unsafe fn module_create(
        &self,
        ctx: OptixDeviceContext,
        m_opts: *const OptixModuleCompileOptions,
        p_opts: *const OptixPipelineCompileOptions,
        input: *const c_char,
        input_size: usize,
        log: *mut c_char,
        log_size: *mut usize,
        out: *mut OptixModule,
    ) -> OptixResult {
        unsafe {
            let f: unsafe extern "C" fn(OptixDeviceContext, *const OptixModuleCompileOptions, *const OptixPipelineCompileOptions, *const c_char, usize, *mut c_char, *mut usize, *mut OptixModule) -> OptixResult =
                std::mem::transmute(self.tbl.fns[12]);
            f(ctx, m_opts, p_opts, input, input_size, log, log_size, out)
        }
    }

    unsafe fn module_destroy(&self, m: OptixModule) -> OptixResult {
        unsafe {
            let f: unsafe extern "C" fn(OptixModule) -> OptixResult = std::mem::transmute(self.tbl.fns[15]);
            f(m)
        }
    }

    unsafe fn program_group_create(
        &self,
        ctx: OptixDeviceContext,
        descs: *const OptixProgramGroupDesc,
        n: c_uint,
        opts: *const OptixProgramGroupOptions,
        log: *mut c_char,
        log_size: *mut usize,
        out: *mut OptixProgramGroup,
    ) -> OptixResult {
        unsafe {
            let f: unsafe extern "C" fn(OptixDeviceContext, *const OptixProgramGroupDesc, c_uint, *const OptixProgramGroupOptions, *mut c_char, *mut usize, *mut OptixProgramGroup) -> OptixResult =
                std::mem::transmute(self.tbl.fns[18]);
            f(ctx, descs, n, opts, log, log_size, out)
        }
    }

    unsafe fn program_group_destroy(&self, pg: OptixProgramGroup) -> OptixResult {
        unsafe {
            let f: unsafe extern "C" fn(OptixProgramGroup) -> OptixResult = std::mem::transmute(self.tbl.fns[19]);
            f(pg)
        }
    }

    unsafe fn pipeline_create(
        &self,
        ctx: OptixDeviceContext,
        c_opts: *const OptixPipelineCompileOptions,
        l_opts: *const OptixPipelineLinkOptions,
        pgs: *const OptixProgramGroup,
        n_pgs: c_uint,
        log: *mut c_char,
        log_size: *mut usize,
        out: *mut OptixPipeline,
    ) -> OptixResult {
        unsafe {
            let f: unsafe extern "C" fn(OptixDeviceContext, *const OptixPipelineCompileOptions, *const OptixPipelineLinkOptions, *const OptixProgramGroup, c_uint, *mut c_char, *mut usize, *mut OptixPipeline) -> OptixResult =
                std::mem::transmute(self.tbl.fns[21]);
            f(ctx, c_opts, l_opts, pgs, n_pgs, log, log_size, out)
        }
    }

    unsafe fn pipeline_destroy(&self, p: OptixPipeline) -> OptixResult {
        unsafe {
            let f: unsafe extern "C" fn(OptixPipeline) -> OptixResult = std::mem::transmute(self.tbl.fns[22]);
            f(p)
        }
    }

    unsafe fn pipeline_set_stack_size(&self, p: OptixPipeline, d_t: c_uint, d_s: c_uint, cont: c_uint, depth: c_uint) -> OptixResult {
        unsafe {
            let f: unsafe extern "C" fn(OptixPipeline, c_uint, c_uint, c_uint, c_uint) -> OptixResult = std::mem::transmute(self.tbl.fns[23]);
            f(p, d_t, d_s, cont, depth)
        }
    }

    unsafe fn accel_compute_memory_usage(
        &self,
        ctx: OptixDeviceContext,
        opts: *const OptixAccelBuildOptions,
        inputs: *const OptixBuildInput,
        n_inputs: c_uint,
        out: *mut OptixAccelBufferSizes,
    ) -> OptixResult {
        unsafe {
            let f: unsafe extern "C" fn(OptixDeviceContext, *const OptixAccelBuildOptions, *const OptixBuildInput, c_uint, *mut OptixAccelBufferSizes) -> OptixResult =
                std::mem::transmute(self.tbl.fns[24]);
            f(ctx, opts, inputs, n_inputs, out)
        }
    }

    unsafe fn accel_build(
        &self,
        ctx: OptixDeviceContext,
        stream: CUstream,
        opts: *const OptixAccelBuildOptions,
        inputs: *const OptixBuildInput,
        n_inputs: c_uint,
        temp: CUdeviceptr,
        temp_bytes: usize,
        output: CUdeviceptr,
        output_bytes: usize,
        handle: *mut OptixTraversableHandle,
        emitted: *const OptixAccelEmitDesc,
        n_emitted: c_uint,
    ) -> OptixResult {
        unsafe {
            let f: unsafe extern "C" fn(OptixDeviceContext, CUstream, *const OptixAccelBuildOptions, *const OptixBuildInput, c_uint, CUdeviceptr, usize, CUdeviceptr, usize, *mut OptixTraversableHandle, *const OptixAccelEmitDesc, c_uint) -> OptixResult =
                std::mem::transmute(self.tbl.fns[25]);
            f(ctx, stream, opts, inputs, n_inputs, temp, temp_bytes, output, output_bytes, handle, emitted, n_emitted)
        }
    }

    unsafe fn accel_compact(
        &self,
        ctx: OptixDeviceContext,
        stream: CUstream,
        input_handle: OptixTraversableHandle,
        output: CUdeviceptr,
        output_bytes: usize,
        out_handle: *mut OptixTraversableHandle,
    ) -> OptixResult {
        unsafe {
            let f: unsafe extern "C" fn(OptixDeviceContext, CUstream, OptixTraversableHandle, CUdeviceptr, usize, *mut OptixTraversableHandle) -> OptixResult =
                std::mem::transmute(self.tbl.fns[29]);
            f(ctx, stream, input_handle, output, output_bytes, out_handle)
        }
    }

    unsafe fn sbt_record_pack_header(&self, pg: OptixProgramGroup, sbt_header: *mut c_void) -> OptixResult {
        unsafe {
            let f: unsafe extern "C" fn(OptixProgramGroup, *mut c_void) -> OptixResult = std::mem::transmute(self.tbl.fns[40]);
            f(pg, sbt_header)
        }
    }

    unsafe fn launch(
        &self,
        p: OptixPipeline,
        stream: CUstream,
        params: CUdeviceptr,
        params_size: usize,
        sbt: *const OptixShaderBindingTable,
        w: c_uint,
        h: c_uint,
        d: c_uint,
    ) -> OptixResult {
        unsafe {
            let f: unsafe extern "C" fn(OptixPipeline, CUstream, CUdeviceptr, usize, *const OptixShaderBindingTable, c_uint, c_uint, c_uint) -> OptixResult =
                std::mem::transmute(self.tbl.fns[41]);
            f(p, stream, params, params_size, sbt, w, h, d)
        }
    }
}

struct OptixState {
    api: OptixApi,
    ctx: OptixDeviceContext,
}

unsafe impl Send for OptixState {}
unsafe impl Sync for OptixState {}

static OPTIX: OnceLock<Result<OptixState, String>> = OnceLock::new();

fn state(device: &CudaDevice) -> Result<&'static OptixState, String> {
    if device.vendor != crate::compute_kernel_cuda::Vendor::Cuda {
        return Err("OptiX requires an NVIDIA CUDA device".into());
    }
    OPTIX
        .get_or_init(|| {
            let api = OptixApi::open()?;
            let cu_ctx = device.raw_ctx();
            let opts = OptixDeviceContextOptions {
                log_cb: std::ptr::null(),
                log_data: std::ptr::null_mut(),
                log_level: 0,
                validation_mode: 0,
            };
            let mut ctx = std::ptr::null_mut();
            api.ck(unsafe { api.device_context_create(cu_ctx, &opts, &mut ctx) }, "optixDeviceContextCreate")?;
            Ok(OptixState { api, ctx })
        })
        .as_ref()
        .map_err(Clone::clone)
}

/// Whether NVIDIA OptiX 9 (ABI 105) is available on `device`.
pub fn supported(device: &CudaDevice) -> bool {
    state(device).is_ok()
}

/// A built OptiX Geometry Acceleration Structure (GAS) resident on the CUDA device.
pub struct OptixAccel {
    pub handle: OptixTraversableHandle,
    pub size_bytes: u64,
    _storage: CudaBuffer,
}

unsafe impl Send for OptixAccel {}
unsafe impl Sync for OptixAccel {}

impl OptixAccel {
    pub fn build_triangles(
        device: &CudaDevice,
        vertices: &[[f32; 3]],
        indices: Option<&[u32]>,
        compact: bool,
    ) -> Result<(Self, f64), String> {
        let st = state(device)?;
        let tri_count = match indices {
            Some(idx) => idx.len() / 3,
            None => vertices.len() / 3,
        };
        if tri_count == 0 {
            return Err("cannot build an OptiX GAS with 0 triangles".into());
        }
        // Upload vertices and indices to private device memory (required for optimal GAS build).
        let v_host = transfer_to_device_immutable(device, vertices);
        let v_dev = alloc_private(device, std::mem::size_of_val(vertices) as u64);
        device.copy_buffer_sync(&v_host, &v_dev, std::mem::size_of_val(vertices))?;
        let v_ptr = v_dev.device_address();

        let i_dev = match indices {
            Some(idx) => {
                let ih = transfer_to_device_immutable(device, idx);
                let id = alloc_private(device, std::mem::size_of_val(idx) as u64);
                device.copy_buffer_sync(&ih, &id, std::mem::size_of_val(idx))?;
                Some(id)
            }
            None => None,
        };

        let tri_flags: u32 = OPTIX_GEOMETRY_FLAG_DISABLE_ANYHIT;
        let mut input: OptixBuildInput = unsafe { std::mem::zeroed() };
        input.kind = OPTIX_BUILD_INPUT_TYPE_TRIANGLES;
        input.u.triangle_array = OptixBuildInputTriangleArray {
            vertex_buffers: &v_ptr,
            num_vertices: vertices.len() as u32,
            vertex_format: OPTIX_VERTEX_FORMAT_FLOAT3,
            vertex_stride_in_bytes: 12,
            index_buffer: i_dev.as_ref().map_or(0, |b| b.device_address()),
            num_index_triplets: if i_dev.is_some() { tri_count as u32 } else { 0 },
            index_format: if i_dev.is_some() { OPTIX_INDICES_FORMAT_UNSIGNED_INT3 } else { 0 },
            index_stride_in_bytes: if i_dev.is_some() { 12 } else { 0 },
            pre_transform: 0,
            flags: &tri_flags,
            num_sbt_records: 1,
            sbt_index_offset_buffer: 0,
            sbt_index_offset_size_in_bytes: 0,
            sbt_index_offset_stride_in_bytes: 0,
            primitive_index_offset: 0,
            transform_format: 0,
            _rest: [0u8; 880],
        };

        let opts = OptixAccelBuildOptions {
            build_flags: OPTIX_BUILD_FLAG_PREFER_FAST_TRACE | if compact { OPTIX_BUILD_FLAG_ALLOW_COMPACTION } else { 0 },
            operation: OPTIX_BUILD_OPERATION_BUILD,
            motion_options: OptixMotionOptions { num_keys: 0, flags: 0, time_begin: 0.0, time_end: 0.0 },
        };

        let mut sizes = OptixAccelBufferSizes::default();
        st.api.ck(
            unsafe { st.api.accel_compute_memory_usage(st.ctx, &opts, &input, 1, &mut sizes) },
            "optixAccelComputeMemoryUsage",
        )?;

        let temp = alloc_private(device, sizes.temp_size_in_bytes.max(128) as u64);
        let out = alloc_private(device, sizes.output_size_in_bytes.max(128) as u64);
        let size_buf = compact.then(|| alloc_private(device, 16));
        let emit = size_buf.as_ref().map(|b| OptixAccelEmitDesc {
            result: b.device_address(),
            kind: OPTIX_PROPERTY_TYPE_COMPACTED_SIZE,
            _pad: 0,
        });
        let mut handle: OptixTraversableHandle = 0;

        let mut build_s = device.timed_stream_op(|stream| {
            st.api.ck(
                unsafe {
                    st.api.accel_build(
                        st.ctx,
                        stream,
                        &opts,
                        &input,
                        1,
                        temp.device_address(),
                        sizes.temp_size_in_bytes,
                        out.device_address(),
                        sizes.output_size_in_bytes,
                        &mut handle,
                        emit.as_ref().map_or(std::ptr::null(), |e| e as *const _),
                        u32::from(emit.is_some()),
                    )
                },
                "optixAccelBuild",
            )
        })?;
        drop(temp);
        drop(v_dev);
        drop(i_dev);

        if let Some(sb) = size_buf {
            let mut raw = [0u8; 8];
            crate::compute_kernel_cuda::copy_to_host_sync(device, &sb, 0, &mut raw)?;
            let compact_bytes = u64::from_le_bytes(raw) as usize;
            if compact_bytes > 0 && compact_bytes < sizes.output_size_in_bytes {
                let compact_out = alloc_private(device, compact_bytes.max(128) as u64);
                let mut compact_handle: OptixTraversableHandle = 0;
                let cs = device.timed_stream_op(|stream| {
                    st.api.ck(
                        unsafe {
                            st.api.accel_compact(
                                st.ctx,
                                stream,
                                handle,
                                compact_out.device_address(),
                                compact_bytes,
                                &mut compact_handle,
                            )
                        },
                        "optixAccelCompact",
                    )
                })?;
                build_s += cs;
                return Ok((OptixAccel { handle: compact_handle, size_bytes: compact_bytes as u64, _storage: compact_out }, build_s));
            }
        }
        Ok((OptixAccel { handle, size_bytes: sizes.output_size_in_bytes as u64, _storage: out }, build_s))
    }
}

/// A compiled OptiX raygen pipeline (with minimal empty miss/hitgroup SBT records for inline Hit-Object traversal).
pub struct OptixPipelineHandle {
    device: CudaDevice,
    module: OptixModule,
    pg_raygen: OptixProgramGroup,
    pg_miss: OptixProgramGroup,
    pg_hitgroup: OptixProgramGroup,
    pipeline: OptixPipeline,
    _sbt_buf: CudaBuffer,
    sbt: OptixShaderBindingTable,
    stream: CUstream,
    params_buf: std::sync::Mutex<Option<(CudaBuffer, CudaBuffer, usize)>>,
}

unsafe impl Send for OptixPipelineHandle {}
unsafe impl Sync for OptixPipelineHandle {}

impl OptixPipelineHandle {
    /// Compiles NVRTC PTX into an OptiX pipeline with `__raygen__<entry>` and launch-params constant `<params_var>`.
    pub fn compile_from_source(device: &CudaDevice, preprocessed_cuda: &str, name: &str, raygen_entry: &str, params_var: &str) -> Result<Arc<Self>, String> {
        let st = state(device)?;
        let ptx = device.compile_optix_ptx(preprocessed_cuda, name)?;
        let params_c = CString::new(params_var).map_err(|e| e.to_string())?;
        let raygen_c = CString::new(raygen_entry).map_err(|e| e.to_string())?;

        let m_opts = OptixModuleCompileOptions {
            max_register_count: 0,
            opt_level: OPTIX_COMPILE_OPTIMIZATION_LEVEL_3,
            debug_level: OPTIX_COMPILE_DEBUG_LEVEL_NONE,
            bound_values: std::ptr::null(),
            num_bound_values: 0,
            num_payload_types: 0,
            payload_types: std::ptr::null(),
        };
        let p_opts = OptixPipelineCompileOptions {
            uses_motion_blur: 0,
            traversable_graph_flags: OPTIX_TRAVERSABLE_GRAPH_FLAG_ALLOW_SINGLE_GAS,
            num_payload_values: 0,
            num_attribute_values: 2,
            exception_flags: 0,
            pipeline_launch_params_variable_name: params_c.as_ptr(),
            uses_primitive_type_flags: OPTIX_PRIMITIVE_TYPE_FLAGS_TRIANGLE,
            allow_opacity_micromaps: 0,
            allow_clustered_geometry: 0,
        };

        let mut log = vec![0u8; 8192];
        let mut log_len = log.len();
        let mut module = std::ptr::null_mut();
        let r = unsafe {
            st.api.module_create(
                st.ctx,
                &m_opts,
                &p_opts,
                ptx.as_ptr().cast(),
                ptx.len(),
                log.as_mut_ptr().cast(),
                &mut log_len,
                &mut module,
            )
        };
        if r != 0 {
            let msg = String::from_utf8_lossy(&log[..log_len.min(log.len())]);
            let snip: String = ptx.lines().filter(|l| l.contains("hitobject") || l.contains(".target") || l.contains(".version")).take(10).collect::<Vec<_>>().join("\n");
            return Err(format!("optixModuleCreate failed ({}): {msg}\nPTX:\n{snip}", st.api.err_name(r)));
        }

        let pg_opts = OptixProgramGroupOptions { payload_type: std::ptr::null() };
        let descs = [
            OptixProgramGroupDesc {
                kind: OPTIX_PROGRAM_GROUP_KIND_RAYGEN,
                flags: 0,
                payload: OptixProgramGroupPayload {
                    raygen: OptixProgramGroupSingleModule { module, entry_function_name: raygen_c.as_ptr() },
                },
            },
            OptixProgramGroupDesc {
                kind: OPTIX_PROGRAM_GROUP_KIND_MISS,
                flags: 0,
                payload: OptixProgramGroupPayload {
                    miss: OptixProgramGroupSingleModule { module: std::ptr::null_mut(), entry_function_name: std::ptr::null() },
                },
            },
            OptixProgramGroupDesc {
                kind: OPTIX_PROGRAM_GROUP_KIND_HITGROUP,
                flags: 0,
                payload: OptixProgramGroupPayload {
                    hitgroup: OptixProgramGroupHitgroup {
                        module_ch: std::ptr::null_mut(),
                        entry_ch: std::ptr::null(),
                        module_ah: std::ptr::null_mut(),
                        entry_ah: std::ptr::null(),
                        module_is: std::ptr::null_mut(),
                        entry_is: std::ptr::null(),
                    },
                },
            },
        ];
        let mut pgs = [std::ptr::null_mut(); 3];
        log_len = log.len();
        let r = unsafe {
            st.api.program_group_create(st.ctx, descs.as_ptr(), 3, &pg_opts, log.as_mut_ptr().cast(), &mut log_len, pgs.as_mut_ptr())
        };
        if r != 0 {
            let msg = String::from_utf8_lossy(&log[..log_len.min(log.len())]);
            return Err(format!("optixProgramGroupCreate failed ({}): {msg}", st.api.err_name(r)));
        }

        let l_opts = OptixPipelineLinkOptions { max_trace_depth: 1 };
        let mut pipeline = std::ptr::null_mut();
        log_len = log.len();
        let r = unsafe {
            st.api.pipeline_create(st.ctx, &p_opts, &l_opts, pgs.as_ptr(), 3, log.as_mut_ptr().cast(), &mut log_len, &mut pipeline)
        };
        if r != 0 {
            let msg = String::from_utf8_lossy(&log[..log_len.min(log.len())]);
            return Err(format!("optixPipelineCreate failed ({}): {msg}", st.api.err_name(r)));
        }

        // Pack 3 x 32-byte SBT headers into one 96-byte device buffer.
        let mut sbt_host = [0u8; OPTIX_SBT_RECORD_HEADER_SIZE * 3];
        st.api.ck(unsafe { st.api.sbt_record_pack_header(pgs[0], sbt_host.as_mut_ptr().cast()) }, "pack raygen SBT")?;
        st.api.ck(unsafe { st.api.sbt_record_pack_header(pgs[1], sbt_host.as_mut_ptr().add(32).cast()) }, "pack miss SBT")?;
        st.api.ck(unsafe { st.api.sbt_record_pack_header(pgs[2], sbt_host.as_mut_ptr().add(64).cast()) }, "pack hitgroup SBT")?;
        let sbt_h = transfer_to_device_immutable(device, &sbt_host);
        let sbt_dev = alloc_private(device, sbt_host.len() as u64);
        device.copy_buffer_sync(&sbt_h, &sbt_dev, sbt_host.len())?;
        let base = sbt_dev.device_address();
        let sbt = OptixShaderBindingTable {
            raygen_record: base,
            exception_record: 0,
            miss_record_base: base + 32,
            miss_record_stride: 32,
            miss_record_count: 1,
            hitgroup_record_base: base + 64,
            hitgroup_record_stride: 32,
            hitgroup_record_count: 1,
            callables_record_base: 0,
            callables_record_stride: 0,
            callables_record_count: 0,
        };

        let stream = device.create_nonblocking_stream()?;
        Ok(Arc::new(OptixPipelineHandle {
            device: *device,
            module,
            pg_raygen: pgs[0],
            pg_miss: pgs[1],
            pg_hitgroup: pgs[2],
            pipeline,
            _sbt_buf: sbt_dev,
            sbt,
            stream,
            params_buf: Default::default(),
        }))
    }

    /// Launches `width x height x depth` OptiX raygen threads with `params_bytes`, returning GPU seconds.
    pub fn launch_timed(&self, params_bytes: &[u8], width: u32, height: u32, depth: u32) -> Result<f64, String> {
        let ev = self.launch_async(params_bytes, width, height, depth)?;
        ev.wait_gpu_seconds()
    }

    /// Uploads `params_bytes` to device memory once so subsequent `launch_async_prepared` calls have zero copy/sync.
    pub fn prepare_params(&self, params_bytes: &[u8]) -> Result<usize, String> {
        let mut slot = self.params_buf.lock().map_err(|_| "optix params lock poisoned")?;
        let (phost, pdev) = match &*slot {
            Some((h, d, cap)) if *cap >= params_bytes.len() => (h.clone(), d.clone()),
            _ => {
                let cap = params_bytes.len().max(256);
                let h = crate::compute_kernel_cuda::alloc_uninitialized_array_sync::<u8>(&self.device, cap);
                let d = alloc_private(&self.device, cap as u64);
                *slot = Some((h.clone(), d.clone(), cap));
                (h, d)
            }
        };
        unsafe {
            std::ptr::copy_nonoverlapping(params_bytes.as_ptr(), phost.contents().cast::<u8>(), params_bytes.len());
        }
        self.device.copy_buffer_sync(&phost, &pdev, params_bytes.len())?;
        Ok(params_bytes.len())
    }

    /// Launches `width x height x depth` asynchronously using the already-prepared params buffer (no stream-0 sync).
    pub fn launch_async_prepared(&self, params_len: usize, width: u32, height: u32, depth: u32) -> Result<OptixLaunchEvent, String> {
        let st = state(&self.device)?;
        let slot = self.params_buf.lock().map_err(|_| "optix params lock poisoned")?;
        let (_, pdev, _) = slot.as_ref().ok_or("prepare_params not called")?;
        let params_addr = pdev.device_address();
        let (start, end) = self.device.begin_timed_stream_op(self.stream, |stream| {
            st.api.ck(
                unsafe { st.api.launch(self.pipeline, stream, params_addr, params_len, &self.sbt, width, height, depth) },
                "optixLaunch",
            )
        })?;
        Ok(OptixLaunchEvent { device: self.device, start, end })
    }

    /// Launches `width x height x depth` OptiX raygen threads asynchronously on this pipeline's non-blocking
    /// CUDA stream so it can execute concurrently with CUDA compute kernels on another stream.
    pub fn launch_async(&self, params_bytes: &[u8], width: u32, height: u32, depth: u32) -> Result<OptixLaunchEvent, String> {
        let n = self.prepare_params(params_bytes)?;
        self.launch_async_prepared(n, width, height, depth)
    }
}

/// Pending asynchronous OptiX launch on a non-blocking CUDA stream.
pub struct OptixLaunchEvent {
    device: CudaDevice,
    start: *mut c_void,
    end: *mut c_void,
}

impl OptixLaunchEvent {
    pub fn wait_gpu_seconds(self) -> Result<f64, String> {
        self.device.finish_timed_events(self.start, self.end)
    }
}

impl Drop for OptixPipelineHandle {
    fn drop(&mut self) {
        if let Ok(st) = state(&self.device) {
            unsafe {
                let _ = st.api.pipeline_destroy(self.pipeline);
                let _ = st.api.program_group_destroy(self.pg_hitgroup);
                let _ = st.api.program_group_destroy(self.pg_miss);
                let _ = st.api.program_group_destroy(self.pg_raygen);
                let _ = st.api.module_destroy(self.module);
            }
        }
    }
}

/// Packs a C-layout OptiX `__constant__` launch-parameter block inside the device layer so raw CUDA
/// device addresses never leave `rerail-device`.
#[derive(Default)]
pub struct OptixParamPack {
    bytes: Vec<u8>,
}

impl OptixParamPack {
    fn align(&mut self, a: usize) {
        let rem = self.bytes.len() % a;
        if rem != 0 {
            self.bytes.resize(self.bytes.len() + (a - rem), 0);
        }
    }

    pub fn push_accel(&mut self, accel: &crate::device::AccelerationStructure) -> Result<&mut Self, String> {
        let h = accel.optix_handle().ok_or("expected an OptiX acceleration structure")?;
        self.align(8);
        self.bytes.extend_from_slice(&h.to_le_bytes());
        Ok(self)
    }

    pub fn push_buffer(&mut self, buf: &crate::device::Buffer) -> Result<&mut Self, String> {
        let addr = buf.cuda_device_address().ok_or("expected a CUDA buffer")?;
        self.align(8);
        self.bytes.extend_from_slice(&addr.to_le_bytes());
        Ok(self)
    }

    pub fn push_u32(&mut self, v: u32) -> &mut Self {
        self.align(4);
        self.bytes.extend_from_slice(&v.to_le_bytes());
        self
    }

    pub fn finish(&mut self) -> &[u8] {
        self.align(8);
        &self.bytes
    }
}
