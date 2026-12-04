//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_seal_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia52e083c2293e1b9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v82: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: u64;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v154: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v171: u64;
	let mut v175: u64;
	let mut v178: R<2>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v195: R<2>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v206: R<1>;
	v9 = k;
	v47 = (l64(a3)[first(&v9)] as u64);
	v49 = eq64(a3, splat64(v47 as u64));
	v50 = bic_r(v9, v49);
	v51 = any(&v50);
	if v51 {
		v53 = (cx.fp as u64 + 7936);
		v54 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v56 = (cx.fp as u64 + 55296);
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v54 as u64) as *mut u8, 176); }
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v53 as u64) as *mut u8, 176); }
		v59 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a5, a3, a27);
		v61 = ceq_r(v59, splat(4294967295u32 as u32));
		v62 = and_r(v9, v61);
		v63 = bic_r(v9, v62);
		v64 = any(&v63);
		if v64 {
			'b7: {
				v68 = (words1(v59)[first(&v63)] as u32);
				v69 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v63, a5, a3, v68);
				v71 = lda_u32(add64(a3, splat64(12u64 as u64)), v63);
				v76 = bsl_w(v63, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v59, v71), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v78 = lda_u32(add64(a3, splat64(16u64 as u64)), v63);
				v82 = bsl_w(v63, add64(splat64(a2 as u64), cat_w(mul_r(v59, v78), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v88 = mul64(cat_w(mul_r(v59, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v90 = bsl_w(v63, add64(splat64(a4 as u64), v88), splat64(a4 as u64));
				v92 = bsl_w(v63, add64(splat64(a5 as u64), v88), splat64(a5 as u64));
				v95 = add_r(mul_r(sub_r(splat(a27 as u32), v69), splat(8u32 as u32)), a28);
				v96 = lda_u32(a3, v63);
				v101 = lda_u32(add64(v90, mul64(cat_w(add_r(splat(0u32 as u32), v96), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v63);
				v102 = cge_r(v95, v101);
				v103 = v102;
				v104 = bic_r(v63, v103);
				v105 = any(&v104);
				if v105 {
					v109 = lda_u32(add64(v92, splat64(360u64 as u64)), v104);
					v110 = cne_r(v109, splat(0u32 as u32));
					v111 = v110;
					v112 = bic_r(v104, v111);
					v114 = lda_u32(add64(v92, splat64(364u64 as u64)), v112);
					v117 = bsl_r(v104, orr_r(v110, cne_r(v114, splat(0u32 as u32))), v102);
					v120 = v117;
					break 'b7;
				} else {
					v120 = v102;
					break 'b7;
				}
			}
			v121 = v120;
			v122 = and_r(v63, v121);
			v123 = orr_r(v62, v122);
			v124 = bic_r(v63, v123);
			v125 = any(&v124);
			if v125 {
				'b12: {
					v127 = fla(cx.fp as u64 + 19968, 208);
					v128 = fla(cx.fp as u64 + 26624, 208);
					v129 = (l64(v76)[first(&v124)] as u64);
					v130 = (l64(v82)[first(&v124)] as u64);
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v124, v53, v129, v130, false);
					v132 = fla(cx.fp as u64 + 57856, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 57856), &v124, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v124, 208);
					v135 = fla(cx.fp as u64 + 33280, 64);
					v136 = add64(v76, splat64(4u64 as u64));
					v137 = lda_u32(v136, v124);
					v138 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v124, v53, v137);
					v139 = fla(cx.fp as u64 + 20172, 208);
					v140 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v141 = fla(cx.fp as u64 + 35328, 64);
					v142 = (l64(v138)[first(&v124)] as u64);
					v144 = eq64(v138, splat64(v142 as u64));
					v145 = bic_r(v124, v144);
					v146 = any(&v145);
					if v146 {
						i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v124, v138, v140);
						v150 = fla(cx.fp as u64 + 41472, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v124, 64);
						break 'b12;
					} else {
						i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v124, v142, v140);
						v154 = fla(cx.fp as u64 + 41472, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v124, 64);
						break 'b12;
					}
				}
				'b15: {
					cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v124, 64);
					v158 = lda_u32(v136, v124);
					v159 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v124, v53, v158);
					v160 = fla(cx.fp as u64 + 38400, 64);
					cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v124, 64);
					v162 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
					v164 = lda_u32(add64(v162, splat64(8u64 as u64)), v124);
					v167 = ceq_r(cne_r(v164, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
					v168 = and_r(v124, v167);
					v169 = any(&v168);
					if v169 {
						v171 = (l64(v159)[first(&v168)] as u64);
						id4f405f34071d6e5(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v168, v127, v171);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v175 = (l64(v159)[first(&v124)] as u64);
					i8870bac221653edb(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v124, v127, v135, v175, 0u64);
					cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v124, 64);
					v178 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
					v180 = lda_u32(add64(v178, splat64(8u64 as u64)), v124);
					v183 = ceq_r(cne_r(v180, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
					v184 = and_r(v124, v183);
					v185 = any(&v184);
					if v185 {
						v187 = add64(v92, splat64(372u64 as u64));
						v189 = lda_u64(add64(v159, splat64(320u64 as u64)), v184);
						sta_u32(v187, v184, (lo::<1, 2>(v189)));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v124, 64);
				v195 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
				v197 = lda_u32(add64(v195, splat64(8u64 as u64)), v124);
				v199 = cne_r(v197, splat(0u32 as u32));
				v200 = and_r(v124, v199);
				v201 = any(&v200);
				if v201 {
					v203 = add64(v92, splat64(360u64 as u64));
					v204 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v206 = lda_u32(add64(v204, splat64(8u64 as u64)), v200);
					sta_u32(v203, v200, orr_r(splat(2147483648u32 as u32), v206));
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
		i74bdb97ffe940ecb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v9, a0, a1, a2, v47, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `cache_commit_commit_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5371cf2947b8aea(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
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
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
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
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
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
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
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
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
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
							v158 = (words1(v156)[first(&v94)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i7a7edb37db230068(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `rr_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia53a539db4d0c20a(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	v0 = k;
	v9 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(32u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = ib451894ddfd5014e(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v11, v12, v13, a1);
	v16 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v14));
	v19 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v16), 1);
	return v19;
}

/// `state_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia54257bf00d7ac0c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = i6feb94ca465e612e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 18432), &v0, 80);
	v10 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, splat(a2 as u32), a3);
	return v10;
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia556221995fedae0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v13: u32;
	'b3: {
		v0 = k;
		v7 = ifb787f9b8e7f39fa(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
		if ((v7 > 1u32)) {
			v10 = a3.wrapping_add(1u32);
			v13 = v10;
			break 'b3;
		} else {
			v13 = 4294967295u32;
			break 'b3;
		}
	}
	return v13;
}

