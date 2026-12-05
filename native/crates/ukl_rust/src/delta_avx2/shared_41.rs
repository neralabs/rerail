//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_held_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6097eb58c6ed273(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: u64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v135: R<1>;
	let mut v136: u32;
	let mut v137: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v138: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v140: R<1>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v158: u64;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v183: R<1>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v180: u32;
	'b5: {
		v2 = k;
		v18 = (l64(a0)[first(&v2) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = (l64(a1)[first(&v2) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a2)[first(&v2) & 7] as u64);
		v29 = eq64(a2, splat64(v27 as u64));
		v30 = bic_r(v2, v29);
		v31 = orr_r(v26, v30);
		v32 = (l64(a3)[first(&v2) & 7] as u64);
		v34 = eq64(a3, splat64(v32 as u64));
		v35 = bic_r(v2, v34);
		v36 = orr_r(v31, v35);
		v37 = (l64(a4)[first(&v2) & 7] as u64);
		v39 = eq64(a4, splat64(v37 as u64));
		v40 = bic_r(v2, v39);
		v41 = orr_r(v36, v40);
		v42 = (l64(a5)[first(&v2) & 7] as u64);
		v44 = eq64(a5, splat64(v42 as u64));
		v45 = bic_r(v2, v44);
		v46 = orr_r(v41, v45);
		v47 = (l64(a6)[first(&v2) & 7] as u64);
		v49 = eq64(a6, splat64(v47 as u64));
		v50 = bic_r(v2, v49);
		v51 = orr_r(v46, v50);
		v52 = any(&v51);
		if v52 {
			v57 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v59 = ceq_r(a9, splat(4294967295u32 as u32));
			v60 = and_r(v2, v59);
			v61 = bic_r(v2, v60);
			v62 = any(&v61);
			if v62 {
				'b8: {
					v68 = fla((cx.fp as u64).wrapping_add(9472), 352);
					v69 = fla((cx.fp as u64).wrapping_add(20736), 352);
					v70 = (l64(a0)[first(&v61) & 7] as u64);
					v72 = eq64(a0, splat64(v70 as u64));
					v73 = bic_r(v61, v72);
					v74 = any(&v73);
					if v74 {
						i83fa060f6a16bf69(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v61, a0, a9);
						v78 = fla((cx.fp as u64).wrapping_add(50688), 352);
						cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(50688), &v61, 352);
						break 'b8;
					} else {
						i205733c755cb4a20(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v61, v70, a9);
						v82 = fla((cx.fp as u64).wrapping_add(50688), 352);
						cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(50688), &v61, 352);
						break 'b8;
					}
				}
				'b11: {
					cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(20736), &v61, 352);
					v86 = fla((cx.fp as u64).wrapping_add(9772), 352);
					v88 = clt_r(v57, splat(2u32 as u32));
					v89 = bic_r(v61, v88);
					{ let i = words1(iota(0)); stj_u32(v61, bsl_r(v89, splat(2u32 as u32), v57), |j| (((cx.fp as u64).wrapping_add(9772)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v92 = fla((cx.fp as u64).wrapping_add(9752), 352);
					{ let i = words1(iota(0)); stj_u64(v61, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(9752)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v95 = cgt_r(v57, splat(0u32 as u32));
					v96 = and_r(v61, v95);
					v97 = any(&v96);
					if v97 {
						v99 = fla((cx.fp as u64).wrapping_add(9736), 352);
						v100 = i3cca72c6a8c83dea(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v96, a0, a1, a2, a3, a4, a5, a6, a7, a8, 0u32);
						{ let i = words1(iota(0)); stj_u64(v96, v100, |j| (((cx.fp as u64).wrapping_add(9736)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						break 'b11;
					} else {
						break 'b11;
					}
				}
				'b14: {
					v105 = cgt_r(v57, splat(1u32 as u32));
					v106 = and_r(v61, v105);
					v107 = any(&v106);
					if v107 {
						v109 = fla((cx.fp as u64).wrapping_add(9744), 352);
						v110 = i3cca72c6a8c83dea(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v106, a0, a1, a2, a3, a4, a5, a6, a7, a8, 1u32);
						{ let i = words1(iota(0)); stj_u64(v106, v110, |j| (((cx.fp as u64).wrapping_add(9744)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						break 'b14;
					} else {
						break 'b14;
					}
				}
				v114 = i1451ef7cbdad1e8a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v61, v68);
				(v116, v117, v118, v119) = (v61, v114, v60, splat(4294967295u32 as u32));
				'l15: loop {
					'b20: {
						v120 = any(&v116);
						if v120 {
							v128 = cne_r(v117, splat(4294967295u32 as u32));
							v129 = and_r(v116, v128);
							v130 = any(&v129);
							if v130 {
								(v135, v136, v137) = (v129, 2u32, splat(if true { u32::MAX } else { 0 }));
								'l21: loop {
									'b26: {
										v138 = any(&v135);
										if v138 {
											v151 = and_r(clt_r(splat(v136 as u32), v57), v137);
											v152 = and_r(v135, v151);
											v153 = any(&v152);
											if v153 {
												'b31: {
													v156 = i81ce5ac16251d0cb(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v152, a0, a9, v117);
													v157 = fla((cx.fp as u64).wrapping_add(39680), 80);
													v158 = (l64(a0)[first(&v152) & 7] as u64);
													v160 = eq64(a0, splat64(v158 as u64));
													v161 = bic_r(v152, v160);
													v162 = any(&v161);
													if v162 {
														if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v152, a0, v156);
														v166 = fla((cx.fp as u64).wrapping_add(51712), 80);
														cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51712), &v152, 80);
														break 'b31;
													} else {
														ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v152, v158, v156);
														v170 = fla((cx.fp as u64).wrapping_add(51712), 80);
														cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51712), &v152, 80);
														break 'b31;
													}
												}
												v173 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v152, v157, v117, splat(v136 as u32));
												v174 = i3cca72c6a8c83dea(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v152, a0, a1, a2, a3, a4, a5, a6, a7, a8, v136);
												v176 = bsl_r(v152, eq64(v173, v174), v137);
												v177 = bic_r(v152, v118);
												v178 = any(&v177);
												if v178 {
													v180 = v136.wrapping_add(1u32);
													(v135, v136, v137) = (v177, v180, v176);
													continue 'l21;
												} else {
													v140 = v176;
													break 'b26;
												}
											} else {
												v140 = v137;
												break 'b26;
											}
										} else {
											v140 = v137;
											break 'b26;
										}
									}
									v141 = bic_r(v129, v118);
									v142 = v140;
									v143 = and_r(v141, v142);
									v144 = bsl_r(v143, v117, v119);
									v145 = orr_r(v118, v143);
									v146 = bic_r(v129, v145);
									v147 = any(&v146);
									if v147 {
										v183 = i1451ef7cbdad1e8a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v146, v68);
										(v116, v117, v118, v119) = (v146, v183, v145, v144);
										continue 'l15;
									} else {
										(v122, v123) = (v145, v144);
										break 'b20;
									}
								}
							} else {
								(v122, v123) = (v118, v119);
								break 'b20;
							}
						} else {
							(v122, v123) = (v118, v119);
							break 'b20;
						}
					}
					v124 = bic_r(v61, v122);
					v125 = bsl_r(v124, splat(4294967295u32 as u32), v123);
					v66 = v125;
					break 'b5;
				}
			} else {
				v66 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v64 = ifb437a07e1069937(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, v22, v27, v32, v37, v42, v47, a7, a8, a9);
			v66 = v64;
			break 'b5;
		}
	}
	return v66;
}

