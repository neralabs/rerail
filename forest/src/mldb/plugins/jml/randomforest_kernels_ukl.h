/** randomforest_kernels_ukl.h                                 -*- C++ -*-
    Jeremy Barnes, 13 October 2018
    Copyright (c) 2018 mldb.ai inc.  All rights reserved.
    This file is part of MLDB. Copyright 2016 mldb.ai inc. All rights reserved.
    Used here under the Apache License, Version 2.0: MLDB's license is https://github.com/mldbai/mldb/blob/e3caed6fa44782d08eb640702fd60e9a2576d939/LICENSE

    The random forest's kernels, written once in UKL for every backend (Rerail, decision 0440 step 2): each
    kernel's parameters are rows of access, type, name and bounds, and its body calls the shared implementation
    in randomforest_kernels_common.h. The Metal shim makes the kernels the Metal host binds by name (each
    parameter's name, as the hand-written Metal wrappers this file replaces named them); the CUDA shim makes them for NVRTC.

    Rows beyond MLDB's (decision 0440 §3.1):
    - ARGS: a structure of arguments the host fills field by field, constant (Metal: `constant const T &`; CUDA:
      by value); its fields are reflected for CUDA's host by UKL_REFLECT_STRUCT after its definition;
    - CONSTBUFFER: a buffer in Metal's constant address space (CUDA: `const T * __restrict__`);
    - SHARED: `T Name[Count]` in threadgroup memory, declared in the kernel's scope; the body gets a pointer;
    - TGID0..2: the threadgroup's position in the grid; LANE, NLANES: the SIMD lane and the group's width.
*/

#include <ukl>

#include "mldb/plugins/jml/randomforest_kernels_common.h"

// The kernels' `TUNE` rows size threadgroup buckets from a byte budget (`localBucketMem`): `maxLocalBuckets` is
// `localBucketMem / 12` (sizeof(W)), `wLocalSize` is `localBucketMem / 16` (sizeof(WIndexed)); the forest's
// tests hold the sizes.

// Take a bit-compressed representation of rows, and turn it into a decompressed version with two floats per
// row: its weights to false and true (a label's side has the weight; a regression row's target t, by example,
// gives w (1 - t) and w t). Upstream had one float, the sign giving the label and the magnitude the weight.
// A 1D kernel over the rows.

typedef struct DecompressRowsKernelArgs {
    uint32_t rowDataLength;
    uint16_t weightBits;
    uint16_t exampleNumBits;
    uint32_t numRows;
    WeightFormat weightFormat;
    float weightMultiplier;
    uint32_t numTargets;
} DecompressRowsKernelArgs;
UKL_REFLECT_STRUCT(DecompressRowsKernelArgs, rowDataLength, weightBits, exampleNumBits, numRows, weightFormat, weightMultiplier, numTargets)


UKL_DEFINE_KERNEL(randomforest_kernels, decompressRowsKernel,
                  ARGS,     DecompressRowsKernelArgs, args,           ,
                  ROBUFFER, uint64_t,                 rowData,        "[rowDataLength]",
                  ROBUFFER, float,                    weightData,     "[weightDataLength]",
                  ROBUFFER, float,                    targets,        "[targetsLength]",
                  RWBUFFER, float,                    decodedRowsOut, "[numRows * 2]",
                  GID0,     uint32_t,                 id,             ,
                  GSZ0,     uint32_t,                 n,              ,
                  DOMAIN, uint32_t, r,               "[numRows]",
                  TUNE,   uint32_t, threadsPerBlock, 256,
                  TUNE,   uint32_t, blocksPerGrid,   16,
                  GRID,   uint32_t, groups,          "[blocksPerGrid]",
                  GRID,   uint32_t, threads,         "[threadsPerBlock]")
{
    decompressRowsImpl(rowData, args.rowDataLength, args.weightBits, args.exampleNumBits, args.numRows,
                       args.weightFormat, args.weightMultiplier, weightData, args.numTargets, targets,
                       decodedRowsOut, id, n);
}

typedef struct TestFeatureArgs {
    uint32_t numRows;
    uint32_t maxLocalBuckets;
} TestFeatureArgs;
UKL_REFLECT_STRUCT(TestFeatureArgs, numRows, maxLocalBuckets)


UKL_DEFINE_KERNEL(randomforest_kernels, testFeatureKernel,
                  ARGS,     TestFeatureArgs, args,              ,
                  ROBUFFER, float,           decodedRows,       "[numRows * 2]",
                  ROBUFFER, uint32_t,        bucketData,        "[bucketDataLength]",
                  ROBUFFER, uint32_t,        bucketDataOffsets, "[nf + 1]",
                  ROBUFFER, uint32_t,        bucketNumbers,     "[nf + 1]",
                  ROBUFFER, uint32_t,        bucketEntryBits,   "[nf]",
                  ROBUFFER, uint32_t,        activeFeatureList, "[naf]",
                  RWLOCAL,  W,               w,                 "[maxLocalBuckets]",
                  RWBUFFER, W,               partitionBuckets,  "[numBuckets]",
                  GID0,     uint32_t,        gid0,              ,
                  GID1,     uint32_t,        gid1,              ,
                  GSZ1,     uint32_t,        gsz1,              ,
                  LID1,     uint32_t,        lid1,              ,
                  LSZ1,     uint32_t,        lsz1,              ,
                  DOMAIN, uint32_t, fidx,            "[numActiveFeatures]",
                  DOMAIN, uint32_t, rowNum,          "[numRows]",
                  TUNE,   uint32_t, localBucketMem,  16384,
                  TUNE,   uint32_t, maxLocalBuckets, "localBucketMem / 12",
                  TUNE,   uint32_t, threadsPerBlock, 256,
                  TUNE,   uint32_t, blocksPerGrid,   32,
                  GRID,   uint32_t, groups,          "[numActiveFeatures,blocksPerGrid]",
                  GRID,   uint32_t, threads,         "[1,threadsPerBlock]")
{
    testFeatureImpl(decodedRows, args.numRows, bucketData, bucketDataOffsets, bucketNumbers,
                    bucketEntryBits, activeFeatureList, w, args.maxLocalBuckets, partitionBuckets,
                    gid0, lid1, lsz1, gid1, gsz1);
}

typedef struct GetPartitionSplitsArgs {
    uint32_t wLocalSize;
} GetPartitionSplitsArgs;
UKL_REFLECT_STRUCT(GetPartitionSplitsArgs, wLocalSize)


// this expects [bucket, feature, partition]
UKL_DEFINE_KERNEL(randomforest_kernels, getPartitionSplitsKernel,
                  CONSTBUFFER, TreeTrainingInfo,        treeTrainingInfo,          "[1]",
                  ARGS,     GetPartitionSplitsArgs, args,                      ,
                  ROBUFFER, uint32_t,               bucketNumbers,             "[nf + 1]",
                  ROBUFFER, uint32_t,               activeFeatureList,         "[naf]",
                  ROBUFFER, uint32_t,               featureIsOrdinal,          "[nf]",
                  ROBUFFER, W,                      buckets,                   "[numActiveBuckets * nap]",
                  ROBUFFER, W,                      wAll,                      "[nap]",
                  RWBUFFER, PartitionSplit,         featurePartitionSplits, "[nap * naf]",
                  ROBUFFER, TreeDepthInfo,          treeDepthInfo,             "[1]",
                  RWLOCAL,  WIndexed,               wLocal,                    "[wLocalSize]",
                  SHARED,   WIndexed,               wStartBest,                2,
                  SHARED,   WIndexed,               wRanked,                   MAX_CATEGORICAL_BUCKETS,
                  SHARED,   uint16_t,               ranked,                    MAX_CATEGORICAL_BUCKETS,
                  GID1,     uint32_t,               gid1,                      ,
                  GSZ1,     uint32_t,               gsz1,                      ,
                  LID0,     uint32_t,               lid0,                      ,
                  LSZ0,     uint32_t,               lsz0,                      ,
                  GID2,     uint32_t,               gid2,                      ,
                  GSZ2,     uint32_t,               gsz2,                      ,
                  DOMAIN, uint32_t, fidx,                    "[numActiveFeatures]",
                  TUNE,   uint32_t, localBucketMem,          2048,
                  TUNE,   uint32_t, numPartitionsInParallel, 256,
                  TUNE,   uint32_t, wLocalSize,              "localBucketMem / 16",
                  GRID,   uint32_t, groups,                  "[1,numActiveFeatures,numPartitionsInParallel]",
                  GRID,   uint32_t, threads,                 "[64,1,1]")
{
    getPartitionSplitsImpl(treeTrainingInfo, bucketNumbers, activeFeatureList, featureIsOrdinal,
                           buckets, wAll, featurePartitionSplits,
                           treeDepthInfo, wLocal, args.wLocalSize, wStartBest, wRanked, ranked,
                           gid1, gsz1, lid0, lsz0, gid2, gsz2);
}

