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
