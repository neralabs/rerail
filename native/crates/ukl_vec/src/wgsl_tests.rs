//! The WGSL printer (`wgsl`): kernels written as WGSL, compared whole with the text they should be, and validated by
//! naga.

use crate::wgsl;

const EXPLORER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/explorer");

/// The kernel at `examples/explorer/NAME.uglykl` as WGSL, validated by naga.
fn written(name: &str) -> wgsl::Kernel {
    let path = format!("{EXPLORER}/{name}.uglykl");
    let text = std::fs::read_to_string(&path).expect("the kernel's source");
    let mut ks = wgsl::kernels(&wgsl::preprocess(32).file(path.as_str(), text), &path).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert_eq!(ks.len(), 1);
    let k = ks.remove(0);
    validate(&k.wgsl);
    k
}

fn validate(text: &str) {
    let module = naga::front::wgsl::parse_str(text).unwrap_or_else(|e| panic!("naga refused:\n{}\n{text}", e.emit_to_string(text)));
    naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
        .validate(&module)
        .unwrap_or_else(|e| panic!("naga's validation refused:\n{}\n{text}", e.emit_to_string(text)));
}

#[test]
fn count_kinds_as_wgsl() {
    assert_eq!(written("count_kinds").wgsl, r#"@group(0) @binding(0) var<storage, read> kinds: array<u32>;
@group(0) @binding(1) var<storage, read_write> hist: array<atomic<u32>>;
@group(0) @binding(2) var<uniform> n: u32;

override group_x: u32;

@compute @workgroup_size(group_x)
fn count_kinds(@builtin(global_invocation_id) global_id: vec3u) {
    let i = global_id.x;
    if (i < n) {
        atomicAdd(&hist[kinds[i]], 1u);
    }
}
"#);
}

#[test]
fn fill_as_wgsl() {
    assert_eq!(written("fill").wgsl, r#"struct FillArgs {
    n: u32,
    v: u32,
}

@group(0) @binding(0) var<uniform> args: FillArgs;
@group(0) @binding(1) var<storage, read_write> out: array<u32>;

override group_x: u32;

@compute @workgroup_size(group_x)
fn fill(@builtin(global_invocation_id) global_id: vec3u) {
    let i = global_id.x;
    if (i < args.n) {
        out[i] = args.v;
    }
}
"#);
}

#[test]
fn tg_histogram_as_wgsl() {
    assert_eq!(written("tg_histogram").wgsl, r#"@group(0) @binding(0) var<storage, read> keys: array<u32>;
@group(0) @binding(1) var<storage, read_write> hist: array<atomic<u32>>;

var<workgroup> bins: array<atomic<u32>, 64u>;

override group_x: u32;

@compute @workgroup_size(group_x)
fn tg_histogram(@builtin(global_invocation_id) global_id: vec3u, @builtin(local_invocation_id) local_id: vec3u) {
    let i = global_id.x;
    let lid = local_id.x;
    let lsz = group_x;
    for (var b = lid; b < 64u; b += lsz) {
        atomicStore(&bins[b], 0u);
    }
    workgroupBarrier();
    atomicAdd(&bins[keys[i] % 64u], 1u);
    workgroupBarrier();
    for (var b = lid; b < 64u; b += lsz) {
        if (atomicLoad(&bins[b]) != 0u) {
            atomicAdd(&hist[b], atomicLoad(&bins[b]));
        }
    }
}
"#);
}

#[test]
fn cold_as_wgsl() {
    assert_eq!(written("cold").wgsl, r#"@group(0) @binding(0) var<storage, read> in: array<u32>;
@group(0) @binding(1) var<storage, read_write> out: array<u32>;
@group(0) @binding(2) var<uniform> n: u32;

override group_x: u32;

fn slow_hash(v_in: u32) -> u32 {
    var v = v_in;
    for (var r = 0u; r < 16u; r++) {
        v = (v ^ (v >> 15)) * 0x2c1b3c6du;
    }
    return v;
}

@compute @workgroup_size(group_x)
fn cold(@builtin(global_invocation_id) global_id: vec3u) {
    let i = global_id.x;
    if (i >= n) {
        return;
    }
    var v = in[i];
    if (v == 0xffffffffu) {
        v = slow_hash(v);
    } else {
        v = v * 3u + 1u;
    }
    out[i] = v;
}
"#);
}