// Lean split selector when no active feature uses CART categorical subsets (2 KB shared memory vs 11-15 KB).
UKL_DEFINE_KERNEL(randomforest_kernels, getPartitionSplitsOrdinalKernel,
                  CONSTBUFFER, TreeTrainingInfo,        treeTrainingInfo,          "[1]",
                  ARGS,     GetPartitionSplitsArgs, args,                      ,
                  ROBUFFER, uint32_t,               bucketNumbers,             "[nf + 1]",
                  ROBUFFER, uint32_t,               activeFeatureList,         "[naf]",
                  ROBUFFER, uint32_t,               featureIsOrdinal,          "[nf]",
                  ROBUFFER, W,                      buckets,                   "[numActiveBuckets * nap]",
                  ROBUFFER, W,                      wAll,                      "[nap]",
                  RWBUFFER, PartitionSplit,         featurePartitionSplits, "[nap * naf]",
                  ROBUFFER, TreeDepthInfo,          treeDepthInfo,             "[1]",
                  RWLOCAL,  WIndexed,               wLocal,                    "[wLocalSize]",
                  GID1,     uint32_t,               gid1,                      ,
                  GSZ1,     uint32_t,               gsz1,                      ,
                  LID0,     uint32_t,               lid0,                      ,
                  LSZ0,     uint32_t,               lsz0,                      ,
                  GID2,     uint32_t,               gid2,                      ,
                  GSZ2,     uint32_t,               gsz2,                      ,
                  DOMAIN, uint32_t, fidx,                    "[numActiveFeatures]",
                  TUNE,   uint32_t, localBucketMem,          2048,
                  TUNE,   uint32_t, numPartitionsInParallel, 256,
                  TUNE,   uint32_t, wLocalSize,              "localBucketMem / 16",
                  GRID,   uint32_t, groups,                  "[1,numActiveFeatures,numPartitionsInParallel]",
                  GRID,   uint32_t, threads,                 "[64,1,1]")
{
    getPartitionSplitsOrdinalImpl(treeTrainingInfo, bucketNumbers, activeFeatureList, featureIsOrdinal,
                                  buckets, wAll, featurePartitionSplits,
                                  treeDepthInfo, wLocal, args.wLocalSize,
                                  gid1, gsz1, lid0, lsz0, gid2, gsz2);
}

// id 0: partition number
UKL_DEFINE_KERNEL(randomforest_kernels, bestPartitionSplitKernel,
                  CONSTBUFFER, TreeTrainingInfo,       treeTrainingInfo,       "[1]",
                  ROBUFFER, TreeDepthInfo,         treeDepthInfo,          "[1]",
                  ROBUFFER, uint32_t,              activeFeatureList,      "[numActiveFeatures]",
                  ROBUFFER, PartitionSplit,        featurePartitionSplits, "[numActivePartitions * numActiveFeatures]",
                  ROBUFFER, PartitionIndex,        partitionIndexes,       "[npi]",
                  RWBUFFER, IndexedPartitionSplit, allPartitionSplits,  "[maxPartitions]",
                  GID0,     uint32_t,              gid0,                   ,
                  GSZ0,     uint32_t,              gsz0,                   ,
                  TUNE, uint32_t, numPartitionsAtOnce, 256,
                  GRID, uint32_t, groups,              "[numPartitionsAtOnce]",
                  GRID, uint32_t, threads,             "[1]")
{
    bestPartitionSplitImpl(treeTrainingInfo, treeDepthInfo, activeFeatureList,
                           featurePartitionSplits, partitionIndexes, allPartitionSplits,
                           gid0, gsz0);
}

// One SIMD group. SmallSideIndex[numPartitionsOut]: used to a) know when we need to clear partitions (those on
// the small side are cleared, those on the big side are not) and b) provide a local index for partition buckets
// for the UpdateBuckets kernel:
// - 0 means it's not on the small side
// - 1-254 means we're partition number (n-1) on the small side
// - 255 means we're partition number 254 or greater on the small side
UKL_DEFINE_KERNEL(randomforest_kernels, assignPartitionNumbersKernel,
                  CONSTBUFFER, TreeTrainingInfo,                  treeTrainingInfo,             "[1]",
                  RWBUFFER, TreeDepthInfo,                    treeDepthInfo,                "[1]",
                  ROBUFFER, IndexedPartitionSplit,            allPartitionSplits,           "[np]",
                  RWBUFFER, PartitionIndex,                   partitionIndexes,          "[maxActivePartitions]",
                  RWBUFFER, PartitionInfo,                    partitionInfo,             "[numActivePartitions]",
                  RWBUFFER, uint8_t,                          smallSideIndexes,          "[maxActivePartitions]",
                  RWBUFFER, uint16_t,                         smallSideIndexToPartition, "[256]",
                  SHARED,   AssignPartitionNumbersLocalState, localState,                   1,
                  LANE,     uint16_t,                         lane_id,                      ,
                  NLANES,   uint16_t,                         num_lanes,                    ,
                  GRID, uint32_t, groups,  "[1]",
                  GRID, uint32_t, threads, "[32]")
{
    assignPartitionNumbersImpl(treeTrainingInfo, treeDepthInfo, allPartitionSplits,
                               partitionIndexes, partitionInfo,
                               smallSideIndexes, smallSideIndexToPartition,
                               localState, lane_id, num_lanes);
}

// [partition, bucket]
UKL_DEFINE_KERNEL(randomforest_kernels, clearBucketsKernel,
                  CONSTBUFFER, TreeTrainingInfo,  treeTrainingInfo,           "[1]",
                  ROBUFFER,    TreeDepthInfo,    treeDepthInfo,              "[1]",
                  RWBUFFER,    W,                buckets,                 "[numActiveBuckets * numActivePartitions]",
                  RWBUFFER,    W,                wAll,                    "[numActivePartitions]",
                  RWBUFFER,    uint32_t,         numNonZeroDirectionIndices, "[1]",
                  CONSTBUFFER, uint8_t,          smallSideIndexes,           "[numActivePartitions]",
                  GID0,        uint32_t,         gid0,                       ,
                  GSZ0,        uint32_t,         gsz0,                       ,
                  GID1,        uint32_t,         gid1,                       ,
                  DOMAIN, uint32_t, bucket,              "[numActiveBuckets]",
                  TUNE,   uint32_t, gridBlockSize,       64,
                  TUNE,   uint32_t, numPartitionsAtOnce, 256,
                  GRID,   uint32_t, groups,              "[numPartitionsAtOnce,ceilDiv(numActiveBuckets,gridBlockSize)]",
                  GRID,   uint32_t, threads,             "[1,gridBlockSize]")
{
    clearBucketsImpl(treeTrainingInfo, treeDepthInfo, buckets, wAll, numNonZeroDirectionIndices,
                     smallSideIndexes, gid0, gsz0, gid1);
}

// Second part: per feature plus wAll, transfer examples. [rowNumber]
UKL_DEFINE_KERNEL(randomforest_kernels, updatePartitionNumbersKernel,
                  CONSTBUFFER, TreeTrainingInfo,                  treeTrainingInfo,           "[1]",
                  ROBUFFER,    TreeDepthInfo,                    treeDepthInfo,              "[1]",
                  RWBUFFER,    RowPartitionInfo,                 partitions,                 "[numRows]",
                  RWBUFFER,    uint32_t,                         directions,                 "[(numRows+31)/32]",
                  RWBUFFER,    uint32_t,                         numNonZeroDirectionIndices, "[1]",
                  RWBUFFER,    UpdateWorkEntry,                  nonZeroDirectionIndices,    "[numRows / 2 + 2]",
                  ROBUFFER,    uint8_t,                          smallSideIndexes,           "[numActivePartitions]",
                  ROBUFFER,    IndexedPartitionSplit,            allPartitionSplits,         "[naps]",
                  ROBUFFER,    PartitionInfo,                    partitionInfo,              "[np]",
                  ROBUFFER,    uint32_t,                         bucketData,                 "[bucketDataLength]",
                  CONSTBUFFER, uint32_t,                         bucketDataOffsets,          "[nf + 1]",
                  CONSTBUFFER, uint32_t,                         bucketNumbers,              "[nf + 1]",
                  CONSTBUFFER, uint32_t,                         bucketEntryBits,            "[nf]",
                  CONSTBUFFER, uint32_t,                         featureIsOrdinal,           "[nf]",
                  ROBUFFER,    float,                            decodedRows,                "[numRows * 2]",
                  SHARED,      UpdatePartitionNumbersLocalState, localState,                 1,
                  GID0,        uint32_t,                         gid0,                       ,
                  GSZ0,        uint32_t,                         gsz0,                       ,
                  LID0,        uint32_t,                         lid0,                       ,
                  LSZ0,        uint32_t,                         lsz0,                       ,
                  DOMAIN, uint32_t, r,               "[numRows]",
                  TUNE,   uint32_t, threadsPerBlock, 256,
                  TUNE,   uint32_t, blocksPerGrid,   96,
                  GRID,   uint32_t, groups,          "[blocksPerGrid]",
                  GRID,   uint32_t, threads,         "[threadsPerBlock]")
{
    updatePartitionNumbersImpl(treeTrainingInfo, treeDepthInfo, partitions, directions,
                               numNonZeroDirectionIndices, nonZeroDirectionIndices, smallSideIndexes,
                               allPartitionSplits, partitionInfo,
                               bucketData, bucketDataOffsets, bucketNumbers, bucketEntryBits,
                               featureIsOrdinal, decodedRows,
                               localState, gid0, gsz0, lid0, lsz0);
}

