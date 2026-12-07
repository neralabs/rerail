//! UKL kernels the engine runs as Rust (decision 0567 step 3). Each is rerail-ukl-vec's Rust (`rs.rs`) of a kernel's
//! vector tape, checked in (rerail-ukl-vec's tests write it again and fail if it differs), with the digest of the
//! source and defines it was written from (`sources.rs`). The CPU device runs a kernel here in place of its
//! compiler's build where a program's text and defines have that digest (`kernels`), and its compiler's build
//! elsewhere: another source, another format, another processor.

#[cfg(target_arch = "aarch64")]
pub mod label_parents_w8;
#[cfg(target_arch = "aarch64")]
pub mod label_parents_sve2_w8;
#[cfg(target_arch = "aarch64")]
pub mod label_leaves_w8;
#[cfg(target_arch = "aarch64")]
pub mod label_leaves_sve2_w8;
/// The delta operations' programs as the CPU device runs them (rerail-delta-device's `program_text` for its groups):
/// NEON's at 8 lanes; on x86-64 AVX2's at 8 and AVX-512's at 16 (`x86`, decision 0747); on wasm32 SIMD128 at 8
/// (`delta_wasm`, decision 0753). Gated behind the `delta` feature so `rerail-engine` never compiles or links them.
#[cfg(all(feature = "delta", target_arch = "aarch64"))]
pub mod delta;
#[cfg(target_arch = "aarch64")]
pub mod forest;
/// Hardware SVE2 random-forest kernels (8 lanes), compiled on Linux aarch64 and runtime-dispatched via
/// `rerail_ukl_lanes::sve2::available()`.
#[cfg(all(target_arch = "aarch64", target_os = "linux"))]
pub mod forest_sve2;
/// Portable 1-lane scalar AOT prediction kernels (`predictForest1LaneKernel`, `predictValuesForest1LaneKernel`),
/// eliminating SIMD tree-walk divergence on CPU across all architectures.
pub mod forest_scalar;
/// Hardware SVE2 delta-executor kernels (8 lanes: predicated `ld1w`/`st1w` gathers/scatters, masked
/// loads/stores, `cnt z.s`), compiled on Linux aarch64 where non-streaming SVE2 exists (zero macOS
/// compile cost) and runtime-dispatched via `rerail_ukl_lanes::sve2::available()`.
#[cfg(all(feature = "delta", target_arch = "aarch64", target_os = "linux"))]
pub mod delta_sve2;
#[cfg(all(feature = "delta", target_arch = "x86_64"))]
pub mod delta_avx2;
#[cfg(target_arch = "x86_64")]
pub mod forest_avx2;
#[cfg(all(feature = "delta", target_arch = "x86_64"))]
pub mod delta_avx512;
#[cfg(target_arch = "x86_64")]
pub mod forest_avx512;
#[cfg(all(feature = "delta", target_arch = "wasm32"))]
pub mod delta_wasm;
/// `label_parents` and `label_leaves` on x86-64: AVX2 at 8 lanes, AVX-512 at 16 (a register each),
/// run where the processor has them (`x86::avx2`, `x86::avx512`).
#[cfg(target_arch = "x86_64")]
pub mod label_parents_avx2_w8;
#[cfg(target_arch = "x86_64")]
pub mod label_parents_avx512_w16;
#[cfg(target_arch = "x86_64")]
pub mod label_leaves_avx2_w8;
#[cfg(target_arch = "x86_64")]
pub mod label_leaves_avx512_w16;
/// `label_parents` and `label_leaves` on wasm's 128-bit SIMD at 8 lanes (the browser's / WASI build).
#[cfg(target_arch = "wasm32")]
pub mod label_parents_wasm_w8;
#[cfg(target_arch = "wasm32")]
pub mod label_leaves_wasm_w8;
/// x86-64's operations of the generator's vector Rust (rerail-ukl-vec's `rs::Target::Avx2` and `Avx512`, decision
/// 0747): NEON's names at AVX2's 8 lanes and AVX-512's 16, rerail-ukl-lanes' with the kernels' preludes there.
#[cfg(target_arch = "x86_64")]
pub use rerail_ukl_lanes::x86;
#[cfg(target_arch = "aarch64")]
pub use rerail_ukl_lanes::sve2;
pub mod lanes;
pub mod stage_prof;
mod sources;
#[cfg(test)]
mod sort_merge_spike;

