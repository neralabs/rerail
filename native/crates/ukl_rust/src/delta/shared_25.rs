//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_size_inner`, called.
pub(super) unsafe fn i6b6ff9e41480d252(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v36: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<2>;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v107: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v119: u32;
	let mut v120: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v144: u32;
	let mut v123: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: u32;
	let mut v127: R<2>;
	let mut v129: u32;
	let mut v130: R<2>;
	let mut v131: u32;
	let mut v135: u32;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: u32;
	let mut v179: u32;
	let mut v172: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v169: u32;
	let mut v176: bool;
	let mut v170: u32;
	let mut v158: u32;
	let mut v193: u32;
	let mut v194: u64;
	let mut v161: u32;
	let mut v162: R<2>;
	let mut v163: u32;
	let mut v206: u32;
	let mut v199: u32;
	let mut v212: u32;
	v7 = k;
	v36 = 0u32;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(7936);
	v55 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(38912);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v60 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v7, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v7, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			v111 = cne_r(v79, splat(0u32 as u32));
			v112 = and_r(v98, v111);
			v113 = orr_r(v97, v112);
			v114 = bic_r(v98, v113);
			v115 = any(&v114);
			if v115 {
				'b17: {
					v119 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v120 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v114, v54, v119);
					if v115 {
						v146 = v120.wrapping_add(320u64);
						v147 = (((v146 as u64)) as *const u32).read_unaligned();
						if ((0u32 < v147)) {
							(v123, v124, v125, v126, v127) = (0u32, splat(v36 as u32), splat(v36 as u32), 0u32, splat(v36 as u32));
							'l18: loop {
								'b26: {
									v129 = (((v120.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v130 = bsl_r(v114, splat(v129 as u32), v124);
									v131 = v129;
									v135 = 384u32.wrapping_add(4u32.wrapping_mul(v131.wrapping_mul(v123).wrapping_add(3u32)));
									v136 = bsl_r(v114, splat(v135 as u32), v125);
									v137 = v135;
									v140 = (((v120.wrapping_add(((v137 as u64))) as u64)) as *const u32).read_unaligned();
									if ((v140.wrapping_shr(28u32 as u32) == 6u32)) {
										v153 = v126.wrapping_add(1u32);
										v156 = v153;
										break 'b26;
									} else {
										v156 = v126;
										break 'b26;
									}
								}
								if v115 {
									v158 = v123.wrapping_add(1u32);
									if v115 {
										v161 = (((v146 as u64)) as *const u32).read_unaligned();
										v162 = bsl_r(v114, splat(v161 as u32), v127);
										v163 = v161;
										if ((v158 < v163)) {
											(v123, v124, v125, v126, v127) = (v158, v130, v136, v156, v162);
											continue 'l18;
										} else {
											v144 = v156;
											break 'b17;
										}
									} else {
										v144 = v156;
										break 'b17;
									}
								} else {
									v144 = v156;
									break 'b17;
								}
							}
						} else {
							v144 = 0u32;
							break 'b17;
						}
					} else {
						v144 = 0u32;
						break 'b17;
					}
				}
				'b25: {
					if v115 {
						v179 = 2u32.wrapping_mul(v144);
						if ((16u32 < v179)) {
							v169 = 16u32;
							'l27: loop {
								v170 = v169.wrapping_mul(2u32);
								if v115 {
									if ((v170 < v179)) {
										v169 = v170;
										continue 'l27;
									} else {
										v172 = v170;
										break 'b25;
									}
								} else {
									v172 = v170;
									break 'b25;
								}
							}
						} else {
							v172 = 16u32;
							break 'b25;
						}
					} else {
						v172 = 16u32;
						break 'b25;
					}
				}
				v176 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v114, v76, 4u32, ((384u32.wrapping_add(16u32.wrapping_mul(v172)) as u64)));
				if ((!v176)) {
					return ;
				} else {
					if v115 {
						v193 = (((v68.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v194 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v114, v54, v193);
						(((v194.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v172);
						if v115 {
							v206 = 4u32.wrapping_mul(v172);
							if ((0u32 < v206)) {
								v199 = 0u32;
								'l46: loop {
									(((v194.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v199)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
									if v115 {
										v212 = v199.wrapping_add(1u32);
										if v115 {
											if ((v212 < v206)) {
												v199 = v212;
												continue 'l46;
											} else {
												return ;
											}
										} else {
											return ;
										}
									} else {
										return ;
									}
								}
							} else {
								return ;
							}
						} else {
							return ;
						}
					} else {
						return ;
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `replace_rows_header_items`'s chunk of every lane.
pub(super) unsafe fn i6bc113c43ee5b252(cx: Cx) {
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	ib5aee8ed7e56a1cd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_sketch_items`'s chunk of every lane.
pub(super) unsafe fn i6d200cdfaa2e9272(cx: Cx) {
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i5b8a3594c96db459(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `order_passes_again`'s chunk of every lane.
pub(super) unsafe fn i6d335da1dbad6886(cx: Cx) {
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i1795860322d10827(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_header_items_inner`, called.
pub(super) unsafe fn i6d38d53e6bd4d1a0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words2(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_rows_get`, called.
pub(super) unsafe fn i6d81a54d447e5a6a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: u64;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i7438aefdbd1dc525(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `merge_seal_inner`, called.
pub(super) unsafe fn i6d8f26d00a05738c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<2>;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v109: R<2>;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v145: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v161: u64;
	let mut v163: u64;
	let mut v169: u64;
	let mut v171: u32;
	let mut v174: u64;
	let mut v176: u32;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			v113 = cne_r(v81, splat(0u32 as u32));
			v114 = and_r(v100, v113);
			v115 = orr_r(v99, v114);
			v116 = bic_r(v100, v115);
			v117 = any(&v116);
			if v117 {
				'b15: {
					v120 = (cx.fp as u64).wrapping_add(19968);
					v121 = (cx.fp as u64).wrapping_add(26624);
					i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v116, v53, v67, v70, false);
					v123 = (cx.fp as u64).wrapping_add(57856);
					core::ptr::copy((v123 as u64) as *const u8, (v121 as u64) as *mut u8, 208);
					core::ptr::copy((v121 as u64) as *const u8, (v120 as u64) as *mut u8, 208);
					v127 = (((v121.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v128 = (cx.fp as u64).wrapping_add(33280);
					v129 = v67.wrapping_add(4u64);
					v130 = (((v129 as u64)) as *const u32).read_unaligned();
					v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v116, v53, v130);
					v132 = (cx.fp as u64).wrapping_add(35328);
					i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v116, v131, v127);
					v134 = (cx.fp as u64).wrapping_add(41472);
					core::ptr::copy((v134 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					core::ptr::copy((v132 as u64) as *const u8, (v128 as u64) as *mut u8, 64);
					v138 = (((v132.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v139 = (((v129 as u64)) as *const u32).read_unaligned();
					v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v116, v53, v139);
					v141 = (cx.fp as u64).wrapping_add(38400);
					core::ptr::copy((v128 as u64) as *const u8, (v141 as u64) as *mut u8, 64);
					v143 = (((v141 as u64)) as *const u64).read_unaligned();
					v145 = (((v143.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((!((v145 != 0u32)))) {
						i8968730c8438a286(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v116, v120, v140);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					if692e20fe45e62b6(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v116, v120, v128, v140, 0u64);
					core::ptr::copy((v128 as u64) as *const u8, (v141 as u64) as *mut u8, 64);
					v155 = (((v141 as u64)) as *const u64).read_unaligned();
					v157 = (((v155.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((!((v157 != 0u32)))) {
						v161 = v78.wrapping_add(372u64);
						v163 = (((v140.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
						(((v161 as u64)) as *mut u32).write_unaligned(((v163 as u32)));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				core::ptr::copy((v128 as u64) as *const u8, (v141 as u64) as *mut u8, 64);
				v169 = (((v141 as u64)) as *const u64).read_unaligned();
				v171 = (((v169.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				if ((v171 != 0u32)) {
					v174 = v78.wrapping_add(360u64);
					v176 = (((v138.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					(((v174 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v176)));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_known_mask`, called.
pub(super) unsafe fn i6df9434145f9d84e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: u32;
	let mut v10: bool;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v28: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v62: u32;
	'b4: {
		v0 = k;
		v4 = 0u32;
		v10 = false;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26, v27) = (v0, 0u32, splat(v4 as u32), splat(v4 as u32), splat(if v10 { u32::MAX } else { 0 }), splat(0u32 as u32));
			'l3: loop {
				v28 = any(&v22);
				if v28 {
					v33 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v22);
					v34 = bsl_r(v22, v33, v24);
					v36 = clt_r(splat(v23 as u32), v34);
					v37 = and_r(v22, v36);
					v38 = any(&v37);
					if v38 {
						v45 = bsl_r(v37, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v23))) as u32)), v25);
						v48 = lda_u32(add64(a0, cat_w(v45, R([vdupq_n_u32(0); 2]))), v37);
						v49 = ceq_r(v48, splat(2u32 as u32));
						v51 = orr_r(v49, ceq_r(v48, splat(4u32 as u32)));
						v54 = bsl_r(v37, orr_r(v51, ceq_r(v48, splat(5u32 as u32))), v26);
						v55 = v54;
						v56 = and_r(v37, v55);
						v59 = bsl_r(v56, orr_r(v27, splat(1u32.wrapping_shl(v23 as u32) as u32)), v27);
						if v38 {
							v62 = v23.wrapping_add(1u32);
							(v22, v23, v24, v25, v26, v27) = (v37, v62, v34, v45, v54, v59);
							continue 'l3;
						} else {
							v20 = v59;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v18 = i475298e41aafff84(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `wv_put`, called.
pub(super) unsafe fn i6e527249f8034f58(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v66: R<2>;
	let mut v57: u32;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v80: R<2>;
	let mut v68: bool;
	let mut v70: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 2])));
					if ((v27 == 3u32)) {
						v66 = splat(0u32 as u32);
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a1), splat(v27 as u32))));
						v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v61), 1);
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words2(v29); stj_u32(v2, v66, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	{ let i = words2(v34); stj_u32(v2, mul_r(v44, a4), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		{ let i = words2(v80); stj_u32(v51, a6, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `cache_is_key`, called.
pub(super) unsafe fn i6e5fb13b66fc8a82(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v41: R<4>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v70: u32;
	'b5: {
		v3 = k;
		v11 = 0u32;
		v16 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v18 = cne_r(v17, a2);
		v19 = v18;
		v20 = bic_r(v3, v19);
		v21 = add_r(a1, splat(4u32 as u32));
		v24 = ld_u32(base_on(&v20, 0u64.wrapping_add((a0 as u64))), ix_on(v20, v21), 1);
		v27 = orr_r(v18, cne_r(v24, splat(a3 as u32)));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			'b8: {
				if v30 {
					if ((0u32 < a3)) {
						(v36, v37, v38, v39, v40) = (v29, 0u32, splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v28);
						'l9: loop {
							v41 = add64(v16, splat64(8u64 as u64));
							v43 = (2u32.wrapping_mul(v37) as u64);
							v45 = ld_u16(base_on(&v36, 0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v43 as u64))), ix_on(v36, a1), 1);
							v47 = bsl_r(v36, v45, v38);
							v51 = lda_u32(add64(a4, splat64((((v37 as u64)).wrapping_mul(4u64)) as u64)), v36);
							v53 = cne_r(v47, v51);
							v54 = and_r(v36, v53);
							v55 = bsl_r(v54, splat(if false { u32::MAX } else { 0 }), v39);
							v56 = orr_r(v40, v54);
							v57 = bic_r(v36, v56);
							v58 = any(&v57);
							if v58 {
								v70 = v37.wrapping_add(1u32);
								if v58 {
									if ((v70 < a3)) {
										(v36, v37, v38, v39, v40) = (v57, v70, v47, v55, v56);
										continue 'l9;
									} else {
										(v60, v61) = (v56, v55);
										break 'b8;
									}
								} else {
									(v60, v61) = (v56, v55);
									break 'b8;
								}
							} else {
								(v60, v61) = (v56, v55);
								break 'b8;
							}
						}
					} else {
						(v60, v61) = (v28, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v60, v61) = (v28, splat(if false { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v62 = bic_r(v29, v60);
			v63 = bsl_r(v62, splat(if true { u32::MAX } else { 0 }), v61);
			v34 = v63;
			break 'b5;
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v34;
}

/// `merge_places_items`'s chunk of every lane.
pub(super) unsafe fn i6ea08403b956f34f(cx: Cx) {
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	icf23934df1026130(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `bloom_word_at`, called.
pub(super) unsafe fn i6ec30dd94cf2bb13(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	v2 = k;
	v10 = id6a965b73ad84410(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a1, bsl_r(v2, { let w0 = words2(a3); let w1 = words2(a2); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])));
	v12 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v10));
	v15 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v12), 1);
	v16 = lo::<2, 4>(v15);
	v19 = cat_w(and_r(v16, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v16), 1);
	v26 = lo::<2, 4>(add64(v19, mul64(sx64(v22), splat64((8i64 as i64) as u64))));
	return add_r(v26, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words2(a3); let w1 = words2(a2); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))));
}

/// `enc_raw`, called.
pub(super) unsafe fn i6ecda316bc43498c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v8: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<4>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v131: R<2>;
	let mut v133: R<4>;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0i64;
		v20 = lda_u32(a1, v0);
		v22 = ceq_r(v20, splat(0u32 as u32));
		v23 = and_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v27 = lda_u32(add64(a1, splat64(16u64 as u64)), v23);
			v28 = add_r(v27, splat(a2 as u32));
			v30 = lda_u32(add64(a1, splat64(4u64 as u64)), v23);
			v31 = id86310ee1ec8f533(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v23, a0, v28, v30);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v5, splat64(v8 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v0, v34);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v39 = lda_u32(a1, v36);
				v41 = ceq_r(v39, splat(1u32 as u32));
				v42 = and_r(v36, v41);
				v43 = any(&v42);
				if v43 {
					v48 = add64(a1, splat64(12u64 as u64));
					v49 = lda_u32(v48, v42);
					v50 = i83fdc160cdb4580f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v42, a0, v49, a2);
					v52 = lda_u64(add64(a0, splat64(216u64 as u64)), v42);
					v53 = lda_u32(v48, v42);
					v54 = ie13b45569180941e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v42, v52, v53);
					v55 = id86310ee1ec8f533(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v42, a0, v50, v54);
					v56 = bsl_w(v42, v55, v35);
					v57 = orr_r(v34, v42);
					(v60, v61) = (v57, v56);
					break 'b9;
				} else {
					(v60, v61) = (v34, v35);
					break 'b9;
				}
			}
			v62 = bic_r(v36, v60);
			v63 = any(&v62);
			if v63 {
				'b14: {
					v65 = lda_u32(a1, v62);
					v67 = ceq_r(v65, splat(2u32 as u32));
					v68 = and_r(v62, v67);
					v69 = any(&v68);
					if v69 {
						v73 = lda_u32(add64(a1, splat64(12u64 as u64)), v68);
						v74 = i83fdc160cdb4580f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v68, a0, v73, a2);
						v76 = bsl_w(v68, cat_w(v74, R([vdupq_n_u32(0); 2])), v61);
						v77 = orr_r(v60, v68);
						(v80, v81) = (v77, v76);
						break 'b14;
					} else {
						(v80, v81) = (v60, v61);
						break 'b14;
					}
				}
				v82 = bic_r(v62, v80);
				v83 = any(&v82);
				if v83 {
					'b19: {
						v85 = lda_u32(a1, v82);
						v87 = ceq_r(v85, splat(3u32 as u32));
						v88 = and_r(v82, v87);
						v89 = any(&v88);
						if v89 {
							v93 = lda_u64(add64(a0, splat64(240u64 as u64)), v88);
							v95 = lda_u32(add64(a0, splat64(296u64 as u64)), v88);
							v97 = lda_u32(add64(a1, splat64(12u64 as u64)), v88);
							v99 = lda_u32(add64(a0, splat64(304u64 as u64)), v88);
							v106 = lda_u64(add64(v93, cat_w(add_r(v95, mul_r(splat(8u32 as u32), add_r(mul_r(v97, v99), splat(a2 as u32)))), R([vdupq_n_u32(0); 2]))), v88);
							v107 = bsl_w(v88, v106, v81);
							v108 = orr_r(v80, v88);
							(v111, v112) = (v108, v107);
							break 'b19;
						} else {
							(v111, v112) = (v80, v81);
							break 'b19;
						}
					}
					v113 = bic_r(v82, v111);
					v114 = any(&v113);
					if v114 {
						v117 = lda_u64(add64(a0, splat64(240u64 as u64)), v113);
						v119 = lda_u32(add64(a0, splat64(292u64 as u64)), v113);
						v121 = lda_u32(add64(a1, splat64(12u64 as u64)), v113);
						v123 = lda_u32(add64(a0, splat64(304u64 as u64)), v113);
						v131 = lda_u32(add64(v117, cat_w(add_r(v119, mul_r(splat(4u32 as u32), add_r(mul_r(v121, add_r(v123, splat(1u32 as u32))), splat(a2 as u32)))), R([vdupq_n_u32(0); 2]))), v113);
						v133 = bsl_w(v113, cat_w(v131, R([vdupq_n_u32(0); 2])), v112);
						v46 = v133;
						break 'b8;
					} else {
						v46 = v112;
						break 'b8;
					}
				} else {
					v46 = v81;
					break 'b8;
				}
			} else {
				v46 = v61;
				break 'b8;
			}
		} else {
			v46 = v35;
			break 'b8;
		}
	}
	return v46;
}

