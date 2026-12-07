/** randomforest_kernels_common.h                                     -*- C++ -*-
    Jeremy Barnes, 13 October 2018
    Copyright (c) 2018 mldb.ai inc.  All rights reserved.
    This file is part of MLDB. Copyright 2016 mldb.ai inc. All rights reserved.
    Used here under the Apache License, Version 2.0: MLDB's license is https://github.com/mldbai/mldb/blob/e3caed6fa44782d08eb640702fd60e9a2576d939/LICENSE

    Common files for OpenCL kernels.
*/

#include "mldb/block/ukl/ukl_shim.h"

#define W W32

static const __constant float VAL_2_HL = 1.0f * (1UL << 30);
static const __constant float HL_2_VAL = 1.0f / (1UL << 30);
static const __constant float ADD_TO_ROUND = 0.5f / (1UL << 30);

UKL_FUNCTION(v1,uint32_t,createMask32)(uint32_t numBits)
{
    return numBits >= 32 ? -1 : (((uint32_t)1 << numBits) - 1);
}

UKL_FUNCTION(v1,uint64_t,createMask64)(uint32_t numBits)
{
    return numBits >= 64 ? -1 : (((uint64_t)1 << numBits) - 1);
}

UKL_FUNCTION(v1,uint64_t,extractBitRange64)(ROBUFFER(uint64_t) data,
                                  uint32_t numBits,
                                  uint32_t entryNumber,
                                  uint64_t mask,
                                  uint32_t dataLength)
{
    long bitNumber = numBits * (long)entryNumber;
    //if (bitNumber >= INT_MAX) {
    //    printf("bit number requires > 32 bits: %ld\n", bitNumber); 
    //}
    uint32_t wordNumber = bitNumber >> 6;
    uint32_t wordOffset = bitNumber - (wordNumber << 6);

    if (wordNumber >= dataLength) {
        //printf("OUT OF RANGE WORD %d vs %d\n", wordNumber, dataLength);
        return 0;
    }
    
    //return data[wordNumber];
    
    //printf("reading word number %d in worker %ld\n",
    //       wordNumber, get_global_id(0));
    
    //printf("wordNumber = %d, bitNumber = %d\n", wordNumber, wordOffset);
    
    uint32_t bottomBits = min(numBits, 64 - wordOffset);
    uint32_t topBits = numBits - bottomBits;

    //printf("numBits = %d, bottomBits = %d, topBits = %d\n",
    //       numBits, bottomBits, topBits);
    
    //uint64_t mask = createMask64(numBits);

    //printf("mask = %016lx\n", mask);
    
    uint64_t val = data[wordNumber];

    //printf("val = %016lx\n", val);

    val >>= wordOffset;

    if (topBits > 0) {
        uint64_t val2 = data[wordNumber + 1];
        val = val | val2 << bottomBits;
    }
    val = val & mask;
    //printf("val out = %016lx\n", val);
    return val;
}

UKL_FUNCTION(v1,uint16_t,extract16BitRange32)(ROBUFFER(uint32_t) data,
                                    uint16_t numBits,
                                    uint32_t entryNumber)
{
    uint32_t bitNumber = numBits * entryNumber;
    uint32_t wordNumber = bitNumber / 32;
    uint16_t wordOffset = bitNumber % 32;

    uint16_t bottomBits = min((uint16_t)numBits, (uint16_t)(32 - wordOffset));
    uint16_t topBits = numBits - bottomBits;

    if (topBits == 0) {
        return extract_bits(data[wordNumber], wordOffset, bottomBits);
    }
    else {
        // Two loads of a word, not one of a uint2: `data + wordNumber` is only 4-byte aligned, and an 8-byte load
        // from it faults on CUDA (Apple's GPUs tolerate it).
        uint16_t bottom = extract_bits(data[wordNumber], wordOffset, bottomBits);
        return bottom | extract_bits(data[wordNumber + 1], 0, topBits) << bottomBits;
    }
}

typedef enum WeightFormat {
    WF_INT_MULTIPLE,  ///< Stored as an int multiplied by a constant
    WF_TABLE,         ///< Stored as an index into a fixed table
    WF_FLOAT          ///< Stored directly as a 32 bit float
} WeightFormat;

UKL_FUNCTION(v1,float,decodeWeight)(uint32_t bits, WeightFormat floatEncoding, float baseMultiplier,
                   ROBUFFER(float) table)
{
    // Upstream forced this branch (`|| true`), so rows with table or float weights decoded as garbage on the
    // device.
    if (floatEncoding == WF_INT_MULTIPLE) {
        return bits * baseMultiplier;
    }
    else if (floatEncoding == WF_FLOAT) {
        return reinterpretIntAsFloat(bits);
    }
    else if (floatEncoding == WF_TABLE) {
        return table[bits];
    }
    else return INFINITY;
}

typedef struct DecodedRow {
    uint32_t example;
    float weight;
    bool label;
} DecodedRow;

UKL_FUNCTION(v1,DecodedRow,getDecodedRow)(uint32_t rowNumber,

                   ROBUFFER(uint64_t) rowData,
                   uint32_t rowDataLength,
                   uint32_t totalBits,
                   uint32_t weightBits,
                   uint32_t exampleBits,
                   uint32_t numRows,

                   WeightFormat weightEncoding,
                   float weightMultiplier,
                   ROBUFFER(float) weightTable,
                   
                   uint64_t mask,
                   uint32_t exampleMask,
                   uint32_t weightMask,
                   uint64_t labelMask)
{
    //*example = rowNumber;
    //*weight = weightMultiplier;
    //*label = (rowNumber % 4 == 0);
    //return;
    uint64_t bits = extractBitRange64(rowData, totalBits, rowNumber, mask,
                                      rowDataLength);
    //printf("rowNum %d bits = %016lx weightBits = %d exampleBits = %d\n",
    //       rowNumber, bits, weightBits, exampleBits);
    //printf("exampleMask = %016lx example = %016lx\n",
    //       createMask64(exampleBits),
    //       bits & createMask64(exampleBits));
    DecodedRow result;
    result.example = exampleBits == 0 ? rowNumber : bits & exampleMask;
    result.weight = decodeWeight((bits >> exampleBits) & weightMask,
                                 weightEncoding, weightMultiplier, weightTable);
    result.label = (bits & labelMask) != 0;
    return result;
}

UKL_FUNCTION(v1,uint16_t,getBucket)(uint32_t exampleNum,
                          ROBUFFER(uint32_t) bucketData,
                          uint32_t bucketDataLength,
                          uint32_t bucketBits,
                          uint32_t numBuckets)
{
    return extract16BitRange32(bucketData, bucketBits, exampleNum);
}

typedef struct W32 {
    int32_t vals[2];
    int32_t count;
} W32;

typedef struct W32A {
    atomic_int vals[2];
    atomic_int count;
} W32A;

typedef W32A WAtomic;

// Struct with an extra index field used for sorting (local only)
typedef struct WIndexed {
    W w;
    int32_t index;
} WIndexed;

#define W_INIT { { 0, 0}, 0 }
#define W_INDEXED_INIT { W_INIT, 0 }

UKL_FUNCTION(v1,void,zeroW)(RWLOCAL(W) w)
{
    w->vals[0] = 0;
    w->vals[1] = 0;
    w->count = 0;
}

UKL_FUNCTION(v1,int32_t,encodeW)(float f)
{
    int32_t result = (f + ADD_TO_ROUND) * VAL_2_HL;
    //printf("encoding %g (%08x) to %g (%08x) to %ld, ADD_TO_ROUND = %g, VAL_2_HL = %g\n",
    //       f, as_int(f),
    //       (f + ADD_TO_ROUND) * VAL_2_HL, as_int((f + ADD_TO_ROUND) * VAL_2_HL),
    //       result, ADD_TO_ROUND, VAL_2_HL);
    return result;
}

UKL_FUNCTION(v1,float,decodeW)(int32_t v)
{
    return v * HL_2_VAL;
}

UKL_FUNCTION(v1,float,decodeWf)(int32_t v)
{
    return v * HL_2_VAL;
}

UKL_FUNCTION(v1,void,incrementWLocal)(__local W * wIn, bool label, float weight)
{
    UKL_LOCAL_PTR(WAtomic) w = UKL_LOCAL_PTR_CAST(WAtomic)wIn;
    int32_t inc = encodeW(weight);
    atom_add_local(&w->vals[label ? 1 : 0], inc);
    atom_inc_local(&w->count);
}

UKL_FUNCTION(v1,void,decrementWLocal)(__local W * wIn, bool label, float weight)
{
    UKL_LOCAL_PTR(WAtomic) w = UKL_LOCAL_PTR_CAST(WAtomic)wIn;
    int32_t inc = encodeW(weight);
    ukl_assert(wIn->count > 0);
    atom_sub_local(&w->vals[label ? 1 : 0], inc);
    atom_dec_local(&w->count);
}

UKL_FUNCTION(v1,void,incrementWGlobal)(UKL_GLOBAL_PTR(W) wIn, bool label, float weight)
{
    UKL_GLOBAL_PTR(WAtomic) w = UKL_GLOBAL_PTR_CAST(WAtomic)wIn;
    int32_t inc = encodeW(weight);
    atom_add(&w->vals[label ? 1 : 0], inc);
    atom_inc(&w->count);
}

// A row's weights to false and true (decodedRows holds two floats a row): each side's weight added where it is not
// zero, so a classification row (whose weight is all on its label's side) costs what upstream's did.
UKL_FUNCTION(v1,void,addRowLocal)(__local W * wIn, float wFalse, float wTrue)
{
    UKL_LOCAL_PTR(WAtomic) w = UKL_LOCAL_PTR_CAST(WAtomic)wIn;
    if (wFalse != 0.0f)
        atom_add_local(&w->vals[0], encodeW(wFalse));
    if (wTrue != 0.0f)
        atom_add_local(&w->vals[1], encodeW(wTrue));
    atom_inc_local(&w->count);
}

UKL_FUNCTION(v1,void,addRowGlobal)(UKL_GLOBAL_PTR(W) wIn, float wFalse, float wTrue)
{
    UKL_GLOBAL_PTR(WAtomic) w = UKL_GLOBAL_PTR_CAST(WAtomic)wIn;
    if (wFalse != 0.0f)
        atom_add(&w->vals[0], encodeW(wFalse));
    if (wTrue != 0.0f)
        atom_add(&w->vals[1], encodeW(wTrue));
    atom_inc(&w->count);
}

UKL_FUNCTION(v1,void,incrementWOut)(UKL_GLOBAL_PTR(W) wOut_, __local const W * wIn)
{
    UKL_GLOBAL_PTR(WAtomic) wOut = UKL_GLOBAL_PTR_CAST(WAtomic)wOut_;
    if (wIn->count == 0)
        return;
    if (wIn->vals[0] != 0)
        atom_add(&wOut->vals[0], wIn->vals[0]);
    if (wIn->vals[1] != 0)
        atom_add(&wOut->vals[1], wIn->vals[1]);
    atom_add(&wOut->count,   wIn->count);
}

UKL_FUNCTION(v1,void,decrementWOutGlobal)(UKL_GLOBAL_PTR(W) wOut_, UKL_GLOBAL_PTR(const W) wIn)
{
    UKL_GLOBAL_PTR(WAtomic) wOut = UKL_GLOBAL_PTR_CAST(WAtomic)wOut_;
    if (wIn->count == 0)
        return;
    ukl_assert_greater_equal(wOut->count, wIn->count);
    if (wIn->vals[0] != 0)
        atom_sub(&wOut->vals[0], wIn->vals[0]);
    if (wIn->vals[1] != 0)
        atom_sub(&wOut->vals[1], wIn->vals[1]);
    atom_sub(&wOut->count, wIn->count);
}

// Take a bit-compressed representation of rows, and turn it into a
// decompressed version with one float per row (the sign gives the
// label, and the magnitude gives the weight).
//
// This is a 1D kernel over the array of rows, not very complicated

UKL_FUNCTION(v1,void,
decompressRowsImpl)(ROBUFFER(uint64_t) rowData,
                         uint32_t rowDataLength,
                         uint16_t weightBits,
                         uint16_t exampleNumBits,
                         uint32_t numRows,
                     
                         WeightFormat weightFormat,
                         float weightMultiplier,
                         ROBUFFER(float) weightData,
                         uint32_t numTargets,
                         ROBUFFER(float) targets,
                     
                         RWBUFFER(float) decodedRowsOut,
                         uint32_t workerId, uint32_t numWorkers)
{
    uint32_t totalBits = weightBits + exampleNumBits + 1;  // 1 is for the label

    uint64_t mask = createMask64(totalBits);
    uint32_t exampleMask = createMask32(exampleNumBits);
    uint32_t weightMask = createMask32(weightBits);
    // The label is above the weight and example bits, which with 32 weight bits (WF_FLOAT) is past bit 31: upstream
    // shifted a 32 bit 1, so those labels were lost.
    uint64_t labelMask = ((uint64_t)1 << (weightBits + exampleNumBits));

    for (uint32_t rowNumber = workerId;  rowNumber < numRows; rowNumber += numWorkers) {

        DecodedRow row = getDecodedRow(rowNumber, rowData, rowDataLength,
                      totalBits, weightBits, exampleNumBits, numRows,
                      weightFormat, weightMultiplier, weightData,
                      mask, exampleMask, weightMask, labelMask);

        // The row's weights to false and true: its label's side has its weight, or a regression row's target t
        // (by example) gives w (1 - t) and w t.
        float t = numTargets != 0 ? targets[row.example] : (row.label ? 1.0f : 0.0f);
        // One rounding (as the host's `row_weights`): fast math may not contract it differently.
        decodedRowsOut[2 * rowNumber] = fma(-row.weight, t, row.weight);
        decodedRowsOut[2 * rowNumber + 1] = row.weight * t;
    }
}

UKL_FUNCTION(v1,uint32_t,testRow)(uint32_t rowId,
                 ROBUFFER(float) rowData,
                 uint32_t numRows,
                 
                 ROBUFFER(uint32_t) bucketData,
                 uint32_t bucketDataLength,
                 uint32_t bucketBits,
                 uint32_t numBuckets,

                 RWLOCAL(W) w,
                 RWBUFFER(W) wOut,
                 uint32_t maxLocalBuckets);

UKL_FUNCTION(v1,void,printW)(RWBUFFER(W) w)
{
    //printf("{\"v\":[%f,%f],\"c\":%d}", decodeWf(w->vals[0]), decodeWf(w->vals[1]), w->count);
}

UKL_FUNCTION(v1,uint32_t,testRow)
                (uint32_t rowId,
                 ROBUFFER(float) rowData,
                 uint32_t numRows,
                 
                 ROBUFFER(uint32_t) bucketData,
                 uint32_t bucketDataLength,
                 uint32_t bucketBits,
                 uint32_t numBuckets,

                 RWLOCAL(W) w,
                 RWBUFFER(W) wOut,
                 uint32_t maxLocalBuckets)
{
    uint32_t exampleNum = rowId;
    float wFalse = rowData[2 * rowId];
    float wTrue = rowData[2 * rowId + 1];
    // A row with no weight is not in the tree (a row sample's rows weighed by a tree): it counts nothing.
    if (wFalse == 0 && wTrue == 0)
        return 0;
    //int f = get_global_id(0);
    uint16_t bucket
        = getBucket(exampleNum, bucketData, bucketDataLength,
                    bucketBits, numBuckets);

#if 0
    if (bucket >= numBuckets) {
        printf("ERROR BUCKET NUMBER: got %d numBuckets %d row %d feature %d\n",
               bucket, numBuckets, rowId, (int)get_global_id(0));
        return 0;
    }
#endif

    //if (f == 0 && bucket == 1) {
    //    printf("feat %d row %d bucket %d of %d weight %f label %d\n",
    //            f, rowId, bucket, numBuckets, weight, label);
    //}

    if (bucket < maxLocalBuckets) {
        addRowLocal(&w[bucket], wFalse, wTrue);
    }
    else {
        addRowGlobal(&wOut[bucket], wFalse, wTrue);
    }

    return bucket;
}

SYNC_FUNCTION(v1,
void, testFeatureImpl)
                 (ROBUFFER(float) decodedRows,
                  uint32_t numRows, 
                  ROBUFFER(uint32_t) bucketData,
                  ROBUFFER(uint32_t) bucketDataOffsets,
                  ROBUFFER(uint32_t) bucketNumbers,
                  ROBUFFER(uint32_t) bucketEntryBits,
 
                  ROBUFFER(uint32_t) activeFeatureList,
 
                  RWLOCAL(W) w,
                  uint32_t maxLocalBuckets,

                  RWBUFFER(W) partitionBuckets,

                  uint32_t featureIndex,
                  uint32_t threadGroupId, uint32_t threadGroupSize,
                  uint32_t gridId, uint32_t gridSize)
{
    const uint32_t f = activeFeatureList[featureIndex];

    uint32_t bucketDataOffset = bucketDataOffsets[f];
    uint32_t bucketDataLength = bucketDataOffsets[f + 1] - bucketDataOffset;
    uint32_t numBuckets = bucketNumbers[f + 1] - bucketNumbers[f];
    bucketData += bucketDataOffset;
    uint32_t bucketBits = bucketEntryBits[f];

    RWBUFFER(W) wOut = partitionBuckets + bucketNumbers[f];

    //maxLocalBuckets = 0;  // TODO DEBUG ONLY

    for (uint32_t i = threadGroupId;  i < numBuckets && i < maxLocalBuckets;  i += threadGroupSize) {
        zeroW(w + i);
    }

    ukl_threadgroup_barrier();

    for (uint32_t rowId = gridId;  rowId < numRows;  rowId += gridSize) {
        //if (f == 0 && workGroupId == 0) {
        //    printf("testing row %d\n", rowId);
        //}
        testRow(rowId,
                decodedRows, numRows,
                bucketData, bucketDataLength, bucketBits, numBuckets,
                w, wOut, maxLocalBuckets);
    }

    ukl_threadgroup_barrier();
    
    for (uint32_t i = threadGroupId;  i < numBuckets && i < maxLocalBuckets;
         i += threadGroupSize) {
        incrementWOut(&wOut[i], &w[i]);
    }

    SYNC_RETURN();
}

// A categorical split's buckets on the left (CART's subset split), a bit per bucket (at most 512 buckets).
#define CATEGORY_SET_WORDS 16
#define MAX_CATEGORICAL_BUCKETS 512

typedef struct PartitionSplit {
    float score;
    int16_t feature;
    int16_t value;      // An ordinal split's bucket; a categorical split's number of buckets on the left
    W left;
    W right;
    uint32_t subset[CATEGORY_SET_WORDS];  // A categorical split's buckets on the left
} PartitionSplit;

#define CATEGORY_SET_INIT { 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 }
#define PARTITION_SPLIT_INIT { INFINITY, -1, -1, W_INIT, W_INIT, CATEGORY_SET_INIT }

typedef struct IndexedPartitionSplit {
    float score;
    int16_t feature;
    int16_t value;
    W left;
    W right;
    uint32_t subset[CATEGORY_SET_WORDS];
    uint32_t index;
} IndexedPartitionSplit;

#define INDEXED_PARTITION_SPLIT_INIT { INFINITY, -1, -1, W_INIT, W_INIT, CATEGORY_SET_INIT, 0 }

UKL_FUNCTION(v1,bool,inCategorySet)(ROBUFFER(uint32_t) set, uint32_t b)
{
    return b < MAX_CATEGORICAL_BUCKETS && ((set[b >> 5] >> (b & 31)) & 1) != 0;
}

// CART's order of a categorical feature's buckets: by their mean target (the true side's share of the weight),
// the empty buckets last, ties by bucket number. Exact, in the fixed point: t_a (f_b + t_b) < t_b (f_a + t_a), as
// the host's `category_before`.
UKL_FUNCTION(v1,bool,categoryBefore)(W wa, uint32_t a, W wb, uint32_t b)
{
    if ((wa.count == 0) != (wb.count == 0))
        return wb.count == 0;
    if (wa.count == 0)
        return a < b;
    int64_t fa = wa.vals[0], ta = wa.vals[1], fb = wb.vals[0], tb = wb.vals[1];
    int64_t l = ta * (fb + tb), r = tb * (fa + ta);
    return l < r || (l == r && a < b);
}

UKL_FUNCTION(v1,bool,partitionSplitDirection)(PartitionSplit split)
{
    return split.feature != -1 && split.left.count < split.right.count;
}

UKL_FUNCTION(v1,bool,indexedPartitionSplitDirection)(IndexedPartitionSplit split)
{
    return split.feature != -1 && split.left.count < split.right.count;
}

UKL_FUNCTION(v1,bool,partitionSplitDirectionGlobal)(ROBUFFER(PartitionSplit) split)
{
    return partitionSplitDirection(*split);
}

UKL_FUNCTION(v1,float,nextFloat)(float val, int32_t n)
{
    int32_t ival = reinterpretFloatAsInt(val);
    ival += n;
    return reinterpretIntAsFloat(ival);
}

// Stable SQRT: take the largest value which when squared is less than or equal to the desired value
UKL_FUNCTION(v1,float,sqrt3)(float val)
{
    const float SQRT3_MULT_BEFORE = 65536.0f;
    const float SQRT3_MULT_AFTER  = 1.0f / 256.0f;

    val *= SQRT3_MULT_BEFORE;
#if defined(UKL_VEC)
    if (val <= 0.0f) return 0.0f;
    float approx = nextFloat(__ukl_sqrt(val), 1);
    if (approx * approx > val) approx = nextFloat(approx, -1);
    if (approx * approx > val) approx = nextFloat(approx, -1);
    return approx * SQRT3_MULT_AFTER;
#else
    float approx = nextFloat(sqrt(val), 3);
    while (approx * approx > val) {
        approx = nextFloat(approx, -1);
    }
    return approx * SQRT3_MULT_AFTER;
#endif
}

// SplitCriterion: upstream's score, or the variance (regression; the Gini impurity for classification).
#define SPLIT_CRITERION_SQRT 0
#define SPLIT_CRITERION_VARIANCE 1

// A side's squared error about its mean target, less what every split shares: f t / (f + t) in the accumulators'
// fixed point, by integer division (exact, as the host's `variance_fixed`; the device's float division is not).
UKL_FUNCTION(v1,int64_t,varianceFixed)(W w)
{
    int64_t f = w.vals[0], t = w.vals[1];
    return f + t <= 0 ? 0 : f * t / (f + t);
}

UKL_FUNCTION(v1,float,scoreSplit)(W wFalse, W wTrue, uint32_t criterion);

#if 1
// criterion: the score's kind (SPLIT_CRITERION_*) in the low 8 bits, the fewest rows a side may have above them.
// Infinite (no split) for a side with fewer rows, or for the variance when the split does not lower the node's own
// error (the host's `score_split`).
UKL_FUNCTION(v1,float,scoreSplit)(W wFalse, W wTrue, uint32_t criterion)
{
    int32_t minLeaf = max((int32_t)(criterion >> 8), 1);
    if (wFalse.count < minLeaf || wTrue.count < minLeaf)
        return INFINITY;
    if ((criterion & 0xff) == SPLIT_CRITERION_VARIANCE) {
        int64_t q = varianceFixed(wFalse) + varianceFixed(wTrue);
        W wAll = { { wFalse.vals[0] + wTrue.vals[0], wFalse.vals[1] + wTrue.vals[1] }, wFalse.count + wTrue.count };
        if (q >= varianceFixed(wAll))
            return INFINITY;
        return (float)q * HL_2_VAL;
    }
    float arg1 = decodeWf(wFalse.vals[0]) * decodeWf(wFalse.vals[1]);
    float arg2 = decodeWf(wTrue.vals[0])  * decodeWf(wTrue.vals[1]);
    float sr1 = sqrt3(arg1);
    float sr2 = sqrt3(arg2);
    float score = 2.0f * (sr1 + sr2);
    return score;
}
#endif

UKL_FUNCTION(v1,void,incrementW)(__local W * out, __local const W * in);

UKL_FUNCTION(v1,void,incrementW)(__local W * out, __local const W * in)
{
    if (in->count == 0)
        return;
    out->vals[0] += in->vals[0];
    out->vals[1] += in->vals[1];
    out->count += in->count;
}

UKL_FUNCTION(v1,W,addW)(W a, W b)
{
    W out = { { a.vals[0] + b.vals[0], a.vals[1] + b.vals[1] }, a.count + b.count };
    return out;
}

UKL_FUNCTION(v1,float,scoreSplitWithBase)(W wTrue, W wAll, int64_t baseVar, uint32_t criterion)
{
    W wFalse = { { wAll.vals[0] - wTrue.vals[0],
                   wAll.vals[1] - wTrue.vals[1] },
                 wAll.count - wTrue.count };
    int32_t minLeaf = max((int32_t)(criterion >> 8), 1);
    if (wFalse.count < minLeaf || wTrue.count < minLeaf)
        return INFINITY;
    if ((criterion & 0xff) == SPLIT_CRITERION_VARIANCE) {
        int64_t q = varianceFixed(wFalse) + varianceFixed(wTrue);
        if (q >= baseVar)
            return INFINITY;
        return (float)q * HL_2_VAL;
    }
    float arg1 = decodeWf(wFalse.vals[0]) * decodeWf(wFalse.vals[1]);
    float arg2 = decodeWf(wTrue.vals[0])  * decodeWf(wTrue.vals[1]);
    return 2.0f * (sqrt3(arg1) + sqrt3(arg2));
}

// Register-only split scorer (zero W stack structs, zero frame copies in ukl_vec AOT/JIT).
static inline float scoreSplitScalars(int32_t t0, int32_t t1, int32_t tc,
                                      int32_t a0, int32_t a1, int32_t ac,
                                      int64_t baseVar, uint32_t criterion)
{
    int32_t f0 = a0 - t0;
    int32_t f1 = a1 - t1;
    int32_t fc = ac - tc;
    int32_t minLeaf = max((int32_t)(criterion >> 8), 1);
    if (fc < minLeaf || tc < minLeaf)
        return INFINITY;
    if ((criterion & 0xff) == SPLIT_CRITERION_VARIANCE) {
        int64_t fs = (int64_t)f0 + (int64_t)f1;
        int64_t ts = (int64_t)t0 + (int64_t)t1;
        int64_t q = (fs <= 0 ? 0 : (int64_t)f0 * (int64_t)f1 / fs)
                  + (ts <= 0 ? 0 : (int64_t)t0 * (int64_t)t1 / ts);
        if (q >= baseVar)
            return INFINITY;
        return (float)q * HL_2_VAL;
    }
    float arg1 = decodeWf(f0) * decodeWf(f1);
    float arg2 = decodeWf(t0) * decodeWf(t1);
    return 2.0f * (sqrt3(arg1) + sqrt3(arg2));
}

UKL_FUNCTION(v1,float,scoreSplitWAll)(W wTrue, W wAll, uint32_t criterion);

UKL_FUNCTION(v1,float,scoreSplitWAll)(W wTrue, W wAll, uint32_t criterion)
{
    W wFalse = { { wAll.vals[0] - wTrue.vals[0],
                   wAll.vals[1] - wTrue.vals[1] },
                 wAll.count - wTrue.count };
    if (wFalse.count == 0 || wTrue.count == 0)
        return INFINITY;
    return scoreSplit(wFalse, wTrue, criterion);
}

#if 1
UKL_FUNCTION(v1,void,minW)(RWLOCAL(WIndexed) out, RWLOCAL(const WIndexed) in, W wAll, uint32_t criterion);

/* In this function, we identify empty buckets (that should not be scored)
   by marking their index with -1.
*/
UKL_FUNCTION(v1,void,minW)(RWLOCAL(WIndexed) out, RWLOCAL(const WIndexed) in, W wAll, uint32_t criterion)
{
    if (in->w.count == 0 || in->index < 0)
        return;
    if (out->w.count == 0 || out->index < 0) {
        *out = *in;
        return;
    }

    float scoreIn = scoreSplitWAll(in->w, wAll, criterion);
    float scoreOut = scoreSplitWAll(out->w, wAll, criterion);

#if 0
    if (debug) {
        printf("score %d vs %d: %f(%08lx) vs %f(%08lx): (%f,%f,%d) vs (%f,%f,%d): %d\n",
               in->index, out->index, scoreIn, scoreIn, scoreOut, scoreOut,
               decodeW(in->vals[0]), decodeW(in->vals[1]), in->count,
               decodeW(out->vals[0]), decodeW(out->vals[1]), out->count,
               scoreIn >= scoreOut);
    }
#endif

    // No need to check the indexes if less; the way it's structured out will
    // always be on the higher index.
    if (scoreIn <= scoreOut)
        *out = *in;
}
#endif

SYNC_FUNCTION(v1, void, prefixSumW) (RWLOCAL(WIndexed) w, uint32_t n, uint16_t threadIdx, uint16_t numThreads);

#if 1
// Post: start[0] <- start[0] + init
//       start[n] <- sum(start[0...n]) + init
// This is a low latency prefix sum, not work-minimizing
SYNC_FUNCTION(v1,
void, prefixSumW) (RWLOCAL(WIndexed) w, uint32_t n, uint16_t threadIdx, uint16_t numThreads)
{
    // iter 0
    // a b c d e f g h i j k l m n o p

    // iter 1
    // 0 0+1 2 2+3 4 4+5 6 6+7 8 8+9 10 10+11 12 12+13 14 14+15
    // a a+b c c+d e e+f g g+h i i+j  k   k+l   m  m+n  o   o+p
    //     0     1     2     3     4        5        6        7
    
    // j = 2, blocks of 2, one thread per block, read from 0
    // n odd: n-1 + n
    // n even:      n
    
    // iter 2
    // 0   1   1+2     1+3 4   5   5+6     5+7    
    // a a+b a+b+c a+b+c+d e e+f e+f+g e+f+g+h ...
    //           0       1           2       3
    // 8   9  9+10    9+11 12    13 13+14   13+15
    // i i+j i+j+k i+j+k+l  m   m+n m+n+o m+n+o+p
    //           4       5              6       7
    
    // j = 4, blocks of 4, two threads per block, read from 1
    // n % 4 == 0,1:         n
    // n % 4 == 2,3: n%4+1 + n
    
    // iter 3
    // 0   1     2       3        3+4           3+5           3+6             3+7
    // a a+b a+b+c a+b+c+d  a+b+c+d+e   a+b+c+d+e+f a+b+c+d+e+f+g a+b+c+d+e+f+g+h
    //                              0             1             2               3
    // 8   9    10      11      11+12         11+13         11+14           11+15
    // i i+j i+j+k i+j+k+l  i+j+k+l+m   i+j+k+l+m+n i+j+k+l+m+n+o i+j+k+l+m+n+o+p
    //                              4             5             6               7
    
    // j = 8, blocks of 8, four threads per block, read from 3
    // n % 8 == 0,1,2,3:         n
    // n % 8 == 4,5,6,7: n%8+3 + n
    
    // iter 4, blocks of 16, 8 threads per block, read from 7
    // n % 16 < 8: n
    // n % 16 >= 8: n%16+7+n

    // iter i, j = 2^i, blocks of j, j/2 threads per block, read from j/2-1

    for (uint32_t iter = 0, blockSize = 2;  blockSize < n * 2;  blockSize *= 2, iter += 1) {
        // Each thread has one increment to do.  Here we calculate the index of
        // the result and the index of the argument.

        // If we need more than one round from our warp to process all elements,
        // then do  it
        for (uint32_t i = threadIdx;  i < n / 2;  i += numThreads) {
            // j is the number of elements in the block.
            uint32_t blockNum = i * 2 / blockSize;
            uint32_t threadNumInBlock = i % (blockSize / 2);
            uint32_t blockStart = blockNum * blockSize;
            uint32_t halfBlockSize = blockSize/2;

            // All read from this same one
            uint32_t argIndex = blockStart + halfBlockSize - 1;

            // We add to the second half of the block
            uint32_t resultIndex = blockStart + halfBlockSize + threadNumInBlock;

            if (resultIndex < n) {
#if 0
                if (debug) {
                    printf("b %d = %d + %d = (%f,%f,%d,i%d) + (%f,%f,%d,i%d) = (%f,%f,%d)\n",
                           resultIndex, resultIndex, argIndex,
                           decodeW(w[resultIndex].vals[0]),
                           decodeW(w[resultIndex].vals[1]),
                           w[resultIndex].count, w[resultIndex].index,
                           decodeW(w[argIndex].vals[0]),
                           decodeW(w[argIndex].vals[1]),
                           w[argIndex].count, w[argIndex].index,
                           decodeW(w[resultIndex].vals[0] + w[argIndex].vals[0]),
                           decodeW(w[resultIndex].vals[1] + w[argIndex].vals[1]),
                           w[resultIndex].count + w[argIndex].count
                           );
                }
#endif

                // All threads read the same value (argIndex) and write a different
                // element of the block (resultIndex)
                // RWLOCAL_VALUE turns an expression giving an object with an address into a length
                // one RWLOCAL array with the object.
                incrementW(&w[resultIndex].w, &w[argIndex].w);
            }
        }

        // Make sure everything has finished on this iteration before we do the
        // next one
        ukl_threadgroup_barrier();
    }

    SYNC_RETURN();
}
#endif