/// `ord_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia62ff24cdd3fcd43(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v105: u64;
	let mut v110: u32;
	let mut v113: u32;
	let mut v115: bool;
	let mut v117: u32;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v73: R<2>;
	let mut v75: u64;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<2>;
	v2 = k;
	v19 = (cx.fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v22);
	v24 = fla((cx.fp as u64).wrapping_add(6912), 144);
	v26 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v27 = fla((cx.fp as u64).wrapping_add(11520), 80);
	i36d640cec0f73868(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v26);
	v29 = fla((cx.fp as u64).wrapping_add(27648), 80);
	cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(27648), &v2, 80);
	cpy(at((cx.fp as u64).wrapping_add(6912), iota(0), 144), at((cx.fp as u64).wrapping_add(11520), iota(0), 80), &v2, 80);
	v32 = fla((cx.fp as u64).wrapping_add(7008), 144);
	v33 = (cx.fp as u64).wrapping_add(6152);
	v34 = (((v33 as u64)) as *const u32).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v2, splat(v34 as u32), |j| (((cx.fp as u64).wrapping_add(7008)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
	v37 = 0u32;
	'l1: loop {
		'b4: {
			v38 = add64(v24, splat64(80u64 as u64));
			v40 = ((v37 as u64)).wrapping_mul(4u64);
			v41 = add64(v38, splat64(v40 as u64));
			v42 = (((v33 as u64)) as *const u32).read_unaligned();
			if ((v37 < v42)) {
				v105 = (((v19 as u64)) as *const u64).read_unaligned();
				v110 = (((v105.wrapping_shr(((16u32.wrapping_mul(v37) as u64)) as u32) as u32)) & 65535u32);
				v113 = v110;
				break 'b4;
			} else {
				v113 = 0u32;
				break 'b4;
			}
		}
		'b9: {
			{ let i = words1(iota(0)); stj_u32(v2, splat(v113 as u32), |j| (((cx.fp as u64).wrapping_add(6912).wrapping_add(80u64).wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
			v115 = any(&v2);
			if v115 {
				v117 = v37.wrapping_add(1u32);
				if v115 {
					if ((v117 < 4u32)) {
						v37 = v117;
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v45 = fla((cx.fp as u64).wrapping_add(7016), 144);
		v46 = (cx.fp as u64).wrapping_add(6156);
		v47 = (((v46 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v2, splat(v47 as u32), |j| (((cx.fp as u64).wrapping_add(7016)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v49 = fla((cx.fp as u64).wrapping_add(7048), 144);
		v50 = (((v46 as u64)) as *const u32).read_unaligned();
		v51 = fla((cx.fp as u64).wrapping_add(19456), 104);
		cpy(at((cx.fp as u64).wrapping_add(19456), iota(0), 104), at((cx.fp as u64).wrapping_add(6912), iota(0), 144), &v2, 104);
		v53 = fla((cx.fp as u64).wrapping_add(19552), 104);
		v54 = ld_u32(((cx.fp as u64).wrapping_add(19552)) as *const u8, iota(0), 104);
		v55 = add64(v51, splat64(80u64 as u64));
		v56 = (((cx.fp as u64).wrapping_add(19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v57 = i8a5401bbe219e282(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v2, v23, splat(v50 as u32), v56, v55);
		{ let i = words1(iota(0)); stj_u8(v2, and_r(cne_r(v57, splat(4294967295u32 as u32)), splat(1)), |j| (((cx.fp as u64).wrapping_add(7048)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v60 = fla((cx.fp as u64).wrapping_add(7020), 144);
		v61 = fla((cx.fp as u64).wrapping_add(6960), 144);
		v62 = ld_u32(((cx.fp as u64).wrapping_add(6960)) as *const u8, iota(0), 144);
		v63 = fla((cx.fp as u64).wrapping_add(6956), 144);
		v64 = ld_u32(((cx.fp as u64).wrapping_add(6956)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, sub_r(v62, v64), |j| (((cx.fp as u64).wrapping_add(7020)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v67 = fla((cx.fp as u64).wrapping_add(7024), 144);
		v68 = ld_u32(((cx.fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v68, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64).wrapping_add(7024)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v73 = fla((cx.fp as u64).wrapping_add(7028), 144);
		v75 = (((v23.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v2, splat(384u32.wrapping_add(((v75 as u32))) as u32), |j| (((cx.fp as u64).wrapping_add(7028)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v79 = fla((cx.fp as u64).wrapping_add(7032), 144);
		v80 = ld_u32(((cx.fp as u64).wrapping_add(7028)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v80, splat(32u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7032)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v83 = fla((cx.fp as u64).wrapping_add(7036), 144);
		v84 = ld_u32(((cx.fp as u64).wrapping_add(7032)) as *const u8, iota(0), 144);
		v85 = ld_u32(((cx.fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		v87 = add_r(mul_r(splat(4u32 as u32), v85), splat(7u32 as u32));
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v84, and_r(v87, splat(((!7u32)) as u32))), |j| (((cx.fp as u64).wrapping_add(7036)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v92 = fla((cx.fp as u64).wrapping_add(7040), 144);
		v93 = ld_u32(((cx.fp as u64).wrapping_add(7036)) as *const u8, iota(0), 144);
		v94 = ld_u32(((cx.fp as u64).wrapping_add(7024)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v93, mul_r(splat(8u32 as u32), v94)), |j| (((cx.fp as u64).wrapping_add(7040)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v98 = fla((cx.fp as u64).wrapping_add(7044), 144);
		v99 = ld_u32(((cx.fp as u64).wrapping_add(7040)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v99, splat(16u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7044)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v102 = fla((cx.fp as u64).wrapping_add(14336), 144);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(6912), &v2, 144);
		return ;
	}
}

/// `anti_rows_anti_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia694819dcb051d73(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v110: R<1>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v121: R<1>;
	let mut v123: R<2>;
	let mut v127: u32;
	let mut v129: u32;
	let mut v132: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v69 = 0u32;
					'l13: loop {
						'b18: {
							v75 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v76 = a4.wrapping_add(v75);
							v77 = a5.wrapping_add(v75);
							v82 = (((v76.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v83 = (v82 != 0u32);
							if v83 {
								'b19: {
									v93 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v94 = (v93 != 0u32);
									if v94 {
										v108 = splat(if v94 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v106 = bsl_r(v52, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
										v108 = v106;
										break 'b19;
									}
								}
								v110 = bsl_r(v52, ceq_r(v108, R([vdupq_n_u32(0); 1])), splat(if v83 { u32::MAX } else { 0 }));
								v97 = v110;
								break 'b18;
							} else {
								v97 = splat(if v83 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v98 = v97;
							v99 = and_r(v52, v98);
							v100 = any(&v99);
							if v100 {
								v115 = v76.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v116 = (((v115 as u64)) as *const u32).read_unaligned();
								(((v115 as u64)) as *mut u32).write_unaligned(v116.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v121 = bic_r(v52, v98);
							if v100 {
								v123 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v99, 176);
								v127 = 1u32;
								break 'b25;
							} else {
								v127 = v39;
								break 'b25;
							}
						}
						v129 = (words1(bsl_r(v121, splat(0u32 as u32), splat(v127 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v76, a3, v129);
						if v53 {
							v132 = v69.wrapping_add(1u32);
							if v53 {
								if ((v132 < v42)) {
									v69 = v132;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `semi_change_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6cb4d8e65f71a32(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i2a5dbd6b4ab00990(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `cache_open_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6e01079991a23b4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v110: R<1>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v121: R<1>;
	let mut v123: R<2>;
	let mut v127: u32;
	let mut v129: u32;
	let mut v132: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v69 = 0u32;
					'l13: loop {
						'b18: {
							v75 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v76 = a4.wrapping_add(v75);
							v77 = a5.wrapping_add(v75);
							v82 = (((v76.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v83 = (v82 != 0u32);
							if v83 {
								'b19: {
									v93 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v94 = (v93 != 0u32);
									if v94 {
										v108 = splat(if v94 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v106 = bsl_r(v52, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
										v108 = v106;
										break 'b19;
									}
								}
								v110 = bsl_r(v52, ceq_r(v108, R([vdupq_n_u32(0); 1])), splat(if v83 { u32::MAX } else { 0 }));
								v97 = v110;
								break 'b18;
							} else {
								v97 = splat(if v83 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v98 = v97;
							v99 = and_r(v52, v98);
							v100 = any(&v99);
							if v100 {
								v115 = v76.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v116 = (((v115 as u64)) as *const u32).read_unaligned();
								(((v115 as u64)) as *mut u32).write_unaligned(v116.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v121 = bic_r(v52, v98);
							if v100 {
								v123 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v99, 176);
								v127 = 1u32;
								break 'b25;
							} else {
								v127 = v39;
								break 'b25;
							}
						}
						v129 = (words1(bsl_r(v121, splat(0u32 as u32), splat(v127 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v76, a3, v129);
						if v53 {
							v132 = v69.wrapping_add(1u32);
							if v53 {
								if ((v132 < v42)) {
									v69 = v132;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_keep_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6ee65813bb1fce8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v17: R<1>;
	let mut v51: R<1>;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v91: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v106: u64;
	let mut v111: u32;
	let mut v112: bool;
	let mut v126: R<1>;
	let mut v123: u32;
	let mut v124: bool;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v130: u32;
	let mut v139: R<1>;
	let mut v135: u32;
	let mut v137: R<1>;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v140: R<1>;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v182: u64;
	let mut v183: u64;
	let mut v160: bool;
	let mut v162: u32;
	let mut v167: i64;
	let mut v168: u32;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v220: R<1>;
	let mut v221: u32;
	let mut v222: R<1>;
	let mut v230: R<1>;
	let mut v227: u32;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v198: u64;
	let mut v199: u64;
	let mut v200: u64;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v251: u64;
	let mut v253: u64;
	let mut v255: u64;
	let mut v257: u64;
	let mut v258: u32;
	let mut v263: u32;
	let mut v207: u32;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v274: u32;
	let mut v210: u64;
	let mut v243: u32;
	let mut v266: u32;
	let mut v267: u32;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v286: R<1>;
	let mut v289: R<2>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v316: u32;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v301: u32;
	let mut v302: u32;
	let mut v319: u32;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v304: u32;
	let mut v329: u32;
	let mut v331: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v343: u32;
	let mut v341: u32;
	let mut v347: u32;
	let mut v350: u32;
	let mut v351: u64;
	let mut v352: u64;
	let mut v353: u64;
	let mut v355: u64;
	let mut v356: u32;
	let mut v360: bool;
	let mut v364: u32;
	let mut v365: u32;
	let mut v371: u32;
	let mut v383: u64;
	let mut v385: u32;
	let mut v387: u32;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v597: u64;
	let mut v598: u64;
	let mut v405: R<1>;
	let mut v408: R<2>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v426: R<1>;
	let mut v427: R<2>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<2>;
	let mut v433: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<2>;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v453: R<1>;
	let mut v459: R<1>;
	let mut v460: u32;
	let mut v461: bool;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v504: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v469: u64;
	let mut v470: u64;
	let mut v471: u32;
	let mut v480: u32;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v525: R<1>;
	let mut v526: u32;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v487: u32;
	let mut v529: R<2>;
	let mut v531: u64;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v542: R<1>;
	let mut v546: bool;
	let mut v589: u32;
	let mut v550: u32;
	let mut v558: u32;
	let mut v559: R<1>;
	let mut v560: u32;
	let mut v561: R<1>;
	let mut v563: R<2>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v578: u32;
	v17 = k;
	v51 = R([vdupq_n_u32(0); 1]);
	v70 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3 as u64)) as *const u32).read_unaligned();
	v74 = (cx.fp as u64).wrapping_add(8704);
	v75 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v77 = (cx.fp as u64).wrapping_add(46592);
	core::ptr::copy((v77 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	core::ptr::copy((v75 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	v80 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, a29);
	if ((v80 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v84 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, v80);
			v88 = a1.wrapping_add((((v80.wrapping_mul(v70) as u64)).wrapping_mul(4u64)));
			v91 = a2.wrapping_add(((v80.wrapping_mul(v72) as u64)));
			v97 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v100 = a29.wrapping_sub(v84);
			v102 = ceq_r(a30, splat(0u32 as u32));
			v103 = and_r(v17, v102);
			v104 = any(&v103);
			if v104 {
				'b8: {
					v106 = a27.wrapping_add(0u64);
					v111 = (((v98.wrapping_add((((0u32.wrapping_add(v73) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v112 = (v100 >= v111);
					if v112 {
						v126 = splat(if v112 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v123 = (((v99.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v124 = (v123 != 0u32);
							if v124 {
								v139 = splat(if v124 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v135 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v137 = bsl_r(v103, splat(if ((v135 != 0u32)) { u32::MAX } else { 0 }), splat(if v124 { u32::MAX } else { 0 }));
								v139 = v137;
								break 'b13;
							}
						}
						v140 = bsl_r(v103, v139, splat(if v112 { u32::MAX } else { 0 }));
						v126 = v140;
						break 'b8;
					}
				}
				v127 = v126;
				v128 = bic_r(v103, v127);
				v130 = (words1(bsl_r(v128, splat(0u32 as u32), splat(1u32 as u32)))[first(&v103) & 7] as u32);
				(((v106 as u64)) as *mut u32).write_unaligned(v130);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v116 = a27.wrapping_add(0u64);
		v117 = (((v116 as u64)) as *const u32).read_unaligned();
		v118 = (v117 != 0u32);
		if v118 {
			return ;
		} else {
			v144 = (((v88.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v74, v144);
			v147 = (((v145.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v147 != 18446744073709551615u64)) {
				return ;
			} else {
				'b20: {
					v152 = (((v88.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v153 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v74, v152);
					v155 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v156 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v74, v155);
					if v104 {
						if v104 {
							v182 = v156.wrapping_add(328u64);
							v183 = (((v182 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v183 as u32)))) {
								v162 = 0u32;
								'l25: loop {
									'b32: {
										v167 = (((v156.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v162)) as u64))) as u64)) as *const i64).read_unaligned();
										v168 = (v167 as u32);
										v169 = fla((cx.fp as u64).wrapping_add(30208), 16);
										zrob((cx.fp as u64).wrapping_add(30208), &v103, 16);
										{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30208)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v172 = fla((cx.fp as u64).wrapping_add(30212), 16);
										{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30212)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v174 = fla((cx.fp as u64).wrapping_add(30216), 16);
										{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v176 = fla((cx.fp as u64).wrapping_add(30220), 16);
										{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30220)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v178 = (l64(v169)[first(&v103) & 7] as u64);
										v179 = i0009237b1fe573ee(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v103, v153, v168, 0u32, v178);
										if ((v179 == 4294967295u32)) {
											break 'b32;
										} else {
											if v104 {
												(((v153.wrapping_add(((v179 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
												v198 = v153.wrapping_add(((v179.wrapping_add(8u32) as u64)));
												v199 = v153.wrapping_add(376u64);
												v200 = (((v199 as u64)) as *const u64).read_unaligned();
												(((v198 as u64)) as *mut u32).write_unaligned(((v200 as u32)));
												(((v199 as u64)) as *mut u64).write_unaligned(((v179 as u64)));
												break 'b32;
											} else {
												break 'b32;
											}
										}
									}
									if v104 {
										v207 = v162.wrapping_add(1u32);
										if v104 {
											v210 = (((v182 as u64)) as *const u64).read_unaligned();
											if ((v207 < ((v210 as u32)))) {
												v162 = v207;
												continue 'l25;
											} else {
												break 'b20;
											}
										} else {
											break 'b20;
										}
									} else {
										break 'b20;
									}
								}
							} else {
								break 'b20;
							}
						} else {
							break 'b20;
						}
					} else {
						break 'b20;
					}
				}
				v160 = any(&v17);
				if v160 {
					'b31: {
						if v160 {
							(v220, v221, v222) = (v17, 0u32, v51);
							'l30: loop {
								'b41: {
									v227 = (((base_on(&v220, (v145.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v221)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v227 == 4294967295u32)) {
										v236 = orr_r(v222, v220);
										v239 = v236;
										break 'b41;
									} else {
										v239 = v222;
										break 'b41;
									}
								}
								v240 = bic_r(v220, v239);
								v241 = any(&v240);
								if v241 {
									v243 = v221.wrapping_add(1u32);
									if v241 {
										if ((v243 < 8u32)) {
											(v220, v221, v222) = (v240, v243, v239);
											continue 'l30;
										} else {
											v230 = v239;
											break 'b31;
										}
									} else {
										v230 = v239;
										break 'b31;
									}
								} else {
									v230 = v239;
									break 'b31;
								}
							}
						} else {
							v230 = v51;
							break 'b31;
						}
					}
					v231 = bic_r(v17, v230);
					v232 = any(&v231);
					if v232 {
						'b50: {
							v251 = (cx.fp as u64).wrapping_add(29696);
							core::ptr::copy((v74 as u64) as *const u8, (v251 as u64) as *mut u8, 176);
							v253 = (((v91 as u64)) as *const u64).read_unaligned();
							v255 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v231, v251, ((v253 as u32)));
							v257 = (((v255.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v258 = (v257 as u32);
							v263 = (((v145.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v258)) as u64))) as u64)) as *const u32).read_unaligned();
							if v232 {
								if ((0u32 < v258)) {
									(v266, v267) = (0u32, 0u32);
									'l55: loop {
										'b63: {
											v268 = add_r(splat(v266 as u32), a30);
											v269 = clt_r(v268, splat(v258 as u32));
											v270 = v269;
											v271 = and_r(v231, v270);
											v272 = any(&v271);
											if v272 {
												v286 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v268), splat(0u32 as u32))));
												v289 = ld_u64((0u64.wrapping_add((v255 as u64))) as *const u8, ix_on(v271, v286), 1);
												v292 = id23b37b1c756d085(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v271, v153, (lo::<1, 2>(v289)));
												v294 = bsl_r(v271, ceq_r(v292, splat(4294967295u32 as u32)), v269);
												v297 = v294;
												break 'b63;
											} else {
												v297 = v269;
												break 'b63;
											}
										}
										v298 = v297;
										v299 = bic_r(v231, v298);
										v301 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v231, bsl_r(v299, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
										v302 = v267.wrapping_add(v301);
										if v232 {
											v304 = v266.wrapping_add(a31);
											if v232 {
												if ((v304 < v258)) {
													(v266, v267) = (v304, v302);
													continue 'l55;
												} else {
													v274 = v302;
													break 'b50;
												}
											} else {
												v274 = v302;
												break 'b50;
											}
										} else {
											v274 = v302;
											break 'b50;
										}
									}
								} else {
									v274 = 0u32;
									break 'b50;
								}
							} else {
								v274 = 0u32;
								break 'b50;
							}
						}
						'b62: {
							v275 = and_r(v231, v102);
							v276 = any(&v275);
							if v276 {
								(((v116 as u64)) as *mut u32).write_unaligned(v274);
								break 'b62;
							} else {
								break 'b62;
							}
						}
						'b68: {
							v316 = (((v116 as u64)) as *const u32).read_unaligned();
							if v276 {
								v319 = ifec69eacf7d8a035(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v275, v153, v316);
								v320 = bsl_r(v275, splat(v319 as u32), splat(0u32 as u32));
								v323 = v320;
								break 'b68;
							} else {
								v323 = splat(0u32 as u32);
								break 'b68;
							}
						}
						'b75: {
							if v276 {
								(((v116 as u64)) as *mut u32).write_unaligned((words1(v323)[last(&v275)] as u32));
								break 'b75;
							} else {
								break 'b75;
							}
						}
						'b78: {
							v329 = (((v116 as u64)) as *const u32).read_unaligned();
							v331 = i34998fc7a8e75290(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v231, v153, v316);
							v333 = (((v153.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
							v334 = (v333 as u32);
							if ((v334 == 0u32)) {
								v343 = 0u32;
								break 'b78;
							} else {
								v341 = (((v153.wrapping_add(((v334.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v343 = v341;
								break 'b78;
							}
						}
						'b81: {
							if ((v331 != v343)) {
								v347 = 32u32.wrapping_add(4u32.wrapping_mul(v331));
								v350 = v347;
								break 'b81;
							} else {
								v350 = 0u32;
								break 'b81;
							}
						}
						'b84: {
							v351 = v153.wrapping_add(352u64);
							v352 = (((v351 as u64)) as *const u64).read_unaligned();
							v353 = 384u64.wrapping_add(v352);
							v355 = v353.wrapping_add(((v350 as u64)));
							v356 = v316.wrapping_sub(v329);
							v360 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v231, v99, 12u32, v355.wrapping_add((((v356 as u64)).wrapping_mul(64u64))));
							if v360 {
								v364 = 1u32;
								break 'b84;
							} else {
								v364 = 0u32;
								break 'b84;
							}
						}
						'b87: {
							v365 = i943e395fa62b260c(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v231, v364, a30, a31, a27);
							if v276 {
								(((v116 as u64)) as *mut u32).write_unaligned(v365);
								break 'b87;
							} else {
								break 'b87;
							}
						}
						v371 = (((v116 as u64)) as *const u32).read_unaligned();
						if ((v371 == 0u32)) {
							return ;
						} else {
							if v232 {
								'b94: {
									if ((v350 != 0u32)) {
										i6826a8b390d71c38(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v231, v153, v331, a30, a31);
										break 'b94;
									} else {
										break 'b94;
									}
								}
								'b99: {
									v383 = (((v351 as u64)) as *const u64).read_unaligned();
									v385 = 384u32.wrapping_add(((v383 as u32)));
									if v232 {
										if ((0u32 < v258)) {
											(v387, v388, v389) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
											'l100: loop {
												'b107: {
													v390 = add_r(splat(v387 as u32), a30);
													v391 = clt_r(v390, splat(v258 as u32));
													v392 = v391;
													v393 = and_r(v231, v392);
													v394 = any(&v393);
													if v394 {
														v405 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v390), splat(0u32 as u32))));
														v408 = ld_u64((0u64.wrapping_add((v255 as u64))) as *const u8, ix_on(v393, v405), 1);
														v411 = bsl_r(v393, (lo::<1, 2>(v408)), splat(0u32 as u32));
														v412 = id23b37b1c756d085(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v393, v153, v411);
														v413 = bsl_r(v393, v412, splat(4294967295u32 as u32));
														v415 = add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v390));
														v418 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v393, v415), 1);
														v419 = bsl_r(v393, v418, splat(0u32 as u32));
														(v422, v423, v424) = (v413, v419, v411);
														break 'b107;
													} else {
														(v422, v423, v424) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b107;
													}
												}
												'b111: {
													v426 = and_r(v391, ceq_r(v422, splat(4294967295u32 as u32)));
													v427 = fla((cx.fp as u64).wrapping_add(26624), 8);
													v428 = v426;
													v429 = bic_r(v231, v428);
													v430 = bsl_r(v429, splat(0u32 as u32), splat(1u32 as u32));
													v431 = fla((cx.fp as u64).wrapping_add(26880), 8);
													icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v231, v430, a30, a31, a27);
													v433 = fla((cx.fp as u64).wrapping_add(32768), 8);
													cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(32768), &v231, 8);
													cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(26880), &v231, 8);
													v436 = fla((cx.fp as u64).wrapping_add(27136), 8);
													v437 = fla((cx.fp as u64).wrapping_add(27392), 8);
													icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v231, v423, a30, a31, a27);
													cpyb((cx.fp as u64).wrapping_add(27392), (cx.fp as u64).wrapping_add(32768), &v231, 8);
													cpyb((cx.fp as u64).wrapping_add(27136), (cx.fp as u64).wrapping_add(27392), &v231, 8);
													v442 = clt_r(v388, splat(v329 as u32));
													v443 = and_r(v231, v442);
													v444 = bic_r(v231, v442);
													v445 = sub_r(splat(v329 as u32), v388);
													v446 = fla((cx.fp as u64).wrapping_add(26628), 8);
													v447 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v449 = clt_r(v445, v447);
													v450 = bic_r(v443, v449);
													v451 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v453 = bsl_r(v444, splat(0u32 as u32), bsl_r(v450, v451, v445));
													if v276 {
														(v459, v460) = (v275, 0u32);
														'l110: loop {
															v461 = any(&v459);
															if v461 {
																v464 = clt_r(splat(v460 as u32), v453);
																v465 = and_r(v459, v464);
																v466 = any(&v465);
																if v466 {
																	v469 = v153.wrapping_add(376u64);
																	v470 = (((v469 as u64)) as *const u64).read_unaligned();
																	v471 = (v470 as u32);
																	(((a28.wrapping_add((((1u32.wrapping_add(v460) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v471);
																	v480 = (((v153.wrapping_add(((v471.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(((v469 as u64)) as *mut u64).write_unaligned(((v480 as u64)));
																	v483 = bic_r(v465, v230);
																	v484 = any(&v483);
																	if v484 {
																		v487 = v460.wrapping_add(1u32);
																		(v459, v460) = (v483, v487);
																		continue 'l110;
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
													} else {
														break 'b111;
													}
												}
												'b120: {
													if v394 {
														'b124: {
															v490 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v491 = add_r(v388, v490);
															v493 = cne_r(v422, splat(4294967295u32 as u32));
															v494 = bic_r(v393, v493);
															v496 = clt_r(v491, splat(v329 as u32));
															v497 = and_r(v494, v496);
															v498 = bic_r(v494, v496);
															v499 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v500 = add_r(splat(1u32 as u32), v499);
															v504 = ld_u32(base_on(&v497, 0u64.wrapping_add((a28 as u64))), ix_on(v497, v500), 4);
															v509 = bsl_r(v494, bsl_r(v498, add_r(splat(v385 as u32), mul_r(sub_r(v491, splat(v329 as u32)), splat(64u32 as u32))), v504), v422);
															v510 = ld_u32(((cx.fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v511 = add_r(v389, v510);
															v512 = add_r(v509, splat(4u32 as u32));
															{ let i = words1(v512); stj_u32(v393, splat(0u32 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v394 {
																(v525, v526) = (v393, 0u32);
																'l123: loop {
																	v529 = add64(add64(splat64(v153 as u64), cat_w(v509, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																	v531 = (2u32.wrapping_mul(v526) as u64);
																	{ let i = words1(v509); stj_u16(v525, splat(0u16 as u32), |j| ((0u64.wrapping_add((v153 as u64)).wrapping_add(8u64).wrapping_add((v531 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v534 = bic_r(v525, v230);
																	v535 = any(&v534);
																	if v535 {
																		v550 = v526.wrapping_add(1u32);
																		if v535 {
																			if ((v550 < 4u32)) {
																				(v525, v526) = (v534, v550);
																				continue 'l123;
																			} else {
																				break 'b124;
																			}
																		} else {
																			break 'b124;
																		}
																	} else {
																		break 'b124;
																	}
																}
															} else {
																break 'b124;
															}
														}
														'b136: {
															v537 = bic_r(v393, v230);
															v538 = add_r(v509, splat(24u32 as u32));
															{ let i = words1(v538); stj_u32(v537, splat(8u32 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v542 = add_r(v509, splat(28u32 as u32));
															{ let i = words1(v542); stj_u32(v537, splat(0u32 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v546 = any(&v537);
															if v546 {
																v558 = 0u32;
																'l135: loop {
																	v559 = add_r(v509, splat(32u32 as u32));
																	v560 = 4u32.wrapping_mul(v558);
																	v561 = add_r(v559, splat(v560 as u32));
																	v563 = add64(splat64(v153 as u64), cat_w(v561, R([vdupq_n_u32(0); 1])));
																	v565 = id7411fc8424e9b80(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v537, v145, v258, v263, add_r(v511, v423), v558);
																	v566 = id7411fc8424e9b80(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v537, v145, v258, v263, v511, v558);
																	{ let i = words1(v561); stj_u32(v537, sub_r(v565, v566), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v546 {
																		v578 = v558.wrapping_add(1u32);
																		if v546 {
																			if ((v578 < 8u32)) {
																				v558 = v578;
																				continue 'l135;
																			} else {
																				break 'b136;
																			}
																		} else {
																			break 'b136;
																		}
																	} else {
																		break 'b136;
																	}
																}
															} else {
																break 'b136;
															}
														}
														{ let i = words1(v509); stj_u32(v537, v424, |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v573 = and_r(v537, v428);
														v574 = any(&v573);
														if v574 {
															id19d1a00ae3dbc9c(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v573, v153, v509);
															break 'b120;
														} else {
															break 'b120;
														}
													} else {
														break 'b120;
													}
												}
												v518 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
												v519 = add_r(v388, v518);
												v520 = fla((cx.fp as u64).wrapping_add(27140), 8);
												v521 = ld_u32(((cx.fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
												v522 = add_r(v389, v521);
												if v232 {
													v589 = v387.wrapping_add(a31);
													if v232 {
														if ((v589 < v258)) {
															(v387, v388, v389) = (v589, v519, v522);
															continue 'l100;
														} else {
															break 'b99;
														}
													} else {
														break 'b99;
													}
												} else {
													break 'b99;
												}
											}
										} else {
											break 'b99;
										}
									} else {
										break 'b99;
									}
								}
								if v276 {
									v597 = v153.wrapping_add(368u64);
									v598 = (((v597 as u64)) as *const u64).read_unaligned();
									(((v597 as u64)) as *mut u64).write_unaligned(v598.wrapping_add(((v316 as u64))));
									if ((v316 > v329)) {
										(((v351 as u64)) as *mut u64).write_unaligned(((v385.wrapping_add(v356.wrapping_mul(64u32)).wrapping_sub(384u32) as u64)));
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
					} else {
						return ;
					}
				} else {
					return ;
				}
			}
		}
	}
}

/// `consolidate_segments`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia701923121c3e02c(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i835c81fa64493edf(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia73195ae9b9a53b5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v25: R<1>;
	let mut v20: R<2>;
	let mut v21: i64;
	let mut v23: R<1>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 1]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), v13);
			v21 = (a4 as i64);
			v23 = lo::<1, 2>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v25 = v23;
			break 'b3;
		}
	}
	{ let i = words1(a1); stj_u32(v0, v25, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v27 = add_r(a1, splat(4u32 as u32));
	{ let i = words1(v27); stj_u32(v0, splat(a3 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `change_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7b5e8f366b552ef(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	ice891924ed2a9998(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_ranks_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7c67ab08cede04d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v133: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v60, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v60, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v60, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v60, v105);
							if v107 {
								v133 = a1.wrapping_add((((v76.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v137 = idae3cc74c89cabad(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v106, v51, v133, a2.wrapping_add(((v76.wrapping_mul(v50) as u64))), a3, v83, v84);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v43;
								break 'b25;
							}
						}
						v142 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v140 as u32)))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v83, a3, v142);
						if v61 {
							v145 = v76.wrapping_add(1u32);
							if v61 {
								if ((v145 < v46)) {
									v76 = v145;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_claimant`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia84b9a6e662ff38c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32) -> u32 {
	let mut v1: R<1>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v29: u32;
	let mut v51: u32;
	let mut v34: u32;
	let mut v38: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: bool;
	let mut v59: u32;
	let mut v61: bool;
	let mut v64: bool;
	'b3: {
		v1 = k;
		v21 = a6.wrapping_add(324u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v29 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_mul(a8).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v29.wrapping_shr(28u32 as u32) != 6u32)) {
			v51 = 4294967295u32;
			break 'b3;
		} else {
			v34 = i72bc45ae36d16264(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a1, a4, a6, a8, a9);
			if ((v34 == 4294967295u32)) {
				v51 = 4294967295u32;
				break 'b3;
			} else {
				'b8: {
					v38 = (((v21 as u64)) as *const u32).read_unaligned();
					v45 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v38.wrapping_mul(a8).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v46 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a1, v45, a9);
					v47 = i5b0530fc1debfeac(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a1, a4, a6, a8, a9, a10);
					v48 = ib44eaf93110e16e1(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v46, v47, a9, a10);
					v49 = (v48 != 4294967295u32);
					if v49 {
						v59 = (((a7.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v48).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v61 = (v59 == a8.wrapping_add(1u32));
						v64 = v61;
						break 'b8;
					} else {
						v64 = v49;
						break 'b8;
					}
				}
				if v64 {
					v51 = v48;
					break 'b3;
				} else {
					v51 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v51;
}

/// `clif_rel_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia89810df6425ae11(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	'b5: {
		v3 = k;
		v18 = (l64(a0)[first(&v3) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lo::<1, 2>(a3);
			v25 = a1.wrapping_add(112u32);
			v28 = lda_u32(add64(a0, splat64(((v25 as u64)) as u64)), v3);
			v30 = v28;
			v32 = (v25 & ((18446744073709551608u64 as u32)));
			v34 = add_r(splat(v32 as u32), mul_r(v30, splat(8u32 as u32)));
			v36 = add_r(v34, splat(a2.wrapping_mul(120u32) as u32));
			v40 = lda_u32(add64(a0, cat_w(add_r(v36, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v45 = cne_r(and_r(eq64(cat_w(v40, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v46 = bic_r(v3, v45);
			v47 = any(&v46);
			if v47 {
				v56 = lda_u32(add64(a0, cat_w(add_r(v36, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v57 = and_r(v24, v56);
				v58 = add_r(v36, splat(32u32 as u32));
				v61 = lda_u32(add64(a0, cat_w(v58, R([vdupq_n_u32(0); 1]))), v46);
				v63 = v61;
				v65 = and_r(v58, splat(((18446744073709551612u64 as u32)) as u32));
				v67 = add_r(v65, mul_r(v63, splat(4u32 as u32)));
				v69 = add_r(v67, R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
				v72 = lda_u32(add64(a0, cat_w(v69, R([vdupq_n_u32(0); 1]))), v46);
				v76 = lda_u32(add64(a0, cat_w(add_r(v69, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v77 = sub_r(v76, v72);
				v79 = shl64(cat_w(v72, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
				v82 = bsl_w(v46, orr_r(v79, cat_w(v77, R([vdupq_n_u32(0); 1]))), splat64(0u64 as u64));
				v51 = v82;
				break 'b5;
			} else {
				v51 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v49 = i2c82f6b30e64313d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, a2, a3);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `enc_cost`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia89b205fa986b57c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool) -> u64 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	let mut v40: u64;
	'b3: {
		v3 = k;
		v10 = (((a0 as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1 as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		if ((v10 == 0u32)) {
			v26 = 0u64;
			break 'b3;
		} else {
			v24 = 8u64.wrapping_mul(v12.wrapping_add(v14));
			v26 = v24;
			break 'b3;
		}
	}
	'b8: {
		v27 = v26.wrapping_add(128u64);
		if a2 {
			'b9: {
				if ((v15 == 0u32)) {
					v39 = 0u64;
					break 'b9;
				} else {
					v37 = 8u64.wrapping_mul(v17.wrapping_add(v19));
					v39 = v37;
					break 'b9;
				}
			}
			v40 = v39.wrapping_add(128u64);
			v32 = v40;
			break 'b8;
		} else {
			v32 = 0u64;
			break 'b8;
		}
	}
	return v27.wrapping_add(v32);
}

/// `ch_rules`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8c0834ee5ea863a(cx: Cx, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: bool;
	let mut v13: u32;
	let mut v11: u32;
	let mut v18: u32;
	let mut v23: u32;
	let mut v21: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u32;
	'b3: {
		v0 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = (v7 == 18446744073709551615u64);
		if v8 {
			v13 = 4294967295u32;
			break 'b3;
		} else {
			v11 = (v7 as u32);
			v13 = v11;
			break 'b3;
		}
	}
	'b6: {
		if ((v13 == 4294967295u32)) {
			v18 = 0u32;
			break 'b6;
		} else {
			'b9: {
				if v8 {
					v23 = 4294967295u32;
					break 'b9;
				} else {
					v21 = (v7 as u32);
					v23 = v21;
					break 'b9;
				}
			}
			if ((v23 == 4294967295u32)) {
				v18 = 0u32;
				break 'b6;
			} else {
				v27 = (cx.fp as u64).wrapping_add(14080);
				ia3593d3b56f6f529(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v23);
				v29 = (cx.fp as u64).wrapping_add(26112);
				core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 80);
				v32 = (((v27.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v18 = v32;
				break 'b6;
			}
		}
	}
	return v18;
}

/// `merge_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8c43fa4ebeb6613(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	ibd1774e897b61ba7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8e896c71dad6dc3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v4: R<1>;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v29: u64;
	let mut v36: u64;
	let mut v34: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v44: u64;
	let mut v47: u64;
	'b3: {
		v4 = k;
		v20 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = (v20.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v24 = 1u32.wrapping_add(a3);
		v26 = i414b4f81fd53c055(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v24, a4.wrapping_shr(10u32 as u32));
		if ((v23 >= 8u32)) {
			v29 = (!0u64);
			v36 = v29;
			break 'b3;
		} else {
			v34 = 1u64.wrapping_shl(((v23.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v36 = v34;
			break 'b3;
		}
	}
	'b6: {
		v39 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v26, (((a4 & 1023u32)).wrapping_mul(v23)), 8u32);
		v40 = (v39 & v36);
		if ((v40 == v36)) {
			v44 = i34f41e073d7fbb5f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v40;
			break 'b6;
		}
	}
	return v47;
}

/// `wv_row_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia924576b0e9c44ef(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32) -> u32 {
	let mut v1: R<1>;
	let mut v19: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v39: u32;
	let mut v28: i64;
	let mut v29: u64;
	let mut v32: u32;
	let mut v36: u32;
	let mut v37: bool;
	let mut v45: u32;
	let mut v48: u32;
	'b4: {
		v1 = k;
		v19 = (2654435769u32 ^ a9);
		v22 = a1.wrapping_add(((a8.wrapping_add(8u32) as u64)));
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v23)) {
			(v26, v27) = (0u32, v19);
			'l3: loop {
				v28 = ic3d3d9ee3b350c06(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v26);
				v29 = (v28 as u64);
				v32 = ((v27 ^ ((v29 as u32)))).wrapping_mul(2246822519u32);
				v36 = ((v32 ^ ((v29.wrapping_shr(32u64 as u32) as u32)))).wrapping_mul(3266489917u32);
				v37 = any(&v1);
				if v37 {
					v45 = v26.wrapping_add(1u32);
					if v37 {
						v48 = (((v22 as u64)) as *const u32).read_unaligned();
						if ((v45 < v48)) {
							(v26, v27) = (v45, v36);
							continue 'l3;
						} else {
							v39 = v36;
							break 'b4;
						}
					} else {
						v39 = v36;
						break 'b4;
					}
				} else {
					v39 = v36;
					break 'b4;
				}
			}
		} else {
			v39 = v19;
			break 'b4;
		}
	}
	return ((v39 ^ v39.wrapping_shr(15u32 as u32)));
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia935cbc36832cd5e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) -> u64 {
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: u64;
	v8 = (a2 ^ a3);
	v9 = (v8 as u32);
	v11 = (v8.wrapping_shr(32u64 as u32) as u32);
	v12 = v11.wrapping_shl(16u32 as u32);
	v14 = (v12 | v11.wrapping_shr(16u32 as u32));
	v15 = v9.wrapping_shl(16u32 as u32);
	v17 = (v15 | v9.wrapping_shr(16u32 as u32));
	v18 = (v9 ^ v14);
	v20 = v18.wrapping_mul(((18446744072069020081u64 as u32)));
	v21 = (v11 ^ v17);
	v23 = v21.wrapping_mul(((18446744071661406839u64 as u32)));
	v25 = (v20 ^ v20.wrapping_shr(15u32 as u32));
	v27 = (v23 ^ v23.wrapping_shr(13u32 as u32));
	v29 = (v25 ^ v27.wrapping_shr(16u32 as u32));
	v31 = (v27 ^ v25.wrapping_shr(16u32 as u32));
	v32 = (v29 as u64);
	return (((((v31 as u64)).wrapping_shl(32u64 as u32)) | v32));
}

/// `ord_a1`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia95872cbe7f64455(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v25: R<1>;
	let mut v19: u32;
	let mut v21: R<1>;
	let mut v26: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v28: R<1>;
	let mut v48: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v51: u64;
	'b4: {
		v2 = k;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
			(v23, v24, v25) = (v2, 64u64, splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v26 = any(&v23);
					if v26 {
						v42 = lt64(splat64(v24 as u64), cat_w(v17, R([vdupq_n_u32(0); 1])));
						v43 = and_r(v23, v42);
						v44 = any(&v43);
						if v44 {
							v48 = bsl_r(v43, add_r(v25, splat(1u32 as u32)), v25);
							if v44 {
								v51 = v24.wrapping_mul(16u64);
								(v23, v24, v25) = (v43, v51, v48);
								continue 'l3;
							} else {
								v28 = v48;
								break 'b9;
							}
						} else {
							v28 = v25;
							break 'b9;
						}
					} else {
						v28 = v25;
						break 'b9;
					}
				}
				v31 = ceq_r(and_r(v28, splat(1)), splat(0u32 as u32));
				v32 = and_r(v2, v31);
				v33 = bic_r(v2, v31);
				v35 = lda_u32(add64(a0, splat64(132u64 as u64)), v32);
				v37 = lda_u32(add64(a0, splat64(120u64 as u64)), v33);
				v38 = bsl_r(v33, v37, v35);
				v21 = v38;
				break 'b4;
			}
		} else {
			v19 = iee30798a87ecade1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v21 = splat(v19 as u32);
			break 'b4;
		}
	}
	return v21;
}

/// `phase_digests`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia973173112d9b1cf(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>, a5: u32, a6: u64) {
	let mut v2: R<1>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v99: R<2>;
	let mut v101: R<1>;
	v2 = k;
	v19 = lda_u64(a1, v2);
	v21 = lda_u32(add64(v19, splat64(0u64 as u64)), v2);
	(v23, v24) = (0u32, splat64(0u64 as u64));
	'l1: loop {
		'b4: {
			v27 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v23) as u32), a4);
			v29 = clt_r(add_r(splat(v23 as u32), a4), splat(64u32 as u32));
			v32 = and_r(v29, clt_r(v27, v21));
			v33 = and_r(v2, v32);
			v34 = any(&v33);
			if v34 {
				v41 = lda_u64(a1, v33);
				v43 = lda_u32(add64(a1, splat64(36u64 as u64)), v33);
				v44 = mul_r(splat(4u32 as u32), v27);
				v48 = lda_u32(add64(v41, cat_w(add_r(v43, v44), R([vdupq_n_u32(0); 1]))), v33);
				v49 = ia4369ae5b475adf6(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v33, a0, v48);
				v50 = bsl_w(v33, v49, splat64(0u64 as u64));
				v51 = lda_u64(a1, v33);
				v53 = lda_u32(add64(a1, splat64(40u64 as u64)), v33);
				v57 = lda_u32(add64(v51, cat_w(add_r(v53, v44), R([vdupq_n_u32(0); 1]))), v33);
				v59 = ceq_r(v57, splat(1u32 as u32));
				v60 = bic_r(v33, v59);
				v63 = bsl_w(v33, bsl_w(v60, sub64(splat64(0u64 as u64), v50), v50), splat64(0u64 as u64));
				v66 = v63;
				break 'b4;
			} else {
				v66 = splat64(0u64 as u64);
				break 'b4;
			}
		}
		'b7: {
			v67 = fla((cx.fp as u64).wrapping_add(14592), 16);
			v68 = fla((cx.fp as u64).wrapping_add(15104), 16);
			i2f9372eb7163bd8a(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v2, v66, a4, a5, a6);
			v70 = fla((cx.fp as u64).wrapping_add(19456), 16);
			cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(19456), &v2, 16);
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(15104), &v2, 16);
			if v34 {
				v74 = lda_u64(a2, v33);
				v76 = lda_u32(add64(a2, splat64(8u64 as u64)), v33);
				v80 = add64(v74, cat_w(add_r(v76, mul_r(splat(8u32 as u32), v27)), R([vdupq_n_u32(0); 1])));
				v81 = ld_u64(((cx.fp as u64).wrapping_add(14592)) as *const u8, iota(0), 16);
				sta_u64(v80, v33, add64(v24, v81));
				break 'b7;
			} else {
				break 'b7;
			}
		}
		'b12: {
			v86 = fla((cx.fp as u64).wrapping_add(14600), 16);
			v87 = ld_u64(((cx.fp as u64).wrapping_add(14600)) as *const u8, iota(0), 16);
			v88 = add64(v24, v87);
			v89 = any(&v2);
			if v89 {
				v91 = v23.wrapping_add(a5);
				if v89 {
					if ((v91 < 64u32)) {
						(v23, v24) = (v91, v88);
						continue 'l1;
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
		v37 = ceq_r(a4, splat(0u32 as u32));
		v38 = and_r(v2, v37);
		v39 = any(&v38);
		if v39 {
			v99 = lda_u64(a2, v38);
			v101 = lda_u32(add64(a2, splat64(12u64 as u64)), v38);
			sta_u64(add64(v99, cat_w(add_r(v101, splat(8u32.wrapping_mul(a3) as u32)), R([vdupq_n_u32(0); 1]))), v38, v88);
			return ;
		} else {
			return ;
		}
	}
}

/// `text_utf8`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9b1a1cf749d7bd2(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v10: R<1>;
	let mut v12: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<1>;
	let mut v71: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v103: R<1>;
	'b3: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v23 = clt_r(a0, splat(128u32 as u32));
		v24 = and_r(v6, v23);
		v25 = any(&v24);
		if v25 {
			sta_u32(a1, v24, a0);
			(v30, v31) = (v24, 1u32);
			break 'b3;
		} else {
			(v30, v31) = (v10, v12);
			break 'b3;
		}
	}
	'b8: {
		v32 = bic_r(v6, v30);
		v33 = any(&v32);
		if v33 {
			'b9: {
				v36 = clt_r(a0, splat(2048u32 as u32));
				v37 = and_r(v32, v36);
				v38 = any(&v37);
				if v38 {
					v44 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
					sta_u32(a1, v37, orr_r(v44, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
					v50 = bsl_r(v37, splat(2u32 as u32), splat(v31 as u32));
					v51 = orr_r(v30, v37);
					(v54, v55) = (v51, v50);
					break 'b9;
				} else {
					(v54, v55) = (v30, splat(v31 as u32));
					break 'b9;
				}
			}
			v56 = bic_r(v32, v54);
			v57 = any(&v56);
			if v57 {
				'b14: {
					v60 = clt_r(a0, splat(65536u32 as u32));
					v61 = and_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						v66 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
						v71 = orr_r(v66, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						sta_u32(a1, v61, orr_r(v71, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
						v77 = bsl_r(v61, splat(3u32 as u32), v55);
						v78 = orr_r(v54, v61);
						(v81, v82) = (v78, v77);
						break 'b14;
					} else {
						(v81, v82) = (v54, v55);
						break 'b14;
					}
				}
				v83 = bic_r(v56, v81);
				v84 = any(&v83);
				if v84 {
					v87 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
					v92 = orr_r(v87, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
					v97 = orr_r(v92, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					sta_u32(a1, v83, orr_r(v97, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))));
					v103 = bsl_r(v83, splat(4u32 as u32), v82);
					v41 = v103;
					break 'b8;
				} else {
					v41 = v82;
					break 'b8;
				}
			} else {
				v41 = v55;
				break 'b8;
			}
		} else {
			v41 = splat(v31 as u32);
			break 'b8;
		}
	}
	return v41;
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9f570c063394ef3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	'b4: {
		v0 = k;
		v14 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(splat(4u32.wrapping_add(a5.wrapping_mul(v19)) as u32), a4), 1u32);
		v24 = lo::<1, 2>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v14 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words1(v39)[first(&v34) & 7] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (words1(a7)[first(&v43) & 7] as u32);
					v45 = i14284b02300658c8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v43, a0, a1, a2, a6, v44);
					v46 = bsl_r(v43, splat(v45 as u32), v36);
					v47 = bic_r(v34, v43);
					(v34, v35, v36) = (v47, v43, v46);
					continue 'l3;
				} else {
					v49 = bsl_r(v27, v36, v24);
					v32 = v49;
					break 'b4;
				}
			}
		} else {
			v32 = v24;
			break 'b4;
		}
	}
	return v32;
}

/// `wv_settled`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9fddd8050e867c5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32, a4: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v60: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v88: R<1>;
	'b5: {
		v0 = k;
		v13 = 0u32;
		v17 = mul_r(splat(8u32 as u32), a2);
		v20 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v17, splat(0u32 as u32))));
		v23 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v20), 1);
		v27 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v23), splat(4u32 as u32))));
		v30 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v27), 1);
		v33 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v17, splat(5u32 as u32))));
		v36 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v33), 1);
		v37 = ceq_r(v30, splat(4294967295u32 as u32));
		v38 = v37;
		v39 = bic_r(v0, v38);
		v43 = orr_r(v37, cne_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32(-3)))), splat(a3 as u32)));
		v44 = and_r(v0, v43);
		v45 = bic_r(v0, v44);
		v46 = any(&v45);
		if v46 {
			'b6: {
				if ((a4 == 4u32)) {
					v53 = ceq_r(v36, splat(5u32 as u32));
					v56 = and_r(orr_r(v53, ceq_r(v36, splat(6u32 as u32))), splat(1));
					v60 = v56;
					break 'b6;
				} else {
					'b11: {
						v58 = (a4 == 3u32);
						if v58 {
							v67 = ceq_r(v36, splat(0u32 as u32));
							v70 = v67;
							break 'b11;
						} else {
							v70 = splat(if v58 { u32::MAX } else { 0 });
							break 'b11;
						}
					}
					v71 = v70;
					v72 = and_r(v45, v71);
					v75 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v17, splat(2u32 as u32))));
					v78 = ld_u32(base_on(&v72, 0u64.wrapping_add((a1 as u64))), ix_on(v72, v75), 1);
					v81 = and_r(and_r(v70, ceq_r(v78, splat(0u32 as u32))), splat(1));
					v60 = v81;
					break 'b6;
				}
			}
			'b12: {
				v62 = cne_r(v60, R([vdupq_n_u32(0); 1]));
				v63 = and_r(v45, v62);
				v64 = bic_r(v45, v62);
				v65 = any(&v63);
				if v65 {
					v83 = and_r(v30, splat(7));
					v86 = v83;
					break 'b12;
				} else {
					v86 = splat(v13 as u32);
					break 'b12;
				}
			}
			v88 = bsl_r(v45, bsl_r(v64, splat(4294967295u32 as u32), v86), splat(4294967295u32 as u32));
			v51 = v88;
			break 'b5;
		} else {
			v51 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v51;
}

/// `consolidate_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa3efa2a0a5c9e20(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: u64;
	let mut v70: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: u64;
	let mut v145: u64;
	let mut v148: R<2>;
	let mut v149: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v157: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v164: u32;
	let mut v167: u32;
	let mut v169: u32;
	let mut v172: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = (l64(v67)[first(&v61) & 7] as u64);
				v70 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v69);
				if ((v70 != 0u64)) {
					(((v70 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v61, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v61, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v61, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v61, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v138 = a2.wrapping_add(((v78.wrapping_mul(v51) as u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v108, 176);
								v141 = fla((cx.fp as u64).wrapping_add(27904), 208);
								v142 = fla((cx.fp as u64).wrapping_add(34560), 208);
								v143 = (l64(v139)[first(&v108) & 7] as u64);
								ida5c69d67c6401e2(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v108, v143, v135, v138, true);
								v145 = (cx.fp as u64).wrapping_add(65536);
								cpy(at((cx.fp as u64).wrapping_add(34560), iota(0), 208), [(v145 as u64); 8], &v108, 208);
								cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(34560), &v108, 208);
								v148 = fla((cx.fp as u64).wrapping_add(41216), 64);
								v149 = v135.wrapping_add(4u64);
								v150 = (((v149 as u64)) as *const u32).read_unaligned();
								v151 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v108, v143, v150);
								v152 = fla((cx.fp as u64).wrapping_add(28108), 208);
								v153 = ld_u32(((cx.fp as u64).wrapping_add(28108)) as *const u8, iota(0), 208);
								v154 = (((cx.fp as u64).wrapping_add(28108).wrapping_add(first(&v108) as u64 * 208)) as *const u32).read_unaligned();
								v155 = fla((cx.fp as u64).wrapping_add(43264), 64);
								iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v108, v151, v154);
								v157 = (cx.fp as u64).wrapping_add(49152);
								cpy(at((cx.fp as u64).wrapping_add(43264), iota(0), 64), [(v157 as u64); 8], &v108, 64);
								cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(43264), &v108, 64);
								v160 = (((v149 as u64)) as *const u32).read_unaligned();
								v161 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v108, v143, v160);
								v162 = fla((cx.fp as u64).wrapping_add(41228), 64);
								v163 = ld_u32(((cx.fp as u64).wrapping_add(41228)) as *const u8, iota(0), 64);
								v164 = (((cx.fp as u64).wrapping_add(41228).wrapping_add(first(&v108) as u64 * 64)) as *const u32).read_unaligned();
								v167 = v164;
								break 'b25;
							} else {
								v167 = v44;
								break 'b25;
							}
						}
						v169 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v167 as u32)))[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v85, a3, v169);
						if v62 {
							v172 = v78.wrapping_add(1u32);
							if v62 {
								if ((v172 < v47)) {
									v78 = v172;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_stats_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaa730b00d094128(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i40de93bf55f38efd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `replace_rows_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaac052423f69e7b0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u64;
	let mut v129: u64;
	let mut v150: u32;
	let mut v132: u32;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v156: u32;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v6, v88);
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
		v99 = and_r(v6, v98);
		v100 = bic_r(v6, v99);
		v101 = any(&v100);
		if v101 {
			v113 = (((v70.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				'b17: {
					v119 = v67.wrapping_add(8u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v123);
					v126 = (((v70.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v129 = v124.wrapping_add(((((v126 as u32)) as u64)));
					if v101 {
						v150 = 128u32.checked_div(4u32).unwrap_or(0);
						if ((0u32 < v150)) {
							v132 = 0u32;
							'l18: loop {
								v135 = (344u32.wrapping_add(4u32.wrapping_mul(v132)) as u64);
								v136 = v121.wrapping_add(v135);
								v138 = (((v129.wrapping_add(v135) as u64)) as *const u32).read_unaligned();
								(((v136 as u64)) as *mut u32).write_unaligned(v138);
								if v101 {
									v156 = v132.wrapping_add(1u32);
									if v101 {
										if ((v156 < v150)) {
											v132 = v156;
											continue 'l18;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				v141 = (((v119 as u64)) as *const u32).read_unaligned();
				v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v141);
				v143 = (((v53 as u64)) as *const u64).read_unaligned();
				v144 = (((v119 as u64)) as *const u32).read_unaligned();
				v145 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v143, v144);
				v147 = (((v145.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i13c6843246d0f687(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v142, v147);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

