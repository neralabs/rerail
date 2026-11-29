//! The delta operations' programs (decision 0686) as the CPU device runs them: each kernel rerail-ukl-vec's Rust of
//! one SIMD group a group (`group_rust`), of its module's source as rerail-delta-device's `program_text` makes it
//! for groups of 32. Written by rerail-delta-device's tests: do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-delta-device the_cpu_programs_rust` writes them again.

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
mod shared_11;
mod shared_12;
mod shared_13;
mod shared_14;
mod shared_15;
mod shared_16;
mod shared_17;
mod shared_18;
mod shared_19;
mod cache_cache_open_open_items;
mod cache_cache_open_open;
mod cache_cache_commit_commit_items;
mod cache_cache_commit_commit;
mod cache_order_open_items;
mod cache_order_open;
mod cache_order_rank_items;
mod cache_order_rank;
mod cache_order_passes_items;
mod cache_order_passes;
mod cache_order_passes_again;
mod cache_order_fences_items;
mod cache_order_fences;
mod cache_order_seal_items;
mod cache_order_seal;
mod drop_drop_parts_drop_items;
mod drop_drop_parts_drop;
mod semi_semi_change_semi_items;
mod semi_semi_change_semi;
mod semi_change_rows_change_items;
mod semi_change_rows_change;
mod semi_replace_rows_replace_items;
mod semi_replace_rows_replace;
mod k0_docs_of_docs_of_items;
mod k0_docs_of_docs_of;
mod k0_room_of_room_of_items;
mod k0_room_of_room_of;
mod k0_named_blocks_named_blocks_items;
mod k0_named_blocks_named_blocks;
mod k0_k0_pass_docs_items;
mod k0_k0_pass_docs;
mod k0_k0_pass_stmts_items;
mod k0_k0_pass_stmts;
mod k0_k0_pass_count_items;
mod k0_k0_pass_count;
mod k0_k0_pass_scan_items;
mod k0_k0_pass_scan;
mod k0_k0_pass_place_items;
mod k0_k0_pass_place;
mod k0_k0_pass_keep_items;
mod k0_k0_pass_keep;
mod intern_intern_hash_items;
mod intern_intern_hash;
mod intern_intern_scan_items;
mod intern_intern_scan;
mod trace_consolidate_sort_items;
mod trace_consolidate_sort;
mod trace_consolidate_passes_items;
mod trace_consolidate_passes;
mod trace_consolidate_passes_again;
mod trace_consolidate_segments_items;
mod trace_consolidate_segments;
mod trace_consolidate_count_items;
mod trace_consolidate_count;
mod trace_consolidate_open_items;
mod trace_consolidate_open;
mod trace_consolidate_place_items;
mod trace_consolidate_place;
mod trace_consolidate_rowsout_items;
mod trace_consolidate_rowsout;
mod trace_consolidate_digests_items;
mod trace_consolidate_digests;
mod trace_consolidate_pscan_items;
mod trace_consolidate_pscan;
mod trace_consolidate_ranks_items;
mod trace_consolidate_ranks;
mod trace_consolidate_xpasses_items;
mod trace_consolidate_xpasses;
mod trace_consolidate_xpasses_again;
mod trace_consolidate_places_items;
mod trace_consolidate_places;
mod trace_consolidate_stats_items;
mod trace_consolidate_stats;
mod trace_consolidate_ranges_items;
mod trace_consolidate_ranges;
mod trace_consolidate_sketch_items;
mod trace_consolidate_sketch;
mod trace_consolidate_seal_items;
mod trace_consolidate_seal;
mod trace_merge_sort_items;
mod trace_merge_sort;
mod trace_merge_passes_items;
mod trace_merge_passes;
mod trace_merge_passes_again;
mod trace_merge_segments_items;
mod trace_merge_segments;
mod trace_merge_count_items;
mod trace_merge_count;
mod trace_merge_open_items;
mod trace_merge_open;
mod trace_merge_place_items;
mod trace_merge_place;
mod trace_merge_rowsout_items;
mod trace_merge_rowsout;
mod trace_merge_digests_items;
mod trace_merge_digests;
mod trace_merge_pscan_items;
mod trace_merge_pscan;
mod trace_merge_ranks_items;
mod trace_merge_ranks;
mod trace_merge_xpasses_items;
mod trace_merge_xpasses;
mod trace_merge_xpasses_again;
mod trace_merge_places_items;
mod trace_merge_places;
mod trace_merge_stats_items;
mod trace_merge_stats;
mod trace_merge_ranges_items;
mod trace_merge_ranges;
mod trace_merge_sketch_items;
mod trace_merge_sketch;
mod trace_merge_seal_items;
mod trace_merge_seal;
mod square_square_map_items;
mod square_square_map;
mod cube_square_map_items;
mod cube_square_map;