typedef struct UpdateBucketsArgs {
    uint32_t maxLocalBuckets;
} UpdateBucketsArgs;
UKL_REFLECT_STRUCT(UpdateBucketsArgs, maxLocalBuckets)


// [row, feature]
UKL_DEFINE_KERNEL(randomforest_kernels, updateBucketsKernel,
                  ARGS,        UpdateBucketsArgs,       args,                       ,
                  CONSTBUFFER, TreeTrainingInfo,         treeTrainingInfo,           "[1]",
                  ROBUFFER,    TreeDepthInfo,           treeDepthInfo,              "[1]",
                  ROBUFFER,    RowPartitionInfo,        partitions,                 "[numRows]",
                  RWBUFFER,    uint32_t,                directions,                 "[(numRows + 31)/32]",
                  ROBUFFER,    uint32_t,                numNonZeroDirectionIndices, "[1]",
                  RWBUFFER,    UpdateWorkEntry,         nonZeroDirectionIndices,    "[numRows / 2 + 2]",
                  RWBUFFER,    W,                       buckets,                    "[numActiveBuckets * numActivePartitions]",
                  RWBUFFER,    W,                       wAll,                       "[numActivePartitions]",
                  CONSTBUFFER, uint8_t,                 smallSideIndexes,           "[numActivePartitions]",
                  CONSTBUFFER, uint16_t,                smallSideIndexToPartition,  "[256]",
                  ROBUFFER,    float,                   decodedRows,                "[nr * 2]",
                  ROBUFFER,    uint32_t,                bucketData,                 "[bucketDataLength]",
                  ROBUFFER,    uint32_t,                bucketDataOffsets,          "[nf + 1]",
                  ROBUFFER,    uint32_t,                bucketNumbers,              "[nf + 1]",
                  ROBUFFER,    uint32_t,                bucketEntryBits,            "[nf]",
                  ROBUFFER,    uint32_t,                activeFeatureList,          "[numActiveFeatures]",
                  ROBUFFER,    uint32_t,                featureIsOrdinal,           "[nf]",
                  RWLOCAL,     W,                       wLocal,                     "[maxLocalBuckets]",
                  SHARED,      UpdateBucketsLocalState, localState,                 1,
                  GID0,        uint32_t,                gid0,                       ,
                  GSZ0,        uint32_t,                gsz0,                       ,
                  GID1,        uint32_t,                gid1,                       ,
                  LID0,        uint32_t,                lid0,                       ,
                  LSZ0,        uint32_t,                lsz0,                       ,
                  DOMAIN, uint32_t, r,                 "[numRows]",
                  DOMAIN, uint32_t, fidx_plus_1,       "[naf_plus_1]",
                  TUNE,   uint32_t, localBucketMem,    16384,
                  TUNE,   uint32_t, maxLocalBuckets,   "localBucketMem / 12",
                  TUNE,   uint32_t, threadsPerBlock,   256,
                  TUNE,   uint32_t, blocksPerGrid,     32,
                  SOLVE,  uint32_t, naf_plus_1,        "numActiveFeatures + 1",
                  SOLVE,  uint32_t, numActiveFeatures, "naf_plus_1 - 1",
                  GRID,   uint32_t, groups,            "[blocksPerGrid,numActiveFeatures+1]",
                  GRID,   uint32_t, threads,           "[threadsPerBlock,1]")
{
    updateBucketsImpl(treeTrainingInfo, treeDepthInfo, partitions, directions,
                      numNonZeroDirectionIndices, nonZeroDirectionIndices, buckets, wAll,
                      smallSideIndexes, smallSideIndexToPartition,
                      decodedRows, bucketData, bucketDataOffsets, bucketNumbers, bucketEntryBits,
                      activeFeatureList, featureIsOrdinal,
                      wLocal, args.maxLocalBuckets, localState,
                      gid1, lid0, lsz0, gid0, gsz0);
}

// For each partition and each bucket, we up to now accumulated just the weight that needs to be transferred in
// the right hand side of the partition splits. We need to fix this up by:
// 1.  Subtracting this weight from the left hand side
// 2.  Flipping the buckets where the big amount of weight belongs on the right not on the left.
// Dimension 0 = partition number (from 0 to the old number of partitions)
// Dimension 1 = bucket number (from 0 to the number of active buckets); may be padded
UKL_DEFINE_KERNEL(randomforest_kernels, fixupBucketsKernel,
                  CONSTBUFFER, TreeTrainingInfo,  treeTrainingInfo, "[1]",
                  ROBUFFER, TreeDepthInfo,    treeDepthInfo,    "[1]",
                  RWBUFFER, W,                buckets,          "[numActiveBuckets * newNumPartitions]",
                  RWBUFFER, W,                wAll,             "[newNumPartitions]",
                  ROBUFFER, PartitionInfo,    partitionInfo,    "[np]",
                  ROBUFFER, uint8_t,          smallSideIndexes, "[newNumPartitions]",
                  GID0,     uint32_t,         gid0,             ,
                  GSZ0,     uint32_t,         gsz0,             ,
                  GID1,     uint32_t,         gid1,             ,
                  DOMAIN, uint32_t, bucket,              "[numActiveBuckets]",
                  TUNE,   uint32_t, gridBlockSize,       64,
                  TUNE,   uint32_t, numPartitionsAtOnce, 256,
                  GRID,   uint32_t, groups,              "[numPartitionsAtOnce,ceilDiv(numActiveBuckets,gridBlockSize)]",
                  GRID,   uint32_t, threads,             "[1,gridBlockSize]")
{
    fixupBucketsImpl(treeTrainingInfo, treeDepthInfo, buckets, wAll, partitionInfo, smallSideIndexes,
                     gid1, gid0, gsz0);
}

typedef struct PredictForestArgs {
    uint32_t numItems;
    uint32_t numForests;
    uint32_t numFeatures;
    uint32_t maxDepth;
    uint32_t lanesPerRow;
    uint32_t columnStride;
} PredictForestArgs;
UKL_REFLECT_STRUCT(PredictForestArgs, numItems, numForests, numFeatures, maxDepth, lanesPerRow, columnStride)


// [row group]
UKL_DEFINE_KERNEL(randomforest_kernels, predictForestKernel,
                  ARGS,     PredictForestArgs, args,            ,
                  ROBUFFER, uint32_t,          bucketData,      "[bucketDataLength]",
                  ROBUFFER, uint32_t,          featureBits,     "[numFeatures]",
                  ROBUFFER, PredictNode,       nodes,           "[numNodes]",
                  ROBUFFER, uint32_t,          subsets,         "[numSubsetWords]",
                  ROBUFFER, uint32_t,          forestTreeStart, "[numForests + 1]",
                  ROBUFFER, int32_t,           treeRoots,       "[numTrees]",
                  ROBUFFER, float,             treeWeights,     "[numTrees]",
                  ROBUFFER, float,             leafPreds,       "[numLeafPreds]",
                  RWBUFFER, float,             predictionsOut,  "[numItems * 2]",
                  RWLOCAL,  float,             partials,        "[threadsPerGroup * 2]",
                  TGID0,    uint32_t,          group,           ,
                  LID0,     uint32_t,          tid,             ,
                  LSZ0,     uint32_t,          ntid,            ,
                  DOMAIN, uint32_t, r,               "[numItems]",
                  TUNE,   uint32_t, threadsPerGroup, 128,
                  GRID,   uint32_t, groups,          "[ceilDiv(numItems,threadsPerGroup / lanesPerRow)]",
                  GRID,   uint32_t, threads,         "[threadsPerGroup]")
{
    predictForestImpl(args.numItems, args.numForests, args.numFeatures, args.maxDepth, args.lanesPerRow, args.columnStride,
                      bucketData, featureBits, nodes, subsets, forestTreeStart, treeRoots, treeWeights, leafPreds,
                      predictionsOut, partials, group, tid, ntid);
}