pub use sources::*;

/// A group's launch, as a kernel's Rust reads it: its group's position, its threads' (each dimension's), and the
/// groups'.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Launch {
    pub group: [u32; 3],
    pub block: [u32; 3],
    pub groups: [u32; 3],
}

/// A kernel's Rust: one group's threads. `argv` holds the address of each argument's bytes (a buffer's: of its
/// address), then the shim's two past them: the groups' counts (none: null) and their first's position.
pub type Kernel = unsafe fn(*const *const u8, &Launch);

/// Kernel `k` over `groups` groups of `block` threads (1-D), `argv` its arguments (each the address of its bytes).
///
/// Phase 5 (E12): large launches (`groups >= 256` on non-WASM hosts) fan workgroups across CPU cores via
/// `std::thread::scope`, matching `compute_kernel_cpu`'s independent-workgroup execution model while keeping
/// zero thread-spawn overhead for small grids.
///
/// # Safety
///
/// `argv` holds `k`'s arguments, its buffers as large as the launch reads and writes, and `k`'s workgroups are
/// safe to run concurrently across threads (as UKL GPU workgroups are).
pub unsafe fn launch(k: Kernel, argv: &[*const u8], groups: u32, block: u32) {
    #[cfg(not(target_arch = "wasm32"))]
    if groups >= 256 {
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min((groups / 128) as usize);
        if threads > 1 {
            let ptr = argv.as_ptr() as usize;
            let chunk = groups.div_ceil(threads as u32);
            std::thread::scope(|s| {
                for t in 0..threads as u32 {
                    let lo = t.saturating_mul(chunk);
                    let hi = (lo.saturating_add(chunk)).min(groups);
                    if lo >= hi {
                        break;
                    }
                    s.spawn(move || {
                        let ap = ptr as *const *const u8;
                        for g in lo..hi {
                            let l = Launch { group: [g, 0, 0], block: [block, 1, 1], groups: [groups, 1, 1] };
                            unsafe { k(ap, &l) };
                        }
                    });
                }
            });
            return;
        }
    }
    for g in 0..groups {
        let l = Launch { group: [g, 0, 0], block: [block, 1, 1], groups: [groups, 1, 1] };
        unsafe { k(argv.as_ptr(), &l) };
    }
}

/// A program's digest: FNV-1a over its defines (each `#define NAME VALUE` and a newline, as the preprocessor reads
/// them) and then its text, so a text with its defines written at its top has the digest of the text and defines.
pub fn digest(text: &str, defines: &[(&str, &str)]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut eat = |b: &[u8]| {
        for &x in b {
            h = (h ^ u64::from(x)).wrapping_mul(0x0100_0000_01b3);
        }
    };
    for (n, v) in defines {
        eat(format!("#define {n} {v}\n").as_bytes());
    }
    eat(text.as_bytes());
    h
}

/// The join program's kernel (decision 0674: its chain's driver), which never runs on the CPU: its Rust was deleted
/// (decision 0724, setfix's classes are the CPU's joins), and its UKL's build never runs in its place. Every other
/// kernel runs its Rust where it has it, else its UKL.
pub const JOIN_KERNELS: [&str; 1] = ["join_run"];

/// Whether `text`, specialized by `defines`, is the join program (`JOIN_PROGRAM` defined, its kernels compiled).
pub fn is_join_program(text: &str, defines: &[(&str, &str)]) -> bool {
    (defines.iter().any(|(n, _)| *n == "JOIN_PROGRAM") || text.contains("#define JOIN_PROGRAM ")) && text.contains(", join_run,")
}

/// The CPU device's group on this processor: the width of the delta programs' Rust it runs (decision 0747). 16 lanes
/// on x86-64 with AVX-512 (`delta_avx512`), else 8: aarch64's NEON (`delta`) and x86-64's AVX2 (`delta_avx2`). A
/// processor with none of them has no delta Rust, and the device refuses its programs (`kernels`).
pub fn cpu_group() -> u32 {
    #[cfg(target_arch = "x86_64")]
    if x86::avx512() {
        return 16;
    }
    8
}