SYNC_FUNCTION(v1,
uint32_t, argMinScanW) (RWLOCAL(WIndexed) w, uint32_t n, W wAll, uint32_t criterion, uint16_t threadIdx, uint16_t numThreads);

#if 1
// Return the lowest index of the W array with a score equal to the minimum
// score.  Only get_local_id(0) knows the actual correct result; the result
// from the others should be ignored.
SYNC_FUNCTION(v1,
uint32_t, argMinScanW) (RWLOCAL(WIndexed) w, uint32_t n, W wAll, uint32_t criterion, uint16_t threadIdx, uint16_t numThreads)
{
    if (n == 0)
        SYNC_RETURN(0);

    for (uint32_t iter = 0, blockSize = 2;  blockSize < n * 2;  blockSize *= 2, iter += 1) {
        // If we need more than one round from our warp to process all elements,
        // then do  it
        for (uint32_t i = threadIdx;  i < n / 2;  i += numThreads) {
            // j is the number of elements in the block.
            uint32_t blockNum = i * 2 / blockSize;
            uint32_t threadNumInBlock = i % (blockSize / 2);
            uint32_t blockStart = blockNum * blockSize;
            uint32_t halfBlockSize = blockSize/2;

            // All read from this same one
            uint32_t argIndex = blockStart + halfBlockSize - 1;

            // We add to the second half of the block
            uint32_t resultIndex = blockStart + halfBlockSize + threadNumInBlock;

            if (resultIndex <  n) {
                // Compare them, taking the minimum and pushing it right
                minW(w + resultIndex, w + argIndex, wAll, criterion);
            }
        }

        // Make sure everything has finished on this iteration before we do the
        // next one
        ukl_threadgroup_barrier();
    }

    SYNC_RETURN(w[n - 1].index);
}
#elif 0
uint32_t argMinScanW(RWLOCAL(WIndexed) w, uint32_t n, W wAll)
{
    if (get_local_id(0) == 0) {
        for (uint32_t i = 1;  i < n;  ++i) {
            minW(w, w + i, wAll);
        }
        return w[0].index;
    }
    else {
        return 0;
    }
}
#endif

// Function that uses a single workgroup to scan all of the buckets in a split
SYNC_FUNCTION(v1,
PartitionSplit, chooseSplit)
    (ROBUFFER(W) w,
     uint32_t numBuckets,
     W wAll,
     RWLOCAL(WIndexed) wLocal,
     uint32_t wLocalSize,
     RWLOCAL(WIndexed) wStartBest,  // length 2
     RWLOCAL(WIndexed) wRanked,  // [MAX_CATEGORICAL_BUCKETS]: a categorical feature's buckets in CART's order
     RWLOCAL(uint16_t) ranked,   // [MAX_CATEGORICAL_BUCKETS]: the bucket at each place of that order
     bool ordinal,
     bool subsets,               // a categorical feature's split is CART's subset, not one bucket against the rest
     uint32_t criterion,
     uint16_t threadIdx, uint16_t numThreads,
     uint16_t f,
     uint16_t p)
{
    PartitionSplit result = PARTITION_SPLIT_INIT;

    //uint32_t f = get_global_id(1);
    //uint32_t p = get_global_id(2);

    // We need some weight in both true and false for a split to make sense
    if (wAll.vals[0] == 0 || wAll.vals[1] == 0)
        SYNC_RETURN(result);

    if (!ordinal && subsets && numBuckets > MAX_CATEGORICAL_BUCKETS)
        SYNC_RETURN(result);

    const int64_t baseVar = ((criterion & 0xff) == SPLIT_CRITERION_VARIANCE) ? varianceFixed(wAll) : 0;

    // Each thread tracks its own best split in registers (zero shared-memory contention, 1 score per bucket).
    float bestScore = INFINITY;
    int32_t bestIdx = -1;
    W bestW = W_INIT;

    if (!ordinal && subsets) {
        // CART categorical subsets: compact non-empty buckets first so empty buckets cost zero comparisons,
        // rank only the m non-empty buckets, prefix-sum them, and score each prefix once.
        for (uint32_t i = threadIdx;  i < numBuckets;  i += numThreads)
            wRanked[i].w = w[i];
        ukl_threadgroup_barrier();

        if (threadIdx == 0) {
            uint32_t m = 0;
            for (uint32_t i = 0;  i < numBuckets;  ++i) {
                if (wRanked[i].w.count > 0)
                    wRanked[m++].index = (int32_t)i;
            }
            wStartBest[0].index = (int32_t)m;
        }
        ukl_threadgroup_barrier();

        uint32_t m = (uint32_t)wStartBest[0].index;
        for (uint32_t t = threadIdx;  t < m;  t += numThreads) {
            uint32_t bi = (uint32_t)wRanked[t].index;
            W wi = wRanked[bi].w;
            int64_t ti = wi.vals[1], si = (int64_t)wi.vals[0] + ti;
            uint32_t rank = 0;
            for (uint32_t u = 0;  u < m;  ++u) {
                uint32_t bj = (uint32_t)wRanked[u].index;
                W wj = wRanked[bj].w;
                int64_t tj = wj.vals[1], sj = (int64_t)wj.vals[0] + tj;
                int64_t l = tj * si, r = ti * sj;
                if (l < r || (l == r && bj < bi))
                    ++rank;
            }
            ranked[rank] = (uint16_t)bi;
        }
        ukl_threadgroup_barrier();

        for (uint32_t k = threadIdx;  k < m;  k += numThreads) {
            wRanked[k].w = w[ranked[k]];
            wRanked[k].index = (int32_t)k;
        }
        ukl_threadgroup_barrier();

        if (m > 0) {
            SYNC_CALL_4(prefixSumW, wRanked, m, threadIdx, numThreads);
            for (uint32_t k = threadIdx;  k < m;  k += numThreads) {
                W cw = wRanked[k].w;
                float sc = scoreSplitWithBase(cw, wAll, baseVar, criterion);
                if (bestIdx < 0 || sc < bestScore || (sc == bestScore && (int32_t)k < bestIdx)) {
                    bestScore = sc;
                    bestIdx = (int32_t)k;
                    bestW = cw;
                }
            }
        }
        ukl_threadgroup_barrier();
    }
    else if (ordinal) {
        // Ordinal feature: register-blocked 4-per-thread prefix scan in wLocal[numThreads] + 1-shot scoring.
        const W wZero = W_INIT;
        if (numBuckets <= numThreads) {
            W wb = (threadIdx < numBuckets) ? w[threadIdx] : wZero;
            wLocal[threadIdx].w = wb;
            ukl_threadgroup_barrier();
            SYNC_CALL_4(prefixSumW, wLocal, numBuckets, threadIdx, numThreads);
            if (threadIdx < numBuckets && wb.count > 0) {
                W cw = wLocal[threadIdx].w;
                float sc = scoreSplitWithBase(cw, wAll, baseVar, criterion);
                bestScore = sc;
                bestIdx = (int32_t)threadIdx;
                bestW = cw;
            }
            ukl_threadgroup_barrier();
        }
        else {
            W prefix = W_INIT;
            const uint32_t chunk = (uint32_t)numThreads * 4u;
            for (uint32_t startBucket = 0;  startBucket < numBuckets;  startBucket += chunk) {
                uint32_t b0 = startBucket + (uint32_t)threadIdx * 4u;
                W w0 = (b0 + 0u < numBuckets) ? w[b0 + 0u] : wZero;
                W w1 = (b0 + 1u < numBuckets) ? w[b0 + 1u] : wZero;
                W w2 = (b0 + 2u < numBuckets) ? w[b0 + 2u] : wZero;
                W w3 = (b0 + 3u < numBuckets) ? w[b0 + 3u] : wZero;
                W c0 = w0;
                W c1 = addW(c0, w1);
                W c2 = addW(c1, w2);
                W c3 = addW(c2, w3);
                wLocal[threadIdx].w = (threadIdx == 0 && startBucket != 0) ? addW(prefix, c3) : c3;
                ukl_threadgroup_barrier();
                SYNC_CALL_4(prefixSumW, wLocal, numThreads, threadIdx, numThreads);
                W prev = (threadIdx > 0) ? wLocal[threadIdx - 1].w : prefix;
                prefix = wLocal[numThreads - 1].w;
                if (w0.count > 0) {
                    W cw = addW(prev, c0);
                    float sc = scoreSplitWithBase(cw, wAll, baseVar, criterion);
                    if (bestIdx < 0 || sc < bestScore || (sc == bestScore && (int32_t)(b0 + 0u) < bestIdx)) {
                        bestScore = sc; bestIdx = (int32_t)(b0 + 0u); bestW = cw;
                    }
                }
                if (w1.count > 0) {
                    W cw = addW(prev, c1);
                    float sc = scoreSplitWithBase(cw, wAll, baseVar, criterion);
                    if (bestIdx < 0 || sc < bestScore || (sc == bestScore && (int32_t)(b0 + 1u) < bestIdx)) {
                        bestScore = sc; bestIdx = (int32_t)(b0 + 1u); bestW = cw;
                    }
                }
                if (w2.count > 0) {
                    W cw = addW(prev, c2);
                    float sc = scoreSplitWithBase(cw, wAll, baseVar, criterion);
                    if (bestIdx < 0 || sc < bestScore || (sc == bestScore && (int32_t)(b0 + 2u) < bestIdx)) {
                        bestScore = sc; bestIdx = (int32_t)(b0 + 2u); bestW = cw;
                    }
                }
                if (w3.count > 0) {
                    W cw = addW(prev, c3);
                    float sc = scoreSplitWithBase(cw, wAll, baseVar, criterion);
                    if (bestIdx < 0 || sc < bestScore || (sc == bestScore && (int32_t)(b0 + 3u) < bestIdx)) {
                        bestScore = sc; bestIdx = (int32_t)(b0 + 3u); bestW = cw;
                    }
                }
                ukl_threadgroup_barrier();
            }
        }
    }
    else {
        // Upstream one-vs-rest categorical split: no prefix sum needed, score each non-empty bucket once.
        for (uint32_t i = threadIdx;  i < numBuckets;  i += numThreads) {
            W wi = w[i];
            if (wi.count > 0) {
                float sc = scoreSplitWithBase(wi, wAll, baseVar, criterion);
                if (bestIdx < 0 || sc < bestScore || (sc == bestScore && (int32_t)i < bestIdx)) {
                    bestScore = sc;
                    bestIdx = (int32_t)i;
                    bestW = wi;
                }
            }
        }
    }

    // Tree argmin reduction over the workgroup's per-thread bests (float compares only, zero scoreSplit calls).
    wLocal[threadIdx].w = bestW;
    wLocal[threadIdx].index = bestIdx;
    wLocal[numThreads + threadIdx].index = reinterpretFloatAsInt(bestScore);
    ukl_threadgroup_barrier();

    for (uint32_t stride = numThreads >> 1;  stride > 0;  stride >>= 1) {
        if (threadIdx < stride) {
            int32_t iOther = wLocal[threadIdx + stride].index;
            if (iOther >= 0) {
                float sOther = reinterpretIntAsFloat(wLocal[numThreads + threadIdx + stride].index);
                if (bestIdx < 0 || sOther < bestScore || (sOther == bestScore && iOther < bestIdx)) {
                    bestScore = sOther;
                    bestIdx = iOther;
                    bestW = wLocal[threadIdx + stride].w;
                    wLocal[threadIdx].w = bestW;
                    wLocal[threadIdx].index = bestIdx;
                    wLocal[numThreads + threadIdx].index = reinterpretFloatAsInt(bestScore);
                }
            }
        }
        ukl_threadgroup_barrier();
    }

    if (threadIdx == 0 && bestIdx >= 0 && bestScore != INFINITY) {
        result.score = bestScore;
        result.feature = f;
        // Ordinal: the buckets below the split's value are on the left (indexes are offset by 1); CART: the ranks below
        // it; upstream's categorical: the bucket itself.
        result.value = bestIdx + (ordinal || subsets);
        if (!ordinal && subsets) {
            // The subset: the buckets ranked below the split's value.
            for (int32_t k = 0;  k < result.value;  ++k) {
                uint32_t b = ranked[k];
                result.subset[b >> 5] |= 1u << (b & 31);
            }
        }
        result.left = bestW;
        result.right = wAll;
        result.right.vals[0] -= bestW.vals[0];
        result.right.vals[1] -= bestW.vals[1];
        result.right.count   -= bestW.count;
    }

    SYNC_RETURN(result);
}

// Lean split selector for trees with no CART categorical-subset features: uses only wLocal[2*numThreads]
// (2 KB shared memory instead of 14.7 KB) and omits the O(m^2) ranking path for higher GPU occupancy.
SYNC_FUNCTION(v1,
PartitionSplit, chooseSplitOrdinal)
    (ROBUFFER(W) w,
     uint32_t numBuckets,
     W wAll,
     RWLOCAL(WIndexed) wLocal,
     uint32_t wLocalSize,
     bool ordinal,
     uint32_t criterion,
     uint16_t threadIdx, uint16_t numThreads,
     uint16_t f)
{
    PartitionSplit result = PARTITION_SPLIT_INIT;

    if (wAll.vals[0] == 0 || wAll.vals[1] == 0)
        SYNC_RETURN(result);

    const int64_t baseVar = ((criterion & 0xff) == SPLIT_CRITERION_VARIANCE) ? varianceFixed(wAll) : 0;

    float bestScore = INFINITY;
    int32_t bestIdx = -1;
    W bestW = W_INIT;

    if (ordinal) {
        const W wZero = W_INIT;
        if (numBuckets <= numThreads) {
            W wb = (threadIdx < numBuckets) ? w[threadIdx] : wZero;
            wLocal[threadIdx].w = wb;
            ukl_threadgroup_barrier();
            SYNC_CALL_4(prefixSumW, wLocal, numBuckets, threadIdx, numThreads);
            if (threadIdx < numBuckets && wb.count > 0) {
                W cw = wLocal[threadIdx].w;
                float sc = scoreSplitWithBase(cw, wAll, baseVar, criterion);
                bestScore = sc;
                bestIdx = (int32_t)threadIdx;
                bestW = cw;
            }
            ukl_threadgroup_barrier();
        }
        else {
            W prefix = W_INIT;
            const uint32_t chunk = (uint32_t)numThreads * 4u;
            for (uint32_t startBucket = 0;  startBucket < numBuckets;  startBucket += chunk) {
                uint32_t b0 = startBucket + (uint32_t)threadIdx * 4u;
                W w0 = (b0 + 0u < numBuckets) ? w[b0 + 0u] : wZero;
                W w1 = (b0 + 1u < numBuckets) ? w[b0 + 1u] : wZero;
                W w2 = (b0 + 2u < numBuckets) ? w[b0 + 2u] : wZero;
                W w3 = (b0 + 3u < numBuckets) ? w[b0 + 3u] : wZero;
                W c0 = w0;
                W c1 = addW(c0, w1);
                W c2 = addW(c1, w2);
                W c3 = addW(c2, w3);
                wLocal[threadIdx].w = (threadIdx == 0 && startBucket != 0) ? addW(prefix, c3) : c3;
                ukl_threadgroup_barrier();
                SYNC_CALL_4(prefixSumW, wLocal, numThreads, threadIdx, numThreads);
                W prev = (threadIdx > 0) ? wLocal[threadIdx - 1].w : prefix;
                prefix = wLocal[numThreads - 1].w;
                if (w0.count > 0) {
                    W cw = addW(prev, c0);
                    float sc = scoreSplitWithBase(cw, wAll, baseVar, criterion);
                    if (bestIdx < 0 || sc < bestScore || (sc == bestScore && (int32_t)(b0 + 0u) < bestIdx)) {
                        bestScore = sc; bestIdx = (int32_t)(b0 + 0u); bestW = cw;
                    }
                }
                if (w1.count > 0) {
                    W cw = addW(prev, c1);
                    float sc = scoreSplitWithBase(cw, wAll, baseVar, criterion);
                    if (bestIdx < 0 || sc < bestScore || (sc == bestScore && (int32_t)(b0 + 1u) < bestIdx)) {
                        bestScore = sc; bestIdx = (int32_t)(b0 + 1u); bestW = cw;
                    }
                }
                if (w2.count > 0) {
                    W cw = addW(prev, c2);
                    float sc = scoreSplitWithBase(cw, wAll, baseVar, criterion);
                    if (bestIdx < 0 || sc < bestScore || (sc == bestScore && (int32_t)(b0 + 2u) < bestIdx)) {
                        bestScore = sc; bestIdx = (int32_t)(b0 + 2u); bestW = cw;
                    }
                }
                if (w3.count > 0) {
                    W cw = addW(prev, c3);
                    float sc = scoreSplitWithBase(cw, wAll, baseVar, criterion);
                    if (bestIdx < 0 || sc < bestScore || (sc == bestScore && (int32_t)(b0 + 3u) < bestIdx)) {
                        bestScore = sc; bestIdx = (int32_t)(b0 + 3u); bestW = cw;
                    }
                }
                ukl_threadgroup_barrier();
            }
        }
    }
    else {
        for (uint32_t i = threadIdx;  i < numBuckets;  i += numThreads) {
            W wi = w[i];
            if (wi.count > 0) {
                float sc = scoreSplitWithBase(wi, wAll, baseVar, criterion);
                if (bestIdx < 0 || sc < bestScore || (sc == bestScore && (int32_t)i < bestIdx)) {
                    bestScore = sc;
                    bestIdx = (int32_t)i;
                    bestW = wi;
                }
            }
        }
    }

    wLocal[threadIdx].w = bestW;
    wLocal[threadIdx].index = bestIdx;
    wLocal[numThreads + threadIdx].index = reinterpretFloatAsInt(bestScore);
    ukl_threadgroup_barrier();

    for (uint32_t stride = numThreads >> 1;  stride > 0;  stride >>= 1) {
        if (threadIdx < stride) {
            int32_t iOther = wLocal[threadIdx + stride].index;
            if (iOther >= 0) {
                float sOther = reinterpretIntAsFloat(wLocal[numThreads + threadIdx + stride].index);
                if (bestIdx < 0 || sOther < bestScore || (sOther == bestScore && iOther < bestIdx)) {
                    bestScore = sOther;
                    bestIdx = iOther;
                    bestW = wLocal[threadIdx + stride].w;
                    wLocal[threadIdx].w = bestW;
                    wLocal[threadIdx].index = bestIdx;
                    wLocal[numThreads + threadIdx].index = reinterpretFloatAsInt(bestScore);
                }
            }
        }
        ukl_threadgroup_barrier();
    }

    if (threadIdx == 0 && bestIdx >= 0 && bestScore != INFINITY) {
        result.score = bestScore;
        result.feature = f;
        result.value = bestIdx + ordinal;
        result.left = bestW;
        result.right = wAll;
        result.right.vals[0] -= bestW.vals[0];
        result.right.vals[1] -= bestW.vals[1];
        result.right.count   -= bestW.count;
    }

    SYNC_RETURN(result);
}

typedef struct TreeDepthInfo {
    uint32_t depth;
    uint32_t prevNumFinishedPartitions;
    uint32_t prevNumActivePartitions;
    uint32_t numFinishedPartitions;
    uint32_t numActivePartitions;
    uint32_t numSmallSideRows;
    uint32_t status;
} TreeDepthInfo;

typedef struct TreeTrainingInfo {
    uint32_t numRows;             ///< Number of rows in our training set
    uint16_t maxDepth;            ///< Maximum depth we're willing to get to
    uint16_t numActiveFeatures;   ///< Number of active features
    uint16_t numFeatures;         ///< Number of total features
    uint16_t maxNumActivePartitions; ///< Maximum width of active partition tree
    uint32_t numActiveBuckets;    ///< Number of buckets across all active features
    uint16_t featureSampling;     ///< Which feature sampling bag we belong to
    uint16_t featureVectorSampling; ///< Which feature vector sampling bag we belong to
    uint32_t maxNumFinishedPartitions; ///< Length of the pool of every level's partition splits
    uint32_t splitCriterion;      ///< How splits are scored (SPLIT_CRITERION_*)
} TreeTrainingInfo;

// TreeDepthInfo's status: 0 while the device trains; 1 when it has stopped (the next level is wider than its
// partitions, or its splits would not fit the pool), leaving that level for the host, and every later kernel does
// nothing; below 0 for an overflow (the tree is wrong).
#define TREE_DEPTH_STATUS_STOPPED 1

// [bucket, feature, partition]
SYNC_FUNCTION(v1,
void, 
getPartitionSplitsImpl) (CONSTBUFFER(TreeTrainingInfo) treeTrainingInfo,
                         ROBUFFER(uint32_t) bucketNumbers, // [nf]
                         
                         ROBUFFER(uint32_t) activeFeatureList, // [naf]
                         ROBUFFER(uint32_t) featureIsOrdinal, // [nf]
                         
                         ROBUFFER(W) buckets, // [np x totalBuckets]

                         ROBUFFER(W) wAll,  // one per partition
                         RWBUFFER(PartitionSplit) featurePartitionSplitsOut, // [np x nf]

                         ROBUFFER(TreeDepthInfo) treeDepthInfo,

                         RWLOCAL(WIndexed) wLocal,  // [wLocalSize]
                         uint32_t wLocalSize,
                         RWLOCAL(WIndexed) wStartBest, //[2]
                         RWLOCAL(WIndexed) wRanked, //[MAX_CATEGORICAL_BUCKETS]
                         RWLOCAL(uint16_t) ranked, //[MAX_CATEGORICAL_BUCKETS]

                         uint16_t featureId, uint16_t numFeatureIds,
                         uint16_t workerId, uint16_t workGroupSize,
                         uint16_t partitionWorkerId, uint16_t partitionWorkerSize)
{
    // The device has stopped: the host continues from this level.
    if (treeDepthInfo->status != 0)
        SYNC_RETURN();

    //using namespace std;
    //cerr << "getPartitionSplitsImpl: featureId " << featureId << " numActiveFeatures " << numActiveFeatures
    //    << " workerId " << workerId << " workGroupSize " << workGroupSize
    //    << " partitionWorkerId " << partitionWorkerId << " partitionWorkerSize " << partitionWorkerSize
    //    << endl;
    //printf("getPartitionSplits %d\n", bucket);

    ukl_assert(workGroupSize > 0);
    ukl_assert(workGroupSize % 32 == 0);
    ukl_assert(partitionWorkerSize > 0);

    const uint32_t totalBuckets = treeTrainingInfo[0].numActiveBuckets;
    const uint32_t numActivePartitions = treeDepthInfo[0].numActivePartitions;

    const uint16_t fidx = featureId;
    const uint16_t naf = treeTrainingInfo[0].numActiveFeatures;
    if (fidx >= naf)
        SYNC_RETURN();

    const uint16_t f = activeFeatureList[fidx];

    uint32_t bucketStart = bucketNumbers[f];
    uint32_t bucketEnd = bucketNumbers[f + 1];
    uint32_t numBuckets = bucketEnd - bucketStart;

    //printf("partitionWorkerId = %d bucket %d featureId %d\n\n\n", partitionWorkerId, bucket, featureId);

    // We dimension as the feature with the highest number of buckets, so
    // for most of them we have too many and can stop
    //if (bucket >= numBuckets)
    //    return;

    //printf("getPartitionSplits done2 %d %d %d %d\n", partitionWorkerId, bucket, fidx, naf);

    for (uint16_t partition = partitionWorkerId;  partition < numActivePartitions;  partition += partitionWorkerSize) {
        // Don't do inactive partitions
        if (wAll[partition].count == 0 || wAll[partition].vals[0] == 0 || wAll[partition].vals[1] == 0) {
            if (workerId == 0) {
                RWBUFFER(PartitionSplit) out = featurePartitionSplitsOut + partition * naf + fidx;
                out->score = INFINITY;
                out->feature = -1;
                out->value = -1;
            }
            continue;
        }
        
        // Find where our bucket data starts
        ROBUFFER(W) myW
            = buckets
            + (totalBuckets * partition)
            + bucketStart;
        
        // FEATURE_KIND_*: 0 categorical (one against the rest), 1 ordinal, 2 categorical (CART's subsets)
        bool ordinal = featureIsOrdinal[f] == 1;
        bool subsets = featureIsOrdinal[f] == 2;

        PartitionSplit best = SYNC_CALL_15(chooseSplit, myW, numBuckets, wAll[partition],
                         wLocal, wLocalSize, wStartBest, wRanked, ranked, ordinal, subsets, treeTrainingInfo[0].splitCriterion,
                         workerId, workGroupSize, f, partition);
        
        if (workerId == 0) {
            RWBUFFER(PartitionSplit) out = featurePartitionSplitsOut + partition * naf + fidx;
            if (best.value < 0 || best.score == INFINITY) {
                out->score = INFINITY;
                out->feature = -1;
                out->value = -1;
            }
            else {
                *out = best;
            }
        }

    }

    SYNC_RETURN();
}

SYNC_FUNCTION(v1,
void,
getPartitionSplitsOrdinalImpl) (CONSTBUFFER(TreeTrainingInfo) treeTrainingInfo,
                                ROBUFFER(uint32_t) bucketNumbers,
                                ROBUFFER(uint32_t) activeFeatureList,
                                ROBUFFER(uint32_t) featureIsOrdinal,
                                ROBUFFER(W) buckets,
                                ROBUFFER(W) wAll,
                                RWBUFFER(PartitionSplit) featurePartitionSplitsOut,
                                ROBUFFER(TreeDepthInfo) treeDepthInfo,
                                RWLOCAL(WIndexed) wLocal,
                                uint32_t wLocalSize,
                                uint16_t featureId, uint16_t numFeatureIds,
                                uint16_t workerId, uint16_t workGroupSize,
                                uint16_t partitionWorkerId, uint16_t partitionWorkerSize)
{
    if (treeDepthInfo->status != 0)
        SYNC_RETURN();

    const uint32_t totalBuckets = treeTrainingInfo[0].numActiveBuckets;
    const uint32_t numActivePartitions = treeDepthInfo[0].numActivePartitions;

    const uint16_t fidx = featureId;
    const uint16_t naf = treeTrainingInfo[0].numActiveFeatures;
    if (fidx >= naf)
        SYNC_RETURN();

    const uint16_t f = activeFeatureList[fidx];
    uint32_t bucketStart = bucketNumbers[f];
    uint32_t numBuckets = bucketNumbers[f + 1] - bucketStart;
    bool ordinal = featureIsOrdinal[f] == 1;
    uint32_t criterion = treeTrainingInfo[0].splitCriterion;

    for (uint16_t partition = partitionWorkerId;  partition < numActivePartitions;  partition += partitionWorkerSize) {
        W pAll = wAll[partition];
        if (pAll.count == 0 || pAll.vals[0] == 0 || pAll.vals[1] == 0) {
            if (workerId == 0) {
                RWBUFFER(PartitionSplit) out = featurePartitionSplitsOut + partition * naf + fidx;
                out->score = INFINITY;
                out->feature = -1;
                out->value = -1;
            }
            continue;
        }

        ROBUFFER(W) myW = buckets + (totalBuckets * partition) + bucketStart;
        PartitionSplit best = SYNC_CALL_10(chooseSplitOrdinal, myW, numBuckets, pAll,
                                           wLocal, wLocalSize, ordinal, criterion,
                                           workerId, workGroupSize, f);

        if (workerId == 0) {
            RWBUFFER(PartitionSplit) out = featurePartitionSplitsOut + partition * naf + fidx;
            if (best.value < 0 || best.score == INFINITY) {
                out->score = INFINITY;
                out->feature = -1;
                out->value = -1;
            }
            else {
                *out = best;
            }
        }
    }

    SYNC_RETURN();
}

typedef struct PartitionIndex {
    uint32_t index;
} PartitionIndex;

// id 0: partition number
UKL_FUNCTION(v1,void,
bestPartitionSplitImpl)(CONSTBUFFER(TreeTrainingInfo) treeTrainingInfo,
                       ROBUFFER(TreeDepthInfo) treeDepthInfo,
                       ROBUFFER(uint32_t) activeFeatureList, // [numActiveFeatures]
                       ROBUFFER(PartitionSplit) featurePartitionSplits,
                       ROBUFFER(PartitionIndex) partitionIndexes,
                       RWBUFFER(IndexedPartitionSplit) allPartitionSplitsOut,
                       uint16_t workerId, uint16_t numWorkers)
{
    // The device has stopped: the host continues from this level.
    if (treeDepthInfo->status != 0)
        return;

    const uint16_t numActiveFeatures = treeTrainingInfo->numActiveFeatures;
    const uint16_t numActivePartitions = treeDepthInfo->numActivePartitions;
    const uint16_t depth = treeDepthInfo->depth;

    allPartitionSplitsOut += treeDepthInfo->numFinishedPartitions;

    for (uint16_t partition = workerId;  partition < numActivePartitions;  partition += numWorkers) {
        IndexedPartitionSplit best = INDEXED_PARTITION_SPLIT_INIT;
        best.index = (depth == 0 ? 1 : partitionIndexes[partition].index);
        //printf("partition %d has index %d\n", p, best.index);
        if (best.index == 0) {
            allPartitionSplitsOut[partition] = best;
            continue;
        }
        
        //printf("bestPartitionSplitKernel for partition %d\n", p);

        // Scan only 6 bytes (value + score) per feature, then copy the 96-byte winning split once.
        float bestScore = INFINITY;
        int32_t bestFidx = -1;
        for (uint32_t fidx = 0;  fidx < numActiveFeatures;  ++fidx) {
            ROBUFFER(PartitionSplit) sp = featurePartitionSplits + partition * numActiveFeatures + fidx;
            if (sp->value < 0)
                continue;
            float sc = sp->score;
            if (sc < bestScore) {
                bestScore = sc;
                bestFidx = (int32_t)fidx;
            }
        }
        if (bestFidx >= 0) {
            ROBUFFER(PartitionSplit) win = featurePartitionSplits + partition * numActiveFeatures + (uint32_t)bestFidx;
            best.score = bestScore;
            best.feature = win->feature;
            best.value = win->value;
            best.left = win->left;
            best.right = win->right;
            for (uint32_t i = 0;  i < CATEGORY_SET_WORDS;  ++i)
                best.subset[i] = win->subset[i];
        }

        //printf("partition %d offset %d feature %d value %d score %f\n", p, best.feature, best.value, best.score);

        allPartitionSplitsOut[partition] = best;

#if UKL_CPU_BACKEND
        if (false) {
            using namespace std;
            std::ofstream splitsStream("tree-best-splits-" + std::to_string(treeTrainingInfo[0].featureSampling)
                                    + "-" + std::to_string(treeTrainingInfo[0].featureVectorSampling)
                                    + "-depth" + std::to_string(treeDepthInfo[0].depth)
                                    + ".txt", std::ios_base::app);
            splitsStream << "part " << partition << " best " << printIndexedPartitionSplit(best) << endl;
        }
#endif

    }
}

typedef struct PartitionInfo {
    int32_t left;
    int32_t right;
} PartitionInfo;

UKL_FUNCTION(v1,bool,discardSplit)(IndexedPartitionSplit split)
{
    return split.feature == -1
        || ((split.left.vals[0] == 0 || split.left.vals[1] == 0)
             && (split.right.vals[0] == 0 || split.right.vals[1] == 0));
}

UKL_FUNCTION(v1,int32_t,indexDepth)(uint32_t index)
{
    return index == 0 ? -1 : 31 - ukl_clz(index);
}

UKL_FUNCTION(v1,uint32_t,leftChildIndex)(uint32_t parent)
{
    return parent + (1 << indexDepth(parent));
}

UKL_FUNCTION(v1,uint32_t,rightChildIndex)(uint32_t parent)
{
    return parent + (2 << indexDepth(parent));
}

// one instance
// SmallSideIndex[numPartitionsOut]:
// Used to a) know when we need to clear partitions (those on the small side are cleared,
// those on the big side are not) and b) provide a local index for partition buckets for
// the UpdateBuckets kernel
// - 0 means it's not on the small side
// - 1-254 means we're partition number (n-1) on the small side
// - 255 means we're partition number 254 or greater on the small side

#define INACTIVE_PARTITIONS_LENGTH 16300

typedef struct AssignPartitionNumbersLocalState {
    atomic_uint numInactivePartitions;
    atomic_uint numSmallSideRows;
    atomic_uint n;
    atomic_uint n2;
    atomic_uint skippedRows;
    atomic_uint skippedPartitions;
    atomic_uint ssi;
    atomic_uint scratch;  // for SIMD reductions
    uint16_t inactivePartitions[INACTIVE_PARTITIONS_LENGTH];
} AssignPartitionNumbersLocalState;