/// `sk_group_add_own_rows`, called.
pub(super) unsafe fn i6ed2b49bf48a45e1(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32, a3: u32, a4: u32) {
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v11: R<4>;
	let mut v13: bool;
	let mut v17: u32;
	v1 = k;
	if ((a3 < a4)) {
		v10 = a3;
		'l3: loop {
			v11 = i19f407cd56689525(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a1, v10, a2);
			ic3713e87d29f94a5(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, v11, 1u64);
			v13 = any(&v1);
			if v13 {
				v17 = v10.wrapping_add(1u32);
				if v13 {
					if ((v17 < a4)) {
						v10 = v17;
						continue 'l3;
					} else {
						return ;
					}
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `wv_mode`, called.
pub(super) unsafe fn i6f00402662c89b3d(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: u64, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v166: R<4>;
	'b3: {
		v6 = k;
		v26 = add_r(a5, splat(12u32 as u32));
		v29 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v26), 1);
		v30 = and_r(v29, splat(255u32 as u32));
		v33 = lda_u32(add64(add64(a1, splat64(32u64 as u64)), splat64(4u64 as u64)), v6);
		v34 = add_r(a5, splat(32u32 as u32));
		v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v34), 1);
		v38 = ceq_r(v37, splat(2u32 as u32));
		v40 = orr_r(v38, ceq_r(v37, splat(4u32 as u32)));
		v42 = orr_r(v40, ceq_r(v37, splat(5u32 as u32)));
		v43 = v42;
		v44 = and_r(v6, v43);
		v45 = any(&v44);
		if v45 {
			v47 = i42a08ed0a5040003(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v44, a0, a1, a2, a3, a4, v34);
			v49 = bsl_r(v44, ne64(v47, a2), v42);
			v52 = v49;
			break 'b3;
		} else {
			v52 = v42;
			break 'b3;
		}
	}
	'b8: {
		v53 = v52;
		v54 = and_r(v6, v53);
		v55 = 0u64.wrapping_shl(32u64 as u32);
		v56 = bic_r(v6, v54);
		v57 = any(&v56);
		if v57 {
			v60 = ceq_r(v30, splat(6u32 as u32));
			v61 = and_r(v56, v60);
			v62 = 1u64.wrapping_shl(32u64 as u32);
			v63 = bsl_w(v61, splat64(v62 as u64), splat64(v55 as u64));
			v64 = orr_r(v54, v61);
			v65 = bic_r(v56, v64);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v71 = ceq_r(v30, splat(2u32 as u32));
					v72 = v71;
					v73 = bic_r(v65, v72);
					v74 = ceq_r(v30, splat(3u32 as u32));
					v75 = v74;
					v76 = bic_r(v73, v75);
					v82 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v73, bsl_r(v76, splat(1u32 as u32), splat(2u32 as u32)), splat(3u32 as u32))))));
					v83 = add_r(a5, splat(48u32 as u32));
					v86 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v65, v82), 1);
					v87 = ceq_r(v86, splat(2u32 as u32));
					v89 = orr_r(v87, ceq_r(v86, splat(4u32 as u32)));
					v92 = orr_r(v89, ceq_r(v86, splat(5u32 as u32)));
					v93 = and_r(v65, v92);
					v94 = any(&v93);
					if v94 {
						v97 = i42a08ed0a5040003(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v93, a0, a1, a2, a3, a4, v82);
						v98 = lt64s(v97, splat64((0i64 as i64) as u64));
						v102 = orr_r(v98, ge64s(v97, cat_w(v33, R([vdupq_n_u32(0); 2]))));
						v103 = and_r(v93, v102);
						v104 = bsl_w(v103, splat64(v55 as u64), v63);
						v105 = orr_r(v64, v103);
						v106 = bic_r(v93, v105);
						v109 = bsl_w(v106, orr_r(splat64(v62 as u64), v97), v104);
						v110 = orr_r(v105, v106);
						(v113, v114) = (v110, v109);
						break 'b11;
					} else {
						(v113, v114) = (v64, v63);
						break 'b11;
					}
				}
				v115 = bic_r(v65, v113);
				v116 = any(&v115);
				if v116 {
					'b16: {
						v118 = orr_r(v71, v74);
						v119 = v118;
						v120 = and_r(v115, v119);
						v121 = any(&v120);
						if v121 {
							v126 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v120, v83), 1);
							v127 = ceq_r(v126, splat(2u32 as u32));
							v129 = orr_r(v127, ceq_r(v126, splat(4u32 as u32)));
							v132 = bsl_r(v120, orr_r(v129, ceq_r(v126, splat(5u32 as u32))), v118);
							v135 = v132;
							break 'b16;
						} else {
							v135 = v118;
							break 'b16;
						}
					}
					'b19: {
						v136 = v135;
						v137 = and_r(v115, v136);
						v138 = any(&v137);
						if v138 {
							v140 = i42a08ed0a5040003(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v137, a0, a1, a2, a3, a4, v83);
							v141 = lt64s(v140, splat64((0i64 as i64) as u64));
							v145 = orr_r(v141, ge64s(v140, cat_w(v33, R([vdupq_n_u32(0); 2]))));
							v146 = and_r(v137, v145);
							v147 = bsl_w(v146, splat64(v55 as u64), v114);
							v148 = orr_r(v113, v146);
							v149 = bic_r(v137, v148);
							v150 = 2u64.wrapping_shl(32u64 as u32);
							v153 = bsl_w(v149, orr_r(splat64(v150 as u64), v140), v147);
							v154 = orr_r(v148, v149);
							(v157, v158) = (v154, v153);
							break 'b19;
						} else {
							(v157, v158) = (v113, v114);
							break 'b19;
						}
					}
					v159 = bic_r(v115, v157);
					v161 = ceq_r(v33, splat(0u32 as u32));
					v162 = bic_r(v159, v161);
					v166 = bsl_w(v159, shl64(cat_w(bsl_r(v162, splat(3u32 as u32), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v158);
					v69 = v166;
					break 'b8;
				} else {
					v69 = v114;
					break 'b8;
				}
			} else {
				v69 = v63;
				break 'b8;
			}
		} else {
			v69 = splat64(v55 as u64);
			break 'b8;
		}
	}
	return v69;
}

