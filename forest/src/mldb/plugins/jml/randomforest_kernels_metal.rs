//! randomforest_kernels_metal.cc and randomforest_kernels_metal.h, in Rust.
//!
//! Jeremy Barnes, 8 September 2021. Copyright (c) 2021 Jeremy Barnes. This file is part of MLDB. Copyright 2016
//! mldb.ai inc. Apache-2.0 (see the LICENSE at `forest/src/mldb/`).
//!
//! Kernels for the random forest algorithm, on Metal: the `randomforest_kernels` library. Upstream registered a
//! generator that loaded a prebuilt `randomforest_metal.metallib` (or compiled the source file); here the build
//! step preprocesses `randomforest_kernels_ukl.h` through the Metal shim, and the library is compiled from that
//! source on the shared device (`gpu::shared`) the first time it is asked for, once per process. Its functions,
//! with their pipeline states and reflected arguments, are made once each.

use crate::compute_kernel_grid::{GridComputeKernelSpecialization, GridComputeKernelTemplate};
use crate::device::{ComputeFunction, ComputeFunctionLibrary};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// The kernels' Metal source, as the build step preprocessed it.
#[cfg(target_os = "macos")]
pub const SOURCE: &str = include_str!(concat!(env!("OUT_DIR"), "/randomforest_kernels.metal"));

/// The kernels for a backend other than Metal (CUDA, OpenCL, the CPU): the UKL source, carried in the binary, preprocessed in-process
/// through the backend's shim (`rerail-ukl`), as its compiler takes it.
pub fn ukl_source(preprocess: rerail_ukl::Preprocess) -> Result<String, String> {
    const ROOT: &str = "/<forest>";
    const MAIN: &str = "mldb/plugins/jml/randomforest_kernels_ukl.h";
    const COMMON: &str = "mldb/plugins/jml/randomforest_kernels_common.h";
    preprocess
        .dir(ROOT)
        .file(format!("{ROOT}/{MAIN}"), include_str!("randomforest_kernels_ukl.h"))
        .file(format!("{ROOT}/{COMMON}"), include_str!("randomforest_kernels_common.h"))
        .run(&format!("{ROOT}/{MAIN}"))
        .map_err(|e| e.to_string())
}

/// The library's name in the registry.
pub const LIBRARY_NAME: &str = "randomforest_kernels";

/// The kernels as static declarations (decision 0731): each `UKL_DEFINE_KERNEL`'s rows and each
/// `UKL_REFLECT_STRUCT`'s fields, as the build step read them from `randomforest_kernels_ukl.h`, in its order.
pub mod declared {
    include!(concat!(env!("OUT_DIR"), "/randomforest_kernels_declared.rs"));
}

static KERNEL_CACHE: OnceLock<Mutex<HashMap<String, &'static GridComputeKernelSpecialization>>> = OnceLock::new();

/// Whether kernel `name` has already been resolved and cached on the shared device.
pub fn kernel_cached(name: &str) -> bool {
    KERNEL_CACHE.get().is_some_and(|ks| ks.lock().unwrap().contains_key(name))
}

/// Kernel `name` (its function's name), its template made from its declared rows and specialized against its
/// function on the shared device (once).
pub fn kernel(name: &str) -> Result<&'static GridComputeKernelSpecialization, String> {
    let mut ks = KERNEL_CACHE.get_or_init(Default::default).lock().unwrap();
    if let Some(k) = ks.get(name) {
        return Ok(k);
    }
    let d = declared::KERNELS.iter().find(|k| k.name == name).ok_or_else(|| format!("no kernel {name} is declared"))?;
    let t = GridComputeKernelTemplate::from_declared(d, declared::STRUCTS)?;
    let k: &'static GridComputeKernelSpecialization = Box::leak(Box::new(GridComputeKernelSpecialization::new(&t, function(name)?)?));
    ks.insert(name.to_string(), k);
    Ok(k)
}

/// Single-file UKL source of the random forest kernels (with `randomforest_kernels_common.h` inlined),
/// used by the CPU `rerail-ukl-vec` JIT and `rerail-ukl-rust` AOT digest lookup.
pub fn ukl_inline_text() -> String {
    include_str!("randomforest_kernels_ukl.h").replace(
        "#include \"mldb/plugins/jml/randomforest_kernels_common.h\"",
        include_str!("randomforest_kernels_common.h"),
    )
}

/// Single-file UKL source of the random forest kernels specialized for CPU SIMD width `w` (8 on NEON/AVX2,
/// 16 on AVX-512), used by both the `rerail-ukl-vec` CPU JIT and `rerail-ukl-rust` CPU AOT digest lookup.
pub fn ukl_cpu_text(w: u32) -> String {
    format!("#define UKL_SIMD_WIDTH {w}u\n{}", ukl_inline_text())
}