/// The delta programs' Rust this processor runs: their digests and their kernels by digest, of the set of its
/// features (`cpu_group`'s), or none.
type DeltaSet = (&'static [u64], fn(u64) -> Vec<(&'static str, Kernel)>);
#[cfg(all(feature = "delta", target_arch = "aarch64"))]
fn delta_set() -> Option<DeltaSet> {
    #[cfg(target_os = "linux")]
    if rerail_ukl_lanes::sve2::available() {
        return Some((&delta_sve2::PROGRAMS, delta_sve2::kernels));
    }
    Some((&delta::PROGRAMS, delta::kernels))
}
#[cfg(all(feature = "delta", target_arch = "x86_64"))]
fn delta_set() -> Option<DeltaSet> {
    if x86::avx512() {
        Some((&delta_avx512::PROGRAMS, delta_avx512::kernels))
    } else if x86::avx2() {
        Some((&delta_avx2::PROGRAMS, delta_avx2::kernels))
    } else {
        None
    }
}
#[cfg(all(feature = "delta", target_arch = "wasm32"))]
fn delta_set() -> Option<DeltaSet> {
    Some((&delta_wasm::PROGRAMS, delta_wasm::kernels))
}
#[cfg(not(all(feature = "delta", any(target_arch = "aarch64", target_arch = "x86_64", target_arch = "wasm32"))))]
fn delta_set() -> Option<DeltaSet> {
    None
}

