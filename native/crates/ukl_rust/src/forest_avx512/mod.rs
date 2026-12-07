//! Random-forest UKL kernels as AOT SIMD Rust (16 lanes, Avx512), written by `rerail-forest`'s tests: do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-forest the_forest_kernels_rust` writes them again.

use crate::Kernel;

mod shared;
mod shared_1;
mod shared_2;
mod shared_3;
mod shared_4;
mod shared_5;
mod shared_6;
mod shared_7;
mod shared_8;
mod shared_9;
mod shared_10;
mod decompressRowsKernel;
mod predictForest1LaneKernel;
mod predictValuesForest1LaneKernel;
mod predictForestKernel;
mod predictValuesForestKernel;
mod numericBucketsKernel;
mod markCodesKernel;
mod categoricalBucketsKernel;
mod rowBucketsKernel;
mod packBucketsKernel;
mod bagRowsBatchKernel;
mod initBatchTreesKernel;
mod testFeatureBatchKernel;
mod rootWeightsBatchKernel;
mod getPartitionSplitsOrdinalBatchKernel;
mod getPartitionSplitsSubsetBatchKernel;
mod bestSplitAndAssignBatchKernel;
mod clearBucketsBatchKernel;
mod updatePartitionNumbersBatchKernel;
mod updateBucketsBatchKernel;
mod fixupBucketsBatchKernel;
mod copyContinuationBatchKernel;
mod countFlatTreesBatchKernel;
mod scanFlatTreesKernel;
mod emitFlatTreesBatchKernel;

/// The digest (`crate::digest` of `ukl_cpu_text(16)`, no defines) these kernels were written from.
pub const DIGEST: u64 = 0x078ec532ca6007f6;

/// The forest kernels of digest `d`, each its name and Rust; none for another.
pub fn kernels(d: u64) -> Vec<(&'static str, Kernel)> {
    if d == DIGEST {
        vec![
            ("decompressRowsKernel", decompressRowsKernel::decompressRowsKernel_w16 as Kernel),
            ("predictForest1LaneKernel", predictForest1LaneKernel::predictForest1LaneKernel_w16 as Kernel),
            ("predictValuesForest1LaneKernel", predictValuesForest1LaneKernel::predictValuesForest1LaneKernel_w16 as Kernel),
            ("predictForestKernel", predictForestKernel::predictForestKernel_w16 as Kernel),
            ("predictValuesForestKernel", predictValuesForestKernel::predictValuesForestKernel_w16 as Kernel),
            ("numericBucketsKernel", numericBucketsKernel::numericBucketsKernel_w16 as Kernel),
            ("markCodesKernel", markCodesKernel::markCodesKernel_w16 as Kernel),
            ("categoricalBucketsKernel", categoricalBucketsKernel::categoricalBucketsKernel_w16 as Kernel),
            ("rowBucketsKernel", rowBucketsKernel::rowBucketsKernel_w16 as Kernel),
            ("packBucketsKernel", packBucketsKernel::packBucketsKernel_w16 as Kernel),
            ("bagRowsBatchKernel", bagRowsBatchKernel::bagRowsBatchKernel_w16 as Kernel),
            ("initBatchTreesKernel", initBatchTreesKernel::initBatchTreesKernel_w16 as Kernel),
            ("testFeatureBatchKernel", testFeatureBatchKernel::testFeatureBatchKernel_w16 as Kernel),
            ("rootWeightsBatchKernel", rootWeightsBatchKernel::rootWeightsBatchKernel_w16 as Kernel),
            ("getPartitionSplitsOrdinalBatchKernel", getPartitionSplitsOrdinalBatchKernel::getPartitionSplitsOrdinalBatchKernel_w16 as Kernel),
            ("getPartitionSplitsSubsetBatchKernel", getPartitionSplitsSubsetBatchKernel::getPartitionSplitsSubsetBatchKernel_w16 as Kernel),
            ("bestSplitAndAssignBatchKernel", bestSplitAndAssignBatchKernel::bestSplitAndAssignBatchKernel_w16 as Kernel),
            ("clearBucketsBatchKernel", clearBucketsBatchKernel::clearBucketsBatchKernel_w16 as Kernel),
            ("updatePartitionNumbersBatchKernel", updatePartitionNumbersBatchKernel::updatePartitionNumbersBatchKernel_w16 as Kernel),
            ("updateBucketsBatchKernel", updateBucketsBatchKernel::updateBucketsBatchKernel_w16 as Kernel),
            ("fixupBucketsBatchKernel", fixupBucketsBatchKernel::fixupBucketsBatchKernel_w16 as Kernel),
            ("copyContinuationBatchKernel", copyContinuationBatchKernel::copyContinuationBatchKernel_w16 as Kernel),
            ("countFlatTreesBatchKernel", countFlatTreesBatchKernel::countFlatTreesBatchKernel_w16 as Kernel),
            ("scanFlatTreesKernel", scanFlatTreesKernel::scanFlatTreesKernel_w16 as Kernel),
            ("emitFlatTreesBatchKernel", emitFlatTreesBatchKernel::emitFlatTreesBatchKernel_w16 as Kernel),
        ]
    } else {
        Vec::new()
    }
}
