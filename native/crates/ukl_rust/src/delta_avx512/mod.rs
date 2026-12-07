//! The delta operations' programs (decision 0736) as the CPU device runs them: each kernel rerail-ukl-vec's Rust of
//! one SIMD group a group (`group_rust`), of its module's source as rerail-delta-device's `program_text` makes it
//! for groups of 16. Written by rerail-delta-device's tests: do not edit;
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
mod shared_20;
mod shared_21;
mod shared_22;
mod shared_23;
mod shared_24;
mod shared_25;
mod shared_26;
mod shared_27;
mod shared_28;
mod shared_29;
mod shared_30;
mod shared_31;
mod shared_32;
mod shared_33;
mod shared_34;
mod shared_35;
mod shared_36;
mod shared_37;
mod shared_38;
mod shared_39;
mod shared_40;
mod shared_41;
mod shared_42;
mod shared_43;
mod shared_44;
mod shared_45;
mod shared_46;
mod shared_47;
mod shared_48;
mod shared_49;
mod shared_50;
mod shared_51;
mod shared_52;
mod shared_53;
mod shared_54;
mod shared_55;
mod shared_56;
mod shared_57;
mod shared_58;
mod shared_59;
mod shared_60;
mod shared_61;
mod shared_62;
mod shared_63;
mod shared_64;
mod shared_65;
mod shared_66;
mod shared_67;
mod shared_68;
mod shared_69;
mod shared_70;
mod shared_71;
mod shared_72;
mod shared_73;
mod shared_74;
mod shared_75;
mod shared_76;
mod shared_77;
mod shared_78;
mod shared_79;
mod shared_80;
mod shared_81;
mod shared_82;
mod shared_83;
mod shared_84;
mod shared_85;
mod shared_86;
mod shared_87;
mod shared_88;
mod cache_delta_batch_in;
mod cache_delta_batch_out;
mod cache_delta_guard;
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
mod drop_delta_batch_in;
mod drop_delta_batch_out;
mod drop_delta_guard;
mod drop_drop_parts_drop_items;
mod drop_drop_parts_drop;
mod drop_drop_parts_header_items;
mod drop_drop_parts_header;
mod drop_drop_parts_clear_items;
mod drop_drop_parts_clear;
mod semi_delta_batch_in;
mod semi_delta_batch_out;
mod semi_delta_guard;
mod semi_semi_change_semi_items;
mod semi_semi_change_semi;
mod semi_change_rows_change_items;
mod semi_change_rows_change;
mod semi_replace_rows_replace_items;
mod semi_replace_rows_replace;
mod semi_anti_rows_anti_items;
mod semi_anti_rows_anti;
mod semi_semi_change_header_items;
mod semi_semi_change_header;
mod semi_semi_change_clear_items;
mod semi_semi_change_clear;
mod semi_change_rows_header_items;
mod semi_change_rows_header;
mod semi_change_rows_clear_items;
mod semi_change_rows_clear;
mod semi_replace_rows_header_items;
mod semi_replace_rows_header;
mod semi_replace_rows_clear_items;
mod semi_replace_rows_clear;
mod semi_anti_rows_header_items;
mod semi_anti_rows_header;
mod semi_anti_rows_clear_items;
mod semi_anti_rows_clear;
mod k0_delta_batch_in;
mod k0_delta_batch_out;
mod k0_delta_guard;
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
mod k0_k0_pass_header_items;
mod k0_k0_pass_header;
mod k0_k0_pass_clear_items;
mod k0_k0_pass_clear;
mod intern_delta_batch_in;
mod intern_delta_batch_out;
mod intern_delta_guard;
mod intern_intern_hash_items;
mod intern_intern_hash;
mod intern_intern_scan_items;
mod intern_intern_scan;
mod intern_intern_made_hash_items;
mod intern_intern_made_hash;
mod intern_intern_made_scan_items;
mod intern_intern_made_scan;
mod trace_delta_batch_in;
mod trace_delta_batch_out;
mod trace_delta_guard;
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
mod trace_consolidate_ixplaces_items;
mod trace_consolidate_ixplaces;
mod trace_consolidate_enc_items;
mod trace_consolidate_enc;
mod trace_consolidate_encsum_items;
mod trace_consolidate_encsum;
mod trace_consolidate_encruns_items;
mod trace_consolidate_encruns;
mod trace_consolidate_enckeys_items;
mod trace_consolidate_enckeys;
mod trace_consolidate_encplan_items;
mod trace_consolidate_encplan;
mod trace_consolidate_encwords_items;
mod trace_consolidate_encwords;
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
mod trace_merge_ixplaces_items;
mod trace_merge_ixplaces;
mod trace_merge_enc_items;
mod trace_merge_enc;
mod trace_merge_encsum_items;
mod trace_merge_encsum;
mod trace_merge_encruns_items;
mod trace_merge_encruns;
mod trace_merge_enckeys_items;
mod trace_merge_enckeys;
mod trace_merge_encplan_items;
mod trace_merge_encplan;
mod trace_merge_encwords_items;
mod trace_merge_encwords;
mod trace_merge_stats_items;
mod trace_merge_stats;
mod trace_merge_ranges_items;
mod trace_merge_ranges;
mod trace_merge_sketch_items;
mod trace_merge_sketch;
mod trace_merge_seal_items;
mod trace_merge_seal;
mod trace_consolidate_header_items;
mod trace_consolidate_header;
mod trace_merge_header_items;
mod trace_merge_header;
mod house_delta_batch_in;
mod house_delta_batch_out;
mod house_delta_guard;
mod house_house_hash_items;
mod house_house_hash;
mod house_house_probe_items;
mod house_house_probe;
mod house_house_header_items;
mod house_house_header;
mod house_house_clear_items;
mod house_house_clear;
mod chains_delta_batch_in;
mod chains_delta_batch_out;
mod chains_delta_guard;
mod chains_chains_names_items;
mod chains_chains_names;
mod chains_chains_count_items;
mod chains_chains_count;
mod chains_chains_aggs_items;
mod chains_chains_aggs;
mod chains_chains_measure_items;
mod chains_chains_measure;
mod chains_chains_scan_items;
mod chains_chains_scan;
mod chains_chains_place_items;
mod chains_chains_place;
mod chains_chains_finish_items;
mod chains_chains_finish;
mod chains_plan_order_order_items;
mod chains_plan_order_order;
mod chains_plan_order_patterns_items;
mod chains_plan_order_patterns;
mod chains_plan_lines_fold_items;
mod chains_plan_lines_fold;
mod chains_plan_lines_list_items;
mod chains_plan_lines_list;
mod wave_delta_batch_in;
mod wave_delta_batch_out;
mod wave_delta_guard;
mod wave_wave_seed_open_items;
mod wave_wave_seed_open;
mod wave_wave_seed_seed_items;
mod wave_wave_seed_seed;
mod wave_wave_source_count_items;
mod wave_wave_source_count;
mod wave_wave_source_scan_items;
mod wave_wave_source_scan;
mod wave_wave_source_write_items;
mod wave_wave_source_write;
mod wave_wave_join_count_items;
mod wave_wave_join_count;
mod wave_wave_join_scan_items;
mod wave_wave_join_scan;
mod wave_wave_join_write_items;
mod wave_wave_join_write;
mod wave_wave_semi_count_items;
mod wave_wave_semi_count;
mod wave_wave_semi_scan_items;
mod wave_wave_semi_scan;
mod wave_wave_semi_write_items;
mod wave_wave_semi_write;
mod wave_wave_filter_count_items;
mod wave_wave_filter_count;
mod wave_wave_filter_scan_items;
mod wave_wave_filter_scan;
mod wave_wave_filter_write_items;
mod wave_wave_filter_write;
mod wave_wave_map_count_items;
mod wave_wave_map_count;
mod wave_wave_map_scan_items;
mod wave_wave_map_scan;
mod wave_wave_map_write_items;
mod wave_wave_map_write;
mod wave_wave_head_count_items;
mod wave_wave_head_count;
mod wave_wave_head_size_items;
mod wave_wave_head_size;
mod wave_wave_head_claim_items;
mod wave_wave_head_claim;
mod wave_wave_head_groups_items;
mod wave_wave_head_groups;
mod wave_wave_head_settle_items;
mod wave_wave_head_settle;
mod wave_wave_head_room_items;
mod wave_wave_head_room;
mod wave_wave_head_window_items;
mod wave_wave_head_window;
mod wave_wave_head_scan_items;
mod wave_wave_head_scan;
mod wave_wave_head_write_items;
mod wave_wave_head_write;
mod wave_wave_retract_scan_items;
mod wave_wave_retract_scan;
mod wave_wave_retract_write_items;
mod wave_wave_retract_write;
mod wave_wave_gate_lowest_items;
mod wave_wave_gate_lowest;
mod wave_wave_gate_gate_items;
mod wave_wave_gate_gate;
mod wave_wave_gate_pick_items;
mod wave_wave_gate_pick;
mod wave_wave_head_header_items;
mod wave_wave_head_header;
mod wave_wave_head_clear_items;
mod wave_wave_head_clear;
mod wave_wave_retract_header_items;
mod wave_wave_retract_header;
mod wave_wave_retract_clear_items;
mod wave_wave_retract_clear;
mod program_delta_batch_in;
mod program_delta_batch_out;
mod program_delta_guard;
mod program_uglycl_gate_run_items;
mod program_uglycl_gate_run;
mod refs_delta_batch_in;
mod refs_delta_batch_out;
mod refs_delta_guard;
mod refs_refs_header_items;
mod refs_refs_header;
mod square_delta_batch_in;
mod square_delta_batch_out;
mod square_delta_guard;
mod square_square_map_items;
mod square_square_map;
mod cube_delta_batch_in;
mod cube_delta_batch_out;
mod cube_delta_guard;
mod cube_square_map_items;
mod cube_square_map;