SYNC_FUNCTION(v1,
void,
assignPartitionNumbersImpl) (CONSTBUFFER(TreeTrainingInfo) treeTrainingInfo,
                             RWBUFFER(TreeDepthInfo) treeDepthInfo,
                             ROBUFFER(IndexedPartitionSplit) allPartitionSplits,
                             RWBUFFER(PartitionIndex) partitionIndexesOut,
                             RWBUFFER(PartitionInfo) partitionInfoOut,
                             RWBUFFER(uint8_t) smallSideIndexesOut,
                             RWBUFFER(uint16_t) smallSideIndexToPartitionOut,
                             RWLOCAL(AssignPartitionNumbersLocalState) localState,
                             uint16_t workerId,
                             uint16_t workgroupSize)
{
    const uint16_t depth = treeDepthInfo->depth;
    const uint16_t numActivePartitions = depth == 0 ? 1 : treeDepthInfo->numActivePartitions;
    const uint16_t maxNumActivePartitions = treeTrainingInfo->maxNumActivePartitions;

    // A previous level stopped the device: nothing more to do.
    if (depth != 0 && treeDepthInfo->status != 0)
        SYNC_RETURN();

    allPartitionSplits += depth == 0 ? 0 : treeDepthInfo->numFinishedPartitions;

    if (workerId == 0) {
        atom_store(&localState->numInactivePartitions, 0);
        atom_store(&localState->numSmallSideRows, 0);
        if (depth == 0)
            treeDepthInfo->status = 0;  // for now
    }

    ukl_threadgroup_barrier();

    // Note that we have to ensure that all 32 threads enter this loop, so we have a uniform
    // condition and then selectively enable for p < numActivePartitions
    for (uint16_t i = 0;  i < numActivePartitions;  i += workgroupSize) {
        uint16_t p = i + workerId;

        bool discard = false;

        if (p < numActivePartitions) {
            IndexedPartitionSplit split = allPartitionSplits[p];
            discard = discardSplit(split);
        }

        //using namespace std;
        //cerr << "i = " << i << " p = " << p << " nap = " << numActivePartitions << " discard = " << discard << " workGroupSize = " << workgroupSize << endl;

        uint32_t discardWhich = ukl_simdgroup_ballot(discard, workerId, &localState->scratch);

        uint32_t numDiscarded = ukl_popcount(discardWhich);

        //cerr << "i = " << i << " discardWhich = " << discardWhich << " numDiscarded = " << numDiscarded << endl;

        if (numDiscarded + atom_load(&localState->numInactivePartitions) >= INACTIVE_PARTITIONS_LENGTH) {
            // OVERFLOW
            treeDepthInfo->numActivePartitions = -1;
            treeDepthInfo->status = -1;
            SYNC_RETURN();
        }

        uint32_t base = atom_load(&localState->numInactivePartitions);
        uint32_t index = base + SYNC_CALL_3(ukl_simdgroup_prefix_exclusive_sum_bools, discard, workerId, &localState->scratch);

        if (p < numActivePartitions) {
            if (discard) {
                smallSideIndexesOut[p] = 255;
                localState->inactivePartitions[index] = p;
            }
            else {
                smallSideIndexesOut[p] = 0;
            }

            if (workerId == 0 && numDiscarded > 0) {
                atom_add(&localState->numInactivePartitions, numDiscarded);
            }
        }

        ukl_simdgroup_barrier();
    }

    ukl_threadgroup_barrier();

    const uint32_t numInactive = atom_load(&localState->numInactivePartitions);
    const uint32_t numContinuing = numActivePartitions - numInactive;
    const uint32_t nextNumActive = numActivePartitions + (numContinuing > numInactive ? numContinuing - numInactive : 0);
    {
        uint32_t nextNumFinished = (depth == 0 ? 0 : treeDepthInfo->numFinishedPartitions) + numActivePartitions;
        if (nextNumActive > maxNumActivePartitions
            || nextNumFinished + nextNumActive > treeTrainingInfo->maxNumFinishedPartitions) {
            ukl_threadgroup_barrier();
            if (workerId == 0)
                treeDepthInfo->status = TREE_DEPTH_STATUS_STOPPED;
            SYNC_RETURN();
        }
    }

    if (workerId == 0) {
        smallSideIndexToPartitionOut[0] = smallSideIndexToPartitionOut[255] = 0;
    }

    ukl_threadgroup_barrier();

    // Warp-ballot prefix sum assigns every continuing partition deterministically with ZERO shared atomics.
    uint32_t baseN = 0;
    uint32_t totalSmallSideRows = 0;
    for (uint16_t i = 0;  i < numActivePartitions;  i += workgroupSize) {
        uint16_t p = i + workerId;
        RWBUFFER(PartitionInfo) info = partitionInfoOut + p;

        bool discard = true;
        bool direction = false;
        uint32_t partitionSmallSideRows = 0;
        IndexedPartitionSplit split;

        if (p < numActivePartitions) {
            split = allPartitionSplits[p];
            discard = discardSplit(split);
            if (discard) {
                info->left = info->right = -1;
            }
            else {
                partitionSmallSideRows = min(split.left.count, split.right.count);
                direction = indexedPartitionSplitDirection(split);
            }
        }

        totalSmallSideRows += ukl_simdgroup_sum(partitionSmallSideRows, workerId, &localState->scratch);
        bool keep = !discard;
        uint32_t keepMask = ukl_simdgroup_ballot(keep, workerId, &localState->scratch);
        uint32_t laneRank = SYNC_CALL_3(ukl_simdgroup_prefix_exclusive_sum_bools, keep, workerId, &localState->scratch);

        if (keep) {
            uint32_t minorPartitionIndex = baseN + laneRank;
            uint32_t minorPartitionNumber = minorPartitionIndex < numInactive
                ? localState->inactivePartitions[minorPartitionIndex]
                : (numActivePartitions + (minorPartitionIndex - numInactive));

            uint32_t idx = 1u + minorPartitionIndex;
            if (idx < 255u) {
                smallSideIndexesOut[minorPartitionNumber] = (uint8_t)idx;
                smallSideIndexToPartitionOut[idx] = (uint16_t)minorPartitionNumber;
            }
            else {
                smallSideIndexesOut[minorPartitionNumber] = 255;
            }

            if (direction == 0) {
                info->left = p;
                info->right = minorPartitionNumber;
            }
            else {
                info->left = minorPartitionNumber;
                info->right = p;
            }

            partitionIndexesOut[info->left].index = leftChildIndex(split.index);
            partitionIndexesOut[info->right].index = rightChildIndex(split.index);
        }

        baseN += ukl_popcount(keepMask);
        ukl_simdgroup_barrier();
    }

    // Parallel clear of unused gap partitions and smallSideIndexToPartition tail.
    for (uint32_t n = baseN + workerId;  n < numInactive;  n += workgroupSize) {
        uint32_t part = localState->inactivePartitions[n];
        smallSideIndexesOut[part] = 0;
        partitionIndexesOut[part].index = 0;
    }
    uint32_t ssiEnd = min(255u, nextNumActive / 2u);
    for (uint32_t ssi = baseN + workerId;  ssi < ssiEnd;  ssi += workgroupSize) {
        smallSideIndexToPartitionOut[ssi + 1u] = 0;
    }

    ukl_threadgroup_barrier();

    if (workerId == 0) {
        treeDepthInfo->prevNumActivePartitions = treeDepthInfo->numActivePartitions;
        treeDepthInfo->numActivePartitions = nextNumActive;
        treeDepthInfo->numSmallSideRows = totalSmallSideRows;
        treeDepthInfo->prevNumFinishedPartitions = depth == 0 ? 0 : treeDepthInfo->numFinishedPartitions;
        treeDepthInfo->numFinishedPartitions = treeDepthInfo->prevNumFinishedPartitions + numActivePartitions;
        treeDepthInfo->depth += 1;
    }

#if UKL_CPU_BACKEND
    if (workerId == 0) {
        using namespace std;
        cerr << printTreeDepthInfo(*treeDepthInfo) << endl;
    }
#endif

    SYNC_RETURN();
}

typedef struct UpdateWorkEntry {
    uint32_t row;
    uint16_t partition;
    uint16_t smallSideIndex;
    float decodedRow[2];  // The row's weights to false and true
} UpdateWorkEntry;

// [partition, bucket]
UKL_FUNCTION(v1,void,
clearBucketsImpl) (CONSTBUFFER(TreeTrainingInfo) treeTrainingInfo,
                   ROBUFFER(TreeDepthInfo) treeDepthInfo,
                   RWBUFFER(W) bucketsOut,
                   RWBUFFER(W) wAllOut,
                   RWBUFFER(uint32_t) numNonZeroDirectionIndices,
                   CONSTBUFFER(uint8_t) smallSideIndexes,
                   uint16_t partitionWorkerId, uint16_t partitionWorkgroupSize,
                   uint32_t bucket)
{
    // The device has stopped: the host continues from this level.
    if (treeDepthInfo->status != 0)
        return;

    uint32_t numActiveBuckets = treeTrainingInfo->numActiveBuckets;
    uint16_t numActivePartitions = treeDepthInfo->numActivePartitions;
        
    // Clear the number of non zero directions once per kernel
    if (partitionWorkerId == 0 && bucket == 0) {
        numNonZeroDirectionIndices[0] = 0;
    }

    if (bucket >= numActiveBuckets)
        return;
        
    const W empty = W_INIT;
        
    for (uint32_t partition = partitionWorkerId;  partition < numActivePartitions;  partition += partitionWorkgroupSize) {
        if (!smallSideIndexes[partition])
            continue;

        RWBUFFER(W) buckets = bucketsOut + partition * numActiveBuckets;
        
        buckets[bucket] = empty;
        if (bucket == 0) {
            wAllOut[partition] = empty;
        }
    }
}

// Structure for a partition number
typedef struct RowPartitionInfo {
    int16_t num;  // partition number
} RowPartitionInfo;

#define SSI_CACHE_SIZE 512
#define MAX_WORKGROUP_THREADS 1024

typedef struct UpdatePartitionNumbersLocalState {
    atomic_uint scratch[MAX_WORKGROUP_THREADS / 32];  // One per workgroup
    // Most rows live in partitions with a number < 256; avoid main memory accesses for these
    // by caching in local memory
    uint16_t smallSideIndexesCache[SSI_CACHE_SIZE];
} UpdatePartitionNumbersLocalState;


// Second part: per feature plus wAll, transfer examples
//[rowNumber]
SYNC_FUNCTION(v1,
void,
updatePartitionNumbersImpl) (CONSTBUFFER(TreeTrainingInfo) treeTrainingInfo,
                             ROBUFFER(TreeDepthInfo) treeDepthInfo,

                             RWBUFFER(RowPartitionInfo) partitions,
                             RWBUFFER(uint32_t) directions,
                             RWBUFFER(uint32_t) numNonZeroDirectionIndices,
                             RWBUFFER(UpdateWorkEntry) nonZeroDirectionIndices,
                             ROBUFFER(uint8_t) smallSideIndexes,

                             ROBUFFER(IndexedPartitionSplit) allPartitionSplits,
                             ROBUFFER(PartitionInfo) partitionInfo,

                             ROBUFFER(uint32_t) bucketData,
                             CONSTBUFFER(uint32_t) bucketDataOffsets,
                             CONSTBUFFER(uint32_t) bucketNumbers,
                             CONSTBUFFER(uint32_t) bucketEntryBits,
                             CONSTBUFFER(uint32_t) featureIsOrdinal,

                             ROBUFFER(float) decodedRows,
                             RWLOCAL(UpdatePartitionNumbersLocalState) localState,
                             uint32_t workerIdInGrid, uint32_t numWorkersInGrid,
                             uint16_t workerIdInWorkgroup, uint16_t numWorkersInWorkgroup)
{
    // The device has stopped: the host continues from this level.
    if (treeDepthInfo->status != 0)
        SYNC_RETURN();

    uint16_t depth = treeDepthInfo->depth - 1;
    uint32_t numRows = treeTrainingInfo->numRows;

    allPartitionSplits += treeDepthInfo->prevNumFinishedPartitions;

    //uint16_t numSimdGroups = get_local_size(0) / 32;
    //uint16_t simdGroupNum = get_local_id(0) / 32;
    //uint16_t simdLaneNum = get_local_id(0) % 32;

    //RWLOCAL(uint32_t work_group_directions[32];  // 32) 32 = 1024 bits at once, which is the SIMD width

    UKL_GLOBAL_PTR(atomic_uint) nonZeroDirectionCount = &CAST_RWBUFFER(numNonZeroDirectionIndices, atomic_uint)[0];

    // Scratch for my simdgroup
    const uint16_t simdgroup_lane = workerIdInWorkgroup % 32;
    const uint16_t simdgroup_num  = workerIdInWorkgroup / 32;
    UKL_LOCAL_PTR(atomic_uint) simdgroup_scratch = localState->scratch + simdgroup_num;

    for (uint32_t i = 0;  i < numRows;  i += numWorkersInGrid) {
        uint32_t r = i + workerIdInGrid;

        uint16_t storedPartition = r < numRows ? partitions[r].num : 0;
        // At the root, a row with no weight (not in this tree's row sample) is in no partition from the start.
        uint16_t oldPartition = depth != 0 ? storedPartition
            : r < numRows && decodedRows[2 * r] == 0 && decodedRows[2 * r + 1] == 0 ? (uint16_t)-1 : 0;
        uint16_t partition = oldPartition;

        if (r < numRows && partition != (uint16_t)-1) {
            PartitionInfo info = partitionInfo[partition];

            if (info.left == -1 || info.right == -1) {
                partition = -1;
            }
            else {
                int16_t splitFeature = allPartitionSplits[partition].feature;
                uint16_t splitValue = allPartitionSplits[partition].value;
                uint32_t kind = featureIsOrdinal[splitFeature];  // FEATURE_KIND_*

                // Split feature values go here
                uint32_t splitBucketDataOffset = bucketDataOffsets[splitFeature];
                //uint32_t splitBucketDataLength = bucketDataOffsets[splitFeature + 1] - splitBucketDataOffset;
                //uint32_t splitNumBuckets = bucketNumbers[splitFeature + 1] - bucketNumbers[splitFeature];
                ROBUFFER(uint32_t) splitBucketData = bucketData + splitBucketDataOffset;
                uint16_t splitBucketBits = bucketEntryBits[splitFeature];

                uint16_t bucket = getBucket(r,
                                            splitBucketData, 0 /*splitBucketDataLength*/,
                                            splitBucketBits, 0 /*splitNumBuckets*/);
                
                // An ordinal split's left is below its value; a categorical split's is its bucket, or (CART) its subset.
                uint16_t side = kind == 1 ? bucket >= splitValue
                    : kind == 2 ? !inCategorySet(allPartitionSplits[partition].subset, bucket)
                    : bucket != splitValue;

                // Set the new partition number
                uint16_t newPartitionNumber = side ? info.right : info.left;
                partition = newPartitionNumber;
            }
        }

        bool direction = r < numRows && partition != oldPartition && partition != (uint16_t)-1;
        if (r < numRows && partition != storedPartition)
            partitions[r].num = partition;

        //if (r + 32 >= numRows)
        //    break;

        uint32_t simdDirections = ukl_simdgroup_ballot(direction, simdgroup_lane, simdgroup_scratch);

        //if (simd_is_first() && (r / 32) * 32 < numRows) {
        //    directions[r/32] = simdDirections;
        //}

        uint16_t numDirections = ukl_popcount(simdDirections);

        //using namespace std;
        //cerr << "lane " << simdgroup_lane << " numDirections = " << numDirections << endl;

        if (numDirections == 0)
            continue;

        uint32_t nonZeroDirectionBase = 0;
        if (simdgroup_lane == 0) {
            nonZeroDirectionBase = atom_add(nonZeroDirectionCount, numDirections);
        }

        nonZeroDirectionBase = ukl_simdgroup_broadcast_first(nonZeroDirectionBase, simdgroup_lane, simdgroup_scratch);

        uint16_t n = ukl_prefix_exclusive_sum_bitmask(simdDirections, simdgroup_lane);

        if (direction) {
            uint16_t smallPartitionIndex = /*partition < SSI_CACHE_SIZE ? smallSideIndexesCache[partition] :*/ smallSideIndexes[partition];
            const UpdateWorkEntry work = { r, partition, smallPartitionIndex, { decodedRows[2 * r], decodedRows[2 * r + 1] } };
            nonZeroDirectionIndices[nonZeroDirectionBase + n] = work;
        }
    }

    SYNC_RETURN();
}

typedef struct UpdateBucketsLocalState {
    uint16_t smallSideIndexesCache[SSI_CACHE_SIZE];
} UpdateBucketsLocalState;

// [row, feature]
SYNC_FUNCTION(v1,
void,
updateBucketsImpl) (CONSTBUFFER(TreeTrainingInfo) treeTrainingInfo,
                    ROBUFFER(TreeDepthInfo) treeDepthInfo,
                    ROBUFFER(RowPartitionInfo) partitions,
                    ROBUFFER(uint32_t) directions,
                    ROBUFFER(uint32_t) numNonZeroDirectionIndices,
                    RWBUFFER(UpdateWorkEntry) nonZeroDirectionIndices,
                    RWBUFFER(W) buckets,
                    RWBUFFER(W) wAll,
                    CONSTBUFFER(uint8_t) smallSideIndexes,
                    CONSTBUFFER(uint16_t) smallSideIndexToPartition,

                    // Row data
                    ROBUFFER(float) decodedRows,
                    
                    // Feature data
                    ROBUFFER(uint32_t) bucketData,
                    ROBUFFER(uint32_t) bucketDataOffsets,
                    ROBUFFER(uint32_t) bucketNumbers,
                    ROBUFFER(uint32_t) bucketEntryBits,

                    ROBUFFER(uint32_t) activeFeatureList,
                    ROBUFFER(uint32_t) featureIsOrdinal,

                    RWLOCAL(W) wLocal,
                    uint16_t maxLocalBuckets,
                    RWLOCAL(UpdateBucketsLocalState) localState,

                    int16_t featureWorkerId,
                    uint16_t workerIdInWorkgroup, uint16_t numWorkersInWorkgroup,
                    uint16_t workerIdInGrid, uint16_t numWorkersInGrid)
{
    // The device has stopped: the host continues from this level.
    if (treeDepthInfo->status != 0)
        SYNC_RETURN();

    int16_t fidx = featureWorkerId - 1;  // -1 means wAll, otherwise it's the feature number
    const uint16_t numActivePartitions = treeDepthInfo[0].numActivePartitions;
    const uint32_t numActiveBuckets = treeTrainingInfo[0].numActiveBuckets;
    const uint16_t numActiveFeatures = treeTrainingInfo[0].numActiveFeatures;

    if (fidx >= numActiveFeatures)
        SYNC_RETURN();

    int16_t f = fidx == -1 ? -1 : activeFeatureList[fidx];

    // We have to set up to access two different features:
    // 1) The feature we're splitting on for this example (splitFeature)
    // 2) The feature we're updating for the split (f)
    // Thus, we need to perform the same work twice, once for each of the
    // features.
    
    uint16_t numBucketsPerPartition;        // How many buckets for this feature?
    uint16_t bucketBits;
    uint16_t numLocalBuckets;
            
    // Pointer to the global array we eventually want to update
    RWBUFFER(W) wGlobal;

    if (f == -1) {
        numBucketsPerPartition = 1;
        wGlobal = wAll;
        numLocalBuckets = min((uint16_t)(numActivePartitions / 2), maxLocalBuckets);
        numLocalBuckets = min(numLocalBuckets, (uint16_t)254);
    }
    else {
        uint32_t bucketDataOffset = bucketDataOffsets[f];
        numBucketsPerPartition = bucketNumbers[f + 1] - bucketNumbers[f];
        bucketData = bucketData + bucketDataOffset;
        bucketBits = bucketEntryBits[f];
        numLocalBuckets = min((uint32_t)numBucketsPerPartition * numActivePartitions / 2, (uint32_t)maxLocalBuckets);
        wGlobal = buckets + bucketNumbers[f];
    }

    // We call getBucket, but since our stride is the workgroup width (which is always a multiple of 32),
    // we always use the same bit number and mask.  This code allows us to avoid most of the logic by
    // pre-computing the constants.

    // Clear our local accumulation buckets to get started
    for (uint32_t b = workerIdInWorkgroup;  b < numLocalBuckets; b += numWorkersInWorkgroup) {
        zeroW(wLocal + b);
    }

    // Wait for all buckets to be clear
    ukl_threadgroup_barrier();
    
    //numLocalBuckets = 0;  // DEBUG DO NOT COMMIT

    uint32_t numNonZero = numNonZeroDirectionIndices[0];

    for (uint32_t i = workerIdInGrid;  i < numNonZero;  i += numWorkersInGrid) {

        const UpdateWorkEntry work = nonZeroDirectionIndices[i];

        const uint32_t r = work.row;
        const uint16_t partition = work.partition;
        const uint16_t smallPartitionIndex = work.smallSideIndex;
        const float wFalse = work.decodedRow[0];
        const float wTrue = work.decodedRow[1];

        uint32_t toBucketLocal;
        uint32_t toBucketGlobal;
        //uint8_t smallPartitionIndex = partition < 256 ? smallSideIndexesCache[partition] : smallSideIndexes[partition];
        
        if (f == -1) {
            // Since we don't touch the buckets on the left side of the
            // partition, we don't need to have local accumulators for them.
            // Hence, the partition number for local is the left partition.
            if (smallPartitionIndex == 255)
                toBucketLocal = -1;
            else
                toBucketLocal = smallPartitionIndex - 1;
            toBucketGlobal = partition;
        }
        else {
            uint16_t bucket = getBucket(r /*exampleNum*/,
                                        bucketData, 0 /* bucketDataLength */,
                                        bucketBits, 0 /* numBucketsPerPartition */);
            toBucketGlobal = partition * numActiveBuckets + bucket;
            if (smallPartitionIndex == 255)
                toBucketLocal = -1;
            else
                toBucketLocal = (smallPartitionIndex - 1) * numBucketsPerPartition + bucket;
        }

#if 0
        using namespace std;
        cerr << "transferring " << i << " of " << numNonZero << " partition " << partition << " feature " << f 
             << " ssr " << smallPartitionIndex
             << " row " << r << ":" << decodedRow << " toBucketLocal " << toBucketLocal << " toBucketGlobal " << toBucketGlobal << endl;
#endif

        if (toBucketLocal < numLocalBuckets) {
            //atom_inc(&numLocalUpdates);
            addRowLocal(&wLocal[toBucketLocal], wFalse, wTrue);
        }
        else {
            //atom_inc(&numGlobalUpdates);
            addRowGlobal(&wGlobal[toBucketGlobal], wFalse, wTrue);
        }
    }

    // Wait for all buckets to be updated, before we write them back to the global mem
    ukl_threadgroup_barrier();
    
    // Now write our local changes to the global
    for (uint32_t b = workerIdInWorkgroup;  b < numLocalBuckets;  b += numWorkersInWorkgroup) {
        if (wLocal[b].count != 0) {
            //++numCopyLocalToGlobal;
            if (f == -1) {
                uint32_t bucketNumberGlobal = smallSideIndexToPartition[b + 1];
                incrementWOut(&wGlobal[bucketNumberGlobal], &wLocal[b]);
                continue;
            }

            // TODO: avoid div/mod if possible in these calculations
            uint32_t partition = b / numBucketsPerPartition;
            uint32_t bucket = b % numBucketsPerPartition;

            uint32_t bucketNumberGlobal = smallSideIndexToPartition[partition + 1] * numActiveBuckets + bucket;

            if (f == 0 && false) {
                printf("f %d local bucket %d part %d buck %d nb %d nab %d global bucket %d cnt %d\n",
                    f, b, partition, bucket, numBucketsPerPartition, numActiveBuckets, bucketNumberGlobal,
                    wLocal[b].count);
            }

            incrementWOut(&wGlobal[bucketNumberGlobal], &wLocal[b]);
            //atomic_inc(&numGlobalUpdates);
        }
    }
}

// For each partition and each bucket, we up to now accumulated just the
// weight that needs to be transferred in the right hand side of the
// partition splits.  We need to fix this up by:
// 1.  Subtracting this weight from the left hand side
// 2.  Flipping the buckets where the big amount of weight belongs on the
//     right not on the left.
//
// This is a 2 dimensional kernel:
// Dimension 0 = partition number (from 0 to the old number of partitions)
// Dimension 1 = bucket number (from 0 to the number of active buckets); may be padded

UKL_FUNCTION(v1,void,
fixupBucketsImpl) (CONSTBUFFER(TreeTrainingInfo) treeTrainingInfo,
                   ROBUFFER(TreeDepthInfo) treeDepthInfo,
                   RWBUFFER(W) buckets,
                   RWBUFFER(W) wAll,
                   ROBUFFER(PartitionInfo) partitionInfo,
                   ROBUFFER(uint8_t) smallSideIndexes,
                   uint32_t bucket,
                   uint16_t partitionWorkerIdInGrid,
                   uint16_t partitionNumWorkersInGrid)
{
    // The device has stopped: the host continues from this level.
    if (treeDepthInfo->status != 0)
        return;

    uint32_t numActiveBuckets = treeTrainingInfo->numActiveBuckets;
    uint16_t numActivePartitions = treeDepthInfo->prevNumActivePartitions;
    uint32_t j = bucket;  // bucket number in partition
    if (j >= numActiveBuckets)
        return;

    for (uint32_t partition = partitionWorkerIdInGrid;  partition < numActivePartitions;  partition += partitionNumWorkersInGrid) {

        PartitionInfo info = partitionInfo[partition];

#if UKL_CPU_BACKEND
        using namespace std;
        if (j == 0 && false) {
            cerr << "partition " << partition << " info.left = " << info.left << " info.right = " << info.right << endl;
        }
#endif

        if (info.left == -1 || info.right == -1)
            continue;

        // The small side partition always gets subtracted from the large size partition
        int32_t to, from;
        if (smallSideIndexes[info.left]) {
            to = info.right;
            from = info.left;
        }
        else {
            to = info.left;
            from = info.right;
        }

#if UKL_CPU_BACKEND
        if (j == 0 && false) {
            using namespace std;
            cerr << "moving buckets from " << from << " to " << to << endl;
        }
#endif

        RWBUFFER(W) bucketsFrom = buckets + from * numActiveBuckets;
        RWBUFFER(W) bucketsTo = buckets + to * numActiveBuckets;

#if UKL_CPU_BACKEND
        if (bucketsFrom[j].count > 0 && false) {
            cerr << "  bucket " << j << " subtracting "
                 << printWYouFucker(&bucketsFrom[j]) << " from " << printWYouFucker(&bucketsTo[j]) << endl;
        }
#endif

        // Each active parent `to` is disjoint from every other split's `to`, and `j` is unique per thread,
        // so plain non-atomic subtraction is exact and avoids 3 global atomics per bucket.
        W fromW = bucketsFrom[j];
        if (fromW.count != 0) {
            bucketsTo[j].vals[0] -= fromW.vals[0];
            bucketsTo[j].vals[1] -= fromW.vals[1];
            bucketsTo[j].count   -= fromW.count;
        }
        if (j == 0) {
            W fromAll = wAll[from];
            if (fromAll.count != 0) {
                wAll[to].vals[0] -= fromAll.vals[0];
                wAll[to].vals[1] -= fromAll.vals[1];
                wAll[to].count   -= fromAll.count;
            }
        }
    }
}


// Prediction (rerail's addition): a forest flattened into nodes, routing each row by its buckets as training did.

// One node of a flattened forest. A child is a node's index when it is at least 0, and leaf -(child + 1) when it is
// Single-warp shuffle primitives (32 lanes on GPU; UKL_SIMD_WIDTH = 8 or 16 on CPU vector/AOT).
#ifdef UKL_SIMD_WIDTH
#define RF_SIMD_W UKL_SIMD_WIDTH
#else
#define RF_SIMD_W 32u
#endif
#if RF_SIMD_W < 32u
#define RF_ASSIGN_WARPS 1u
#define RF_ASSIGN_THREADS RF_SIMD_W
#else
#define RF_ASSIGN_WARPS 4u
#define RF_ASSIGN_THREADS 128u
#endif
#if defined(UKL_METAL)
#define RF_HAS_WARP_SHUFFLE 1
static inline uint32_t rfSimdBallot(bool pred) { return (uint32_t)(metal::simd_vote::vote_t)metal::simd_ballot(pred); }
static inline int32_t  rfSimdPrefixIncI32(int32_t v, uint16_t lane) { (void)lane; return metal::simd_prefix_inclusive_sum(v); }
static inline int32_t  rfSimdShuffleI32(int32_t v, uint16_t src)    { return metal::simd_shuffle(v, src); }
static inline int32_t  rfSimdShuffleDownI32(int32_t v, uint16_t d)  { return metal::simd_shuffle_down(v, d); }
static inline float    rfSimdShuffleDownF32(float v, uint16_t d)    { return metal::simd_shuffle_down(v, d); }
static inline int32_t  rfSimdShuffleXorI32(int32_t v, uint16_t d)   { return metal::simd_shuffle_xor(v, d); }
static inline float    rfSimdShuffleXorF32(float v, uint16_t d)     { return metal::simd_shuffle_xor(v, d); }
#elif defined(UKL_CUDA) && !defined(UKL_HIP)
#define RF_HAS_WARP_SHUFFLE 1
static __device__ __forceinline__ uint32_t rfSimdBallot(bool pred) { return __ballot_sync(0xffffffffu, pred); }
static __device__ __forceinline__ int32_t  rfSimdPrefixIncI32(int32_t v, uint16_t lane) {
    int32_t x = __shfl_up_sync(0xffffffffu, v, 1);  if (lane >= 1u)  v += x;
    x = __shfl_up_sync(0xffffffffu, v, 2);          if (lane >= 2u)  v += x;
    x = __shfl_up_sync(0xffffffffu, v, 4);          if (lane >= 4u)  v += x;
    x = __shfl_up_sync(0xffffffffu, v, 8);          if (lane >= 8u)  v += x;
    x = __shfl_up_sync(0xffffffffu, v, 16);         if (lane >= 16u) v += x;
    return v;
}
static __device__ __forceinline__ int32_t rfSimdShuffleI32(int32_t v, uint16_t src)    { return __shfl_sync(0xffffffffu, v, src); }
static __device__ __forceinline__ int32_t rfSimdShuffleDownI32(int32_t v, uint16_t d)  { return __shfl_down_sync(0xffffffffu, v, d); }
static __device__ __forceinline__ float   rfSimdShuffleDownF32(float v, uint16_t d)    { return __shfl_down_sync(0xffffffffu, v, d); }
static __device__ __forceinline__ int32_t rfSimdShuffleXorI32(int32_t v, uint16_t d)   { return __shfl_xor_sync(0xffffffffu, v, d); }
static __device__ __forceinline__ float   rfSimdShuffleXorF32(float v, uint16_t d)     { return __shfl_xor_sync(0xffffffffu, v, d); }
#elif defined(UKL_VEC) && RF_SIMD_W > 1u
#define RF_HAS_WARP_SHUFFLE 1
static inline uint32_t rfSimdBallot(bool pred) { return (uint32_t)__ukl_sg_ballot(pred); }
static inline int32_t  rfSimdPrefixIncI32(int32_t v, uint32_t lane) {
    uint32_t s = (uint32_t)v;
    uint32_t x = __ukl_sg_shuffle_up(s, 1u);  s += (-(uint32_t)(lane >= 1u)) & x;
    x = __ukl_sg_shuffle_up(s, 2u);           s += (-(uint32_t)(lane >= 2u)) & x;
    x = __ukl_sg_shuffle_up(s, 4u);           s += (-(uint32_t)(lane >= 4u)) & x;
#if RF_SIMD_W > 8u
    x = __ukl_sg_shuffle_up(s, 8u);           s += (-(uint32_t)(lane >= 8u)) & x;
#endif
#if RF_SIMD_W > 16u
    x = __ukl_sg_shuffle_up(s, 16u);          s += (-(uint32_t)(lane >= 16u)) & x;
#endif
    return (int32_t)s;
}
static inline int32_t rfSimdShuffleI32(int32_t v, uint16_t src)    { return (int32_t)__ukl_sg_shuffle((uint32_t)v, (uint32_t)src); }
static inline int32_t rfSimdShuffleDownI32(int32_t v, uint16_t d)  { return (int32_t)__ukl_sg_shuffle_down((uint32_t)v, (uint32_t)d); }
static inline float   rfSimdShuffleDownF32(float v, uint16_t d)    { return reinterpretIntAsFloat((int32_t)__ukl_sg_shuffle_down((uint32_t)reinterpretFloatAsInt(v), (uint32_t)d)); }
static inline int32_t rfSimdShuffleXorI32(int32_t v, uint16_t d)   { return (int32_t)__ukl_sg_shuffle_xor((uint32_t)v, (uint32_t)d); }
static inline float   rfSimdShuffleXorF32(float v, uint16_t d)     { return reinterpretIntAsFloat((int32_t)__ukl_sg_shuffle_xor((uint32_t)reinterpretFloatAsInt(v), (uint32_t)d)); }
#else
#define RF_HAS_WARP_SHUFFLE 0
#endif