typedef struct PredictValuesForestArgs {
    uint32_t numItems;
    uint32_t numForests;
    uint32_t numFeatures;
    uint32_t maxDepth;
    uint32_t lanesPerRow;
} PredictValuesForestArgs;
UKL_REFLECT_STRUCT(PredictValuesForestArgs, numItems, numForests, numFeatures, maxDepth, lanesPerRow)

// Fused bucketize + forest prediction (numFeatures <= 16): zero rowBucketsKernel, zero bucketData buffer.
UKL_DEFINE_KERNEL(randomforest_kernels, predictValuesForestKernel,
                  ARGS,     PredictValuesForestArgs, args,            ,
                  ROBUFFER, uint32_t,                columns,         "[numFeatures * 8]",
                  ROBUFFER, uint64_t,                numbers,         "[numNumbers]",
                  ROBUFFER, uint32_t,                codes,           "[numCodes]",
                  ROBUFFER, int64_t,                 splitKeys,       "[numSplitKeys]",
                  ROBUFFER, uint32_t,                codeTables,      "[numTableEntries]",
                  ROBUFFER, PredictNode,             nodes,           "[numNodes]",
                  ROBUFFER, uint32_t,                subsets,         "[numSubsetWords]",
                  ROBUFFER, uint32_t,                forestTreeStart, "[numForests + 1]",
                  ROBUFFER, int32_t,                 treeRoots,       "[numTrees]",
                  ROBUFFER, float,                   treeWeights,     "[numTrees]",
                  ROBUFFER, float,                   leafPreds,       "[numLeafPreds]",
                  RWBUFFER, float,                   predictionsOut,  "[numItems * 2]",
                  RWLOCAL,  float,                   partials,        "[threadsPerGroup * 2]",
                  TGID0,    uint32_t,                group,           ,
                  LID0,     uint32_t,                tid,             ,
                  LSZ0,     uint32_t,                ntid,            ,
                  DOMAIN, uint32_t, r,               "[numItems]",
                  TUNE,   uint32_t, threadsPerGroup, 128,
                  GRID,   uint32_t, groups,          "[ceilDiv(numItems,threadsPerGroup / lanesPerRow)]",
                  GRID,   uint32_t, threads,         "[threadsPerGroup]")
{
    predictValuesForestImpl(args.numItems, args.numForests, args.numFeatures, args.maxDepth, args.lanesPerRow,
                            columns, numbers, codes, splitKeys, codeTables,
                            nodes, subsets, forestTreeStart, treeRoots, treeWeights, leafPreds,
                            predictionsOut, partials, group, tid, ntid);
}

typedef struct NumericBucketsArgs {
    uint32_t numRows;
    uint32_t numSplits;
    uint32_t numericOffset;
} NumericBucketsArgs;
UKL_REFLECT_STRUCT(NumericBucketsArgs, numRows, numSplits, numericOffset)


// [row]
UKL_DEFINE_KERNEL(randomforest_kernels, numericBucketsKernel,
                  ARGS,     NumericBucketsArgs, args,       ,
                  ROBUFFER, int64_t,            keys,       "[numRows]",
                  ROBUFFER, int64_t,            splitKeys,  "[numSplitKeys]",
                  RWBUFFER, uint32_t,           bucketsOut, "[numRows]",
                  GID0,     uint32_t,           id,         ,
                  DOMAIN, uint32_t, r,               "[numRows]",
                  TUNE,   uint32_t, threadsPerBlock, 256,
                  GRID,   uint32_t, groups,          "[ceilDiv(numRows,threadsPerBlock)]",
                  GRID,   uint32_t, threads,         "[threadsPerBlock]")
{
    numericBucketsImpl(args.numRows, keys, splitKeys, args.numSplits, args.numericOffset, bucketsOut, id);
}

typedef struct CodesArgs {
    uint32_t numRows;
    uint32_t numCodes;
} CodesArgs;
UKL_REFLECT_STRUCT(CodesArgs, numRows, numCodes)


// [row]
UKL_DEFINE_KERNEL(randomforest_kernels, markCodesKernel,
                  ARGS,     CodesArgs, args,       ,
                  ROBUFFER, uint32_t,  codes,      "[numRows]",
                  RWBUFFER, uint32_t,  presentOut, "[numCodes + 1]",
                  GID0,     uint32_t,  id,         ,
                  DOMAIN, uint32_t, r,               "[numRows]",
                  TUNE,   uint32_t, threadsPerBlock, 256,
                  GRID,   uint32_t, groups,          "[ceilDiv(numRows,threadsPerBlock)]",
                  GRID,   uint32_t, threads,         "[threadsPerBlock]")
{
    markCodesImpl(args.numRows, args.numCodes, codes, presentOut, id);
}

// [row]
UKL_DEFINE_KERNEL(randomforest_kernels, categoricalBucketsKernel,
                  ARGS,     CodesArgs, args,        ,
                  ROBUFFER, uint32_t,  codes,       "[numRows]",
                  ROBUFFER, uint32_t,  codeBuckets, "[numCodes + 1]",
                  RWBUFFER, uint32_t,  bucketsOut,  "[numRows]",
                  GID0,     uint32_t,  id,          ,
                  DOMAIN, uint32_t, r,               "[numRows]",
                  TUNE,   uint32_t, threadsPerBlock, 256,
                  GRID,   uint32_t, groups,          "[ceilDiv(numRows,threadsPerBlock)]",
                  GRID,   uint32_t, threads,         "[threadsPerBlock]")
{
    categoricalBucketsImpl(args.numRows, args.numCodes, codes, codeBuckets, bucketsOut, id);
}

typedef struct RowBucketsArgs {
    uint32_t numRows;
    uint32_t numColumns;
    uint32_t columnStride;
} RowBucketsArgs;
UKL_REFLECT_STRUCT(RowBucketsArgs, numRows, numColumns, columnStride)


// [column * columnStride + word]
UKL_DEFINE_KERNEL(randomforest_kernels, rowBucketsKernel,
                  ARGS,     RowBucketsArgs, args,          ,
                  ROBUFFER, uint32_t,       columns,       "[numColumns * 8]",
                  ROBUFFER, uint64_t,       numbers,       "[numNumbers]",
                  ROBUFFER, uint32_t,       codes,         "[numCodes]",
                  ROBUFFER, int64_t,        splitKeys,     "[numSplitKeys]",
                  ROBUFFER, uint32_t,       codeTables,    "[numTableEntries]",
                  RWBUFFER, uint32_t,       bucketDataOut, "[numColumns * columnStride]",
                  GID0,     uint32_t,       id,            ,
                  DOMAIN, uint32_t, i,               "[numColumnWords]",
                  TUNE,   uint32_t, threadsPerBlock, 256,
                  GRID,   uint32_t, groups,          "[ceilDiv(numColumns * columnStride,threadsPerBlock)]",
                  GRID,   uint32_t, threads,         "[threadsPerBlock]")
{
    rowBucketsImpl(args.numRows, args.numColumns, args.columnStride, columns, numbers, codes, splitKeys,
                   codeTables, bucketDataOut, id);
}

typedef struct PackBucketsArgs {
    uint32_t numRows;
    uint32_t entryBits;
    uint32_t numWords;
} PackBucketsArgs;
UKL_REFLECT_STRUCT(PackBucketsArgs, numRows, entryBits, numWords)


// [word]
UKL_DEFINE_KERNEL(randomforest_kernels, packBucketsKernel,
                  ARGS,     PackBucketsArgs, args,     ,
                  ROBUFFER, uint32_t,        buckets,  "[numRows]",
                  RWBUFFER, uint32_t,        wordsOut, "[numWords]",
                  GID0,     uint32_t,        id,       ,
                  DOMAIN, uint32_t, w,               "[numWords]",
                  TUNE,   uint32_t, threadsPerBlock, 256,
                  GRID,   uint32_t, groups,          "[ceilDiv(numWords,threadsPerBlock)]",
                  GRID,   uint32_t, threads,         "[threadsPerBlock]")
{
    packBucketsImpl(args.numRows, args.entryBits, args.numWords, buckets, wordsOut, id);
}

typedef struct BagRowsArgs {
    uint32_t numExamples;
    uint32_t seed;
    uint32_t keep24;
    uint32_t sample;
    float scale;
} BagRowsArgs;
UKL_REFLECT_STRUCT(BagRowsArgs, numExamples, seed, keep24, sample, scale)