/// Each program's digest (`crate::digest` of its text, no defines).
pub const PROGRAMS: [u64; 8] = [
    0x7a2968dcb7202854, // cache
    0xf2bd496b83705757, // drop
    0xc4aee82bb94777a5, // semi
    0x9538e221d4992581, // k0
    0x0d1b33ec30460a84, // intern
    0x2ed03e1c150fd095, // trace
    0x5080c12a89906e34, // square
    0xf2efd3bc7e01c940, // cube
];

/// The kernels of the program of digest `d`, each its name and Rust; none for another.
pub fn kernels(d: u64) -> Vec<(&'static str, Kernel)> {
    match d {
        0x7a2968dcb7202854 => vec![
            ("cache_open_open_items", cache_cache_open_open_items::cache_open_open_items_w32 as Kernel),
            ("cache_open_open", cache_cache_open_open::cache_open_open_w32 as Kernel),
            ("cache_commit_commit_items", cache_cache_commit_commit_items::cache_commit_commit_items_w32 as Kernel),
            ("cache_commit_commit", cache_cache_commit_commit::cache_commit_commit_w32 as Kernel),
            ("order_open_items", cache_order_open_items::order_open_items_w32 as Kernel),
            ("order_open", cache_order_open::order_open_w32 as Kernel),
            ("order_rank_items", cache_order_rank_items::order_rank_items_w32 as Kernel),
            ("order_rank", cache_order_rank::order_rank_w32 as Kernel),
            ("order_passes_items", cache_order_passes_items::order_passes_items_w32 as Kernel),
            ("order_passes", cache_order_passes::order_passes_w32 as Kernel),
            ("order_passes_again", cache_order_passes_again::order_passes_again_w32 as Kernel),
            ("order_fences_items", cache_order_fences_items::order_fences_items_w32 as Kernel),
            ("order_fences", cache_order_fences::order_fences_w32 as Kernel),
            ("order_seal_items", cache_order_seal_items::order_seal_items_w32 as Kernel),
            ("order_seal", cache_order_seal::order_seal_w32 as Kernel),
        ],
        0xf2bd496b83705757 => vec![
            ("drop_parts_drop_items", drop_drop_parts_drop_items::drop_parts_drop_items_w32 as Kernel),
            ("drop_parts_drop", drop_drop_parts_drop::drop_parts_drop_w32 as Kernel),
        ],
        0xc4aee82bb94777a5 => vec![
            ("semi_change_semi_items", semi_semi_change_semi_items::semi_change_semi_items_w32 as Kernel),
            ("semi_change_semi", semi_semi_change_semi::semi_change_semi_w32 as Kernel),
            ("change_rows_change_items", semi_change_rows_change_items::change_rows_change_items_w32 as Kernel),
            ("change_rows_change", semi_change_rows_change::change_rows_change_w32 as Kernel),
            ("replace_rows_replace_items", semi_replace_rows_replace_items::replace_rows_replace_items_w32 as Kernel),
            ("replace_rows_replace", semi_replace_rows_replace::replace_rows_replace_w32 as Kernel),
        ],
        0x9538e221d4992581 => vec![
            ("docs_of_docs_of_items", k0_docs_of_docs_of_items::docs_of_docs_of_items_w32 as Kernel),
            ("docs_of_docs_of", k0_docs_of_docs_of::docs_of_docs_of_w32 as Kernel),
            ("room_of_room_of_items", k0_room_of_room_of_items::room_of_room_of_items_w32 as Kernel),
            ("room_of_room_of", k0_room_of_room_of::room_of_room_of_w32 as Kernel),
            ("named_blocks_named_blocks_items", k0_named_blocks_named_blocks_items::named_blocks_named_blocks_items_w32 as Kernel),
            ("named_blocks_named_blocks", k0_named_blocks_named_blocks::named_blocks_named_blocks_w32 as Kernel),
            ("k0_pass_docs_items", k0_k0_pass_docs_items::k0_pass_docs_items_w32 as Kernel),
            ("k0_pass_docs", k0_k0_pass_docs::k0_pass_docs_w32 as Kernel),
            ("k0_pass_stmts_items", k0_k0_pass_stmts_items::k0_pass_stmts_items_w32 as Kernel),
            ("k0_pass_stmts", k0_k0_pass_stmts::k0_pass_stmts_w32 as Kernel),
            ("k0_pass_count_items", k0_k0_pass_count_items::k0_pass_count_items_w32 as Kernel),
            ("k0_pass_count", k0_k0_pass_count::k0_pass_count_w32 as Kernel),
            ("k0_pass_scan_items", k0_k0_pass_scan_items::k0_pass_scan_items_w32 as Kernel),
            ("k0_pass_scan", k0_k0_pass_scan::k0_pass_scan_w32 as Kernel),
            ("k0_pass_place_items", k0_k0_pass_place_items::k0_pass_place_items_w32 as Kernel),
            ("k0_pass_place", k0_k0_pass_place::k0_pass_place_w32 as Kernel),
            ("k0_pass_keep_items", k0_k0_pass_keep_items::k0_pass_keep_items_w32 as Kernel),
            ("k0_pass_keep", k0_k0_pass_keep::k0_pass_keep_w32 as Kernel),
        ],
        0x0d1b33ec30460a84 => vec![
            ("intern_hash_items", intern_intern_hash_items::intern_hash_items_w32 as Kernel),
            ("intern_hash", intern_intern_hash::intern_hash_w32 as Kernel),
            ("intern_scan_items", intern_intern_scan_items::intern_scan_items_w32 as Kernel),
            ("intern_scan", intern_intern_scan::intern_scan_w32 as Kernel),
        ],
        0x2ed03e1c150fd095 => vec![
            ("consolidate_sort_items", trace_consolidate_sort_items::consolidate_sort_items_w32 as Kernel),
            ("consolidate_sort", trace_consolidate_sort::consolidate_sort_w32 as Kernel),
            ("consolidate_passes_items", trace_consolidate_passes_items::consolidate_passes_items_w32 as Kernel),
            ("consolidate_passes", trace_consolidate_passes::consolidate_passes_w32 as Kernel),
            ("consolidate_passes_again", trace_consolidate_passes_again::consolidate_passes_again_w32 as Kernel),
            ("consolidate_segments_items", trace_consolidate_segments_items::consolidate_segments_items_w32 as Kernel),
            ("consolidate_segments", trace_consolidate_segments::consolidate_segments_w32 as Kernel),
            ("consolidate_count_items", trace_consolidate_count_items::consolidate_count_items_w32 as Kernel),
            ("consolidate_count", trace_consolidate_count::consolidate_count_w32 as Kernel),
            ("consolidate_open_items", trace_consolidate_open_items::consolidate_open_items_w32 as Kernel),
            ("consolidate_open", trace_consolidate_open::consolidate_open_w32 as Kernel),
            ("consolidate_place_items", trace_consolidate_place_items::consolidate_place_items_w32 as Kernel),
            ("consolidate_place", trace_consolidate_place::consolidate_place_w32 as Kernel),
            ("consolidate_rowsout_items", trace_consolidate_rowsout_items::consolidate_rowsout_items_w32 as Kernel),
            ("consolidate_rowsout", trace_consolidate_rowsout::consolidate_rowsout_w32 as Kernel),
            ("consolidate_digests_items", trace_consolidate_digests_items::consolidate_digests_items_w32 as Kernel),
            ("consolidate_digests", trace_consolidate_digests::consolidate_digests_w32 as Kernel),
            ("consolidate_pscan_items", trace_consolidate_pscan_items::consolidate_pscan_items_w32 as Kernel),
            ("consolidate_pscan", trace_consolidate_pscan::consolidate_pscan_w32 as Kernel),
            ("consolidate_ranks_items", trace_consolidate_ranks_items::consolidate_ranks_items_w32 as Kernel),
            ("consolidate_ranks", trace_consolidate_ranks::consolidate_ranks_w32 as Kernel),
            ("consolidate_xpasses_items", trace_consolidate_xpasses_items::consolidate_xpasses_items_w32 as Kernel),
            ("consolidate_xpasses", trace_consolidate_xpasses::consolidate_xpasses_w32 as Kernel),
            ("consolidate_xpasses_again", trace_consolidate_xpasses_again::consolidate_xpasses_again_w32 as Kernel),
            ("consolidate_places_items", trace_consolidate_places_items::consolidate_places_items_w32 as Kernel),
            ("consolidate_places", trace_consolidate_places::consolidate_places_w32 as Kernel),
            ("consolidate_stats_items", trace_consolidate_stats_items::consolidate_stats_items_w32 as Kernel),
            ("consolidate_stats", trace_consolidate_stats::consolidate_stats_w32 as Kernel),
            ("consolidate_ranges_items", trace_consolidate_ranges_items::consolidate_ranges_items_w32 as Kernel),
            ("consolidate_ranges", trace_consolidate_ranges::consolidate_ranges_w32 as Kernel),
            ("consolidate_sketch_items", trace_consolidate_sketch_items::consolidate_sketch_items_w32 as Kernel),
            ("consolidate_sketch", trace_consolidate_sketch::consolidate_sketch_w32 as Kernel),
            ("consolidate_seal_items", trace_consolidate_seal_items::consolidate_seal_items_w32 as Kernel),
            ("consolidate_seal", trace_consolidate_seal::consolidate_seal_w32 as Kernel),
            ("merge_sort_items", trace_merge_sort_items::merge_sort_items_w32 as Kernel),
            ("merge_sort", trace_merge_sort::merge_sort_w32 as Kernel),
            ("merge_passes_items", trace_merge_passes_items::merge_passes_items_w32 as Kernel),
            ("merge_passes", trace_merge_passes::merge_passes_w32 as Kernel),
            ("merge_passes_again", trace_merge_passes_again::merge_passes_again_w32 as Kernel),
            ("merge_segments_items", trace_merge_segments_items::merge_segments_items_w32 as Kernel),
            ("merge_segments", trace_merge_segments::merge_segments_w32 as Kernel),
            ("merge_count_items", trace_merge_count_items::merge_count_items_w32 as Kernel),
            ("merge_count", trace_merge_count::merge_count_w32 as Kernel),
            ("merge_open_items", trace_merge_open_items::merge_open_items_w32 as Kernel),
            ("merge_open", trace_merge_open::merge_open_w32 as Kernel),
            ("merge_place_items", trace_merge_place_items::merge_place_items_w32 as Kernel),
            ("merge_place", trace_merge_place::merge_place_w32 as Kernel),
            ("merge_rowsout_items", trace_merge_rowsout_items::merge_rowsout_items_w32 as Kernel),
            ("merge_rowsout", trace_merge_rowsout::merge_rowsout_w32 as Kernel),
            ("merge_digests_items", trace_merge_digests_items::merge_digests_items_w32 as Kernel),
            ("merge_digests", trace_merge_digests::merge_digests_w32 as Kernel),
            ("merge_pscan_items", trace_merge_pscan_items::merge_pscan_items_w32 as Kernel),
            ("merge_pscan", trace_merge_pscan::merge_pscan_w32 as Kernel),
            ("merge_ranks_items", trace_merge_ranks_items::merge_ranks_items_w32 as Kernel),
            ("merge_ranks", trace_merge_ranks::merge_ranks_w32 as Kernel),
            ("merge_xpasses_items", trace_merge_xpasses_items::merge_xpasses_items_w32 as Kernel),
            ("merge_xpasses", trace_merge_xpasses::merge_xpasses_w32 as Kernel),
            ("merge_xpasses_again", trace_merge_xpasses_again::merge_xpasses_again_w32 as Kernel),
            ("merge_places_items", trace_merge_places_items::merge_places_items_w32 as Kernel),
            ("merge_places", trace_merge_places::merge_places_w32 as Kernel),
            ("merge_stats_items", trace_merge_stats_items::merge_stats_items_w32 as Kernel),
            ("merge_stats", trace_merge_stats::merge_stats_w32 as Kernel),
            ("merge_ranges_items", trace_merge_ranges_items::merge_ranges_items_w32 as Kernel),
            ("merge_ranges", trace_merge_ranges::merge_ranges_w32 as Kernel),
            ("merge_sketch_items", trace_merge_sketch_items::merge_sketch_items_w32 as Kernel),
            ("merge_sketch", trace_merge_sketch::merge_sketch_w32 as Kernel),
            ("merge_seal_items", trace_merge_seal_items::merge_seal_items_w32 as Kernel),
            ("merge_seal", trace_merge_seal::merge_seal_w32 as Kernel),
        ],
        0x5080c12a89906e34 => vec![
            ("square_map_items", square_square_map_items::square_map_items_w32 as Kernel),
            ("square_map", square_square_map::square_map_w32 as Kernel),
        ],
        0xf2efd3bc7e01c940 => vec![
            ("square_map_items", cube_square_map_items::square_map_items_w32 as Kernel),
            ("square_map", cube_square_map::square_map_w32 as Kernel),
        ],
        _ => Vec::new(),
    }
}