// below 0.
typedef struct PredictNode {
    uint16_t feature;       // The feature's index (its bucket column)
    uint8_t bucketBits;     // The bits of each of the feature's buckets
    uint8_t ordinal;        // 1: true is the buckets below splitBucket; 0: true is splitBucket itself; 2: true is
                            // the buckets of subset splitBucket (CART's categorical split)
    uint32_t splitBucket;   // The bucket the trainer split at; for a subset, its place in the subsets
    int32_t childTrue;
    int32_t childFalse;
} PredictNode;

// Branchless packed-pair feature bucket pickers: 2x 16-bit buckets packed per uint32_t register.
// Zero CFG branches in ukl_vec (both JIT and AOT), half the registers on GPU, and 4-pair fast path for <= 8 features.
UKL_FUNCTION(v1,uint32_t,predictPick8)(uint32_t f,
                                       uint32_t p01, uint32_t p23, uint32_t p45, uint32_t p67)
{
    uint32_t fp = f >> 1u;
    uint32_t pair = ((-(uint32_t)(fp == 0u)) & p01)
                  | ((-(uint32_t)(fp == 1u)) & p23)
                  | ((-(uint32_t)(fp == 2u)) & p45)
                  | ((-(uint32_t)(fp == 3u)) & p67);
    return (pair >> ((f & 1u) << 4u)) & 0xffffu;
}

UKL_FUNCTION(v1,uint32_t,predictPick16Pairs)(uint32_t f,
                                             uint32_t p01, uint32_t p23, uint32_t p45, uint32_t p67,
                                             uint32_t p89, uint32_t pAB, uint32_t pCD, uint32_t pEF)
{
    uint32_t fp = f >> 1u;
    uint32_t pair = ((-(uint32_t)(fp == 0u)) & p01)
                  | ((-(uint32_t)(fp == 1u)) & p23)
                  | ((-(uint32_t)(fp == 2u)) & p45)
                  | ((-(uint32_t)(fp == 3u)) & p67)
                  | ((-(uint32_t)(fp == 4u)) & p89)
                  | ((-(uint32_t)(fp == 5u)) & pAB)
                  | ((-(uint32_t)(fp == 6u)) & pCD)
                  | ((-(uint32_t)(fp == 7u)) & pEF);
    return (pair >> ((f & 1u) << 4u)) & 0xffffu;
}

#if defined(UKL_VEC)
static inline int32_t predictStepByte8(int32_t at, uint32_t lo4, uint32_t hi4,
                                       ROBUFFER(uint64_t) nodePairs, ROBUFFER(uint32_t) subsets)
{
    uint32_t uat = (uint32_t)at;
    uint64_t hdr  = nodePairs[uat * 2u];
    uint64_t kids = (nodePairs + 1u)[uat * 2u];
    uint32_t w0 = (uint32_t)hdr;
    uint32_t splitBucket = (uint32_t)(hdr >> 32u);
    uint32_t feature = w0 & 0xffffu;
    uint32_t ordinal = w0 >> 24u;
    uint32_t packed = (feature < 4u) ? lo4 : hi4;
    uint32_t bucket = (packed >> ((feature & 3u) << 3u)) & 0xffu;
    bool isTrue;
    if (ordinal < 2u) {
        isTrue = (ordinal == 1u) ? (bucket < splitBucket) : (bucket == splitBucket);
    } else {
        isTrue = inCategorySet(subsets + splitBucket * CATEGORY_SET_WORDS, (uint16_t)bucket);
    }
    return (int32_t)(isTrue ? (uint32_t)kids : (uint32_t)(kids >> 32u));
}
#endif

// [row group]: the forest's prediction for each row, the trees' leaf distributions (two labels) weighted.
// Zero-barrier, zero-RWLOCAL prediction kernel:
// - When lanesPerRow == 1: each lane walks all trees of one item directly with zero shuffles.
// - When lanesPerRow > 1 (single-warp CPU/GPU group, threadsPerGroup <= RF_SIMD_W): lane 0 extracts
//   feature buckets and broadcasts across lanesPerRow via warp shuffle, each lane walks 1/lanesPerRow of
//   the trees, and warp-shuffle reduction sums (p0, p1) with zero shared memory and zero barriers.
UKL_FUNCTION(v1,void,
predictForest1LaneImpl) (uint32_t numItems,
                         uint32_t numForests,
                         uint32_t numFeatures,
                         uint32_t maxDepth,
                         uint32_t lanesPerRow,
                         uint32_t columnStride,
                         ROBUFFER(uint32_t) bucketData,
                         ROBUFFER(uint32_t) featureBits,
                         ROBUFFER(PredictNode) nodes,
                         ROBUFFER(uint32_t) subsets,
                         ROBUFFER(uint32_t) forestTreeStart,
                         ROBUFFER(int32_t) treeRoots,
                         ROBUFFER(float) treeWeights,
                         ROBUFFER(float) leafPreds,
                         RWBUFFER(float) predictionsOut,
                         uint32_t groupId,
                         uint16_t threadId,
                         uint16_t threadsPerGroup)
{
#if defined(UKL_VEC)
    (void)lanesPerRow;
    uint32_t r = groupId * (uint32_t)threadsPerGroup + (uint32_t)threadId;
    if (r >= numItems)
        return;
    uint32_t numRows = numItems / numForests;
    uint32_t forest = r / numRows;
    uint32_t row = r - forest * numRows;
    uint32_t outIdx = row * numForests + forest;

    bool useReg8 = numFeatures <= 8u;
    bool useReg16 = numFeatures <= 16u;
    bool useByte8 = false;
    uint32_t lo4 = 0u, hi4 = 0u;
    uint32_t p01 = 0u, p23 = 0u, p45 = 0u, p67 = 0u;
    uint32_t p89 = 0u, pAB = 0u, pCD = 0u, pEF = 0u;
    if (useReg16) {
        uint32_t r0 = ( 0u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  0u * columnStride, (uint16_t)featureBits[ 0u], row) : 0u;
        uint32_t r1 = ( 1u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  1u * columnStride, (uint16_t)featureBits[ 1u], row) : 0u;
        uint32_t r2 = ( 2u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  2u * columnStride, (uint16_t)featureBits[ 2u], row) : 0u;
        uint32_t r3 = ( 3u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  3u * columnStride, (uint16_t)featureBits[ 3u], row) : 0u;
        uint32_t r4 = ( 4u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  4u * columnStride, (uint16_t)featureBits[ 4u], row) : 0u;
        uint32_t r5 = ( 5u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  5u * columnStride, (uint16_t)featureBits[ 5u], row) : 0u;
        uint32_t r6 = ( 6u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  6u * columnStride, (uint16_t)featureBits[ 6u], row) : 0u;
        uint32_t r7 = ( 7u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  7u * columnStride, (uint16_t)featureBits[ 7u], row) : 0u;
        if (useReg8 && ((r0 | r1 | r2 | r3 | r4 | r5 | r6 | r7) < 256u)) {
            useByte8 = true;
            lo4 = r0 | (r1 << 8u) | (r2 << 16u) | (r3 << 24u);
            hi4 = r4 | (r5 << 8u) | (r6 << 16u) | (r7 << 24u);
        } else {
            p01 = r0 | (r1 << 16u);
            p23 = r2 | (r3 << 16u);
            p45 = r4 | (r5 << 16u);
            p67 = r6 | (r7 << 16u);
            if (!useReg8) {
                uint32_t r8  = ( 8u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  8u * columnStride, (uint16_t)featureBits[ 8u], row) : 0u;
                uint32_t r9  = ( 9u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  9u * columnStride, (uint16_t)featureBits[ 9u], row) : 0u;
                uint32_t r10 = (10u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData + 10u * columnStride, (uint16_t)featureBits[10u], row) : 0u;
                uint32_t r11 = (11u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData + 11u * columnStride, (uint16_t)featureBits[11u], row) : 0u;
                uint32_t r12 = (12u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData + 12u * columnStride, (uint16_t)featureBits[12u], row) : 0u;
                uint32_t r13 = (13u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData + 13u * columnStride, (uint16_t)featureBits[13u], row) : 0u;
                uint32_t r14 = (14u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData + 14u * columnStride, (uint16_t)featureBits[14u], row) : 0u;
                uint32_t r15 = (15u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData + 15u * columnStride, (uint16_t)featureBits[15u], row) : 0u;
                p89 = r8  | (r9  << 16u);
                pAB = r10 | (r11 << 16u);
                pCD = r12 | (r13 << 16u);
                pEF = r14 | (r15 << 16u);
            }
        }
    }

    ROBUFFER(uint64_t) nodePairs = CAST_ROBUFFER(nodes, uint64_t);
    ROBUFFER(uint64_t) leafPairs = CAST_ROBUFFER(leafPreds, uint64_t);
    float p0 = 0.0f, p1 = 0.0f;
    uint32_t startTree = forestTreeStart[forest];
    uint32_t endTree = forestTreeStart[forest + 1u];
    if (useByte8) {
        // Walk 4 trees in lockstep so the CPU issues 4 independent node loads per depth step
        // (4x L1/L2 memory-level parallelism), accumulating leaves in exact tree order.
        uint32_t t = startTree;
        bool bad = false;
        for (;  t + 4u <= endTree;  t += 4u) {
            int32_t at0 = treeRoots[t];
            int32_t at1 = treeRoots[t + 1u];
            int32_t at2 = treeRoots[t + 2u];
            int32_t at3 = treeRoots[t + 3u];
            uint32_t d = 0u;
            for (;  d < maxDepth && at0 >= 0 && at1 >= 0 && at2 >= 0 && at3 >= 0;  ++d) {
                at0 = predictStepByte8(at0, lo4, hi4, nodePairs, subsets);
                at1 = predictStepByte8(at1, lo4, hi4, nodePairs, subsets);
                at2 = predictStepByte8(at2, lo4, hi4, nodePairs, subsets);
                at3 = predictStepByte8(at3, lo4, hi4, nodePairs, subsets);
            }
            for (uint32_t d0 = d;  d0 < maxDepth && at0 >= 0;  ++d0) at0 = predictStepByte8(at0, lo4, hi4, nodePairs, subsets);
            for (uint32_t d1 = d;  d1 < maxDepth && at1 >= 0;  ++d1) at1 = predictStepByte8(at1, lo4, hi4, nodePairs, subsets);
            for (uint32_t d2 = d;  d2 < maxDepth && at2 >= 0;  ++d2) at2 = predictStepByte8(at2, lo4, hi4, nodePairs, subsets);
            for (uint32_t d3 = d;  d3 < maxDepth && at3 >= 0;  ++d3) at3 = predictStepByte8(at3, lo4, hi4, nodePairs, subsets);
            if (at0 >= 0 || at1 >= 0 || at2 >= 0 || at3 >= 0) {
                p0 = p1 = NAN;
                bad = true;
                break;
            }
            float w0 = treeWeights[t];
            float w1 = treeWeights[t + 1u];
            float w2 = treeWeights[t + 2u];
            float w3 = treeWeights[t + 3u];
            uint64_t lp0 = leafPairs[(uint32_t)(-(at0 + 1))];
            uint64_t lp1 = leafPairs[(uint32_t)(-(at1 + 1))];
            uint64_t lp2 = leafPairs[(uint32_t)(-(at2 + 1))];
            uint64_t lp3 = leafPairs[(uint32_t)(-(at3 + 1))];
            p0 += w0 * reinterpretIntAsFloat((int32_t)(uint32_t)lp0);
            p1 += w0 * reinterpretIntAsFloat((int32_t)(uint32_t)(lp0 >> 32u));
            p0 += w1 * reinterpretIntAsFloat((int32_t)(uint32_t)lp1);
            p1 += w1 * reinterpretIntAsFloat((int32_t)(uint32_t)(lp1 >> 32u));
            p0 += w2 * reinterpretIntAsFloat((int32_t)(uint32_t)lp2);
            p1 += w2 * reinterpretIntAsFloat((int32_t)(uint32_t)(lp2 >> 32u));
            p0 += w3 * reinterpretIntAsFloat((int32_t)(uint32_t)lp3);
            p1 += w3 * reinterpretIntAsFloat((int32_t)(uint32_t)(lp3 >> 32u));
        }
        if (!bad) {
            for (;  t < endTree;  ++t) {
                int32_t at = treeRoots[t];
                for (uint32_t d = 0u;  d < maxDepth && at >= 0;  ++d) {
                    at = predictStepByte8(at, lo4, hi4, nodePairs, subsets);
                }
                if (at >= 0) {
                    p0 = p1 = NAN;
                    break;
                }
                uint32_t leaf = (uint32_t)(-(at + 1));
                float w = treeWeights[t];
                uint64_t lp = leafPairs[leaf];
                p0 += w * reinterpretIntAsFloat((int32_t)(uint32_t)lp);
                p1 += w * reinterpretIntAsFloat((int32_t)(uint32_t)(lp >> 32u));
            }
        }
    } else {
        for (uint32_t t = startTree;  t < endTree;  ++t) {
            int32_t at = treeRoots[t];
            for (uint32_t d = 0u;  d < maxDepth;  ++d) {
                if (at < 0)
                    break;
                uint32_t uat = (uint32_t)at;
                uint64_t hdr  = nodePairs[uat * 2u];
                uint64_t kids = (nodePairs + 1u)[uat * 2u];
                uint32_t w0 = (uint32_t)hdr;
                uint32_t splitBucket = (uint32_t)(hdr >> 32u);
                uint32_t feature = w0 & 0xffffu;
                uint32_t ordinal = w0 >> 24u;
                uint32_t bucket = useReg8
                    ? predictPick8(feature, p01, p23, p45, p67)
                    : useReg16
                        ? predictPick16Pairs(feature, p01, p23, p45, p67, p89, pAB, pCD, pEF)
                        : (uint32_t)extract16BitRange32(bucketData + feature * columnStride, (uint16_t)((w0 >> 16u) & 0xffu), row);
                bool isTrue;
                if (ordinal == 1u) {
                    isTrue = bucket < splitBucket;
                } else if (ordinal == 0u) {
                    isTrue = bucket == splitBucket;
                } else {
                    isTrue = inCategorySet(subsets + splitBucket * CATEGORY_SET_WORDS, (uint16_t)bucket);
                }
                at = (int32_t)(isTrue ? (uint32_t)kids : (uint32_t)(kids >> 32u));
            }
            if (at >= 0) {
                p0 = p1 = NAN;
                break;
            }
            uint32_t leaf = (uint32_t)(-(at + 1));
            float w = treeWeights[t];
            uint64_t lp = leafPairs[leaf];
            p0 += w * reinterpretIntAsFloat((int32_t)(uint32_t)lp);
            p1 += w * reinterpretIntAsFloat((int32_t)(uint32_t)(lp >> 32u));
        }
    }
    predictionsOut[2u * outIdx] = p0;
    predictionsOut[2u * outIdx + 1u] = p1;
#else
    uint32_t rowsPerGroup = threadsPerGroup / lanesPerRow;
    uint32_t localRow = threadId % rowsPerGroup;
    uint32_t lane = threadId / rowsPerGroup;
    uint32_t r = groupId * rowsPerGroup + localRow;
    if (lanesPerRow == 1u && r >= numItems)
        return;
    uint32_t numRows = numItems / numForests;
    uint32_t forest = r / numRows;
    uint32_t row = r - forest * numRows;
    uint32_t outIdx = row * numForests + forest;
    bool active = r < numItems;

    bool useReg8 = numFeatures <= 8u;
    bool useReg16 = numFeatures <= 16u;
    uint32_t p01 = 0u, p23 = 0u, p45 = 0u, p67 = 0u;
    uint32_t p89 = 0u, pAB = 0u, pCD = 0u, pEF = 0u;
    if (useReg16) {
        if (active && lane == 0u) {
            uint32_t r0 = ( 0u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  0u * columnStride, (uint16_t)featureBits[ 0u], row) : 0u;
            uint32_t r1 = ( 1u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  1u * columnStride, (uint16_t)featureBits[ 1u], row) : 0u;
            uint32_t r2 = ( 2u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  2u * columnStride, (uint16_t)featureBits[ 2u], row) : 0u;
            uint32_t r3 = ( 3u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  3u * columnStride, (uint16_t)featureBits[ 3u], row) : 0u;
            uint32_t r4 = ( 4u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  4u * columnStride, (uint16_t)featureBits[ 4u], row) : 0u;
            uint32_t r5 = ( 5u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  5u * columnStride, (uint16_t)featureBits[ 5u], row) : 0u;
            uint32_t r6 = ( 6u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  6u * columnStride, (uint16_t)featureBits[ 6u], row) : 0u;
            uint32_t r7 = ( 7u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  7u * columnStride, (uint16_t)featureBits[ 7u], row) : 0u;
            p01 = r0 | (r1 << 16u);
            p23 = r2 | (r3 << 16u);
            p45 = r4 | (r5 << 16u);
            p67 = r6 | (r7 << 16u);
            if (!useReg8) {
                uint32_t r8  = ( 8u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  8u * columnStride, (uint16_t)featureBits[ 8u], row) : 0u;
                uint32_t r9  = ( 9u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  9u * columnStride, (uint16_t)featureBits[ 9u], row) : 0u;
                uint32_t r10 = (10u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData + 10u * columnStride, (uint16_t)featureBits[10u], row) : 0u;
                uint32_t r11 = (11u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData + 11u * columnStride, (uint16_t)featureBits[11u], row) : 0u;
                uint32_t r12 = (12u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData + 12u * columnStride, (uint16_t)featureBits[12u], row) : 0u;
                uint32_t r13 = (13u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData + 13u * columnStride, (uint16_t)featureBits[13u], row) : 0u;
                uint32_t r14 = (14u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData + 14u * columnStride, (uint16_t)featureBits[14u], row) : 0u;
                uint32_t r15 = (15u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData + 15u * columnStride, (uint16_t)featureBits[15u], row) : 0u;
                p89 = r8  | (r9  << 16u);
                pAB = r10 | (r11 << 16u);
                pCD = r12 | (r13 << 16u);
                pEF = r14 | (r15 << 16u);
            }
        }
#if RF_HAS_WARP_SHUFFLE
        if (lanesPerRow > 1u) {
            p01 = (uint32_t)rfSimdShuffleI32((int32_t)p01, (uint16_t)localRow);
            p23 = (uint32_t)rfSimdShuffleI32((int32_t)p23, (uint16_t)localRow);
            p45 = (uint32_t)rfSimdShuffleI32((int32_t)p45, (uint16_t)localRow);
            p67 = (uint32_t)rfSimdShuffleI32((int32_t)p67, (uint16_t)localRow);
            if (!useReg8) {
                p89 = (uint32_t)rfSimdShuffleI32((int32_t)p89, (uint16_t)localRow);
                pAB = (uint32_t)rfSimdShuffleI32((int32_t)pAB, (uint16_t)localRow);
                pCD = (uint32_t)rfSimdShuffleI32((int32_t)pCD, (uint16_t)localRow);
                pEF = (uint32_t)rfSimdShuffleI32((int32_t)pEF, (uint16_t)localRow);
            }
        }
#endif
    }

    ROBUFFER(uint64_t) nodePairs = CAST_ROBUFFER(nodes, uint64_t);
    ROBUFFER(uint64_t) leafPairs = CAST_ROBUFFER(leafPreds, uint64_t);
    float p0 = 0.0f, p1 = 0.0f;
    if (active) {
        uint32_t endTree = forestTreeStart[forest + 1u];
        for (uint32_t t = forestTreeStart[forest] + lane;  t < endTree;  t += lanesPerRow) {
            int32_t at = treeRoots[t];
            for (uint32_t d = 0u;  d < maxDepth && at >= 0;  ++d) {
                uint32_t uat = (uint32_t)at;
                uint64_t hdr  = nodePairs[uat * 2u];
                uint64_t kids = (nodePairs + 1u)[uat * 2u];
                uint32_t w0 = (uint32_t)hdr;
                uint32_t splitBucket = (uint32_t)(hdr >> 32u);
                uint32_t childTrue  = (uint32_t)kids;
                uint32_t childFalse = (uint32_t)(kids >> 32u);
                uint32_t feature = w0 & 0xffffu;
                uint32_t ordinal = w0 >> 24u;
                uint32_t bucket = useReg8
                    ? predictPick8(feature, p01, p23, p45, p67)
                    : useReg16
                        ? predictPick16Pairs(feature, p01, p23, p45, p67, p89, pAB, pCD, pEF)
                        : (uint32_t)extract16BitRange32(bucketData + feature * columnStride, (uint16_t)((w0 >> 16u) & 0xffu), row);
                bool isTrue = ((ordinal == 1u) & (bucket < splitBucket)) | ((ordinal == 0u) & (bucket == splitBucket));
                if (ordinal == 2u) {
                    isTrue = inCategorySet(subsets + splitBucket * CATEGORY_SET_WORDS, (uint16_t)bucket);
                }
                uint32_t tm = -(uint32_t)isTrue;
                at = (int32_t)((tm & childTrue) | (~tm & childFalse));
            }
            if (at >= 0) {
                p0 = p1 = NAN;
                break;
            }
            uint32_t leaf = (uint32_t)(-(at + 1));
            float w = treeWeights[t];
            uint64_t lp = leafPairs[leaf];
            p0 += w * reinterpretIntAsFloat((int32_t)(uint32_t)lp);
            p1 += w * reinterpretIntAsFloat((int32_t)(uint32_t)(lp >> 32u));
        }
    }
#if RF_HAS_WARP_SHUFFLE
    for (uint32_t step = lanesPerRow >> 1u;  step > 0u;  step >>= 1u) {
        uint16_t delta = (uint16_t)(step * rowsPerGroup);
        p0 += rfSimdShuffleDownF32(p0, delta);
        p1 += rfSimdShuffleDownF32(p1, delta);
    }
#endif
    if (active && lane == 0u) {
        predictionsOut[2u * outIdx] = p0;
        predictionsOut[2u * outIdx + 1u] = p1;
    }
#endif
}

// Uses coalesced row-major thread mapping (`localRow = threadId % rowsPerGroup`) and caches up to 16 feature
// buckets once per row in packed uint32_t pairs so tree walks avoid per-node bit-extraction memory loads.
SYNC_FUNCTION(v1,void,
predictForestImpl) (uint32_t numItems,     // rows times forests: item r is row r / numForests, forest r % numForests
                    uint32_t numForests,
                    uint32_t numFeatures,
                    uint32_t maxDepth,
                    uint32_t lanesPerRow,
                    uint32_t columnStride,
                    ROBUFFER(uint32_t) bucketData,
                    ROBUFFER(uint32_t) featureBits,
                    ROBUFFER(PredictNode) nodes,
                    ROBUFFER(uint32_t) subsets,  // [numSubsets * CATEGORY_SET_WORDS]
                    ROBUFFER(uint32_t) forestTreeStart,  // [numForests + 1]: forest f's trees are [f], [f + 1])
                    ROBUFFER(int32_t) treeRoots,
                    ROBUFFER(float) treeWeights,
                    ROBUFFER(float) leafPreds,
                    RWBUFFER(float) predictionsOut,
                    RWLOCAL(float) partials,  // [2 * threadsPerGroup]
                    uint32_t groupId,
                    uint16_t threadId,
                    uint16_t threadsPerGroup)
{
    uint32_t rowsPerGroup = threadsPerGroup / lanesPerRow;
    uint32_t localRow = threadId % rowsPerGroup;
    uint32_t lane = threadId / rowsPerGroup;
    uint32_t r = groupId * rowsPerGroup + localRow;
    // Forest-major grouping: adjacent warp lanes walk the SAME forest and SAME tree on consecutive rows,
    // eliminating inter-forest SIMT divergence while writing predictions in the caller's row-major layout.
    uint32_t numRows = numItems / numForests;
    uint32_t forest = r / numRows;
    uint32_t row = r - forest * numRows;
    uint32_t outIdx = row * numForests + forest;

    ROBUFFER(uint32_t) nodeWords = CAST_ROBUFFER(nodes, uint32_t);
    float p0 = 0.0f, p1 = 0.0f;
    if (r < numItems) {
        bool useReg8 = numFeatures <= 8u;
        bool useReg16 = numFeatures <= 16u;
        uint32_t p01 = 0u, p23 = 0u, p45 = 0u, p67 = 0u;
        uint32_t p89 = 0u, pAB = 0u, pCD = 0u, pEF = 0u;
        if (useReg16) {
            uint32_t r0 = ( 0u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  0u * columnStride, (uint16_t)featureBits[ 0u], row) : 0u;
            uint32_t r1 = ( 1u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  1u * columnStride, (uint16_t)featureBits[ 1u], row) : 0u;
            uint32_t r2 = ( 2u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  2u * columnStride, (uint16_t)featureBits[ 2u], row) : 0u;
            uint32_t r3 = ( 3u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  3u * columnStride, (uint16_t)featureBits[ 3u], row) : 0u;
            uint32_t r4 = ( 4u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  4u * columnStride, (uint16_t)featureBits[ 4u], row) : 0u;
            uint32_t r5 = ( 5u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  5u * columnStride, (uint16_t)featureBits[ 5u], row) : 0u;
            uint32_t r6 = ( 6u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  6u * columnStride, (uint16_t)featureBits[ 6u], row) : 0u;
            uint32_t r7 = ( 7u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  7u * columnStride, (uint16_t)featureBits[ 7u], row) : 0u;
            p01 = r0 | (r1 << 16u);
            p23 = r2 | (r3 << 16u);
            p45 = r4 | (r5 << 16u);
            p67 = r6 | (r7 << 16u);
            if (!useReg8) {
                uint32_t r8  = ( 8u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  8u * columnStride, (uint16_t)featureBits[ 8u], row) : 0u;
                uint32_t r9  = ( 9u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData +  9u * columnStride, (uint16_t)featureBits[ 9u], row) : 0u;
                uint32_t r10 = (10u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData + 10u * columnStride, (uint16_t)featureBits[10u], row) : 0u;
                uint32_t r11 = (11u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData + 11u * columnStride, (uint16_t)featureBits[11u], row) : 0u;
                uint32_t r12 = (12u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData + 12u * columnStride, (uint16_t)featureBits[12u], row) : 0u;
                uint32_t r13 = (13u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData + 13u * columnStride, (uint16_t)featureBits[13u], row) : 0u;
                uint32_t r14 = (14u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData + 14u * columnStride, (uint16_t)featureBits[14u], row) : 0u;
                uint32_t r15 = (15u < numFeatures) ? (uint32_t)extract16BitRange32(bucketData + 15u * columnStride, (uint16_t)featureBits[15u], row) : 0u;
                p89 = r8  | (r9  << 16u);
                pAB = r10 | (r11 << 16u);
                pCD = r12 | (r13 << 16u);
                pEF = r14 | (r15 << 16u);
            }
        }

        uint32_t endTree = forestTreeStart[forest + 1u];
        for (uint32_t t = forestTreeStart[forest] + lane;  t < endTree;  t += lanesPerRow) {
            int32_t at = treeRoots[t];
            for (uint32_t d = 0u;  d < maxDepth && at >= 0;  ++d) {
                uint32_t base = ((uint32_t)at) << 2u;
                uint32_t w0 = nodeWords[base];
                uint32_t splitBucket = nodeWords[base + 1u];
                uint32_t feature = w0 & 0xffffu;
                uint32_t ordinal = w0 >> 24u;
                uint32_t bucket = useReg8
                    ? predictPick8(feature, p01, p23, p45, p67)
                    : useReg16
                        ? predictPick16Pairs(feature, p01, p23, p45, p67, p89, pAB, pCD, pEF)
                        : (uint32_t)extract16BitRange32(bucketData + feature * columnStride, (uint16_t)((w0 >> 16u) & 0xffu), row);
                bool isTrue = ((ordinal == 1u) & (bucket < splitBucket)) | ((ordinal == 0u) & (bucket == splitBucket));
                if (ordinal == 2u) {
                    isTrue = inCategorySet(subsets + splitBucket * CATEGORY_SET_WORDS, (uint16_t)bucket);
                }
                at = (int32_t)nodeWords[base + (3u - (uint32_t)isTrue)];
            }
            if (at >= 0) {
                p0 = p1 = NAN;
                break;
            }
            uint32_t leaf = (uint32_t)(-(at + 1));
            float w = treeWeights[t];
            p0 += w * leafPreds[2u * leaf];
            p1 += w * leafPreds[2u * leaf + 1u];
        }
    }

    if (lanesPerRow != 1) {
        partials[2 * threadId] = p0;
        partials[2 * threadId + 1] = p1;
    }

    ukl_threadgroup_barrier();

    if (lanesPerRow == 1) {
        if (r < numItems) {
            predictionsOut[2 * outIdx] = p0;
            predictionsOut[2 * outIdx + 1] = p1;
        }
    } else if (r < numItems && lane == 0) {
        float s0 = 0.0f, s1 = 0.0f;
        for (uint32_t l = 0;  l < lanesPerRow;  ++l) {
            uint32_t idx = l * rowsPerGroup + localRow;
            s0 += partials[2 * idx];
            s1 += partials[2 * idx + 1];
        }
        predictionsOut[2 * outIdx] = s0;
        predictionsOut[2 * outIdx + 1] = s1;
    }
}


// The feature space's columns built on the device (rerail's addition): each row's bucket, then the rows' buckets
// bit-packed as WritableBucketList writes them (least significant bits first, entryBits each).

// A row's key that stands for a null (no number orders below it).
#define NULL_ORDER_KEY ((int64_t)0x8000000000000000UL)

// A number's key (order_key) from its bits: -0 as +0, a negative's bits flipped below the positives; a NaN is a
// null (NULL_ORDER_KEY).
UKL_FUNCTION(v1,int64_t,
numberOrderKey) (uint64_t bits)
{
    if ((bits & 0x7fffffffffffffffUL) > 0x7ff0000000000000UL)
        return NULL_ORDER_KEY;
    if (bits == 0x8000000000000000UL)
        bits = 0;
    int64_t b = (int64_t)bits;
    return b < 0 ? (b ^ (int64_t)0x7fffffffffffffffL) : b;
}

// A non-null key's numeric bucket: the numeric buckets' offset plus the split points below it (the keys order as
// the values do, so the comparison is exact). A bounded binary search.
UKL_FUNCTION(v1,uint32_t,
numericBucketOf) (int64_t k,
                  ROBUFFER(int64_t) splitKeys,
                  uint32_t numSplits,
                  uint32_t numericOffset)
{
    uint32_t lo = 0, hi = numSplits;
    for (uint32_t step = 0;  step < 32 && lo < hi;  ++step) {
        uint32_t mid = (lo + hi) / 2;
        if (splitKeys[mid] < k)
            lo = mid + 1;
        else
            hi = mid;
    }
    return numericOffset + lo;
}

// [row]: a numeric column's bucket: 0 for a null, else numericBucketOf.
UKL_FUNCTION(v1,void,
numericBucketsImpl) (uint32_t numRows,
                     ROBUFFER(int64_t) keys,
                     ROBUFFER(int64_t) splitKeys,
                     uint32_t numSplits,
                     uint32_t numericOffset,
                     RWBUFFER(uint32_t) bucketsOut,
                     uint32_t r)
{
    if (r >= numRows)
        return;
    int64_t k = keys[r];
    bucketsOut[r] = k == NULL_ORDER_KEY ? 0 : numericBucketOf(k, splitKeys, numSplits, numericOffset);
}

// [row]: marks the codes a categorical column holds (code numCodes for a null).
UKL_FUNCTION(v1,void,
markCodesImpl) (uint32_t numRows,
                uint32_t numCodes,
                ROBUFFER(uint32_t) codes,
                RWBUFFER(uint32_t) presentOut,
                uint32_t r)
{
    if (r >= numRows)
        return;
    uint32_t c = codes[r];
    presentOut[c < numCodes ? c : numCodes] = 1;
}

// [row]: a categorical column's bucket, its code's (code numCodes for a null).
UKL_FUNCTION(v1,void,
categoricalBucketsImpl) (uint32_t numRows,
                         uint32_t numCodes,
                         ROBUFFER(uint32_t) codes,
                         ROBUFFER(uint32_t) codeBuckets,
                         RWBUFFER(uint32_t) bucketsOut,
                         uint32_t r)
{
    if (r >= numRows)
        return;
    uint32_t c = codes[r];
    bucketsOut[r] = codeBuckets[c < numCodes ? c : numCodes];
}