/// Each program's digest (`crate::digest` of its text, no defines).
pub const PROGRAMS: [u64; 13] = [
    0x19facc775fd51c40, // cache
    0xa350e73c4a7c900a, // drop
    0x3be212c8489204e7, // semi
    0xc9da70d7163b6e8c, // k0
    0x07502a78fb682554, // intern
    0x0dd41318e9cc781d, // trace
    0xeda0a530bd830af1, // house
    0x736e9fa983c0c4a5, // chains
    0xb83ba2c1811b9513, // wave
    0xc133f7fac6b9bbcf, // program
    0x96e6408f56bef9ca, // refs
    0xcc8c8318d800e88e, // square
    0xc0700788b60b29a2, // cube
];

/// The kernels of the program of digest `d`, each its name and Rust; none for another.
pub fn kernels(d: u64) -> Vec<(&'static str, Kernel)> {
    match d {
        0x19facc775fd51c40 => vec![
            ("delta_batch_in", cache_delta_batch_in::delta_batch_in_w16 as Kernel),
            ("delta_batch_out", cache_delta_batch_out::delta_batch_out_w16 as Kernel),
            ("delta_guard", cache_delta_guard::delta_guard_w16 as Kernel),
            ("cache_open_open_items", cache_cache_open_open_items::cache_open_open_items_w16 as Kernel),
            ("cache_open_open", cache_cache_open_open::cache_open_open_w16 as Kernel),
            ("cache_commit_commit_items", cache_cache_commit_commit_items::cache_commit_commit_items_w16 as Kernel),
            ("cache_commit_commit", cache_cache_commit_commit::cache_commit_commit_w16 as Kernel),
            ("order_open_items", cache_order_open_items::order_open_items_w16 as Kernel),
            ("order_open", cache_order_open::order_open_w16 as Kernel),
            ("order_rank_items", cache_order_rank_items::order_rank_items_w16 as Kernel),
            ("order_rank", cache_order_rank::order_rank_w16 as Kernel),
            ("order_passes_items", cache_order_passes_items::order_passes_items_w16 as Kernel),
            ("order_passes", cache_order_passes::order_passes_w16 as Kernel),
            ("order_passes_again", cache_order_passes_again::order_passes_again_w16 as Kernel),
            ("order_fences_items", cache_order_fences_items::order_fences_items_w16 as Kernel),
            ("order_fences", cache_order_fences::order_fences_w16 as Kernel),
            ("order_seal_items", cache_order_seal_items::order_seal_items_w16 as Kernel),
            ("order_seal", cache_order_seal::order_seal_w16 as Kernel),
        ],
        0xa350e73c4a7c900a => vec![
            ("delta_batch_in", drop_delta_batch_in::delta_batch_in_w16 as Kernel),
            ("delta_batch_out", drop_delta_batch_out::delta_batch_out_w16 as Kernel),
            ("delta_guard", drop_delta_guard::delta_guard_w16 as Kernel),
            ("drop_parts_drop_items", drop_drop_parts_drop_items::drop_parts_drop_items_w16 as Kernel),
            ("drop_parts_drop", drop_drop_parts_drop::drop_parts_drop_w16 as Kernel),
            ("drop_parts_header_items", drop_drop_parts_header_items::drop_parts_header_items_w16 as Kernel),
            ("drop_parts_header", drop_drop_parts_header::drop_parts_header_w16 as Kernel),
            ("drop_parts_clear_items", drop_drop_parts_clear_items::drop_parts_clear_items_w16 as Kernel),
            ("drop_parts_clear", drop_drop_parts_clear::drop_parts_clear_w16 as Kernel),
        ],
        0x3be212c8489204e7 => vec![
            ("delta_batch_in", semi_delta_batch_in::delta_batch_in_w16 as Kernel),
            ("delta_batch_out", semi_delta_batch_out::delta_batch_out_w16 as Kernel),
            ("delta_guard", semi_delta_guard::delta_guard_w16 as Kernel),
            ("semi_change_semi_items", semi_semi_change_semi_items::semi_change_semi_items_w16 as Kernel),
            ("semi_change_semi", semi_semi_change_semi::semi_change_semi_w16 as Kernel),
            ("change_rows_change_items", semi_change_rows_change_items::change_rows_change_items_w16 as Kernel),
            ("change_rows_change", semi_change_rows_change::change_rows_change_w16 as Kernel),
            ("replace_rows_replace_items", semi_replace_rows_replace_items::replace_rows_replace_items_w16 as Kernel),
            ("replace_rows_replace", semi_replace_rows_replace::replace_rows_replace_w16 as Kernel),
            ("anti_rows_anti_items", semi_anti_rows_anti_items::anti_rows_anti_items_w16 as Kernel),
            ("anti_rows_anti", semi_anti_rows_anti::anti_rows_anti_w16 as Kernel),
            ("semi_change_header_items", semi_semi_change_header_items::semi_change_header_items_w16 as Kernel),
            ("semi_change_header", semi_semi_change_header::semi_change_header_w16 as Kernel),
            ("semi_change_clear_items", semi_semi_change_clear_items::semi_change_clear_items_w16 as Kernel),
            ("semi_change_clear", semi_semi_change_clear::semi_change_clear_w16 as Kernel),
            ("change_rows_header_items", semi_change_rows_header_items::change_rows_header_items_w16 as Kernel),
            ("change_rows_header", semi_change_rows_header::change_rows_header_w16 as Kernel),
            ("change_rows_clear_items", semi_change_rows_clear_items::change_rows_clear_items_w16 as Kernel),
            ("change_rows_clear", semi_change_rows_clear::change_rows_clear_w16 as Kernel),
            ("replace_rows_header_items", semi_replace_rows_header_items::replace_rows_header_items_w16 as Kernel),
            ("replace_rows_header", semi_replace_rows_header::replace_rows_header_w16 as Kernel),
            ("replace_rows_clear_items", semi_replace_rows_clear_items::replace_rows_clear_items_w16 as Kernel),
            ("replace_rows_clear", semi_replace_rows_clear::replace_rows_clear_w16 as Kernel),
            ("anti_rows_header_items", semi_anti_rows_header_items::anti_rows_header_items_w16 as Kernel),
            ("anti_rows_header", semi_anti_rows_header::anti_rows_header_w16 as Kernel),
            ("anti_rows_clear_items", semi_anti_rows_clear_items::anti_rows_clear_items_w16 as Kernel),
            ("anti_rows_clear", semi_anti_rows_clear::anti_rows_clear_w16 as Kernel),
        ],
        0xc9da70d7163b6e8c => vec![
            ("delta_batch_in", k0_delta_batch_in::delta_batch_in_w16 as Kernel),
            ("delta_batch_out", k0_delta_batch_out::delta_batch_out_w16 as Kernel),
            ("delta_guard", k0_delta_guard::delta_guard_w16 as Kernel),
            ("docs_of_docs_of_items", k0_docs_of_docs_of_items::docs_of_docs_of_items_w16 as Kernel),
            ("docs_of_docs_of", k0_docs_of_docs_of::docs_of_docs_of_w16 as Kernel),
            ("room_of_room_of_items", k0_room_of_room_of_items::room_of_room_of_items_w16 as Kernel),
            ("room_of_room_of", k0_room_of_room_of::room_of_room_of_w16 as Kernel),
            ("named_blocks_named_blocks_items", k0_named_blocks_named_blocks_items::named_blocks_named_blocks_items_w16 as Kernel),
            ("named_blocks_named_blocks", k0_named_blocks_named_blocks::named_blocks_named_blocks_w16 as Kernel),
            ("k0_pass_docs_items", k0_k0_pass_docs_items::k0_pass_docs_items_w16 as Kernel),
            ("k0_pass_docs", k0_k0_pass_docs::k0_pass_docs_w16 as Kernel),
            ("k0_pass_stmts_items", k0_k0_pass_stmts_items::k0_pass_stmts_items_w16 as Kernel),
            ("k0_pass_stmts", k0_k0_pass_stmts::k0_pass_stmts_w16 as Kernel),
            ("k0_pass_count_items", k0_k0_pass_count_items::k0_pass_count_items_w16 as Kernel),
            ("k0_pass_count", k0_k0_pass_count::k0_pass_count_w16 as Kernel),
            ("k0_pass_scan_items", k0_k0_pass_scan_items::k0_pass_scan_items_w16 as Kernel),
            ("k0_pass_scan", k0_k0_pass_scan::k0_pass_scan_w16 as Kernel),
            ("k0_pass_place_items", k0_k0_pass_place_items::k0_pass_place_items_w16 as Kernel),
            ("k0_pass_place", k0_k0_pass_place::k0_pass_place_w16 as Kernel),
            ("k0_pass_keep_items", k0_k0_pass_keep_items::k0_pass_keep_items_w16 as Kernel),
            ("k0_pass_keep", k0_k0_pass_keep::k0_pass_keep_w16 as Kernel),
            ("k0_pass_header_items", k0_k0_pass_header_items::k0_pass_header_items_w16 as Kernel),
            ("k0_pass_header", k0_k0_pass_header::k0_pass_header_w16 as Kernel),
            ("k0_pass_clear_items", k0_k0_pass_clear_items::k0_pass_clear_items_w16 as Kernel),
            ("k0_pass_clear", k0_k0_pass_clear::k0_pass_clear_w16 as Kernel),
        ],
        0x07502a78fb682554 => vec![
            ("delta_batch_in", intern_delta_batch_in::delta_batch_in_w16 as Kernel),
            ("delta_batch_out", intern_delta_batch_out::delta_batch_out_w16 as Kernel),
            ("delta_guard", intern_delta_guard::delta_guard_w16 as Kernel),
            ("intern_hash_items", intern_intern_hash_items::intern_hash_items_w16 as Kernel),
            ("intern_hash", intern_intern_hash::intern_hash_w16 as Kernel),
            ("intern_scan_items", intern_intern_scan_items::intern_scan_items_w16 as Kernel),
            ("intern_scan", intern_intern_scan::intern_scan_w16 as Kernel),
            ("intern_made_hash_items", intern_intern_made_hash_items::intern_made_hash_items_w16 as Kernel),
            ("intern_made_hash", intern_intern_made_hash::intern_made_hash_w16 as Kernel),
            ("intern_made_scan_items", intern_intern_made_scan_items::intern_made_scan_items_w16 as Kernel),
            ("intern_made_scan", intern_intern_made_scan::intern_made_scan_w16 as Kernel),
        ],
        0x0dd41318e9cc781d => vec![
            ("delta_batch_in", trace_delta_batch_in::delta_batch_in_w16 as Kernel),
            ("delta_batch_out", trace_delta_batch_out::delta_batch_out_w16 as Kernel),
            ("delta_guard", trace_delta_guard::delta_guard_w16 as Kernel),
            ("consolidate_sort_items", trace_consolidate_sort_items::consolidate_sort_items_w16 as Kernel),
            ("consolidate_sort", trace_consolidate_sort::consolidate_sort_w16 as Kernel),
            ("consolidate_passes_items", trace_consolidate_passes_items::consolidate_passes_items_w16 as Kernel),
            ("consolidate_passes", trace_consolidate_passes::consolidate_passes_w16 as Kernel),
            ("consolidate_passes_again", trace_consolidate_passes_again::consolidate_passes_again_w16 as Kernel),
            ("consolidate_segments_items", trace_consolidate_segments_items::consolidate_segments_items_w16 as Kernel),
            ("consolidate_segments", trace_consolidate_segments::consolidate_segments_w16 as Kernel),
            ("consolidate_count_items", trace_consolidate_count_items::consolidate_count_items_w16 as Kernel),
            ("consolidate_count", trace_consolidate_count::consolidate_count_w16 as Kernel),
            ("consolidate_open_items", trace_consolidate_open_items::consolidate_open_items_w16 as Kernel),
            ("consolidate_open", trace_consolidate_open::consolidate_open_w16 as Kernel),
            ("consolidate_place_items", trace_consolidate_place_items::consolidate_place_items_w16 as Kernel),
            ("consolidate_place", trace_consolidate_place::consolidate_place_w16 as Kernel),
            ("consolidate_rowsout_items", trace_consolidate_rowsout_items::consolidate_rowsout_items_w16 as Kernel),
            ("consolidate_rowsout", trace_consolidate_rowsout::consolidate_rowsout_w16 as Kernel),
            ("consolidate_digests_items", trace_consolidate_digests_items::consolidate_digests_items_w16 as Kernel),
            ("consolidate_digests", trace_consolidate_digests::consolidate_digests_w16 as Kernel),
            ("consolidate_pscan_items", trace_consolidate_pscan_items::consolidate_pscan_items_w16 as Kernel),
            ("consolidate_pscan", trace_consolidate_pscan::consolidate_pscan_w16 as Kernel),
            ("consolidate_ranks_items", trace_consolidate_ranks_items::consolidate_ranks_items_w16 as Kernel),
            ("consolidate_ranks", trace_consolidate_ranks::consolidate_ranks_w16 as Kernel),
            ("consolidate_xpasses_items", trace_consolidate_xpasses_items::consolidate_xpasses_items_w16 as Kernel),
            ("consolidate_xpasses", trace_consolidate_xpasses::consolidate_xpasses_w16 as Kernel),
            ("consolidate_xpasses_again", trace_consolidate_xpasses_again::consolidate_xpasses_again_w16 as Kernel),
            ("consolidate_places_items", trace_consolidate_places_items::consolidate_places_items_w16 as Kernel),
            ("consolidate_places", trace_consolidate_places::consolidate_places_w16 as Kernel),
            ("consolidate_ixplaces_items", trace_consolidate_ixplaces_items::consolidate_ixplaces_items_w16 as Kernel),
            ("consolidate_ixplaces", trace_consolidate_ixplaces::consolidate_ixplaces_w16 as Kernel),
            ("consolidate_enc_items", trace_consolidate_enc_items::consolidate_enc_items_w16 as Kernel),
            ("consolidate_enc", trace_consolidate_enc::consolidate_enc_w16 as Kernel),
            ("consolidate_encsum_items", trace_consolidate_encsum_items::consolidate_encsum_items_w16 as Kernel),
            ("consolidate_encsum", trace_consolidate_encsum::consolidate_encsum_w16 as Kernel),
            ("consolidate_encruns_items", trace_consolidate_encruns_items::consolidate_encruns_items_w16 as Kernel),
            ("consolidate_encruns", trace_consolidate_encruns::consolidate_encruns_w16 as Kernel),
            ("consolidate_enckeys_items", trace_consolidate_enckeys_items::consolidate_enckeys_items_w16 as Kernel),
            ("consolidate_enckeys", trace_consolidate_enckeys::consolidate_enckeys_w16 as Kernel),
            ("consolidate_encplan_items", trace_consolidate_encplan_items::consolidate_encplan_items_w16 as Kernel),
            ("consolidate_encplan", trace_consolidate_encplan::consolidate_encplan_w16 as Kernel),
            ("consolidate_encwords_items", trace_consolidate_encwords_items::consolidate_encwords_items_w16 as Kernel),
            ("consolidate_encwords", trace_consolidate_encwords::consolidate_encwords_w16 as Kernel),
            ("consolidate_stats_items", trace_consolidate_stats_items::consolidate_stats_items_w16 as Kernel),
            ("consolidate_stats", trace_consolidate_stats::consolidate_stats_w16 as Kernel),
            ("consolidate_ranges_items", trace_consolidate_ranges_items::consolidate_ranges_items_w16 as Kernel),
            ("consolidate_ranges", trace_consolidate_ranges::consolidate_ranges_w16 as Kernel),
            ("consolidate_sketch_items", trace_consolidate_sketch_items::consolidate_sketch_items_w16 as Kernel),
            ("consolidate_sketch", trace_consolidate_sketch::consolidate_sketch_w16 as Kernel),
            ("consolidate_seal_items", trace_consolidate_seal_items::consolidate_seal_items_w16 as Kernel),
            ("consolidate_seal", trace_consolidate_seal::consolidate_seal_w16 as Kernel),
            ("merge_sort_items", trace_merge_sort_items::merge_sort_items_w16 as Kernel),
            ("merge_sort", trace_merge_sort::merge_sort_w16 as Kernel),
            ("merge_passes_items", trace_merge_passes_items::merge_passes_items_w16 as Kernel),
            ("merge_passes", trace_merge_passes::merge_passes_w16 as Kernel),
            ("merge_passes_again", trace_merge_passes_again::merge_passes_again_w16 as Kernel),
            ("merge_segments_items", trace_merge_segments_items::merge_segments_items_w16 as Kernel),
            ("merge_segments", trace_merge_segments::merge_segments_w16 as Kernel),
            ("merge_count_items", trace_merge_count_items::merge_count_items_w16 as Kernel),
            ("merge_count", trace_merge_count::merge_count_w16 as Kernel),
            ("merge_open_items", trace_merge_open_items::merge_open_items_w16 as Kernel),
            ("merge_open", trace_merge_open::merge_open_w16 as Kernel),
            ("merge_place_items", trace_merge_place_items::merge_place_items_w16 as Kernel),
            ("merge_place", trace_merge_place::merge_place_w16 as Kernel),
            ("merge_rowsout_items", trace_merge_rowsout_items::merge_rowsout_items_w16 as Kernel),
            ("merge_rowsout", trace_merge_rowsout::merge_rowsout_w16 as Kernel),
            ("merge_digests_items", trace_merge_digests_items::merge_digests_items_w16 as Kernel),
            ("merge_digests", trace_merge_digests::merge_digests_w16 as Kernel),
            ("merge_pscan_items", trace_merge_pscan_items::merge_pscan_items_w16 as Kernel),
            ("merge_pscan", trace_merge_pscan::merge_pscan_w16 as Kernel),
            ("merge_ranks_items", trace_merge_ranks_items::merge_ranks_items_w16 as Kernel),
            ("merge_ranks", trace_merge_ranks::merge_ranks_w16 as Kernel),
            ("merge_xpasses_items", trace_merge_xpasses_items::merge_xpasses_items_w16 as Kernel),
            ("merge_xpasses", trace_merge_xpasses::merge_xpasses_w16 as Kernel),
            ("merge_xpasses_again", trace_merge_xpasses_again::merge_xpasses_again_w16 as Kernel),
            ("merge_places_items", trace_merge_places_items::merge_places_items_w16 as Kernel),
            ("merge_places", trace_merge_places::merge_places_w16 as Kernel),
            ("merge_ixplaces_items", trace_merge_ixplaces_items::merge_ixplaces_items_w16 as Kernel),
            ("merge_ixplaces", trace_merge_ixplaces::merge_ixplaces_w16 as Kernel),
            ("merge_enc_items", trace_merge_enc_items::merge_enc_items_w16 as Kernel),
            ("merge_enc", trace_merge_enc::merge_enc_w16 as Kernel),
            ("merge_encsum_items", trace_merge_encsum_items::merge_encsum_items_w16 as Kernel),
            ("merge_encsum", trace_merge_encsum::merge_encsum_w16 as Kernel),
            ("merge_encruns_items", trace_merge_encruns_items::merge_encruns_items_w16 as Kernel),
            ("merge_encruns", trace_merge_encruns::merge_encruns_w16 as Kernel),
            ("merge_enckeys_items", trace_merge_enckeys_items::merge_enckeys_items_w16 as Kernel),
            ("merge_enckeys", trace_merge_enckeys::merge_enckeys_w16 as Kernel),
            ("merge_encplan_items", trace_merge_encplan_items::merge_encplan_items_w16 as Kernel),
            ("merge_encplan", trace_merge_encplan::merge_encplan_w16 as Kernel),
            ("merge_encwords_items", trace_merge_encwords_items::merge_encwords_items_w16 as Kernel),
            ("merge_encwords", trace_merge_encwords::merge_encwords_w16 as Kernel),
            ("merge_stats_items", trace_merge_stats_items::merge_stats_items_w16 as Kernel),
            ("merge_stats", trace_merge_stats::merge_stats_w16 as Kernel),
            ("merge_ranges_items", trace_merge_ranges_items::merge_ranges_items_w16 as Kernel),
            ("merge_ranges", trace_merge_ranges::merge_ranges_w16 as Kernel),
            ("merge_sketch_items", trace_merge_sketch_items::merge_sketch_items_w16 as Kernel),
            ("merge_sketch", trace_merge_sketch::merge_sketch_w16 as Kernel),
            ("merge_seal_items", trace_merge_seal_items::merge_seal_items_w16 as Kernel),
            ("merge_seal", trace_merge_seal::merge_seal_w16 as Kernel),
            ("consolidate_header_items", trace_consolidate_header_items::consolidate_header_items_w16 as Kernel),
            ("consolidate_header", trace_consolidate_header::consolidate_header_w16 as Kernel),
            ("merge_header_items", trace_merge_header_items::merge_header_items_w16 as Kernel),
            ("merge_header", trace_merge_header::merge_header_w16 as Kernel),
        ],
        0xeda0a530bd830af1 => vec![
            ("delta_batch_in", house_delta_batch_in::delta_batch_in_w16 as Kernel),
            ("delta_batch_out", house_delta_batch_out::delta_batch_out_w16 as Kernel),
            ("delta_guard", house_delta_guard::delta_guard_w16 as Kernel),
            ("house_hash_items", house_house_hash_items::house_hash_items_w16 as Kernel),
            ("house_hash", house_house_hash::house_hash_w16 as Kernel),
            ("house_probe_items", house_house_probe_items::house_probe_items_w16 as Kernel),
            ("house_probe", house_house_probe::house_probe_w16 as Kernel),
            ("house_header_items", house_house_header_items::house_header_items_w16 as Kernel),
            ("house_header", house_house_header::house_header_w16 as Kernel),
            ("house_clear_items", house_house_clear_items::house_clear_items_w16 as Kernel),
            ("house_clear", house_house_clear::house_clear_w16 as Kernel),
        ],
        0x736e9fa983c0c4a5 => vec![
            ("delta_batch_in", chains_delta_batch_in::delta_batch_in_w16 as Kernel),
            ("delta_batch_out", chains_delta_batch_out::delta_batch_out_w16 as Kernel),
            ("delta_guard", chains_delta_guard::delta_guard_w16 as Kernel),
            ("chains_names_items", chains_chains_names_items::chains_names_items_w16 as Kernel),
            ("chains_names", chains_chains_names::chains_names_w16 as Kernel),
            ("chains_count_items", chains_chains_count_items::chains_count_items_w16 as Kernel),
            ("chains_count", chains_chains_count::chains_count_w16 as Kernel),
            ("chains_aggs_items", chains_chains_aggs_items::chains_aggs_items_w16 as Kernel),
            ("chains_aggs", chains_chains_aggs::chains_aggs_w16 as Kernel),
            ("chains_measure_items", chains_chains_measure_items::chains_measure_items_w16 as Kernel),
            ("chains_measure", chains_chains_measure::chains_measure_w16 as Kernel),
            ("chains_scan_items", chains_chains_scan_items::chains_scan_items_w16 as Kernel),
            ("chains_scan", chains_chains_scan::chains_scan_w16 as Kernel),
            ("chains_place_items", chains_chains_place_items::chains_place_items_w16 as Kernel),
            ("chains_place", chains_chains_place::chains_place_w16 as Kernel),
            ("chains_finish_items", chains_chains_finish_items::chains_finish_items_w16 as Kernel),
            ("chains_finish", chains_chains_finish::chains_finish_w16 as Kernel),
            ("plan_order_order_items", chains_plan_order_order_items::plan_order_order_items_w16 as Kernel),
            ("plan_order_order", chains_plan_order_order::plan_order_order_w16 as Kernel),
            ("plan_order_patterns_items", chains_plan_order_patterns_items::plan_order_patterns_items_w16 as Kernel),
            ("plan_order_patterns", chains_plan_order_patterns::plan_order_patterns_w16 as Kernel),
            ("plan_lines_fold_items", chains_plan_lines_fold_items::plan_lines_fold_items_w16 as Kernel),
            ("plan_lines_fold", chains_plan_lines_fold::plan_lines_fold_w16 as Kernel),
            ("plan_lines_list_items", chains_plan_lines_list_items::plan_lines_list_items_w16 as Kernel),
            ("plan_lines_list", chains_plan_lines_list::plan_lines_list_w16 as Kernel),
        ],
        0xb83ba2c1811b9513 => vec![
            ("delta_batch_in", wave_delta_batch_in::delta_batch_in_w16 as Kernel),
            ("delta_batch_out", wave_delta_batch_out::delta_batch_out_w16 as Kernel),
            ("delta_guard", wave_delta_guard::delta_guard_w16 as Kernel),
            ("wave_seed_open_items", wave_wave_seed_open_items::wave_seed_open_items_w16 as Kernel),
            ("wave_seed_open", wave_wave_seed_open::wave_seed_open_w16 as Kernel),
            ("wave_seed_seed_items", wave_wave_seed_seed_items::wave_seed_seed_items_w16 as Kernel),
            ("wave_seed_seed", wave_wave_seed_seed::wave_seed_seed_w16 as Kernel),
            ("wave_source_count_items", wave_wave_source_count_items::wave_source_count_items_w16 as Kernel),
            ("wave_source_count", wave_wave_source_count::wave_source_count_w16 as Kernel),
            ("wave_source_scan_items", wave_wave_source_scan_items::wave_source_scan_items_w16 as Kernel),
            ("wave_source_scan", wave_wave_source_scan::wave_source_scan_w16 as Kernel),
            ("wave_source_write_items", wave_wave_source_write_items::wave_source_write_items_w16 as Kernel),
            ("wave_source_write", wave_wave_source_write::wave_source_write_w16 as Kernel),
            ("wave_join_count_items", wave_wave_join_count_items::wave_join_count_items_w16 as Kernel),
            ("wave_join_count", wave_wave_join_count::wave_join_count_w16 as Kernel),
            ("wave_join_scan_items", wave_wave_join_scan_items::wave_join_scan_items_w16 as Kernel),
            ("wave_join_scan", wave_wave_join_scan::wave_join_scan_w16 as Kernel),
            ("wave_join_write_items", wave_wave_join_write_items::wave_join_write_items_w16 as Kernel),
            ("wave_join_write", wave_wave_join_write::wave_join_write_w16 as Kernel),
            ("wave_semi_count_items", wave_wave_semi_count_items::wave_semi_count_items_w16 as Kernel),
            ("wave_semi_count", wave_wave_semi_count::wave_semi_count_w16 as Kernel),
            ("wave_semi_scan_items", wave_wave_semi_scan_items::wave_semi_scan_items_w16 as Kernel),
            ("wave_semi_scan", wave_wave_semi_scan::wave_semi_scan_w16 as Kernel),
            ("wave_semi_write_items", wave_wave_semi_write_items::wave_semi_write_items_w16 as Kernel),
            ("wave_semi_write", wave_wave_semi_write::wave_semi_write_w16 as Kernel),
            ("wave_filter_count_items", wave_wave_filter_count_items::wave_filter_count_items_w16 as Kernel),
            ("wave_filter_count", wave_wave_filter_count::wave_filter_count_w16 as Kernel),
            ("wave_filter_scan_items", wave_wave_filter_scan_items::wave_filter_scan_items_w16 as Kernel),
            ("wave_filter_scan", wave_wave_filter_scan::wave_filter_scan_w16 as Kernel),
            ("wave_filter_write_items", wave_wave_filter_write_items::wave_filter_write_items_w16 as Kernel),
            ("wave_filter_write", wave_wave_filter_write::wave_filter_write_w16 as Kernel),
            ("wave_map_count_items", wave_wave_map_count_items::wave_map_count_items_w16 as Kernel),
            ("wave_map_count", wave_wave_map_count::wave_map_count_w16 as Kernel),
            ("wave_map_scan_items", wave_wave_map_scan_items::wave_map_scan_items_w16 as Kernel),
            ("wave_map_scan", wave_wave_map_scan::wave_map_scan_w16 as Kernel),
            ("wave_map_write_items", wave_wave_map_write_items::wave_map_write_items_w16 as Kernel),
            ("wave_map_write", wave_wave_map_write::wave_map_write_w16 as Kernel),
            ("wave_head_count_items", wave_wave_head_count_items::wave_head_count_items_w16 as Kernel),
            ("wave_head_count", wave_wave_head_count::wave_head_count_w16 as Kernel),
            ("wave_head_size_items", wave_wave_head_size_items::wave_head_size_items_w16 as Kernel),
            ("wave_head_size", wave_wave_head_size::wave_head_size_w16 as Kernel),
            ("wave_head_claim_items", wave_wave_head_claim_items::wave_head_claim_items_w16 as Kernel),
            ("wave_head_claim", wave_wave_head_claim::wave_head_claim_w16 as Kernel),
            ("wave_head_groups_items", wave_wave_head_groups_items::wave_head_groups_items_w16 as Kernel),
            ("wave_head_groups", wave_wave_head_groups::wave_head_groups_w16 as Kernel),
            ("wave_head_settle_items", wave_wave_head_settle_items::wave_head_settle_items_w16 as Kernel),
            ("wave_head_settle", wave_wave_head_settle::wave_head_settle_w16 as Kernel),
            ("wave_head_room_items", wave_wave_head_room_items::wave_head_room_items_w16 as Kernel),
            ("wave_head_room", wave_wave_head_room::wave_head_room_w16 as Kernel),
            ("wave_head_window_items", wave_wave_head_window_items::wave_head_window_items_w16 as Kernel),
            ("wave_head_window", wave_wave_head_window::wave_head_window_w16 as Kernel),
            ("wave_head_scan_items", wave_wave_head_scan_items::wave_head_scan_items_w16 as Kernel),
            ("wave_head_scan", wave_wave_head_scan::wave_head_scan_w16 as Kernel),
            ("wave_head_write_items", wave_wave_head_write_items::wave_head_write_items_w16 as Kernel),
            ("wave_head_write", wave_wave_head_write::wave_head_write_w16 as Kernel),
            ("wave_retract_scan_items", wave_wave_retract_scan_items::wave_retract_scan_items_w16 as Kernel),
            ("wave_retract_scan", wave_wave_retract_scan::wave_retract_scan_w16 as Kernel),
            ("wave_retract_write_items", wave_wave_retract_write_items::wave_retract_write_items_w16 as Kernel),
            ("wave_retract_write", wave_wave_retract_write::wave_retract_write_w16 as Kernel),
            ("wave_gate_lowest_items", wave_wave_gate_lowest_items::wave_gate_lowest_items_w16 as Kernel),
            ("wave_gate_lowest", wave_wave_gate_lowest::wave_gate_lowest_w16 as Kernel),
            ("wave_gate_gate_items", wave_wave_gate_gate_items::wave_gate_gate_items_w16 as Kernel),
            ("wave_gate_gate", wave_wave_gate_gate::wave_gate_gate_w16 as Kernel),
            ("wave_gate_pick_items", wave_wave_gate_pick_items::wave_gate_pick_items_w16 as Kernel),
            ("wave_gate_pick", wave_wave_gate_pick::wave_gate_pick_w16 as Kernel),
            ("wave_head_header_items", wave_wave_head_header_items::wave_head_header_items_w16 as Kernel),
            ("wave_head_header", wave_wave_head_header::wave_head_header_w16 as Kernel),
            ("wave_head_clear_items", wave_wave_head_clear_items::wave_head_clear_items_w16 as Kernel),
            ("wave_head_clear", wave_wave_head_clear::wave_head_clear_w16 as Kernel),
            ("wave_retract_header_items", wave_wave_retract_header_items::wave_retract_header_items_w16 as Kernel),
            ("wave_retract_header", wave_wave_retract_header::wave_retract_header_w16 as Kernel),
            ("wave_retract_clear_items", wave_wave_retract_clear_items::wave_retract_clear_items_w16 as Kernel),
            ("wave_retract_clear", wave_wave_retract_clear::wave_retract_clear_w16 as Kernel),
        ],
        0xc133f7fac6b9bbcf => vec![
            ("delta_batch_in", program_delta_batch_in::delta_batch_in_w16 as Kernel),
            ("delta_batch_out", program_delta_batch_out::delta_batch_out_w16 as Kernel),
            ("delta_guard", program_delta_guard::delta_guard_w16 as Kernel),
            ("uglycl_gate_run_items", program_uglycl_gate_run_items::uglycl_gate_run_items_w16 as Kernel),
            ("uglycl_gate_run", program_uglycl_gate_run::uglycl_gate_run_w16 as Kernel),
        ],
        0x96e6408f56bef9ca => vec![
            ("delta_batch_in", refs_delta_batch_in::delta_batch_in_w16 as Kernel),
            ("delta_batch_out", refs_delta_batch_out::delta_batch_out_w16 as Kernel),
            ("delta_guard", refs_delta_guard::delta_guard_w16 as Kernel),
            ("refs_header_items", refs_refs_header_items::refs_header_items_w16 as Kernel),
            ("refs_header", refs_refs_header::refs_header_w16 as Kernel),
        ],
        0xcc8c8318d800e88e => vec![
            ("delta_batch_in", square_delta_batch_in::delta_batch_in_w16 as Kernel),
            ("delta_batch_out", square_delta_batch_out::delta_batch_out_w16 as Kernel),
            ("delta_guard", square_delta_guard::delta_guard_w16 as Kernel),
            ("square_map_items", square_square_map_items::square_map_items_w16 as Kernel),
            ("square_map", square_square_map::square_map_w16 as Kernel),
        ],
        0xc0700788b60b29a2 => vec![
            ("delta_batch_in", cube_delta_batch_in::delta_batch_in_w16 as Kernel),
            ("delta_batch_out", cube_delta_batch_out::delta_batch_out_w16 as Kernel),
            ("delta_guard", cube_delta_guard::delta_guard_w16 as Kernel),
            ("square_map_items", cube_square_map_items::square_map_items_w16 as Kernel),
            ("square_map", cube_square_map::square_map_w16 as Kernel),
        ],
        _ => Vec::new(),
    }
}
