// A tree's levels of training on the device (decision 0731): the splits of every active partition, the best of
// them, and, below the last level, the partitions renumbered, the small sides' buckets cleared, the rows moved to
// their new partitions, the small sides' buckets accumulated and the big sides' made by subtraction. Each kernel
// binds its rows to these names (randomforest_kernels_ukl.h); the last level only searches its splits.
program train_levels(levels: u32, numRows: u32, numActiveFeatures: u32, numActiveBuckets: u32,
                     treeTrainingInfo: in TreeTrainingInfo,
                     treeDepthInfo: word TreeDepthInfo,
                     bucketNumbers: in uint32_t,
                     activeFeatureList: in uint32_t,
                     featureIsOrdinal: in uint32_t,
                     bucketData: in uint32_t,
                     bucketDataOffsets: in uint32_t,
                     bucketEntryBits: in uint32_t,
                     decodedRows: in float,
                     buckets: inout W32,
                     wAll: inout W32,
                     featurePartitionSplits: inout PartitionSplit,
                     allPartitionSplits: inout IndexedPartitionSplit,
                     partitionIndexes: inout PartitionIndex,
                     partitionInfo: inout PartitionInfo,
                     smallSideIndexes: inout uint8_t,
                     smallSideIndexToPartition: inout uint16_t,
                     partitions: inout RowPartitionInfo,
                     directions: inout uint32_t,
                     nonZeroDirectionIndices: inout UpdateWorkEntry,
                     numNonZeroDirectionIndices: word uint32_t)
  launches <= 7 * levels
{
  for d in 0 .. levels {
    getPartitionSplitsKernel
    bestPartitionSplitKernel
    if d == levels - 1 { break }
    assignPartitionNumbersKernel
    clearBucketsKernel
    updatePartitionNumbersKernel
    updateBucketsKernel
    fixupBucketsKernel
  }
}
