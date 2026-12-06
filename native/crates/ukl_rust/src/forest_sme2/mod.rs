//! Random-forest UKL kernels as 512-bit Streaming SVE2 (w=16) AOT C (`forest_sme2.c`),
//! written by `rerail-forest`'s tests: do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-forest the_forest_kernels_rust` writes them again.
#![allow(non_snake_case)]

use crate::{Kernel, Launch};

unsafe extern "C" {
    fn decompressRowsKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn predictForest1LaneKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn predictValuesForest1LaneKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn predictForestKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn predictValuesForestKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn numericBucketsKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn markCodesKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn categoricalBucketsKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn rowBucketsKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn packBucketsKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn bagRowsBatchKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn initBatchTreesKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn testFeatureBatchKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn rootWeightsBatchKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn getPartitionSplitsOrdinalBatchKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn getPartitionSplitsSubsetBatchKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn bestSplitAndAssignBatchKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn clearBucketsBatchKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn updatePartitionNumbersBatchKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn updateBucketsBatchKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn fixupBucketsBatchKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn copyContinuationBatchKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn countFlatTreesBatchKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn scanFlatTreesKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
    fn emitFlatTreesBatchKernel_sme2_w16(argv: *const *const u8, l: *const Launch);
}

unsafe fn decompressRowsKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { decompressRowsKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn predictForest1LaneKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { predictForest1LaneKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn predictValuesForest1LaneKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { predictValuesForest1LaneKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn predictForestKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { predictForestKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn predictValuesForestKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { predictValuesForestKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn numericBucketsKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { numericBucketsKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn markCodesKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { markCodesKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn categoricalBucketsKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { categoricalBucketsKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn rowBucketsKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { rowBucketsKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn packBucketsKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { packBucketsKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn bagRowsBatchKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { bagRowsBatchKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn initBatchTreesKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { initBatchTreesKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn testFeatureBatchKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { testFeatureBatchKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn rootWeightsBatchKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { rootWeightsBatchKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn getPartitionSplitsOrdinalBatchKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { getPartitionSplitsOrdinalBatchKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn getPartitionSplitsSubsetBatchKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { getPartitionSplitsSubsetBatchKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn bestSplitAndAssignBatchKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { bestSplitAndAssignBatchKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn clearBucketsBatchKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { clearBucketsBatchKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn updatePartitionNumbersBatchKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { updatePartitionNumbersBatchKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn updateBucketsBatchKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { updateBucketsBatchKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn fixupBucketsBatchKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { fixupBucketsBatchKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn copyContinuationBatchKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { copyContinuationBatchKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn countFlatTreesBatchKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { countFlatTreesBatchKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn scanFlatTreesKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { scanFlatTreesKernel_sme2_w16(argv, l as *const Launch) }
}
unsafe fn emitFlatTreesBatchKernel_w16(argv: *const *const u8, l: &Launch) {
    unsafe { emitFlatTreesBatchKernel_sme2_w16(argv, l as *const Launch) }
}

/// The digest (`crate::digest` of `ukl_cpu_text(16)`, no defines) these kernels were written from.
pub const DIGEST: u64 = 0x078ec532ca6007f6;

/// The forest kernels of digest `d`, each its name and Streaming SVE2 entry; none for another.
pub fn kernels(d: u64) -> Vec<(&'static str, Kernel)> {
if d == DIGEST {
vec![
            ("decompressRowsKernel", decompressRowsKernel_w16 as Kernel),
            ("predictForest1LaneKernel", predictForest1LaneKernel_w16 as Kernel),
            ("predictValuesForest1LaneKernel", predictValuesForest1LaneKernel_w16 as Kernel),
            ("predictForestKernel", predictForestKernel_w16 as Kernel),
            ("predictValuesForestKernel", predictValuesForestKernel_w16 as Kernel),
            ("numericBucketsKernel", numericBucketsKernel_w16 as Kernel),
            ("markCodesKernel", markCodesKernel_w16 as Kernel),
            ("categoricalBucketsKernel", categoricalBucketsKernel_w16 as Kernel),
            ("rowBucketsKernel", rowBucketsKernel_w16 as Kernel),
            ("packBucketsKernel", packBucketsKernel_w16 as Kernel),
            ("bagRowsBatchKernel", bagRowsBatchKernel_w16 as Kernel),
            ("initBatchTreesKernel", initBatchTreesKernel_w16 as Kernel),
            ("testFeatureBatchKernel", testFeatureBatchKernel_w16 as Kernel),
            ("rootWeightsBatchKernel", rootWeightsBatchKernel_w16 as Kernel),
            ("getPartitionSplitsOrdinalBatchKernel", getPartitionSplitsOrdinalBatchKernel_w16 as Kernel),
            ("getPartitionSplitsSubsetBatchKernel", getPartitionSplitsSubsetBatchKernel_w16 as Kernel),
            ("bestSplitAndAssignBatchKernel", bestSplitAndAssignBatchKernel_w16 as Kernel),
            ("clearBucketsBatchKernel", clearBucketsBatchKernel_w16 as Kernel),
            ("updatePartitionNumbersBatchKernel", updatePartitionNumbersBatchKernel_w16 as Kernel),
            ("updateBucketsBatchKernel", updateBucketsBatchKernel_w16 as Kernel),
            ("fixupBucketsBatchKernel", fixupBucketsBatchKernel_w16 as Kernel),
            ("copyContinuationBatchKernel", copyContinuationBatchKernel_w16 as Kernel),
            ("countFlatTreesBatchKernel", countFlatTreesBatchKernel_w16 as Kernel),
            ("scanFlatTreesKernel", scanFlatTreesKernel_w16 as Kernel),
            ("emitFlatTreesBatchKernel", emitFlatTreesBatchKernel_w16 as Kernel),
]
} else {
Vec::new()
}
}
