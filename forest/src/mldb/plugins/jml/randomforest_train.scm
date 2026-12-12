;; A tree's levels of training on the device (decision 0731), in Scheme: the splits of every active partition, the
;; best of them, and, below the last level, the partitions renumbered, the small sides' buckets cleared, the rows
;; moved to their new partitions, the small sides' buckets accumulated and the big sides' made by subtraction. The
;; last level only searches its splits.
;;
;; Each launch is a call of its kernel (randomforest_kernels_ukl.h). It names the buffers it writes (`#:row value`:
;; the kernel's row, then the program's name passed to it), and `...` binds each of its other rows by its name: the
;; parameter spelled as the row, or in Scheme's spelling (`#:wAll` is `w-all`), each scalar its rows use alike. The
;; checker holds every call to the kernel's rows; the tuneables keep their defaults.
(define (train-levels levels num-rows num-active-features num-active-buckets
                      tree-training-info tree-depth-info
                      bucket-numbers active-feature-list feature-is-ordinal
                      bucket-data bucket-data-offsets bucket-entry-bits decoded-rows
                      buckets w-all feature-partition-splits all-partition-splits
                      partition-indexes partition-info small-side-indexes small-side-index-to-partition
                      partitions directions non-zero-direction-indices num-non-zero-direction-indices)
  (do ((d 0 (+ d 1)))
      ((= d levels))
    (getPartitionSplitsKernel #:featurePartitionSplits feature-partition-splits ...)
    (bestPartitionSplitKernel #:allPartitionSplits all-partition-splits ...)
    (when (< d (- levels 1))
      (assignPartitionNumbersKernel
        #:treeDepthInfo tree-depth-info #:partitionIndexes partition-indexes #:partitionInfo partition-info
        #:smallSideIndexes small-side-indexes #:smallSideIndexToPartition small-side-index-to-partition ...)
      (clearBucketsKernel #:buckets buckets #:wAll w-all #:numNonZeroDirectionIndices num-non-zero-direction-indices ...)
      (updatePartitionNumbersKernel
        #:partitions partitions #:directions directions
        #:numNonZeroDirectionIndices num-non-zero-direction-indices #:nonZeroDirectionIndices non-zero-direction-indices ...)
      (updateBucketsKernel
        #:directions directions #:nonZeroDirectionIndices non-zero-direction-indices #:buckets buckets #:wAll w-all ...)
      (fixupBucketsKernel #:buckets buckets #:wAll w-all ...))))

;; Full outer forest training loop in UglyCL: draws all bags on the device (when draw-bags > 0), loops over batches
;; of trees in lockstep, initializes each batch on the device, accumulates root histograms, runs the depth loop with
;; 0-shared-mem warp-shuffle ordinal split search (+ dedicated subset kernel only for CART subset features), fused
;; bestSplitAndAssignBatchKernel, optional device-driven dynamic partition grids + early termination via batch-state,
;; and copies continuation state out only for trees that actually stopped early or need deeper host continuation.
;; All working AND output buffers live as UglyCL `(buffer ...)` declarations so KeptRooms reuses their GPU pages
;; across trainings with zero per-call allocation or page-fault overhead.
(define (train-forest
          num-bags bags-per-forest total-trees trees-per-forest batch-size num-batches levels tree-max-depth
          num-rows nf max-naf max-sub-naf max-nab width mask-words active-row-words init-len
          max-packed-splits max-packed-subsets build-flat
          draw-bags has-subsets continues depth-continues use-dynamic-grid simd-w assign-threads upn-threads upn-blocks clear-block clear-threads
          seed-base keep24 sample scale
          base-rows decoded-rows
          bucket-data bucket-data-offsets bucket-entry-bits feature-is-ordinal flat-cols-meta
          all-tree-training-info all-bucket-numbers all-active-feature-list all-subset-fidx host-init-w-all)
  (word batch-state BatchState)
  (word forest-cursors ForestCursors)
  ;; Per-batch working buffers (reused across batches and across trainings via KeptRooms).
  (buffer buckets W32 #:count (* batch-size width max-nab))
  (buffer w-all W32 #:count (* batch-size width))
  (buffer chunk-mask uint32_t #:count (* batch-size width mask-words))
  (buffer active-row-blocks uint32_t #:count (* batch-size active-row-words))
  (buffer feature-partition-splits CompactPartitionSplit #:count (* batch-size width max-naf))
  (buffer feature-subsets uint32_t #:count (+ 16 (* has-subsets batch-size width max-sub-naf 16)))
  (buffer partition-indexes PartitionIndex #:count (* batch-size width))
  (buffer partition-info PartitionInfo #:count (* batch-size width))
  (buffer small-side-indexes uint8_t #:count (* batch-size width))
  (buffer small-side-index-to-partition uint16_t #:count (* batch-size 256))
  (buffer continuing-parts uint16_t #:count (* batch-size width))
  (buffer continuing-parents uint16_t #:count (* batch-size width))
  (buffer tree-num-continuing uint32_t #:count batch-size)
  (buffer partitions RowPartitionInfo #:count (* batch-size num-rows))
  (buffer non-zero-direction-indices UpdateWorkEntry #:count (* batch-size (+ (quotient num-rows 2) 2)))
  (buffer num-non-zero-direction-indices uint32_t #:count batch-size)
  ;; Forest output and continuation buffers (packed contiguously via forest-cursors; persisted in KeptRooms).
  (buffer packed-splits CompactIndexedSplit #:count max-packed-splits)
  (buffer packed-subsets uint32_t #:count (+ 16 (* has-subsets max-packed-subsets 16)))
  (buffer split-children SplitChildren #:count max-packed-splits)
  (buffer level-ranges LevelSplitRange #:count (* total-trees levels))
  (buffer all-tree-depth-info TreeDepthInfo #:count total-trees)
  (buffer all-root-w-all W32 #:count total-trees)
  (buffer flat-meta FlatTreeMeta #:count (+ 1 (* build-flat total-trees)))
  (buffer flat-nodes PredictNode #:count (+ 1 (* build-flat max-packed-splits)))
  (buffer flat-leaf-preds float #:count (+ 2 (* build-flat (+ max-packed-splits total-trees) 2)))
  (buffer flat-subsets uint32_t #:count (+ 16 (* build-flat has-subsets max-packed-subsets 16)))
  (buffer cont-partitions RowPartitionInfo #:count (+ 1 (* continues total-trees num-rows)))
  (buffer cont-w-all W32 #:count (+ 1 (* continues total-trees width)))
  (buffer cont-partition-indexes PartitionIndex #:count (+ 1 (* continues total-trees width)))

  ;; Draw all bags' row weights on the device in one launch (BagDraw::Device).
  (when (> draw-bags 0)
    (bagRowsBatchKernel
      #:numRows num-rows #:numBags num-bags #:bagsPerForest bags-per-forest #:seedBase seed-base
      #:keep24 keep24 #:sample sample #:scale scale
      #:baseRows base-rows #:decodedRows decoded-rows))

  ;; Outer loop over batches of trees trained simultaneously in lockstep.
  (do ((b 0 (+ b 1)))
      ((= b num-batches))
    ;; Initialize root buckets, chunkMask, activeRowBlocks, wAll[0], treeDepthInfo[slot], rootWAll[slot],
    ;; batch-state, and (on batch 0) forest-cursors on the device.
    (initBatchTreesKernel
      #:curBatch (min batch-size (- total-trees (* b batch-size)))
      #:batchIndex b #:maxNab max-nab #:width width
      #:maskWords mask-words #:activeRowWords active-row-words #:initLen init-len #:drawBags draw-bags
      #:treeTrainingInfo (slice all-tree-training-info (* b batch-size))
      #:hostInitWAll (slice host-init-w-all (* b batch-size))
      #:buckets buckets #:wAll w-all
      #:chunkMask chunk-mask #:activeRowBlocks active-row-blocks #:treeNumContinuing tree-num-continuing
      #:treeDepthInfo (slice all-tree-depth-info (* b batch-size))
      #:rootWAll (slice all-root-w-all (* b batch-size))
      #:batchState batch-state #:forestCursors forest-cursors)

    ;; Accumulate root bucket histograms for every tree in the batch in one launch.
    (testFeatureBatchKernel
      #:curBatch (min batch-size (- total-trees (* b batch-size)))
      #:numRows num-rows #:nf nf #:maxNaf max-naf #:maxNab max-nab #:width width
      #:blocksPerGrid (max 4 (min 32 (quotient 128 (min batch-size (- total-trees (* b batch-size))))))
      #:treeTrainingInfo (slice all-tree-training-info (* b batch-size))
      #:decodedRows decoded-rows
      #:bucketData bucket-data #:bucketDataOffsets bucket-data-offsets
      #:bucketNumbers (slice all-bucket-numbers (* b batch-size (+ nf 1)))
      #:bucketEntryBits bucket-entry-bits
      #:activeFeatureList (slice all-active-feature-list (* b batch-size max-naf))
      #:buckets buckets)

    ;; Sum root wAll on the device when bags were drawn on the device.
    (when (> draw-bags 0)
      (rootWeightsBatchKernel
        #:curBatch (min batch-size (- total-trees (* b batch-size)))
        #:nf nf #:maxNaf max-naf #:maxNab max-nab #:width width
        #:bucketNumbers (slice all-bucket-numbers (* b batch-size (+ nf 1)))
        #:activeFeatureList (slice all-active-feature-list (* b batch-size max-naf))
        #:buckets buckets #:wAll w-all
        #:rootWAll (slice all-root-w-all (* b batch-size))))

    ;; Inner depth loop across all trees in the batch.
    (if (= use-dynamic-grid 0)
      ;; Direct host-bounded launch path: zero uglycl_gate / indirect overhead, static depth-bounded grids.
      (do ((d 0 (+ d 1)))
          ((= d levels))
        (getPartitionSplitsOrdinalBatchKernel
          #:curBatch (min batch-size (- total-trees (* b batch-size)))
          #:nf nf #:maxNaf max-naf #:maxNab max-nab #:width width #:maskWords mask-words
          #:maxPartitions (min (shl 1 (min d 16)) width)
          #:ordinalThreads simd-w
          #:treeTrainingInfo (slice all-tree-training-info (* b batch-size))
          #:bucketNumbers (slice all-bucket-numbers (* b batch-size (+ nf 1)))
          #:activeFeatureList (slice all-active-feature-list (* b batch-size max-naf))
          #:featureIsOrdinal feature-is-ordinal
          #:buckets buckets #:wAll w-all #:chunkMask chunk-mask
          #:featurePartitionSplits feature-partition-splits
          #:treeDepthInfo (slice all-tree-depth-info (* b batch-size))
          #:batchState batch-state)

        (when (> has-subsets 0)
          (getPartitionSplitsSubsetBatchKernel
            #:curBatch (min batch-size (- total-trees (* b batch-size)))
            #:nf nf #:maxNaf max-naf #:maxSubNaf max-sub-naf #:maxNab max-nab #:width width
            #:maxPartitions (min (shl 1 (min d 16)) width)
            #:subsetThreads simd-w
            #:treeTrainingInfo (slice all-tree-training-info (* b batch-size))
            #:bucketNumbers (slice all-bucket-numbers (* b batch-size (+ nf 1)))
            #:activeFeatureList (slice all-active-feature-list (* b batch-size max-naf))
            #:subsetFeatureFidx (slice all-subset-fidx (* b batch-size max-sub-naf))
            #:featureIsOrdinal feature-is-ordinal
            #:buckets buckets #:wAll w-all
            #:featurePartitionSplits feature-partition-splits #:featureSubsets feature-subsets
            #:treeDepthInfo (slice all-tree-depth-info (* b batch-size))))

        (bestSplitAndAssignBatchKernel
          #:curBatch (min batch-size (- total-trees (* b batch-size)))
          #:batchTreeOffset (* b batch-size) #:levels levels
          #:maxNaf max-naf #:maxSubNaf max-sub-naf #:width width #:doAssign 1 #:hasSubsets has-subsets
          #:assignThreads assign-threads
          #:treeTrainingInfo (slice all-tree-training-info (* b batch-size))
          #:subsetFeatureFidx (slice all-subset-fidx (* b batch-size max-sub-naf))
          #:featureIsOrdinal feature-is-ordinal
          #:treeDepthInfo (slice all-tree-depth-info (* b batch-size))
          #:featurePartitionSplits feature-partition-splits #:featureSubsets feature-subsets
          #:partitionIndexes partition-indexes
          #:packedSplits packed-splits #:packedSubsets packed-subsets
          #:splitChildren split-children #:levelRanges level-ranges
          #:partitionInfo partition-info
          #:smallSideIndexes small-side-indexes
          #:smallSideIndexToPartition small-side-index-to-partition
          #:continuingParts continuing-parts #:continuingParents continuing-parents
          #:treeNumContinuing tree-num-continuing
          #:batchState batch-state #:forestCursors forest-cursors)

        (when (or (< d (- levels 1)) (> depth-continues 0))
          (clearBucketsBatchKernel
            #:curBatch (min batch-size (- total-trees (* b batch-size)))
            #:maxNab max-nab #:width width #:maskWords mask-words
            #:maxPartitions (max 1 (min (shl 1 (min d 16)) (quotient width 2)))
            #:gridBlockSize clear-block
            #:clearThreads clear-threads
            #:treeTrainingInfo (slice all-tree-training-info (* b batch-size))
            #:treeDepthInfo (slice all-tree-depth-info (* b batch-size))
            #:continuingParts continuing-parts #:treeNumContinuing tree-num-continuing
            #:buckets buckets #:wAll w-all #:chunkMask chunk-mask
            #:numNonZeroDirectionIndices num-non-zero-direction-indices)

          (updatePartitionNumbersBatchKernel
            #:curBatch (min batch-size (- total-trees (* b batch-size)))
            #:numRows num-rows #:nf nf #:width width #:activeRowWords active-row-words
            #:threadsPerBlock upn-threads
            #:blocksPerGrid upn-blocks
            #:treeTrainingInfo (slice all-tree-training-info (* b batch-size))
            #:treeDepthInfo (slice all-tree-depth-info (* b batch-size))
            #:partitions partitions #:activeRowBlocks active-row-blocks
            #:numNonZeroDirectionIndices num-non-zero-direction-indices
            #:nonZeroDirectionIndices non-zero-direction-indices
            #:smallSideIndexes small-side-indexes
            #:packedSplits packed-splits #:packedSubsets packed-subsets
            #:partitionInfo partition-info
            #:bucketData bucket-data #:bucketDataOffsets bucket-data-offsets
            #:bucketEntryBits bucket-entry-bits #:featureIsOrdinal feature-is-ordinal
            #:decodedRows decoded-rows)

          (updateBucketsBatchKernel
            #:curBatch (min batch-size (- total-trees (* b batch-size)))
            #:numRows num-rows #:nf nf #:maxNaf max-naf #:maxNab max-nab #:width width #:maskWords mask-words
            #:blocksPerGrid (max 2 (min 32 (quotient 64 (min batch-size (- total-trees (* b batch-size))))))
            #:treeTrainingInfo (slice all-tree-training-info (* b batch-size))
            #:treeDepthInfo (slice all-tree-depth-info (* b batch-size))
            #:numNonZeroDirectionIndices num-non-zero-direction-indices
            #:nonZeroDirectionIndices non-zero-direction-indices
            #:buckets buckets #:wAll w-all #:chunkMask chunk-mask
            #:smallSideIndexToPartition small-side-index-to-partition
            #:bucketData bucket-data #:bucketDataOffsets bucket-data-offsets
            #:bucketNumbers (slice all-bucket-numbers (* b batch-size (+ nf 1)))
            #:bucketEntryBits bucket-entry-bits
            #:activeFeatureList (slice all-active-feature-list (* b batch-size max-naf)))

          (fixupBucketsBatchKernel
            #:curBatch (min batch-size (- total-trees (* b batch-size)))
            #:maxNab max-nab #:width width #:maskWords mask-words
            #:maxPartitions (max 1 (min (shl 1 (min d 16)) (quotient width 2)))
            #:treeTrainingInfo (slice all-tree-training-info (* b batch-size))
            #:treeDepthInfo (slice all-tree-depth-info (* b batch-size))
            #:continuingParts continuing-parts #:continuingParents continuing-parents
            #:treeNumContinuing tree-num-continuing
            #:buckets buckets #:wAll w-all #:chunkMask chunk-mask)))

      ;; Device-driven dynamic grid + early-exit path via UglyCL `#:over` and `(break)` on `batch-state`.
      (do ((d 0 (+ d 1)))
          ((= d levels))
        ;; Run subset kernel first so it reads batch-state.maxActive before getPartitionSplitsOrdinalBatchKernel clears it.
        (when (> has-subsets 0)
          (getPartitionSplitsSubsetBatchKernel
            #:curBatch (min batch-size (- total-trees (* b batch-size)))
            #:nf nf #:maxNaf max-naf #:maxSubNaf max-sub-naf #:maxNab max-nab #:width width
            #:maxPartitions (min (shl 1 (min d 16)) width)
            #:subsetThreads simd-w
            #:over (part batch-state.maxActive)
            #:treeTrainingInfo (slice all-tree-training-info (* b batch-size))
            #:bucketNumbers (slice all-bucket-numbers (* b batch-size (+ nf 1)))
            #:activeFeatureList (slice all-active-feature-list (* b batch-size max-naf))
            #:subsetFeatureFidx (slice all-subset-fidx (* b batch-size max-sub-naf))
            #:featureIsOrdinal feature-is-ordinal
            #:buckets buckets #:wAll w-all
            #:featurePartitionSplits feature-partition-splits #:featureSubsets feature-subsets
            #:treeDepthInfo (slice all-tree-depth-info (* b batch-size))))

        (getPartitionSplitsOrdinalBatchKernel
          #:curBatch (min batch-size (- total-trees (* b batch-size)))
          #:nf nf #:maxNaf max-naf #:maxNab max-nab #:width width #:maskWords mask-words
          #:maxPartitions (min (shl 1 (min d 16)) width)
          #:ordinalThreads simd-w
          #:over (part batch-state.maxActive)
          #:treeTrainingInfo (slice all-tree-training-info (* b batch-size))
          #:bucketNumbers (slice all-bucket-numbers (* b batch-size (+ nf 1)))
          #:activeFeatureList (slice all-active-feature-list (* b batch-size max-naf))
          #:featureIsOrdinal feature-is-ordinal
          #:buckets buckets #:wAll w-all #:chunkMask chunk-mask
          #:featurePartitionSplits feature-partition-splits
          #:treeDepthInfo (slice all-tree-depth-info (* b batch-size))
          #:batchState batch-state)

        (bestSplitAndAssignBatchKernel
          #:curBatch (min batch-size (- total-trees (* b batch-size)))
          #:batchTreeOffset (* b batch-size) #:levels levels
          #:maxNaf max-naf #:maxSubNaf max-sub-naf #:width width #:doAssign 1 #:hasSubsets has-subsets
          #:assignThreads assign-threads
          #:treeTrainingInfo (slice all-tree-training-info (* b batch-size))
          #:subsetFeatureFidx (slice all-subset-fidx (* b batch-size max-sub-naf))
          #:featureIsOrdinal feature-is-ordinal
          #:treeDepthInfo (slice all-tree-depth-info (* b batch-size))
          #:featurePartitionSplits feature-partition-splits #:featureSubsets feature-subsets
          #:partitionIndexes partition-indexes
          #:packedSplits packed-splits #:packedSubsets packed-subsets
          #:splitChildren split-children #:levelRanges level-ranges
          #:partitionInfo partition-info
          #:smallSideIndexes small-side-indexes
          #:smallSideIndexToPartition small-side-index-to-partition
          #:continuingParts continuing-parts #:continuingParents continuing-parents
          #:treeNumContinuing tree-num-continuing
          #:batchState batch-state #:forestCursors forest-cursors)

        (when (= batch-state.anyActive 0)
          (break))

        (when (or (< d (- levels 1)) (> depth-continues 0))
          (clearBucketsBatchKernel
            #:curBatch (min batch-size (- total-trees (* b batch-size)))
            #:maxNab max-nab #:width width #:maskWords mask-words
            #:maxPartitions (max 1 (min (shl 1 (min d 16)) (quotient width 2)))
            #:gridBlockSize clear-block
            #:clearThreads clear-threads
            #:over (part batch-state.maxContinuing)
            #:treeTrainingInfo (slice all-tree-training-info (* b batch-size))
            #:treeDepthInfo (slice all-tree-depth-info (* b batch-size))
            #:continuingParts continuing-parts #:treeNumContinuing tree-num-continuing
            #:buckets buckets #:wAll w-all #:chunkMask chunk-mask
            #:numNonZeroDirectionIndices num-non-zero-direction-indices)

          (updatePartitionNumbersBatchKernel
            #:curBatch (min batch-size (- total-trees (* b batch-size)))
            #:numRows num-rows #:nf nf #:width width #:activeRowWords active-row-words
            #:threadsPerBlock upn-threads
            #:blocksPerGrid upn-blocks
            #:treeTrainingInfo (slice all-tree-training-info (* b batch-size))
            #:treeDepthInfo (slice all-tree-depth-info (* b batch-size))
            #:partitions partitions #:activeRowBlocks active-row-blocks
            #:numNonZeroDirectionIndices num-non-zero-direction-indices
            #:nonZeroDirectionIndices non-zero-direction-indices
            #:smallSideIndexes small-side-indexes
            #:packedSplits packed-splits #:packedSubsets packed-subsets
            #:partitionInfo partition-info
            #:bucketData bucket-data #:bucketDataOffsets bucket-data-offsets
            #:bucketEntryBits bucket-entry-bits #:featureIsOrdinal feature-is-ordinal
            #:decodedRows decoded-rows)

          (updateBucketsBatchKernel
            #:curBatch (min batch-size (- total-trees (* b batch-size)))
            #:numRows num-rows #:nf nf #:maxNaf max-naf #:maxNab max-nab #:width width #:maskWords mask-words
            #:blocksPerGrid (max 2 (min 32 (quotient 64 (min batch-size (- total-trees (* b batch-size))))))
            #:treeTrainingInfo (slice all-tree-training-info (* b batch-size))
            #:treeDepthInfo (slice all-tree-depth-info (* b batch-size))
            #:numNonZeroDirectionIndices num-non-zero-direction-indices
            #:nonZeroDirectionIndices non-zero-direction-indices
            #:buckets buckets #:wAll w-all #:chunkMask chunk-mask
            #:smallSideIndexToPartition small-side-index-to-partition
            #:bucketData bucket-data #:bucketDataOffsets bucket-data-offsets
            #:bucketNumbers (slice all-bucket-numbers (* b batch-size (+ nf 1)))
            #:bucketEntryBits bucket-entry-bits
            #:activeFeatureList (slice all-active-feature-list (* b batch-size max-naf)))

          (fixupBucketsBatchKernel
            #:curBatch (min batch-size (- total-trees (* b batch-size)))
            #:maxNab max-nab #:width width #:maskWords mask-words
            #:maxPartitions (max 1 (min (shl 1 (min d 16)) (quotient width 2)))
            #:over (part batch-state.maxContinuing)
            #:treeTrainingInfo (slice all-tree-training-info (* b batch-size))
            #:treeDepthInfo (slice all-tree-depth-info (* b batch-size))
            #:continuingParts continuing-parts #:continuingParents continuing-parents
            #:treeNumContinuing tree-num-continuing
            #:buckets buckets #:wAll w-all #:chunkMask chunk-mask))))

    ;; Copy continuation state out only for trees that stopped early or need deeper host continuation.
    (when (> continues 0)
      (copyContinuationBatchKernel
        #:curBatch (min batch-size (- total-trees (* b batch-size)))
        #:numRows num-rows #:width width #:treeMaxDepth tree-max-depth
        #:treeDepthInfo (slice all-tree-depth-info (* b batch-size))
        #:partitionsIn partitions #:wAllIn w-all #:partitionIndexesIn partition-indexes
        #:partitionsOut (slice cont-partitions (* b batch-size num-rows))
        #:wAllOut (slice cont-w-all (* b batch-size width))
        #:partitionIndexesOut (slice cont-partition-indexes (* b batch-size width)))))

  ;; Build exact preorder FlatForest arrays directly on the device (1 group/tree across all SMs/cores, shared stack).
  (when (> build-flat 0)
    (countFlatTreesBatchKernel
      #:totalTrees total-trees #:levels levels #:treeMaxDepth tree-max-depth
      #:flatColsMeta flat-cols-meta
      #:allTreeDepthInfo all-tree-depth-info
      #:levelRanges level-ranges #:packedSplits packed-splits
      #:splitChildren split-children #:flatMeta flat-meta)
    (scanFlatTreesKernel
      #:totalTrees total-trees #:flatMeta flat-meta)
    (emitFlatTreesBatchKernel
      #:totalTrees total-trees #:treesPerForest trees-per-forest #:levels levels
      #:flatColsMeta flat-cols-meta
      #:allTreeDepthInfo all-tree-depth-info #:allRootWAll all-root-w-all
      #:levelRanges level-ranges #:packedSplits packed-splits
      #:packedSubsets packed-subsets #:splitChildren split-children
      #:flatMeta flat-meta #:flatNodes flat-nodes
      #:flatLeafPreds flat-leaf-preds #:flatSubsets flat-subsets)))