/// `phase_bloom_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia59f2553d83057c6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v3: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v77: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v82: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v95: R<1>;
	v3 = k;
	v17 = (l64(a0)[first(&v3)] as u64);
	v19 = eq64(a0, splat64(v17 as u64));
	v20 = bic_r(v3, v19);
	v21 = (l64(a1)[first(&v3)] as u64);
	v23 = eq64(a1, splat64(v21 as u64));
	v24 = bic_r(v3, v23);
	v25 = orr_r(v20, v24);
	v26 = (l64(a2)[first(&v3)] as u64);
	v28 = eq64(a2, splat64(v26 as u64));
	v29 = bic_r(v3, v28);
	v30 = orr_r(v25, v29);
	v31 = any(&v30);
	if v31 {
		v33 = add64(a2, splat64(220u64 as u64));
		v34 = lda_u32(v33, v3);
		v35 = bsl_r(v3, { let w0 = words1(a3); let w1 = words1(v34); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v36 = add64(a0, splat64(184u64 as u64));
		v37 = lda_u64(v36, v3);
		v38 = i30e33aa9a44e4bff(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, v37, v35);
		v39 = lda_u32(v33, v3);
		v42 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v39, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
		(v46, v47) = (v3, splat(1u32 as u32));
		'l3: loop {
			'b8: {
				v48 = any(&v46);
				if v48 {
					v71 = clt_r(v47, v42);
					v72 = and_r(v46, v71);
					v73 = any(&v72);
					if v73 {
						v77 = bsl_r(v72, mul_r(v47, splat(2u32 as u32)), v47);
						(v46, v47) = (v72, v77);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b11: {
				v50 = add64(a2, splat64(232u64 as u64));
				v51 = lda_u64(v36, v3);
				v52 = lda_u32(v33, v3);
				v54 = i350767a10ccc7af7(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, v50, v51, v38, bsl_r(v3, { let w0 = words1(a3); let w1 = words1(v52); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])));
				v55 = if56775f03da66d59(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, 0u64, 0u32, v54);
				v56 = lda_u64(v36, v3);
				v57 = mul_r(v35, v47);
				v59 = lo::<1, 2>(shr64(v54, (32u64 as u32) % 64));
				v63 = i75eab1432b382111(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, a1, v56, v47, add_r(v57, and_r(v59, sub_r(v47, splat(1u32 as u32)))));
				v64 = lo::<1, 2>(v55);
				v66 = cne_r(v64, splat(0u32 as u32));
				v67 = and_r(v3, v66);
				v68 = any(&v67);
				if v68 {
					{ let a = l64(add64(a1, cat_w(v63, R([vdupq_n_u32(0); 1])))); let xs = words1(v64); let ys = [0; 8]; let b = bits(&v67); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b11;
				} else {
					break 'b11;
				}
			}
			v86 = lo::<1, 2>(shr64(v55, (32u64 as u32) % 64));
			v88 = cne_r(v86, splat(0u32 as u32));
			v89 = and_r(v3, v88);
			v90 = any(&v89);
			if v90 {
				{ let a = l64(add64(add64(a1, cat_w(v63, R([vdupq_n_u32(0); 1]))), splat64(4u64 as u64))); let xs = words1(v86); let ys = [0; 8]; let b = bits(&v89); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				return ;
			} else {
				return ;
			}
		}
	} else {
		i3e1ba5008ea80113(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v17, v21, v26, a3);
		return ;
	}
}

/// `ukl_stc_u64`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia60904daa27aeb85(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: bool;
	'b3: {
		v1 = k;
		v12 = ceq_r((lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(0u32 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v15 = any(&v13);
		if v15 {
			sta_u64(add64(splat64(a0 as u64), a1), v13, a2);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v22 = any(&v14);
	if v22 {
		i6adc3ba4ddb672a6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v14, a0, a1, a2, 64u32);
		return ;
	} else {
		return ;
	}
}

/// `wave_retract_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia65a035beb982feb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v94: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v150: u32;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v187: R<1>;
	let mut v193: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v240: R<2>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v216: R<1>;
	let mut v218: R<2>;
	let mut v223: R<2>;
	let mut v224: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v248: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: u64;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: u64;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v265: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v293: u64;
	let mut v294: u32;
	let mut v295: u32;
	let mut v297: R<2>;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: u32;
	let mut v304: u64;
	let mut v273: R<1>;
	let mut v308: R<1>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v326: R<1>;
	let mut v327: R<2>;
	let mut v329: R<1>;
	v8 = k;
	v59 = (l64(a3)[first(&v8)] as u64);
	v61 = eq64(a3, splat64(v59 as u64));
	v62 = bic_r(v8, v61);
	v63 = any(&v62);
	if v63 {
		v65 = (cx.fp as u64 + 7936);
		v66 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v68 = (cx.fp as u64 + 48128);
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v66 as u64) as *mut u8, 176); }
		{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v65 as u64) as *mut u8, 176); }
		v71 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v8, a5, a3, a27);
		v73 = ceq_r(v71, splat(4294967295u32 as u32));
		v74 = and_r(v8, v73);
		v75 = bic_r(v8, v74);
		v76 = any(&v75);
		if v76 {
			'b7: {
				v80 = (words1(v71)[first(&v75)] as u32);
				v81 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v75, a5, a3, v80);
				v83 = lda_u32(add64(a3, splat64(12u64 as u64)), v75);
				v88 = bsl_w(v75, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v71, v83), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v90 = lda_u32(add64(a3, splat64(16u64 as u64)), v75);
				v94 = bsl_w(v75, add64(splat64(a2 as u64), cat_w(mul_r(v71, v90), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v100 = mul64(cat_w(mul_r(v71, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v102 = bsl_w(v75, add64(splat64(a4 as u64), v100), splat64(a4 as u64));
				v104 = bsl_w(v75, add64(splat64(a5 as u64), v100), splat64(a5 as u64));
				v107 = add_r(mul_r(sub_r(splat(a27 as u32), v81), splat(8u32 as u32)), a28);
				v108 = lda_u32(a3, v75);
				v113 = lda_u32(add64(v102, mul64(cat_w(add_r(splat(0u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v75);
				v114 = cge_r(v107, v113);
				v115 = v114;
				v116 = bic_r(v75, v115);
				v117 = any(&v116);
				if v117 {
					v121 = lda_u32(add64(v104, splat64(360u64 as u64)), v116);
					v122 = cne_r(v121, splat(0u32 as u32));
					v123 = v122;
					v124 = bic_r(v116, v123);
					v126 = lda_u32(add64(v104, splat64(364u64 as u64)), v124);
					v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v114);
					v132 = v129;
					break 'b7;
				} else {
					v132 = v114;
					break 'b7;
				}
			}
			v133 = v132;
			v134 = and_r(v75, v133);
			v135 = orr_r(v74, v134);
			v136 = bic_r(v75, v135);
			v137 = any(&v136);
			if v137 {
				v140 = lda_u32(add64(v88, splat64(0u64 as u64)), v136);
				v141 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v136, v65, v140);
				v143 = lda_u32(add64(v88, splat64(4u64 as u64)), v136);
				v144 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v136, v65, v143);
				v146 = lda_u32(add64(v94, splat64(12u64 as u64)), v136);
				v148 = lda_u32(add64(v94, splat64(8u64 as u64)), v136);
				v149 = (words1(v146)[first(&v136)] as u32);
				v150 = (words1(v148)[first(&v136)] as u32);
				v151 = i5432588f837b9258(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v136, v141, v144, v107, v149, v150);
				v152 = mul_r(splat(8u32 as u32), v107);
				v158 = lda_u32(add64(v144, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v152, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v136);
				v159 = ceq_r(v151, splat(4294967295u32 as u32));
				v162 = orr_r(v159, ceq_r(v158, splat(268435455u32 as u32)));
				v163 = and_r(v136, v162);
				v164 = orr_r(v135, v163);
				v165 = bic_r(v136, v164);
				v166 = any(&v165);
				if v166 {
					v173 = add64(v144, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v152, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
					v174 = lda_u32(v173, v165);
					v180 = lda_u32(add64(v144, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v152, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v165);
					v181 = mul_r(splat(8u32 as u32), v180);
					v187 = lda_u32(add64(v141, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v181, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v165);
					v193 = lda_u32(add64(v144, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v152, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v165);
					v199 = lda_u32(add64(v141, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v181, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v165);
					v201 = ceq_r(v174, splat(6u32 as u32));
					v202 = bic_r(v165, v201);
					v203 = bsl_r(v202, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
					v208 = lda_u32(add64(v88, mul64(cat_w(add_r(splat(2u32 as u32), v151), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v165);
					v209 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v165, v65, v208);
					(v212, v213) = (v165, splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v214 = any(&v212);
							if v214 {
								v235 = clt_r(v213, v199);
								v236 = and_r(v212, v235);
								v237 = any(&v236);
								if v237 {
									'b22: {
										v240 = id1c0f2146ce7f6f3(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v236, v65, v187, v193, v213);
										v241 = add_r(v213, splat(1u32 as u32));
										v243 = clt_r(v241, v199);
										v244 = and_r(v236, v243);
										v245 = any(&v244);
										if v245 {
											v248 = fla(cx.fp as u64 + 23296, 128);
											sta_u64(add64(v248, mul64(cat_w(v213, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v244, v240);
											break 'b22;
										} else {
											break 'b22;
										}
									}
									v255 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v203.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v258 = and_r(v255, ceq_r(v241, v199));
									v259 = and_r(v236, v258);
									v265 = lda_u32(add64(v144, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v152, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v259);
									ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v236, v209, v158, v213, bsl_w(v259, cat_w(sub_r(splat(4294967295u32 as u32), v265), R([vdupq_n_u32(0); 1])), v240));
									v270 = bic_r(v236, v164);
									v271 = any(&v270);
									if v271 {
										v273 = bsl_r(v270, v241, v213);
										(v212, v213) = (v270, v273);
										continue 'l12;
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
						v216 = v203;
						v218 = lda_u64(add64(v209, splat64(600u64 as u64)), v165);
						v223 = add64(v209, add64(v218, cat_w(mul_r(splat(4u32 as u32), v158), R([vdupq_n_u32(0); 1]))));
						v224 = v216;
						sta_u32(v223, v165, v224);
						i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v165, v209, v158, v224);
						v228 = cne_r(v148, splat(4u32 as u32));
						v229 = and_r(v165, v228);
						v230 = orr_r(v164, v229);
						v231 = bic_r(v165, v230);
						v232 = any(&v231);
						if v232 {
							'b27: {
								v276 = fla(cx.fp as u64 + 27392, 48);
								v277 = add64(v88, splat64(40u64 as u64));
								v278 = lda_u32(v277, v231);
								v279 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v231, v65, v278);
								v280 = fla(cx.fp as u64 + 28928, 48);
								v281 = (l64(v144)[first(&v231)] as u64);
								v283 = eq64(v144, splat64(v281 as u64));
								v284 = bic_r(v231, v283);
								v285 = (l64(v279)[first(&v231)] as u64);
								v287 = eq64(v279, splat64(v285 as u64));
								v288 = bic_r(v231, v287);
								v289 = orr_r(v284, v288);
								v290 = any(&v289);
								if v290 {
									v293 = (l64(v88)[first(&v231)] as u64);
									v294 = (words1(v146)[first(&v231)] as u32);
									v295 = (words1(v148)[first(&v231)] as u32);
									i64cd8e412ca97cf5(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v231, v293, v144, v279, 2u32, v294, v295);
									v297 = fla(cx.fp as u64 + 34304, 48);
									cpyb((cx.fp as u64 + 28928), (cx.fp as u64 + 34304), &v231, 48);
									break 'b27;
								} else {
									v300 = (l64(v88)[first(&v231)] as u64);
									v301 = (words1(v146)[first(&v231)] as u32);
									v302 = (words1(v148)[first(&v231)] as u32);
									ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v231, v300, v281, v285, 2u32, v301, v302);
									v304 = (cx.fp as u64 + 34304);
									cpy(at((cx.fp as u64 + 28928), iota(0), 48), [(v304 as u64); 8], &v231, 48);
									break 'b27;
								}
							}
							cpyb((cx.fp as u64 + 27392), (cx.fp as u64 + 28928), &v231, 48);
							v308 = lda_u32(v277, v231);
							v309 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v231, v65, v308);
							v310 = fla(cx.fp as u64 + 23296, 128);
							v311 = sub_r(v199, splat(1u32 as u32));
							v312 = R(core::array::from_fn(|r| vshlq_u32(v151.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
							ib3fb15d6fe07759f(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v231, splat64(v65 as u64), v141, v276, v309, v151, v310, v311, splat(if true { u32::MAX } else { 0 }), orr_r(v312, add_r(v158, splat(1u32 as u32))));
							v317 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v203.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v318 = bic_r(v231, v317);
							sta_u32(v173, v231, bsl_r(v318, splat(4u32 as u32), splat(3u32 as u32)));
							v322 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v203.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v323 = and_r(v231, v322);
							v324 = any(&v323);
							if v324 {
								v326 = lda_u32(v277, v323);
								v327 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v323, v65, v326);
								v329 = lda_u32(add64(v144, splat64(360u64 as u64)), v323);
								if2089b7461c2d26c(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v323, v327, v329, v151, v209, v158);
								return ;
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
	} else {
		ic00ec2c2831bb3eb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, a1, a2, v59, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_digests_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia65b2b6a01e1ab6c(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	'b5: {
		v3 = k;
		v14 = (l64(a0)[first(&v3)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = (l64(a3)[first(&v3)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = fla(cx.fp as u64 + 7424, 208);
				v26 = fla(cx.fp as u64 + 14080, 208);
				v27 = any(&v17);
				if v27 {
					i31e86cff99645ecc(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
					v34 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v3, 208);
					break 'b6;
				} else {
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v14, a1, a2, false);
					v38 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
				v42 = fla(cx.fp as u64 + 20736, 64);
				v43 = a1.wrapping_add(4u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v45 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v44 as u32));
				v46 = fla(cx.fp as u64 + 7628, 208);
				v47 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v48 = fla(cx.fp as u64 + 22784, 64);
				v49 = (l64(v45)[first(&v3)] as u64);
				v51 = eq64(v45, splat64(v49 as u64));
				v52 = bic_r(v3, v51);
				v53 = any(&v52);
				if v53 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v45, v47);
					v56 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
					break 'b9;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v49, v47);
					v60 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
			v64 = (((v43 as u64)) as *const u32).read_unaligned();
			v65 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v64 as u32));
			v66 = fla(cx.fp as u64 + 25600, 64);
			cpyb((cx.fp as u64 + 25600), (cx.fp as u64 + 20736), &v3, 64);
			v68 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
			v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v3);
			v72 = cne_r(v70, splat(0u32 as u32));
			v73 = bic_r(v3, v72);
			v74 = any(&v73);
			if v74 {
				cpyb((cx.fp as u64 + 25600), (cx.fp as u64 + 20736), &v73, 64);
				v77 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
				v79 = lda_u32(add64(v77, splat64(0u64 as u64)), v73);
				v83 = bsl_r(v73, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v79, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), splat(0u32 as u32));
				v31 = v83;
				break 'b5;
			} else {
				v31 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v29 = icdfb8aeec928de1f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v14, a1, a2, v18, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `ic_runs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6690c83fb5c0cc6(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i4d81e59d69a1dbb6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `consolidate_digests_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6734941d6a1565f(cx: Cx) {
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
	ib5f4b1385fcfd262(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_retract_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia69a7f99779f71e6(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v10: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: u64;
	let mut v38: u32;
	let mut v43: u32;
	let mut v45: R<1>;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: u32;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: u32;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: u32;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v158: u32;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: u32;
	let mut v180: u32;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: u32;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	'b5: {
		v10 = k;
		v26 = (l64(a0)[first(&v10)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v10, v28);
		v30 = (l64(a3)[first(&v10)] as u64);
		v32 = eq64(a3, splat64(v30 as u64));
		v33 = bic_r(v10, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = a2.wrapping_add(20u64);
				v38 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v38.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v48 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v49 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v48 as u32));
					v51 = lda_u32(add64(v49, splat64(320u64 as u64)), v10);
					v52 = add_r(splat(320u32 as u32), v51);
					v54 = lda_u32(add64(v49, splat64(616u64 as u64)), v10);
					v56 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v52, v54).0[r], vdupq_n_s32(-2))));
					v59 = v56;
					break 'b6;
				} else {
					v59 = splat(0u32 as u32);
					break 'b6;
				}
			}
			'b9: {
				v61 = cgt_r(v59, splat(0u32 as u32));
				v62 = and_r(v10, v61);
				v63 = bsl_r(v62, v59, splat(0u32 as u32));
				v64 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v64.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v70 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v71 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v70 as u32));
					v73 = lda_u32(add64(v71, splat64(320u64 as u64)), v10);
					v74 = add_r(splat(320u32 as u32), v73);
					v76 = lda_u32(add64(v71, splat64(616u64 as u64)), v10);
					v78 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v74, v76).0[r], vdupq_n_s32(-2))));
					v81 = v78;
					break 'b9;
				} else {
					v81 = splat(0u32 as u32);
					break 'b9;
				}
			}
			'b12: {
				v83 = cgt_r(v81, v63);
				v84 = and_r(v10, v83);
				v85 = bsl_r(v84, v81, v63);
				v86 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v86.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v92 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v93 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v92 as u32));
					v95 = lda_u32(add64(v93, splat64(320u64 as u64)), v10);
					v96 = add_r(splat(320u32 as u32), v95);
					v98 = lda_u32(add64(v93, splat64(616u64 as u64)), v10);
					v100 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v96, v98).0[r], vdupq_n_s32(-2))));
					v103 = v100;
					break 'b12;
				} else {
					v103 = splat(0u32 as u32);
					break 'b12;
				}
			}
			'b15: {
				v105 = cgt_r(v103, v85);
				v106 = and_r(v10, v105);
				v107 = bsl_r(v106, v103, v85);
				v108 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v108.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v114 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v115 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v114 as u32));
					v117 = lda_u32(add64(v115, splat64(320u64 as u64)), v10);
					v118 = add_r(splat(320u32 as u32), v117);
					v120 = lda_u32(add64(v115, splat64(616u64 as u64)), v10);
					v122 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v118, v120).0[r], vdupq_n_s32(-2))));
					v125 = v122;
					break 'b15;
				} else {
					v125 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b18: {
				v127 = cgt_r(v125, v107);
				v128 = and_r(v10, v127);
				v129 = bsl_r(v128, v125, v107);
				v130 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v130.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v136 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v137 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v136 as u32));
					v139 = lda_u32(add64(v137, splat64(320u64 as u64)), v10);
					v140 = add_r(splat(320u32 as u32), v139);
					v142 = lda_u32(add64(v137, splat64(616u64 as u64)), v10);
					v144 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v140, v142).0[r], vdupq_n_s32(-2))));
					v147 = v144;
					break 'b18;
				} else {
					v147 = splat(0u32 as u32);
					break 'b18;
				}
			}
			'b21: {
				v149 = cgt_r(v147, v129);
				v150 = and_r(v10, v149);
				v151 = bsl_r(v150, v147, v129);
				v152 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v152.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v158 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v159 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v158 as u32));
					v161 = lda_u32(add64(v159, splat64(320u64 as u64)), v10);
					v162 = add_r(splat(320u32 as u32), v161);
					v164 = lda_u32(add64(v159, splat64(616u64 as u64)), v10);
					v166 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v162, v164).0[r], vdupq_n_s32(-2))));
					v169 = v166;
					break 'b21;
				} else {
					v169 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				v171 = cgt_r(v169, v151);
				v172 = and_r(v10, v171);
				v173 = bsl_r(v172, v169, v151);
				v174 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v174.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v180 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v181 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v180 as u32));
					v183 = lda_u32(add64(v181, splat64(320u64 as u64)), v10);
					v184 = add_r(splat(320u32 as u32), v183);
					v186 = lda_u32(add64(v181, splat64(616u64 as u64)), v10);
					v188 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v184, v186).0[r], vdupq_n_s32(-2))));
					v191 = v188;
					break 'b24;
				} else {
					v191 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				v193 = cgt_r(v191, v173);
				v194 = and_r(v10, v193);
				v195 = bsl_r(v194, v191, v173);
				v196 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v196.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v202 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v203 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v202 as u32));
					v205 = lda_u32(add64(v203, splat64(320u64 as u64)), v10);
					v206 = add_r(splat(320u32 as u32), v205);
					v208 = lda_u32(add64(v203, splat64(616u64 as u64)), v10);
					v210 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v206, v208).0[r], vdupq_n_s32(-2))));
					v213 = v210;
					break 'b27;
				} else {
					v213 = splat(0u32 as u32);
					break 'b27;
				}
			}
			v215 = cgt_r(v213, v195);
			v216 = and_r(v10, v215);
			v217 = bsl_r(v216, v213, v195);
			v45 = v217;
			break 'b5;
		} else {
			v43 = ib64bd6c0a412a1cb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, v26, a1, a2, v30, a4, a5);
			v45 = splat(v43 as u32);
			break 'b5;
		}
	}
	return v45;
}

