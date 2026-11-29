//! UKL kernels the engine runs as Rust (decision 0567 step 3). Each is rerail-ukl-vec's Rust (`rs.rs`) of a kernel's
//! vector tape, checked in (rerail-ukl-vec's tests write it again and fail if it differs), with the digest of the
//! source and defines it was written from (`sources.rs`). The CPU device runs a kernel here in place of its
//! compiler's build where a program's text and defines have that digest (`kernels`), and its compiler's build
//! elsewhere: another source, another format, another processor.

#[cfg(target_arch = "aarch64")]
pub mod label_parents_w8;
#[cfg(target_arch = "aarch64")]
pub mod label_leaves_w8;
/// The delta operations' programs as the CPU device runs them (rerail-delta-device's `program_text` for its groups):
/// NEON's at 8 lanes; on x86-64 AVX2's at 8 and AVX-512's at 16, with their operations (`x86`, decision 0744).
#[cfg(target_arch = "aarch64")]
pub mod delta;
#[cfg(target_arch = "x86_64")]
pub mod delta_avx2;
#[cfg(target_arch = "x86_64")]
pub mod delta_avx512;
#[cfg(target_arch = "x86_64")]
pub mod x86;
pub mod join_program;
pub mod lanes;
pub mod stage_prof;
mod sources;
#[cfg(test)]
mod sort_merge_spike;

pub use sources::*;

/// The digests of `join_stages.uglykl` as the join program (`JOIN_PROGRAM`, decisions 0603, 0648) for views of format
/// 0 (several), 16 and 16z, on a device other than Metal (`metal_join::program_pipes`): `join_grid` and `join_phase`
/// (which runs a chain of phases too), written by hand (`join_program`), which read the views' format as the compiled reads do, so one Rust
/// for each. Not `sources.rs`, which rerail-ukl-vec's tests write: device-metal's test (`join_rust`) holds these to
/// the source.
pub const JOIN_PROGRAM: [u64; 3] = [0x8b4d73e844e8892b, 0xd482d8d5926d31f5, 0xe6e76f490343617e];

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
/// # Safety
///
/// `argv` holds `k`'s arguments, its buffers as large as the launch reads and writes.
pub unsafe fn launch(k: Kernel, argv: &[*const u8], groups: u32, block: u32) {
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

/// The join program's kernels (decision 0648): on the CPU they run only as their SIMD Rust (`join_program`), never their
/// UKL's build, until the user says otherwise. Every other kernel runs its Rust where it has it, else its UKL.
pub const JOIN_KERNELS: [&str; 2] = ["join_grid", "join_phase"];

/// Whether `text`, specialized by `defines`, is the join program (`JOIN_PROGRAM` defined, its kernels compiled).
pub fn is_join_program(text: &str, defines: &[(&str, &str)]) -> bool {
    (defines.iter().any(|(n, _)| *n == "JOIN_PROGRAM") || text.contains("#define JOIN_PROGRAM ")) && text.contains(", join_phase,")
}

/// The CPU device's group on this processor: the width of the delta programs' Rust it runs (decision 0744). 16 lanes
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
#[cfg(target_arch = "aarch64")]
fn delta_set() -> Option<DeltaSet> {
    Some((&delta::PROGRAMS, delta::kernels))
}
#[cfg(target_arch = "x86_64")]
fn delta_set() -> Option<DeltaSet> {
    if x86::avx512() {
        Some((&delta_avx512::PROGRAMS, delta_avx512::kernels))
    } else if x86::avx2() {
        Some((&delta_avx2::PROGRAMS, delta_avx2::kernels))
    } else {
        None
    }
}
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
fn delta_set() -> Option<DeltaSet> {
    None
}

/// Whether `text` is a delta operations' program for the CPU's groups (rerail-delta-device's `program_text` for groups
/// of one SIMD group: its threads defined at its top).
pub fn is_cpu_delta_program(text: &str) -> bool {
    text.starts_with("#define DELTA_TG ")
}

/// The kernels of the program `text` (specialized by `defines`) that run as Rust on this processor: each its name
/// and Rust. None where no kernel here was written from that text and those defines.
///
/// The join program whose text or defines are not the ones `join_program` was written from is an error: its UKL's build
/// never runs in the Rust's place (it is orders of magnitude slower, and nothing would say so). So is a delta program
/// for the CPU's groups (`is_cpu_delta_program`) that is not one `delta` was written from, where `delta` is Rust.
pub fn kernels(text: &str, defines: &[(&str, &str)]) -> Result<Vec<(&'static str, Kernel)>, String> {
    let d = digest(text, defines);
    let mut out: Vec<(&'static str, Kernel)> = Vec::new();
    #[cfg(target_arch = "aarch64")]
    if d == LABEL_PASSES_16 {
        out.push(("label_parents", label_parents_w8::label_parents_w8));
    }
    if let Some((programs, kernels)) = delta_set()
        && programs.contains(&d)
    {
        out.extend(kernels(d));
    } else if is_cpu_delta_program(text) {
        return Err(format!(
            "a delta program whose Rust (rerail_ukl_rust::delta, delta_avx2 or delta_avx512, of this processor's \
             features: decision 0744) was not written from this source (digest {d:#018x}): \
             write it again (UKL_RS_WRITE=1 cargo test -p rerail-delta-device the_cpu_programs_rust). Its UKL's build \
             is not run in the Rust's place."
        ));
    }
    if JOIN_PROGRAM.contains(&d) {
        out.extend([("join_grid", join_program::join_grid as Kernel), ("join_phase", join_program::join_phase)]);
    } else if is_join_program(text, defines) {
        return Err(format!(
            "the join program's Rust (rerail_ukl_rust::join_program) was not written from this source (digest {d:#018x}): \
             bring join_program to the source and JOIN_PROGRAM to its digests. Its UKL's build is not run in the Rust's place."
        ));
    }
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

    /// Another text, or the same with another define, has no kernel here: its compiler's build runs.
    /// A join program that is not the source `join_program` was written from is refused: its UKL's build does not run in
    /// the Rust's place.
    #[test]
    fn a_changed_join_program_is_refused() {
        let text = "#define JOIN_PROGRAM 1\nUKL_DEFINE_KERNEL(join, join_phase, ...)\n";
        let e = super::kernels(text, &[]).unwrap_err();
        assert!(e.contains("join_program") && e.contains("not written from this source"), "{e}");
        // The same source without `JOIN_PROGRAM` compiles none of those kernels.
        assert!(super::kernels("UKL_DEFINE_KERNEL(join, join_phase, ...)\n", &[]).unwrap().is_empty());
    }

    #[test]
    fn another_program_has_no_rust() {
        assert!(super::kernels("kernel text", &[("UKL_CONSTANT_0", "16")]).unwrap().is_empty());
    }
}