/// `clif_f17_parent`, called.
pub(super) unsafe fn i6f082b8578a1a27b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: u32;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v49: R<2>;
	let mut v61: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	'b4: {
		v2 = k;
		v7 = 0u32;
		v17 = i56e7040f14f4d86d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
		v19 = lo::<2, 4>(shr64(v17, (32u64 as u32) % 64));
		v20 = lo::<2, 4>(v17);
		v25 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
		v28 = add_r(add_r(splat(4u32 as u32), mul_r(splat(3u32 as u32), v25)), v20);
		v29 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v19, v28, 1u32);
		v30 = lo::<2, 4>(v29);
		v31 = cge_r(v30, splat(240u32 as u32));
		v34 = and_r(v31, cne_r(v30, splat(255u32 as u32)));
		v35 = bic_r(v2, v34);
		v37 = bsl_r(v35, splat(0u32 as u32), sub_r(v30, splat(239u32 as u32)));
		v38 = sub_r(a3, v37);
		v40 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v19, sub_r(v28, v37), 1u32);
		v41 = lo::<2, 4>(v40);
		v43 = ceq_r(v41, splat(255u32 as u32));
		v44 = and_r(v2, v43);
		v45 = any(&v44);
		if v45 {
			(v58, v59, v60) = (v44, v44, splat(v7 as u32));
			'l3: loop {
				v61 = any(&v58);
				if v61 {
					v63 = iota(cx.lid0 % 32);
					v64 = (words2(v63)[first(&v58) & 7] as u32);
					v66 = ceq_r(v63, splat(v64 as u32));
					v67 = and_r(v58, v66);
					v68 = (l64(a0)[first(&v67) & 7] as u64);
					v69 = (l64(a1)[first(&v67) & 7] as u64);
					v70 = (l64(a2)[first(&v67) & 7] as u64);
					v71 = (words2(v38)[first(&v67) & 7] as u32);
					v72 = ic4fce85fa540715a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v67, v68, v69, v70, 4u32, v71);
					v73 = bsl_r(v67, splat(v72 as u32), v60);
					v74 = bic_r(v58, v67);
					(v58, v59, v60) = (v74, v67, v73);
					continue 'l3;
				} else {
					v76 = bsl_r(v44, v60, v41);
					v49 = v76;
					break 'b4;
				}
			}
		} else {
			v49 = v41;
			break 'b4;
		}
	}
	v50 = ceq_r(v49, splat(0u32 as u32));
	v53 = orr_r(v50, cgt_r(v49, v38));
	v54 = bic_r(v2, v53);
	return bsl_r(v54, sub_r(v38, v49), splat(4294967295u32 as u32));
}