/// `rr_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6a59f7f56815108(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>, a5: u64, a6: u64) {
	let mut v0: R<1>;
	let mut v9: R<2>;
	let mut v13: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	v0 = k;
	v9 = fla(cx.fp as u64 + 1792, 168);
	{ let i = words1(iota(0)); stj_u64(v0, add64(splat64(a0 as u64), a1), |j| (((cx.fp as u64 + 1792)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v13 = fla(cx.fp as u64 + 1800, 168);
	{ let i = words1(iota(0)); stj_u64(v0, add64(splat64(a2 as u64), a3), |j| (((cx.fp as u64 + 1800)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 1808, 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a5 as u64), |j| (((cx.fp as u64 + 1808)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 1816, 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a6 as u64), |j| (((cx.fp as u64 + 1816)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v21 = ld_u64(((cx.fp as u64 + 1800)) as *const u8, iota(0), 168);
	i9af259059a2d2f64(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v0, v21, a4, add64(v9, splat64(32u64 as u64)));
	v24 = fla(cx.fp as u64 + 7168, 168);
	cpyb((cx.fp as u64 + 7168), (cx.fp as u64 + 1792), &v0, 168);
	return ;
}

/// `replace_rows_replace_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6b8109f411b2b6d(cx: Cx) {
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
	if131d38a3dba9d1b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `replace_rows_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6d03a440dea3542(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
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
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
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
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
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
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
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
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = ib61f7b50331d2028(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							v174 = (words1(v172)[first(&v96)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		idc1ec176551623c2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `src_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6d1938da519855f(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v13: i64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v81: R<2>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	v2 = k;
	v9 = 0u32;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = 0i64;
	v15 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a0.wrapping_add(196u64) as u64)) as *const u32).read_unaligned();
	v18 = fla(cx.fp as u64 + 7424, 80);
	v19 = fla(cx.fp as u64 + 9984, 80);
	ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, splat(v15 as u32));
	v21 = fla(cx.fp as u64 + 27136, 80);
	cpyb((cx.fp as u64 + 9984), (cx.fp as u64 + 27136), &v2, 80);
	cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 9984), &v2, 80);
	(v25, v26, v27, v28, v29, v30, v31) = (v2, splat(a1 as u32), splat(0u32 as u32), splat(v9 as u32), splat64(v13 as u64), splat(v9 as u32), v10);
	'l1: loop {
		'b6: {
			v32 = fla(cx.fp as u64 + 7472, 80);
			v33 = ld_u32(((cx.fp as u64 + 7472)) as *const u8, iota(0), 80);
			v34 = fla(cx.fp as u64 + 7468, 80);
			v35 = ld_u32(((cx.fp as u64 + 7468)) as *const u8, iota(0), 80);
			v36 = sub_r(v33, v35);
			v37 = i7cef173fa23c53a4(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v25, v18);
			v38 = add_r(v36, v37);
			v39 = clt_r(v26, v38);
			v40 = add_r(v27, splat(1u32 as u32));
			v43 = orr_r(v39, ceq_r(v40, splat(v17 as u32)));
			v44 = and_r(v25, v43);
			v45 = any(&v44);
			if v45 {
				'b7: {
					(((a3 as u64)) as *mut u8).write_unaligned(((words1(cge_r(v26, v36))[last(&v44)] != 0) as u8));
					v49 = ((((a3 as u64)) as *const u8).read_unaligned() != 0);
					if v49 {
						v59 = fla(cx.fp as u64 + 7440, 80);
						v60 = ld_u64(((cx.fp as u64 + 7440)) as *const u8, iota(0), 80);
						v61 = ld_u64(((cx.fp as u64 + 7440)) as *const u8, iota(0), 80);
						v63 = lda_u32(add64(v61, splat64(8u64 as u64)), v44);
						v64 = bsl_r(v44, v63, v28);
						v67 = if960a06d0109ac50(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v44, v60, 0u32, sub_r(add_r(v64, v26), v36), splat(1u32 as u32), 0u64);
						v69 = bsl_w(v44, v67, v29);
						v71 = bsl_r(v44, (lo::<1, 2>(v69)), v30);
						(v77, v78, v79) = (v71, v64, v69);
						break 'b7;
					} else {
						v73 = ld_u32(((cx.fp as u64 + 7468)) as *const u8, iota(0), 80);
						v75 = bsl_r(v44, add_r(v73, v26), v30);
						(v77, v78, v79) = (v75, v28, v29);
						break 'b7;
					}
				}
				(((a2 as u64)) as *mut u32).write_unaligned((words1(v77)[last(&v44)] as u32));
				v81 = fla(cx.fp as u64 + 15872, 80);
				cpyb((cx.fp as u64 + 15872), (cx.fp as u64 + 7424), &v44, 80);
				v83 = orr_r(v31, v44);
				(v52, v53, v54, v55) = (v83, v78, v79, v77);
				break 'b6;
			} else {
				(v52, v53, v54, v55) = (v31, v28, v29, v30);
				break 'b6;
			}
		}
		'b10: {
			v56 = bic_r(v25, v52);
			v57 = any(&v56);
			if v57 {
				v86 = bsl_r(v56, sub_r(v26, v38), v26);
				v87 = fla(cx.fp as u64 + 7476, 80);
				v88 = ld_u32(((cx.fp as u64 + 7476)) as *const u8, iota(0), 80);
				v89 = fla(cx.fp as u64 + 13312, 80);
				ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v56, a0, v88);
				cpyb((cx.fp as u64 + 13312), (cx.fp as u64 + 27136), &v56, 80);
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 13312), &v56, 80);
				v95 = v86;
				break 'b10;
			} else {
				v95 = v26;
				break 'b10;
			}
		}
		if v57 {
			v97 = bsl_r(v56, v40, v27);
			if v57 {
				(v25, v26, v27, v28, v29, v30, v31) = (v56, v95, v97, v53, v54, v55, v52);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `chains_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6e537f786b18612(cx: Cx) {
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
	ib509c861e635fb88(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6e55d544d3101e1(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v19: i64;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: i64;
	let mut v31: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: i64;
	let mut v45: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<1>;
	let mut v80: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v94: R<2>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v19 = 0i64;
		v21 = (l64(a0)[first(&v8)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v8, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v29 = (((8u32 & ((!3u32)))) as i64);
				v31 = lda_u32(add64(a0, splat64(8u64 as u64)), v8);
				v37 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v29 as u64), mul64(sx64(v31), splat64((4i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
				v40 = add64(v37, cat_w(mul_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
				v43 = (((16u32 & ((!7u32)))) as i64);
				v45 = lda_u32(add64(v40, splat64(16u64 as u64)), v8);
				v51 = add64(v40, cat_w((lo::<1, 2>(add64(splat64(v43 as u64), mul64(sx64(v45), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
				v52 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
				v53 = and_r(a1, splat(4095u32 as u32));
				v55 = lda_u32(add64(v40, splat64(8u64 as u64)), v8);
				v57 = ceq_r(v55, splat(1u32 as u32));
				v58 = and_r(v8, v57);
				v59 = any(&v58);
				if v59 {
					v68 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v58, add64(v51, cat_w(mul_r(v52, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
					(v71, v72) = (v58, v68);
					break 'b6;
				} else {
					(v71, v72) = (v12, splat64(v19 as u64));
					break 'b6;
				}
			}
			v73 = bic_r(v8, v71);
			v74 = any(&v73);
			if v74 {
				v76 = mul_r(splat(2u32 as u32), v52);
				v80 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v73, add64(v51, cat_w(mul_r(v76, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v85 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v73, add64(v51, cat_w(mul_r(add_r(v76, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v86 = v80;
				v88 = lda_u32(add64(v40, splat64(4u64 as u64)), v73);
				v90 = shlv64(v86, and_r(lo::<1, 2>(cat_w(v88, R([vdupq_n_u32(0); 1]))), splat(63)));
				v94 = bsl_w(v73, orr_r(v90, v85), v72);
				v63 = v94;
				break 'b5;
			} else {
				v63 = v72;
				break 'b5;
			}
		} else {
			v61 = i0a15bf55f05272b4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v21, a1, a2);
			v63 = v61;
			break 'b5;
		}
	}
	return v63;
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

/// `live_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7396d2d964e181b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v14: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 1]);
	(v8, v9, v10, v11) = (v0, splat(a1 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v12 = any(&v8);
			if v12 {
				v18 = cne_r(v9, splat(4294967295u32 as u32));
				v19 = and_r(v8, v18);
				v20 = any(&v19);
				if v20 {
					'b9: {
						v23 = fla(cx.fp as u64 + 7424, 80);
						v24 = fla(cx.fp as u64 + 9984, 80);
						ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v19, a0, v9);
						v26 = fla(cx.fp as u64 + 22016, 80);
						cpyb((cx.fp as u64 + 9984), (cx.fp as u64 + 22016), &v19, 80);
						cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 9984), &v19, 80);
						v29 = ic6bb34e95126f3d1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v19, splat64(a0 as u64), v23, a2);
						v30 = cne_r(v29, splat(4294967295u32 as u32));
						v31 = v30;
						v32 = and_r(v19, v31);
						v33 = any(&v32);
						if v33 {
							v36 = i274e302d21843019(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v32, a0, a1, v29);
							v37 = bsl_r(v32, v36, v30);
							v40 = v37;
							break 'b9;
						} else {
							v40 = v30;
							break 'b9;
						}
					}
					v41 = v40;
					v42 = and_r(v19, v41);
					v43 = bsl_r(v42, v29, v10);
					v44 = orr_r(v11, v42);
					v45 = bic_r(v19, v44);
					v46 = fla(cx.fp as u64 + 7476, 80);
					v47 = ld_u32(((cx.fp as u64 + 7476)) as *const u8, iota(0), 80);
					v48 = bsl_r(v45, v47, v9);
					(v8, v9, v10, v11) = (v45, v48, v43, v44);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v14 = bic_r(v0, v11);
		return bsl_r(v14, splat(4294967295u32 as u32), v10);
	}
}