// Prediction rows bucketized on the device (rowBuckets; RowBuckets::from_values on the host): each column described
// in ROW_BUCKET_WORDS words, its values among the numbers (f64 bits) or the codes.
#define ROW_BUCKET_WORDS 8
#define RB_KIND 0     // 0: numbers; 1: codes
#define RB_BITS 1     // the column's entry bits (its buckets and the unseen one)
#define RB_VALUES 2   // the column's first value in numbers or codes
#define RB_COUNT 3    // numbers: the split keys; codes: the codes (codeTables has one more, for a null or a code past them)
#define RB_TABLE 4    // numbers: the first split key; codes: the code table's first entry
#define RB_OFFSET 5   // numbers: the numeric buckets' offset (the unseen bucket when the column has none)
#define RB_NULL 6     // numbers: a null's bucket (0 when the column had nulls, else the unseen bucket)
#define RB_WORDS 7    // the column's packed words (the rest of its stride is zero)

// Row r's bucket in the column described at `col`.
UKL_FUNCTION(v1,uint32_t,
rowBucketOf) (ROBUFFER(uint32_t) col,
              ROBUFFER(uint64_t) numbers,
              ROBUFFER(uint32_t) codes,
              ROBUFFER(int64_t) splitKeys,
              ROBUFFER(uint32_t) codeTables,
              uint32_t r)
{
    uint32_t kind = col[RB_KIND];
    if (kind == 2) {
        // Direct pre-resolved bucket (zero table lookup).
        uint32_t b = codes[col[RB_VALUES] + r];
        return b < col[RB_COUNT] ? b : col[RB_NULL];
    }
    if (kind == 1) {
        uint32_t c = codes[col[RB_VALUES] + r];
        return codeTables[col[RB_TABLE] + (c < col[RB_COUNT] ? c : col[RB_COUNT])];
    }
    int64_t k = numberOrderKey(numbers[col[RB_VALUES] + r]);
    return k == NULL_ORDER_KEY ? col[RB_NULL] : numericBucketOf(k, splitKeys + col[RB_TABLE], col[RB_COUNT], col[RB_OFFSET]);
}