/// `clif_rel_get`, called.
pub(super) unsafe fn i6f1b0e5abe37342c(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: R<2>, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v11: u32;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: u32;
	let mut v28: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v44: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v45: bool;
	let mut v58: R<2>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v65: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v98: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	'b5: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v18 = (l64(a0)[first(&v3) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			'b8: {
				v24 = (a4 as u32);
				v28 = lda_u64(add64(a0, splat64(((a1.wrapping_add(144u32) as u64)) as u64)), v3);
				v32 = cne_r(and_r(ne64(v28, splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
				v33 = and_r(v3, v32);
				v34 = bic_r(v3, v32);
				v35 = any(&v33);
				if v35 {
					'b10: {
						v41 = bsl_r(v33, splat(a1 as u32), splat(0u32 as u32));
						if v35 {
							(v47, v48, v49, v50, v51, v52, v53, v54) = (v33, v41, splat64(0u64 as u64), splat(v11 as u32), splat(v11 as u32), splat(0u32 as u32), splat(0u32 as u32), v9);
							'l9: loop {
								'b17: {
									v58 = lda_u32(add64(a0, cat_w(add_r(v48, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
									v62 = lda_u64(add64(a0, cat_w(add_r(v48, splat(144u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
									v63 = bsl_w(v47, v62, v49);
									v65 = and_r(clt_r(a2, v58), splat(1));
									v72 = cne_r(and_r(and_r(v65, and_r(ne64(v63, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
									v73 = and_r(v47, v72);
									v74 = bic_r(v47, v72);
									v75 = any(&v73);
									if v75 {
										v85 = lda_u32(add64(a0, cat_w(add_r(v48, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v73);
										v88 = cne_r(and_r(v85, splat(64u32 as u32)), splat(0u32 as u32));
										v89 = and_r(v73, v88);
										v90 = bic_r(v73, v88);
										v92 = bsl_r(v90, v48, bsl_r(v89, splat(v24 as u32), v50));
										v94 = add_r(v92, (lo::<2, 4>(v63)));
										v98 = lda_u64(add64(a0, cat_w(add_r(v48, splat(152u32 as u32)), R([vdupq_n_u32(0); 2]))), v73);
										v102 = lda_u32(add64(a0, cat_w(add_r(v48, splat(160u32 as u32)), R([vdupq_n_u32(0); 2]))), v73);
										v104 = and_r(ne64(v98, splat64(0u64 as u64)), splat(1));
										v108 = and_r(and_r(v104, and_r(clt_r(a2, v102), splat(1))), splat(0xff));
										v110 = add_r(v48, (lo::<2, 4>(v98)));
										v113 = cne_r(v108, splat((0i64 as i32) as u32));
										v114 = and_r(v73, v113);
										v115 = bic_r(v73, v113);
										v117 = bsl_r(v115, v94, bsl_r(v114, v110, v51));
										v118 = bsl_r(v73, v117, v48);
										(v121, v122, v123) = (v118, v92, v117);
										break 'b17;
									} else {
										(v121, v122, v123) = (v48, v50, v51);
										break 'b17;
									}
								}
								v124 = bsl_r(v74, v121, v52);
								v125 = bsl_r(v74, v58, v53);
								v126 = orr_r(v54, v74);
								v127 = bic_r(v47, v126);
								v128 = any(&v127);
								if v128 {
									(v47, v48, v49, v50, v51, v52, v53, v54) = (v127, v121, v63, v122, v123, v124, v125, v126);
									continue 'l9;
								} else {
									(v77, v78) = (v125, v124);
									break 'b10;
								}
							}
						} else {
							(v77, v78) = (splat(0u32 as u32), splat(0u32 as u32));
							break 'b10;
						}
					}
					if v35 {
						v132 = sub_r(a2, v77);
						v134 = i1a9268f4e04885d5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v33, a0, add_r(v78, splat(40u32 as u32)), v132, a3);
						v135 = bsl_w(v33, v134, splat64(0u64 as u64));
						v44 = v135;
						break 'b8;
					} else {
						v44 = splat64(0u64 as u64);
						break 'b8;
					}
				} else {
					v44 = splat64(0u64 as u64);
					break 'b8;
				}
			}
			v45 = any(&v34);
			if v45 {
				v141 = lda_u32(add64(a0, splat64(((a1.wrapping_add(8u32) as u64)) as u64)), v34);
				v142 = sub_r(a2, v141);
				v144 = i1a9268f4e04885d5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v34, a0, splat(a1.wrapping_add(40u32) as u32), v142, a3);
				v145 = bsl_w(v34, v144, v44);
				v39 = v145;
				break 'b5;
			} else {
				v39 = v44;
				break 'b5;
			}
		} else {
			v37 = i404422e2f56a3f6f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, a2, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `i128_sub`, called.
pub(super) unsafe fn i6f6cc3cc63319a25(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v0: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	v0 = k;
	v7 = lda_u64(a0, v0);
	v8 = lda_u64(a1, v0);
	v9 = sub64(v7, v8);
	v11 = lda_u64(add64(a0, splat64(8u64 as u64)), v0);
	v12 = v11;
	v14 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
	v16 = sub64(v12, v14);
	v17 = lda_u64(a0, v0);
	v18 = lda_u64(a1, v0);
	v20 = lt64(v17, v18);
	v21 = bic_r(v0, v20);
	v25 = sub64(v16, cat_w(bsl_r(v21, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2])));
	v26 = fla((cx.fp as u64).wrapping_add(1536), 16);
	{ let i = words2(iota(0)); stj_u64(v0, v9, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u64(v0, v25, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	return ;
}

/// `own_print`, called.
pub(super) unsafe fn i6fc0ffee85fc7e12(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<4>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v17: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v35: R<4>;
	let mut v38: u32;
	v1 = k;
	(v12, v13, v14) = (v1, 0u32, splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(splat(v13 as u32), a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = lda_u32(add64(a2, splat64((((v13 as u64)).wrapping_mul(4u64)) as u64)), v23);
					v31 = id86310ee1ec8f533(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v23, a0, a1, v30);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v38 = v13.wrapping_add(1u32);
						(v12, v13, v14) = (v23, v38, v35);
						continue 'l1;
					} else {
						v17 = v35;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		return (lo::<2, 4>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `rows_init`, called.
pub(super) unsafe fn i6fc7dec749d13e88(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>, a4: u32, a5: u32) {
	let mut v0: R<2>;
	let mut v16: i32;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v62: u32;
	'b4: {
		v0 = k;
		v16 = 0i32;
		if ((0u32 < a4)) {
			(v22, v23) = (0u32, splat(v16 as u32));
			'l3: loop {
				v24 = v22.wrapping_mul(776u32);
				v25 = add_r(a2, splat(v24 as u32));
				v26 = add_r(v25, splat(0u32 as u32));
				v28 = add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 2])));
				v31 = add64(a3, splat64((((v22 as u64)).wrapping_mul(4u64)) as u64));
				v32 = lda_u32(v31, v0);
				{ let i = words2(v26); stj_u32(v0, and_r(v32, splat(255u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v35 = add_r(v25, splat(4u32 as u32));
				v37 = add64(splat64(a0 as u64), cat_w(v35, R([vdupq_n_u32(0); 2])));
				v38 = lda_u32(v31, v0);
				v40 = ceq_r(v38, splat(65540u32 as u32));
				v41 = and_r(v0, v40);
				v42 = bic_r(v0, v40);
				v45 = bsl_r(v42, splat((0i64 as i32) as u32), bsl_r(v41, splat(((2147483648u32 as i32)) as u32), v23));
				{ let i = words2(v35); stj_u32(v0, v45, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v47 = any(&v0);
				if v47 {
					v62 = v22.wrapping_add(1u32);
					if v47 {
						if ((v62 < a4)) {
							(v22, v23) = (v62, v45);
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v49 = add_r(a1, splat(8u32 as u32));
	{ let i = words2(v49); stj_u32(v0, splat(a5 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v53 = add_r(a1, splat(20u32 as u32));
	{ let i = words2(v53); stj_u32(v0, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