// [example]
UKL_DEFINE_KERNEL(randomforest_kernels, bagRowsKernel,
                  ARGS,     BagRowsArgs, args,           ,
                  ROBUFFER, float,       baseRows,       "[numExamples * 2]",
                  RWBUFFER, float,       decodedRowsOut, "[numExamples * 2]",
                  GID0,     uint32_t,    id,             ,
                  DOMAIN, uint32_t, e,               "[numExamples]",
                  TUNE,   uint32_t, threadsPerBlock, 256,
                  GRID,   uint32_t, groups,          "[ceilDiv(numExamples,threadsPerBlock)]",
                  GRID,   uint32_t, threads,         "[threadsPerBlock]")
{
    bagRowsImpl(args.numExamples, args.seed, args.keep24, args.sample, args.scale, baseRows, decodedRowsOut, id);
}

// [thread]
UKL_DEFINE_KERNEL(randomforest_kernels, rootWeightsKernel,
                  ROBUFFER, uint32_t, bucketNumbers,     "[nf + 1]",
                  ROBUFFER, uint32_t, activeFeatureList, "[naf]",
                  ROBUFFER, W,        partitionBuckets,  "[numBuckets]",
                  RWBUFFER, W,        wAllOut,           "[1]",
                  GID0,     uint32_t, id,                ,
                  GSZ0,     uint32_t, n,                 ,
                  TUNE, uint32_t, threadsPerBlock, 256,
                  GRID, uint32_t, groups,          "[1]",
                  GRID, uint32_t, threads,         "[threadsPerBlock]")
{
    rootWeightsImpl(bucketNumbers, activeFeatureList, partitionBuckets, wAllOut, id, n);
}

// --- Batched multi-tree + fused training kernels (for UglyCL outer forest loop) ---

UKL_REFLECT_STRUCT(BatchState, anyActive, maxActive, maxPrevActive, pad)

typedef struct BagRowsBatchArgs {
    uint32_t numRows;
    uint32_t numBags;
    uint32_t seedBase;
    uint32_t keep24;
    uint32_t sample;
    float scale;
} BagRowsBatchArgs;
UKL_REFLECT_STRUCT(BagRowsBatchArgs, numRows, numBags, seedBase, keep24, sample, scale)

UKL_DEFINE_KERNEL(randomforest_kernels, bagRowsBatchKernel,
                  ARGS,     BagRowsBatchArgs, args,        ,
                  ROBUFFER, float,            baseRows,    "[numRows * 2]",
                  RWBUFFER, float,            decodedRows, "[numBags * numRows * 2]",
                  GID0,     uint32_t,         gid0,        ,
                  GID1,     uint32_t,         gid1,        ,
                  DOMAIN, uint32_t, e,               "[numRows]",
                  DOMAIN, uint32_t, b,               "[numBags]",
                  TUNE,   uint32_t, threadsPerBlock, 256,
                  GRID,   uint32_t, groups,          "[ceilDiv(numRows,threadsPerBlock),numBags]",
                  GRID,   uint32_t, threads,         "[threadsPerBlock,1]")
{
    bagRowsBatchImpl(args.numRows, args.numBags, args.seedBase, args.keep24, args.sample, args.scale,
                     baseRows, decodedRows, gid0, gid1);
}

typedef struct InitBatchTreesArgs {
    uint32_t curBatch;
    uint32_t maxNab;
    uint32_t width;
    uint32_t drawBags;
} InitBatchTreesArgs;
UKL_REFLECT_STRUCT(InitBatchTreesArgs, curBatch, maxNab, width, drawBags)

UKL_DEFINE_KERNEL(randomforest_kernels, initBatchTreesKernel,
                  ARGS,     InitBatchTreesArgs, args,             ,
                  ROBUFFER, TreeTrainingInfo,   treeTrainingInfo, "[curBatch]",
                  ROBUFFER, W,                  hostInitWAll,     "[curBatch]",
                  RWBUFFER, W,                  buckets,          "[curBatch * width * maxNab]",
                  RWBUFFER, W,                  wAll,             "[curBatch * width]",
                  RWBUFFER, TreeDepthInfo,      treeDepthInfo,    "[curBatch]",
                  RWBUFFER, W,                  rootWAll,         "[curBatch]",
                  WORD,     BatchState,         batchState,       "[1]",
                  GID0,     uint32_t,           gid0,             ,
                  GID1,     uint32_t,           gid1,             ,
                  DOMAIN, uint32_t, bucket,          "[maxNab]",
                  DOMAIN, uint32_t, slot,            "[curBatch]",
                  TUNE,   uint32_t, threadsPerBlock, 256,
                  GRID,   uint32_t, groups,          "[ceilDiv(maxNab,threadsPerBlock),curBatch]",
                  GRID,   uint32_t, threads,         "[threadsPerBlock,1]")
{
    initBatchTreesImpl(args.curBatch, args.maxNab, args.width, args.drawBags,
                       treeTrainingInfo, hostInitWAll, buckets, wAll, treeDepthInfo, rootWAll, batchState,
                       gid0, gid1);
}

typedef struct TestFeatureBatchArgs {
    uint32_t curBatch;
    uint32_t numRows;
    uint32_t nf;
    uint32_t maxNaf;
    uint32_t maxNab;
    uint32_t width;
    uint32_t maxLocalBuckets;
} TestFeatureBatchArgs;
UKL_REFLECT_STRUCT(TestFeatureBatchArgs, curBatch, numRows, nf, maxNaf, maxNab, width, maxLocalBuckets)

UKL_DEFINE_KERNEL(randomforest_kernels, testFeatureBatchKernel,
                  ARGS,     TestFeatureBatchArgs, args,              ,
                  ROBUFFER, TreeTrainingInfo,     treeTrainingInfo,  "[curBatch]",
                  ROBUFFER, float,                decodedRows,       "[numBags * numRows * 2]",
                  ROBUFFER, uint32_t,             bucketData,        "[bucketDataLength]",
                  ROBUFFER, uint32_t,             bucketDataOffsets, "[nf + 1]",
                  ROBUFFER, uint32_t,             bucketNumbers,     "[curBatch * (nf + 1)]",
                  ROBUFFER, uint32_t,             bucketEntryBits,   "[nf]",
                  ROBUFFER, uint32_t,             activeFeatureList, "[curBatch * maxNaf]",
                  RWLOCAL,  W,                    w,                 "[maxLocalBuckets]",
                  RWBUFFER, W,                    buckets,           "[curBatch * width * maxNab]",
                  GID0,     uint32_t,             gid0,              ,
                  GSZ0,     uint32_t,             gsz0,              ,
                  LID0,     uint32_t,             lid0,              ,
                  LSZ0,     uint32_t,             lsz0,              ,
                  TGID1,    uint32_t,             tgid1,             ,
                  TGID2,    uint32_t,             tgid2,             ,
                  DOMAIN, uint32_t, r,               "[numRows]",
                  DOMAIN, uint32_t, fidx,            "[maxNaf]",
                  DOMAIN, uint32_t, slot,            "[curBatch]",
                  TUNE,   uint32_t, localBucketMem,  16384,
                  TUNE,   uint32_t, maxLocalBuckets, "localBucketMem / 12",
                  TUNE,   uint32_t, threadsPerBlock, 256,
                  TUNE,   uint32_t, blocksPerGrid,   8,
                  GRID,   uint32_t, groups,          "[blocksPerGrid,maxNaf,curBatch]",
                  GRID,   uint32_t, threads,         "[threadsPerBlock,1,1]")
{
    testFeatureBatchImpl(args.curBatch, args.numRows, args.nf, args.maxNaf, args.maxNab, args.width,
                         treeTrainingInfo, decodedRows, bucketData, bucketDataOffsets, bucketNumbers,
                         bucketEntryBits, activeFeatureList, w, args.maxLocalBuckets, buckets,
                         tgid1, tgid2, lid0, lsz0, gid0, gsz0);
}

typedef struct RootWeightsBatchArgs {
    uint32_t curBatch;
    uint32_t nf;
    uint32_t maxNaf;
    uint32_t maxNab;
    uint32_t width;
} RootWeightsBatchArgs;
UKL_REFLECT_STRUCT(RootWeightsBatchArgs, curBatch, nf, maxNaf, maxNab, width)

UKL_DEFINE_KERNEL(randomforest_kernels, rootWeightsBatchKernel,
                  ARGS,     RootWeightsBatchArgs, args,              ,
                  ROBUFFER, uint32_t,             bucketNumbers,     "[curBatch * (nf + 1)]",
                  ROBUFFER, uint32_t,             activeFeatureList, "[curBatch * maxNaf]",
                  ROBUFFER, W,                    buckets,           "[curBatch * width * maxNab]",
                  RWBUFFER, W,                    wAll,              "[curBatch * width]",
                  RWBUFFER, W,                    rootWAll,          "[curBatch]",
                  TGID0,    uint32_t,             tgid0,             ,
                  LID0,     uint32_t,             lid0,              ,
                  LSZ0,     uint32_t,             lsz0,              ,
                  DOMAIN, uint32_t, slot,            "[curBatch]",
                  TUNE,   uint32_t, threadsPerBlock, 256,
                  GRID,   uint32_t, groups,          "[curBatch]",
                  GRID,   uint32_t, threads,         "[threadsPerBlock]")
{
    rootWeightsBatchImpl(args.curBatch, args.nf, args.maxNaf, args.maxNab, args.width,
                         bucketNumbers, activeFeatureList, buckets, wAll, rootWAll,
                         tgid0, lid0, lsz0);
}