/// The CPU SIMD group width for random-forest kernels: 16 lanes on x86-64 AVX-512 and Apple M4/M5
/// 512-bit Streaming SVE2, 8 lanes on NEON/SVE2/AVX2. Set `RERAIL_FOREST_SIMD_W=8` to A/B benchmark
/// 8-lane NEON/AVX2 against 16-lane SME2/AVX-512.
pub fn forest_cpu_group() -> u32 {
    rerail_ukl_rust::forest_cpu_group()
}

/// The kernels' library, compiled on the shared device the first time it is asked for.
pub fn library() -> Result<&'static ComputeFunctionLibrary, String> {
    static LIB: OnceLock<Result<ComputeFunctionLibrary, String>> = OnceLock::new();
    LIB.get_or_init(|| {
        use rerail_gpu::Preprocessing;
        let shared = crate::gpu::shared::get().ok_or("no device")?;
        if rerail_gpu::vec::on(&shared.device) {
            let text = ukl_cpu_text(forest_cpu_group());
            let rust = !std::env::var("RERAIL_CPU_RUST").is_ok_and(|v| v == "0");
            let lib = rerail_gpu::vec::library("randomforest_kernels", "/<forest>/randomforest_kernels_ukl.h", &text, &[])?;
            return if rust { lib.with_rust(&text, &[]) } else { Ok(lib) };
        }
        #[cfg(target_os = "macos")]
        let source = if shared.device.metal().is_some() { SOURCE.to_string() } else { ukl_source(shared.device.preprocess())? };
        #[cfg(not(target_os = "macos"))]
        let source = ukl_source(shared.device.preprocess())?;
        ComputeFunctionLibrary::compile_from_source(&shared.device, &source, "randomforest_kernels_ukl.h")
    })
    .as_ref()
    .map_err(Clone::clone)
}

