//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `atoms_find`, called.
pub(super) unsafe fn i04868e713e2e76f2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v122: R<2>;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v18 = (l64(a0)[first(&v3)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a1)[first(&v3)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = lda_u64(a0, v3);
			v30 = add64(a0, splat64(8u64 as u64));
			v31 = lda_u32(v30, v3);
			v35 = lda_u32(add64(v29, cat_w(add_r(v31, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v36 = lda_u64(a0, v3);
			v37 = lda_u32(v30, v3);
			v41 = lda_u32(add64(v36, cat_w(add_r(v37, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v42 = add_r(v35, v41);
			v43 = lda_u64(a0, v3);
			v44 = lda_u32(v30, v3);
			v48 = lda_u32(add64(v43, cat_w(add_r(v44, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v49 = lda_u32(v30, v3);
			v50 = add_r(v49, splat(80u32 as u32));
			v53 = and_r(v50, splat(((!7u32)) as u32));
			v54 = lda_u64(a0, v3);
			v57 = lda_u32(add64(v54, cat_w(v50, R([vdupq_n_u32(0); 2]))), v3);
			v60 = add_r(v53, mul_r(v57, splat((8i64 as i32) as u32)));
			v62 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
			v64 = and_r((lo::<2, 4>(a2)), v48);
			(v70, v71, v72, v73) = (v3, v64, splat(v10 as u32), v7);
			'l3: loop {
				'b9: {
					v74 = lda_u64(a0, v70);
					v76 = add_r(v60, mul_r(splat(8u32 as u32), v71));
					v79 = lda_u32(add64(v74, cat_w(v76, R([vdupq_n_u32(0); 2]))), v70);
					v81 = ceq_r(v79, splat(0u32 as u32));
					v82 = and_r(v70, v81);
					v83 = bsl_r(v82, splat(4294967295u32 as u32), v72);
					v84 = orr_r(v73, v82);
					v85 = bic_r(v70, v84);
					v86 = any(&v85);
					if v86 {
						'b10: {
							v88 = sub_r(v79, splat(1u32 as u32));
							v89 = lda_u64(a0, v85);
							v93 = lda_u32(add64(v89, cat_w(add_r(v76, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v85);
							v94 = ceq_r(v93, v62);
							v96 = and_r(v94, cge_r(v88, v35));
							v98 = and_r(v96, clt_r(v88, v42));
							v99 = v98;
							v100 = and_r(v85, v99);
							v101 = any(&v100);
							if v101 {
								v110 = i650e56036094eb9e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v100, a0, sub_r(v88, v35), a1);
								v111 = bsl_r(v100, v110, v98);
								v114 = v111;
								break 'b10;
							} else {
								v114 = v98;
								break 'b10;
							}
						}
						v115 = v114;
						v116 = and_r(v85, v115);
						v117 = bsl_r(v116, v88, v83);
						v118 = orr_r(v84, v116);
						(v104, v105) = (v118, v117);
						break 'b9;
					} else {
						(v104, v105) = (v84, v83);
						break 'b9;
					}
				}
				v106 = bic_r(v70, v104);
				v107 = any(&v106);
				if v107 {
					v122 = bsl_r(v106, and_r(add_r(v71, splat(1u32 as u32)), v48), v71);
					if v107 {
						(v70, v71, v72, v73) = (v106, v122, v105, v104);
						continue 'l3;
					} else {
						v68 = v105;
						break 'b4;
					}
				} else {
					v68 = v105;
					break 'b4;
				}
			}
		} else {
			v66 = i3367aee10595cbf2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, v22, a2);
			v68 = v66;
			break 'b4;
		}
	}
	return v68;
}

/// `consolidate_seal_items_inner`, called.
pub(super) unsafe fn i0486aadd82d61b94(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v101: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v138: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 2])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words2(v156)[first(&v94)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i01360a85fe78f6f1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `merge_passes_more`, called.
pub(super) unsafe fn i0490bf6ddb1ab77a(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<4>;
	let mut v37: R<4>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v59: R<4>;
	let mut v63: u32;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	'b5: {
		v3 = k;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a3)[first(&v3)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = fla(cx.fp as u64 + 7424, 208);
				v25 = fla(cx.fp as u64 + 14080, 208);
				v26 = any(&v16);
				if v26 {
					i668dfbc18b685db2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
					v33 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v3, 208);
					break 'b6;
				} else {
					ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v13, a1, a2, false);
					v37 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
				v41 = fla(cx.fp as u64 + 20736, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7628, 208);
				v46 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v47 = fla(cx.fp as u64 + 22784, 64);
				v48 = (l64(v44)[first(&v3)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v3, v50);
				v52 = any(&v51);
				if v52 {
					ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v44, v46);
					v55 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
					break 'b9;
				} else {
					ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v48, v46);
					v59 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
			v63 = (((v42 as u64)) as *const u32).read_unaligned();
			v64 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v63 as u32));
			v65 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
			v66 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
			v67 = add64(v65, splat64(12u64 as u64));
			v68 = lda_u32(v67, v3);
			v70 = cge_r(v68, v66);
			v71 = and_r(v3, v70);
			v72 = bic_r(v3, v71);
			v73 = any(&v72);
			if v73 {
				v75 = mul_r(splat(16u32 as u32), v68);
				sta_u32(v67, v72, v75);
				v77 = add64(v65, splat64(16u64 as u64));
				v78 = lda_u32(v77, v72);
				sta_u32(v77, v72, eor_r(v78, splat(1u32 as u32)));
				v82 = bsl_r(v72, clt_r(v75, v66), splat(if false { u32::MAX } else { 0 }));
				v30 = v82;
				break 'b5;
			} else {
				v30 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v28 = i68ff8cbde2c23491(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `consolidate_seal_inner`, called.
pub(super) unsafe fn i049243b286a8c16a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v9: R<2>;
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
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v132: R<4>;
	let mut v136: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v152: R<4>;
	let mut v154: R<4>;
	let mut v156: R<2>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: R<4>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v187: u64;
	let mut v189: u64;
	let mut v195: R<4>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v203: u64;
	let mut v204: R<4>;
	let mut v206: R<2>;
	v9 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 55296);
	{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v9, v88);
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
		v99 = and_r(v9, v98);
		v100 = bic_r(v9, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = fla(cx.fp as u64 + 19968, 208);
				v113 = fla(cx.fp as u64 + 26624, 208);
				ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v53, v67, v70, true);
				v115 = fla(cx.fp as u64 + 57856, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 57856), &v100, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v100, 208);
				v118 = fla(cx.fp as u64 + 33280, 64);
				v119 = v67.wrapping_add(4u64);
				v120 = (((v119 as u64)) as *const u32).read_unaligned();
				v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v53, v120);
				v122 = fla(cx.fp as u64 + 20172, 208);
				v123 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v124 = fla(cx.fp as u64 + 35328, 64);
				v126 = splat(if ((v121 == v121)) { u32::MAX } else { 0 });
				v127 = bic_r(v100, v126);
				v128 = any(&v127);
				if v128 {
					ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, splat64(v121 as u64), v123);
					v132 = fla(cx.fp as u64 + 41472, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v100, 64);
					break 'b13;
				} else {
					ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v121, v123);
					v136 = fla(cx.fp as u64 + 41472, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v100, 64);
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v100, 64);
				v140 = (((v119 as u64)) as *const u32).read_unaligned();
				v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v53, v140);
				v142 = fla(cx.fp as u64 + 20144, 208);
				v143 = ld_u64(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
				v145 = lda_u32(add64(v143, splat64(340u64 as u64)), v100);
				v148 = bsl_r(v100, cne_r(v145, splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
				v149 = and_r(v100, v148);
				v150 = any(&v149);
				if v150 {
					v152 = fla(cx.fp as u64 + 38400, 64);
					cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v149, 64);
					v154 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
					{ let a = l64(add64(v154, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v149); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v159 = fla(cx.fp as u64 + 38400, 64);
				cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v100, 64);
				v161 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
				v163 = lda_u32(add64(v161, splat64(8u64 as u64)), v100);
				v166 = ceq_r(cne_r(v163, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
				v167 = and_r(v100, v166);
				v168 = any(&v167);
				if v168 {
					i116d73269f23a88a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v167, v112, v141);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v174 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v175 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v53, v174);
				i85606d2e896101c6(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v112, v118, v141, v175);
				cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v100, 64);
				v178 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
				v180 = lda_u32(add64(v178, splat64(8u64 as u64)), v100);
				v183 = ceq_r(cne_r(v180, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
				v184 = and_r(v100, v183);
				v185 = any(&v184);
				if v185 {
					v187 = v78.wrapping_add(372u64);
					v189 = (((v141.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
					(((v187 as u64)) as *mut u32).write_unaligned(((v189 as u32)));
					break 'b22;
				} else {
					break 'b22;
				}
			}
			cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v100, 64);
			v195 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
			v197 = lda_u32(add64(v195, splat64(8u64 as u64)), v100);
			v199 = cne_r(v197, splat(0u32 as u32));
			v200 = and_r(v100, v199);
			v201 = any(&v200);
			if v201 {
				v203 = v78.wrapping_add(360u64);
				v204 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v206 = lda_u32(add64(v204, splat64(8u64 as u64)), v200);
				(((v203 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v206))[last(&v200)] as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_segments_items_inner`, called.
pub(super) unsafe fn i04a4862f1031b6da(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 2])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 2])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = ib1d6a97bb00cb4c8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words2(v172)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i7f3c432b74d1a626(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `src_rank`, called.
pub(super) unsafe fn i04d427081ce5224d(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	'b4: {
		v1 = k;
		v7 = 0u32;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v17 = and_r(a2, splat(((!63u32)) as u32));
			v18 = add_r(v17, splat(64u32 as u32));
			v20 = clt_r(v18, a1);
			v21 = bic_r(v1, v20);
			v22 = bsl_r(v21, a1, v18);
			(v28, v29, v30, v31) = (v1, v17, splat(v7 as u32), v17);
			'l3: loop {
				v32 = any(&v28);
				if v32 {
					v35 = clt_r(v29, v22);
					v36 = and_r(v28, v35);
					v37 = any(&v36);
					if v37 {
						'b11: {
							v40 = cne_r(v29, a2);
							v41 = v40;
							v42 = and_r(v36, v41);
							v43 = any(&v42);
							if v43 {
								v46 = id3ec59bce0b5c044(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v42, a0, v29, a2);
								v47 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v46.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v48 = ceq_r(v46, splat((0i64 as i32) as u32));
								v52 = bsl_r(v42, orr_r(v47, and_r(v48, clt_r(v29, a2))), v40);
								v55 = v52;
								break 'b11;
							} else {
								v55 = v40;
								break 'b11;
							}
						}
						v56 = v55;
						v57 = and_r(v36, v56);
						v58 = bic_r(v36, v56);
						v60 = bsl_r(v58, splat(0u32 as u32), bsl_r(v57, splat(1u32 as u32), v30));
						v62 = bsl_r(v36, add_r(v31, v60), v31);
						if v37 {
							v65 = bsl_r(v36, add_r(v29, splat(1u32 as u32)), v29);
							(v28, v29, v30, v31) = (v36, v65, v60, v62);
							continue 'l3;
						} else {
							v26 = v62;
							break 'b4;
						}
					} else {
						v26 = v31;
						break 'b4;
					}
				} else {
					v26 = v31;
					break 'b4;
				}
			}
		} else {
			v24 = i9c2cc3724ae18a52(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, a2);
			v26 = v24;
			break 'b4;
		}
	}
	return v26;
}

/// `merge_rowsout`'s chunk of every lane.
pub(super) unsafe fn i04dbdee9b4a19aed(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i5de2c1632113ea50(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `key_cols`, called.
pub(super) unsafe fn i051497f9665e3d26(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v23: u64;
	let mut v15: u8;
	let mut v16: u64;
	let mut v20: u64;
	let mut v21: bool;
	let mut v27: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a1)) {
			(v10, v11) = (0u32, 0u64);
			'l3: loop {
				v15 = (((a0.wrapping_add(((48u32.wrapping_add(v10) as u64))) as u64)) as *const u8).read_unaligned();
				v16 = (v15 as u64);
				v20 = (v11 | v16.wrapping_shl(((4u32.wrapping_mul(v10) as u64)) as u32));
				v21 = any(&v1);
				if v21 {
					v27 = v10.wrapping_add(1u32);
					if v21 {
						if ((v27 < a1)) {
							(v10, v11) = (v27, v20);
							continue 'l3;
						} else {
							v23 = v20;
							break 'b4;
						}
					} else {
						v23 = v20;
						break 'b4;
					}
				} else {
					v23 = v20;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return v23;
}

/// `k0_index_for`, called.
pub(super) unsafe fn i05663a14b073f05b(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v20: u32;
	let mut v18: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: bool;
	'b3: {
		v2 = k;
		v10 = (((a0.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		if ((v11 == 0u32)) {
			v20 = 0u32;
			break 'b3;
		} else {
			v18 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v20 = v18;
			break 'b3;
		}
	}
	'b6: {
		v22 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		if ((a1 == 0u32)) {
			v35 = v20;
			break 'b6;
		} else {
			v28 = 2u32.wrapping_mul(v23.wrapping_add(a1));
			if ((v28 <= v20)) {
				v35 = v20;
				break 'b6;
			} else {
				'b11: {
					if ((v20 > 16u32.checked_div(2u32).unwrap_or(0))) {
						v37 = 2u32.wrapping_mul(v20);
						v40 = v37;
						break 'b11;
					} else {
						v40 = 16u32;
						break 'b11;
					}
				}
				if ((v28 > v40)) {
					v43 = v40;
					'l14: loop {
						v44 = v43.wrapping_mul(2u32);
						v45 = any(&v2);
						if v45 {
							if ((v28 > v44)) {
								v43 = v44;
								continue 'l14;
							} else {
								v35 = v44;
								break 'b6;
							}
						} else {
							v35 = v44;
							break 'b6;
						}
					}
				} else {
					v35 = v40;
					break 'b6;
				}
			}
		}
	}
	return v35;
}

/// `replaced_one`, called.
pub(super) unsafe fn i0571df65a79b00af(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>, a3: R<2>, a4: u32, a5: u32, a6: R<4>, a7: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<2>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: u64;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v93: R<4>;
	let mut v97: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v223: u64;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: u64;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v192: bool;
	let mut v188: R<2>;
	let mut v236: R<4>;
	let mut v240: R<4>;
	let mut v106: bool;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v108: R<2>;
	let mut v211: R<4>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v194: R<2>;
	let mut v196: R<4>;
	let mut v250: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v218: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v142: bool;
	let mut v138: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v279: R<4>;
	let mut v280: u64;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: u64;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v291: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v300: R<4>;
	let mut v304: R<4>;
	let mut v382: bool;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<4>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v293: R<2>;
	let mut v170: R<2>;
	let mut v313: bool;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v402: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v455: bool;
	let mut v451: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v333: R<2>;
	let mut v413: bool;
	let mut v409: R<2>;
	let mut v445: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v475: R<2>;
	let mut v476: R<4>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v460: R<4>;
	let mut v344: bool;
	let mut v340: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v433: R<2>;
	let mut v434: R<4>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v418: R<4>;
	let mut v483: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v441: R<2>;
	let mut v364: R<2>;
	let mut v365: R<4>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v349: R<4>;
	let mut v372: R<2>;
	'b5: {
		v2 = k;
		v18 = (l64(a0)[first(&v2)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = (l64(a2)[first(&v2)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a6)[first(&v2)] as u64);
		v29 = eq64(a6, splat64(v27 as u64));
		v30 = bic_r(v2, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			v34 = add64(a2, splat64(600u64 as u64));
			v35 = lda_u64(v34, v2);
			v37 = cat_w(mul_r(splat(4u32 as u32), a3), R([vdupq_n_u32(0); 2]));
			v41 = lda_u32(add64(a2, add64(v35, v37)), v2);
			v43 = ceq_r(v41, splat((0i64 as i32) as u32));
			v44 = and_r(v2, v43);
			v45 = bic_r(v2, v44);
			v46 = any(&v45);
			if v46 {
				'b10: {
					v52 = lda_u64(v34, v45);
					v56 = lda_u32(add64(a2, add64(v52, v37)), v45);
					v58 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v56.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v59 = and_r(v45, v58);
					v60 = any(&v59);
					if v60 {
						'b11: {
							if ((a1 == 4294967295u32)) {
								break 'b11;
							} else {
								if ((a5 == 0u32)) {
									break 'b11;
								} else {
									if v60 {
										'b26: {
											v78 = fla(cx.fp as u64 + 7680, 352);
											v79 = fla(cx.fp as u64 + 18944, 352);
											v80 = (l64(a0)[first(&v59)] as u64);
											v82 = eq64(a0, splat64(v80 as u64));
											v83 = bic_r(v59, v82);
											v84 = (l64(a2)[first(&v59)] as u64);
											v86 = eq64(a2, splat64(v84 as u64));
											v87 = bic_r(v59, v86);
											v88 = orr_r(v83, v87);
											v89 = any(&v88);
											if v89 {
												if05a109fe2644e54(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v59, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
												v93 = fla(cx.fp as u64 + 60928, 352);
												cpyb((cx.fp as u64 + 18944), (cx.fp as u64 + 60928), &v59, 352);
												break 'b26;
											} else {
												i2f07fc889701eb37(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v59, v80, a1, v84, a3, a5);
												v97 = fla(cx.fp as u64 + 60928, 352);
												cpyb((cx.fp as u64 + 18944), (cx.fp as u64 + 60928), &v59, 352);
												break 'b26;
											}
										}
										cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 18944), &v59, 352);
										v101 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v59, v78);
										(v103, v104, v105) = (v59, v101, splat(0u32 as u32));
										'l31: loop {
											'b43: {
												v106 = any(&v103);
												if v106 {
													v114 = cne_r(v104, splat(4294967295u32 as u32));
													v115 = and_r(v103, v114);
													v116 = any(&v115);
													if v116 {
														'b55: {
															v119 = ic8411f9783eeccce(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v115, a0, a1, v104, a2, a3, a5);
															v120 = v119;
															v121 = and_r(v115, v120);
															v122 = any(&v121);
															if v122 {
																'b61: {
																	v126 = ne64(a6, splat64(0u64 as u64));
																	v127 = and_r(v121, v126);
																	v128 = any(&v127);
																	if v128 {
																		(v140, v141) = (v127, splat(0u32 as u32));
																		'l60: loop {
																			'b73: {
																				v142 = any(&v140);
																				if v142 {
																					v157 = clt_r(v141, splat(a4 as u32));
																					v158 = and_r(v140, v157);
																					v159 = any(&v158);
																					if v159 {
																						v162 = add_r(a7, v105);
																						v163 = i1d4b877d2f22e132(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v158, a0, splat(a1 as u32), v104, v141);
																						i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v158, a6, v162, v141, v163);
																						v165 = bic_r(v158, v44);
																						v166 = any(&v165);
																						if v166 {
																							v170 = bsl_r(v165, add_r(v141, splat(1u32 as u32)), v141);
																							(v140, v141) = (v165, v170);
																							continue 'l60;
																						} else {
																							break 'b73;
																						}
																					} else {
																						break 'b73;
																					}
																				} else {
																					break 'b73;
																				}
																			}
																			v144 = bic_r(v127, v44);
																			v145 = add_r(a7, v105);
																			v147 = lda_u64(add64(a6, splat64(600u64 as u64)), v144);
																			sta_u32(add64(a6, add64(v147, cat_w(mul_r(splat(4u32 as u32), v145), R([vdupq_n_u32(0); 2])))), v144, splat((-1i64 as i32) as u32));
																			ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v144, a6, v145, splat((-1i64 as i32) as u32));
																			break 'b61;
																		}
																	} else {
																		break 'b61;
																	}
																}
																v138 = bsl_r(v121, add_r(v105, splat(1u32 as u32)), v105);
																v131 = v138;
																break 'b55;
															} else {
																v131 = v105;
																break 'b55;
															}
														}
														v132 = bic_r(v115, v44);
														v133 = any(&v132);
														if v133 {
															v173 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v132, v78);
															v174 = bsl_r(v132, v173, v104);
															(v103, v104, v105) = (v132, v174, v131);
															continue 'l31;
														} else {
															v108 = v131;
															break 'b43;
														}
													} else {
														v108 = v105;
														break 'b43;
													}
												} else {
													v108 = v105;
													break 'b43;
												}
											}
											v109 = bic_r(v59, v44);
											v110 = bsl_r(v109, v108, splat(0u32 as u32));
											v111 = orr_r(v44, v109);
											(v66, v67) = (v111, v110);
											break 'b10;
										}
									} else {
										(v66, v67) = (v44, splat(0u32 as u32));
										break 'b10;
									}
								}
							}
						}
						v71 = orr_r(v44, v59);
						(v66, v67) = (v71, splat(0u32 as u32));
						break 'b10;
					} else {
						(v66, v67) = (v44, splat(0u32 as u32));
						break 'b10;
					}
				}
				v68 = bic_r(v45, v66);
				v69 = any(&v68);
				if v69 {
					if ((a1 == 4294967295u32)) {
						'b28: {
							v181 = ne64(a6, splat64(0u64 as u64));
							v182 = and_r(v68, v181);
							v183 = any(&v182);
							if v183 {
								(v190, v191) = (v182, splat(0u32 as u32));
								'l27: loop {
									'b39: {
										v192 = any(&v190);
										if v192 {
											v206 = clt_r(v191, splat(a4 as u32));
											v207 = and_r(v190, v206);
											v208 = any(&v207);
											if v208 {
												v211 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a2, a3, v191);
												i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a6, a7, v191, v211);
												v213 = bic_r(v207, v66);
												v214 = any(&v213);
												if v214 {
													v218 = bsl_r(v213, add_r(v191, splat(1u32 as u32)), v191);
													(v190, v191) = (v213, v218);
													continue 'l27;
												} else {
													break 'b39;
												}
											} else {
												break 'b39;
											}
										} else {
											break 'b39;
										}
									}
									v194 = bic_r(v182, v66);
									v196 = lda_u64(add64(a6, splat64(600u64 as u64)), v194);
									sta_u32(add64(a6, add64(v196, cat_w(mul_r(splat(4u32 as u32), a7), R([vdupq_n_u32(0); 2])))), v194, splat((1i64 as i32) as u32));
									ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v194, a6, a7, splat((1i64 as i32) as u32));
									break 'b28;
								}
							} else {
								break 'b28;
							}
						}
						v188 = bsl_r(v68, splat(1u32 as u32), v67);
						v50 = v188;
						break 'b5;
					} else {
						if v69 {
							'b34: {
								v221 = fla(cx.fp as u64 + 7424, 352);
								v222 = fla(cx.fp as u64 + 18688, 352);
								v223 = (l64(a0)[first(&v68)] as u64);
								v225 = eq64(a0, splat64(v223 as u64));
								v226 = bic_r(v68, v225);
								v227 = (l64(a2)[first(&v68)] as u64);
								v229 = eq64(a2, splat64(v227 as u64));
								v230 = bic_r(v68, v229);
								v231 = orr_r(v226, v230);
								v232 = any(&v231);
								if v232 {
									if05a109fe2644e54(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v68, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
									v236 = fla(cx.fp as u64 + 60928, 352);
									cpyb((cx.fp as u64 + 18688), (cx.fp as u64 + 60928), &v68, 352);
									break 'b34;
								} else {
									i2f07fc889701eb37(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v68, v223, a1, v227, a3, a5);
									v240 = fla(cx.fp as u64 + 60928, 352);
									cpyb((cx.fp as u64 + 18688), (cx.fp as u64 + 60928), &v68, 352);
									break 'b34;
								}
							}
							cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 18688), &v68, 352);
							v244 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v68, v221);
							(v246, v247, v248, v249) = (v68, v244, v67, v66);
							'l40: loop {
								'b52: {
									v250 = any(&v246);
									if v250 {
										v258 = cne_r(v247, splat(4294967295u32 as u32));
										v259 = and_r(v246, v258);
										v260 = any(&v259);
										if v260 {
											v263 = ic8411f9783eeccce(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v259, a0, a1, v247, a2, a3, a4);
											v264 = v263;
											v265 = and_r(v259, v264);
											v266 = bsl_r(v265, splat(0u32 as u32), v248);
											v267 = orr_r(v249, v265);
											v268 = bic_r(v259, v267);
											v269 = any(&v268);
											if v269 {
												v272 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v268, v221);
												v273 = bsl_r(v268, v272, v247);
												(v246, v247, v248, v249) = (v268, v273, v266, v267);
												continue 'l40;
											} else {
												(v252, v253) = (v267, v266);
												break 'b52;
											}
										} else {
											(v252, v253) = (v249, v248);
											break 'b52;
										}
									} else {
										(v252, v253) = (v249, v248);
										break 'b52;
									}
								}
								v254 = bic_r(v68, v252);
								v255 = any(&v254);
								if v255 {
									'b82: {
										if ((a5 > 0u32)) {
											'b74: {
												v279 = fla(cx.fp as u64 + 30208, 352);
												v280 = (l64(a0)[first(&v254)] as u64);
												v282 = eq64(a0, splat64(v280 as u64));
												v283 = bic_r(v254, v282);
												v284 = (l64(a2)[first(&v254)] as u64);
												v286 = eq64(a2, splat64(v284 as u64));
												v287 = bic_r(v254, v286);
												v288 = orr_r(v283, v287);
												v289 = any(&v288);
												if v289 {
													if05a109fe2644e54(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
													v300 = fla(cx.fp as u64 + 60928, 352);
													cpyb((cx.fp as u64 + 30208), (cx.fp as u64 + 60928), &v254, 352);
													break 'b74;
												} else {
													i2f07fc889701eb37(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, v280, a1, v284, a3, a5);
													v304 = fla(cx.fp as u64 + 60928, 352);
													cpyb((cx.fp as u64 + 30208), (cx.fp as u64 + 60928), &v254, 352);
													break 'b74;
												}
											}
											cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 30208), &v254, 352);
											v308 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, v221);
											(v310, v311, v312) = (v254, v308, splat(0u32 as u32));
											'l79: loop {
												v313 = any(&v310);
												if v313 {
													v316 = cne_r(v311, splat(4294967295u32 as u32));
													v317 = and_r(v310, v316);
													v318 = any(&v317);
													if v318 {
														'b106: {
															v321 = ic8411f9783eeccce(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v317, a0, a1, v311, a2, a3, a5);
															v322 = v321;
															v323 = and_r(v317, v322);
															v324 = any(&v323);
															if v324 {
																'b113: {
																	v328 = ne64(a6, splat64(0u64 as u64));
																	v329 = and_r(v323, v328);
																	v330 = any(&v329);
																	if v330 {
																		(v342, v343) = (v329, splat(0u32 as u32));
																		'l112: loop {
																			'b127: {
																				v344 = any(&v342);
																				if v344 {
																					v359 = clt_r(v343, splat(a4 as u32));
																					v360 = and_r(v342, v359);
																					v361 = any(&v360);
																					if v361 {
																						v364 = add_r(a7, v312);
																						v365 = i1d4b877d2f22e132(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v360, a0, splat(a1 as u32), v311, v343);
																						i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v360, a6, v364, v343, v365);
																						v367 = bic_r(v360, v252);
																						v368 = any(&v367);
																						if v368 {
																							v372 = bsl_r(v367, add_r(v343, splat(1u32 as u32)), v343);
																							(v342, v343) = (v367, v372);
																							continue 'l112;
																						} else {
																							break 'b127;
																						}
																					} else {
																						break 'b127;
																					}
																				} else {
																					break 'b127;
																				}
																			}
																			v346 = bic_r(v329, v252);
																			v347 = add_r(a7, v312);
																			v349 = lda_u64(add64(a6, splat64(600u64 as u64)), v346);
																			sta_u32(add64(a6, add64(v349, cat_w(mul_r(splat(4u32 as u32), v347), R([vdupq_n_u32(0); 2])))), v346, splat((-1i64 as i32) as u32));
																			ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v346, a6, v347, splat((-1i64 as i32) as u32));
																			break 'b113;
																		}
																	} else {
																		break 'b113;
																	}
																}
																v340 = bsl_r(v323, add_r(v312, splat(1u32 as u32)), v312);
																v333 = v340;
																break 'b106;
															} else {
																v333 = v312;
																break 'b106;
															}
														}
														v334 = bic_r(v317, v252);
														v335 = any(&v334);
														if v335 {
															v375 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v334, v221);
															v376 = bsl_r(v334, v375, v311);
															(v310, v311, v312) = (v334, v376, v333);
															continue 'l79;
														} else {
															v293 = v333;
															break 'b82;
														}
													} else {
														v293 = v312;
														break 'b82;
													}
												} else {
													v293 = v312;
													break 'b82;
												}
											}
										} else {
											v291 = idb91565953ba9870(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, a0, splat(a1 as u32));
											(v379, v380, v381) = (v254, splat(0u32 as u32), splat(0u32 as u32));
											'l70: loop {
												v382 = any(&v379);
												if v382 {
													v385 = clt_r(v380, v291);
													v386 = and_r(v379, v385);
													v387 = any(&v386);
													if v387 {
														'b93: {
															v390 = ic863081afdba2877(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v386, a0, splat(a1 as u32), v380);
															v391 = v390;
															v392 = and_r(v386, v391);
															v393 = any(&v392);
															if v393 {
																'b99: {
																	v397 = ne64(a6, splat64(0u64 as u64));
																	v398 = and_r(v392, v397);
																	v399 = any(&v398);
																	if v399 {
																		(v411, v412) = (v398, splat(0u32 as u32));
																		'l98: loop {
																			'b118: {
																				v413 = any(&v411);
																				if v413 {
																					v428 = clt_r(v412, splat(a4 as u32));
																					v429 = and_r(v411, v428);
																					v430 = any(&v429);
																					if v430 {
																						v433 = add_r(a7, v381);
																						v434 = i1d4b877d2f22e132(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v429, a0, splat(a1 as u32), v380, v412);
																						i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v429, a6, v433, v412, v434);
																						v436 = bic_r(v429, v252);
																						v437 = any(&v436);
																						if v437 {
																							v441 = bsl_r(v436, add_r(v412, splat(1u32 as u32)), v412);
																							(v411, v412) = (v436, v441);
																							continue 'l98;
																						} else {
																							break 'b118;
																						}
																					} else {
																						break 'b118;
																					}
																				} else {
																					break 'b118;
																				}
																			}
																			v415 = bic_r(v398, v252);
																			v416 = add_r(a7, v381);
																			v418 = lda_u64(add64(a6, splat64(600u64 as u64)), v415);
																			sta_u32(add64(a6, add64(v418, cat_w(mul_r(splat(4u32 as u32), v416), R([vdupq_n_u32(0); 2])))), v415, splat((-1i64 as i32) as u32));
																			ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v415, a6, v416, splat((-1i64 as i32) as u32));
																			break 'b99;
																		}
																	} else {
																		break 'b99;
																	}
																}
																v409 = bsl_r(v392, add_r(v381, splat(1u32 as u32)), v381);
																v402 = v409;
																break 'b93;
															} else {
																v402 = v381;
																break 'b93;
															}
														}
														v403 = bic_r(v386, v252);
														v404 = any(&v403);
														if v404 {
															v445 = bsl_r(v403, add_r(v380, splat(1u32 as u32)), v380);
															(v379, v380, v381) = (v403, v445, v402);
															continue 'l70;
														} else {
															v293 = v402;
															break 'b82;
														}
													} else {
														v293 = v381;
														break 'b82;
													}
												} else {
													v293 = v381;
													break 'b82;
												}
											}
										}
									}
									'b95: {
										v295 = ne64(a6, splat64(0u64 as u64));
										v296 = and_r(v254, v295);
										v297 = any(&v296);
										if v297 {
											(v453, v454) = (v296, splat(0u32 as u32));
											'l94: loop {
												'b111: {
													v455 = any(&v453);
													if v455 {
														v470 = clt_r(v454, splat(a4 as u32));
														v471 = and_r(v453, v470);
														v472 = any(&v471);
														if v472 {
															v475 = add_r(a7, v293);
															v476 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v471, a2, a3, v454);
															i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v471, a6, v475, v454, v476);
															v478 = bic_r(v471, v252);
															v479 = any(&v478);
															if v479 {
																v483 = bsl_r(v478, add_r(v454, splat(1u32 as u32)), v454);
																(v453, v454) = (v478, v483);
																continue 'l94;
															} else {
																break 'b111;
															}
														} else {
															break 'b111;
														}
													} else {
														break 'b111;
													}
												}
												v457 = bic_r(v296, v252);
												v458 = add_r(a7, v293);
												v460 = lda_u64(add64(a6, splat64(600u64 as u64)), v457);
												sta_u32(add64(a6, add64(v460, cat_w(mul_r(splat(4u32 as u32), v458), R([vdupq_n_u32(0); 2])))), v457, splat((1i64 as i32) as u32));
												ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v457, a6, v458, splat((1i64 as i32) as u32));
												break 'b95;
											}
										} else {
											break 'b95;
										}
									}
									v451 = bsl_r(v254, add_r(v293, splat(1u32 as u32)), v253);
									v50 = v451;
									break 'b5;
								} else {
									v50 = v253;
									break 'b5;
								}
							}
						} else {
							v50 = v67;
							break 'b5;
						}
					}
				} else {
					v50 = v67;
					break 'b5;
				}
			} else {
				v50 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v48 = i8f62400e9a2b6b84(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, v22, a3, a4, a5, v27, a7);
			v50 = v48;
			break 'b5;
		}
	}
	return v50;
}

/// `house_header_inner`, called.
pub(super) unsafe fn i057baa511ea57c87(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v36: R<2>;
	let mut v81: u64;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: u32;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v110: R<4>;
	let mut v112: R<2>;
	let mut v116: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v164: R<4>;
	let mut v165: u64;
	let mut v166: u64;
	let mut v169: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v180: R<4>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v191: R<2>;
	let mut v192: R<4>;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v203: R<2>;
	let mut v204: R<4>;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v215: R<2>;
	let mut v216: R<4>;
	let mut v219: R<2>;
	let mut v220: R<4>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v227: R<2>;
	let mut v228: R<4>;
	let mut v231: R<2>;
	let mut v232: R<4>;
	let mut v235: R<2>;
	let mut v236: R<4>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v243: R<2>;
	let mut v244: R<4>;
	let mut v247: R<2>;
	let mut v248: R<4>;
	let mut v251: R<2>;
	let mut v252: R<4>;
	let mut v255: R<2>;
	let mut v256: R<4>;
	let mut v259: R<2>;
	let mut v260: R<4>;
	let mut v263: R<2>;
	let mut v264: R<4>;
	let mut v267: R<2>;
	let mut v268: R<4>;
	let mut v271: R<2>;
	let mut v272: R<4>;
	let mut v275: R<2>;
	let mut v276: R<4>;
	let mut v279: R<2>;
	let mut v280: R<4>;
	let mut v283: R<2>;
	let mut v284: R<4>;
	let mut v287: R<2>;
	let mut v288: R<4>;
	let mut v291: R<2>;
	let mut v292: R<4>;
	let mut v295: R<2>;
	let mut v296: R<4>;
	let mut v299: R<2>;
	let mut v300: R<4>;
	let mut v303: R<2>;
	let mut v304: R<4>;
	let mut v307: R<2>;
	let mut v308: R<4>;
	let mut v309: u64;
	let mut v310: R<2>;
	let mut v311: R<4>;
	let mut v313: R<4>;
	let mut v314: u64;
	let mut v315: u64;
	v36 = k;
	v81 = (l64(a3)[first(&v36)] as u64);
	v83 = eq64(a3, splat64(v81 as u64));
	v84 = bic_r(v36, v83);
	v85 = any(&v84);
	if v85 {
		v87 = (cx.fp as u64 + 7936);
		v88 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v90 = (cx.fp as u64 + 37376);
		{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v36)] as *const u8, (v88 as u64) as *mut u8, 176); }
		{ let f = [(v88 as u64); 8]; core::ptr::copy(f[first(&v36)] as *const u8, (v87 as u64) as *mut u8, 176); }
		v93 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
		v95 = ceq_r(v93, splat(4294967295u32 as u32));
		v96 = and_r(v36, v95);
		v97 = bic_r(v36, v96);
		v98 = any(&v97);
		if v98 {
			'b7: {
				v102 = (words2(v93)[first(&v97)] as u32);
				v103 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, a5, a3, v102);
				v105 = lda_u32(add64(a3, splat64(12u64 as u64)), v97);
				v110 = bsl_w(v97, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v93, v105), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v112 = lda_u32(add64(a3, splat64(16u64 as u64)), v97);
				v116 = bsl_w(v97, add64(splat64(a2 as u64), cat_w(mul_r(v93, v112), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v122 = mul64(cat_w(mul_r(v93, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v124 = bsl_w(v97, add64(splat64(a4 as u64), v122), splat64(a4 as u64));
				v126 = bsl_w(v97, add64(splat64(a5 as u64), v122), splat64(a5 as u64));
				v129 = add_r(mul_r(sub_r(splat(a27 as u32), v103), splat(8u32 as u32)), a28);
				v130 = lda_u32(a3, v97);
				v135 = lda_u32(add64(v124, mul64(cat_w(add_r(splat(0u32 as u32), v130), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v97);
				v136 = cge_r(v129, v135);
				v137 = v136;
				v138 = bic_r(v97, v137);
				v139 = any(&v138);
				if v139 {
					v143 = lda_u32(add64(v126, splat64(360u64 as u64)), v138);
					v144 = cne_r(v143, splat(0u32 as u32));
					v145 = v144;
					v146 = bic_r(v138, v145);
					v148 = lda_u32(add64(v126, splat64(364u64 as u64)), v146);
					v151 = bsl_r(v138, orr_r(v144, cne_r(v148, splat(0u32 as u32))), v136);
					v154 = v151;
					break 'b7;
				} else {
					v154 = v136;
					break 'b7;
				}
			}
			v155 = v154;
			v156 = and_r(v97, v155);
			v157 = orr_r(v96, v156);
			v158 = bic_r(v97, v157);
			v159 = any(&v158);
			if v159 {
				v162 = lda_u32(add64(v110, splat64(12u64 as u64)), v158);
				v163 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v158, v87, v162);
				v164 = add64(v116, splat64(16u64 as u64));
				v165 = (l64(v163)[first(&v158)] as u64);
				v166 = (l64(v164)[first(&v158)] as u64);
				i474d9280e17233c0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v158, v165, v166, 16u32);
				v169 = lda_u32(add64(v116, splat64(144u64 as u64)), v158);
				v173 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
				v174 = and_r(v158, v173);
				v175 = any(&v174);
				if v175 {
					v178 = add64(v110, splat64(8u64 as u64));
					v179 = lda_u32(v178, v174);
					v180 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v179);
					sta_u32(add64(v180, splat64(344u64 as u64)), v174, splat(7u32 as u32));
					v183 = lda_u32(v178, v174);
					v184 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v183);
					sta_u32(add64(v184, splat64(348u64 as u64)), v174, splat(4294967295u32 as u32));
					v187 = lda_u32(v178, v174);
					v188 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v187);
					sta_u32(add64(v188, splat64(352u64 as u64)), v174, splat(0u32 as u32));
					v191 = lda_u32(v178, v174);
					v192 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v191);
					sta_u32(add64(v192, splat64(356u64 as u64)), v174, splat(0u32 as u32));
					v195 = lda_u32(v178, v174);
					v196 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v195);
					sta_u32(add64(v196, splat64(360u64 as u64)), v174, splat(0u32 as u32));
					v199 = lda_u32(v178, v174);
					v200 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v199);
					sta_u32(add64(v200, splat64(364u64 as u64)), v174, splat(0u32 as u32));
					v203 = lda_u32(v178, v174);
					v204 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v203);
					sta_u32(add64(v204, splat64(368u64 as u64)), v174, splat(0u32 as u32));
					v207 = lda_u32(v178, v174);
					v208 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v207);
					sta_u32(add64(v208, splat64(372u64 as u64)), v174, splat(0u32 as u32));
					v211 = lda_u32(v178, v174);
					v212 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v211);
					sta_u32(add64(v212, splat64(376u64 as u64)), v174, splat(16843009u32 as u32));
					v215 = lda_u32(v178, v174);
					v216 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v215);
					sta_u32(add64(v216, splat64(380u64 as u64)), v174, splat(65792u32 as u32));
					v219 = lda_u32(v178, v174);
					v220 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v219);
					sta_u32(add64(v220, splat64(384u64 as u64)), v174, splat(0u32 as u32));
					v223 = lda_u32(v178, v174);
					v224 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v223);
					sta_u32(add64(v224, splat64(388u64 as u64)), v174, splat(0u32 as u32));
					v227 = lda_u32(v178, v174);
					v228 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v227);
					sta_u32(add64(v228, splat64(392u64 as u64)), v174, splat(50462976u32 as u32));
					v231 = lda_u32(v178, v174);
					v232 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v231);
					sta_u32(add64(v232, splat64(396u64 as u64)), v174, splat(394500u32 as u32));
					v235 = lda_u32(v178, v174);
					v236 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v235);
					sta_u32(add64(v236, splat64(400u64 as u64)), v174, splat(0u32 as u32));
					v239 = lda_u32(v178, v174);
					v240 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v239);
					sta_u32(add64(v240, splat64(404u64 as u64)), v174, splat(0u32 as u32));
					v243 = lda_u32(v178, v174);
					v244 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v243);
					sta_u32(add64(v244, splat64(408u64 as u64)), v174, splat(0u32 as u32));
					v247 = lda_u32(v178, v174);
					v248 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v247);
					sta_u32(add64(v248, splat64(412u64 as u64)), v174, splat(0u32 as u32));
					v251 = lda_u32(v178, v174);
					v252 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v251);
					sta_u32(add64(v252, splat64(416u64 as u64)), v174, splat(0u32 as u32));
					v255 = lda_u32(v178, v174);
					v256 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v255);
					sta_u32(add64(v256, splat64(420u64 as u64)), v174, splat(0u32 as u32));
					v259 = lda_u32(v178, v174);
					v260 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v259);
					sta_u32(add64(v260, splat64(424u64 as u64)), v174, splat(0u32 as u32));
					v263 = lda_u32(v178, v174);
					v264 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v263);
					sta_u32(add64(v264, splat64(428u64 as u64)), v174, splat(0u32 as u32));
					v267 = lda_u32(v178, v174);
					v268 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v267);
					sta_u32(add64(v268, splat64(432u64 as u64)), v174, splat(0u32 as u32));
					v271 = lda_u32(v178, v174);
					v272 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v271);
					sta_u32(add64(v272, splat64(436u64 as u64)), v174, splat(0u32 as u32));
					v275 = lda_u32(v178, v174);
					v276 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v275);
					sta_u32(add64(v276, splat64(440u64 as u64)), v174, splat(0u32 as u32));
					v279 = lda_u32(v178, v174);
					v280 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v279);
					sta_u32(add64(v280, splat64(444u64 as u64)), v174, splat(0u32 as u32));
					v283 = lda_u32(v178, v174);
					v284 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v283);
					sta_u32(add64(v284, splat64(448u64 as u64)), v174, splat(0u32 as u32));
					v287 = lda_u32(v178, v174);
					v288 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v287);
					sta_u32(add64(v288, splat64(452u64 as u64)), v174, splat(0u32 as u32));
					v291 = lda_u32(v178, v174);
					v292 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v291);
					sta_u32(add64(v292, splat64(456u64 as u64)), v174, splat(0u32 as u32));
					v295 = lda_u32(v178, v174);
					v296 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v295);
					sta_u32(add64(v296, splat64(460u64 as u64)), v174, splat(0u32 as u32));
					v299 = lda_u32(v178, v174);
					v300 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v299);
					sta_u32(add64(v300, splat64(464u64 as u64)), v174, splat(0u32 as u32));
					v303 = lda_u32(v178, v174);
					v304 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v303);
					sta_u32(add64(v304, splat64(468u64 as u64)), v174, splat(0u32 as u32));
					v307 = lda_u32(v178, v174);
					v308 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v307);
					v309 = (((v87 as u64)) as *const u64).read_unaligned();
					v310 = lda_u32(v178, v174);
					v311 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v309, v310);
					v313 = lda_u64(add64(v311, splat64(24u64 as u64)), v174);
					v314 = (l64(v308)[first(&v174)] as u64);
					v315 = (l64(v313)[first(&v174)] as u64);
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v314, v315);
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
	} else {
		i30d031dca12a4a3d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v36, a0, a1, a2, v81, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_rowsout_items_inner`, called.
pub(super) unsafe fn i057bace0106d8f8f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 2])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 2])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = id552689065f77b2c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words2(v172)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i849a4ba87fd6a91e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `delta_batch_in_inner`, called.
pub(super) unsafe fn i0586aa4f98b03d5d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) {
	let mut v6: R<2>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v34: bool;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v56: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v105: u32;
	let mut v88: u64;
	let mut v93: u32;
	let mut v97: u32;
	v6 = k;
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0 as u64)) as *const u32).read_unaligned();
	v23 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v27 = cne_r(a3, splat(0u32 as u32));
	v28 = and_r(v6, v27);
	v29 = bic_r(v6, v28);
	v30 = any(&v29);
	if v30 {
		'b5: {
			v33 = (((a2.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v34 = (v33 != 0u32);
			if v34 {
				(((a2.wrapping_add((((8u32.wrapping_add(v20) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
				break 'b5;
			} else {
				v43 = a2.wrapping_add(8u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				(((v43 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
				break 'b5;
			}
		}
		if v30 {
			if ((0u32 < v21)) {
				v49 = 0u32;
				'l10: loop {
					'b13: {
						v56 = a1.wrapping_add((((v49.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						if v34 {
							(((v56.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
							break 'b13;
						} else {
							break 'b13;
						}
					}
					'b18: {
						if v30 {
							if ((0u32 < v23)) {
								v69 = 0u32;
								'l19: loop {
									'b26: {
										v76 = (((a2.wrapping_add((((v25.wrapping_add(v49.wrapping_mul(v23)).wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v76 != 4294967295u32)) {
											v88 = v56.wrapping_add((((60u32.wrapping_add(v69) as u64)).wrapping_mul(4u64)));
											v93 = (((a2.wrapping_add((((72u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v88 as u64)) as *mut u32).write_unaligned(v93);
											break 'b26;
										} else {
											break 'b26;
										}
									}
									if v30 {
										v97 = v69.wrapping_add(1u32);
										if v30 {
											if ((v97 < v23)) {
												v69 = v97;
												continue 'l19;
											} else {
												break 'b18;
											}
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					if v30 {
						v105 = v49.wrapping_add(1u32);
						if v30 {
							if ((v105 < v21)) {
								v49 = v105;
								continue 'l10;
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

/// `chains_count`'s chunk of every lane.
pub(super) unsafe fn i05bb2d59fe428183(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i999b99f8ec4c47df(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_sketch_items_n`, called.
pub(super) unsafe fn i05e495c804751f39(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v40: R<4>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<4>;
	let mut v58: R<4>;
	let mut v62: u32;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	'b5: {
		v3 = k;
		v12 = (l64(a0)[first(&v3)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = (l64(a3)[first(&v3)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 208);
				v24 = fla(cx.fp as u64 + 14080, 208);
				v25 = any(&v15);
				if v25 {
					i668dfbc18b685db2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, true);
					v32 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v3, 208);
					break 'b6;
				} else {
					ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v12, a1, a2, true);
					v36 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
				v40 = fla(cx.fp as u64 + 20736, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v3)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v3, v49);
				v51 = any(&v50);
				if v51 {
					ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v43, v45);
					v54 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
					break 'b9;
				} else {
					ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v47, v45);
					v58 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
			v62 = (((v41 as u64)) as *const u32).read_unaligned();
			v63 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v62 as u32));
			v64 = fla(cx.fp as u64 + 25600, 64);
			cpyb((cx.fp as u64 + 25600), (cx.fp as u64 + 20736), &v3, 64);
			v66 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
			v68 = lda_u32(add64(v66, splat64(8u64 as u64)), v3);
			v70 = cne_r(v68, splat(0u32 as u32));
			v71 = bic_r(v3, v70);
			v72 = any(&v71);
			if v72 {
				v74 = fla(cx.fp as u64 + 25600, 208);
				cpyb((cx.fp as u64 + 25600), (cx.fp as u64 + 7424), &v71, 208);
				v76 = fla(cx.fp as u64 + 25784, 208);
				v77 = ld_u64(((cx.fp as u64 + 25784)) as *const u8, iota(0), 208);
				v79 = lda_u32(add64(v77, splat64(0u64 as u64)), v71);
				v80 = bsl_r(v71, v79, splat(0u32 as u32));
				v29 = v80;
				break 'b5;
			} else {
				v29 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v27 = i8aa1f48a6c21c5c8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `text_ascii`, called.
pub(super) unsafe fn i0610da27e7a723f5(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v24: R<2>;
	let mut v47: R<2>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v6 = 0u32;
	v10 = add_r(a1, splat(a3 as u32));
	v12 = clt_r(v10, splat(a2 as u32));
	v13 = bic_r(v0, v12);
	v14 = bsl_r(v13, splat(a2 as u32), v10);
	(v16, v17, v18, v19) = (v0, a1, splat(v6 as u32), v5);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v14);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v35 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v17), 1);
					v38 = cge_r(v35, splat(128u32 as u32));
					v39 = and_r(v29, v38);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v18);
					v41 = orr_r(v19, v39);
					v42 = bic_r(v29, v41);
					v43 = any(&v42);
					if v43 {
						v47 = bsl_r(v42, add_r(v17, splat(1u32 as u32)), v17);
						(v16, v17, v18, v19) = (v42, v47, v40, v41);
						continue 'l1;
					} else {
						(v22, v23) = (v41, v40);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v0, v22);
		return bsl_r(v24, v14, v23);
	}
}

/// `own_len`, called.
pub(super) unsafe fn i06192742d3c87aba(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v1: R<2>;
	let mut v9: bool;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v17: u32;
	let mut v25: u32;
	let mut v23: u32;
	'b3: {
		v1 = k;
		v9 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v12 = (((a0 as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v9 {
			v17 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v25 = v17;
			break 'b3;
		} else {
			v23 = (((v12.wrapping_add(((v14.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `enc_row`, called.
pub(super) unsafe fn i0624f476297c53ed(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	v0 = k;
	v10 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
	v21 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), add_r(splat(v14.wrapping_add(a1).wrapping_mul(v16) as u32), a2)));
	v24 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v21), 1);
	return bsl_r(v0, { let w0 = words2(v24); let w1 = words2(splat(v16 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
}

/// `wv_ours`, called.
pub(super) unsafe fn i065208ac41c5e400(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v29: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b3: {
		v1 = k;
		v13 = a2.wrapping_add(324u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v14 as u32), a3), splat(0u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v18), 1);
		v22 = i54dbd0ecaeca633f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v21, a4);
		v23 = (a5 == 6u32);
		if v23 {
			v29 = splat(if v23 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v26 = i2598ec7b571f82f5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v22);
			v27 = cne_r(v26, splat(a5 as u32));
			v29 = v27;
			break 'b3;
		}
	}
	'b6: {
		v30 = v29;
		v31 = bic_r(v1, v30);
		v32 = any(&v31);
		if v32 {
			v34 = (((v13 as u64)) as *const u32).read_unaligned();
			v38 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v34 as u32), a3), splat(0u32 as u32))));
			v41 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v31, v38), 1);
			v42 = i3df1593e670bf6fd(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v31, a0, a1, v41);
			v44 = bsl_r(v31, ceq_r(v42, R([vdupq_n_u32(0); 2])), v29);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v29;
			break 'b6;
		}
	}
	v48 = v47;
	v49 = and_r(v1, v48);
	v50 = bic_r(v1, v49);
	return bsl_r(v50, v22, splat(4294967295u32 as u32));
}

/// `wv_step`, called.
pub(super) unsafe fn i068f508edfe86a40(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v29: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, splat(0u32 as u32), v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(v25, a2);
				v34 = and_r(v31, clt_r(v25, v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v51 = bsl_r(v35, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26) = (v35, v51, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `sw_of`, called.
pub(super) unsafe fn i06ae8b7b2a5408dd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) {
	let mut v9: R<2>;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: R<4>;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v44: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v51: R<4>;
	let mut v56: u32;
	let mut v57: R<4>;
	let mut v63: u32;
	let mut v64: R<4>;
	let mut v72: u32;
	let mut v73: R<4>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v92: R<4>;
	let mut v94: u32;
	let mut v96: R<4>;
	let mut v98: u32;
	let mut v100: R<4>;
	let mut v101: u64;
	let mut v102: u32;
	let mut v104: R<4>;
	let mut v105: u32;
	let mut v107: R<4>;
	let mut v108: u32;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v115: R<4>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v180: R<2>;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v199: R<2>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v214: R<4>;
	v9 = k;
	v29 = (((a1.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v31 = (((a1.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v32 = fla(cx.fp as u64 + 7168, 104);
	{ let i = words2(iota(0)); stj_u64(v9, splat64(a0 as u64), |j| (((cx.fp as u64 + 7168)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v34 = (cx.fp as u64 + 10496);
	v35 = (cx.fp as u64 + 17408);
	i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v9, a1);
	v37 = (cx.fp as u64 + 44544);
	{ let f = [(v37 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v35 as u64) as *mut u8, 216); }
	{ let f = [(v35 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v34 as u64) as *mut u8, 216); }
	v40 = (((v34 as u64)) as *const u32).read_unaligned();
	v41 = (cx.fp as u64 + 10504);
	v42 = (((v41 as u64)) as *const u32).read_unaligned();
	v44 = mul_r(splat(v40.wrapping_add(v42) as u32), a2);
	v45 = (!63u32);
	v47 = ((383u32 & v45)).wrapping_add(4194304u32);
	v50 = v29.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	v51 = fla(cx.fp as u64 + 7176, 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v47 as u32), |j| (((cx.fp as u64 + 7176)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v56 = (v47.wrapping_add(8u32.wrapping_mul(v29)).wrapping_add(63u32) & v45);
	v57 = fla(cx.fp as u64 + 7180, 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v56 as u32), |j| (((cx.fp as u64 + 7180)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v63 = (v56.wrapping_add(8u32.wrapping_mul(v50.wrapping_add(1u32))).wrapping_add(63u32) & v45);
	v64 = fla(cx.fp as u64 + 7184, 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v63 as u32), |j| (((cx.fp as u64 + 7184)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v72 = (v63.wrapping_add(16u32.wrapping_mul(24u32.wrapping_mul(v29.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32)))).wrapping_add(63u32) & v45);
	v73 = fla(cx.fp as u64 + 7188, 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v72 as u32), |j| (((cx.fp as u64 + 7188)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v78 = and_r(add_r(add_r(splat(v72 as u32), mul_r(splat(8u32 as u32), v44)), splat(63u32 as u32)), splat(v45 as u32));
	v79 = fla(cx.fp as u64 + 7192, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v78, |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v81 = mul_r(splat(4u32 as u32), v44);
	v84 = and_r(add_r(add_r(v78, v81), splat(63u32 as u32)), splat(v45 as u32));
	v85 = fla(cx.fp as u64 + 7196, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v84, |j| (((cx.fp as u64 + 7196)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v89 = and_r(add_r(add_r(v84, v81), splat(63u32 as u32)), splat(v45 as u32));
	v90 = fla(cx.fp as u64 + 7232, 104);
	{ let i = words2(iota(0)); stj_u32(v9, a2, |j| (((cx.fp as u64 + 7232)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v92 = fla(cx.fp as u64 + 7236, 104);
	v94 = (((v31.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v9, splat(v94 as u32), |j| (((cx.fp as u64 + 7236)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v96 = fla(cx.fp as u64 + 7240, 104);
	v98 = (((v31.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v9, splat(v98 as u32), |j| (((cx.fp as u64 + 7240)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v100 = fla(cx.fp as u64 + 7244, 104);
	v101 = (cx.fp as u64 + 10508);
	v102 = (((v101 as u64)) as *const u32).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v9, splat(v102 as u32), |j| (((cx.fp as u64 + 7244)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v104 = fla(cx.fp as u64 + 7248, 104);
	v105 = (((v41 as u64)) as *const u32).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v9, splat(v105 as u32), |j| (((cx.fp as u64 + 7248)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v107 = fla(cx.fp as u64 + 7252, 104);
	v108 = (((v34 as u64)) as *const u32).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v9, splat(v108 as u32), |j| (((cx.fp as u64 + 7252)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v110 = fla(cx.fp as u64 + 7256, 104);
	v111 = add_r(a2, splat(128u32 as u32));
	{ let i = words2(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(sub_r(v111, splat(1u32 as u32)).0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64 + 7256)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v115 = fla(cx.fp as u64 + 7260, 104);
	{ let i = words2(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(v111.0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64 + 7260)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v118 = fla(cx.fp as u64 + 7264, 104);
	v119 = ld_u32(((cx.fp as u64 + 7240)) as *const u8, iota(0), 104);
	v121 = ceq_r(v119, splat(2u32 as u32));
	v122 = bic_r(v9, v121);
	{ let i = words2(iota(0)); stj_u32(v9, bsl_r(v122, splat(1u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64 + 7264)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v128 = fla(cx.fp as u64 + 7268, 104);
	v129 = ld_u32(((cx.fp as u64 + 7240)) as *const u8, iota(0), 104);
	v131 = ceq_r(v129, splat(0u32 as u32));
	v132 = bic_r(v9, v131);
	v133 = ld_u32(((cx.fp as u64 + 7236)) as *const u8, iota(0), 104);
	v134 = ld_u32(((cx.fp as u64 + 7248)) as *const u8, iota(0), 104);
	{ let i = words2(iota(0)); stj_u32(v9, bsl_r(v132, add_r(v133, mul_r(splat(2u32 as u32), v134)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 7268)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v139 = ld_u32(((cx.fp as u64 + 7240)) as *const u8, iota(0), 104);
	v141 = ceq_r(v139, splat(2u32 as u32));
	v142 = and_r(v9, v141);
	v143 = bic_r(v9, v141);
	v144 = ld_u32(((cx.fp as u64 + 7236)) as *const u8, iota(0), 104);
	v145 = mul_r(splat(2u32 as u32), v144);
	v146 = ld_u32(((cx.fp as u64 + 7264)) as *const u8, iota(0), 104);
	v147 = mul_r(v145, v146);
	v148 = ld_u32(((cx.fp as u64 + 7236)) as *const u8, iota(0), 104);
	v149 = mul_r(splat(4u32 as u32), v148);
	v150 = ld_u32(((cx.fp as u64 + 7244)) as *const u8, iota(0), 104);
	v153 = bsl_r(v143, add_r(v149, mul_r(splat(6u32 as u32), v150)), v147);
	v154 = fla(cx.fp as u64 + 7204, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v89, |j| (((cx.fp as u64 + 7204)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v156 = ld_u32(((cx.fp as u64 + 7268)) as *const u8, iota(0), 104);
	v157 = mul_r(splat(384u32 as u32), v156);
	v158 = ld_u32(((cx.fp as u64 + 7256)) as *const u8, iota(0), 104);
	v162 = and_r(add_r(add_r(v89, mul_r(v157, v158)), splat(63u32 as u32)), splat(v45 as u32));
	v163 = fla(cx.fp as u64 + 7208, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v162, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v165 = ld_u32(((cx.fp as u64 + 7268)) as *const u8, iota(0), 104);
	v166 = mul_r(splat(768u32 as u32), v165);
	v167 = ld_u32(((cx.fp as u64 + 7264)) as *const u8, iota(0), 104);
	v171 = and_r(add_r(add_r(v162, mul_r(v166, v167)), splat(63u32 as u32)), splat(v45 as u32));
	v172 = fla(cx.fp as u64 + 7212, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v171, |j| (((cx.fp as u64 + 7212)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v174 = ld_u32(((cx.fp as u64 + 7244)) as *const u8, iota(0), 104);
	v175 = mul_r(splat(128u32 as u32), v174);
	v176 = ld_u32(((cx.fp as u64 + 7260)) as *const u8, iota(0), 104);
	v180 = and_r(add_r(add_r(v171, mul_r(v175, v176)), splat(63u32 as u32)), splat(v45 as u32));
	v181 = fla(cx.fp as u64 + 7216, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v180, |j| (((cx.fp as u64 + 7216)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v183 = ld_u32(((cx.fp as u64 + 7244)) as *const u8, iota(0), 104);
	v187 = and_r(add_r(add_r(v180, mul_r(splat(256u32 as u32), v183)), splat(63u32 as u32)), splat(v45 as u32));
	v188 = fla(cx.fp as u64 + 7220, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v187, |j| (((cx.fp as u64 + 7220)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v190 = ld_u32(((cx.fp as u64 + 7248)) as *const u8, iota(0), 104);
	v191 = mul_r(splat(4u32 as u32), v190);
	v196 = and_r(add_r(add_r(v187, mul_r(v191, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v45 as u32));
	v197 = fla(cx.fp as u64 + 7224, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v196, |j| (((cx.fp as u64 + 7224)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v199 = ld_u32(((cx.fp as u64 + 7248)) as *const u8, iota(0), 104);
	v204 = and_r(add_r(add_r(v196, mul_r(mul_r(splat(8u32 as u32), v199), a2)), splat(63u32 as u32)), splat(v45 as u32));
	v205 = fla(cx.fp as u64 + 7228, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v204, |j| (((cx.fp as u64 + 7228)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v207 = add_r(v204, splat(64u32 as u32));
	v211 = and_r(add_r(add_r(v207, mul_r(splat(32u32 as u32), v153)), splat(63u32 as u32)), splat(v45 as u32));
	v212 = fla(cx.fp as u64 + 7200, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v211, |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v214 = fla(cx.fp as u64 + 25600, 104);
	cpyb((cx.fp as u64 + 25600), (cx.fp as u64 + 7168), &v9, 104);
	return ;
}