typedef struct GetPartitionSplitsOrdinalBatchArgs {
    uint32_t curBatch;
    uint32_t nf;
    uint32_t maxNaf;
    uint32_t maxNab;
    uint32_t width;
} GetPartitionSplitsOrdinalBatchArgs;
UKL_REFLECT_STRUCT(GetPartitionSplitsOrdinalBatchArgs, curBatch, nf, maxNaf, maxNab, width)

UKL_DEFINE_KERNEL(randomforest_kernels, getPartitionSplitsOrdinalBatchKernel,
                  ARGS,        GetPartitionSplitsOrdinalBatchArgs, args,                   ,
                  CONSTBUFFER, TreeTrainingInfo,                   treeTrainingInfo,       "[curBatch]",
                  ROBUFFER,    uint32_t,                           bucketNumbers,          "[curBatch * (nf + 1)]",
                  ROBUFFER,    uint32_t,                           activeFeatureList,      "[curBatch * maxNaf]",
                  ROBUFFER,    uint32_t,                           featureIsOrdinal,       "[nf]",
                  ROBUFFER,    W,                                  buckets,                "[curBatch * width * maxNab]",
                  ROBUFFER,    W,                                  wAll,                   "[curBatch * width]",
                  RWBUFFER,    PartitionSplit,                     featurePartitionSplits, "[curBatch * width * maxNaf]",
                  ROBUFFER,    TreeDepthInfo,                      treeDepthInfo,          "[curBatch]",
                  WORD,        BatchState,                         batchState,             "[1]",
                  TGID0,       uint32_t,                           tgid0,                  ,
                  GSZ0,        uint32_t,                           gsz0,                   ,
                  LID0,        uint32_t,                           lid0,                   ,
                  LSZ0,        uint32_t,                           lsz0,                   ,
                  TGID1,       uint32_t,                           tgid1,                  ,
                  TGID2,       uint32_t,                           tgid2,                  ,
                  DOMAIN, uint32_t, part,   "[maxPartitions]",
                  DOMAIN, uint32_t, fidx,   "[maxNaf]",
                  DOMAIN, uint32_t, slot,   "[curBatch]",
                  GRID,   uint32_t, groups, "[min(maxPartitions,256),maxNaf,curBatch]",
                  GRID,   uint32_t, threads,"[32,1,1]")
{
    getPartitionSplitsOrdinalBatchImpl(args.curBatch, args.nf, args.maxNaf, args.maxNab, args.width,
                                       treeTrainingInfo, bucketNumbers, activeFeatureList, featureIsOrdinal,
                                       buckets, wAll, featurePartitionSplits, treeDepthInfo, batchState,
                                       tgid0, gsz0 / lsz0, tgid1, tgid2, lid0, lsz0);
}

typedef struct GetPartitionSplitsSubsetBatchArgs {
    uint32_t curBatch;
    uint32_t nf;
    uint32_t maxNaf;
    uint32_t maxSubNaf;
    uint32_t maxNab;
    uint32_t width;
    uint32_t wLocalSize;
} GetPartitionSplitsSubsetBatchArgs;
UKL_REFLECT_STRUCT(GetPartitionSplitsSubsetBatchArgs, curBatch, nf, maxNaf, maxSubNaf, maxNab, width, wLocalSize)

UKL_DEFINE_KERNEL(randomforest_kernels, getPartitionSplitsSubsetBatchKernel,
                  ARGS,        GetPartitionSplitsSubsetBatchArgs, args,                   ,
                  CONSTBUFFER, TreeTrainingInfo,                  treeTrainingInfo,       "[curBatch]",
                  ROBUFFER,    uint32_t,                          bucketNumbers,          "[curBatch * (nf + 1)]",
                  ROBUFFER,    uint32_t,                          activeFeatureList,      "[curBatch * maxNaf]",
                  ROBUFFER,    uint32_t,                          subsetFeatureFidx,      "[curBatch * maxSubNaf]",
                  ROBUFFER,    uint32_t,                          featureIsOrdinal,       "[nf]",
                  ROBUFFER,    W,                                 buckets,                "[curBatch * width * maxNab]",
                  ROBUFFER,    W,                                 wAll,                   "[curBatch * width]",
                  RWBUFFER,    PartitionSplit,                    featurePartitionSplits, "[curBatch * width * maxNaf]",
                  ROBUFFER,    TreeDepthInfo,                     treeDepthInfo,          "[curBatch]",
                  RWLOCAL,     WIndexed,                          wLocal,                 "[wLocalSize]",
                  SHARED,      WIndexed,                          wStartBest,             2,
                  SHARED,      WIndexed,                          wRanked,                MAX_CATEGORICAL_BUCKETS,
                  SHARED,      uint16_t,                          ranked,                 MAX_CATEGORICAL_BUCKETS,
                  TGID0,       uint32_t,                          tgid0,                  ,
                  GSZ0,        uint32_t,                          gsz0,                   ,
                  LID0,        uint32_t,                          lid0,                   ,
                  LSZ0,        uint32_t,                          lsz0,                   ,
                  TGID1,       uint32_t,                          tgid1,                  ,
                  TGID2,       uint32_t,                          tgid2,                  ,
                  DOMAIN, uint32_t, part,           "[maxPartitions]",
                  DOMAIN, uint32_t, sidx,           "[maxSubNaf]",
                  DOMAIN, uint32_t, slot,           "[curBatch]",
                  TUNE,   uint32_t, localBucketMem, 2048,
                  TUNE,   uint32_t, wLocalSize,     "localBucketMem / 16",
                  GRID,   uint32_t, groups,         "[min(maxPartitions,256),maxSubNaf,curBatch]",
                  GRID,   uint32_t, threads,        "[64,1,1]")
{
    getPartitionSplitsSubsetBatchImpl(args.curBatch, args.nf, args.maxNaf, args.maxSubNaf, args.maxNab, args.width,
                                      treeTrainingInfo, bucketNumbers, activeFeatureList, subsetFeatureFidx,
                                      featureIsOrdinal, buckets, wAll, featurePartitionSplits, treeDepthInfo,
                                      wLocal, args.wLocalSize, wStartBest, wRanked, ranked,
                                      tgid0, gsz0 / lsz0, tgid1, tgid2, lid0, lsz0);
}

typedef struct GetPartitionSplitsBatchArgs {
    uint32_t curBatch;
    uint32_t nf;
    uint32_t maxNaf;
    uint32_t maxNab;
    uint32_t width;
    uint32_t wLocalSize;
} GetPartitionSplitsBatchArgs;
UKL_REFLECT_STRUCT(GetPartitionSplitsBatchArgs, curBatch, nf, maxNaf, maxNab, width, wLocalSize)

UKL_DEFINE_KERNEL(randomforest_kernels, getPartitionSplitsBatchKernel,
                  ARGS,        GetPartitionSplitsBatchArgs, args,                   ,
                  CONSTBUFFER, TreeTrainingInfo,            treeTrainingInfo,       "[curBatch]",
                  ROBUFFER, uint32_t,                    bucketNumbers,          "[curBatch * (nf + 1)]",
                  ROBUFFER, uint32_t,                    activeFeatureList,      "[curBatch * maxNaf]",
                  ROBUFFER, uint32_t,                    featureIsOrdinal,       "[nf]",
                  ROBUFFER, W,                           buckets,                "[curBatch * width * maxNab]",
                  ROBUFFER, W,                           wAll,                   "[curBatch * width]",
                  RWBUFFER, PartitionSplit,              featurePartitionSplits, "[curBatch * width * maxNaf]",
                  ROBUFFER, TreeDepthInfo,               treeDepthInfo,          "[curBatch]",
                  WORD,     BatchState,                  batchState,             "[1]",
                  RWLOCAL,  WIndexed,                    wLocal,                 "[wLocalSize]",
                  SHARED,   WIndexed,                    wStartBest,             2,
                  SHARED,   WIndexed,                    wRanked,                MAX_CATEGORICAL_BUCKETS,
                  SHARED,   uint16_t,                    ranked,                 MAX_CATEGORICAL_BUCKETS,
                  TGID0,    uint32_t,                    tgid0,                  ,
                  GSZ0,     uint32_t,                    gsz0,                   ,
                  LID0,     uint32_t,                    lid0,                   ,
                  LSZ0,     uint32_t,                    lsz0,                   ,
                  TGID1,    uint32_t,                    tgid1,                  ,
                  TGID2,    uint32_t,                    tgid2,                  ,
                  DOMAIN, uint32_t, part,           "[maxPartitions]",
                  DOMAIN, uint32_t, fidx,           "[maxNaf]",
                  DOMAIN, uint32_t, slot,           "[curBatch]",
                  TUNE,   uint32_t, localBucketMem, 2048,
                  TUNE,   uint32_t, wLocalSize,     "localBucketMem / 16",
                  GRID,   uint32_t, groups,         "[min(maxPartitions,256),maxNaf,curBatch]",
                  GRID,   uint32_t, threads,        "[64,1,1]")
{
    getPartitionSplitsBatchImpl(args.curBatch, args.nf, args.maxNaf, args.maxNab, args.width,
                                treeTrainingInfo, bucketNumbers, activeFeatureList, featureIsOrdinal,
                                buckets, wAll, featurePartitionSplits, treeDepthInfo, batchState,
                                wLocal, args.wLocalSize, wStartBest, wRanked, ranked,
                                tgid0, gsz0 / lsz0, tgid1, tgid2, lid0, lsz0);
}