fn with_scalar_predict(mut ks: Vec<(&'static str, Kernel)>) -> Vec<(&'static str, Kernel)> {
    if ks.is_empty() {
        return ks;
    }
    let scalar = forest_scalar::kernels(forest_scalar::DIGEST);
    for (name, f) in &mut ks {
        if let Some(&(_, sf)) = scalar.iter().find(|(sn, _)| sn == name) {
            *f = sf;
        }
    }
    ks
}

#[cfg(target_arch = "aarch64")]
fn forest_kernels(d: u64) -> Vec<(&'static str, Kernel)> {
    #[cfg(target_os = "linux")]
    if rerail_ukl_lanes::sve2::available() {
        return with_scalar_predict(forest_sve2::kernels(d));
    }
    with_scalar_predict(forest::kernels(d))
}
#[cfg(target_arch = "x86_64")]
fn forest_kernels(d: u64) -> Vec<(&'static str, Kernel)> {
    // Dispatch by program digest: w=16 runs AVX-512 on AVX-512 CPUs, w=8 runs AVX2.
    if x86::avx512() && d == forest_avx512::DIGEST {
        return with_scalar_predict(forest_avx512::kernels(d));
    }
    if x86::avx2() && d == forest_avx2::DIGEST {
        return with_scalar_predict(forest_avx2::kernels(d));
    }
    Vec::new()
}
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
fn forest_kernels(_d: u64) -> Vec<(&'static str, Kernel)> {
    Vec::new()
}

/// Whether `text` is a delta operations' program for the CPU's groups (rerail-delta-device's `program_text` for groups
/// of one SIMD group: its threads defined at its top).
pub fn is_cpu_delta_program(text: &str) -> bool {
    text.starts_with("#define DELTA_TG ")
}

/// The kernels of the program `text` (specialized by `defines`) that run as Rust on this processor: each its name
/// and Rust. None where no kernel here was written from that text and those defines.
///
/// The join program is an error here (decision 0724: it has no Rust, and its UKL's build never runs on the CPU).
/// So is a delta program for the CPU's groups (`is_cpu_delta_program`) that is not one `delta` was written from, where
/// `delta` is Rust.
pub fn kernels(text: &str, defines: &[(&str, &str)]) -> Result<Vec<(&'static str, Kernel)>, String> {
    if is_join_program(text, defines) {
        return Err("the join program does not run on the CPU (decision 0724: setfix's classes are the CPU's joins)".to_owned());
    }
    let d = digest(text, defines);
    let mut out: Vec<(&'static str, Kernel)> = Vec::new();
    #[cfg(target_arch = "aarch64")]
    if d == LABEL_PASSES_16 {
        if rerail_ukl_lanes::sve2::available() {
            out.push(("label_parents", label_parents_sve2_w8::label_parents_w8));
            out.push(("label_leaves", label_leaves_sve2_w8::label_leaves_w8));
        } else {
            out.push(("label_parents", label_parents_w8::label_parents_w8));
            out.push(("label_leaves", label_leaves_w8::label_leaves_w8));
        }
    }
    #[cfg(target_arch = "x86_64")]
    if d == LABEL_PASSES_16 {
        // Post-E11 live EPYC 9R45 measurement: AVX-512 w16 jumped 3.56x (55.5 -> 197.2 Mnodes/s on
        // records), beating AVX2 w8 (158.6 Mnodes/s), so AVX-512 w16 is preferred again on AVX-512 CPUs.
        if x86::avx512() {
            out.push(("label_parents", label_parents_avx512_w16::label_parents_w16));
            out.push(("label_leaves", label_leaves_avx512_w16::label_leaves_w16));
        } else if x86::avx2() {
            out.push(("label_parents", label_parents_avx2_w8::label_parents_w8));
            out.push(("label_leaves", label_leaves_avx2_w8::label_leaves_w8));
        }
    }
    #[cfg(target_arch = "wasm32")]
    if d == LABEL_PASSES_16 {
        out.push(("label_parents", label_parents_wasm_w8::label_parents_w8));
        out.push(("label_leaves", label_leaves_wasm_w8::label_leaves_w8));
    }
    if let Some((programs, kernels)) = delta_set()
        && programs.contains(&d)
    {
        out.extend(kernels(d));
    } else if is_cpu_delta_program(text) {
        return Err(format!(
            "a delta program whose Rust (rerail_ukl_rust::delta, delta_avx2, delta_avx512 or delta_wasm, of this \
             processor's features: decisions 0747, 0753) was not written from this source (digest {d:#018x}): \
             write it again (UKL_RS_WRITE=1 cargo test -p rerail-delta-device the_cpu_programs_rust). Its UKL's build \
             is not run in the Rust's place."
        ));
    }
    out.extend(forest_kernels(d));
    Ok(out)
}

#[cfg(test)]
mod tests {
    /// A program's defines are its text's top lines to the digest: the text the tests write the kernels from (the
    /// define written in it) and the engine's (the define given) are one program.
    #[test]
    fn a_define_given_is_a_define_written() {
        let text = "UKL_CONSTANT_U32(tape_format)\nkernel text\n";
        assert_eq!(super::digest(text, &[("UKL_CONSTANT_0", "16")]), super::digest(&format!("#define UKL_CONSTANT_0 16\n{text}"), &[]));
        assert_ne!(super::digest(text, &[("UKL_CONSTANT_0", "15")]), super::digest(text, &[("UKL_CONSTANT_0", "16")]));
    }

    /// The join program is refused on the CPU (decision 0724): no Rust, and its UKL's build does not run.
    #[test]
    fn the_join_program_is_refused() {
        let text = "#define JOIN_PROGRAM 1\nUKL_DEFINE_KERNEL(join, join_run, ...)\n";
        let e = super::kernels(text, &[]).unwrap_err();
        assert!(e.contains("does not run on the CPU"), "{e}");
        // The same source without `JOIN_PROGRAM` compiles none of those kernels.
        assert!(super::kernels("UKL_DEFINE_KERNEL(join, join_run, ...)\n", &[]).unwrap().is_empty());
    }

    #[test]
    fn another_program_has_no_rust() {
        assert!(super::kernels("kernel text", &[("UKL_CONSTANT_0", "16")]).unwrap().is_empty());
    }

    /// On wasm32, `delta_wasm` is wired into `delta_set` and executes a real delta kernel (`square_map_items` +
    /// `square_map`) using 128-bit WASM SIMD over the full `DeltaTab`/`UKL_BLOCKS` ABI.
    #[cfg(all(feature = "delta", target_arch = "wasm32"))]
    #[test]
    fn delta_wasm_programs_are_registered_and_run() {
        let (programs, lookup) = super::delta_set().expect("delta_wasm on wasm32");
        assert!(!programs.is_empty(), "delta_wasm programs registered");
        let (sq_items, sq_map) = programs
            .iter()
            .copied()
            .find_map(|d| {
                let ks = lookup(d);
                let items = ks.iter().find(|(n, _)| *n == "square_map_items").map(|(_, f)| *f)?;
                let map = ks.iter().find(|(n, _)| *n == "square_map").map(|(_, f)| *f)?;
                Some((items, map))
            })
            .expect("square_map in delta_wasm");
        // Run `square_map_items` and `square_map` on 16 signed 64-bit values through `DeltaTab` + `UKL_BLOCKS`.
        const BODY_AT: usize = rerail_delta_core::block::BODY_AT;
        const N: usize = 16;
        let mut src_blk = vec![0u8; BODY_AT + 16 + 8 * N];
        let mut dst_blk = vec![0u8; BODY_AT + 16 + 8 * N];
        src_blk[BODY_AT + 8..BODY_AT + 16].copy_from_slice(&(N as u64).to_le_bytes());
        for i in 0..N {
            let v: i64 = (i as i64) - 5;
            src_blk[BODY_AT + 16 + 8 * i..BODY_AT + 24 + 8 * i].copy_from_slice(&v.to_le_bytes());
        }
        // Descriptor table: 2 rows (id=1 -> desc=10, off=0; id=2 -> desc=20, off=0).
        let mut tab = vec![0u8; 8 + 2 * 32];
        tab[0..8].copy_from_slice(&2u64.to_le_bytes());
        let put_row = |buf: &mut [u8], idx: usize, id: u32, desc: u32, len: u64| {
            let at = 8 + idx * 32;
            buf[at..at + 4].copy_from_slice(&id.to_le_bytes());
            buf[at + 16..at + 24].copy_from_slice(&(u64::from(desc) << 32).to_le_bytes());
            buf[at + 24..at + 32].copy_from_slice(&len.to_le_bytes());
        };
        put_row(&mut tab, 0, 1, 10, src_blk.len() as u64);
        put_row(&mut tab, 1, 2, 20, dst_blk.len() as u64);
        let slots = [1u32, 2u32];
        let params = [0u8; 16];
        #[repr(C)]
        struct PhaseP { k: u32, group: u32, w: u32, ns: u32, ps: u32, pad: u32 }
        let ph = PhaseP { k: 0, group: 0, w: 1, ns: 2, ps: 16, pad: 0 };
        // Single-instance state buffer: meter (4*30+2 = 122, aligned to 128) + ctl (6*32 = 192) + wide (4+32 = 36).
        let mut state = vec![0u32; 512];
        let meter_ptr = state.as_mut_ptr();
        let ctl_ptr = unsafe { state.as_mut_ptr().add(128) };
        // Capacities for slots 0 and 1 in meter, and `ctl[DELTA_GO_AT + 0] = 1`.
        state[0] = src_blk.len() as u32;
        state[1] = dst_blk.len() as u32;
        state[128 + 32] = 1;
        let mut blkd = [0u32; 40];
        blkd[0] = 10;
        blkd[2] = 20;
        let tab_p = tab.as_ptr();
        let slots_p = slots.as_ptr().cast::<u8>();
        let params_p = params.as_ptr();
        let ctl_p = ctl_ptr.cast::<u8>().cast_const();
        let meter_p = meter_ptr.cast::<u8>().cast_const();
        let mut blk_ptrs = [core::ptr::null::<u8>(); 20];
        blk_ptrs[0] = src_blk.as_ptr();
        blk_ptrs[1] = dst_blk.as_mut_ptr().cast_const();
        let blkd_p = blkd.as_ptr().cast::<u8>();
        let (counts, first): (*const u32, u32) = (core::ptr::null(), 0);
        let p = |x: &*const u8| (&raw const *x).cast::<u8>();
        let mut argv = vec![
            p(&tab_p),
            p(&slots_p),
            p(&params_p),
            (&raw const ph).cast::<u8>(),
            p(&ctl_p),
            p(&meter_p),
        ];
        argv.extend(blk_ptrs.iter().map(p));
        argv.extend([p(&blkd_p), (&raw const counts).cast::<u8>(), (&raw const first).cast::<u8>()]);
        unsafe {
            super::launch(sq_items, &argv, 1, 8);
            assert_eq!(state[128], N as u32, "square_map_items count");
            let groups = state[128 + 2 * 32];
            assert_eq!(groups, 2, "16 items / 8 lanes = 2 groups");
            super::launch(sq_map, &argv, groups, 8);
        }
        let out_n = u64::from_le_bytes(dst_blk[BODY_AT + 8..BODY_AT + 16].try_into().unwrap());
        assert_eq!(out_n, N as u64);
        for i in 0..N {
            let v: i64 = (i as i64) - 5;
            let got = i64::from_le_bytes(dst_blk[BODY_AT + 16 + 8 * i..BODY_AT + 24 + 8 * i].try_into().unwrap());
            assert_eq!(got, v * v, "item {i}");
        }
    }
}