/// `k0_pass_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia75888c912861067(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u32;
	let mut v136: u32;
	let mut v138: u32;
	let mut v141: u32;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v147: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v155: R<1>;
	let mut v161: u32;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u32;
	let mut v173: u32;
	let mut v175: u32;
	let mut v178: u32;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v184: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u32;
	let mut v192: R<1>;
	let mut v198: u32;
	let mut v204: u32;
	let mut v205: u64;
	let mut v207: u32;
	let mut v208: u32;
	let mut v210: u32;
	let mut v212: u32;
	let mut v215: u32;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v221: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v224: u32;
	let mut v225: u64;
	let mut v227: u32;
	let mut v229: R<1>;
	let mut v235: u32;
	let mut v241: u32;
	let mut v242: u64;
	let mut v244: u32;
	let mut v245: u32;
	let mut v247: u32;
	let mut v249: u32;
	let mut v252: u32;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v258: u64;
	let mut v259: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v264: u32;
	let mut v266: R<1>;
	let mut v272: u32;
	let mut v278: u32;
	let mut v279: u64;
	let mut v281: u32;
	let mut v282: u32;
	let mut v284: u32;
	let mut v286: u32;
	let mut v289: u32;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v295: u64;
	let mut v296: u32;
	let mut v297: u64;
	let mut v298: u32;
	let mut v299: u64;
	let mut v301: u32;
	let mut v303: R<1>;
	let mut v309: u32;
	let mut v315: u32;
	let mut v316: u64;
	let mut v318: u32;
	let mut v319: u32;
	let mut v321: u32;
	let mut v323: u32;
	let mut v326: u32;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v332: u64;
	let mut v333: u32;
	let mut v334: u64;
	let mut v335: u32;
	let mut v336: u64;
	let mut v338: u32;
	let mut v340: R<1>;
	let mut v346: u32;
	let mut v352: u32;
	let mut v353: u64;
	let mut v355: u32;
	let mut v356: u32;
	let mut v358: u32;
	let mut v360: u32;
	let mut v363: u32;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v369: u64;
	let mut v370: u32;
	let mut v371: u64;
	let mut v372: u32;
	let mut v373: u64;
	let mut v375: u32;
	let mut v377: R<1>;
	let mut v383: u32;
	let mut v389: u32;
	let mut v390: u64;
	let mut v392: u32;
	let mut v393: u32;
	let mut v395: u32;
	let mut v397: u32;
	let mut v400: u32;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v406: u64;
	let mut v407: u32;
	let mut v408: u64;
	let mut v409: u32;
	let mut v410: u64;
	let mut v412: u32;
	let mut v414: R<1>;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64 + 7936);
	v64 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64 + 37376);
	{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v64 as u64) as *mut u8, 176); }
	{ let f = [(v64 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v63 as u64) as *mut u8, 176); }
	v69 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			'b13: {
				v122 = v80.wrapping_add(20u64);
				v123 = (((v122 as u64)) as *const u32).read_unaligned();
				if ((((v123.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v130 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v63, v130);
					v133 = (((v131.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v134 = 320u32.wrapping_add(v133);
					v136 = (((v131.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v138 = v134.wrapping_sub(v136).checked_div(4u32).unwrap_or(0);
					v141 = v138;
					break 'b13;
				} else {
					v141 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v143 = clt_r(v91, splat(v141 as u32));
				v144 = and_r(v110, v143);
				v145 = any(&v144);
				if v145 {
					v147 = v77.wrapping_add(16u64);
					v148 = (((v147 as u64)) as *const u32).read_unaligned();
					v149 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v63, v148);
					v150 = (((v147 as u64)) as *const u32).read_unaligned();
					v151 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v63, v150);
					v153 = (((v151.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v155 = add_r(splat(v153 as u32), mul_r(splat(4u32 as u32), v91));
					{ let i = words1(v155); stj_u32(v144, splat(0u32 as u32), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v161 = (((v122 as u64)) as *const u32).read_unaligned();
				if ((((v161.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v167 = (((v77.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v168 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v63, v167);
					v170 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v171 = 320u32.wrapping_add(v170);
					v173 = (((v168.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v175 = v171.wrapping_sub(v173).checked_div(4u32).unwrap_or(0);
					v178 = v175;
					break 'b19;
				} else {
					v178 = 0u32;
					break 'b19;
				}
			}
			'b22: {
				v180 = clt_r(v91, splat(v178 as u32));
				v181 = and_r(v110, v180);
				v182 = any(&v181);
				if v182 {
					v184 = v77.wrapping_add(20u64);
					v185 = (((v184 as u64)) as *const u32).read_unaligned();
					v186 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v181, v63, v185);
					v187 = (((v184 as u64)) as *const u32).read_unaligned();
					v188 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v181, v63, v187);
					v190 = (((v188.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v192 = add_r(splat(v190 as u32), mul_r(splat(4u32 as u32), v91));
					{ let i = words1(v192); stj_u32(v181, splat(0u32 as u32), |j| ((0u64.wrapping_add((v186 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v198 = (((v122 as u64)) as *const u32).read_unaligned();
				if ((((v198.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v204 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v205 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v63, v204);
					v207 = (((v205.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v208 = 320u32.wrapping_add(v207);
					v210 = (((v205.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v212 = v208.wrapping_sub(v210).checked_div(4u32).unwrap_or(0);
					v215 = v212;
					break 'b25;
				} else {
					v215 = 0u32;
					break 'b25;
				}
			}
			'b28: {
				v217 = clt_r(v91, splat(v215 as u32));
				v218 = and_r(v110, v217);
				v219 = any(&v218);
				if v219 {
					v221 = v77.wrapping_add(24u64);
					v222 = (((v221 as u64)) as *const u32).read_unaligned();
					v223 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v218, v63, v222);
					v224 = (((v221 as u64)) as *const u32).read_unaligned();
					v225 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v218, v63, v224);
					v227 = (((v225.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v229 = add_r(splat(v227 as u32), mul_r(splat(4u32 as u32), v91));
					{ let i = words1(v229); stj_u32(v218, splat(0u32 as u32), |j| ((0u64.wrapping_add((v223 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v235 = (((v122 as u64)) as *const u32).read_unaligned();
				if ((((v235.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v241 = (((v77.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v242 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v63, v241);
					v244 = (((v242.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v245 = 320u32.wrapping_add(v244);
					v247 = (((v242.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v249 = v245.wrapping_sub(v247).checked_div(4u32).unwrap_or(0);
					v252 = v249;
					break 'b31;
				} else {
					v252 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				v254 = clt_r(v91, splat(v252 as u32));
				v255 = and_r(v110, v254);
				v256 = any(&v255);
				if v256 {
					v258 = v77.wrapping_add(28u64);
					v259 = (((v258 as u64)) as *const u32).read_unaligned();
					v260 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v255, v63, v259);
					v261 = (((v258 as u64)) as *const u32).read_unaligned();
					v262 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v255, v63, v261);
					v264 = (((v262.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v266 = add_r(splat(v264 as u32), mul_r(splat(4u32 as u32), v91));
					{ let i = words1(v266); stj_u32(v255, splat(0u32 as u32), |j| ((0u64.wrapping_add((v260 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v272 = (((v122 as u64)) as *const u32).read_unaligned();
				if ((((v272.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v278 = (((v77.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v279 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v63, v278);
					v281 = (((v279.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v282 = 320u32.wrapping_add(v281);
					v284 = (((v279.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v286 = v282.wrapping_sub(v284).checked_div(4u32).unwrap_or(0);
					v289 = v286;
					break 'b37;
				} else {
					v289 = 0u32;
					break 'b37;
				}
			}
			'b40: {
				v291 = clt_r(v91, splat(v289 as u32));
				v292 = and_r(v110, v291);
				v293 = any(&v292);
				if v293 {
					v295 = v77.wrapping_add(32u64);
					v296 = (((v295 as u64)) as *const u32).read_unaligned();
					v297 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v292, v63, v296);
					v298 = (((v295 as u64)) as *const u32).read_unaligned();
					v299 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v292, v63, v298);
					v301 = (((v299.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v303 = add_r(splat(v301 as u32), mul_r(splat(4u32 as u32), v91));
					{ let i = words1(v303); stj_u32(v292, splat(0u32 as u32), |j| ((0u64.wrapping_add((v297 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v309 = (((v122 as u64)) as *const u32).read_unaligned();
				if ((((v309.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v315 = (((v77.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v316 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v63, v315);
					v318 = (((v316.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v319 = 320u32.wrapping_add(v318);
					v321 = (((v316.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v323 = v319.wrapping_sub(v321).checked_div(4u32).unwrap_or(0);
					v326 = v323;
					break 'b43;
				} else {
					v326 = 0u32;
					break 'b43;
				}
			}
			'b46: {
				v328 = clt_r(v91, splat(v326 as u32));
				v329 = and_r(v110, v328);
				v330 = any(&v329);
				if v330 {
					v332 = v77.wrapping_add(36u64);
					v333 = (((v332 as u64)) as *const u32).read_unaligned();
					v334 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v329, v63, v333);
					v335 = (((v332 as u64)) as *const u32).read_unaligned();
					v336 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v329, v63, v335);
					v338 = (((v336.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v340 = add_r(splat(v338 as u32), mul_r(splat(4u32 as u32), v91));
					{ let i = words1(v340); stj_u32(v329, splat(0u32 as u32), |j| ((0u64.wrapping_add((v334 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v346 = (((v122 as u64)) as *const u32).read_unaligned();
				if ((((v346.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v352 = (((v77.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v353 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v63, v352);
					v355 = (((v353.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v356 = 320u32.wrapping_add(v355);
					v358 = (((v353.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v360 = v356.wrapping_sub(v358).checked_div(4u32).unwrap_or(0);
					v363 = v360;
					break 'b49;
				} else {
					v363 = 0u32;
					break 'b49;
				}
			}
			'b52: {
				v365 = clt_r(v91, splat(v363 as u32));
				v366 = and_r(v110, v365);
				v367 = any(&v366);
				if v367 {
					v369 = v77.wrapping_add(40u64);
					v370 = (((v369 as u64)) as *const u32).read_unaligned();
					v371 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v366, v63, v370);
					v372 = (((v369 as u64)) as *const u32).read_unaligned();
					v373 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v366, v63, v372);
					v375 = (((v373.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v377 = add_r(splat(v375 as u32), mul_r(splat(4u32 as u32), v91));
					{ let i = words1(v377); stj_u32(v366, splat(0u32 as u32), |j| ((0u64.wrapping_add((v371 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v383 = (((v122 as u64)) as *const u32).read_unaligned();
				if ((((v383.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v389 = (((v77.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v390 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v63, v389);
					v392 = (((v390.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v393 = 320u32.wrapping_add(v392);
					v395 = (((v390.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v397 = v393.wrapping_sub(v395).checked_div(4u32).unwrap_or(0);
					v400 = v397;
					break 'b55;
				} else {
					v400 = 0u32;
					break 'b55;
				}
			}
			v402 = clt_r(v91, splat(v400 as u32));
			v403 = and_r(v110, v402);
			v404 = any(&v403);
			if v404 {
				v406 = v77.wrapping_add(44u64);
				v407 = (((v406 as u64)) as *const u32).read_unaligned();
				v408 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v403, v63, v407);
				v409 = (((v406 as u64)) as *const u32).read_unaligned();
				v410 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v403, v63, v409);
				v412 = (((v410.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v414 = add_r(splat(v412 as u32), mul_r(splat(4u32 as u32), v91));
				{ let i = words1(v414); stj_u32(v403, splat(0u32 as u32), |j| ((0u64.wrapping_add((v408 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_passes_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7618accd3211459(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v78: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: u32;
	v5 = k;
	v43 = (l64(a3)[first(&v5)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v5, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 55296);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words1(v55)[first(&v59)] as u32);
				v65 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(8u32 as u32)), a28);
				v92 = lda_u32(a3, v59);
				v97 = lda_u32(add64(v86, mul64(cat_w(add_r(splat(0u32 as u32), v92), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v59);
				v98 = cge_r(v91, v97);
				v99 = v98;
				v100 = bic_r(v59, v99);
				v101 = any(&v100);
				if v101 {
					v105 = lda_u32(add64(v88, splat64(360u64 as u64)), v100);
					v106 = cne_r(v105, splat(0u32 as u32));
					v107 = v106;
					v108 = bic_r(v100, v107);
					v110 = lda_u32(add64(v88, splat64(364u64 as u64)), v108);
					v113 = bsl_r(v100, orr_r(v106, cne_r(v110, splat(0u32 as u32))), v98);
					v116 = v113;
					break 'b7;
				} else {
					v116 = v98;
					break 'b7;
				}
			}
			v117 = v116;
			v118 = and_r(v59, v117);
			v119 = orr_r(v58, v118);
			v120 = bic_r(v59, v119);
			v121 = any(&v120);
			if v121 {
				'b12: {
					v123 = fla(cx.fp as u64 + 19968, 208);
					v124 = fla(cx.fp as u64 + 26624, 208);
					v125 = (l64(v72)[first(&v120)] as u64);
					v126 = (l64(v78)[first(&v120)] as u64);
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v49, v125, v126, true);
					v128 = fla(cx.fp as u64 + 57856, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 57856), &v120, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v120, 208);
					v131 = fla(cx.fp as u64 + 33280, 64);
					v132 = add64(v72, splat64(4u64 as u64));
					v133 = lda_u32(v132, v120);
					v134 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v49, v133);
					v135 = fla(cx.fp as u64 + 20172, 208);
					v136 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v137 = fla(cx.fp as u64 + 35328, 64);
					v138 = (l64(v134)[first(&v120)] as u64);
					v140 = eq64(v134, splat64(v138 as u64));
					v141 = bic_r(v120, v140);
					v142 = any(&v141);
					if v142 {
						i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v134, v136);
						v146 = fla(cx.fp as u64 + 41472, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v120, 64);
						break 'b12;
					} else {
						i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v138, v136);
						v150 = fla(cx.fp as u64 + 41472, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v120, 64);
						break 'b12;
					}
				}
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v120, 64);
				v154 = lda_u32(v132, v120);
				v155 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v49, v154);
				v156 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v157 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v158 = fla(cx.fp as u64 + 33296, 64);
				v159 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
				v160 = fla(cx.fp as u64 + 33300, 64);
				v161 = ld_u32(((cx.fp as u64 + 33300)) as *const u8, iota(0), 64);
				v162 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v163 = (((cx.fp as u64 + 33296).wrapping_add(first(&v120) as u64 * 64)) as *const u32).read_unaligned();
				i1065b67dd26c0c3f(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v123, v156, 12u32, v157, v163, v161, v162, v91);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i1616fb7d9515fbb2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7634401d329cc78(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v48: R<2>;
	'b3: {
		v3 = k;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a1)[first(&v3)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v3)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i0a1cf56700405d1b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 3u32);
			v31 = i57d3b5f9af46a0a7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
			v36 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v31, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), v29), 8u32);
			v38 = cge_r(v29, splat(8u32 as u32));
			v39 = bic_r(v3, v38);
			v40 = (!0u64);
			v46 = and_r(v36, bsl_w(v39, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v40 as u64)));
			v50 = v46;
			break 'b3;
		} else {
			v48 = i6d588046934a5d80(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, v17, v22, a3);
			v50 = v48;
			break 'b3;
		}
	}
	return v50;
}

/// `wave_filter_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7736f47408bc7f1(cx: Cx) {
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
	i53f7851eeeb85a0f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_net_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia780776e990c4696(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: R<1>;
	let mut v17: i32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v30: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v43: u32;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v79: bool;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v81: R<1>;
	let mut v113: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	'b4: {
		v4 = k;
		v10 = 0u32;
		v11 = R([vdupq_n_u32(0); 1]);
		v17 = 0i32;
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((0u32 < v19)) {
			(v23, v24) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v25 = i86c156b577987fd8(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, a1, a2, v24);
				v27 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v23, v25);
				v28 = any(&v4);
				if v28 {
					v43 = v24.wrapping_add(1u32);
					if v28 {
						if ((v43 < v19)) {
							(v23, v24) = (v27, v43);
							continue 'l3;
						} else {
							v30 = v27;
							break 'b4;
						}
					} else {
						v30 = v27;
						break 'b4;
					}
				} else {
					v30 = v27;
					break 'b4;
				}
			}
		} else {
			v30 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v31 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v30, 24301u64);
	v33 = (((v20.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v35 = v20.wrapping_add(((v33 as u64)));
	v37 = (((v20.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v39 = and_r((lo::<1, 2>(v31)), splat(v37 as u32));
	(v51, v52, v53, v54, v55) = (v4, v39, splat(v10 as u32), splat(v17 as u32), v11);
	'l7: loop {
		'b15: {
			v59 = { let a = at(0u64.wrapping_add((v35 as u64)), v52, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v51); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v60 = bsl_r(v51, v59, v53);
			v62 = ceq_r(v60, splat(0u32 as u32));
			v63 = and_r(v51, v62);
			v64 = bsl_r(v63, splat((0i64 as i32) as u32), v54);
			v65 = orr_r(v55, v63);
			v66 = bic_r(v51, v65);
			v67 = any(&v66);
			if v67 {
				(v76, v77, v78) = (v66, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
				'l14: loop {
					'b22: {
						v79 = any(&v76);
						if v79 {
							v88 = and_r(clt_r(v77, splat(v19 as u32)), v78);
							v89 = and_r(v76, v88);
							v90 = any(&v89);
							if v90 {
								v94 = i9136e0b9ec5ed93e(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v89, v20, sub_r(v60, splat(1u32 as u32)), v77);
								v95 = i41b58f88f7c1bbc8(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v89, a1, a2, v77);
								v97 = bsl_r(v89, eq64(v94, v95), v78);
								v98 = bic_r(v89, v65);
								v99 = any(&v98);
								if v99 {
									v103 = bsl_r(v98, add_r(v77, splat(1u32 as u32)), v77);
									(v76, v77, v78) = (v98, v103, v97);
									continue 'l14;
								} else {
									v81 = v97;
									break 'b22;
								}
							} else {
								v81 = v78;
								break 'b22;
							}
						} else {
							v81 = v78;
							break 'b22;
						}
					}
					v82 = v81;
					v83 = and_r(v66, v82);
					v84 = any(&v83);
					if v84 {
						v106 = i3fc5354a578e16a8(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v83, v20, v52);
						v107 = bsl_r(v83, v106, v64);
						v108 = orr_r(v65, v83);
						(v71, v72) = (v108, v107);
						break 'b15;
					} else {
						(v71, v72) = (v65, v64);
						break 'b15;
					}
				}
			} else {
				(v71, v72) = (v65, v64);
				break 'b15;
			}
		}
		v73 = bic_r(v51, v71);
		v74 = any(&v73);
		if v74 {
			v113 = bsl_r(v73, and_r(add_r(v52, splat(1u32 as u32)), splat(v37 as u32)), v52);
			if v74 {
				(v51, v52, v53, v54, v55) = (v73, v113, v60, v72, v71);
				continue 'l7;
			} else {
				return v72;
			}
		} else {
			return v72;
		}
	}
}

/// `i128_max`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia787b3a12c616551(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v0: R<1>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v4 = add64(a0, splat64(8u64 as u64));
	v5 = lda_u64(v4, v0);
	v6 = add64(a1, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = lt64s(v5, v7);
	v9 = v8;
	v10 = bic_r(v0, v9);
	v11 = lda_u64(v4, v10);
	v12 = lda_u64(v6, v10);
	v13 = eq64(v11, v12);
	v14 = v13;
	v15 = and_r(v10, v14);
	v16 = lda_u64(a0, v15);
	v17 = lda_u64(a1, v15);
	v20 = orr_r(v8, and_r(v13, lt64(v16, v17)));
	v21 = fla(cx.fp as u64 + 3328, 16);
	v22 = v20;
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	{ let i = words1(iota(0)); stj_u64(v0, bsl_w(v24, v26, v25), |j| (((cx.fp as u64 + 3328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 3336, 16);
	v30 = lda_u64(v6, v23);
	v31 = lda_u64(v4, v24);
	{ let i = words1(iota(0)); stj_u64(v0, bsl_w(v24, v31, v30), |j| (((cx.fp as u64 + 3336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 4096, 16);
	cpyb((cx.fp as u64 + 4096), (cx.fp as u64 + 3328), &v0, 16);
	v36 = fla(cx.fp as u64 + 1024, 16);
	cpyb((cx.fp as u64 + 1024), (cx.fp as u64 + 4096), &v0, 16);
	v38 = fla(cx.fp as u64 + 1536, 16);
	cpyb((cx.fp as u64 + 1536), (cx.fp as u64 + 1024), &v0, 16);
	return ;
}