typedef struct BestSplitAndAssignBatchArgs {
    uint32_t curBatch;
    uint32_t maxNaf;
    uint32_t width;
    uint32_t splitsStride;
    uint32_t doAssign;
    uint32_t hasSubsets;
} BestSplitAndAssignBatchArgs;
UKL_REFLECT_STRUCT(BestSplitAndAssignBatchArgs, curBatch, maxNaf, width, splitsStride, doAssign, hasSubsets)

UKL_DEFINE_KERNEL(randomforest_kernels, bestSplitAndAssignBatchKernel,
                  ARGS,     BestSplitAndAssignBatchArgs, args,                      ,
                  ROBUFFER, TreeTrainingInfo,            treeTrainingInfo,          "[curBatch]",
                  RWBUFFER, TreeDepthInfo,               treeDepthInfo,             "[curBatch]",
                  ROBUFFER, PartitionSplit,              featurePartitionSplits,    "[curBatch * width * maxNaf]",
                  RWBUFFER, PartitionIndex,              partitionIndexes,          "[curBatch * width]",
                  RWBUFFER, IndexedPartitionSplit,       allPartitionSplits,        "[curBatch * splitsStride]",
                  RWBUFFER, PartitionInfo,               partitionInfo,             "[curBatch * width]",
                  RWBUFFER, uint8_t,                     smallSideIndexes,          "[curBatch * width]",
                  RWBUFFER, uint16_t,                    smallSideIndexToPartition, "[curBatch * 256]",
                  WORD,     BatchState,                  batchState,                "[1]",
                  RWLOCAL,  uint16_t,                    inactivePartitions,        "[width]",
                  SHARED,   atomic_uint,                 scratch,                   1,
                  TGID0,    uint32_t,                    tgid0,                     ,
                  LANE,     uint16_t,                    lane_id,                   ,
                  NLANES,   uint16_t,                    num_lanes,                 ,
                  DOMAIN, uint32_t, slot,    "[curBatch]",
                  GRID,   uint32_t, groups,  "[curBatch]",
                  GRID,   uint32_t, threads, "[32]")
{
    bestSplitAndAssignBatchImpl(args.curBatch, args.maxNaf, args.width, args.splitsStride, args.doAssign,
                                args.hasSubsets,
                                treeTrainingInfo, treeDepthInfo, featurePartitionSplits,
                                partitionIndexes, allPartitionSplits, partitionInfo,
                                smallSideIndexes, smallSideIndexToPartition, batchState,
                                inactivePartitions, scratch, tgid0, lane_id, num_lanes);
}

typedef struct ClearBucketsBatchArgs {
    uint32_t curBatch;
    uint32_t maxNab;
    uint32_t width;
} ClearBucketsBatchArgs;
UKL_REFLECT_STRUCT(ClearBucketsBatchArgs, curBatch, maxNab, width)

UKL_DEFINE_KERNEL(randomforest_kernels, clearBucketsBatchKernel,
                  ARGS,        ClearBucketsBatchArgs, args,                       ,
                  CONSTBUFFER, TreeTrainingInfo,      treeTrainingInfo,           "[curBatch]",
                  ROBUFFER,    TreeDepthInfo,         treeDepthInfo,              "[curBatch]",
                  RWBUFFER,    W,                     buckets,                    "[curBatch * width * maxNab]",
                  RWBUFFER,    W,                     wAll,                       "[curBatch * width]",
                  RWBUFFER,    uint32_t,              numNonZeroDirectionIndices, "[curBatch]",
                  CONSTBUFFER, uint8_t,               smallSideIndexes,           "[curBatch * width]",
                  TGID0,    uint32_t,              tgid0,                      ,
                  GSZ0,     uint32_t,              gsz0,                       ,
                  GID1,     uint32_t,              gid1,                       ,
                  TGID2,    uint32_t,              tgid2,                      ,
                  DOMAIN, uint32_t, part,          "[maxPartitions]",
                  DOMAIN, uint32_t, bucket,        "[maxNab]",
                  DOMAIN, uint32_t, slot,          "[curBatch]",
                  TUNE,   uint32_t, gridBlockSize, 256,
                  GRID,   uint32_t, groups,        "[min(maxPartitions,256),ceilDiv(maxNab,gridBlockSize),curBatch]",
                  GRID,   uint32_t, threads,       "[1,gridBlockSize,1]")
{
    clearBucketsBatchImpl(args.curBatch, args.maxNab, args.width,
                          treeTrainingInfo, treeDepthInfo, buckets, wAll, numNonZeroDirectionIndices,
                          smallSideIndexes, tgid0, gsz0, gid1, tgid2);
}

typedef struct UpdatePartitionNumbersBatchArgs {
    uint32_t curBatch;
    uint32_t numRows;
    uint32_t nf;
    uint32_t width;
    uint32_t splitsStride;
} UpdatePartitionNumbersBatchArgs;
UKL_REFLECT_STRUCT(UpdatePartitionNumbersBatchArgs, curBatch, numRows, nf, width, splitsStride)

UKL_DEFINE_KERNEL(randomforest_kernels, updatePartitionNumbersBatchKernel,
                  ARGS,        UpdatePartitionNumbersBatchArgs,  args,                       ,
                  CONSTBUFFER, TreeTrainingInfo,                 treeTrainingInfo,           "[curBatch]",
                  ROBUFFER,    TreeDepthInfo,                    treeDepthInfo,              "[curBatch]",
                  RWBUFFER,    RowPartitionInfo,                 partitions,                 "[curBatch * numRows]",
                  RWBUFFER,    uint32_t,                         directions,                 "[curBatch * ((numRows + 31) / 32)]",
                  RWBUFFER,    uint32_t,                         numNonZeroDirectionIndices, "[curBatch]",
                  RWBUFFER,    UpdateWorkEntry,                  nonZeroDirectionIndices,    "[curBatch * (numRows / 2 + 2)]",
                  ROBUFFER,    uint8_t,                          smallSideIndexes,           "[curBatch * width]",
                  ROBUFFER,    IndexedPartitionSplit,            allPartitionSplits,         "[curBatch * splitsStride]",
                  ROBUFFER,    PartitionInfo,                    partitionInfo,              "[curBatch * width]",
                  ROBUFFER,    uint32_t,                         bucketData,                 "[bucketDataLength]",
                  CONSTBUFFER, uint32_t,                         bucketDataOffsets,          "[nf + 1]",
                  CONSTBUFFER, uint32_t,                         bucketNumbers,              "[curBatch * (nf + 1)]",
                  CONSTBUFFER, uint32_t,                         bucketEntryBits,            "[nf]",
                  CONSTBUFFER, uint32_t,                         featureIsOrdinal,           "[nf]",
                  ROBUFFER, float,                            decodedRows,                "[numBags * numRows * 2]",
                  SHARED,   UpdatePartitionNumbersLocalState, localState,                 1,
                  GID0,     uint32_t,                         gid0,                       ,
                  GSZ0,     uint32_t,                         gsz0,                       ,
                  LID0,     uint32_t,                         lid0,                       ,
                  LSZ0,     uint32_t,                         lsz0,                       ,
                  TGID1,    uint32_t,                         tgid1,                      ,
                  DOMAIN, uint32_t, r,               "[numRows]",
                  DOMAIN, uint32_t, slot,            "[curBatch]",
                  TUNE,   uint32_t, threadsPerBlock, 256,
                  TUNE,   uint32_t, blocksPerGrid,   16,
                  GRID,   uint32_t, groups,          "[blocksPerGrid,curBatch]",
                  GRID,   uint32_t, threads,         "[threadsPerBlock,1]")
{
    updatePartitionNumbersBatchImpl(args.curBatch, args.numRows, args.nf, args.width, args.splitsStride,
                                    treeTrainingInfo, treeDepthInfo, partitions, directions,
                                    numNonZeroDirectionIndices, nonZeroDirectionIndices, smallSideIndexes,
                                    allPartitionSplits, partitionInfo,
                                    bucketData, bucketDataOffsets, bucketNumbers, bucketEntryBits,
                                    featureIsOrdinal, decodedRows, localState,
                                    gid0, gsz0, lid0, lsz0, tgid1);
}