// Fused bucketize + forest prediction for numFeatures <= 16: computes each row's feature buckets directly into
// packed uint32_t pairs and walks all trees in one launch — zero rowBucketsKernel, zero bucketData buffer.
// Zero-barrier, zero-RWLOCAL kernel supporting lanesPerRow == 1 (direct walk) and lanesPerRow > 1 (single-warp
// bucket broadcast + warp-shuffle reduction).
UKL_FUNCTION(v1,void,
predictValuesForest1LaneImpl) (uint32_t numItems,
                               uint32_t numForests,
                               uint32_t numFeatures,
                               uint32_t maxDepth,
                               uint32_t lanesPerRow,
                               ROBUFFER(uint32_t) columns,
                               ROBUFFER(uint64_t) numbers,
                               ROBUFFER(uint32_t) codes,
                               ROBUFFER(int64_t) splitKeys,
                               ROBUFFER(uint32_t) codeTables,
                               ROBUFFER(PredictNode) nodes,
                               ROBUFFER(uint32_t) subsets,
                               ROBUFFER(uint32_t) forestTreeStart,
                               ROBUFFER(int32_t) treeRoots,
                               ROBUFFER(float) treeWeights,
                               ROBUFFER(float) leafPreds,
                               RWBUFFER(float) predictionsOut,
                               uint32_t groupId,
                               uint16_t threadId,
                               uint16_t threadsPerGroup)
{
#if defined(UKL_VEC)
    (void)lanesPerRow;
    uint32_t r = groupId * (uint32_t)threadsPerGroup + (uint32_t)threadId;
    uint32_t activeRows = columns[RB_WORDS];
    uint32_t numRows = numItems / numForests;
    uint32_t forest = r / numRows;
    uint32_t row = r - forest * numRows;
    if (r >= numItems || row >= activeRows)
        return;
    uint32_t outIdx = row * numForests + forest;

    bool useReg8 = numFeatures <= 8u;
    uint32_t r0 = ( 0u < numFeatures) ? rowBucketOf(columns +  0u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
    uint32_t r1 = ( 1u < numFeatures) ? rowBucketOf(columns +  1u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
    uint32_t r2 = ( 2u < numFeatures) ? rowBucketOf(columns +  2u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
    uint32_t r3 = ( 3u < numFeatures) ? rowBucketOf(columns +  3u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
    uint32_t r4 = ( 4u < numFeatures) ? rowBucketOf(columns +  4u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
    uint32_t r5 = ( 5u < numFeatures) ? rowBucketOf(columns +  5u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
    uint32_t r6 = ( 6u < numFeatures) ? rowBucketOf(columns +  6u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
    uint32_t r7 = ( 7u < numFeatures) ? rowBucketOf(columns +  7u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
    bool useByte8 = useReg8 && ((r0 | r1 | r2 | r3 | r4 | r5 | r6 | r7) < 256u);
    uint32_t lo4 = 0u, hi4 = 0u;
    uint32_t p01 = 0u, p23 = 0u, p45 = 0u, p67 = 0u;
    uint32_t p89 = 0u, pAB = 0u, pCD = 0u, pEF = 0u;
    if (useByte8) {
        lo4 = r0 | (r1 << 8u) | (r2 << 16u) | (r3 << 24u);
        hi4 = r4 | (r5 << 8u) | (r6 << 16u) | (r7 << 24u);
    } else {
        p01 = r0 | (r1 << 16u);
        p23 = r2 | (r3 << 16u);
        p45 = r4 | (r5 << 16u);
        p67 = r6 | (r7 << 16u);
        if (!useReg8) {
            uint32_t r8  = ( 8u < numFeatures) ? rowBucketOf(columns +  8u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            uint32_t r9  = ( 9u < numFeatures) ? rowBucketOf(columns +  9u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            uint32_t r10 = (10u < numFeatures) ? rowBucketOf(columns + 10u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            uint32_t r11 = (11u < numFeatures) ? rowBucketOf(columns + 11u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            uint32_t r12 = (12u < numFeatures) ? rowBucketOf(columns + 12u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            uint32_t r13 = (13u < numFeatures) ? rowBucketOf(columns + 13u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            uint32_t r14 = (14u < numFeatures) ? rowBucketOf(columns + 14u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            uint32_t r15 = (15u < numFeatures) ? rowBucketOf(columns + 15u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            p89 = r8  | (r9  << 16u);
            pAB = r10 | (r11 << 16u);
            pCD = r12 | (r13 << 16u);
            pEF = r14 | (r15 << 16u);
        }
    }

    ROBUFFER(uint64_t) nodePairs = CAST_ROBUFFER(nodes, uint64_t);
    ROBUFFER(uint64_t) leafPairs = CAST_ROBUFFER(leafPreds, uint64_t);
    float p0 = 0.0f, p1 = 0.0f;
    uint32_t startTree = forestTreeStart[forest];
    uint32_t endTree = forestTreeStart[forest + 1u];
    if (useByte8) {
        // Walk 4 trees in lockstep so the CPU issues 4 independent node loads per depth step
        // (4x L1/L2 memory-level parallelism), accumulating leaves in exact tree order.
        uint32_t t = startTree;
        bool bad = false;
        for (;  t + 4u <= endTree;  t += 4u) {
            int32_t at0 = treeRoots[t];
            int32_t at1 = treeRoots[t + 1u];
            int32_t at2 = treeRoots[t + 2u];
            int32_t at3 = treeRoots[t + 3u];
            uint32_t d = 0u;
            for (;  d < maxDepth && at0 >= 0 && at1 >= 0 && at2 >= 0 && at3 >= 0;  ++d) {
                at0 = predictStepByte8(at0, lo4, hi4, nodePairs, subsets);
                at1 = predictStepByte8(at1, lo4, hi4, nodePairs, subsets);
                at2 = predictStepByte8(at2, lo4, hi4, nodePairs, subsets);
                at3 = predictStepByte8(at3, lo4, hi4, nodePairs, subsets);
            }
            for (uint32_t d0 = d;  d0 < maxDepth && at0 >= 0;  ++d0) at0 = predictStepByte8(at0, lo4, hi4, nodePairs, subsets);
            for (uint32_t d1 = d;  d1 < maxDepth && at1 >= 0;  ++d1) at1 = predictStepByte8(at1, lo4, hi4, nodePairs, subsets);
            for (uint32_t d2 = d;  d2 < maxDepth && at2 >= 0;  ++d2) at2 = predictStepByte8(at2, lo4, hi4, nodePairs, subsets);
            for (uint32_t d3 = d;  d3 < maxDepth && at3 >= 0;  ++d3) at3 = predictStepByte8(at3, lo4, hi4, nodePairs, subsets);
            if (at0 >= 0 || at1 >= 0 || at2 >= 0 || at3 >= 0) {
                p0 = p1 = NAN;
                bad = true;
                break;
            }
            float w0 = treeWeights[t];
            float w1 = treeWeights[t + 1u];
            float w2 = treeWeights[t + 2u];
            float w3 = treeWeights[t + 3u];
            uint64_t lp0 = leafPairs[(uint32_t)(-(at0 + 1))];
            uint64_t lp1 = leafPairs[(uint32_t)(-(at1 + 1))];
            uint64_t lp2 = leafPairs[(uint32_t)(-(at2 + 1))];
            uint64_t lp3 = leafPairs[(uint32_t)(-(at3 + 1))];
            p0 += w0 * reinterpretIntAsFloat((int32_t)(uint32_t)lp0);
            p1 += w0 * reinterpretIntAsFloat((int32_t)(uint32_t)(lp0 >> 32u));
            p0 += w1 * reinterpretIntAsFloat((int32_t)(uint32_t)lp1);
            p1 += w1 * reinterpretIntAsFloat((int32_t)(uint32_t)(lp1 >> 32u));
            p0 += w2 * reinterpretIntAsFloat((int32_t)(uint32_t)lp2);
            p1 += w2 * reinterpretIntAsFloat((int32_t)(uint32_t)(lp2 >> 32u));
            p0 += w3 * reinterpretIntAsFloat((int32_t)(uint32_t)lp3);
            p1 += w3 * reinterpretIntAsFloat((int32_t)(uint32_t)(lp3 >> 32u));
        }
        if (!bad) {
            for (;  t < endTree;  ++t) {
                int32_t at = treeRoots[t];
                for (uint32_t d = 0u;  d < maxDepth && at >= 0;  ++d) {
                    at = predictStepByte8(at, lo4, hi4, nodePairs, subsets);
                }
                if (at >= 0) {
                    p0 = p1 = NAN;
                    break;
                }
                uint32_t leaf = (uint32_t)(-(at + 1));
                float w = treeWeights[t];
                uint64_t lp = leafPairs[leaf];
                p0 += w * reinterpretIntAsFloat((int32_t)(uint32_t)lp);
                p1 += w * reinterpretIntAsFloat((int32_t)(uint32_t)(lp >> 32u));
            }
        }
    } else {
        for (uint32_t t = startTree;  t < endTree;  ++t) {
            int32_t at = treeRoots[t];
            for (uint32_t d = 0u;  d < maxDepth;  ++d) {
                if (at < 0)
                    break;
                uint32_t uat = (uint32_t)at;
                uint64_t hdr  = nodePairs[uat * 2u];
                uint64_t kids = (nodePairs + 1u)[uat * 2u];
                uint32_t w0 = (uint32_t)hdr;
                uint32_t splitBucket = (uint32_t)(hdr >> 32u);
                uint32_t feature = w0 & 0xffffu;
                uint32_t ordinal = w0 >> 24u;
                uint32_t bucket = useReg8
                    ? predictPick8(feature, p01, p23, p45, p67)
                    : predictPick16Pairs(feature, p01, p23, p45, p67, p89, pAB, pCD, pEF);
                bool isTrue;
                if (ordinal == 1u) {
                    isTrue = bucket < splitBucket;
                } else if (ordinal == 0u) {
                    isTrue = bucket == splitBucket;
                } else {
                    isTrue = inCategorySet(subsets + splitBucket * CATEGORY_SET_WORDS, (uint16_t)bucket);
                }
                at = (int32_t)(isTrue ? (uint32_t)kids : (uint32_t)(kids >> 32u));
            }
            if (at >= 0) {
                p0 = p1 = NAN;
                break;
            }
            uint32_t leaf = (uint32_t)(-(at + 1));
            float w = treeWeights[t];
            uint64_t lp = leafPairs[leaf];
            p0 += w * reinterpretIntAsFloat((int32_t)(uint32_t)lp);
            p1 += w * reinterpretIntAsFloat((int32_t)(uint32_t)(lp >> 32u));
        }
    }
    predictionsOut[2u * outIdx] = p0;
    predictionsOut[2u * outIdx + 1u] = p1;
#else
    uint32_t rowsPerGroup = threadsPerGroup / lanesPerRow;
    uint32_t localRow = threadId % rowsPerGroup;
    uint32_t lane = threadId / rowsPerGroup;
    uint32_t r = groupId * rowsPerGroup + localRow;
    uint32_t activeRows = columns[RB_WORDS];
    uint32_t numRows = numItems / numForests;
    uint32_t forest = r / numRows;
    uint32_t row = r - forest * numRows;
    bool active = r < numItems && row < activeRows;
    if (lanesPerRow == 1u && !active)
        return;
    uint32_t outIdx = row * numForests + forest;

    bool useReg8 = numFeatures <= 8u;
    uint32_t p01 = 0u, p23 = 0u, p45 = 0u, p67 = 0u;
    uint32_t p89 = 0u, pAB = 0u, pCD = 0u, pEF = 0u;
    if (active && lane == 0u) {
        uint32_t r0 = ( 0u < numFeatures) ? rowBucketOf(columns +  0u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
        uint32_t r1 = ( 1u < numFeatures) ? rowBucketOf(columns +  1u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
        uint32_t r2 = ( 2u < numFeatures) ? rowBucketOf(columns +  2u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
        uint32_t r3 = ( 3u < numFeatures) ? rowBucketOf(columns +  3u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
        uint32_t r4 = ( 4u < numFeatures) ? rowBucketOf(columns +  4u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
        uint32_t r5 = ( 5u < numFeatures) ? rowBucketOf(columns +  5u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
        uint32_t r6 = ( 6u < numFeatures) ? rowBucketOf(columns +  6u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
        uint32_t r7 = ( 7u < numFeatures) ? rowBucketOf(columns +  7u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
        p01 = r0 | (r1 << 16u);
        p23 = r2 | (r3 << 16u);
        p45 = r4 | (r5 << 16u);
        p67 = r6 | (r7 << 16u);
        if (!useReg8) {
            uint32_t r8  = ( 8u < numFeatures) ? rowBucketOf(columns +  8u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            uint32_t r9  = ( 9u < numFeatures) ? rowBucketOf(columns +  9u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            uint32_t r10 = (10u < numFeatures) ? rowBucketOf(columns + 10u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            uint32_t r11 = (11u < numFeatures) ? rowBucketOf(columns + 11u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            uint32_t r12 = (12u < numFeatures) ? rowBucketOf(columns + 12u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            uint32_t r13 = (13u < numFeatures) ? rowBucketOf(columns + 13u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            uint32_t r14 = (14u < numFeatures) ? rowBucketOf(columns + 14u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            uint32_t r15 = (15u < numFeatures) ? rowBucketOf(columns + 15u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            p89 = r8  | (r9  << 16u);
            pAB = r10 | (r11 << 16u);
            pCD = r12 | (r13 << 16u);
            pEF = r14 | (r15 << 16u);
        }
    }
#if RF_HAS_WARP_SHUFFLE
    if (lanesPerRow > 1u) {
        p01 = (uint32_t)rfSimdShuffleI32((int32_t)p01, (uint16_t)localRow);
        p23 = (uint32_t)rfSimdShuffleI32((int32_t)p23, (uint16_t)localRow);
        p45 = (uint32_t)rfSimdShuffleI32((int32_t)p45, (uint16_t)localRow);
        p67 = (uint32_t)rfSimdShuffleI32((int32_t)p67, (uint16_t)localRow);
        if (!useReg8) {
            p89 = (uint32_t)rfSimdShuffleI32((int32_t)p89, (uint16_t)localRow);
            pAB = (uint32_t)rfSimdShuffleI32((int32_t)pAB, (uint16_t)localRow);
            pCD = (uint32_t)rfSimdShuffleI32((int32_t)pCD, (uint16_t)localRow);
            pEF = (uint32_t)rfSimdShuffleI32((int32_t)pEF, (uint16_t)localRow);
        }
    }
#endif

    ROBUFFER(uint64_t) nodePairs = CAST_ROBUFFER(nodes, uint64_t);
    ROBUFFER(uint64_t) leafPairs = CAST_ROBUFFER(leafPreds, uint64_t);
    float p0 = 0.0f, p1 = 0.0f;
    if (active) {
        uint32_t endTree = forestTreeStart[forest + 1u];
        for (uint32_t t = forestTreeStart[forest] + lane;  t < endTree;  t += lanesPerRow) {
            int32_t at = treeRoots[t];
            for (uint32_t d = 0u;  d < maxDepth && at >= 0;  ++d) {
                uint32_t uat = (uint32_t)at;
                uint64_t hdr  = nodePairs[uat * 2u];
                uint64_t kids = (nodePairs + 1u)[uat * 2u];
                uint32_t w0 = (uint32_t)hdr;
                uint32_t splitBucket = (uint32_t)(hdr >> 32u);
                uint32_t childTrue  = (uint32_t)kids;
                uint32_t childFalse = (uint32_t)(kids >> 32u);
                uint32_t feature = w0 & 0xffffu;
                uint32_t ordinal = w0 >> 24u;
                uint32_t bucket = useReg8
                    ? predictPick8(feature, p01, p23, p45, p67)
                    : predictPick16Pairs(feature, p01, p23, p45, p67, p89, pAB, pCD, pEF);
                bool isTrue = ((ordinal == 1u) & (bucket < splitBucket)) | ((ordinal == 0u) & (bucket == splitBucket));
                if (ordinal == 2u) {
                    isTrue = inCategorySet(subsets + splitBucket * CATEGORY_SET_WORDS, (uint16_t)bucket);
                }
                uint32_t tm = -(uint32_t)isTrue;
                at = (int32_t)((tm & childTrue) | (~tm & childFalse));
            }
            if (at >= 0) {
                p0 = p1 = NAN;
                break;
            }
            uint32_t leaf = (uint32_t)(-(at + 1));
            float w = treeWeights[t];
            uint64_t lp = leafPairs[leaf];
            p0 += w * reinterpretIntAsFloat((int32_t)(uint32_t)lp);
            p1 += w * reinterpretIntAsFloat((int32_t)(uint32_t)(lp >> 32u));
        }
    }
#if RF_HAS_WARP_SHUFFLE
    for (uint32_t step = lanesPerRow >> 1u;  step > 0u;  step >>= 1u) {
        uint16_t delta = (uint16_t)(step * rowsPerGroup);
        p0 += rfSimdShuffleDownF32(p0, delta);
        p1 += rfSimdShuffleDownF32(p1, delta);
    }
#endif
    if (active && lane == 0u) {
        predictionsOut[2u * outIdx] = p0;
        predictionsOut[2u * outIdx + 1u] = p1;
    }
#endif
}

SYNC_FUNCTION(v1,void,
predictValuesForestImpl) (uint32_t numItems,
                          uint32_t numForests,
                          uint32_t numFeatures,
                          uint32_t maxDepth,
                          uint32_t lanesPerRow,
                          ROBUFFER(uint32_t) columns,
                          ROBUFFER(uint64_t) numbers,
                          ROBUFFER(uint32_t) codes,
                          ROBUFFER(int64_t) splitKeys,
                          ROBUFFER(uint32_t) codeTables,
                          ROBUFFER(PredictNode) nodes,
                          ROBUFFER(uint32_t) subsets,
                          ROBUFFER(uint32_t) forestTreeStart,
                          ROBUFFER(int32_t) treeRoots,
                          ROBUFFER(float) treeWeights,
                          ROBUFFER(float) leafPreds,
                          RWBUFFER(float) predictionsOut,
                          RWLOCAL(float) partials,
                          uint32_t groupId,
                          uint16_t threadId,
                          uint16_t threadsPerGroup)
{
    uint32_t rowsPerGroup = threadsPerGroup / lanesPerRow;
    uint32_t localRow = threadId % rowsPerGroup;
    uint32_t lane = threadId / rowsPerGroup;
    uint32_t r = groupId * rowsPerGroup + localRow;
    // Forest-major grouping: adjacent warp lanes walk the SAME forest and SAME tree on consecutive rows.
    uint32_t numRows = numItems / numForests;
    uint32_t forest = r / numRows;
    uint32_t row = r - forest * numRows;
    uint32_t outIdx = row * numForests + forest;
    uint32_t activeRows = columns[RB_WORDS];
    bool active = r < numItems && row < activeRows;

    ROBUFFER(uint32_t) nodeWords = CAST_ROBUFFER(nodes, uint32_t);
    float p0 = 0.0f, p1 = 0.0f;
    if (active) {
        bool useReg8 = numFeatures <= 8u;
        uint32_t r0 = ( 0u < numFeatures) ? rowBucketOf(columns +  0u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
        uint32_t r1 = ( 1u < numFeatures) ? rowBucketOf(columns +  1u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
        uint32_t r2 = ( 2u < numFeatures) ? rowBucketOf(columns +  2u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
        uint32_t r3 = ( 3u < numFeatures) ? rowBucketOf(columns +  3u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
        uint32_t r4 = ( 4u < numFeatures) ? rowBucketOf(columns +  4u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
        uint32_t r5 = ( 5u < numFeatures) ? rowBucketOf(columns +  5u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
        uint32_t r6 = ( 6u < numFeatures) ? rowBucketOf(columns +  6u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
        uint32_t r7 = ( 7u < numFeatures) ? rowBucketOf(columns +  7u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
        uint32_t p01 = r0 | (r1 << 16u);
        uint32_t p23 = r2 | (r3 << 16u);
        uint32_t p45 = r4 | (r5 << 16u);
        uint32_t p67 = r6 | (r7 << 16u);
        uint32_t p89 = 0u, pAB = 0u, pCD = 0u, pEF = 0u;
        if (!useReg8) {
            uint32_t r8  = ( 8u < numFeatures) ? rowBucketOf(columns +  8u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            uint32_t r9  = ( 9u < numFeatures) ? rowBucketOf(columns +  9u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            uint32_t r10 = (10u < numFeatures) ? rowBucketOf(columns + 10u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            uint32_t r11 = (11u < numFeatures) ? rowBucketOf(columns + 11u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            uint32_t r12 = (12u < numFeatures) ? rowBucketOf(columns + 12u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            uint32_t r13 = (13u < numFeatures) ? rowBucketOf(columns + 13u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            uint32_t r14 = (14u < numFeatures) ? rowBucketOf(columns + 14u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            uint32_t r15 = (15u < numFeatures) ? rowBucketOf(columns + 15u * ROW_BUCKET_WORDS, numbers, codes, splitKeys, codeTables, row) : 0u;
            p89 = r8  | (r9  << 16u);
            pAB = r10 | (r11 << 16u);
            pCD = r12 | (r13 << 16u);
            pEF = r14 | (r15 << 16u);
        }

        uint32_t endTree = forestTreeStart[forest + 1u];
        for (uint32_t t = forestTreeStart[forest] + lane;  t < endTree;  t += lanesPerRow) {
            int32_t at = treeRoots[t];
            for (uint32_t d = 0u;  d < maxDepth && at >= 0;  ++d) {
                uint32_t base = ((uint32_t)at) << 2u;
                uint32_t w0 = nodeWords[base];
                uint32_t splitBucket = nodeWords[base + 1u];
                uint32_t feature = w0 & 0xffffu;
                uint32_t ordinal = w0 >> 24u;
                uint32_t bucket = useReg8
                    ? predictPick8(feature, p01, p23, p45, p67)
                    : predictPick16Pairs(feature, p01, p23, p45, p67, p89, pAB, pCD, pEF);
                bool isTrue = ((ordinal == 1u) & (bucket < splitBucket)) | ((ordinal == 0u) & (bucket == splitBucket));
                if (ordinal == 2u) {
                    isTrue = inCategorySet(subsets + splitBucket * CATEGORY_SET_WORDS, (uint16_t)bucket);
                }
                at = (int32_t)nodeWords[base + (3u - (uint32_t)isTrue)];
            }
            if (at >= 0) {
                p0 = p1 = NAN;
                break;
            }
            uint32_t leaf = (uint32_t)(-(at + 1));
            float w = treeWeights[t];
            p0 += w * leafPreds[2u * leaf];
            p1 += w * leafPreds[2u * leaf + 1u];
        }
    }

    if (lanesPerRow != 1) {
        partials[2 * threadId] = p0;
        partials[2 * threadId + 1] = p1;
    }
    ukl_threadgroup_barrier();

    if (lanesPerRow == 1) {
        if (active) {
            predictionsOut[2 * outIdx] = p0;
            predictionsOut[2 * outIdx + 1] = p1;
        }
    } else if (active && lane == 0) {
        float s0 = 0.0f, s1 = 0.0f;
        for (uint32_t l = 0;  l < lanesPerRow;  ++l) {
            uint32_t idx = l * rowsPerGroup + localRow;
            s0 += partials[2 * idx];
            s1 += partials[2 * idx + 1];
        }
        predictionsOut[2 * outIdx] = s0;
        predictionsOut[2 * outIdx + 1] = s1;
    }
}

// [column * columnStride + word]: one word of the packed bucket columns predictForest reads (packBucketsImpl's
// packing, each entry's bucket found as it is packed): the rows' buckets, zero past the column's words.
UKL_FUNCTION(v1,void,
rowBucketsImpl) (uint32_t numRows,
                 uint32_t numColumns,
                 uint32_t columnStride,
                 ROBUFFER(uint32_t) columns,
                 ROBUFFER(uint64_t) numbers,
                 ROBUFFER(uint32_t) codes,
                 ROBUFFER(int64_t) splitKeys,
                 ROBUFFER(uint32_t) codeTables,
                 RWBUFFER(uint32_t) bucketDataOut,
                 uint32_t i)
{
    if (i >= numColumns * columnStride)
        return;
    uint32_t w = i % columnStride;
    ROBUFFER(uint32_t) col = columns + (i / columnStride) * ROW_BUCKET_WORDS;
    uint32_t entryBits = col[RB_BITS];
    uint32_t word = 0;
    if (w < col[RB_WORDS]) {
        uint32_t firstBit = 32 * w;
        uint32_t first = firstBit / entryBits;
        for (uint32_t j = 0;  j < 34;  ++j) {
            uint32_t e = first + j;
            if (e >= numRows || e * entryBits >= firstBit + 32)
                break;
            int32_t shift = (int32_t)(e * entryBits) - (int32_t)firstBit;
            uint32_t b = rowBucketOf(col, numbers, codes, splitKeys, codeTables, e);
            word |= shift >= 0 ? b << shift : b >> (-shift);
        }
    }
    bucketDataOut[i] = word;
}

// [word]: one 32-bit word of the packed buckets: the entries whose bits fall in it (at most 32 / entryBits + 2, a
// bounded loop), zero past the last entry.
UKL_FUNCTION(v1,void,
packBucketsImpl) (uint32_t numRows,
                  uint32_t entryBits,
                  uint32_t numWords,
                  ROBUFFER(uint32_t) buckets,
                  RWBUFFER(uint32_t) wordsOut,
                  uint32_t w)
{
    if (w >= numWords)
        return;
    uint32_t firstBit = 32 * w;
    uint32_t first = firstBit / entryBits;
    uint32_t word = 0;
    for (uint32_t i = 0;  i < 34;  ++i) {
        uint32_t e = first + i;
        if (e >= numRows || e * entryBits >= firstBit + 32)
            break;
        int32_t shift = (int32_t)(e * entryBits) - (int32_t)firstBit;
        uint32_t b = buckets[e];
        word |= shift >= 0 ? b << shift : b >> (-shift);
    }
    wordsOut[w] = word;
}

// A tree's row sample drawn on the device (bagRows; `bag_count` on the host, the same draw): an example is kept with
// probability keep24 / 2^24, then counted Poisson(1) times (as a draw of n from n with replacement counts it), from
// two hashes of its number and the bag's seed. Not a Mersenne Twister's sequence (upstream's): diversity between
// bags is all a bag needs.
UKL_FUNCTION(v1,uint32_t,bagHash)(uint32_t x)
{
    x ^= x >> 16;
    x *= 0x7feb352dU;
    x ^= x >> 15;
    x *= 0x846ca68bU;
    x ^= x >> 16;
    return x;
}

// P(Poisson(1) <= k) * 2^24, k = 0..7 (a count past 8 is left out: probability 1e-6).
static const __constant uint32_t POISSON1_24[8] = { 6171851u, 12343702u, 15429615u, 16458249u, 16715393u, 16766823u, 16775396u, 16776615u };

UKL_FUNCTION(v1,uint32_t,bagCount)(uint32_t seed, uint32_t e, uint32_t keep24, uint32_t sample)
{
    if (sample == 0)
        return 1;
    uint32_t h = bagHash(e * 0x9E3779B9U ^ bagHash(seed));
    if ((h >> 8) >= keep24)
        return 0;
    uint32_t u = bagHash(h ^ 0x68E31DA4U) >> 8;
    uint32_t count = 0;
    for (uint32_t k = 0;  k < 8;  ++k)
        count += u >= POISSON1_24[k];
    return count;
}

// [example]: example e's weights in the bag: its base weight (zero for an example with no row) times its count times
// `scale`, as row_weights gives them ([w (1 - t), w t]); zero when it is not in the bag.
UKL_FUNCTION(v1,void,
bagRowsImpl) (uint32_t numExamples,
              uint32_t seed,
              uint32_t keep24,
              uint32_t sample,
              float scale,
              ROBUFFER(float) baseRows,
              RWBUFFER(float) decodedRowsOut,
              uint32_t e)
{
    if (e >= numExamples)
        return;
    uint32_t count = bagCount(seed, e, keep24, sample);
    float w = baseRows[2 * e] * (float)count * scale;
    float t = baseRows[2 * e + 1];
    decodedRowsOut[2 * e] = count == 0 ? 0.0f : fma(-w, t, w);
    decodedRowsOut[2 * e + 1] = count == 0 ? 0.0f : w * t;
}

// [thread]: the root's weights (wAllOut[0], zeroed before) as the sum of the root's buckets in the first active
// feature, which every weighed row is in one of: for a tree whose bag the device drew, whose total the host does not
// know. The integer sums are those of the rows, in any order.
UKL_FUNCTION(v1,void,
rootWeightsImpl) (ROBUFFER(uint32_t) bucketNumbers,
                  ROBUFFER(uint32_t) activeFeatureList,
                  ROBUFFER(W) partitionBuckets,
                  RWBUFFER(W) wAllOut,
                  uint32_t i,
                  uint32_t n)
{
    uint32_t f = activeFeatureList[0];
    int32_t v0 = 0, v1 = 0, c = 0;
    for (uint32_t b = bucketNumbers[f] + i;  b < bucketNumbers[f + 1];  b += n) {
        v0 += partitionBuckets[b].vals[0];
        v1 += partitionBuckets[b].vals[1];
        c += partitionBuckets[b].count;
    }
    UKL_GLOBAL_PTR(WAtomic) w = UKL_GLOBAL_PTR_CAST(WAtomic)wAllOut;
    if (v0 != 0)
        atom_add(&w->vals[0], v0);
    if (v1 != 0)
        atom_add(&w->vals[1], v1);
    if (c != 0)
        atom_add(&w->count, c);
}

// --- Batched multi-tree + fused training kernels (for UglyCL outer forest loop) ---

typedef struct CompactPartitionSplit {
    float score;
    int16_t feature;
    int16_t value;
    W left;
    W right;
} CompactPartitionSplit;

typedef struct CompactIndexedSplit {
    float score;
    int16_t feature;
    int16_t value;
    W left;
    W right;
    uint32_t index;
    uint32_t subsetIdx; // 0xffffffff unless a CART subset split (index into packedSubsets[subsetIdx * 16])
} CompactIndexedSplit;

typedef struct LevelSplitRange {
    uint32_t offset;
    uint32_t count;
} LevelSplitRange;

typedef struct SplitChildren {
    int16_t leftSlot;
    int16_t rightSlot;
} SplitChildren;

typedef struct FlatTreeMeta {
    uint32_t nodeOffset;
    uint32_t nodeCount;
    uint32_t leafOffset;
    uint32_t leafCount;
    uint32_t subsetOffset;
    uint32_t subsetCount;
    int32_t  root;
    uint32_t depthFlags; // bit 31 = 1 when built on GPU; low 31 bits = max depth
} FlatTreeMeta;

typedef struct BatchState {
    uint32_t anyActive;      // 1 if any tree in the batch has status == 0 && numActivePartitions > 0
    uint32_t maxActive;      // max numActivePartitions across active trees in the batch
    uint32_t maxPrevActive;  // max prevNumActivePartitions across active trees in the batch
    uint32_t maxContinuing;  // max small-side continuing partitions across active trees in the batch
} BatchState;

typedef struct ForestCursors {
    uint32_t splitCursor;    // monotonic packed cursor into packedSplits
    uint32_t subsetCursor;   // monotonic packed cursor into packedSubsets
} ForestCursors;

UKL_FUNCTION(v1,void,rfAtomicMax)(UKL_GLOBAL_PTR(atomic_uint) p, uint32_t v)
{
#if defined(UKL_METAL)
    atomic_fetch_max_explicit(p, v, memory_order_relaxed);
#elif defined(UKL_CUDA)
    atomicMax(p, v);
#elif defined(UKL_VEC)
    __ukl_atomic_max(p, v);
#elif defined(UKL_OPENCL)
    atomic_max(p, v);
#else
    uint32_t cur = atom_load(p);
    while (v > cur) {
        if (__atomic_compare_exchange_n(p, &cur, v, false, __ATOMIC_RELAXED, __ATOMIC_RELAXED))
            break;
    }
#endif
}

UKL_FUNCTION(v1,void,rfAtomicAnd)(UKL_GLOBAL_PTR(atomic_uint) p, uint32_t v)
{
#if defined(UKL_METAL)
    atomic_fetch_and_explicit(p, v, memory_order_relaxed);
#elif defined(UKL_CUDA)
    atomicAnd(p, v);
#elif defined(UKL_VEC)
    __ukl_atomic_and(p, v);
#elif defined(UKL_OPENCL)
    atomic_and(p, v);
#else
    __atomic_fetch_and(p, v, __ATOMIC_RELAXED);
#endif
}

// Single-warp shuffle primitives moved above PredictNode so prediction kernels share them.

UKL_FUNCTION(v1,void,
bagRowsBatchImpl) (uint32_t numRows,
                   uint32_t numBags,
                   uint32_t bagsPerForest,
                   uint32_t seedBase,
                   uint32_t keep24,
                   uint32_t sample,
                   float scale,
                   ROBUFFER(float) baseRows,
                   RWBUFFER(float) decodedRows,
                   uint32_t e,
                   uint32_t b)
{
    if (b >= numBags || e >= numRows)
        return;
    uint32_t forestIdx = b / bagsPerForest;
    uint32_t localBag = b % bagsPerForest;
    bagRowsImpl(numRows, seedBase + localBag, keep24, sample, scale,
                baseRows + forestIdx * numRows * 2u, decodedRows + b * numRows * 2u, e);
}

UKL_FUNCTION(v1,void,
initBatchTreesImpl) (uint32_t curBatch,
                     uint32_t batchIndex,
                     uint32_t maxNab,
                     uint32_t width,
                     uint32_t maskWords,
                     uint32_t activeRowWords,
                     uint32_t drawBags,
                     ROBUFFER(TreeTrainingInfo) treeTrainingInfo,
                     ROBUFFER(W) hostInitWAll,
                     RWBUFFER(W) buckets,
                     RWBUFFER(W) wAll,
                     RWBUFFER(uint32_t) chunkMask,
                     RWBUFFER(uint32_t) activeRowBlocks,
                     RWBUFFER(uint32_t) treeNumContinuing,
                     RWBUFFER(TreeDepthInfo) treeDepthInfo,
                     RWBUFFER(W) rootWAll,
                     RWBUFFER(BatchState) batchState,
                     RWBUFFER(ForestCursors) forestCursors,
                     uint32_t i,
                     uint32_t slot)
{
    if (slot >= curBatch)
        return;
    const W empty = W_INIT;
    uint32_t nab = treeTrainingInfo[slot].numActiveBuckets;
    if (i < nab) {
        buckets[slot * width * maxNab + i] = empty;
    }
    if (i < width * maskWords) {
        chunkMask[slot * width * maskWords + i] = 0xffffffffu;
    }
    if (i < activeRowWords) {
        activeRowBlocks[slot * activeRowWords + i] = 0xffffffffu;
    }
    if (i == 0u) {
        W initW = drawBags != 0u ? empty : hostInitWAll[slot];
        wAll[slot * width] = initW;
        rootWAll[slot] = initW;
        treeNumContinuing[slot] = 0u;
        TreeDepthInfo tdi;
        tdi.depth = 0;
        tdi.prevNumFinishedPartitions = 0;
        tdi.prevNumActivePartitions = 0;
        tdi.numFinishedPartitions = 0;
        tdi.numActivePartitions = 1;
        tdi.numSmallSideRows = 0;
        tdi.status = 0;
        treeDepthInfo[slot] = tdi;
        if (slot == 0u) {
            batchState[0].anyActive = 1u;
            batchState[0].maxActive = 1u;
            batchState[0].maxPrevActive = 1u;
            batchState[0].maxContinuing = 1u;
            if (batchIndex == 0u) {
                forestCursors[0].splitCursor = 0u;
                forestCursors[0].subsetCursor = 0u;
            }
        }
    }
}

SYNC_FUNCTION(v1,void,
testFeatureBatchImpl) (uint32_t curBatch,
                       uint32_t numRows,
                       uint32_t nf,
                       uint32_t maxNaf,
                       uint32_t maxNab,
                       uint32_t width,
                       ROBUFFER(TreeTrainingInfo) treeTrainingInfo,
                       ROBUFFER(float) decodedRows,
                       ROBUFFER(uint32_t) bucketData,
                       ROBUFFER(uint32_t) bucketDataOffsets,
                       ROBUFFER(uint32_t) bucketNumbers,
                       ROBUFFER(uint32_t) bucketEntryBits,
                       ROBUFFER(uint32_t) activeFeatureList,
                       RWLOCAL(W) w,
                       uint32_t maxLocalBuckets,
                       RWBUFFER(W) buckets,
                       uint32_t fidx,
                       uint32_t slot,
                       uint32_t lid0, uint32_t lsz0,
                       uint32_t gid0, uint32_t gsz0)
{
    if (slot >= curBatch)
        SYNC_RETURN();
    ROBUFFER(TreeTrainingInfo) tti = treeTrainingInfo + slot;
    if (fidx >= tti->numActiveFeatures)
        SYNC_RETURN();
    uint32_t bag = (uint32_t)tti->featureVectorSampling;
    SYNC_CALL_15(testFeatureImpl,
                 decodedRows + bag * numRows * 2u,
                 numRows,
                 bucketData,
                 bucketDataOffsets,
                 bucketNumbers + slot * (nf + 1u),
                 bucketEntryBits,
                 activeFeatureList + slot * maxNaf,
                 w,
                 maxLocalBuckets,
                 buckets + slot * width * maxNab,
                 fidx,
                 lid0, lsz0,
                 gid0, gsz0);
    SYNC_RETURN();
}

SYNC_FUNCTION(v1,void,
rootWeightsBatchImpl) (uint32_t curBatch,
                       uint32_t nf,
                       uint32_t maxNaf,
                       uint32_t maxNab,
                       uint32_t width,
                       ROBUFFER(uint32_t) bucketNumbers,
                       ROBUFFER(uint32_t) activeFeatureList,
                       ROBUFFER(W) buckets,
                       RWBUFFER(W) wAll,
                       RWBUFFER(W) rootWAll,
                       uint32_t slot,
                       uint32_t lid0,
                       uint32_t lsz0)
{
    if (slot >= curBatch)
        SYNC_RETURN();
    ROBUFFER(uint32_t) bn = bucketNumbers + slot * (nf + 1u);
    ROBUFFER(uint32_t) afl = activeFeatureList + slot * maxNaf;
    ROBUFFER(W) bkts = buckets + slot * width * maxNab;
    RWBUFFER(W) wOut = wAll + slot * width;
    rootWeightsImpl(bn, afl, bkts, wOut, lid0, lsz0);
    ukl_threadgroup_barrier();
    if (lid0 == 0u) {
        rootWAll[slot] = wOut[0];
    }
    SYNC_RETURN();
}

// Single-warp (32-lane) zero-shared-memory, zero-barrier ordinal & 1-vs-rest split finder across a batch of trees.
// Uses chunkMask (1 bit per 32-bucket chunk) to skip empty DRAM windows without touching buckets[], writes compact
// 32-byte CompactPartitionSplit, and skips CART subset features (featureIsOrdinal[f] == 2).
SYNC_FUNCTION(v1,void,
getPartitionSplitsOrdinalBatchImpl) (uint32_t curBatch,
                                     uint32_t nf,
                                     uint32_t maxNaf,
                                     uint32_t maxNab,
                                     uint32_t width,
                                     uint32_t maskWords,
                                     CONSTBUFFER(TreeTrainingInfo) treeTrainingInfo,
                                     ROBUFFER(uint32_t) bucketNumbers,
                                     ROBUFFER(uint32_t) activeFeatureList,
                                     ROBUFFER(uint32_t) featureIsOrdinal,
                                     ROBUFFER(W) buckets,
                                     ROBUFFER(W) wAll,
                                     ROBUFFER(uint32_t) chunkMask,
                                     RWBUFFER(CompactPartitionSplit) featurePartitionSplits,
                                     ROBUFFER(TreeDepthInfo) treeDepthInfo,
                                     RWBUFFER(BatchState) batchState,
                                     uint32_t partWorkerId, uint32_t partWorkerSize,
                                     uint32_t fidx, uint32_t slot,
                                     uint32_t lid0, uint32_t lsz0)
{
    // Thread (0,0,0,0) clears batchState before the subsequent bestSplitAndAssignBatchKernel writes it.
    if (partWorkerId == 0u && fidx == 0u && slot == 0u && lid0 == 0u) {
        batchState[0].anyActive = 0u;
        batchState[0].maxActive = 0u;
        batchState[0].maxPrevActive = 0u;
        batchState[0].maxContinuing = 0u;
    }
    if (slot >= curBatch)
        SYNC_RETURN();
    ROBUFFER(TreeDepthInfo) tdi = treeDepthInfo + slot;
    if (tdi->status != 0u || tdi->numActivePartitions == 0u)
        SYNC_RETURN();

    CONSTBUFFER(TreeTrainingInfo) tti = treeTrainingInfo + slot;
    const uint16_t naf = tti->numActiveFeatures;
    if (fidx >= (uint32_t)naf)
        SYNC_RETURN();

    ROBUFFER(uint32_t) afl = activeFeatureList + slot * maxNaf;
    const uint16_t f = (uint16_t)afl[fidx];
    const uint32_t fKind = featureIsOrdinal[f];
    if (fKind == 2u)
        SYNC_RETURN();

    ROBUFFER(uint32_t) bn = bucketNumbers + slot * (nf + 1u);
    const uint32_t bucketStart = bn[f];
    const uint32_t numBuckets = bn[f + 1u] - bucketStart;
    const uint32_t totalBuckets = tti->numActiveBuckets;
    const uint32_t numActivePartitions = tdi->numActivePartitions;
    const bool ordinal = (fKind == 1u);
    const uint32_t criterion = tti->splitCriterion;
    const bool isVariance = ((criterion & 0xffu) == SPLIT_CRITERION_VARIANCE);

    ROBUFFER(W) treeBuckets = buckets + slot * width * maxNab;
    ROBUFFER(W) treeWAll = wAll + slot * width;
    ROBUFFER(uint32_t) treeMask = chunkMask + slot * width * maskWords;
    RWBUFFER(CompactPartitionSplit) treeOut = featurePartitionSplits + slot * width * maxNaf;

#if RF_HAS_WARP_SHUFFLE
    (void)lsz0;
    const uint32_t lane = lid0;
    for (uint32_t partition = partWorkerId;  partition < numActivePartitions;  partition += partWorkerSize) {
        int32_t a0 = treeWAll[partition].vals[0];
        int32_t a1 = treeWAll[partition].vals[1];
        int32_t ac = treeWAll[partition].count;
        if (ac == 0 || a0 == 0 || a1 == 0) {
            if (lane == 0u) {
                RWBUFFER(CompactPartitionSplit) out = treeOut + partition * (uint32_t)naf + fidx;
                out->score = INFINITY;
                out->feature = -1;
                out->value = -1;
            }
            continue;
        }

        ROBUFFER(W) myW = treeBuckets + (totalBuckets * partition) + bucketStart;
        ROBUFFER(uint32_t) pMask = treeMask + partition * maskWords;
        int64_t aSum = (int64_t)a0 + (int64_t)a1;
        const int64_t baseVar = (isVariance && aSum > 0) ? ((int64_t)a0 * (int64_t)a1 / aSum) : 0;
        const int32_t minLeaf = max((int32_t)(criterion >> 8), 1);
        float bestScore = INFINITY;
        int32_t bestIdx = -1;
        int32_t best0 = 0, best1 = 0, bestC = 0;

        if (ordinal) {
            if (numBuckets <= RF_SIMD_W) {
                int32_t w0 = (lane < numBuckets) ? myW[lane].vals[0] : 0;
                int32_t w1 = (lane < numBuckets) ? myW[lane].vals[1] : 0;
                int32_t wc = (lane < numBuckets) ? myW[lane].count   : 0;
                int32_t p0 = rfSimdPrefixIncI32(w0, lane);
                int32_t p1 = rfSimdPrefixIncI32(w1, lane);
                int32_t pc = rfSimdPrefixIncI32(wc, lane);
                if (wc > 0 && pc >= minLeaf && (ac - pc) >= minLeaf) {
                    float sc = scoreSplitScalars(p0, p1, pc, a0, a1, ac, baseVar, criterion);
                    if (sc < bestScore) {
                        bestScore = sc;
                        bestIdx = (int32_t)lane;
                        best0 = p0; best1 = p1; bestC = pc;
                    }
                }
            }
            else {
                int32_t pre0 = 0, pre1 = 0, preC = 0;
                for (uint32_t start = 0u;  start < numBuckets;  start += RF_SIMD_W) {
                    uint32_t g0 = bucketStart + start;
                    uint32_t g1 = bucketStart + min(start + (RF_SIMD_W - 1u), numBuckets - 1u);
                    uint32_t c0 = g0 >> 5u;
                    uint32_t c1 = g1 >> 5u;
                    bool hasChunk = ((pMask[c0 >> 5u] >> (c0 & 31u)) & 1u) != 0u
                        || (c1 != c0 && ((pMask[c1 >> 5u] >> (c1 & 31u)) & 1u) != 0u);
                    if (!hasChunk)
                        continue;
                    uint32_t b = start + lane;
                    int32_t wc = (b < numBuckets) ? myW[b].count : 0;
                    if (rfSimdBallot(wc > 0) == 0u)
                        continue;
                    int32_t w0 = (b < numBuckets) ? myW[b].vals[0] : 0;
                    int32_t w1 = (b < numBuckets) ? myW[b].vals[1] : 0;
                    int32_t p0 = pre0 + rfSimdPrefixIncI32(w0, lane);
                    int32_t p1 = pre1 + rfSimdPrefixIncI32(w1, lane);
                    int32_t pc = preC + rfSimdPrefixIncI32(wc, lane);
                    pre0 = rfSimdShuffleI32(p0, (uint16_t)(RF_SIMD_W - 1u));
                    pre1 = rfSimdShuffleI32(p1, (uint16_t)(RF_SIMD_W - 1u));
                    preC = rfSimdShuffleI32(pc, (uint16_t)(RF_SIMD_W - 1u));
                    if (wc > 0 && pc >= minLeaf && (ac - pc) >= minLeaf) {
                        float sc = scoreSplitScalars(p0, p1, pc, a0, a1, ac, baseVar, criterion);
                        if (sc < bestScore || (sc == bestScore && bestIdx >= 0 && (int32_t)b < bestIdx)) {
                            bestScore = sc;
                            bestIdx = (int32_t)b;
                            best0 = p0; best1 = p1; bestC = pc;
                        }
                    }
                    if (preC >= ac)
                        break;
                }
            }
        }
        else {
            for (uint32_t start = 0u;  start < numBuckets;  start += RF_SIMD_W) {
                uint32_t g0 = bucketStart + start;
                uint32_t g1 = bucketStart + min(start + (RF_SIMD_W - 1u), numBuckets - 1u);
                uint32_t c0 = g0 >> 5u;
                uint32_t c1 = g1 >> 5u;
                bool hasChunk = ((pMask[c0 >> 5u] >> (c0 & 31u)) & 1u) != 0u
                    || (c1 != c0 && ((pMask[c1 >> 5u] >> (c1 & 31u)) & 1u) != 0u);
                if (!hasChunk)
                    continue;
                uint32_t b = start + lane;
                if (b < numBuckets) {
                    int32_t wc = myW[b].count;
                    if (wc >= minLeaf && (ac - wc) >= minLeaf) {
                        int32_t w0 = myW[b].vals[0];
                        int32_t w1 = myW[b].vals[1];
                        float sc = scoreSplitScalars(w0, w1, wc, a0, a1, ac, baseVar, criterion);
                        if (sc < bestScore || (sc == bestScore && bestIdx >= 0 && (int32_t)b < bestIdx)) {
                            bestScore = sc;
                            bestIdx = (int32_t)b;
                            best0 = w0; best1 = w1; bestC = wc;
                        }
                    }
                }
            }
        }

        // Zero-shared-memory log2(RF_SIMD_W)-step butterfly XOR argmin reduction with deterministic index tie-breaking.
        // Uses XOR shuffle (1-instruction immediate vpshufd/vshufi32x4/vrev64 on CPU SIMD; native warp XOR on GPU).
        for (uint16_t d = (uint16_t)(RF_SIMD_W >> 1u);  d > 0u;  d >>= 1) {
            int32_t iOther  = rfSimdShuffleXorI32(bestIdx, d);
            float   sOther  = rfSimdShuffleXorF32(bestScore, d);
            int32_t v0Other = rfSimdShuffleXorI32(best0, d);
            int32_t v1Other = rfSimdShuffleXorI32(best1, d);
            int32_t cOther  = rfSimdShuffleXorI32(bestC, d);
            if (iOther >= 0 && (bestIdx < 0 || sOther < bestScore || (sOther == bestScore && iOther < bestIdx))) {
                bestScore = sOther;
                bestIdx = iOther;
                best0 = v0Other;
                best1 = v1Other;
                bestC = cOther;
            }
        }

        if (lane == 0u) {
            RWBUFFER(CompactPartitionSplit) out = treeOut + partition * (uint32_t)naf + fidx;
            if (bestIdx < 0 || bestScore == INFINITY) {
                out->score = INFINITY;
                out->feature = -1;
                out->value = -1;
            }
            else {
                out->score = bestScore;
                out->feature = (int16_t)f;
                out->value = (int16_t)(bestIdx + (ordinal ? 1 : 0));
                out->left.vals[0] = best0;
                out->left.vals[1] = best1;
                out->left.count   = bestC;
                out->right.vals[0] = a0 - best0;
                out->right.vals[1] = a1 - best1;
                out->right.count   = ac - bestC;
            }
        }
    }
#else
    (void)lsz0;
    if (lid0 == 0u) {
        for (uint32_t partition = partWorkerId;  partition < numActivePartitions;  partition += partWorkerSize) {
            W pAll = treeWAll[partition];
            RWBUFFER(CompactPartitionSplit) out = treeOut + partition * (uint32_t)naf + fidx;
            if (pAll.count == 0 || pAll.vals[0] == 0 || pAll.vals[1] == 0) {
                out->score = INFINITY;
                out->feature = -1;
                out->value = -1;
                continue;
            }
            ROBUFFER(W) myW = treeBuckets + (totalBuckets * partition) + bucketStart;
            const int64_t baseVar = isVariance ? varianceFixed(pAll) : 0;
            float bestScore = INFINITY;
            int32_t bestIdx = -1;
            W bestW = W_INIT;
            W prefix = W_INIT;
            for (uint32_t b = 0u;  b < numBuckets;  ++b) {
                W wb = myW[b];
                if (ordinal) {
                    prefix = addW(prefix, wb);
                    if (wb.count > 0 && prefix.count < pAll.count) {
                        float sc = scoreSplitWithBase(prefix, pAll, baseVar, criterion);
                        if (sc < bestScore) { bestScore = sc; bestIdx = (int32_t)b; bestW = prefix; }
                    }
                    if (prefix.count >= pAll.count) break;
                }
                else if (wb.count > 0 && wb.count < pAll.count) {
                    float sc = scoreSplitWithBase(wb, pAll, baseVar, criterion);
                    if (sc < bestScore) { bestScore = sc; bestIdx = (int32_t)b; bestW = wb; }
                }
            }
            if (bestIdx < 0 || bestScore == INFINITY) {
                out->score = INFINITY;
                out->feature = -1;
                out->value = -1;
            }
            else {
                out->score = bestScore;
                out->feature = (int16_t)f;
                out->value = (int16_t)(bestIdx + (ordinal ? 1 : 0));
                out->left = bestW;
                out->right.vals[0] = pAll.vals[0] - bestW.vals[0];
                out->right.vals[1] = pAll.vals[1] - bestW.vals[1];
                out->right.count   = pAll.count   - bestW.count;
            }
        }
    }
#endif
    SYNC_RETURN();
}

// Dedicated CART categorical-subset split finder: runs ONLY on subset features (listed in subsetFeatureFidx),
// writes 32-byte CompactPartitionSplit and stores the 16-word bitmask in featureSubsets side table.
SYNC_FUNCTION(v1,void,
getPartitionSplitsSubsetBatchImpl) (uint32_t curBatch,
                                    uint32_t nf,
                                    uint32_t maxNaf,
                                    uint32_t maxSubNaf,
                                    uint32_t maxNab,
                                    uint32_t width,
                                    CONSTBUFFER(TreeTrainingInfo) treeTrainingInfo,
                                    ROBUFFER(uint32_t) bucketNumbers,
                                    ROBUFFER(uint32_t) activeFeatureList,
                                    ROBUFFER(uint32_t) subsetFeatureFidx,
                                    ROBUFFER(uint32_t) featureIsOrdinal,
                                    ROBUFFER(W) buckets,
                                    ROBUFFER(W) wAll,
                                    RWBUFFER(CompactPartitionSplit) featurePartitionSplits,
                                    RWBUFFER(uint32_t) featureSubsets,
                                    ROBUFFER(TreeDepthInfo) treeDepthInfo,
                                    RWLOCAL(WIndexed) wLocal,
                                    uint32_t wLocalSize,
                                    RWLOCAL(WIndexed) wStartBest,
                                    RWLOCAL(WIndexed) wRanked,
                                    RWLOCAL(uint16_t) ranked,
                                    uint32_t partWorkerId, uint32_t partWorkerSize,
                                    uint32_t sidx, uint32_t slot,
                                    uint16_t lid0, uint16_t lsz0)
{
    if (slot >= curBatch || sidx >= maxSubNaf)
        SYNC_RETURN();
    ROBUFFER(TreeDepthInfo) tdi = treeDepthInfo + slot;
    if (tdi->status != 0u || tdi->numActivePartitions == 0u)
        SYNC_RETURN();
    CONSTBUFFER(TreeTrainingInfo) tti = treeTrainingInfo + slot;
    uint32_t fidx = subsetFeatureFidx[slot * maxSubNaf + sidx];
    const uint16_t naf = tti->numActiveFeatures;
    if (fidx >= (uint32_t)naf)
        SYNC_RETURN();

    const uint32_t totalBuckets = tti->numActiveBuckets;
    const uint32_t numActivePartitions = tdi->numActivePartitions;
    ROBUFFER(uint32_t) afl = activeFeatureList + slot * maxNaf;
    const uint16_t f = (uint16_t)afl[fidx];
    ROBUFFER(uint32_t) bn = bucketNumbers + slot * (nf + 1u);
    const uint32_t bucketStart = bn[f];
    const uint32_t numBuckets = bn[f + 1u] - bucketStart;
    const bool ordinal = featureIsOrdinal[f] == 1u;
    const bool subsets = featureIsOrdinal[f] == 2u;
    const uint32_t criterion = tti->splitCriterion;

    ROBUFFER(W) treeBuckets = buckets + slot * width * maxNab;
    ROBUFFER(W) treeWAll = wAll + slot * width;
    RWBUFFER(CompactPartitionSplit) treeOut = featurePartitionSplits + slot * width * maxNaf;

#if RF_HAS_WARP_SHUFFLE
    if (!ordinal && subsets && (uint32_t)lsz0 == RF_SIMD_W) {
        const uint32_t lane = (uint32_t)lid0;
        const bool isVariance = ((criterion & 0xffu) == SPLIT_CRITERION_VARIANCE);
        const int32_t minLeaf = max((int32_t)(criterion >> 8), 1);
        for (uint32_t partition = partWorkerId;  partition < numActivePartitions;  partition += partWorkerSize) {
            int32_t a0 = treeWAll[partition].vals[0];
            int32_t a1 = treeWAll[partition].vals[1];
            int32_t ac = treeWAll[partition].count;
            if (ac == 0 || a0 == 0 || a1 == 0 || numBuckets > MAX_CATEGORICAL_BUCKETS) {
                if (lane == 0u) {
                    RWBUFFER(CompactPartitionSplit) out = treeOut + partition * (uint32_t)naf + fidx;
                    out->score = INFINITY;
                    out->feature = -1;
                    out->value = -1;
                }
                continue;
            }
            ROBUFFER(W) myW = treeBuckets + (totalBuckets * partition) + bucketStart;
            // 1) SIMD ballot compaction of non-empty buckets directly into contiguous wRanked[0..m].
            uint32_t m = 0u;
            for (uint32_t start = 0u;  start < numBuckets;  start += RF_SIMD_W) {
                uint32_t b = start + lane;
                int32_t wc = (b < numBuckets) ? myW[b].count : 0;
                uint32_t nz = rfSimdBallot(wc > 0);
                if (nz != 0u) {
                    uint32_t pos = m + ukl_prefix_exclusive_sum_bitmask(nz, (uint16_t)lane);
                    if (wc > 0) {
                        wRanked[pos].w.vals[0] = myW[b].vals[0];
                        wRanked[pos].w.vals[1] = myW[b].vals[1];
                        wRanked[pos].w.count   = wc;
                        wRanked[pos].index     = (int32_t)b;
                    }
                    m += ukl_popcount(nz);
                }
            }
            if (m <= 1u) {
                if (lane == 0u) {
                    RWBUFFER(CompactPartitionSplit) out = treeOut + partition * (uint32_t)naf + fidx;
                    out->score = INFINITY;
                    out->feature = -1;
                    out->value = -1;
                }
                continue;
            }
            ukl_threadgroup_barrier();
            // 2) Contiguous rank sort over wRanked[0..m]: inner loop index `u` is uniform across all lanes
            //    (3 uniform L1 loads per u instead of 16 scattered double-indirected gathers).
            for (uint32_t t = lane;  t < m;  t += RF_SIMD_W) {
                int32_t bi = wRanked[t].index;
                int64_t ti = (int64_t)wRanked[t].w.vals[1];
                int64_t si = (int64_t)wRanked[t].w.vals[0] + ti;
                uint32_t rank = 0u;
                for (uint32_t u = 0u;  u < m;  ++u) {
                    int32_t bj = wRanked[u].index;
                    int64_t tj = (int64_t)wRanked[u].w.vals[1];
                    int64_t sj = (int64_t)wRanked[u].w.vals[0] + tj;
                    int64_t l = tj * si, r = ti * sj;
                    if (l < r || (l == r && bj < bi))
                        ++rank;
                }
                ranked[rank] = (uint16_t)t;
            }
            ukl_threadgroup_barrier();
            // 3) SIMD prefix sum + minLeaf-filtered scoring directly from L1 wRanked (zero global reload, zero prefixSumW barriers).
            int64_t aSum = (int64_t)a0 + (int64_t)a1;
            const int64_t baseVar = (isVariance && aSum > 0) ? ((int64_t)a0 * (int64_t)a1 / aSum) : 0;
            float bestScore = INFINITY;
            int32_t bestIdx = -1;
            int32_t best0 = 0, best1 = 0, bestC = 0;
            int32_t pre0 = 0, pre1 = 0, preC = 0;
            for (uint32_t start = 0u;  start < m;  start += RF_SIMD_W) {
                uint32_t k = start + lane;
                int32_t w0 = 0, w1 = 0, wc = 0;
                if (k < m) {
                    uint32_t idx = (uint32_t)ranked[k];
                    w0 = wRanked[idx].w.vals[0];
                    w1 = wRanked[idx].w.vals[1];
                    wc = wRanked[idx].w.count;
                }
                int32_t p0 = pre0 + rfSimdPrefixIncI32(w0, lane);
                int32_t p1 = pre1 + rfSimdPrefixIncI32(w1, lane);
                int32_t pc = preC + rfSimdPrefixIncI32(wc, lane);
                pre0 = rfSimdShuffleI32(p0, (uint16_t)(RF_SIMD_W - 1u));
                pre1 = rfSimdShuffleI32(p1, (uint16_t)(RF_SIMD_W - 1u));
                preC = rfSimdShuffleI32(pc, (uint16_t)(RF_SIMD_W - 1u));
                if (k < m && pc >= minLeaf && (ac - pc) >= minLeaf) {
                    float sc = scoreSplitScalars(p0, p1, pc, a0, a1, ac, baseVar, criterion);
                    if (sc < bestScore || (sc == bestScore && bestIdx >= 0 && (int32_t)k < bestIdx)) {
                        bestScore = sc;
                        bestIdx = (int32_t)k;
                        best0 = p0; best1 = p1; bestC = pc;
                    }
                }
            }
            // 4) Zero-shared-memory butterfly XOR argmin reduction.
            for (uint16_t d = (uint16_t)(RF_SIMD_W >> 1u);  d > 0u;  d >>= 1) {
                int32_t iOther  = rfSimdShuffleXorI32(bestIdx, d);
                float   sOther  = rfSimdShuffleXorF32(bestScore, d);
                int32_t v0Other = rfSimdShuffleXorI32(best0, d);
                int32_t v1Other = rfSimdShuffleXorI32(best1, d);
                int32_t cOther  = rfSimdShuffleXorI32(bestC, d);
                if (iOther >= 0 && (bestIdx < 0 || sOther < bestScore || (sOther == bestScore && iOther < bestIdx))) {
                    bestScore = sOther;
                    bestIdx = iOther;
                    best0 = v0Other;
                    best1 = v1Other;
                    bestC = cOther;
                }
            }
            if (lane == 0u) {
                RWBUFFER(CompactPartitionSplit) out = treeOut + partition * (uint32_t)naf + fidx;
                if (bestIdx < 0 || bestScore == INFINITY) {
                    out->score = INFINITY;
                    out->feature = -1;
                    out->value = -1;
                }
                else {
                    out->score = bestScore;
                    out->feature = (int16_t)f;
                    out->value = (int16_t)(bestIdx + 1);
                    out->left.vals[0] = best0;
                    out->left.vals[1] = best1;
                    out->left.count   = bestC;
                    out->right.vals[0] = a0 - best0;
                    out->right.vals[1] = a1 - best1;
                    out->right.count   = ac - bestC;
                    uint32_t subWords[CATEGORY_SET_WORDS];
                    for (uint32_t w = 0u;  w < CATEGORY_SET_WORDS;  ++w)
                        subWords[w] = 0u;
                    for (int32_t k = 0;  k <= bestIdx;  ++k) {
                        uint32_t origB = (uint32_t)wRanked[ranked[k]].index;
                        subWords[origB >> 5u] |= 1u << (origB & 31u);
                    }
                    RWBUFFER(uint32_t) subDst = featureSubsets + ((slot * width + partition) * maxSubNaf + sidx) * CATEGORY_SET_WORDS;
                    for (uint32_t w = 0u;  w < CATEGORY_SET_WORDS;  ++w)
                        subDst[w] = subWords[w];
                }
            }
            ukl_threadgroup_barrier();
        }
        SYNC_RETURN();
    }
#endif

    for (uint32_t partition = partWorkerId;  partition < numActivePartitions;  partition += partWorkerSize) {
        W pAll = treeWAll[partition];
        if (pAll.count == 0 || pAll.vals[0] == 0 || pAll.vals[1] == 0) {
            if (lid0 == 0u) {
                RWBUFFER(CompactPartitionSplit) out = treeOut + partition * (uint32_t)naf + fidx;
                out->score = INFINITY;
                out->feature = -1;
                out->value = -1;
            }
            continue;
        }
        ROBUFFER(W) myW = treeBuckets + (totalBuckets * partition) + bucketStart;
        PartitionSplit best = SYNC_CALL_15(chooseSplit, myW, numBuckets, pAll,
                                           wLocal, wLocalSize, wStartBest, wRanked, ranked,
                                           ordinal, subsets, criterion,
                                           lid0, lsz0, f, (uint16_t)partition);
        if (lid0 == 0u) {
            RWBUFFER(CompactPartitionSplit) out = treeOut + partition * (uint32_t)naf + fidx;
            if (best.value < 0 || best.score == INFINITY) {
                out->score = INFINITY;
                out->feature = -1;
                out->value = -1;
            }
            else {
                out->score = best.score;
                out->feature = best.feature;
                out->value = best.value;
                out->left = best.left;
                out->right = best.right;
                RWBUFFER(uint32_t) subDst = featureSubsets + ((slot * width + partition) * maxSubNaf + sidx) * CATEGORY_SET_WORDS;
                for (uint32_t w = 0u;  w < CATEGORY_SET_WORDS;  ++w)
                    subDst[w] = best.subset[w];
            }
        }
    }
    SYNC_RETURN();
}

SYNC_FUNCTION(v1,void,
getPartitionSplitsBatchImpl) (uint32_t curBatch,
                              uint32_t nf,
                              uint32_t maxNaf,
                              uint32_t maxNab,
                              uint32_t width,
                              CONSTBUFFER(TreeTrainingInfo) treeTrainingInfo,
                              ROBUFFER(uint32_t) bucketNumbers,
                              ROBUFFER(uint32_t) activeFeatureList,
                              ROBUFFER(uint32_t) featureIsOrdinal,
                              ROBUFFER(W) buckets,
                              ROBUFFER(W) wAll,
                              RWBUFFER(PartitionSplit) featurePartitionSplits,
                              ROBUFFER(TreeDepthInfo) treeDepthInfo,
                              RWBUFFER(BatchState) batchState,
                              RWLOCAL(WIndexed) wLocal,
                              uint32_t wLocalSize,
                              RWLOCAL(WIndexed) wStartBest,
                              RWLOCAL(WIndexed) wRanked,
                              RWLOCAL(uint16_t) ranked,
                              uint32_t partWorkerId, uint32_t partWorkerSize,
                              uint32_t fidx, uint32_t slot,
                              uint16_t lid0, uint16_t lsz0)
{
    if (partWorkerId == 0u && fidx == 0u && slot == 0u && lid0 == 0u) {
        batchState[0].anyActive = 0u;
        batchState[0].maxActive = 0u;
        batchState[0].maxPrevActive = 0u;
        batchState[0].maxContinuing = 0u;
    }
    if (slot >= curBatch)
        SYNC_RETURN();
    ROBUFFER(TreeDepthInfo) tdi = treeDepthInfo + slot;
    if (tdi->status != 0u || tdi->numActivePartitions == 0u)
        SYNC_RETURN();
    SYNC_CALL_19(getPartitionSplitsImpl,
                 treeTrainingInfo + slot,
                 bucketNumbers + slot * (nf + 1u),
                 activeFeatureList + slot * maxNaf,
                 featureIsOrdinal,
                 buckets + slot * width * maxNab,
                 wAll + slot * width,
                 featurePartitionSplits + slot * width * maxNaf,
                 tdi,
                 wLocal, wLocalSize, wStartBest, wRanked, ranked,
                 (uint16_t)fidx, (uint16_t)maxNaf,
                 lid0, lsz0,
                 (uint16_t)partWorkerId, (uint16_t)partWorkerSize);
    SYNC_RETURN();
}

// 4-warp (128-thread/tree) fused bestPartitionSplit + assignPartitionNumbers across a batch of trees:
// - Reads compact 32-byte CompactPartitionSplit and writes packed 40-byte CompactIndexedSplit into packedSplits
//   at an atomic monotonic cursor (1.4 MB instead of 61 MB), recording (offset, count) in levelRanges.
// - Copies 64-byte subset masks into packedSubsets ONLY for winning CART subset splits.
// - Compacts small-side continuing partition pairs into continuingParts / continuingParents so clearBuckets and
//   fixupBuckets iterate ONLY over active small-side partitions (zero dead-partition launches/branches).
SYNC_FUNCTION(v1,void,
bestSplitAndAssignBatchImpl) (uint32_t curBatch,
                              uint32_t batchTreeOffset,
                              uint32_t levels,
                              uint32_t maxNaf,
                              uint32_t maxSubNaf,
                              uint32_t width,
                              uint32_t doAssign,
                              uint32_t hasSubsets,
                              ROBUFFER(TreeTrainingInfo) treeTrainingInfo,
                              ROBUFFER(uint32_t) subsetFeatureFidx,
                              ROBUFFER(uint32_t) featureIsOrdinal,
                              RWBUFFER(TreeDepthInfo) treeDepthInfo,
                              ROBUFFER(CompactPartitionSplit) featurePartitionSplits,
                              ROBUFFER(uint32_t) featureSubsets,
                              RWBUFFER(PartitionIndex) partitionIndexes,
                              RWBUFFER(CompactIndexedSplit) packedSplits,
                              RWBUFFER(uint32_t) packedSubsets,
                              RWBUFFER(SplitChildren) splitChildren,
                              RWBUFFER(LevelSplitRange) levelRanges,
                              RWBUFFER(PartitionInfo) partitionInfo,
                              RWBUFFER(uint8_t) smallSideIndexes,
                              RWBUFFER(uint16_t) smallSideIndexToPartition,
                              RWBUFFER(uint16_t) continuingParts,
                              RWBUFFER(uint16_t) continuingParents,
                              RWBUFFER(uint32_t) treeNumContinuing,
                              RWBUFFER(BatchState) batchState,
                              RWBUFFER(ForestCursors) forestCursors,
                              RWLOCAL(uint16_t) inactivePartitions,
                              RWLOCAL(atomic_uint) scratch,
                              RWLOCAL(uint32_t) warpSums,
                              RWLOCAL(uint32_t) sharedBase,
                              uint32_t slot,
                              uint16_t lid0)
{
    if (slot >= curBatch)
        SYNC_RETURN();

    ROBUFFER(TreeTrainingInfo) tti = treeTrainingInfo + slot;
    RWBUFFER(TreeDepthInfo) tdi = treeDepthInfo + slot;
    const uint16_t depth = (uint16_t)tdi->depth;
    if (depth != 0u && tdi->status != 0u) {
        if (lid0 == 0u)
            treeNumContinuing[slot] = 0u;
        SYNC_RETURN();
    }
    const uint16_t numActivePartitions = depth == 0u ? 1u : (uint16_t)tdi->numActivePartitions;
    if (numActivePartitions == 0u) {
        if (lid0 == 0u)
            treeNumContinuing[slot] = 0u;
        SYNC_RETURN();
    }

#if RF_ASSIGN_WARPS == 1u
    const uint16_t warp = 0u;
    const uint16_t lane = lid0;
#else
    const uint16_t warp = lid0 >> 5u;
    const uint16_t lane = lid0 & 31u;
#endif
    const uint16_t numActiveFeatures = tti->numActiveFeatures;
    const uint16_t maxNumActivePartitions = tti->maxNumActivePartitions;

    ROBUFFER(CompactPartitionSplit) featSplits = featurePartitionSplits + slot * width * maxNaf;
    RWBUFFER(PartitionIndex) partIdx = partitionIndexes + slot * width;
    RWBUFFER(PartitionInfo) partInfo = partitionInfo + slot * width;
    RWBUFFER(uint8_t) ssiOut = smallSideIndexes + slot * width;
    RWBUFFER(uint16_t) ssi2pOut = smallSideIndexToPartition + slot * 256u;
    RWBUFFER(uint16_t) contPartsOut = continuingParts + slot * width;
    RWBUFFER(uint16_t) contParentsOut = continuingParents + slot * width;
    UKL_GLOBAL_PTR(atomic_uint) cursors = CAST_RWBUFFER(forestCursors, atomic_uint);

    if (lid0 == 0u) {
        if (depth == 0u)
            tdi->status = 0u;
        uint32_t base = atom_add(&cursors[0], (uint32_t)numActivePartitions);
        sharedBase[0] = base;
        LevelSplitRange rng = { base, (uint32_t)numActivePartitions };
        levelRanges[(batchTreeOffset + slot) * levels + (uint32_t)depth] = rng;
    }
    ukl_threadgroup_barrier();
    const uint32_t splitBase = sharedBase[0];
    RWBUFFER(CompactIndexedSplit) outSplits = packedSplits + splitBase;

    // Pass 1 (fused, 4 warps = 128 threads): find best split for partition p = i + lid0, write compact 40-byte
    // CompactIndexedSplit, copy subset mask only if winning feature is CART-subset, and compact inactivePartitions.
    uint32_t numInactive = 0u;
    uint32_t firstIndex = 0u;
    uint32_t firstSmallSide = 0u;
    bool firstDir = false;
    bool firstDiscard = true;
    for (uint16_t i = 0;  i < numActivePartitions;  i += (uint16_t)RF_ASSIGN_THREADS) {
        uint16_t p = i + lid0;
        bool discard = false;
        if (p < numActivePartitions) {
            uint32_t bestIndex = (depth == 0u ? 1u : partIdx[p].index);
            float bestScore = INFINITY;
            int16_t bestFeature = -1;
            int16_t bestValue = -1;
            W bestLeft = W_INIT;
            W bestRight = W_INIT;
            int32_t bestFidx = -1;
            if (bestIndex != 0u) {
                for (uint32_t fidx = 0;  fidx < numActiveFeatures;  ++fidx) {
                    ROBUFFER(CompactPartitionSplit) sp = featSplits + p * numActiveFeatures + fidx;
                    if (sp->value < 0)
                        continue;
                    float sc = sp->score;
                    if (sc < bestScore) {
                        bestScore = sc;
                        bestFidx = (int32_t)fidx;
                    }
                }
                if (bestFidx >= 0) {
                    ROBUFFER(CompactPartitionSplit) win = featSplits + p * numActiveFeatures + (uint32_t)bestFidx;
                    bestFeature = win->feature;
                    bestValue = win->value;
                    bestLeft = win->left;
                    bestRight = win->right;
                }
            }
            uint32_t subIdx = 0xffffffffu;
            if (hasSubsets != 0u && bestFidx >= 0 && featureIsOrdinal[(uint32_t)bestFeature] == 2u) {
                uint32_t foundSidx = 0u;
                for (uint32_t s = 0u;  s < maxSubNaf;  ++s) {
                    if (subsetFeatureFidx[slot * maxSubNaf + s] == (uint32_t)bestFidx) {
                        foundSidx = s;
                        break;
                    }
                }
                subIdx = atom_inc(&cursors[1]);
                ROBUFFER(uint32_t) subSrc = featureSubsets + ((slot * width + p) * maxSubNaf + foundSidx) * CATEGORY_SET_WORDS;
                RWBUFFER(uint32_t) subDst = packedSubsets + subIdx * CATEGORY_SET_WORDS;
                for (uint32_t w = 0u;  w < CATEGORY_SET_WORDS;  ++w)
                    subDst[w] = subSrc[w];
            }
            RWBUFFER(CompactIndexedSplit) dst = outSplits + p;
            dst->score = bestScore;
            dst->feature = bestFeature;
            dst->value = bestValue;
            dst->left = bestLeft;
            dst->right = bestRight;
            dst->index = bestIndex;
            dst->subsetIdx = subIdx;
            SplitChildren sc = { -1, -1 };
            splitChildren[splitBase + p] = sc;

            discard = (bestFeature == -1)
                || ((bestLeft.vals[0] == 0 || bestLeft.vals[1] == 0)
                    && (bestRight.vals[0] == 0 || bestRight.vals[1] == 0));
            if (i == 0) {
                firstIndex = bestIndex;
                firstDiscard = discard;
                if (!discard) {
                    firstSmallSide = (uint32_t)min(bestLeft.count, bestRight.count);
                    firstDir = (bestLeft.count < bestRight.count);
                }
            }
        }

        if (doAssign != 0u) {
            uint32_t wMask = ukl_simdgroup_ballot(discard, lane, scratch + warp);
            uint32_t wCount = ukl_popcount(wMask);
            uint32_t wRank = SYNC_CALL_3(ukl_simdgroup_prefix_exclusive_sum_bools, discard, lane, scratch + warp);
#if RF_ASSIGN_WARPS == 1u
            uint32_t wBase = 0u;
            uint32_t totalDiscarded = wCount;
#else
            if (lane == 0u)
                warpSums[warp] = wCount;
            ukl_threadgroup_barrier();
            uint32_t wBase = 0u;
            if (warp > 0u) wBase += warpSums[0];
            if (warp > 1u) wBase += warpSums[1];
            if (warp > 2u) wBase += warpSums[2];
            uint32_t totalDiscarded = warpSums[0] + warpSums[1] + warpSums[2] + warpSums[3];
#endif
            if (p < numActivePartitions) {
                if (discard) {
                    ssiOut[p] = 255;
                    inactivePartitions[numInactive + wBase + wRank] = p;
                }
                else {
                    ssiOut[p] = 0;
                }
            }
            numInactive += totalDiscarded;
#if RF_ASSIGN_WARPS > 1u
            ukl_threadgroup_barrier();
#endif
        }
    }

    if (doAssign == 0u)
        SYNC_RETURN();

    const uint32_t numContinuing = (uint32_t)numActivePartitions - numInactive;
    const uint32_t nextNumActive = numContinuing == 0u
        ? 0u
        : ((uint32_t)numActivePartitions + (numContinuing > numInactive ? numContinuing - numInactive : 0u));

    {
        uint32_t nextNumFinished = (depth == 0u ? 0u : tdi->numFinishedPartitions) + (uint32_t)numActivePartitions;
        if (nextNumActive > (uint32_t)maxNumActivePartitions
            || nextNumFinished + nextNumActive > tti->maxNumFinishedPartitions) {
            ukl_threadgroup_barrier();
            if (lid0 == 0u) {
                tdi->status = TREE_DEPTH_STATUS_STOPPED;
                treeNumContinuing[slot] = 0u;
            }
            SYNC_RETURN();
        }
    }

    if (lid0 == 0u) {
        ssi2pOut[0] = ssi2pOut[255] = 0;
    }
    ukl_threadgroup_barrier();

    // Pass 2 (4 warps = 128 threads): assign minor partitions using register-cached chunk 0 (covers up to 128
    // partitions = depths 0..7 with ZERO global reads!) and compact continuingParts / continuingParents.
    uint32_t baseN = 0u;
    uint32_t totalSmallSideRows = 0u;
    if (numContinuing > 0u) {
        for (uint16_t i = 0;  i < numActivePartitions;  i += (uint16_t)RF_ASSIGN_THREADS) {
            uint16_t p = i + lid0;
            RWBUFFER(PartitionInfo) info = partInfo + p;
            bool discard = true;
            bool direction = false;
            uint32_t partitionSmallSideRows = 0u;
            uint32_t splitIndex = 0u;
            if (p < numActivePartitions) {
                if (i == 0) {
                    discard = firstDiscard;
                    if (discard) {
                        info->left = info->right = -1;
                    }
                    else {
                        splitIndex = firstIndex;
                        partitionSmallSideRows = firstSmallSide;
                        direction = firstDir;
                    }
                }
                else {
                    ROBUFFER(CompactIndexedSplit) sp = outSplits + p;
                    int16_t feat = sp->feature;
                    W l = sp->left;
                    W r = sp->right;
                    discard = (feat == -1)
                        || ((l.vals[0] == 0 || l.vals[1] == 0)
                            && (r.vals[0] == 0 || r.vals[1] == 0));
                    if (discard) {
                        info->left = info->right = -1;
                    }
                    else {
                        splitIndex = sp->index;
                        partitionSmallSideRows = (uint32_t)min(l.count, r.count);
                        direction = (l.count < r.count);
                    }
                }
            }
            uint32_t wSmallRows = ukl_simdgroup_sum(partitionSmallSideRows, lane, scratch + warp);
            bool keep = !discard;
            uint32_t keepMask = ukl_simdgroup_ballot(keep, lane, scratch + warp);
            uint32_t wKeepCount = ukl_popcount(keepMask);
            uint32_t laneRank = SYNC_CALL_3(ukl_simdgroup_prefix_exclusive_sum_bools, keep, lane, scratch + warp);
#if RF_ASSIGN_WARPS == 1u
            uint32_t wBase = 0u;
            uint32_t totalKeep = wKeepCount;
#else
            if (lane == 0u)
                warpSums[warp] = wKeepCount;
            ukl_threadgroup_barrier();
            uint32_t wBase = 0u;
            if (warp > 0u) wBase += warpSums[0];
            if (warp > 1u) wBase += warpSums[1];
            if (warp > 2u) wBase += warpSums[2];
            uint32_t totalKeep = warpSums[0] + warpSums[1] + warpSums[2] + warpSums[3];
#endif
            if (keep) {
                uint32_t minorPartitionIndex = baseN + wBase + laneRank;
                uint32_t minorPartitionNumber = minorPartitionIndex < numInactive
                    ? (uint32_t)inactivePartitions[minorPartitionIndex]
                    : ((uint32_t)numActivePartitions + (minorPartitionIndex - numInactive));
                contPartsOut[minorPartitionIndex] = (uint16_t)minorPartitionNumber;
                contParentsOut[minorPartitionIndex] = p;
                uint32_t idx = 1u + minorPartitionIndex;
                if (idx < 255u) {
                    ssiOut[minorPartitionNumber] = (uint8_t)idx;
                    ssi2pOut[idx] = (uint16_t)minorPartitionNumber;
                }
                else {
                    ssiOut[minorPartitionNumber] = 255;
                }
                if (!direction) {
                    info->left = p;
                    info->right = (int32_t)minorPartitionNumber;
                }
                else {
                    info->left = (int32_t)minorPartitionNumber;
                    info->right = p;
                }
                partIdx[info->left].index = leftChildIndex(splitIndex);
                partIdx[info->right].index = rightChildIndex(splitIndex);
                SplitChildren sc = { (int16_t)info->left, (int16_t)info->right };
                splitChildren[splitBase + p] = sc;
            }
#if RF_ASSIGN_WARPS == 1u
            totalSmallSideRows += wSmallRows;
            baseN += totalKeep;
#else
            ukl_threadgroup_barrier();
            if (lane == 0u)
                warpSums[warp] = wSmallRows;
            ukl_threadgroup_barrier();
            totalSmallSideRows += warpSums[0] + warpSums[1] + warpSums[2] + warpSums[3];
            baseN += totalKeep;
            ukl_threadgroup_barrier();
#endif
        }
        for (uint32_t n = baseN + (uint32_t)lid0;  n < numInactive;  n += RF_ASSIGN_THREADS) {
            uint32_t part = (uint32_t)inactivePartitions[n];
            ssiOut[part] = 0;
            partIdx[part].index = 0;
        }
        uint32_t ssiEnd = min(255u, nextNumActive / 2u);
        for (uint32_t ssi = baseN + (uint32_t)lid0;  ssi < ssiEnd;  ssi += RF_ASSIGN_THREADS) {
            ssi2pOut[ssi + 1u] = 0;
        }
    }
    ukl_threadgroup_barrier();

    if (lid0 == 0u) {
        tdi->prevNumActivePartitions = numActivePartitions;
        tdi->numActivePartitions = nextNumActive;
        tdi->numSmallSideRows = totalSmallSideRows;
        // Store the packed split base offset of this just-finished level so updatePartitionNumbers reads it in O(1).
        tdi->prevNumFinishedPartitions = splitBase;
        tdi->numFinishedPartitions = (depth == 0u ? 0u : tdi->numFinishedPartitions) + (uint32_t)numActivePartitions;
        tdi->depth = depth + 1u;
        treeNumContinuing[slot] = numContinuing;
        if (nextNumActive > 0u) {
            UKL_GLOBAL_PTR(atomic_uint) bs = CAST_RWBUFFER(batchState, atomic_uint);
            atom_or(&bs[0], 1u);
            rfAtomicMax(&bs[1], nextNumActive);
            rfAtomicMax(&bs[2], (uint32_t)numActivePartitions);
            rfAtomicMax(&bs[3], numContinuing);
        }
    }
    SYNC_RETURN();
}

// Compact clearBuckets over ONLY active small-side partitions (continuingParts[0..treeNumContinuing[slot]]),
// skipping empty 32-bucket chunks via chunkMask and atomically clearing cleared chunk bits after a barrier.
SYNC_FUNCTION(v1,void,
clearBucketsBatchImpl) (uint32_t curBatch,
                        uint32_t maxNab,
                        uint32_t width,
                        uint32_t maskWords,
                        CONSTBUFFER(TreeTrainingInfo) treeTrainingInfo,
                        ROBUFFER(TreeDepthInfo) treeDepthInfo,
                        ROBUFFER(uint16_t) continuingParts,
                        ROBUFFER(uint32_t) treeNumContinuing,
                        RWBUFFER(W) buckets,
                        RWBUFFER(W) wAll,
                        RWBUFFER(uint32_t) chunkMask,
                        RWBUFFER(uint32_t) numNonZeroDirectionIndices,
                        uint32_t partWorkerId, uint32_t partWorkerSize,
                        uint32_t bucket, uint32_t tgid0, uint32_t lid0, uint32_t slot)
{
    if (slot >= curBatch)
        SYNC_RETURN();
    ROBUFFER(TreeDepthInfo) tdi = treeDepthInfo + slot;
    if (tdi->status != 0u || tdi->numActivePartitions == 0u)
        SYNC_RETURN();

#if RF_SIMD_W < 32u
    (void)bucket;
    const uint32_t mWord = tgid0;
    if (mWord >= maskWords)
        SYNC_RETURN();
    if (partWorkerId == 0u && mWord == 0u && lid0 == 0u) {
        numNonZeroDirectionIndices[slot] = 0u;
    }

    const uint32_t nCont = treeNumContinuing[slot];
    if (nCont == 0u)
        SYNC_RETURN();

    const uint32_t nab = treeTrainingInfo[slot].numActiveBuckets;
    const W empty = W_INIT;
    RWBUFFER(W) treeBuckets = buckets + slot * width * maxNab;
    RWBUFFER(W) treeWAll = wAll + slot * width;
    RWBUFFER(uint32_t) treeMask = chunkMask + slot * width * maskWords;
    ROBUFFER(uint16_t) contParts = continuingParts + slot * width;

    for (uint32_t k = partWorkerId;  k < nCont;  k += partWorkerSize) {
        uint32_t part = (uint32_t)contParts[k];
        if (mWord == 0u && lid0 == 0u) {
            treeWAll[part] = empty;
        }
        RWBUFFER(uint32_t) pMask = treeMask + part * maskWords;
        uint32_t bits = pMask[mWord];
        if (bits == 0u)
            continue;
        RWBUFFER(W) pBuckets = treeBuckets + part * nab;
        while (bits != 0u) {
            uint32_t lsb = bits & (0u - bits);
            uint32_t bit = 31u - ukl_clz(lsb);
            bits &= bits - 1u;
            uint32_t base = (mWord * 32u + bit) * 32u;
            for (uint32_t j = 0u;  j < 32u;  j += RF_SIMD_W) {
                uint32_t b = base + j + lid0;
                if (b < nab) {
                    pBuckets[b] = empty;
                }
            }
        }
        if (lid0 == 0u) {
            pMask[mWord] = 0u;
        }
    }
#else
    (void)tgid0;
    (void)lid0;
    if (partWorkerId == 0u && bucket == 0u) {
        numNonZeroDirectionIndices[slot] = 0u;
    }

    const uint32_t nCont = treeNumContinuing[slot];
    if (nCont == 0u)
        SYNC_RETURN();

    const uint32_t nab = treeTrainingInfo[slot].numActiveBuckets;
    const W empty = W_INIT;
    RWBUFFER(W) treeBuckets = buckets + slot * width * maxNab;
    RWBUFFER(W) treeWAll = wAll + slot * width;
    RWBUFFER(uint32_t) treeMask = chunkMask + slot * width * maskWords;
    ROBUFFER(uint16_t) contParts = continuingParts + slot * width;

    const uint32_t c = bucket >> 5u;
    const uint32_t mWord = c >> 5u;
    const uint32_t mBit = 1u << (c & 31u);

    for (uint32_t k = partWorkerId;  k < nCont;  k += partWorkerSize) {
        uint32_t part = (uint32_t)contParts[k];
        if (bucket == 0u) {
            treeWAll[part] = empty;
        }
        RWBUFFER(uint32_t) pMask = treeMask + part * maskWords;
        bool dirty = (bucket < nab) && ((pMask[mWord] & mBit) != 0u);
        if (dirty) {
            treeBuckets[part * nab + bucket] = empty;
        }
        ukl_threadgroup_barrier();
        if (dirty && (bucket & 31u) == 0u) {
            rfAtomicAnd(CAST_RWBUFFER(pMask + mWord, atomic_uint), ~mBit);
        }
        ukl_threadgroup_barrier();
    }
#endif
    SYNC_RETURN();
}

// Batched row-partition update with 32-row activeRowBlocks warp-uniform skip, compact 40-byte packedSplits,
// side packedSubsets (read only when kind == 2), and 32-byte shared scratch (no unused SSI cache or directions buffer).
SYNC_FUNCTION(v1,void,
updatePartitionNumbersBatchImpl) (uint32_t curBatch,
                                  uint32_t numRows,
                                  uint32_t nf,
                                  uint32_t width,
                                  uint32_t activeRowWords,
                                  CONSTBUFFER(TreeTrainingInfo) treeTrainingInfo,
                                  ROBUFFER(TreeDepthInfo) treeDepthInfo,
                                  RWBUFFER(RowPartitionInfo) partitions,
                                  RWBUFFER(uint32_t) activeRowBlocks,
                                  RWBUFFER(uint32_t) numNonZeroDirectionIndices,
                                  RWBUFFER(UpdateWorkEntry) nonZeroDirectionIndices,
                                  ROBUFFER(uint8_t) smallSideIndexes,
                                  ROBUFFER(CompactIndexedSplit) packedSplits,
                                  ROBUFFER(uint32_t) packedSubsets,
                                  ROBUFFER(PartitionInfo) partitionInfo,
                                  ROBUFFER(uint32_t) bucketData,
                                  CONSTBUFFER(uint32_t) bucketDataOffsets,
                                  CONSTBUFFER(uint32_t) bucketEntryBits,
                                  CONSTBUFFER(uint32_t) featureIsOrdinal,
                                  ROBUFFER(float) decodedRows,
                                  RWLOCAL(atomic_uint) scratch,
                                  uint32_t gid0, uint32_t gsz0,
                                  uint32_t lid0, uint32_t lsz0,
                                  uint32_t slot)
{
    (void)nf;
    (void)lsz0;
    if (slot >= curBatch)
        SYNC_RETURN();
    ROBUFFER(TreeDepthInfo) tdi = treeDepthInfo + slot;
    if (tdi->status != 0u || tdi->numActivePartitions == 0u)
        SYNC_RETURN();

    CONSTBUFFER(TreeTrainingInfo) tti = treeTrainingInfo + slot;
    const uint16_t depth = (uint16_t)(tdi->depth - 1u);
    const uint32_t bag = (uint32_t)tti->featureVectorSampling;
    const uint32_t workStride = numRows / 2u + 2u;

    RWBUFFER(RowPartitionInfo) treeParts = partitions + slot * numRows;
    RWBUFFER(uint32_t) rowBlocks = activeRowBlocks + slot * activeRowWords;
    UKL_GLOBAL_PTR(atomic_uint) nonZeroCount = CAST_RWBUFFER(numNonZeroDirectionIndices + slot, atomic_uint);
    RWBUFFER(UpdateWorkEntry) workOut = nonZeroDirectionIndices + slot * workStride;
    ROBUFFER(uint8_t) ssi = smallSideIndexes + slot * width;
    ROBUFFER(CompactIndexedSplit) levelSplits = packedSplits + tdi->prevNumFinishedPartitions;
    ROBUFFER(PartitionInfo) pInfo = partitionInfo + slot * width;
    ROBUFFER(float) dec = decodedRows + bag * numRows * 2u;

#if RF_SIMD_W < 32u
    const uint32_t simdgroup_lane = lid0;
    UKL_LOCAL_PTR(atomic_uint) simdgroup_scratch = scratch;
    const uint32_t blockId = ukl_simdgroup_broadcast_first(gid0 / RF_SIMD_W, (uint16_t)simdgroup_lane, simdgroup_scratch);
    const uint32_t numBlocks = gsz0 / RF_SIMD_W;
    const uint32_t totalRowBlocks = (numRows + 31u) >> 5u;
    uint32_t localCount = 0u;

    for (uint32_t rowBlock = blockId;  rowBlock < totalRowBlocks;  rowBlock += numBlocks) {
        if (depth != 0u && (((rowBlocks[rowBlock >> 5u] >> (rowBlock & 31u)) & 1u) == 0u))
            continue;
        uint32_t anyAliveBlock = 0u;
        for (uint32_t sub = 0u;  sub < 32u;  sub += RF_SIMD_W) {
            uint32_t r = rowBlock * 32u + sub + simdgroup_lane;
            uint16_t storedPartition = r < numRows ? treeParts[r].num : 0u;
            uint16_t oldPartition = depth != 0u ? storedPartition
                : ((r < numRows
                    && (((reinterpretFloatAsInt(dec[2u * r]) & 0x7fffffff)
                         | (reinterpretFloatAsInt(dec[2u * r + 1u]) & 0x7fffffff)) == 0))
                   ? (uint16_t)-1 : 0u);
            uint16_t partition = oldPartition;

#if RF_HAS_WARP_SHUFFLE
            bool alive = r < numRows && partition != (uint16_t)-1;
            uint32_t aliveMask = rfSimdBallot(alive);
            if (aliveMask != 0u) {
                uint32_t firstLane = ukl_popcount((aliveMask & (0u - aliveMask)) - 1u);
                uint32_t firstP = depth == 0u ? 0u : (uint32_t)rfSimdShuffleI32((int32_t)partition, (uint16_t)firstLane);
                bool allSame = depth == 0u || (rfSimdBallot(alive && (uint32_t)partition != firstP) == 0u);
                if (allSame) {
                    int32_t iLeft  = pInfo[firstP].left;
                    int32_t iRight = pInfo[firstP].right;
                    if (iLeft == -1 || iRight == -1) {
                        if (alive) partition = (uint16_t)-1;
                    }
                    else {
                        uint32_t fv = (CAST_ROBUFFER(levelSplits + firstP, uint32_t))[1];
                        uint32_t splitFeature = fv & 0xffffu;
                        uint32_t splitValue = fv >> 16u;
                        uint32_t kind = featureIsOrdinal[splitFeature];
                        ROBUFFER(uint32_t) splitBucketData = bucketData + bucketDataOffsets[splitFeature];
                        uint32_t splitBucketBits = bucketEntryBits[splitFeature];
                        uint32_t bucketMask = (1u << splitBucketBits) - 1u;
                        ROBUFFER(uint32_t) subPtr = kind == 2u
                            ? (packedSubsets + levelSplits[firstP].subsetIdx * CATEGORY_SET_WORDS)
                            : packedSubsets;
                        if (alive) {
                            uint32_t bitNum = splitBucketBits * r;
                            uint32_t wn = bitNum >> 5u;
                            uint32_t wo = bitNum & 31u;
                            uint32_t bval = splitBucketData[wn] >> wo;
                            if (wo + splitBucketBits > 32u) {
                                bval |= splitBucketData[wn + 1u] << (32u - wo);
                            }
                            uint32_t bucket = bval & bucketMask;
                            uint32_t side = kind == 1u ? (uint32_t)(bucket >= splitValue)
                                : kind == 2u ? (uint32_t)(!inCategorySet(subPtr, (uint16_t)bucket))
                                : (uint32_t)(bucket != splitValue);
                            partition = (uint16_t)(side ? iRight : iLeft);
                        }
                    }
                }
                else if (alive) {
                    int32_t iLeft  = pInfo[partition].left;
                    int32_t iRight = pInfo[partition].right;
                    if (iLeft == -1 || iRight == -1) {
                        partition = (uint16_t)-1;
                    }
                    else {
                        uint32_t fv = (CAST_ROBUFFER(levelSplits + partition, uint32_t))[1];
                        uint32_t splitFeature = fv & 0xffffu;
                        uint32_t splitValue = fv >> 16u;
                        uint32_t kind = featureIsOrdinal[splitFeature];
                        ROBUFFER(uint32_t) splitBucketData = bucketData + bucketDataOffsets[splitFeature];
                        uint32_t splitBucketBits = bucketEntryBits[splitFeature];
                        uint32_t bitNum = splitBucketBits * r;
                        uint32_t wn = bitNum >> 5u;
                        uint32_t wo = bitNum & 31u;
                        uint32_t bval = splitBucketData[wn] >> wo;
                        if (wo + splitBucketBits > 32u) {
                            bval |= splitBucketData[wn + 1u] << (32u - wo);
                        }
                        uint32_t bucket = bval & ((1u << splitBucketBits) - 1u);
                        uint32_t side = kind == 1u ? (uint32_t)(bucket >= splitValue)
                            : kind == 2u ? (uint32_t)(!inCategorySet(packedSubsets + levelSplits[partition].subsetIdx * CATEGORY_SET_WORDS, (uint16_t)bucket))
                            : (uint32_t)(bucket != splitValue);
                        partition = (uint16_t)(side ? iRight : iLeft);
                    }
                }
            }
#else
            if (r < numRows && partition != (uint16_t)-1) {
                int32_t iLeft  = pInfo[partition].left;
                int32_t iRight = pInfo[partition].right;
                if (iLeft == -1 || iRight == -1) {
                    partition = (uint16_t)-1;
                }
                else {
                    uint32_t fv = (CAST_ROBUFFER(levelSplits + partition, uint32_t))[1];
                    uint32_t splitFeature = fv & 0xffffu;
                    uint32_t splitValue = fv >> 16u;
                    uint32_t kind = featureIsOrdinal[splitFeature];
                    ROBUFFER(uint32_t) splitBucketData = bucketData + bucketDataOffsets[splitFeature];
                    uint32_t splitBucketBits = bucketEntryBits[splitFeature];
                    uint32_t bitNum = splitBucketBits * r;
                    uint32_t wn = bitNum >> 5u;
                    uint32_t wo = bitNum & 31u;
                    uint32_t bval = splitBucketData[wn] >> wo;
                    if (wo + splitBucketBits > 32u) {
                        bval |= splitBucketData[wn + 1u] << (32u - wo);
                    }
                    uint32_t bucket = bval & ((1u << splitBucketBits) - 1u);
                    uint32_t side = kind == 1u ? (uint32_t)(bucket >= splitValue)
                        : kind == 2u ? (uint32_t)(!inCategorySet(packedSubsets + levelSplits[partition].subsetIdx * CATEGORY_SET_WORDS, (uint16_t)bucket))
                        : (uint32_t)(bucket != splitValue);
                    partition = (uint16_t)(side ? iRight : iLeft);
                }
            }
#endif

            bool direction = r < numRows && partition != oldPartition && partition != (uint16_t)-1;
            if (r < numRows && partition != storedPartition)
                treeParts[r].num = partition;

            anyAliveBlock |= ukl_simdgroup_ballot(r < numRows && partition != (uint16_t)-1, (uint16_t)simdgroup_lane, simdgroup_scratch);

            uint32_t simdDirections = ukl_simdgroup_ballot(direction, (uint16_t)simdgroup_lane, simdgroup_scratch);
            uint16_t numDirections = (uint16_t)ukl_popcount(simdDirections);
            if (numDirections != 0u) {
                uint32_t nonZeroDirectionBase = 0u;
                if (numBlocks == 1u) {
                    nonZeroDirectionBase = localCount;
                    localCount += (uint32_t)numDirections;
                }
                else {
                    if (simdgroup_lane == 0u) {
                        nonZeroDirectionBase = atom_add(nonZeroCount, (uint32_t)numDirections);
                    }
                    nonZeroDirectionBase = ukl_simdgroup_broadcast_first(nonZeroDirectionBase, (uint16_t)simdgroup_lane, simdgroup_scratch);
                }
                uint32_t n = ukl_prefix_exclusive_sum_bitmask(simdDirections, (uint16_t)simdgroup_lane);
                if (direction) {
                    uint16_t smallPartitionIndex = ssi[partition];
                    uint32_t outPos = nonZeroDirectionBase + n;
                    workOut[outPos].row = r;
                    workOut[outPos].partition = partition;
                    workOut[outPos].smallSideIndex = smallPartitionIndex;
                    workOut[outPos].decodedRow[0] = dec[2u * r];
                    workOut[outPos].decodedRow[1] = dec[2u * r + 1u];
                }
            }
        }
        if (anyAliveBlock == 0u && simdgroup_lane == 0u) {
            if (numBlocks == 1u) {
                rowBlocks[rowBlock >> 5u] &= ~(1u << (rowBlock & 31u));
            }
            else {
                rfAtomicAnd(CAST_RWBUFFER(rowBlocks + (rowBlock >> 5u), atomic_uint), ~(1u << (rowBlock & 31u)));
            }
        }
    }
    if (numBlocks == 1u && localCount != 0u && simdgroup_lane == 0u) {
        atom_add(nonZeroCount, localCount);
    }
#else
    const uint16_t simdgroup_lane = lid0 & 31u;
    const uint16_t simdgroup_num  = lid0 >> 5u;
    UKL_LOCAL_PTR(atomic_uint) simdgroup_scratch = scratch + simdgroup_num;

    for (uint32_t i = 0u;  i < numRows;  i += gsz0) {
        uint32_t r = i + gid0;
        uint32_t rowBlock = r >> 5u;
        if (depth != 0u) {
            bool blockActive = (rowBlock < (numRows + 31u) / 32u)
                && (((rowBlocks[rowBlock >> 5u] >> (rowBlock & 31u)) & 1u) != 0u);
            if (ukl_simdgroup_ballot(blockActive, simdgroup_lane, simdgroup_scratch) == 0u)
                continue;
        }

        uint16_t storedPartition = r < numRows ? treeParts[r].num : 0u;
        uint16_t oldPartition = depth != 0u ? storedPartition
            : (r < numRows && dec[2u * r] == 0.0f && dec[2u * r + 1u] == 0.0f ? (uint16_t)-1 : 0u);
        uint16_t partition = oldPartition;

        if (r < numRows && partition != (uint16_t)-1) {
            PartitionInfo info = pInfo[partition];
            if (info.left == -1 || info.right == -1) {
                partition = (uint16_t)-1;
            }
            else {
                CompactIndexedSplit sp = levelSplits[partition];
                int16_t splitFeature = sp.feature;
                uint16_t splitValue = (uint16_t)sp.value;
                uint32_t kind = featureIsOrdinal[(uint32_t)splitFeature];
                uint32_t splitBucketDataOffset = bucketDataOffsets[(uint32_t)splitFeature];
                ROBUFFER(uint32_t) splitBucketData = bucketData + splitBucketDataOffset;
                uint16_t splitBucketBits = (uint16_t)bucketEntryBits[(uint32_t)splitFeature];
                uint16_t bucket = getBucket(r, splitBucketData, 0, splitBucketBits, 0);
                uint16_t side = kind == 1u ? (bucket >= splitValue)
                    : kind == 2u ? !inCategorySet(packedSubsets + sp.subsetIdx * CATEGORY_SET_WORDS, bucket)
                    : (bucket != splitValue);
                partition = (uint16_t)(side ? info.right : info.left);
            }
        }

        bool direction = r < numRows && partition != oldPartition && partition != (uint16_t)-1;
        if (r < numRows && partition != storedPartition)
            treeParts[r].num = partition;

        uint32_t anyAlive = ukl_simdgroup_ballot(r < numRows && partition != (uint16_t)-1, simdgroup_lane, simdgroup_scratch);
        if (anyAlive == 0u && simdgroup_lane == 0u && (rowBlock * 32u) < numRows) {
            rfAtomicAnd(CAST_RWBUFFER(rowBlocks + (rowBlock >> 5u), atomic_uint), ~(1u << (rowBlock & 31u)));
        }

        uint32_t simdDirections = ukl_simdgroup_ballot(direction, simdgroup_lane, simdgroup_scratch);
        uint16_t numDirections = (uint16_t)ukl_popcount(simdDirections);
        if (numDirections == 0u)
            continue;

        uint32_t nonZeroDirectionBase = 0u;
        if (simdgroup_lane == 0u) {
            nonZeroDirectionBase = atom_add(nonZeroCount, (uint32_t)numDirections);
        }
        nonZeroDirectionBase = ukl_simdgroup_broadcast_first(nonZeroDirectionBase, simdgroup_lane, simdgroup_scratch);
        uint16_t n = (uint16_t)ukl_prefix_exclusive_sum_bitmask(simdDirections, simdgroup_lane);
        if (direction) {
            uint16_t smallPartitionIndex = ssi[partition];
            const UpdateWorkEntry work = { r, partition, smallPartitionIndex, { dec[2u * r], dec[2u * r + 1u] } };
            workOut[nonZeroDirectionBase + n] = work;
        }
    }
#endif
    SYNC_RETURN();
}

// Batched small-side bucket accumulation: marks chunkMask[smallPart] for every touched 32-bucket chunk (read-check
// before atom_or) and removes the unused 1 KB UpdateBucketsLocalState and directions buffer.
SYNC_FUNCTION(v1,void,
updateBucketsBatchImpl) (uint32_t curBatch,
                         uint32_t numRows,
                         uint32_t nf,
                         uint32_t maxNaf,
                         uint32_t maxNab,
                         uint32_t width,
                         uint32_t maskWords,
                         CONSTBUFFER(TreeTrainingInfo) treeTrainingInfo,
                         ROBUFFER(TreeDepthInfo) treeDepthInfo,
                         ROBUFFER(uint32_t) numNonZeroDirectionIndices,
                         ROBUFFER(UpdateWorkEntry) nonZeroDirectionIndices,
                         RWBUFFER(W) buckets,
                         RWBUFFER(W) wAll,
                         RWBUFFER(uint32_t) chunkMask,
                         CONSTBUFFER(uint16_t) smallSideIndexToPartition,
                         ROBUFFER(uint32_t) bucketData,
                         ROBUFFER(uint32_t) bucketDataOffsets,
                         ROBUFFER(uint32_t) bucketNumbers,
                         ROBUFFER(uint32_t) bucketEntryBits,
                         ROBUFFER(uint32_t) activeFeatureList,
                         RWLOCAL(W) wLocal,
                         uint32_t maxLocalBuckets,
                         uint32_t fidxPlus1,
                         uint16_t lid0, uint16_t lsz0,
                         uint32_t gid0, uint32_t gsz0,
                         uint32_t slot)
{
    if (slot >= curBatch)
        SYNC_RETURN();
    ROBUFFER(TreeDepthInfo) tdi = treeDepthInfo + slot;
    if (tdi->status != 0u || tdi->numActivePartitions == 0u)
        SYNC_RETURN();
    CONSTBUFFER(TreeTrainingInfo) tti = treeTrainingInfo + slot;
    if (fidxPlus1 > (uint32_t)tti->numActiveFeatures)
        SYNC_RETURN();

    const uint32_t numNonZero = numNonZeroDirectionIndices[slot];
    if (numNonZero == 0u)
        SYNC_RETURN();

    const int32_t fidx = (int32_t)fidxPlus1 - 1;
    const uint32_t numActivePartitions = tdi->numActivePartitions;
    const uint32_t numActiveBuckets = tti->numActiveBuckets;
    const uint32_t workStride = numRows / 2u + 2u;

    ROBUFFER(UpdateWorkEntry) workIn = nonZeroDirectionIndices + slot * workStride;
    RWBUFFER(W) treeBuckets = buckets + slot * width * maxNab;
    RWBUFFER(W) treeWAll = wAll + slot * width;
    RWBUFFER(uint32_t) treeMask = chunkMask + slot * width * maskWords;
    CONSTBUFFER(uint16_t) ssi2p = smallSideIndexToPartition + slot * 256u;
    ROBUFFER(uint32_t) bn = bucketNumbers + slot * (nf + 1u);
    ROBUFFER(uint32_t) afl = activeFeatureList + slot * maxNaf;

    uint32_t bucketStart = 0u;
    uint32_t numBucketsPerPartition = 1u;
    uint16_t bucketBits = 0u;
    ROBUFFER(uint32_t) fBucketData = bucketData;
    RWBUFFER(W) wGlobal = treeWAll;

    if (fidx >= 0) {
        uint32_t f = afl[fidx];
        bucketStart = bn[f];
        numBucketsPerPartition = bn[f + 1u] - bucketStart;
        bucketBits = (uint16_t)bucketEntryBits[f];
        fBucketData = bucketData + bucketDataOffsets[f];
        wGlobal = treeBuckets + bucketStart;
    }

    const uint32_t maxLocalPartitions = min(min(254u, (numActivePartitions + 1u) / 2u), maxLocalBuckets / max(1u, numBucketsPerPartition));
    const uint32_t numLocalBuckets = maxLocalPartitions * numBucketsPerPartition;
    const W wZero = W_INIT;
    for (uint32_t b = lid0;  b < numLocalBuckets;  b += lsz0) {
        wLocal[b] = wZero;
    }
    ukl_threadgroup_barrier();

    for (uint32_t i = gid0;  i < numNonZero;  i += gsz0) {
        const UpdateWorkEntry work = workIn[i];
        const uint32_t r = work.row;
        const uint16_t partition = work.partition;
        const uint16_t smallPartitionIndex = work.smallSideIndex;
        const float wFalse = work.decodedRow[0];
        const float wTrue = work.decodedRow[1];

        uint32_t toBucketLocal;
        uint32_t toBucketGlobal;
        uint32_t bucket = 0u;
        if (fidx < 0) {
            toBucketLocal = (smallPartitionIndex == 255u) ? 0xffffffffu : (uint32_t)(smallPartitionIndex - 1u);
            toBucketGlobal = partition;
        }
        else {
            bucket = getBucket(r, fBucketData, 0, bucketBits, 0);
            toBucketGlobal = (uint32_t)partition * numActiveBuckets + bucket;
            toBucketLocal = (smallPartitionIndex == 255u)
                ? 0xffffffffu
                : ((uint32_t)(smallPartitionIndex - 1u) * numBucketsPerPartition + bucket);
        }

        if (toBucketLocal < numLocalBuckets) {
            addRowLocal(&wLocal[toBucketLocal], wFalse, wTrue);
        }
        else {
            addRowGlobal(&wGlobal[toBucketGlobal], wFalse, wTrue);
            if (fidx >= 0) {
                uint32_t c = (bucketStart + bucket) >> 5u;
                uint32_t mWord = c >> 5u;
                uint32_t mBit = 1u << (c & 31u);
                RWBUFFER(uint32_t) pMask = treeMask + (uint32_t)partition * maskWords;
                if ((pMask[mWord] & mBit) == 0u)
                    atom_or(CAST_RWBUFFER(pMask + mWord, atomic_uint), mBit);
            }
        }
    }

    ukl_threadgroup_barrier();

    for (uint32_t b = lid0;  b < numLocalBuckets;  b += lsz0) {
        if (wLocal[b].count != 0) {
            if (fidx < 0) {
                uint32_t part = (uint32_t)ssi2p[b + 1u];
                incrementWOut(&wGlobal[part], &wLocal[b]);
            }
            else {
                uint32_t localPart = b / numBucketsPerPartition;
                uint32_t bucket = b % numBucketsPerPartition;
                uint32_t part = (uint32_t)ssi2p[localPart + 1u];
                incrementWOut(&wGlobal[part * numActiveBuckets + bucket], &wLocal[b]);
                uint32_t c = (bucketStart + bucket) >> 5u;
                uint32_t mWord = c >> 5u;
                uint32_t mBit = 1u << (c & 31u);
                RWBUFFER(uint32_t) pMask = treeMask + part * maskWords;
                if ((pMask[mWord] & mBit) == 0u)
                    atom_or(CAST_RWBUFFER(pMask + mWord, atomic_uint), mBit);
            }
        }
    }
    SYNC_RETURN();
}

// Compact fixupBuckets over ONLY active small-side partitions (continuingParts / continuingParents), skipping
// empty 32-bucket chunks via chunkMask[smallPart] and skipping big-side RMW whenever sw.count == 0.
UKL_FUNCTION(v1,void,
fixupBucketsBatchImpl) (uint32_t curBatch,
                        uint32_t maxNab,
                        uint32_t width,
                        uint32_t maskWords,
                        CONSTBUFFER(TreeTrainingInfo) treeTrainingInfo,
                        ROBUFFER(TreeDepthInfo) treeDepthInfo,
                        ROBUFFER(uint16_t) continuingParts,
                        ROBUFFER(uint16_t) continuingParents,
                        ROBUFFER(uint32_t) treeNumContinuing,
                        RWBUFFER(W) buckets,
                        RWBUFFER(W) wAll,
                        ROBUFFER(uint32_t) chunkMask,
                        uint32_t bucket,
                        uint32_t partWorkerId, uint32_t partWorkerSize,
                        uint32_t slot)
{
    if (slot >= curBatch)
        return;
    ROBUFFER(TreeDepthInfo) tdi = treeDepthInfo + slot;
    if (tdi->status != 0u || tdi->numActivePartitions == 0u)
        return;
    const uint32_t nCont = treeNumContinuing[slot];
    if (nCont == 0u)
        return;
    const uint32_t nab = treeTrainingInfo[slot].numActiveBuckets;
    if (bucket >= nab)
        return;

    RWBUFFER(W) treeBuckets = buckets + slot * width * maxNab;
    RWBUFFER(W) treeWAll = wAll + slot * width;
    ROBUFFER(uint32_t) treeMask = chunkMask + slot * width * maskWords;
    ROBUFFER(uint16_t) contParts = continuingParts + slot * width;
    ROBUFFER(uint16_t) contParents = continuingParents + slot * width;

    const uint32_t c = bucket >> 5u;
    const uint32_t mWord = c >> 5u;
    const uint32_t mBit = 1u << (c & 31u);

    for (uint32_t k = partWorkerId;  k < nCont;  k += partWorkerSize) {
        uint32_t smallPart = (uint32_t)contParts[k];
        uint32_t bigPart = (uint32_t)contParents[k];
        if (bucket == 0u) {
            W swAll = treeWAll[smallPart];
            treeWAll[bigPart].vals[0] -= swAll.vals[0];
            treeWAll[bigPart].vals[1] -= swAll.vals[1];
            treeWAll[bigPart].count   -= swAll.count;
        }
        if ((treeMask[smallPart * maskWords + mWord] & mBit) == 0u)
            continue;
        W sw = treeBuckets[smallPart * nab + bucket];
        if (sw.count != 0) {
            RWBUFFER(W) bw = treeBuckets + bigPart * nab + bucket;
            bw->vals[0] -= sw.vals[0];
            bw->vals[1] -= sw.vals[1];
            bw->count   -= sw.count;
        }
    }
}

UKL_FUNCTION(v1,void,
copyContinuationBatchImpl) (uint32_t curBatch,
                            uint32_t numRows,
                            uint32_t width,
                            uint32_t treeMaxDepth,
                            ROBUFFER(TreeDepthInfo) treeDepthInfo,
                            ROBUFFER(RowPartitionInfo) partitionsIn,
                            ROBUFFER(W) wAllIn,
                            ROBUFFER(PartitionIndex) partitionIndexesIn,
                            RWBUFFER(RowPartitionInfo) partitionsOut,
                            RWBUFFER(W) wAllOut,
                            RWBUFFER(PartitionIndex) partitionIndexesOut,
                            uint32_t i,
                            uint32_t slot)
{
    if (slot >= curBatch)
        return;
    ROBUFFER(TreeDepthInfo) tdi = treeDepthInfo + slot;
    uint32_t nap = tdi->numActivePartitions;
    if (nap == 0u)
        return;
    if (tdi->status != TREE_DEPTH_STATUS_STOPPED && tdi->depth >= treeMaxDepth)
        return;
    if (i < numRows) {
        partitionsOut[slot * numRows + i] = partitionsIn[slot * numRows + i];
    }
    if (i < nap) {
        wAllOut[slot * width + i] = wAllIn[slot * width + i];
        partitionIndexesOut[slot * width + i] = partitionIndexesIn[slot * width + i];
    }
}

#if defined(UKL_METAL)
static inline float rfExactDivF32(float a, float b) { return metal::precise::divide(a, b); }
#else
static inline float rfExactDivF32(float a, float b) { return a / b; }
#endif

UKL_FUNCTION(v1,bool,
rfIsValidFlatSplit) (CompactIndexedSplit s)
{
    if (s.index == 0u || s.feature < 0 || s.value < 0)
        return false;
    if (s.left.count + s.right.count == 0)
        return false;
    if ((s.left.vals[0] + s.right.vals[0]) == 0 || (s.left.vals[1] + s.right.vals[1]) == 0)
        return false;
    return true;
}

// GPU FlatTree builder Phase 1: 1 threadgroup (1 thread) per tree -> full SM/core parallelism across all trees,
// zero warp divergence, and the 32-entry preorder stack lives in fast shared memory (zero DRAM stack spill).
UKL_FUNCTION(v1,void,
countFlatTreesBatchImpl) (uint32_t totalTrees,
                          uint32_t levels,
                          uint32_t treeMaxDepth,
                          ROBUFFER(uint32_t) flatColsMeta,
                          ROBUFFER(TreeDepthInfo) allTreeDepthInfo,
                          ROBUFFER(LevelSplitRange) levelRanges,
                          ROBUFFER(CompactIndexedSplit) packedSplits,
                          ROBUFFER(SplitChildren) splitChildren,
                          RWBUFFER(FlatTreeMeta) flatMeta,
                          RWLOCAL(uint32_t) sPos,
                          RWLOCAL(uint8_t) sDepth,
                          RWLOCAL(uint8_t) sStage,
                          uint32_t t)
{
    if (t >= totalTrees)
        return;
    TreeDepthInfo tdi = allTreeDepthInfo[t];
    FlatTreeMeta m = { 0u, 0u, 0u, 0u, 0u, 0u, 0, 0u };
    bool needsCont = (tdi.status != 0u) || (tdi.depth < treeMaxDepth && tdi.numActivePartitions > 0u) || (tdi.depth > 31u);
    if (!needsCont) {
        ROBUFFER(LevelSplitRange) tRanges = levelRanges + t * levels;
        uint32_t tDepth = tdi.depth;
        bool hasRoot = (tDepth > 0u && tRanges[0].count > 0u && rfIsValidFlatSplit(packedSplits[tRanges[0].offset]));
        if (!hasRoot) {
            m.leafCount = 1u;
            m.depthFlags = 0x80000000u;
        }
        else {
            uint32_t sp = 1u;
            sPos[0] = tRanges[0].offset;
            sDepth[0] = 0u;
            sStage[0] = 0u;
            uint32_t nNodes = 0u;
            uint32_t nLeaves = 0u;
            uint32_t nSubsets = 0u;
            uint32_t maxD = 0u;
            bool ok = true;
            while (sp > 0u) {
                uint32_t top = sp - 1u;
                uint32_t pos = sPos[top];
                uint32_t dep = (uint32_t)sDepth[top];
                uint8_t st = sStage[top];
                if (st == 0u) {
                    CompactIndexedSplit s = packedSplits[pos];
                    uint32_t meta = flatColsMeta[(uint32_t)s.feature];
                    if ((meta & 0xffffu) == 0xffffu) {
                        ok = false;
                        break;
                    }
                    nNodes++;
                    if (((meta >> 24u) & 0xffu) == 2u)
                        nSubsets++;
                    sStage[top] = 1u;
                    SplitChildren ch = splitChildren[pos];
                    bool pushLeft = false;
                    uint32_t leftPos = 0u;
                    if (dep + 1u < tDepth && ch.leftSlot >= 0) {
                        LevelSplitRange nr = tRanges[dep + 1u];
                        if ((uint32_t)ch.leftSlot < nr.count) {
                            leftPos = nr.offset + (uint32_t)ch.leftSlot;
                            pushLeft = rfIsValidFlatSplit(packedSplits[leftPos]);
                        }
                    }
                    if (pushLeft) {
                        sPos[sp] = leftPos;
                        sDepth[sp] = (uint8_t)(dep + 1u);
                        sStage[sp] = 0u;
                        sp++;
                    }
                    else {
                        nLeaves++;
                        if (dep + 1u > maxD) maxD = dep + 1u;
                    }
                }
                else if (st == 1u) {
                    sStage[top] = 2u;
                    SplitChildren ch = splitChildren[pos];
                    bool pushRight = false;
                    uint32_t rightPos = 0u;
                    if (dep + 1u < tDepth && ch.rightSlot >= 0) {
                        LevelSplitRange nr = tRanges[dep + 1u];
                        if ((uint32_t)ch.rightSlot < nr.count) {
                            rightPos = nr.offset + (uint32_t)ch.rightSlot;
                            pushRight = rfIsValidFlatSplit(packedSplits[rightPos]);
                        }
                    }
                    if (pushRight) {
                        sPos[sp] = rightPos;
                        sDepth[sp] = (uint8_t)(dep + 1u);
                        sStage[sp] = 0u;
                        sp++;
                    }
                    else {
                        nLeaves++;
                        if (dep + 1u > maxD) maxD = dep + 1u;
                    }
                }
                else {
                    sp--;
                }
            }
            if (ok) {
                m.nodeCount = nNodes;
                m.leafCount = nLeaves;
                m.subsetCount = nSubsets;
                m.depthFlags = 0x80000000u | maxD;
            }
        }
    }
    flatMeta[t] = m;
}

// GPU FlatTree builder Phase 2: 1-thread exclusive prefix sum across trees (100-200 trees takes ~1 us).
UKL_FUNCTION(v1,void,
scanFlatTreesImpl) (uint32_t totalTrees,
                    RWBUFFER(FlatTreeMeta) flatMeta,
                    uint32_t gid0)
{
    if (gid0 != 0u)
        return;
    uint32_t nOff = 0u;
    uint32_t lOff = 0u;
    uint32_t sOff = 0u;
    for (uint32_t t = 0u;  t < totalTrees;  ++t) {
        flatMeta[t].nodeOffset = nOff;
        flatMeta[t].leafOffset = lOff;
        flatMeta[t].subsetOffset = sOff;
        nOff += flatMeta[t].nodeCount;
        lOff += flatMeta[t].leafCount;
        sOff += flatMeta[t].subsetCount;
    }
}

// GPU FlatTree builder Phase 3: 1 threadgroup (1 thread) per tree -> emits bit-exact preorder PredictNode[],
// leaf_preds[], subsets[], and forest-relative roots[] in parallel across all SMs/cores using shared memory stack.
UKL_FUNCTION(v1,void,
emitFlatTreesBatchImpl) (uint32_t totalTrees,
                         uint32_t treesPerForest,
                         uint32_t levels,
                         ROBUFFER(uint32_t) flatColsMeta,
                         ROBUFFER(TreeDepthInfo) allTreeDepthInfo,
                         ROBUFFER(W) allRootWAll,
                         ROBUFFER(LevelSplitRange) levelRanges,
                         ROBUFFER(CompactIndexedSplit) packedSplits,
                         ROBUFFER(uint32_t) packedSubsets,
                         ROBUFFER(SplitChildren) splitChildren,
                         RWBUFFER(FlatTreeMeta) flatMeta,
                         RWBUFFER(PredictNode) flatNodes,
                         RWBUFFER(float) flatLeafPreds,
                         RWBUFFER(uint32_t) flatSubsets,
                         RWLOCAL(uint32_t) sPos,
                         RWLOCAL(uint32_t) sNode,
                         RWLOCAL(uint8_t) sDepth,
                         RWLOCAL(uint8_t) sStage,
                         uint32_t t)
{
    if (t >= totalTrees)
        return;
    FlatTreeMeta m = flatMeta[t];
    if ((m.depthFlags & 0x80000000u) == 0u)
        return;
    const float inv2p30 = 9.31322574615478515625e-10f; // 2^-30
    uint32_t forestStartTree = (t / treesPerForest) * treesPerForest;
    uint32_t fNodeBase = flatMeta[forestStartTree].nodeOffset;
    uint32_t fLeafBase = flatMeta[forestStartTree].leafOffset;
    uint32_t fSubBase = flatMeta[forestStartTree].subsetOffset;

    uint32_t relNodeBase = m.nodeOffset - fNodeBase;
    uint32_t relLeafBase = m.leafOffset - fLeafBase;
    uint32_t relSubBase = m.subsetOffset - fSubBase;

    if (m.nodeCount == 0u) {
        W rw = allRootWAll[t];
        float v0 = (float)rw.vals[0] * inv2p30;
        float v1 = (float)rw.vals[1] * inv2p30;
        float tot = v0 + v1;
        flatLeafPreds[m.leafOffset * 2u] = rfExactDivF32(v0, tot);
        flatLeafPreds[m.leafOffset * 2u + 1u] = rfExactDivF32(v1, tot);
        flatMeta[t].root = -(int32_t)relLeafBase - 1;
        return;
    }

    TreeDepthInfo tdi = allTreeDepthInfo[t];
    ROBUFFER(LevelSplitRange) tRanges = levelRanges + t * levels;
    uint32_t tDepth = tdi.depth;

    uint32_t sp = 1u;
    sPos[0] = tRanges[0].offset;
    sNode[0] = 0u;
    sDepth[0] = 0u;
    sStage[0] = 0u;
    uint32_t nodeCur = 0u;
    uint32_t leafCur = 0u;
    uint32_t subCur = 0u;
    int32_t treeRoot = 0;

    while (sp > 0u) {
        uint32_t top = sp - 1u;
        uint32_t pos = sPos[top];
        uint32_t dep = (uint32_t)sDepth[top];
        uint8_t st = sStage[top];
        if (st == 0u) {
            CompactIndexedSplit s = packedSplits[pos];
            uint32_t meta = flatColsMeta[(uint32_t)s.feature];
            uint16_t col = (uint16_t)(meta & 0xffffu);
            uint8_t bits = (uint8_t)((meta >> 16u) & 0xffu);
            uint8_t kind = (uint8_t)((meta >> 24u) & 0xffu);
            uint32_t splitBucket = (uint32_t)s.value;
            if (kind == 2u) {
                splitBucket = relSubBase + subCur;
                uint32_t dstOff = (m.subsetOffset + subCur) * CATEGORY_SET_WORDS;
                uint32_t srcOff = s.subsetIdx * CATEGORY_SET_WORDS;
                for (uint32_t w = 0u;  w < CATEGORY_SET_WORDS;  ++w)
                    flatSubsets[dstOff + w] = packedSubsets[srcOff + w];
                subCur++;
            }
            uint32_t myLocal = nodeCur++;
            uint32_t myGlobal = m.nodeOffset + myLocal;
            int32_t myRel = (int32_t)(relNodeBase + myLocal);
            PredictNode pn = { col, bits, kind, splitBucket, 0, 0 };
            flatNodes[myGlobal] = pn;
            sNode[top] = myGlobal;
            if (sp == 1u) {
                treeRoot = myRel;
            }
            else {
                uint32_t pGlobal = sNode[top - 1u];
                if (sStage[top - 1u] == 1u)
                    flatNodes[pGlobal].childTrue = myRel;
                else
                    flatNodes[pGlobal].childFalse = myRel;
            }
            sStage[top] = 1u;
            SplitChildren ch = splitChildren[pos];
            bool pushLeft = false;
            uint32_t leftPos = 0u;
            if (dep + 1u < tDepth && ch.leftSlot >= 0) {
                LevelSplitRange nr = tRanges[dep + 1u];
                if ((uint32_t)ch.leftSlot < nr.count) {
                    leftPos = nr.offset + (uint32_t)ch.leftSlot;
                    pushLeft = rfIsValidFlatSplit(packedSplits[leftPos]);
                }
            }
            if (pushLeft) {
                sPos[sp] = leftPos;
                sNode[sp] = 0u;
                sDepth[sp] = (uint8_t)(dep + 1u);
                sStage[sp] = 0u;
                sp++;
            }
            else {
                uint32_t lLocal = leafCur++;
                uint32_t lGlobal = m.leafOffset + lLocal;
                float v0 = (float)s.left.vals[0] * inv2p30;
                float v1 = (float)s.left.vals[1] * inv2p30;
                float tot = v0 + v1;
                flatLeafPreds[lGlobal * 2u] = rfExactDivF32(v0, tot);
                flatLeafPreds[lGlobal * 2u + 1u] = rfExactDivF32(v1, tot);
                flatNodes[myGlobal].childTrue = -(int32_t)(relLeafBase + lLocal) - 1;
            }
        }
        else if (st == 1u) {
            CompactIndexedSplit s = packedSplits[pos];
            uint32_t myGlobal = sNode[top];
            sStage[top] = 2u;
            SplitChildren ch = splitChildren[pos];
            bool pushRight = false;
            uint32_t rightPos = 0u;
            if (dep + 1u < tDepth && ch.rightSlot >= 0) {
                LevelSplitRange nr = tRanges[dep + 1u];
                if ((uint32_t)ch.rightSlot < nr.count) {
                    rightPos = nr.offset + (uint32_t)ch.rightSlot;
                    pushRight = rfIsValidFlatSplit(packedSplits[rightPos]);
                }
            }
            if (pushRight) {
                sPos[sp] = rightPos;
                sNode[sp] = 0u;
                sDepth[sp] = (uint8_t)(dep + 1u);
                sStage[sp] = 0u;
                sp++;
            }
            else {
                uint32_t lLocal = leafCur++;
                uint32_t lGlobal = m.leafOffset + lLocal;
                float v0 = (float)s.right.vals[0] * inv2p30;
                float v1 = (float)s.right.vals[1] * inv2p30;
                float tot = v0 + v1;
                flatLeafPreds[lGlobal * 2u] = rfExactDivF32(v0, tot);
                flatLeafPreds[lGlobal * 2u + 1u] = rfExactDivF32(v1, tot);
                flatNodes[myGlobal].childFalse = -(int32_t)(relLeafBase + lLocal) - 1;
            }
        }
        else {
            sp--;
        }
    }
    flatMeta[t].root = treeRoot;
}