/// The library's function `name`, with its pipeline state and arguments (made once).
pub fn function(name: &str) -> Result<&'static ComputeFunction, String> {
    static FNS: OnceLock<Mutex<HashMap<String, &'static ComputeFunction>>> = OnceLock::new();
    let mut fns = FNS.get_or_init(Default::default).lock().unwrap();
    if let Some(f) = fns.get(name) {
        return Ok(f);
    }
    let shared = crate::gpu::shared::get().ok_or("no Metal device")?;
    let f: &'static ComputeFunction = Box::leak(Box::new(library()?.get_function(&shared.device, name)?));
    fns.insert(name.to_string(), f);
    Ok(f)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::device::{GridComputeFunctionArgumentDisposition as D, KernelBaseType};

    /// Every kernel of the trainer compiles from the one C source, through its backend's shim, on this device; their
    /// arguments reflect as the grid registrations bind them (buffers by name, the `args` structures by member,
    /// threadgroup memory).
    #[test]
    fn forest_kernels_compile_and_reflect() {
        if crate::gpu::shared::get().is_none() {
            eprintln!("no {} device: skipped", crate::device::backend());
            return;
        }
        for name in declared::KERNELS.iter().map(|k| k.name) {
            let f = function(name).unwrap_or_else(|e| panic!("{e}"));
            #[cfg(target_os = "macos")]
            if let Some(f) = f.metal() {
                assert!(f.compute_pipeline_state.max_total_threads_per_threadgroup() > 0, "{name}");
            }
            assert!(!f.get_argument_info().is_empty(), "{name}");
        }
        let tf = function("testFeatureKernel").unwrap();
        let arg = |n: &str| tf.get_argument_info().iter().find(|a| a.name == n).unwrap_or_else(|| panic!("testFeatureKernel: no {n}: {:?}", tf.get_argument_info().iter().map(|a| &a.name).collect::<Vec<_>>()));
        let args = arg("args");
        assert_eq!(args.disposition, D::Buffer);
        assert_eq!(args.ty.base_type.field("numRows").map(|f| f.offset), Some(0));
        assert_eq!(args.ty.base_type.field("maxLocalBuckets").map(|f| f.offset), Some(4));
        assert_eq!(arg("w").disposition, D::Threadgroup);
        let pb = arg("partitionBuckets");
        assert_eq!(pb.ty.base_type.width(), 12, "W32 on the device");
        assert!(matches!(&arg("decodedRows").ty.base_type, KernelBaseType::Basic { ty, .. } if ty.name == "f32"));
        assert_eq!(arg("decodedRows").ty.dims, 1);
    }

    /// The production random-forest UKL kernels compiled ahead-of-time to SIMD Rust (`rerail-ukl-rust`'s `forest`,
    /// `forest_avx2`, and `forest_avx512`) for NEON (8 lanes), AVX2 (8 lanes), and AVX-512 (16 lanes).
    /// `UKL_RS_WRITE=1 cargo test -p rerail-forest --lib the_forest_kernels_rust` writes them again.
    #[test]
    fn the_forest_kernels_rust_is_the_checked_in_one() {
        use rerail_ukl_vec::rs::Target;
        const AOT_KERNELS: &[&str] = &[
            "decompressRowsKernel",
            "predictForest1LaneKernel",
            "predictValuesForest1LaneKernel",
            "predictForestKernel",
            "predictValuesForestKernel",
            "numericBucketsKernel",
            "markCodesKernel",
            "categoricalBucketsKernel",
            "rowBucketsKernel",
            "packBucketsKernel",
            "bagRowsBatchKernel",
            "initBatchTreesKernel",
            "testFeatureBatchKernel",
            "rootWeightsBatchKernel",
            "getPartitionSplitsOrdinalBatchKernel",
            "getPartitionSplitsSubsetBatchKernel",
            "bestSplitAndAssignBatchKernel",
            "clearBucketsBatchKernel",
            "updatePartitionNumbersBatchKernel",
            "updateBucketsBatchKernel",
            "fixupBucketsBatchKernel",
            "copyContinuationBatchKernel",
            "countFlatTreesBatchKernel",
            "scanFlatTreesKernel",
            "emitFlatTreesBatchKernel",
        ];
        const SCALAR_PREDICT_KERNELS: &[&str] = &[
            "predictForest1LaneKernel",
            "predictValuesForest1LaneKernel",
        ];
        let write = std::env::var_os("UKL_RS_WRITE").is_some();
        for (target, module, w, kernels) in [
            (Target::Neon, "forest", 8u32, AOT_KERNELS),
            (Target::Neon, "forest_neon_w16", 16u32, AOT_KERNELS),
            (Target::Sve2, "forest_sve2", 8u32, AOT_KERNELS),
            (Target::Avx2, "forest_avx2", 8u32, AOT_KERNELS),
            (Target::Avx512, "forest_avx512", 16u32, AOT_KERNELS),
            (Target::Scalar, "forest_scalar", 1u32, SCALAR_PREDICT_KERNELS),
        ] {
            let dir = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")).join("../native/crates/ukl_rust/src").join(module);
            let text = ukl_cpu_text(w);
            assert_eq!(
                rerail_ukl_vec::delta_digest(&text),
                rerail_ukl_rust::digest(&text, &[]),
                "the digest the files name the forest program by is the one its device finds it by"
            );
            let files = rerail_ukl_vec::forest_files("/<forest>/randomforest_kernels_ukl.h", &text, w, target, kernels)
                .unwrap_or_else(|e| panic!("{module}: {}", e.0));
            if write {
                std::fs::create_dir_all(&dir).unwrap();
                for e in std::fs::read_dir(&dir).unwrap() {
                    let p = e.unwrap().path();
                    if !files.iter().any(|(f, _)| p.file_name().is_some_and(|n| n == f.as_str())) {
                        std::fs::remove_file(&p).unwrap();
                    }
                }
                for (f, content) in &files {
                    if std::fs::read_to_string(dir.join(f)).ok().as_deref() != Some(content.as_str()) {
                        std::fs::write(dir.join(f), content).unwrap();
                    }
                }
            }
            let stale: Vec<&str> = files
                .iter()
                .filter(|(f, content)| std::fs::read_to_string(dir.join(f)).ok().as_deref() != Some(content.as_str()))
                .map(|(f, _)| f.as_str())
                .collect();
            assert!(stale.is_empty(), "{} is not the forest kernels' Rust (UKL_RS_WRITE=1 writes it): {stale:?}", dir.display());
            let extra: Vec<String> = std::fs::read_dir(&dir)
                .unwrap()
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .filter(|n| !files.iter().any(|(f, _)| f == n))
                .collect();
            assert!(extra.is_empty(), "{}: files no forest kernel has (UKL_RS_WRITE=1 removes them): {extra:?}", dir.display());
        }
        // 512-bit Streaming SVE2 (w=16) AOT C kernels for Apple M4/M5 (`forest_sme2`).
        {
            let dir = &std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")).join("../native/crates/ukl_rust/src/forest_sme2");
            let text = ukl_cpu_text(16);
            assert_eq!(rerail_ukl_vec::delta_digest(&text), rerail_ukl_rust::digest(&text, &[]));
            let files = rerail_ukl_vec::sme2_c::forest_sme2_files("/<forest>/randomforest_kernels_ukl.h", &text, AOT_KERNELS)
                .unwrap_or_else(|e| panic!("forest_sme2: {}", e.0));
            if write {
                std::fs::create_dir_all(dir).unwrap();
                for e in std::fs::read_dir(dir).unwrap() {
                    let p = e.unwrap().path();
                    if !files.iter().any(|(f, _)| p.file_name().is_some_and(|n| n == f.as_str())) {
                        std::fs::remove_file(&p).unwrap();
                    }
                }
                for (f, content) in &files {
                    if std::fs::read_to_string(dir.join(f)).ok().as_deref() != Some(content.as_str()) {
                        std::fs::write(dir.join(f), content).unwrap();
                    }
                }
            }
            let stale: Vec<&str> = files
                .iter()
                .filter(|(f, content)| std::fs::read_to_string(dir.join(f)).ok().as_deref() != Some(content.as_str()))
                .map(|(f, _)| f.as_str())
                .collect();
            assert!(stale.is_empty(), "{} is not the forest SME2 kernels (UKL_RS_WRITE=1 writes it): {stale:?}", dir.display());
        }
    }
}