typedef struct UpdateBucketsBatchArgs {
    uint32_t curBatch;
    uint32_t numRows;
    uint32_t nf;
    uint32_t maxNaf;
    uint32_t maxNab;
    uint32_t width;
    uint32_t maxLocalBuckets;
} UpdateBucketsBatchArgs;
UKL_REFLECT_STRUCT(UpdateBucketsBatchArgs, curBatch, numRows, nf, maxNaf, maxNab, width, maxLocalBuckets)

UKL_DEFINE_KERNEL(randomforest_kernels, updateBucketsBatchKernel,
                  ARGS,        UpdateBucketsBatchArgs,  args,                       ,
                  CONSTBUFFER, TreeTrainingInfo,        treeTrainingInfo,           "[curBatch]",
                  ROBUFFER,    TreeDepthInfo,           treeDepthInfo,              "[curBatch]",
                  ROBUFFER,    RowPartitionInfo,        partitions,                 "[curBatch * numRows]",
                  RWBUFFER,    uint32_t,                directions,                 "[curBatch * ((numRows + 31) / 32)]",
                  ROBUFFER,    uint32_t,                numNonZeroDirectionIndices, "[curBatch]",
                  RWBUFFER,    UpdateWorkEntry,         nonZeroDirectionIndices,    "[curBatch * (numRows / 2 + 2)]",
                  RWBUFFER,    W,                       buckets,                    "[curBatch * width * maxNab]",
                  RWBUFFER,    W,                       wAll,                       "[curBatch * width]",
                  CONSTBUFFER, uint8_t,                 smallSideIndexes,           "[curBatch * width]",
                  CONSTBUFFER, uint16_t,                smallSideIndexToPartition,  "[curBatch * 256]",
                  ROBUFFER, float,                   decodedRows,                "[numBags * numRows * 2]",
                  ROBUFFER, uint32_t,                bucketData,                 "[bucketDataLength]",
                  ROBUFFER, uint32_t,                bucketDataOffsets,          "[nf + 1]",
                  ROBUFFER, uint32_t,                bucketNumbers,              "[curBatch * (nf + 1)]",
                  ROBUFFER, uint32_t,                bucketEntryBits,            "[nf]",
                  ROBUFFER, uint32_t,                activeFeatureList,          "[curBatch * maxNaf]",
                  ROBUFFER, uint32_t,                featureIsOrdinal,           "[nf]",
                  RWLOCAL,  W,                       wLocal,                     "[maxLocalBuckets]",
                  SHARED,   UpdateBucketsLocalState, localState,                 1,
                  GID0,     uint32_t,                gid0,                       ,
                  GSZ0,     uint32_t,                gsz0,                       ,
                  LID0,     uint32_t,                lid0,                       ,
                  LSZ0,     uint32_t,                lsz0,                       ,
                  TGID1,    uint32_t,                tgid1,                      ,
                  TGID2,    uint32_t,                tgid2,                      ,
                  DOMAIN, uint32_t, r,               "[numRows]",
                  DOMAIN, uint32_t, fidx_plus_1,     "[maxNaf + 1]",
                  DOMAIN, uint32_t, slot,            "[curBatch]",
                  TUNE,   uint32_t, localBucketMem,  16384,
                  TUNE,   uint32_t, maxLocalBuckets, "localBucketMem / 12",
                  TUNE,   uint32_t, threadsPerBlock, 256,
                  TUNE,   uint32_t, blocksPerGrid,   4,
                  GRID,   uint32_t, groups,          "[blocksPerGrid,maxNaf + 1,curBatch]",
                  GRID,   uint32_t, threads,         "[threadsPerBlock,1,1]")
{
    updateBucketsBatchImpl(args.curBatch, args.numRows, args.nf, args.maxNaf, args.maxNab, args.width,
                           treeTrainingInfo, treeDepthInfo, partitions, directions,
                           numNonZeroDirectionIndices, nonZeroDirectionIndices, buckets, wAll,
                           smallSideIndexes, smallSideIndexToPartition, decodedRows,
                           bucketData, bucketDataOffsets, bucketNumbers, bucketEntryBits,
                           activeFeatureList, featureIsOrdinal, wLocal, args.maxLocalBuckets, localState,
                           tgid1, lid0, lsz0, gid0, gsz0, tgid2);
}

typedef struct FixupBucketsBatchArgs {
    uint32_t curBatch;
    uint32_t maxNab;
    uint32_t width;
} FixupBucketsBatchArgs;
UKL_REFLECT_STRUCT(FixupBucketsBatchArgs, curBatch, maxNab, width)

UKL_DEFINE_KERNEL(randomforest_kernels, fixupBucketsBatchKernel,
                  ARGS,        FixupBucketsBatchArgs, args,             ,
                  CONSTBUFFER, TreeTrainingInfo,      treeTrainingInfo, "[curBatch]",
                  ROBUFFER, TreeDepthInfo,         treeDepthInfo,    "[curBatch]",
                  RWBUFFER, W,                     buckets,          "[curBatch * width * maxNab]",
                  RWBUFFER, W,                     wAll,             "[curBatch * width]",
                  ROBUFFER, PartitionInfo,         partitionInfo,    "[curBatch * width]",
                  ROBUFFER, uint8_t,               smallSideIndexes, "[curBatch * width]",
                  TGID0,    uint32_t,              tgid0,            ,
                  GSZ0,     uint32_t,              gsz0,             ,
                  GID1,     uint32_t,              gid1,             ,
                  TGID2,    uint32_t,              tgid2,            ,
                  DOMAIN, uint32_t, part,          "[maxPartitions]",
                  DOMAIN, uint32_t, bucket,        "[maxNab]",
                  DOMAIN, uint32_t, slot,          "[curBatch]",
                  TUNE,   uint32_t, gridBlockSize, 256,
                  GRID,   uint32_t, groups,        "[min(maxPartitions,256),ceilDiv(maxNab,gridBlockSize),curBatch]",
                  GRID,   uint32_t, threads,       "[1,gridBlockSize,1]")
{
    fixupBucketsBatchImpl(args.curBatch, args.maxNab, args.width,
                          treeTrainingInfo, treeDepthInfo, buckets, wAll, partitionInfo, smallSideIndexes,
                          gid1, tgid0, gsz0, tgid2);
}

typedef struct CopyContinuationBatchArgs {
    uint32_t curBatch;
    uint32_t numRows;
    uint32_t width;
    uint32_t treeMaxDepth;
} CopyContinuationBatchArgs;
UKL_REFLECT_STRUCT(CopyContinuationBatchArgs, curBatch, numRows, width, treeMaxDepth)

UKL_DEFINE_KERNEL(randomforest_kernels, copyContinuationBatchKernel,
                  ARGS,     CopyContinuationBatchArgs, args,                ,
                  ROBUFFER, TreeDepthInfo,             treeDepthInfo,       "[curBatch]",
                  ROBUFFER, RowPartitionInfo,          partitionsIn,        "[curBatch * numRows]",
                  ROBUFFER, W,                         wAllIn,              "[curBatch * width]",
                  ROBUFFER, PartitionIndex,            partitionIndexesIn,  "[curBatch * width]",
                  RWBUFFER, RowPartitionInfo,          partitionsOut,       "[curBatch * numRows]",
                  RWBUFFER, W,                         wAllOut,             "[curBatch * width]",
                  RWBUFFER, PartitionIndex,            partitionIndexesOut, "[curBatch * width]",
                  GID0,     uint32_t,                  gid0,                ,
                  GID1,     uint32_t,                  gid1,                ,
                  DOMAIN, uint32_t, i,               "[max(numRows,width)]",
                  DOMAIN, uint32_t, slot,            "[curBatch]",
                  TUNE,   uint32_t, threadsPerBlock, 256,
                  GRID,   uint32_t, groups,          "[ceilDiv(max(numRows,width),threadsPerBlock),curBatch]",
                  GRID,   uint32_t, threads,         "[threadsPerBlock,1]")
{
    copyContinuationBatchImpl(args.curBatch, args.numRows, args.width, args.treeMaxDepth,
                              treeDepthInfo, partitionsIn, wAllIn, partitionIndexesIn,
                              partitionsOut, wAllOut, partitionIndexesOut, gid0, gid1);
}
