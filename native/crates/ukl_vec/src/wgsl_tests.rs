//! The WGSL printer (`wgsl`): kernels written as WGSL, compared whole with the text they should be, and validated by
//! naga.

use crate::wgsl;

fn explorer() -> String {
    format!("{}/examples/explorer", std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"))
}
/// Kernels made for this printer's tests: constructs the explorer's kernels have not.
fn kernels() -> String {
    format!("{}/src/wgsl_kernels", std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"))
}
/// The engine's kernels of `rerail-ukl-aot`'s tests: 64-bit values, byte windows, early exits.
fn aot() -> String {
    format!("{}/../ukl_aot/kernels", std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"))
}

/// The kernel at `examples/explorer/NAME.uglykl` as WGSL, validated by naga.
fn written(name: &str) -> wgsl::Kernel {
    written_at(&format!("{}/{name}.uglykl", explorer()))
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
    assert_eq!(written_at(&format!("{}/bytes.uglykl", kernels())).wgsl, r#"struct BytesArgs {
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

/// 64-bit values: `vec2u`s, their words written out where a shift's amount is a constant or a cast takes one word,
/// and the operations WGSL has not as functions written once a kernel uses them.
#[test]
fn wide64_as_wgsl() {
    assert_eq!(written_at(&format!("{}/wide64.uglykl", kernels())).wgsl, r#"struct WideArgs {
    n: u32,
    pad: u32,
    k: vec2u,
}

@group(0) @binding(0) var<storage, read> a: array<vec2u>;
@group(0) @binding(1) var<storage, read> b: array<vec2u>;
@group(0) @binding(2) var<storage, read> c: array<u32>;
@group(0) @binding(3) var<storage, read_write> out: array<vec2u>;
@group(0) @binding(4) var<uniform> args: WideArgs;

override group_x: u32;

// The 64-bit product of two 32-bit words, of their 16-bit halves.
fn u32_mul_wide(a: u32, b: u32) -> vec2u {
    let a0 = a & 0xffffu;
    let a1 = a >> 16u;
    let b0 = b & 0xffffu;
    let b1 = b >> 16u;
    let lh = a0 * b1;
    let hl = a1 * b0;
    let mid = ((a0 * b0) >> 16u) + (lh & 0xffffu) + (hl & 0xffffu);
    return vec2u(a * b, a1 * b1 + (lh >> 16u) + (hl >> 16u) + (mid >> 16u));
}

fn u64_add(a: vec2u, b: vec2u) -> vec2u {
    let lo = a.x + b.x;
    return vec2u(lo, a.y + b.y + select(0u, 1u, lo < a.x));
}

fn u64_sub(a: vec2u, b: vec2u) -> vec2u {
    return vec2u(a.x - b.x, a.y - b.y - select(0u, 1u, a.x < b.x));
}

fn u64_mul(a: vec2u, b: vec2u) -> vec2u {
    let p = u32_mul_wide(a.x, b.x);
    return vec2u(p.x, p.y + a.x * b.y + a.y * b.x);
}

fn u64_shl(a: vec2u, s: u32) -> vec2u {
    if (s >= 32u) {
        return vec2u(0u, a.x << (s - 32u));
    }
    if (s == 0u) {
        return a;
    }
    return vec2u(a.x << s, (a.y << s) | (a.x >> (32u - s)));
}

fn u64_shr(a: vec2u, s: u32) -> vec2u {
    if (s >= 32u) {
        return vec2u(a.y >> (s - 32u), 0u);
    }
    if (s == 0u) {
        return a;
    }
    return vec2u((a.x >> s) | (a.y << (32u - s)), a.y >> s);
}

fn i64_shr(a: vec2u, s: u32) -> vec2u {
    let h = bitcast<i32>(a.y);
    if (s >= 32u) {
        return vec2u(bitcast<u32>(h >> (s - 32u)), bitcast<u32>(h >> 31u));
    }
    if (s == 0u) {
        return a;
    }
    return vec2u((a.x >> s) | (a.y << (32u - s)), bitcast<u32>(h >> s));
}

fn u64_lt(a: vec2u, b: vec2u) -> bool {
    return a.y < b.y || (a.y == b.y && a.x < b.x);
}

fn i64_lt(a: vec2u, b: vec2u) -> bool {
    return bitcast<i32>(a.y) < bitcast<i32>(b.y) || (a.y == b.y && a.x < b.x);
}

// The quotient and the remainder: of the words where both are 32-bit, else a bit at a time.
fn u64_divrem(a: vec2u, b: vec2u) -> array<vec2u, 2> {
    if (a.y == 0u && b.y == 0u) {
        return array(vec2u(a.x / b.x, 0u), vec2u(a.x % b.x, 0u));
    }
    var q = vec2u();
    var r = vec2u();
    for (var i = 63i; i >= 0i; i--) {
        let k = u32(i);
        r = vec2u((r.x << 1u) | ((select(a.x, a.y, k >= 32u) >> (k & 31u)) & 1u), (r.y << 1u) | (r.x >> 31u));
        if (!u64_lt(r, b)) {
            r = u64_sub(r, b);
            q[k / 32u] |= 1u << (k & 31u);
        }
    }
    return array(q, r);
}

fn ukl_popcount64(x: vec2u) -> u32 {
    return countOneBits(x.x) + countOneBits(x.y);
}

fn ukl_clz64(x: vec2u) -> u32 {
    let hi = x.y;
    return select(32u + countLeadingZeros(x.x), countLeadingZeros(hi), hi != 0u);
}

fn ukl_umulhi64(a: vec2u, b: vec2u) -> vec2u {
    let a0 = a.x;
    let a1 = a.y;
    let b0 = b.x;
    let b1 = b.y;
    let lh = u32_mul_wide(a0, b1);
    let hl = u32_mul_wide(a1, b0);
    let mid = u64_add(u64_add(vec2u(u32_mul_wide(a0, b0).y, 0u), vec2u(lh.x, 0u)), vec2u(hl.x, 0u));
    return u64_add(u64_add(u64_add(u32_mul_wide(a1, b1), vec2u(lh.y, 0u)), vec2u(hl.y, 0u)), vec2u(mid.y, 0u));
}

fn wide_step(a: vec2u, c: u32) -> vec2u {
    if ((a.x & 1u) == 0u) {
        return vec2u(c, 0u);
    }
    let s = (a.x >> 2u) | (a.y << 30u);
    if (s - 1u >= c) {
        return vec2u(0xffffffffu, 0u);
    }
    if ((a.x & 2u) != 0u) {
        return vec2u(c - s, 0u);
    }
    return vec2u(c - s, 1u);
}

@compute @workgroup_size(group_x)
fn wide64(@builtin(global_invocation_id) global_id: vec3u) {
    let i = global_id.x;
    if (i >= args.n) {
        return;
    }
    let x = a[i];
    let y = b[i];
    let z = c[i];
    let sh = z & 63u;
    let n = args.n;
    out[0u * n + i] = u64_add(x, y);
    out[1u * n + i] = u64_sub(x, y);
    out[2u * n + i] = u64_shl(x, sh);
    out[3u * n + i] = u64_shr(x, sh);
    out[4u * n + i] = i64_shr(x, sh);
    out[5u * n + i] = vec2u((x.x << 13u) | (y.y >> 19u), (x.y << 13u) | (x.x >> 19u));
    out[6u * n + i] = vec2u(0u, x.x << 8u);
    out[7u * n + i] = vec2u(x.y >> 3u, 0u);
    out[8u * n + i] = vec2u(bitcast<u32>(bitcast<i32>(x.y) >> 8u), bitcast<u32>(bitcast<i32>(x.y) >> 31u));
    out[9u * n + i] = u64_mul(x, y);
    out[10u * n + i] = select(vec2u(7u, 0u), u64_divrem(x, y)[0], y.x != 0u || y.y != 0u);
    out[11u * n + i] = vec2u(u32(u64_lt(x, y)) | (u32(!u64_lt(y, x)) << 1u) | (u32(all(x == y)) << 2u) | (u32(any(x != y)) << 3u) | (u32(i64_lt(x, y)) << 4u) | (u32(!i64_lt(x, y)) << 5u) | (u32(u64_lt(y, x)) << 6u), 0u);
    out[12u * n + i] = u64_add(vec2u(z, 0u), x);
    out[13u * n + i] = vec2u(bitcast<u32>(i32(z)), bitcast<u32>(i32(z) >> 31u));
    out[14u * n + i] = vec2u((x.x >> 3u) | (x.y << 29u), 0u);
    var r: vec2u;
    if ((x.x & 1u) != 0) {
        r = x ^ y;
    } else {
        r = u64_add(x, vec2u(z, 0u));
    }
    out[15u * n + i] = r;
    out[16u * n + i] = u64_add(vec2u(ukl_popcount64(x), 0u), vec2u(ukl_clz64(y) << 8u, ukl_clz64(y) >> 24u));
    out[17u * n + i] = a[z % n];
    out[18u * n + i] = wide_step(x, z);
    var acc = x;
    for (var k = 0u; k < (z & 7u); k++) {
        acc = u64_add(u64_mul(acc, vec2u(3u, 0u)), y);
    }
    out[19u * n + i] = acc;
    out[20u * n + i] = u64_add(u64_add(x, args.k), vec2u(args.k.x << 3u, (args.k.y << 3u) | (args.k.x >> 29u)));
    out[21u * n + i] = vec2u(select(2u, 1u, x.x == y.x), 0u);
    out[22u * n + i] = vec2u(select(6u, 5u, any(x != vec2u())), 0u);
    out[23u * n + i] = ukl_umulhi64(x, y);
}
"#);
}

/// `rerail-ukl-aot`'s 64-bit kernel: with its byte windows (memory.h's loads, an overload of each address width, a
/// pointer's byte as an integer), and a `?:` whose arm loops written as an `if`.
#[test]
fn ukl_aot_wide_as_wgsl() {
    assert_eq!(written_at(&format!("{}/wide.uglykl", aot())).wgsl, r#"struct WideArgs {
    n: u32,
    pad: u32,
    k: vec2u,
}

@group(0) @binding(0) var<storage, read> a: array<vec2u>;
@group(0) @binding(1) var<storage, read> b: array<vec2u>;
@group(0) @binding(2) var<storage, read> c: array<u32>;
@group(0) @binding(3) var<storage, read_write> out: array<vec2u>;
@group(0) @binding(4) var<uniform> args: WideArgs;

override group_x: u32;

// The 64-bit product of two 32-bit words, of their 16-bit halves.
fn u32_mul_wide(a: u32, b: u32) -> vec2u {
    let a0 = a & 0xffffu;
    let a1 = a >> 16u;
    let b0 = b & 0xffffu;
    let b1 = b >> 16u;
    let lh = a0 * b1;
    let hl = a1 * b0;
    let mid = ((a0 * b0) >> 16u) + (lh & 0xffffu) + (hl & 0xffffu);
    return vec2u(a * b, a1 * b1 + (lh >> 16u) + (hl >> 16u) + (mid >> 16u));
}

fn u64_add(a: vec2u, b: vec2u) -> vec2u {
    let lo = a.x + b.x;
    return vec2u(lo, a.y + b.y + select(0u, 1u, lo < a.x));
}

fn u64_sub(a: vec2u, b: vec2u) -> vec2u {
    return vec2u(a.x - b.x, a.y - b.y - select(0u, 1u, a.x < b.x));
}

fn u64_mul(a: vec2u, b: vec2u) -> vec2u {
    let p = u32_mul_wide(a.x, b.x);
    return vec2u(p.x, p.y + a.x * b.y + a.y * b.x);
}

fn u64_shl(a: vec2u, s: u32) -> vec2u {
    if (s >= 32u) {
        return vec2u(0u, a.x << (s - 32u));
    }
    if (s == 0u) {
        return a;
    }
    return vec2u(a.x << s, (a.y << s) | (a.x >> (32u - s)));
}

fn u64_shr(a: vec2u, s: u32) -> vec2u {
    if (s >= 32u) {
        return vec2u(a.y >> (s - 32u), 0u);
    }
    if (s == 0u) {
        return a;
    }
    return vec2u((a.x >> s) | (a.y << (32u - s)), a.y >> s);
}

fn i64_shr(a: vec2u, s: u32) -> vec2u {
    let h = bitcast<i32>(a.y);
    if (s >= 32u) {
        return vec2u(bitcast<u32>(h >> (s - 32u)), bitcast<u32>(h >> 31u));
    }
    if (s == 0u) {
        return a;
    }
    return vec2u((a.x >> s) | (a.y << (32u - s)), bitcast<u32>(h >> s));
}

fn u64_lt(a: vec2u, b: vec2u) -> bool {
    return a.y < b.y || (a.y == b.y && a.x < b.x);
}

fn i64_lt(a: vec2u, b: vec2u) -> bool {
    return bitcast<i32>(a.y) < bitcast<i32>(b.y) || (a.y == b.y && a.x < b.x);
}

// The quotient and the remainder: of the words where both are 32-bit, else a bit at a time.
fn u64_divrem(a: vec2u, b: vec2u) -> array<vec2u, 2> {
    if (a.y == 0u && b.y == 0u) {
        return array(vec2u(a.x / b.x, 0u), vec2u(a.x % b.x, 0u));
    }
    var q = vec2u();
    var r = vec2u();
    for (var i = 63i; i >= 0i; i--) {
        let k = u32(i);
        r = vec2u((r.x << 1u) | ((select(a.x, a.y, k >= 32u) >> (k & 31u)) & 1u), (r.y << 1u) | (r.x >> 31u));
        if (!u64_lt(r, b)) {
            r = u64_sub(r, b);
            q[k / 32u] |= 1u << (k & 31u);
        }
    }
    return array(q, r);
}

fn ukl_popcount64(x: vec2u) -> u32 {
    return countOneBits(x.x) + countOneBits(x.y);
}

fn ukl_clz64(x: vec2u) -> u32 {
    let hi = x.y;
    return select(32u + countLeadingZeros(x.x), countLeadingZeros(hi), hi != 0u);
}

fn ukl_umulhi64(a: vec2u, b: vec2u) -> vec2u {
    let a0 = a.x;
    let a1 = a.y;
    let b0 = b.x;
    let b1 = b.y;
    let lh = u32_mul_wide(a0, b1);
    let hl = u32_mul_wide(a1, b0);
    let mid = u64_add(u64_add(vec2u(u32_mul_wide(a0, b0).y, 0u), vec2u(lh.x, 0u)), vec2u(hl.x, 0u));
    return u64_add(u64_add(u64_add(u32_mul_wide(a1, b1), vec2u(lh.y, 0u)), vec2u(hl.y, 0u)), vec2u(mid.y, 0u));
}

fn ukl_mask64(n: u32) -> vec2u {
    return select(u64_sub(u64_shl(vec2u(1u, 0u), n), vec2u(1u, 0u)), vec2u(~0u, ~0u), n >= 64u);
}

fn ukl_ld_window(a_: u32, n: u32) -> vec2u {
    let w = (a_ - (a_ & 7u)) / 8u;
    let s = (a_ & 7u) * 8u;
    let lo = u64_shr(a[w], s);
    return select(lo, lo | u64_shl(a[w + 1], 64u - s), s != 0u && s + n * 8u > 64u);
}

fn wide_rare(a: vec2u, c: u32) -> vec2u {
    var h = a;
    for (var q = 0u; q < (c & 15u); q += 2u) {
        h = u64_add(u64_mul(h, vec2u(31u, 0u)), vec2u(q, 0u));
    }
    return h;
}

fn wide_part(j: u32) -> vec2u {
    return u64_add(u32_mul_wide(j >> 8, 1000u), vec2u(j & 255u, 0u));
}

fn wide_step(a: vec2u, c: u32) -> vec2u {
    if ((a.x & 1u) == 0u) {
        return vec2u(c, 0u);
    }
    let s = (a.x >> 2u) | (a.y << 30u);
    if (s - 1u >= c) {
        return vec2u(0xffffffffu, 0u);
    }
    if ((a.x & 2u) != 0u) {
        return vec2u(c - s, 0u);
    }
    return vec2u(c - s, 1u);
}

@compute @workgroup_size(group_x)
fn wide_lanes(@builtin(global_invocation_id) global_id: vec3u) {
    let i = global_id.x;
    if (i >= args.n) {
        return;
    }
    let x = a[i];
    let y = b[i];
    let z = c[i];
    let sh = z & 63u;
    let n = args.n;
    out[0u * n + i] = u64_add(x, y);
    out[1u * n + i] = u64_sub(x, y);
    out[2u * n + i] = u64_shl(x, sh);
    out[3u * n + i] = u64_shr(x, sh);
    out[4u * n + i] = i64_shr(x, sh);
    out[5u * n + i] = vec2u((x.x << 13u) | (y.y >> 19u), (x.y << 13u) | (x.x >> 19u));
    out[6u * n + i] = vec2u(0u, x.x << 8u);
    out[7u * n + i] = vec2u(x.y >> 3u, 0u);
    out[8u * n + i] = vec2u(bitcast<u32>(bitcast<i32>(x.y) >> 8u), bitcast<u32>(bitcast<i32>(x.y) >> 31u));
    out[9u * n + i] = u64_mul(x, y);
    out[10u * n + i] = select(vec2u(7u, 0u), u64_divrem(x, y)[0], y.x != 0u || y.y != 0u);
    out[11u * n + i] = vec2u(u32(u64_lt(x, y)) | (u32(!u64_lt(y, x)) << 1u) | (u32(all(x == y)) << 2u) | (u32(any(x != y)) << 3u) | (u32(i64_lt(x, y)) << 4u) | (u32(!i64_lt(x, y)) << 5u) | (u32(u64_lt(y, x)) << 6u), 0u);
    out[12u * n + i] = u64_add(vec2u(z, 0u), x);
    out[13u * n + i] = vec2u(bitcast<u32>(i32(z)), bitcast<u32>(i32(z) >> 31u));
    out[14u * n + i] = vec2u((x.x >> 3u) | (x.y << 29u), 0u);
    var r: vec2u;
    if ((x.x & 1u) != 0) {
        r = x ^ y;
    } else {
        r = u64_add(x, vec2u(z, 0u));
    }
    out[15u * n + i] = r;
    out[16u * n + i] = u64_add(vec2u(ukl_popcount64(x), 0u), vec2u(ukl_clz64(y) << 8u, ukl_clz64(y) >> 24u));
    out[17u * n + i] = a[z % n];
    out[18u * n + i] = wide_step(x, z);
    var acc = x;
    for (var k = 0u; k < (z & 7u); k++) {
        acc = u64_add(u64_mul(acc, vec2u(3u, 0u)), y);
    }
    out[19u * n + i] = acc;
    out[20u * n + i] = u64_add(u64_add(x, args.k), vec2u(args.k.x << 3u, (args.k.y << 3u) | (args.k.x >> 29u)));
    out[21u * n + i] = vec2u(select(2u, 1u, x.x == y.x), 0u);
    out[22u * n + i] = vec2u(select(6u, 5u, any(x != vec2u())), 0u);
    out[23u * n + i] = ukl_umulhi64(x, y);
    let w = select(4u, 8u, (args.k.x & 1u) != 0u);
    out[24u * n + i] = ukl_ld_window(i * w, 8u);
    out[25u * n + i] = wide_part(i + 3u);
    var pick_0: vec2u;
    if ((x.x & 3u) == 0u) {
        pick_0 = wide_rare(y, z);
    } else {
        pick_0 = x;
    }
    out[26u * n + i] = pick_0;
    let v = (args.k.x & 7u) + 1u;
    out[27u * n + i] = ukl_ld_window(i * v, v) & ukl_mask64(8u * v);
}
"#);
}

/// `rerail-ukl-aot`'s kernel of early exits: structures of structures, copies for a null pointer, bytes stored.
#[test]
fn ukl_aot_exits_as_wgsl() {
    assert_eq!(written_at(&format!("{}/exits.uglykl", aot())).wgsl, r#"struct ExitsArgs {
    n: u32,
    m: u32,
    pad1: u32,
    pad2: u32,
}

struct Span {
    at: u32,
    end: u32,
    flag: u32,
}

struct Item {
    x: Span,
    want: u32,
    to: u32,
}

@group(0) @binding(0) var<storage, read_write> in: array<u32>;
@group(0) @binding(1) var<storage, read_write> tab: array<u32>;
@group(0) @binding(2) var<storage, read_write> pairs: array<u32>;
@group(0) @binding(3) var<storage, read_write> bytes: array<atomic<u32>>;
@group(0) @binding(4) var<storage, read_write> out: array<u32>;
@group(0) @binding(5) var<uniform> args: ExitsArgs;

override group_x: u32;

// The 64-bit product of two 32-bit words, of their 16-bit halves.
fn u32_mul_wide(a: u32, b: u32) -> vec2u {
    let a0 = a & 0xffffu;
    let a1 = a >> 16u;
    let b0 = b & 0xffffu;
    let b1 = b >> 16u;
    let lh = a0 * b1;
    let hl = a1 * b0;
    let mid = ((a0 * b0) >> 16u) + (lh & 0xffffu) + (hl & 0xffffu);
    return vec2u(a * b, a1 * b1 + (lh >> 16u) + (hl >> 16u) + (mid >> 16u));
}

fn find(m: u32, x: u32) -> u32 {
    for (var k = 0u; k < m; k++) {
        if (tab[k] == x) {
            return k;
        }
    }
    return 0xffffffffu;
}

fn vput_null(at_in: u32, v_in: vec2u) -> u32 {
    var at = at_in;
    var v = v_in;
    for (; v.y != 0u || v.x >= 0x80u; v = vec2u((v.x >> 7u) | (v.y << 25u), v.y >> 7u)) {
        at++;
    }
    return at + 1u;
}

fn vput_bytes(at_in: u32, v_in: vec2u) -> u32 {
    var at = at_in;
    var v = v_in;
    for (; v.y != 0u || v.x >= 0x80u; v = vec2u((v.x >> 7u) | (v.y << 25u), v.y >> 7u)) {
        atomicAnd(&bytes[at / 4u], ~(0xffu << (at % 4u * 8u)));
        atomicOr(&bytes[at / 4u], ((v.x | 0x80u) & 0xffu) << (at % 4u * 8u));
        at++;
    }
    atomicAnd(&bytes[at / 4u], ~(0xffu << (at % 4u * 8u)));
    atomicOr(&bytes[at / 4u], (v.x & 0xffu) << (at % 4u * 8u));
    return at + 1u;
}

fn span(at: u32, end: u32) -> Span {
    var s: Span;
    s.at = at;
    s.end = end;
    s.flag = 0u;
    return s;
}

fn item(x: u32) -> Item {
    var it: Item;
    it.want = 1u;
    it.to = x;
    if (x % 3u == 0u) {
        it.want = 0u;
        it.x = span(0u, 0u);
        return it;
    }
    it.x = span(x, x + 5u);
    return it;
}

fn emit_null(at: u32, lid: u32, x: u32) -> u32 {
    return 2u;
}

fn emit_bytes(at: u32, lid: u32, x: u32) -> u32 {
    if (lid == 0u) {
        atomicAnd(&bytes[at / 4u], ~(0xffu << (at % 4u * 8u)));
        atomicOr(&bytes[at / 4u], 7u << (at % 4u * 8u));
        atomicAnd(&bytes[(at + 1u) / 4u], ~(0xffu << ((at + 1u) % 4u * 8u)));
        atomicOr(&bytes[(at + 1u) / 4u], (x & 0xffu) << ((at + 1u) % 4u * 8u));
    }
    return 2u;
}

fn take(t: u32, m: u32, x: u32) -> i32 {
    for (var k = 0u; k < m; k++) {
        if (pairs[t + 2u * k] != x) {
            continue;
        }
        if (pairs[t + (2u * k + 1u)] == 0u) {
            return -1;
        }
        pairs[t + (2u * k + 1u)] -= 1u;
        return i32(pairs[t + (2u * k + 1u)]);
    }
    return -1;
}

@compute @workgroup_size(group_x)
fn exits_lanes(@builtin(global_invocation_id) global_id: vec3u, @builtin(local_invocation_id) local_id: vec3u, @builtin(workgroup_id) group_id: vec3u) {
    let i = global_id.x;
    let lid = local_id.x;
    let g = group_id.x;
    if (i >= args.n) {
        return;
    }
    let x = in[i];
    out[4u * i] = find(args.m, x);
    let v = u32_mul_wide(x, 977u);
    let len = vput_null(0u, v);
    let end = vput_bytes(16u * i, v);
    out[4u * i + 1u] = len * 100u + (end - 16u * i);
    let it = item(x);
    out[4u * i + 2u] = it.want + 2u * (it.x.end - it.x.at) + 16u * it.x.flag + 64u * it.to;
    let first = i - lid;
    var n2 = emit_null(0u, lid, x);
    n2 += emit_bytes(16u * first + 10u, lid, x);
    var r: i32 = -2;
    if (lid == 0u) {
        r = take(2u * args.m * g, args.m, (5u * g + 3u) % args.m);
    }
    out[4u * i + 3u] = u32(r) + n2;
}
"#);
}

/// A structure holding pointers (ukl/workqueue.h's queue): a `struct` of its pointers' indices, their rows facts of
/// the value that its functions' copies name directly; C's strong compare-and-swap, a function of its row.
#[test]
fn queue_as_wgsl() {
    assert_eq!(written_at(&format!("{}/queue.uglykl", kernels())).wgsl, r#"struct UklWorkQueue {
    slots: u32,
    control: u32,
    capacity: u32,
    ring: u32,
    budget: u32,
    limit: u32,
}

@group(0) @binding(0) var<storage, read_write> words: array<atomic<u32>>;
@group(0) @binding(1) var<storage, read_write> done: array<u32>;

override group_x: u32;

// C's compare-and-swap on `words`: WGSL's weak one, again while it fails with the expected value seen.
fn atomic_cas_words(i: u32, e: u32, n: u32) -> u32 {
    var r = atomicCompareExchangeWeak(&words[i], e, n);
    while (!r.exchanged && r.old_value == e) {
        r = atomicCompareExchangeWeak(&words[i], e, n);
    }
    return r.old_value;
}

fn ukl_wq_end(q: UklWorkQueue) -> u32 {
    if (q.ring != 0u) {
        return atomicLoad(&words[q.control + 4]) + q.capacity;
    } else {
        return q.capacity;
    }
}

fn ukl_wq_reach(q: UklWorkQueue) -> u32 {
    var tail = atomicLoad(&words[q.control + 1]);
    let end = ukl_wq_end(q);
    let limit = atomicLoad(&words[q.limit]);
    tail = select(limit, tail, tail < limit);
    return select(end, tail, tail < end);
}

fn ukl_wq_slot(q: UklWorkQueue, p: u32) -> u32 {
    return select(p, p % q.capacity, q.ring != 0u);
}

fn ukl_wq_push(q: UklWorkQueue, item: u32) -> bool {
    atomicAdd(&words[q.control + 2], 1u);
    let end = ukl_wq_end(q);
    for (var attempt = 0u; attempt <= q.capacity; attempt++) {
        let tail = atomicAdd(&words[q.control + 1], 1u);
        if (tail >= end) {
            break;
        }
        if (atomicExchange(&words[q.slots + ukl_wq_slot(q, tail)], item + 1u) != 0xffffffffu) {
            return true;
        }
    }
    atomicStore(&words[q.control + 3], 1u);
    atomicSub(&words[q.control + 2], 1u);
    return false;
}

fn ukl_wq_take(q: UklWorkQueue, item: ptr<function, u32>) -> bool {
    var head = atomicLoad(&words[q.control]);
    var claimed = false;
    for (var attempt = 0u; attempt < 100000000u && !claimed; attempt++) {
        let tail = ukl_wq_reach(q);
        if (head >= tail) {
            return false;
        }
        let seen = atomic_cas_words(q.control, head, head + 1u);
        claimed = seen == head;
        head = select(seen, head, claimed);
    }
    if (!claimed) {
        return false;
    }
    let value = atomicExchange(&words[q.slots + ukl_wq_slot(q, head)], 0xffffffffu);
    if (value == 0u) {
        return false;
    }
    *item = value - 1u;
    return true;
}

fn queue_of(cap: u32) -> UklWorkQueue {
    var q: UklWorkQueue;
    q.control = 0u;
    q.slots = 8u;
    q.capacity = cap;
    q.ring = 0u;
    q.budget = 0u;
    q.limit = 7u;
    return q;
}

@compute @workgroup_size(group_x)
fn queue(@builtin(global_invocation_id) global_id: vec3u) {
    let i = global_id.x;
    let q = queue_of(64u);
    var item: u32;
    for (var k = 0u; k < 8u && ukl_wq_take(q, &item); k++) {
        done[item] = 1u;
        if (item / 2u != 0u) {
            ukl_wq_push(q, item / 2u);
        }
    }
}
"#);
}

/// A message between groups (ukl/msg.h) on WebGPU: each value two atomic words under the message's tag, no fence and
/// no barrier; the same source lowers and vectorizes for the CPU (fenced words).
#[test]
fn handoff_as_wgsl() {
    let path = format!("{}/handoff.uglykl", kernels());
    assert_eq!(written_at(&path).wgsl, r#"struct UklMsg {
    w: u32,
}

@group(0) @binding(0) var<storage, read_write> words: array<atomic<u32>>;
@group(0) @binding(1) var<storage, read_write> bad: array<atomic<u32>>;
@group(0) @binding(2) var<storage, read> round: array<u32>;

override group_x: u32;

fn ukl_msg(w: u32) -> UklMsg {
    var m: UklMsg;
    m.w = w;
    return m;
}

fn ukl_msg_set(m: UklMsg, i: u32, v: u32, tag: u32) {
    let t = tag << 16;
    atomicStore(&words[m.w + 2u * i], t | (v & 0xffffu));
    atomicStore(&words[m.w + (2u * i + 1u)], t | (v >> 16));
}

fn ukl_msg_get(m: UklMsg, i: u32, tag: u32, v: ptr<function, u32>) -> bool {
    let lo = atomicLoad(&words[m.w + 2u * i]);
    let hi = atomicLoad(&words[m.w + (2u * i + 1u)]);
    *v = (lo & 0xffffu) | (hi << 16);
    return lo >> 16 == tag && hi >> 16 == tag;
}

fn ukl_msg_post(m: UklMsg, flag: u32, tag: u32) {
    atomicStore(&words[flag], tag);
}

fn ukl_msg_open(m: UklMsg, flag: u32, tag: u32) -> bool {
    if (atomicLoad(&words[flag]) != tag) {
        return false;
    }
    return true;
}

fn handoff_value(tag: u32, g: u32, lid: u32) -> u32 {
    return (tag * 2654435761u) ^ (g * 40503u) ^ lid;
}

@compute @workgroup_size(group_x)
fn handoff(@builtin(local_invocation_id) local_id: vec3u, @builtin(workgroup_id) group_id: vec3u) {
    let g = group_id.x;
    let lid = local_id.x;
    let tag = round[0];
    let at = g * (1u + 2u * 256u);
    let before = select(g - 1u, 0u, g == 0u) * (1u + 2u * 256u);
    let mine = ukl_msg(at + 1u);
    let prev = ukl_msg(before + 1u);
    var early = 0u;
    if (g != 0u) {
        ukl_msg_get(prev, lid, tag, &early);
    }
    ukl_msg_set(mine, lid, handoff_value(tag, g, lid), tag);
    storageBarrier();
    workgroupBarrier();
    if (lid == 0u) {
        ukl_msg_post(mine, at, tag);
    }
    if (g == 0u) {
        return;
    }
    var v = 0u;
    var k = 0u;
    while (k < 1u << 20 && !(ukl_msg_open(prev, before, tag) && ukl_msg_get(prev, lid, tag, &v))) {
        k++;
    }
    if (k == 1u << 20) {
        atomicAdd(&bad[1], 1u);
    } else if (v != handoff_value(tag, g - 1u, lid)) {
        atomicAdd(&bad[0], 1u);
    }
    if (early == 0xffffffffu) {
        atomicAdd(&bad[2], 1u);
    }
}
"#);
    let text = std::fs::read_to_string(&path).unwrap();
    let p = crate::program(&crate::preprocess().file(path.as_str(), text.as_str()), &path).unwrap();
    let k = p.funcs.iter().position(|f| f.kernel).unwrap();
    crate::vector::vectorize(&p, k as u32).unwrap();
}

/// For a browser, a kernel that uses subgroups asks for them by name, and is otherwise the same text.
#[test]
fn a_browsers_wgsl_enables_subgroups() {
    let path = format!("{}/simd_scan.uglykl", explorer());
    let text = std::fs::read_to_string(&path).expect("the kernel's source");
    let k = wgsl::kernels(&wgsl::preprocess(32).file(path.as_str(), text), &path, wgsl::Options { browser: true }).expect("written");
    assert_eq!(k[0].wgsl, format!("enable subgroups;\n{}", written("simd_scan").wgsl));
}

/// The explorer's kernels named in `WGSL_KERNELS` (`a,b,c`; or programs' paths, a program of several files their
/// paths joined by `+`) as WGSL, with naga's verdict on each: for reading a
/// kernel's text by hand (`cargo test -p rerail-ukl-vec --lib -- print_wgsl --ignored --nocapture`).
#[test]
#[ignore]
fn print_wgsl() {
    for name in std::env::var("WGSL_KERNELS").unwrap_or_default().split(',') {
        // A name is an explorer kernel's, or a path (one with a `/`) of any program.
        let path = if name.contains('/') {
            name.to_string()
        } else if std::path::Path::new(&format!("{}/{name}.uglykl", kernels())).exists() {
            format!("{}/{name}.uglykl", kernels())
        } else {
            format!("{}/{name}.uglykl", explorer())
        };
        // Files joined by `+` are one program, as the engine joins pp's (`rerail-metal`'s `pp_arena::source`).
        let path = path.split('+').map(String::from).collect::<Vec<_>>();
        let text = path.iter().map(|p| std::fs::read_to_string(p).expect("the kernel's source")).collect::<Vec<_>>().join("\n");
        let path = path[0].clone();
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

/// The hand-off kernel (`wgsl_kernels/handoff.uglykl`, ukl/msg.h) as the M5 runs it both ways, into the directory
/// `HANDOFF_OUT` names: `handoff_metal.metal`, the preprocessor's Metal (fenced words), and `handoff_wgsl.metal`, its
/// WGSL as wgpu writes it for Metal (naga: tagged atomic words, `storageBarrier()` as Metal's threadgroup barrier).
/// Each binds `words`, `bad` and `round` at buffers 0, 1 and 2 (naga's the buffers' byte sizes at 3), its group 256
/// threads.
#[test]
fn tile_mma_as_wgsl() {
    let k = written("tile_mma");
    assert!(k.wgsl.contains("struct ukl_mma_c_f32"));
    assert!(k.wgsl.contains("fn ukl_mma_f16"));
    assert!(k.wgsl.contains("unpack2x16float("));
    assert!(k.wgsl.contains("fma("));
    assert!(!k.wgsl.contains("ukl_f16_to_f32_ref"), "should use native WGSL unpack2x16float");
    eprintln!("P1 tile_mma.wgsl: {} lines, {} bytes", k.wgsl.lines().count(), k.wgsl.len());
}

#[test]
fn follow_as_wgsl() {
    let k = written("follow");
    assert!(k.wgsl.contains("fn ukl_block8_in"));
    assert!(k.wgsl.contains("read_blk_u32_0"));
    assert!(k.wgsl.contains("switch (slot)"));
}

#[test]
#[ignore]
fn handoff_as_metal() {
    let Ok(dir) = std::env::var("HANDOFF_OUT") else { return };
    let path = format!("{}/handoff.uglykl", kernels());
    let text = std::fs::read_to_string(&path).unwrap();
    let target = rerail_ukl::Target::named("apple10").unwrap();
    std::fs::write(format!("{dir}/handoff_metal.metal"), rerail_ukl::metal_source(&target, "handoff.uglykl", &text).unwrap()).unwrap();
    let wgsl = written_at(&path).wgsl;
    let module = naga::front::wgsl::parse_str(&wgsl).unwrap();
    let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all()).validate(&module).unwrap();
    let mut constants = naga::back::PipelineConstants::default();
    constants.insert("group_x".to_string(), 256.0);
    let (module, info) = naga::back::pipeline_constants::process_overrides(&module, &info, None, &constants).unwrap();
    // The runtime arrays' sizes (wgpu's `_buffer_sizes`) at buffer 3.
    let mut res = naga::back::msl::EntryPointResources { sizes_buffer: Some(3), ..Default::default() };
    for b in 0..3u8 {
        let target = naga::back::msl::BindTarget { buffer: Some(b), mutable: b < 2, ..Default::default() };
        res.resources.insert(naga::ResourceBinding { group: 0, binding: u32::from(b) }, target);
    }
    let options = naga::back::msl::Options { lang_version: (3, 0), per_entry_point_map: [("handoff".to_string(), res)].into_iter().collect(), fake_missing_bindings: false, ..Default::default() };
    let (msl, made) = naga::back::msl::write_string(&module, &info, &options, &naga::back::msl::PipelineOptions::default()).unwrap();
    assert!(made.entry_point_names.iter().all(Result::is_ok), "{:?}", made.entry_point_names);
    std::fs::write(format!("{dir}/handoff_wgsl.metal"), msl).unwrap();
}

/// The invocation's index in the dispatch (`ukl_invocation`): a private, set first at the entry from its global
/// position over the dispatch's threads, read in a function the kernel calls (the rolling cache's own entries where
/// plain data is not shared within a dispatch, `<ukl/reads/tape_f16z.h>`).
#[test]
fn invocation_as_wgsl() {
    assert_eq!(written_at(&format!("{}/invocation.uglykl", kernels())).wgsl, r#"@group(0) @binding(0) var<storage, read_write> out: array<u32>;

var<private> invocation_: u32;

override group_x: u32;

fn mark(x: u32) -> u32 {
    return 0x80000000u | invocation_ | x;
}

@compute @workgroup_size(group_x)
fn invocation(@builtin(global_invocation_id) global_id: vec3u, @builtin(num_workgroups) num_groups: vec3u) {
    invocation_ = global_id.x + num_groups.x * group_x * (global_id.y + num_groups.y * global_id.z);
    let i = global_id.x;
    out[i] = mark(0u);
}
"#);
}

/// The rolling cache where plain data is not shared within a dispatch (`<ukl/reads/tape_f16z.h>`, the CLIF builder's
/// `relation.h`), as WGSL that naga takes: its turn orders by the group's barriers; its lookups make no barrier and
/// no fence, wait for nothing, and mark the entries they fill with the invocation.
#[test]
fn the_rolling_cache_is_wgsl() {
    let turn = written_at(&format!("{}/cache_turn.uglykl", kernels())).wgsl;
    assert!(turn.contains("storageBarrier();") && turn.contains("fn clif_tc_turn("), "{turn}");
    for name in ["cache_block", "verdict"] {
        let k = written_at(&format!("{}/{name}.uglykl", kernels())).wgsl;
        assert!(!k.contains("Barrier"), "{name} orders by a barrier:\n{k}");
        assert!(k.contains("var<private> invocation"), "{name} marks no entry with its invocation:\n{k}");
        assert!(!k.contains("if (false)") && !k.contains("{\n        }"), "{name} keeps a dead arm:\n{k}");
    }
    // The 16z lookup's own form: one look, no turns of a wait (`CLIF_T_C_SPIN`).
    let block = written_at(&format!("{}/cache_block.uglykl", kernels())).wgsl;
    assert!(!block.contains("65536u"), "{block}");
}

/// The lattice's fixpoint where plain data is not shared within a dispatch (`device_metal`'s `lattice.uglykl`): as
/// WGSL that naga takes, with no barrier: each hand-off keyed on the launch, none ordered within one.
#[test]
fn the_lattice_is_wgsl() {
    let k = written_at(&format!("{}/../device_metal/src/code_rule_dsl/transducer/packed/lattice.uglykl", std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"))).wgsl;
    assert!(!k.contains("Barrier"), "the lattice orders by a barrier:\n{k}");
    assert!(k.contains("atomicMax("), "{k}");
}
