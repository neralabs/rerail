//! The WGSL printer (`wgsl`): kernels written as WGSL, compared whole with the text they should be, and validated by
//! naga.

use crate::wgsl;

const EXPLORER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/explorer");
/// Kernels made for this printer's tests: constructs the explorer's kernels have not.
const KERNELS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/wgsl_kernels");

/// The kernel at `examples/explorer/NAME.uglykl` as WGSL, validated by naga.
fn written(name: &str) -> wgsl::Kernel {
    written_at(&format!("{EXPLORER}/{name}.uglykl"))
}

/// The kernel at `path` as WGSL, validated by naga.
fn written_at(path: &str) -> wgsl::Kernel {
    let text = std::fs::read_to_string(path).expect("the kernel's source");
    let mut ks = wgsl::kernels(&wgsl::preprocess(32).file(path, text), path, wgsl::Options::default()).unwrap_or_else(|e| panic!("{path}: {e}"));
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

#[test]
fn simd_scan_as_wgsl() {
    assert_eq!(written("simd_scan").wgsl, r#"diagnostic(off, subgroup_uniformity);

@group(0) @binding(0) var<storage, read> in: array<u32>;
@group(0) @binding(1) var<storage, read_write> offset: array<u32>;
@group(0) @binding(2) var<storage, read_write> total: array<u32>;

override group_x: u32;

@compute @workgroup_size(group_x)
fn simd_scan(@builtin(subgroup_invocation_id) lane: u32, @builtin(global_invocation_id) global_id: vec3u) {
    let i = global_id.x;
    let v = in[i];
    let before = subgroupExclusiveAdd(v);
    let sum = subgroupAdd(v);
    offset[i] = before;
    if (lane == 0u) {
        total[i / 32u] = sum;
    }
}
"#);
}

#[test]
fn block_scan_as_wgsl() {
    assert_eq!(written("block_scan").wgsl, r#"diagnostic(off, subgroup_uniformity);

@group(0) @binding(0) var<storage, read> in: array<u32>;
@group(0) @binding(1) var<storage, read_write> out: array<u32>;

var<workgroup> totals: array<u32, 8u>;

override group_x: u32;

fn ukl_sg_inclusive_sum_total(v: u32, lane: u32, total: ptr<function, u32>) -> u32 {
    let inc = subgroupInclusiveAdd(v);
    *total = subgroupShuffle(inc, 32u - 1u);
    return inc;
}

@compute @workgroup_size(group_x)
fn block_scan(@builtin(subgroup_invocation_id) lane: u32, @builtin(global_invocation_id) global_id: vec3u, @builtin(local_invocation_id) local_id: vec3u) {
    let i = global_id.x;
    let lid = local_id.x;
    let v = in[i];
    var total: u32;
    let before = ukl_sg_inclusive_sum_total(v, lane, &total) - v;
    let sg = lid / 32u;
    if (lane == 0u) {
        totals[sg] = total;
    }
    workgroupBarrier();
    var carry = 0u;
    for (var s = 0u; s < sg; s++) {
        carry += totals[s];
    }
    out[i] = carry + before;
}
"#);
}

#[test]
fn group_sum_as_wgsl() {
    assert_eq!(written("group_sum").wgsl, r#"diagnostic(off, subgroup_uniformity);

@group(0) @binding(0) var<storage, read> in: array<u32>;
@group(0) @binding(1) var<storage, read_write> sums: array<u32>;

var<workgroup> scratch: array<u32, 1024u / 32u + 1u>;

override group_x: u32;

fn ukl_tg_sum(v: u32, lid: u32, lsz: u32) -> u32 {
    let lane = lid % 32u;
    let sg = lid / 32u;
    let groups = lsz / 32u;
    if (groups <= 1u) {
        return subgroupAdd(v);
    }
    let s = subgroupAdd(v);
    if (lane == 0u) {
        scratch[sg] = s;
    }
    workgroupBarrier();
    var acc = 0u;
    for (var i = lane; i < groups; i += 32u) {
        acc += scratch[i];
    }
    let t = subgroupAdd(acc);
    workgroupBarrier();
    return t;
}

@compute @workgroup_size(group_x)
fn group_sum(@builtin(global_invocation_id) global_id: vec3u, @builtin(local_invocation_id) local_id: vec3u, @builtin(workgroup_id) group_id: vec3u) {
    let i = global_id.x;
    let g = group_id.x;
    let lid = local_id.x;
    let lsz = group_x;
    let s = ukl_tg_sum(in[i], lid, lsz);
    if (lid == 0u) {
        sums[g] = s;
    }
}
"#);
}

#[test]
fn ballot_compact_as_wgsl() {
    assert_eq!(written("ballot_compact").wgsl, r#"diagnostic(off, subgroup_uniformity);

struct CompactArgs {
    n: u32,
    threshold: u32,
}

@group(0) @binding(0) var<uniform> args: CompactArgs;
@group(0) @binding(1) var<storage, read> in: array<u32>;
@group(0) @binding(2) var<storage, read_write> out: array<u32>;
@group(0) @binding(3) var<storage, read_write> count: array<atomic<u32>>;

override group_x: u32;

fn ukl_mask_lane(l: u32) -> u32 {
    return 1u << l;
}

fn ukl_mask_below(l: u32) -> u32 {
    return select(ukl_mask_lane(l) - 1u, ~0u, l >= 8u * 4u);
}

fn ukl_mask_rank(m: u32, l: u32) -> u32 {
    return countOneBits(m & ukl_mask_below(l));
}

@compute @workgroup_size(group_x)
fn ballot_compact(@builtin(subgroup_invocation_id) lane: u32, @builtin(global_invocation_id) global_id: vec3u) {
    let i = global_id.x;
    let v = select(0u, in[i], i < args.n);
    let keep = i < args.n && v > args.threshold;
    let voters = subgroupBallot(keep).x;
    var base = 0u;
    if (lane == 0u) {
        base = atomicAdd(&count[0], countOneBits(voters));
    }
    base = subgroupShuffle(base, 0u);
    if (keep) {
        out[base + ukl_mask_rank(voters, lane)] = v;
    }
}
"#);
}

/// Narrow values: packed four or two to a `u32`, read with `extractBits`, stored with atomics on their words where
/// other threads store the words' other bits; a word buffer read as bytes; a function given a null pointer written
/// without the stores through it.
#[test]
fn bytes_as_wgsl() {
    assert_eq!(written_at(&format!("{KERNELS}/bytes.uglykl")).wgsl, r#"struct BytesArgs {
    n: u32,
    shift: u32,
}

@group(0) @binding(0) var<uniform> args: BytesArgs;
@group(0) @binding(1) var<storage, read> text: array<u32>;
@group(0) @binding(2) var<storage, read> table: array<u32>;
@group(0) @binding(3) var<storage, read> words: array<u32>;
@group(0) @binding(4) var<storage, read_write> kinds: array<atomic<u32>>;
@group(0) @binding(5) var<storage, read_write> out: array<u32>;

override group_x: u32;

fn classify_kinds(c: u32, at: u32) -> u32 {
    let k = extractBits(table[c / 2u], c % 2u * 16u, 16u);
    atomicAnd(&kinds[at / 4u], ~(0xffu << (at % 4u * 8u)));
    atomicOr(&kinds[at / 4u], (k & 0xffu) << (at % 4u * 8u));
    return k >> 8;
}

fn classify_null(c: u32, at: u32) -> u32 {
    let k = extractBits(table[c / 2u], c % 2u * 16u, 16u);
    return k >> 8;
}

@compute @workgroup_size(group_x)
fn bytes(@builtin(global_invocation_id) global_id: vec3u) {
    let i = global_id.x;
    if (i >= args.n) {
        return;
    }
    let c = extractBits(text[i / 4u], i % 4u * 8u, 8u);
    let k = classify_kinds(c, i);
    let again = classify_null((c + args.shift) & 0xffu, 0u);
    let s = extractBits(bitcast<i32>(words[i / 4u]), i % 4u * 8u, 8u);
    var sum = c;
    sum = (sum + 200u) & 0xffu;
    out[i] = k + again + u32(s < 0) + sum;
}
"#);
}

/// For a browser, a kernel that uses subgroups asks for them by name, and is otherwise the same text.
#[test]
fn a_browsers_wgsl_enables_subgroups() {
    let path = format!("{EXPLORER}/simd_scan.uglykl");
    let text = std::fs::read_to_string(&path).expect("the kernel's source");
    let k = wgsl::kernels(&wgsl::preprocess(32).file(path.as_str(), text), &path, wgsl::Options { browser: true }).expect("written");
    assert_eq!(k[0].wgsl, format!("enable subgroups;\n{}", written("simd_scan").wgsl));
}

/// The explorer's kernels named in `WGSL_KERNELS` (`a,b,c`; or programs' paths) as WGSL, with naga's verdict on each: for reading a
/// kernel's text by hand (`cargo test -p rerail-ukl-vec --lib -- print_wgsl --ignored --nocapture`).
#[test]
#[ignore]
fn print_wgsl() {
    for name in std::env::var("WGSL_KERNELS").unwrap_or_default().split(',') {
        // A name is an explorer kernel's, or a path (one with a `/`) of any program.
        let path = if name.contains('/') {
            name.to_string()
        } else if std::path::Path::new(&format!("{KERNELS}/{name}.uglykl")).exists() {
            format!("{KERNELS}/{name}.uglykl")
        } else {
            format!("{EXPLORER}/{name}.uglykl")
        };
        let text = std::fs::read_to_string(&path).expect("the kernel's source");
        match wgsl::kernels(&wgsl::preprocess(32).file(path.as_str(), text), &path, wgsl::Options::default()) {
            Ok(ks) => {
                for k in ks {
                    println!("// {name}\n{}", k.wgsl);
                    let r = naga::front::wgsl::parse_str(&k.wgsl).map_err(|e| e.emit_to_string(&k.wgsl)).and_then(|m| {
                        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all()).validate(&m).map(|_| ()).map_err(|e| e.emit_to_string(&k.wgsl))
                    });
                    println!("// naga: {r:?}");
                }
            }
            Err(e) => println!("// {name}: {e}"),
        }
    }
}
