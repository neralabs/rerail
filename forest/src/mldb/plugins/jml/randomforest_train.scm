;; A tree's levels of training on the device (decision 0731), in Scheme: the splits of every active partition, the
;; best of them, and, below the last level, the partitions renumbered, the small sides' buckets cleared, the rows
;; moved to their new partitions, the small sides' buckets accumulated and the big sides' made by subtraction. The
;; last level only searches its splits.
;;
;; Each launch is a call of its kernel (randomforest_kernels_ukl.h), an argument for each of its buffer rows and for
;; each scalar its launch facts use, by the row's name (`#:row value`). The checker holds every call to the kernel's
;; rows; the tuneables keep their defaults.
(define (train-levels levels num-rows num-active-features num-active-buckets
                      tree-training-info tree-depth-info
                      bucket-numbers active-feature-list feature-is-ordinal
                      bucket-data bucket-data-offsets bucket-entry-bits decoded-rows
                      buckets w-all feature-partition-splits all-partition-splits
                      partition-indexes partition-info small-side-indexes small-side-index-to-partition
                      partitions directions non-zero-direction-indices num-non-zero-direction-indices)
  (do ((d 0 (+ d 1)))
      ((= d levels))
    (getPartitionSplitsKernel
      #:treeTrainingInfo tree-training-info #:treeDepthInfo tree-depth-info
      #:bucketNumbers bucket-numbers #:activeFeatureList active-feature-list #:featureIsOrdinal feature-is-ordinal
      #:buckets buckets #:wAll w-all
      #:featurePartitionSplits feature-partition-splits
      #:numActiveFeatures num-active-features)
    (bestPartitionSplitKernel
      #:treeTrainingInfo tree-training-info #:treeDepthInfo tree-depth-info
      #:activeFeatureList active-feature-list
      #:featurePartitionSplits feature-partition-splits #:partitionIndexes partition-indexes
      #:allPartitionSplits all-partition-splits)
    (when (< d (- levels 1))
      (assignPartitionNumbersKernel
        #:treeTrainingInfo tree-training-info #:treeDepthInfo tree-depth-info
        #:allPartitionSplits all-partition-splits
        #:partitionIndexes partition-indexes #:partitionInfo partition-info
        #:smallSideIndexes small-side-indexes #:smallSideIndexToPartition small-side-index-to-partition)
      (clearBucketsKernel
        #:treeTrainingInfo tree-training-info #:treeDepthInfo tree-depth-info
        #:buckets buckets #:wAll w-all
        #:numNonZeroDirectionIndices num-non-zero-direction-indices #:smallSideIndexes small-side-indexes
        #:numActiveBuckets num-active-buckets)
      (updatePartitionNumbersKernel
        #:treeTrainingInfo tree-training-info #:treeDepthInfo tree-depth-info
        #:partitions partitions #:directions directions
        #:numNonZeroDirectionIndices num-non-zero-direction-indices #:nonZeroDirectionIndices non-zero-direction-indices
        #:smallSideIndexes small-side-indexes #:allPartitionSplits all-partition-splits #:partitionInfo partition-info
        #:bucketData bucket-data #:bucketDataOffsets bucket-data-offsets #:bucketNumbers bucket-numbers
        #:bucketEntryBits bucket-entry-bits #:featureIsOrdinal feature-is-ordinal #:decodedRows decoded-rows
        #:numRows num-rows)
      (updateBucketsKernel
        #:treeTrainingInfo tree-training-info #:treeDepthInfo tree-depth-info
        #:partitions partitions #:directions directions
        #:numNonZeroDirectionIndices num-non-zero-direction-indices #:nonZeroDirectionIndices non-zero-direction-indices
        #:buckets buckets #:wAll w-all
        #:smallSideIndexes small-side-indexes #:smallSideIndexToPartition small-side-index-to-partition
        #:decodedRows decoded-rows #:bucketData bucket-data #:bucketDataOffsets bucket-data-offsets
        #:bucketNumbers bucket-numbers #:bucketEntryBits bucket-entry-bits
        #:activeFeatureList active-feature-list #:featureIsOrdinal feature-is-ordinal
        #:numRows num-rows #:numActiveFeatures num-active-features)
      (fixupBucketsKernel
        #:treeTrainingInfo tree-training-info #:treeDepthInfo tree-depth-info
        #:buckets buckets #:wAll w-all
        #:partitionInfo partition-info #:smallSideIndexes small-side-indexes
        #:numActiveBuckets num-active-buckets))))
