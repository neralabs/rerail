//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `anti_rows_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50715c8d8458b692(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_encplan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50841990d8ae8220(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<2>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v187: u64;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: u64;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: u64;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: R<2>;
	let mut v209: u64;
	let mut v212: u64;
	v6 = k;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 73216);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v6, v57);
		v59 = bic_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words1(v55)[first(&v59)] as u32);
				v65 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v59, a5, a3, v64);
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
					i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v125, v126, false);
					v128 = fla(cx.fp as u64 + 75776, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 75776), iota(0), 208), &v120, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v120, 208);
					v131 = fla(cx.fp as u64 + 33280, 64);
					v132 = add64(v72, splat64(4u64 as u64));
					v133 = lda_u32(v132, v120);
					v134 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v133);
					v135 = fla(cx.fp as u64 + 20172, 208);
					v136 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v137 = fla(cx.fp as u64 + 35328, 64);
					v138 = (l64(v134)[first(&v120)] as u64);
					v140 = eq64(v134, splat64(v138 as u64));
					v141 = bic_r(v120, v140);
					v142 = any(&v141);
					if v142 {
						iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v134, v136);
						v146 = fla(cx.fp as u64 + 59392, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v120, 64);
						break 'b12;
					} else {
						i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v138, v136);
						v150 = fla(cx.fp as u64 + 59392, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v120, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v120, 64);
					v154 = lda_u32(v132, v120);
					v155 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v154);
					v156 = fla(cx.fp as u64 + 37632, 104);
					v158 = lda_u32(add64(v72, splat64(8u64 as u64)), v120);
					v159 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v158);
					v160 = fla(cx.fp as u64 + 56320, 64);
					cpy(at((cx.fp as u64 + 56320), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v120, 64);
					v162 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
					v164 = lda_u32(add64(v162, splat64(4u64 as u64)), v120);
					v165 = fla(cx.fp as u64 + 40960, 104);
					v166 = (l64(v159)[first(&v120)] as u64);
					v168 = eq64(v159, splat64(v166 as u64));
					v169 = bic_r(v120, v168);
					v170 = (l64(v123)[first(&v120)] as u64);
					v172 = eq64(v123, splat64(v170 as u64));
					v173 = bic_r(v120, v172);
					v174 = orr_r(v169, v173);
					v175 = any(&v174);
					if v175 {
						i3f7d345ff4001c5b(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v159, v123, v164);
						v178 = fla(cx.fp as u64 + 81920, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v120, 104);
						break 'b15;
					} else {
						i06886be96890ee2c(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v166, v170, v164);
						v182 = fla(cx.fp as u64 + 81920, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v120, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v120, 104);
					v186 = fla(cx.fp as u64 + 44288, 352);
					v187 = (l64(v131)[first(&v120)] as u64);
					v189 = eq64(v131, splat64(v187 as u64));
					v190 = bic_r(v120, v189);
					v191 = orr_r(v173, v190);
					v192 = (l64(v155)[first(&v120)] as u64);
					v194 = eq64(v155, splat64(v192 as u64));
					v195 = bic_r(v120, v194);
					v196 = orr_r(v191, v195);
					v197 = (l64(v156)[first(&v120)] as u64);
					v199 = eq64(v156, splat64(v197 as u64));
					v200 = bic_r(v120, v199);
					v201 = orr_r(v196, v200);
					v202 = any(&v201);
					if v202 {
						if747fb64ab168494(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v123, v131, v155, v156);
						v205 = fla(cx.fp as u64 + 87552, 352);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v120, 352);
						break 'b18;
					} else {
						i199bf6cc4f5f1dfc(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v170, v187, v192, v197);
						v209 = (cx.fp as u64 + 87552);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v209 as u64); 8], &v120, 352);
						break 'b18;
					}
				}
				v212 = (l64(v88)[first(&v120)] as u64);
				i69b65491251c379a(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v186, v192, v212);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i8d55c75544a00d84(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50a2e89232345626(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v71: bool;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v121: R<1>;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v137: R<1>;
	let mut v149: R<1>;
	let mut v145: u32;
	let mut v147: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v150: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v161: R<2>;
	let mut v165: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v174: u32;
	let mut v176: u32;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u32;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v257: bool;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v229: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v242: u32;
	let mut v243: bool;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v230: R<1>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v318: bool;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: u32;
	let mut v292: u32;
	let mut v293: bool;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v375: bool;
	let mut v303: R<1>;
	let mut v347: u32;
	let mut v348: u32;
	let mut v349: bool;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v418: bool;
	let mut v312: R<1>;
	let mut v358: R<1>;
	let mut v360: R<2>;
	let mut v361: R<1>;
	let mut v396: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v433: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v444: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v370: R<1>;
	let mut v406: R<1>;
	let mut v453: u32;
	let mut v454: u32;
	let mut v455: bool;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v602: R<1>;
	let mut v604: R<1>;
	let mut v606: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v477: bool;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v625: bool;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: bool;
	let mut v598: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: bool;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v487: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v642: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v653: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: bool;
	let mut v520: R<1>;
	let mut v523: R<1>;
	let mut v661: R<1>;
	let mut v662: R<2>;
	let mut v663: R<1>;
	let mut v664: R<2>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<2>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1081: bool;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: bool;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v547: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v692: u32;
	let mut v693: u32;
	let mut v694: bool;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v1092: u64;
	let mut v1094: u32;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v1100: bool;
	let mut v563: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v577: R<1>;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v722: bool;
	let mut v707: R<1>;
	let mut v708: bool;
	let mut v1102: u64;
	let mut v583: u32;
	let mut v584: u32;
	let mut v585: u32;
	let mut v586: bool;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v581: R<1>;
	let mut v594: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: bool;
	let mut v1050: R<1>;
	let mut v591: R<1>;
	let mut v730: R<1>;
	let mut v732: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v744: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v759: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v770: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: bool;
	let mut v780: R<1>;
	let mut v782: R<2>;
	let mut v783: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v800: bool;
	let mut v794: R<1>;
	let mut v795: bool;
	let mut v828: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: bool;
	let mut v802: R<1>;
	let mut v1046: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v841: R<1>;
	let mut v844: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: bool;
	let mut v803: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v816: R<2>;
	let mut v817: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: bool;
	let mut v855: R<1>;
	let mut v859: R<1>;
	let mut v861: R<1>;
	let mut v867: R<1>;
	let mut v868: bool;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: bool;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v883: R<1>;
	let mut v885: R<1>;
	let mut v891: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v892: bool;
	let mut v969: bool;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: bool;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: bool;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v900: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: bool;
	let mut v911: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v990: R<1>;
	let mut v991: R<1>;
	let mut v994: R<1>;
	let mut v995: R<1>;
	let mut v998: R<1>;
	let mut v999: R<1>;
	let mut v1001: R<1>;
	let mut v1004: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1009: bool;
	let mut v917: u32;
	let mut v918: u32;
	let mut v919: u32;
	let mut v920: bool;
	let mut v921: R<1>;
	let mut v924: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: bool;
	let mut v1013: R<1>;
	let mut v1014: u32;
	let mut v1015: u32;
	let mut v1016: bool;
	let mut v1017: R<1>;
	let mut v1020: R<1>;
	let mut v1037: R<1>;
	let mut v1039: R<2>;
	let mut v1040: R<1>;
	let mut v925: R<1>;
	let mut v928: R<1>;
	let mut v930: R<1>;
	let mut v936: R<1>;
	let mut v1021: R<1>;
	let mut v1022: R<1>;
	let mut v1024: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1031: bool;
	let mut v937: bool;
	let mut v1034: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: bool;
	let mut v945: R<1>;
	let mut v947: R<1>;
	let mut v953: R<1>;
	let mut v954: bool;
	let mut v957: R<1>;
	let mut v959: R<1>;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 1]);
	v71 = false;
	v89 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v91 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3 as u64)) as *const u32).read_unaligned();
	v93 = (cx.fp as u64 + 7936);
	v94 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v96 = (cx.fp as u64 + 62464);
	{ let f = [(v96 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v99 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v103 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v99);
			v107 = a1.wrapping_add((((v99.wrapping_mul(v89) as u64)).wrapping_mul(4u64)));
			v110 = a2.wrapping_add(((v99.wrapping_mul(v91) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = a4.wrapping_add(v116);
			v118 = a5.wrapping_add(v116);
			v121 = add_r(splat(a27.wrapping_sub(v103).wrapping_mul(8u32) as u32), a28);
			v126 = (((v117.wrapping_add((((0u32.wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v127 = cge_r(v121, splat(v126 as u32));
			v128 = v127;
			v129 = bic_r(v28, v128);
			v130 = any(&v129);
			if v130 {
				'b8: {
					v133 = (((v118.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v134 = (v133 != 0u32);
					if v134 {
						v149 = splat(if v134 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v145 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v147 = bsl_r(v129, splat(if ((v145 != 0u32)) { u32::MAX } else { 0 }), splat(if v134 { u32::MAX } else { 0 }));
						v149 = v147;
						break 'b8;
					}
				}
				v150 = bsl_r(v129, v149, v127);
				v137 = v150;
				break 'b7;
			} else {
				v137 = v127;
				break 'b7;
			}
		}
		v138 = v137;
		v139 = and_r(v28, v138);
		v140 = bic_r(v28, v139);
		v141 = any(&v140);
		if v141 {
			'b13: {
				v152 = fla(cx.fp as u64 + 19968, 208);
				v153 = fla(cx.fp as u64 + 26624, 208);
				v155 = splat(if ((v110 == v110)) { u32::MAX } else { 0 });
				v156 = bic_r(v140, v155);
				v157 = any(&v156);
				if v157 {
					iba16eebb84aad2bc(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, splat64(v93 as u64), splat64(v110 as u64));
					v161 = fla(cx.fp as u64 + 59904, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 59904), iota(0), 208), &v140, 208);
					break 'b13;
				} else {
					ia31befaf92bbd0f3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, v93, v110);
					v165 = (cx.fp as u64 + 59904);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v165 as u64); 8], &v140, 208);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v140, 208);
			v170 = (((v107.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, v93, v170);
			v172 = i0fb6c9939094f9d5(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, splat64(v93 as u64), splat64(v110 as u64));
			v174 = (((v171.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
			v176 = (((v171.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
			v178 = (((v171.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v179 = v171.wrapping_add(504u64);
			v180 = (((v179 as u64)) as *const u32).read_unaligned();
			(v182, v183, v184) = (v140, splat(0u32 as u32), splat(v58 as u32));
			'l14: loop {
				'b19: {
					v185 = any(&v182);
					if v185 {
						v188 = clt_r(v183, v172);
						v189 = and_r(v182, v188);
						v190 = any(&v189);
						if v190 {
							'b26: {
								v194 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v183));
								v197 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v189, v194), 1);
								v198 = add_r(v194, splat(4u32 as u32));
								v201 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v189, v198), 1);
								v202 = add_r(v194, splat(12u32 as u32));
								v205 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v189, v202), 1);
								v206 = ceq_r(v205, splat(0u32 as u32));
								v209 = and_r(v206, cgt_r(v201, splat(0u32 as u32)));
								v210 = and_r(v189, v209);
								v211 = any(&v210);
								if v211 {
									'b30: {
										v215 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v197));
										v218 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v210, v215), 1);
										v219 = add_r(v218, splat(20u32 as u32));
										v222 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v210, v219), 1);
										v223 = cne_r(v222, splat(0u32 as u32));
										v224 = v223;
										v225 = and_r(v210, v224);
										v226 = any(&v225);
										if v226 {
											v242 = (words1(v218)[first(&v225)] as u32);
											v243 = i2a0c3f557608b1c6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v225, v171, v242);
											v244 = bsl_r(v225, splat(if v243 { u32::MAX } else { 0 }), v223);
											v247 = v244;
											break 'b30;
										} else {
											v247 = v223;
											break 'b30;
										}
									}
									v248 = bsl_r(v210, v247, splat(if false { u32::MAX } else { 0 }));
									v229 = v248;
									break 'b26;
								} else {
									v229 = splat(if false { u32::MAX } else { 0 });
									break 'b26;
								}
							}
							v230 = add_r(v194, splat(8u32 as u32));
							v232 = add64(splat64(v171 as u64), cat_w(v230, R([vdupq_n_u32(0); 1])));
							v233 = v229;
							v234 = and_r(v189, v233);
							v235 = bic_r(v189, v233);
							v237 = bsl_r(v235, splat(0u32 as u32), bsl_r(v234, splat(1u32 as u32), v184));
							{ let i = words1(v230); stj_u32(v189, v237, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v239 = bic_r(v189, v139);
							v240 = any(&v239);
							if v240 {
								v251 = bsl_r(v239, add_r(v183, splat(1u32 as u32)), v183);
								(v182, v183, v184) = (v239, v251, v237);
								continue 'l14;
							} else {
								(v254, v255, v256) = (v140, splat(0u32 as u32), splat(v58 as u32));
								break 'b19;
							}
						} else {
							(v254, v255, v256) = (v140, splat(0u32 as u32), splat(v58 as u32));
							break 'b19;
						}
					} else {
						(v254, v255, v256) = (v140, splat(0u32 as u32), splat(v58 as u32));
						break 'b19;
					}
				}
				'l19: loop {
					'b29: {
						v257 = any(&v254);
						if v257 {
							v260 = clt_r(v255, v172);
							v261 = and_r(v254, v260);
							v262 = any(&v261);
							if v262 {
								'b37: {
									v266 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v255));
									v267 = add_r(v266, splat(8u32 as u32));
									v269 = add64(splat64(v171 as u64), cat_w(v267, R([vdupq_n_u32(0); 1])));
									v270 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v261, v267), 1);
									v272 = cne_r(and_r(v270, splat(1u32 as u32)), splat(0u32 as u32));
									v273 = v272;
									v274 = and_r(v261, v273);
									v275 = any(&v274);
									if v275 {
										v280 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v274, v266), 1);
										v282 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v280));
										v285 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v274, v282), 1);
										v286 = add_r(v285, splat(8u32 as u32));
										v289 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v274, v286), 1);
										v290 = bsl_r(v274, v289, v256);
										v291 = (words1(v172)[first(&v274)] as u32);
										v292 = (words1(v290)[first(&v274)] as u32);
										v293 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v274, v171, v291, v178, v292, v292);
										v294 = bsl_r(v274, splat(if v293 { u32::MAX } else { 0 }), v272);
										(v297, v298) = (v294, v290);
										break 'b37;
									} else {
										(v297, v298) = (v272, v256);
										break 'b37;
									}
								}
								'b47: {
									v299 = v297;
									v300 = and_r(v261, v299);
									v301 = any(&v300);
									if v301 {
										v303 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v300, v267), 1);
										{ let i = words1(v267); stj_u32(v300, orr_r(v303, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b47;
									} else {
										break 'b47;
									}
								}
								v308 = bic_r(v261, v139);
								v309 = any(&v308);
								if v309 {
									v312 = bsl_r(v308, add_r(v255, splat(1u32 as u32)), v255);
									(v254, v255, v256) = (v308, v312, v298);
									continue 'l19;
								} else {
									(v315, v316, v317) = (v140, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b29;
								}
							} else {
								(v315, v316, v317) = (v140, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b29;
							}
						} else {
							(v315, v316, v317) = (v140, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
							break 'b29;
						}
					}
					'l29: loop {
						'b40: {
							v318 = any(&v315);
							if v318 {
								v321 = clt_r(v316, v172);
								v322 = and_r(v315, v321);
								v323 = any(&v322);
								if v323 {
									'b48: {
										v327 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v316));
										v328 = add_r(v327, splat(12u32 as u32));
										v331 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v322, v328), 1);
										v332 = ceq_r(v331, splat(0u32 as u32));
										v333 = v332;
										v334 = and_r(v322, v333);
										v335 = add_r(v327, splat(4u32 as u32));
										v338 = ld_u32(base_on(&v334, 0u64.wrapping_add((v171 as u64))), ix_on(v334, v335), 1);
										v341 = bsl_r(v322, and_r(v332, cgt_r(v338, splat(0u32 as u32))), v317);
										v342 = v341;
										v343 = and_r(v322, v342);
										v344 = any(&v343);
										if v344 {
											v347 = (words1(v172)[first(&v343)] as u32);
											v348 = (words1(v316)[first(&v343)] as u32);
											v349 = i36bb80b3bc7cc456(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v343, v171, v347, v178, v348);
											v350 = bsl_r(v343, splat(if v349 { u32::MAX } else { 0 }), v341);
											v353 = v350;
											break 'b48;
										} else {
											v353 = v341;
											break 'b48;
										}
									}
									'b60: {
										v354 = v353;
										v355 = and_r(v322, v354);
										v356 = any(&v355);
										if v356 {
											v358 = add_r(v327, splat(8u32 as u32));
											v360 = add64(splat64(v171 as u64), cat_w(v358, R([vdupq_n_u32(0); 1])));
											v361 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v355, v358), 1);
											{ let i = words1(v358); stj_u32(v355, orr_r(v361, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b60;
										} else {
											break 'b60;
										}
									}
									v366 = bic_r(v322, v139);
									v367 = any(&v366);
									if v367 {
										v370 = bsl_r(v366, add_r(v316, splat(1u32 as u32)), v316);
										(v315, v316, v317) = (v366, v370, v341);
										continue 'l29;
									} else {
										(v373, v374) = (v140, splat(0u32 as u32));
										break 'b40;
									}
								} else {
									(v373, v374) = (v140, splat(0u32 as u32));
									break 'b40;
								}
							} else {
								(v373, v374) = (v140, splat(0u32 as u32));
								break 'b40;
							}
						}
						'l40: loop {
							'b51: {
								v375 = any(&v373);
								if v375 {
									v378 = clt_r(v374, v172);
									v379 = and_r(v373, v378);
									v380 = any(&v379);
									if v380 {
										'b61: {
											v384 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v374));
											v385 = add_r(v384, splat(8u32 as u32));
											v388 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v379, v385), 1);
											v391 = cne_r(and_r(v388, splat(8u32 as u32)), splat(0u32 as u32));
											v392 = and_r(v379, v391);
											v393 = any(&v392);
											if v393 {
												v396 = add_r(v384, splat(12u32 as u32));
												{ let i = words1(v396); stj_u32(v392, splat(9u32 as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b61;
											} else {
												break 'b61;
											}
										}
										v402 = bic_r(v379, v139);
										v403 = any(&v402);
										if v403 {
											v406 = bsl_r(v402, add_r(v374, splat(1u32 as u32)), v374);
											(v373, v374) = (v402, v406);
											continue 'l40;
										} else {
											(v409, v410, v411, v412, v413, v414, v415, v416, v417) = (v140, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b51;
										}
									} else {
										(v409, v410, v411, v412, v413, v414, v415, v416, v417) = (v140, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b51;
									}
								} else {
									(v409, v410, v411, v412, v413, v414, v415, v416, v417) = (v140, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
									break 'b51;
								}
							}
							'l51: loop {
								'b64: {
									v418 = any(&v409);
									if v418 {
										v427 = clt_r(v410, v172);
										v428 = and_r(v409, v427);
										v429 = any(&v428);
										if v429 {
											'b74: {
												v433 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v410));
												v436 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v428, v433), 1);
												v437 = add_r(v433, splat(4u32 as u32));
												v440 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v428, v437), 1);
												v441 = add_r(v433, splat(12u32 as u32));
												v444 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v428, v441), 1);
												v446 = cne_r(v444, splat(0u32 as u32));
												v447 = and_r(v428, v446);
												v448 = bic_r(v428, v447);
												v449 = bic_r(v448, v139);
												v450 = any(&v449);
												if v450 {
													v453 = (words1(v172)[first(&v449)] as u32);
													v454 = (words1(v410)[first(&v449)] as u32);
													v455 = ibe48561a3e8105a2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v449, v171, v453, v178, v454);
													(v468, v469, v470, v471, v472, v473, v474, v475, v476) = (v449, splat(0u32 as u32), v411, v412, v413, v414, v415, v416, v417);
													'l73: loop {
														v477 = any(&v468);
														if v477 {
															v480 = clt_r(v469, v440);
															v481 = and_r(v468, v480);
															v482 = any(&v481);
															if v482 {
																'b93: {
																	v487 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), add_r(v436, v469)));
																	v490 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v481, v487), 1);
																	v491 = add_r(v490, splat(20u32 as u32));
																	v494 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v481, v491), 1);
																	v496 = ceq_r(v494, splat(0u32 as u32));
																	v497 = and_r(v481, v496);
																	v498 = bsl_r(v497, splat(0u32 as u32), v470);
																	v499 = bic_r(v481, v497);
																	v501 = ceq_r(v494, splat(2u32 as u32));
																	v502 = and_r(v499, v501);
																	v503 = bsl_r(v502, splat(3u32 as u32), v498);
																	v504 = orr_r(v497, v502);
																	v505 = bic_r(v499, v504);
																	v506 = add_r(v490, splat(16u32 as u32));
																	v509 = ld_u32(base_on(&v505, 0u64.wrapping_add((v171 as u64))), ix_on(v505, v506), 1);
																	v511 = ceq_r(v509, splat(4294967295u32 as u32));
																	v512 = and_r(v505, v511);
																	v513 = bic_r(v505, v511);
																	v515 = bsl_r(v513, splat(2u32 as u32), bsl_r(v512, splat(1u32 as u32), v471));
																	v516 = bsl_r(v505, v515, v503);
																	if v455 {
																		v520 = bsl_r(v481, ceq_r(v516, splat(3u32 as u32)), splat(if v455 { u32::MAX } else { 0 }));
																		v523 = v520;
																		break 'b93;
																	} else {
																		v523 = splat(if v455 { u32::MAX } else { 0 });
																		break 'b93;
																	}
																}
																'b104: {
																	v524 = v523;
																	v525 = and_r(v481, v524);
																	v526 = bic_r(v481, v525);
																	v527 = bic_r(v526, v139);
																	v528 = any(&v527);
																	if v528 {
																		'b111: {
																			v531 = ceq_r(v516, splat(0u32 as u32));
																			v532 = and_r(v527, v531);
																			v533 = bic_r(v527, v531);
																			v535 = bsl_r(v532, add_r(v472, splat(1u32 as u32)), v472);
																			v537 = ceq_r(v516, splat(1u32 as u32));
																			v538 = and_r(v533, v537);
																			v539 = bic_r(v533, v537);
																			v541 = bsl_r(v538, add_r(v473, splat(1u32 as u32)), v473);
																			v542 = ceq_r(v516, splat(2u32 as u32));
																			v543 = v542;
																			v544 = and_r(v539, v543);
																			v545 = bic_r(v539, v543);
																			v547 = bsl_r(v544, add_r(v474, splat(1u32 as u32)), v474);
																			v549 = bsl_r(v545, add_r(v475, splat(1u32 as u32)), v475);
																			v550 = and_r(v527, v543);
																			v551 = any(&v550);
																			if v551 {
																				'b118: {
																					v563 = add_r(add_r(v490, splat(48u32 as u32)), splat(4u32 as u32));
																					v566 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v550, v563), 1);
																					v567 = add_r(v490, splat(8u32 as u32));
																					v570 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v550, v567), 1);
																					v571 = ceq_r(v566, v570);
																					v572 = v571;
																					v573 = bic_r(v550, v572);
																					v574 = any(&v573);
																					if v574 {
																						v583 = (words1(v172)[first(&v573)] as u32);
																						v584 = (words1(v566)[first(&v573)] as u32);
																						v585 = (words1(v570)[first(&v573)] as u32);
																						v586 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v573, v171, v583, v178, v584, v585);
																						v587 = bsl_r(v573, splat(if v586 { u32::MAX } else { 0 }), v571);
																						v590 = v587;
																						break 'b118;
																					} else {
																						v590 = v571;
																						break 'b118;
																					}
																				}
																				v591 = bsl_r(v550, v590, v542);
																				v577 = v591;
																				break 'b111;
																			} else {
																				v577 = v542;
																				break 'b111;
																			}
																		}
																		v578 = v577;
																		v579 = and_r(v527, v578);
																		v581 = bsl_r(v579, add_r(v476, splat(1u32 as u32)), v476);
																		(v554, v555, v556, v557, v558) = (v535, v541, v547, v549, v581);
																		break 'b104;
																	} else {
																		(v554, v555, v556, v557, v558) = (v472, v473, v474, v475, v476);
																		break 'b104;
																	}
																}
																v559 = bic_r(v481, v139);
																v560 = any(&v559);
																if v560 {
																	v594 = bsl_r(v559, add_r(v469, splat(1u32 as u32)), v469);
																	(v468, v469, v470, v471, v472, v473, v474, v475, v476) = (v559, v594, v516, v515, v554, v555, v556, v557, v558);
																	continue 'l73;
																} else {
																	(v458, v459, v460, v461, v462, v463, v464) = (v516, v515, v554, v555, v556, v557, v558);
																	break 'b74;
																}
															} else {
																(v458, v459, v460, v461, v462, v463, v464) = (v470, v471, v472, v473, v474, v475, v476);
																break 'b74;
															}
														} else {
															(v458, v459, v460, v461, v462, v463, v464) = (v470, v471, v472, v473, v474, v475, v476);
															break 'b74;
														}
													}
												} else {
													(v458, v459, v460, v461, v462, v463, v464) = (v411, v412, v413, v414, v415, v416, v417);
													break 'b74;
												}
											}
											v465 = bic_r(v428, v139);
											v466 = any(&v465);
											if v466 {
												v598 = bsl_r(v465, add_r(v410, splat(1u32 as u32)), v410);
												(v409, v410, v411, v412, v413, v414, v415, v416, v417) = (v465, v598, v458, v459, v460, v461, v462, v463, v464);
												continue 'l51;
											} else {
												(v420, v421, v422, v423, v424) = (v460, v461, v462, v464, v463);
												break 'b64;
											}
										} else {
											(v420, v421, v422, v423, v424) = (v413, v414, v415, v417, v416);
											break 'b64;
										}
									} else {
										(v420, v421, v422, v423, v424) = (v413, v414, v415, v417, v416);
										break 'b64;
									}
								}
								if v141 {
									v602 = add_r(splat(v180 as u32), mul_r(splat(4u32 as u32), v420));
									v604 = add_r(v602, mul_r(splat(4u32 as u32), v421));
									v606 = add_r(v604, mul_r(splat(4u32 as u32), v422));
									(v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624) = (v140, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v423, splat(0u32 as u32), splat(0u32 as u32));
									'l75: loop {
										'b86: {
											v625 = any(&v609);
											if v625 {
												v636 = clt_r(v610, v172);
												v637 = and_r(v609, v636);
												v638 = any(&v637);
												if v638 {
													'b94: {
														v642 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v610));
														v645 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v637, v642), 1);
														v646 = add_r(v642, splat(4u32 as u32));
														v649 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v637, v646), 1);
														v650 = add_r(v642, splat(12u32 as u32));
														v653 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v637, v650), 1);
														v655 = cne_r(v653, splat(0u32 as u32));
														v656 = and_r(v637, v655);
														v657 = any(&v656);
														if v657 {
															v661 = bsl_r(v656, add_r(v611, splat(1u32 as u32)), v611);
															v662 = fla(cx.fp as u64 + 20144, 208);
															v663 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
															v664 = i8a99f7fd4d01d865(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v656, v93, v663, v610, 0u32);
															v665 = lo::<1, 2>(v664);
															v666 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
															v667 = i8a99f7fd4d01d865(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v656, v93, v666, v610, 1u32);
															v668 = lo::<1, 2>(v667);
															v669 = ceq_r(v612, splat(0u32 as u32));
															v671 = orr_r(v669, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v665.0[r]), vreinterpretq_s32_u32(v613.0[r])))));
															v672 = ceq_r(v665, v613);
															v676 = orr_r(v671, and_r(v672, clt_r(v668, v614)));
															v677 = and_r(v656, v676);
															v678 = bsl_r(v677, v665, v613);
															v679 = bsl_r(v677, v668, v614);
															v680 = bsl_r(v677, v653, v612);
															(v683, v684, v685, v686, v687) = (v656, v661, v680, v678, v679);
															break 'b94;
														} else {
															(v683, v684, v685, v686, v687) = (v60, v611, v612, v613, v614);
															break 'b94;
														}
													}
													'b106: {
														v688 = bic_r(v637, v683);
														v689 = bic_r(v688, v139);
														v690 = any(&v689);
														if v690 {
															v692 = (words1(v172)[first(&v689)] as u32);
															v693 = (words1(v610)[first(&v689)] as u32);
															v694 = ibe48561a3e8105a2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v689, v171, v692, v178, v693);
															(v710, v711, v712, v713, v714, v715, v716, v717, v718, v719, v720, v721) = (v689, splat(0u32 as u32), v615, v616, v617, v618, v619, v620, v621, v622, v623, v624);
															'l105: loop {
																v722 = any(&v710);
																if v722 {
																	v725 = clt_r(v711, v649);
																	v726 = and_r(v710, v725);
																	v727 = any(&v726);
																	if v727 {
																		'b123: {
																			v730 = add_r(v645, v711);
																			v732 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v730));
																			v735 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v726, v732), 1);
																			v736 = add_r(v735, splat(24u32 as u32));
																			v739 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v726, v736), 1);
																			v740 = add_r(v735, splat(48u32 as u32));
																			v741 = add_r(v735, splat(20u32 as u32));
																			v744 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v726, v741), 1);
																			v746 = ceq_r(v744, splat(0u32 as u32));
																			v747 = and_r(v726, v746);
																			v748 = bsl_r(v747, splat(0u32 as u32), v712);
																			v749 = bic_r(v726, v747);
																			v751 = ceq_r(v744, splat(2u32 as u32));
																			v752 = and_r(v749, v751);
																			v753 = bsl_r(v752, splat(3u32 as u32), v748);
																			v754 = orr_r(v747, v752);
																			v755 = bic_r(v749, v754);
																			v756 = add_r(v735, splat(16u32 as u32));
																			v759 = ld_u32(base_on(&v755, 0u64.wrapping_add((v171 as u64))), ix_on(v755, v756), 1);
																			v761 = ceq_r(v759, splat(4294967295u32 as u32));
																			v762 = and_r(v755, v761);
																			v763 = bic_r(v755, v761);
																			v765 = bsl_r(v763, splat(2u32 as u32), bsl_r(v762, splat(1u32 as u32), v713));
																			v766 = bsl_r(v755, v765, v753);
																			if v694 {
																				v770 = bsl_r(v726, ceq_r(v766, splat(3u32 as u32)), splat(if v694 { u32::MAX } else { 0 }));
																				v773 = v770;
																				break 'b123;
																			} else {
																				v773 = splat(if v694 { u32::MAX } else { 0 });
																				break 'b123;
																			}
																		}
																		'b127: {
																			v774 = v773;
																			v775 = and_r(v726, v774);
																			v776 = bic_r(v726, v775);
																			v777 = bic_r(v776, v139);
																			v778 = any(&v777);
																			if v778 {
																				v780 = add_r(v735, splat(8u32 as u32));
																				v782 = add64(splat64(v171 as u64), cat_w(v780, R([vdupq_n_u32(0); 1])));
																				v783 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v777, v780), 1);
																				(v797, v798, v799) = (v777, splat(0u32 as u32), splat(4294967295u32 as u32));
																				'l126: loop {
																					'b134: {
																						v800 = any(&v797);
																						if v800 {
																							v828 = clt_r(v798, splat(8u32 as u32));
																							v831 = and_r(v828, ceq_r(v799, splat(4294967295u32 as u32)));
																							v832 = and_r(v797, v831);
																							v833 = any(&v832);
																							if v833 {
																								v836 = cne_r(v783, splat(0u32 as u32));
																								v837 = v836;
																								v838 = and_r(v832, v837);
																								v841 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v798)));
																								v844 = ld_u32(base_on(&v838, 0u64.wrapping_add((v171 as u64))), ix_on(v838, v841), 1);
																								v847 = and_r(v836, ceq_r(v844, v783));
																								v848 = and_r(v832, v847);
																								v849 = bsl_r(v848, v798, v799);
																								v850 = bic_r(v832, v139);
																								v851 = any(&v850);
																								if v851 {
																									v855 = bsl_r(v850, add_r(v798, splat(1u32 as u32)), v798);
																									(v797, v798, v799) = (v850, v855, v849);
																									continue 'l126;
																								} else {
																									v802 = v849;
																									break 'b134;
																								}
																							} else {
																								v802 = v799;
																								break 'b134;
																							}
																						} else {
																							v802 = v799;
																							break 'b134;
																						}
																					}
																					'b139: {
																						v803 = add_r(v735, splat(44u32 as u32));
																						{ let i = words1(v803); stj_u32(v777, v802, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v807 = ceq_r(v802, splat(4294967295u32 as u32));
																						v808 = ceq_r(v766, splat(0u32 as u32));
																						v810 = and_r(v807, v808);
																						v811 = and_r(v777, v810);
																						v813 = bsl_r(v811, add_r(v714, splat(1u32 as u32)), v714);
																						v814 = add_r(v735, splat(28u32 as u32));
																						v816 = add64(splat64(v171 as u64), cat_w(v814, R([vdupq_n_u32(0); 1])));
																						v817 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v777, v814), 1);
																						v819 = cgt_r(v817, v715);
																						v820 = and_r(v777, v819);
																						v821 = ld_u32(base_on(&v820, 0u64.wrapping_add((v171 as u64))), ix_on(v820, v814), 1);
																						v822 = bsl_r(v820, v821, v715);
																						v823 = v808;
																						v824 = and_r(v777, v823);
																						v825 = bic_r(v777, v823);
																						v826 = any(&v824);
																						if v826 {
																							v859 = bsl_r(v824, add_r(v716, splat(1u32 as u32)), v716);
																							v861 = add_r(splat(v180 as u32), mul_r(splat(4u32 as u32), v716));
																							{ let i = words1(v861); stj_u32(v824, v730, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v867 = v859;
																							break 'b139;
																						} else {
																							v867 = v716;
																							break 'b139;
																						}
																					}
																					'b144: {
																						v868 = any(&v825);
																						if v868 {
																							'b145: {
																								v871 = ceq_r(v766, splat(1u32 as u32));
																								v872 = and_r(v825, v871);
																								v873 = bic_r(v825, v871);
																								v874 = any(&v872);
																								if v874 {
																									v883 = bsl_r(v872, add_r(v717, splat(1u32 as u32)), v717);
																									v885 = add_r(v602, mul_r(splat(4u32 as u32), v717));
																									{ let i = words1(v885); stj_u32(v872, v730, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									v891 = v883;
																									break 'b145;
																								} else {
																									v891 = v717;
																									break 'b145;
																								}
																							}
																							v892 = any(&v873);
																							if v892 {
																								'b158: {
																									v894 = ceq_r(v766, splat(2u32 as u32));
																									v895 = v894;
																									v896 = and_r(v873, v895);
																									v897 = any(&v896);
																									if v897 {
																										'b163: {
																											v900 = add_r(v740, splat(4u32 as u32));
																											v903 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v896, v900), 1);
																											v904 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v896, v780), 1);
																											v905 = ceq_r(v903, v904);
																											v906 = v905;
																											v907 = bic_r(v896, v906);
																											v908 = any(&v907);
																											if v908 {
																												v917 = (words1(v172)[first(&v907)] as u32);
																												v918 = (words1(v903)[first(&v907)] as u32);
																												v919 = (words1(v904)[first(&v907)] as u32);
																												v920 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v907, v171, v917, v178, v918, v919);
																												v921 = bsl_r(v907, splat(if v920 { u32::MAX } else { 0 }), v905);
																												v924 = v921;
																												break 'b163;
																											} else {
																												v924 = v905;
																												break 'b163;
																											}
																										}
																										v925 = bsl_r(v896, v924, v894);
																										v911 = v925;
																										break 'b158;
																									} else {
																										v911 = v894;
																										break 'b158;
																									}
																								}
																								'b167: {
																									v912 = v911;
																									v913 = and_r(v873, v912);
																									v914 = bic_r(v873, v912);
																									v915 = any(&v913);
																									if v915 {
																										v928 = bsl_r(v913, add_r(v718, splat(1u32 as u32)), v718);
																										v930 = add_r(v604, mul_r(splat(4u32 as u32), v718));
																										{ let i = words1(v930); stj_u32(v913, v730, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v936 = v928;
																										break 'b167;
																									} else {
																										v936 = v718;
																										break 'b167;
																									}
																								}
																								v937 = any(&v914);
																								if v937 {
																									'b174: {
																										v939 = and_r(v914, v895);
																										v940 = bic_r(v914, v895);
																										v941 = any(&v939);
																										if v941 {
																											v945 = bsl_r(v939, add_r(v719, splat(1u32 as u32)), v719);
																											v947 = add_r(v604, mul_r(splat(4u32 as u32), v719));
																											{ let i = words1(v947); stj_u32(v939, v730, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v953 = v945;
																											break 'b174;
																										} else {
																											v953 = v719;
																											break 'b174;
																										}
																									}
																									v954 = any(&v940);
																									if v954 {
																										v957 = bsl_r(v940, add_r(v720, splat(1u32 as u32)), v720);
																										v959 = add_r(v606, mul_r(splat(4u32 as u32), v720));
																										{ let i = words1(v959); stj_u32(v940, v730, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v877, v878, v879, v880) = (v891, v936, v953, v957);
																										break 'b144;
																									} else {
																										(v877, v878, v879, v880) = (v891, v936, v953, v720);
																										break 'b144;
																									}
																								} else {
																									(v877, v878, v879, v880) = (v891, v936, v719, v720);
																									break 'b144;
																								}
																							} else {
																								(v877, v878, v879, v880) = (v891, v718, v719, v720);
																								break 'b144;
																							}
																						} else {
																							(v877, v878, v879, v880) = (v717, v718, v719, v720);
																							break 'b144;
																						}
																					}
																					(v965, v966, v967, v968) = (v777, splat(0u32 as u32), v740, v721);
																					'l146: loop {
																						'b155: {
																							v969 = any(&v965);
																							if v969 {
																								v975 = clt_r(v966, v739);
																								v976 = and_r(v965, v975);
																								v977 = any(&v976);
																								if v977 {
																									'b166: {
																										v982 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v976, v967), 1);
																										v983 = add_r(v967, splat(4u32 as u32));
																										v986 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v976, v983), 1);
																										v987 = add_r(v967, splat(8u32 as u32));
																										v990 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v976, v987), 1);
																										v991 = add_r(v967, splat(12u32 as u32));
																										v994 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v976, v991), 1);
																										v995 = add_r(v967, splat(28u32 as u32));
																										v998 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v976, v995), 1);
																										v999 = cne_r(v982, splat(5u32 as u32));
																										v1001 = and_r(v999, cne_r(v982, splat(7u32 as u32)));
																										v1004 = and_r(v1001, ceq_r(and_r(v994, splat(255u32 as u32)), splat(255u32 as u32)));
																										v1006 = and_r(v1004, cne_r(v998, splat(0u32 as u32)));
																										v1007 = v1006;
																										v1008 = and_r(v976, v1007);
																										v1009 = any(&v1008);
																										if v1009 {
																											v1013 = orr_r(v990, R(core::array::from_fn(|r| vshlq_u32(v998.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																											v1014 = (words1(v986)[first(&v1008)] as u32);
																											v1015 = (words1(v1013)[first(&v1008)] as u32);
																											v1016 = i002a1e15ec7d22af(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1008, v171, v174, v176, v1014, v1015);
																											v1017 = bsl_r(v1008, splat(if v1016 { u32::MAX } else { 0 }), v1006);
																											v1020 = v1017;
																											break 'b166;
																										} else {
																											v1020 = v1006;
																											break 'b166;
																										}
																									}
																									v1021 = v1020;
																									v1022 = and_r(v976, v1021);
																									v1024 = bsl_r(v1022, add_r(v968, splat(1u32 as u32)), v968);
																									v1029 = bsl_r(v976, add_r(v967, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v990)))), v967);
																									v1030 = bic_r(v976, v139);
																									v1031 = any(&v1030);
																									if v1031 {
																										v1034 = bsl_r(v1030, add_r(v966, splat(1u32 as u32)), v966);
																										(v965, v966, v967, v968) = (v1030, v1034, v1029, v1024);
																										continue 'l146;
																									} else {
																										(v971, v972) = (v1029, v1024);
																										break 'b155;
																									}
																								} else {
																									(v971, v972) = (v967, v968);
																									break 'b155;
																								}
																							} else {
																								(v971, v972) = (v967, v968);
																								break 'b155;
																							}
																						}
																						if v694 {
																							v1037 = add_r(v971, splat(12u32 as u32));
																							v1039 = add64(splat64(v171 as u64), cat_w(v1037, R([vdupq_n_u32(0); 1])));
																							v1040 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v777, v1037), 1);
																							{ let i = words1(v1037); stj_u32(v777, orr_r(v1040, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v786, v787, v788, v789, v790, v791, v792, v793) = (v813, v822, v867, v877, v878, v879, v880, v972);
																							break 'b127;
																						} else {
																							(v786, v787, v788, v789, v790, v791, v792, v793) = (v813, v822, v867, v877, v878, v879, v880, v972);
																							break 'b127;
																						}
																					}
																				}
																			} else {
																				(v786, v787, v788, v789, v790, v791, v792, v793) = (v714, v715, v716, v717, v718, v719, v720, v721);
																				break 'b127;
																			}
																		}
																		v794 = bic_r(v726, v139);
																		v795 = any(&v794);
																		if v795 {
																			v1046 = bsl_r(v794, add_r(v711, splat(1u32 as u32)), v711);
																			(v710, v711, v712, v713, v714, v715, v716, v717, v718, v719, v720, v721) = (v794, v1046, v766, v765, v786, v787, v788, v789, v790, v791, v792, v793);
																			continue 'l105;
																		} else {
																			(v697, v698, v699, v700, v701, v702, v703, v704, v705, v706) = (v766, v765, v786, v787, v788, v789, v790, v791, v792, v793);
																			break 'b106;
																		}
																	} else {
																		(v697, v698, v699, v700, v701, v702, v703, v704, v705, v706) = (v712, v713, v714, v715, v716, v717, v718, v719, v720, v721);
																		break 'b106;
																	}
																} else {
																	(v697, v698, v699, v700, v701, v702, v703, v704, v705, v706) = (v712, v713, v714, v715, v716, v717, v718, v719, v720, v721);
																	break 'b106;
																}
															}
														} else {
															(v697, v698, v699, v700, v701, v702, v703, v704, v705, v706) = (v615, v616, v617, v618, v619, v620, v621, v622, v623, v624);
															break 'b106;
														}
													}
													v707 = bic_r(v637, v139);
													v708 = any(&v707);
													if v708 {
														v1050 = bsl_r(v707, add_r(v610, splat(1u32 as u32)), v610);
														(v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624) = (v707, v1050, v684, v685, v686, v687, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706);
														continue 'l75;
													} else {
														(v627, v628, v629, v630, v631, v632, v633) = (v706, v684, v700, v699, v685, v686, v687);
														break 'b86;
													}
												} else {
													(v627, v628, v629, v630, v631, v632, v633) = (v624, v611, v618, v617, v612, v613, v614);
													break 'b86;
												}
											} else {
												(v627, v628, v629, v630, v631, v632, v633) = (v624, v611, v618, v617, v612, v613, v614);
												break 'b86;
											}
										}
										if v141 {
											'b101: {
												(((v171.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words1(v627)[last(&v140)] as u32));
												(((v171.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v628)[last(&v140)] as u32));
												(((v171.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v629)[last(&v140)] as u32));
												(((v171.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v420)[last(&v140)] as u32));
												(((v179 as u64)) as *mut u32).write_unaligned(v180);
												(((v171.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v421)[last(&v140)] as u32));
												(((v171.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v602)[last(&v140)] as u32));
												(((v171.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v422)[last(&v140)] as u32));
												(((v171.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v604)[last(&v140)] as u32));
												(((v171.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v424)[last(&v140)] as u32));
												(((v171.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v606)[last(&v140)] as u32));
												(((v171.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v630)[last(&v140)] as u32));
												(((v171.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v423)[last(&v140)] as u32));
												v1079 = cne_r(v631, splat(0u32 as u32));
												v1080 = and_r(v140, v1079);
												v1081 = any(&v1080);
												if v1081 {
													(((v171.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v631)[last(&v1080)] as u32));
													(((v171.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v632)[last(&v1080)] as i32));
													(((v171.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v633)[last(&v1080)] as u32));
													break 'b101;
												} else {
													break 'b101;
												}
											}
											v1092 = v118.wrapping_add(408u64);
											v1094 = (((v171.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
											(((v1092 as u64)) as *mut u32).write_unaligned(v1094.wrapping_sub(320u32));
											v1098 = cne_r(v628, splat(0u32 as u32));
											v1099 = and_r(v140, v1098);
											v1100 = any(&v1099);
											if v1100 {
												v1102 = v118.wrapping_add(360u64);
												(((v1102 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v631))[last(&v1099)] as u32));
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
							}
						}
					}
				}
			}
		} else {
			return ;
		}
	}
}

/// `delta_wide_grid`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50b85ae37046307f(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v49: u32;
	let mut v39: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v64: u32;
	'b4: {
		v5 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v18 = (137u32 & ((!15u32)));
		v19 = v18.wrapping_add(192u32);
		v23 = a0.wrapping_add((((v15.wrapping_mul(v19) as u64)).wrapping_mul(4u64)));
		v27 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64)));
		if ((0u32 < v15)) {
			(v30, v31) = (0u32, 0u32);
			'l3: loop {
				(((v27.wrapping_add((((3u32.wrapping_add(v30) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v31);
				v39 = v30.wrapping_mul(v19).wrapping_add(v18).wrapping_add(64u32);
				v45 = (((a0.wrapping_add((((v39.wrapping_add(3u32.wrapping_mul(v16)) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v46 = v31.wrapping_add(v45);
				v47 = any(&v5);
				if v47 {
					v64 = v30.wrapping_add(1u32);
					if v47 {
						if ((v64 < v15)) {
							(v30, v31) = (v64, v46);
							continue 'l3;
						} else {
							v49 = v46;
							break 'b4;
						}
					} else {
						v49 = v46;
						break 'b4;
					}
				} else {
					v49 = v46;
					break 'b4;
				}
			}
		} else {
			v49 = 0u32;
			break 'b4;
		}
	}
	(((v27.wrapping_add((((3u32.wrapping_add(v15) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
	(((v27.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `cache_commit_commit_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50e08b19ce9c36c3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v80: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	v8 = k;
	v45 = (l64(a3)[first(&v8)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v8, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7936);
		v52 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37888);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v57 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a5, a3, a27);
		v59 = ceq_r(v57, splat(4294967295u32 as u32));
		v60 = and_r(v8, v59);
		v61 = bic_r(v8, v60);
		v62 = any(&v61);
		if v62 {
			'b7: {
				v66 = (words1(v57)[first(&v61)] as u32);
				v67 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v61, a5, a3, v66);
				v69 = lda_u32(add64(a3, splat64(12u64 as u64)), v61);
				v74 = bsl_w(v61, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v57, v69), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v76 = lda_u32(add64(a3, splat64(16u64 as u64)), v61);
				v80 = bsl_w(v61, add64(splat64(a2 as u64), cat_w(mul_r(v57, v76), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v86 = mul64(cat_w(mul_r(v57, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v88 = bsl_w(v61, add64(splat64(a4 as u64), v86), splat64(a4 as u64));
				v90 = bsl_w(v61, add64(splat64(a5 as u64), v86), splat64(a5 as u64));
				v93 = add_r(mul_r(sub_r(splat(a27 as u32), v67), splat(8u32 as u32)), a28);
				v94 = lda_u32(a3, v61);
				v99 = lda_u32(add64(v88, mul64(cat_w(add_r(splat(0u32 as u32), v94), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v61);
				v100 = cge_r(v93, v99);
				v101 = v100;
				v102 = bic_r(v61, v101);
				v103 = any(&v102);
				if v103 {
					v107 = lda_u32(add64(v90, splat64(360u64 as u64)), v102);
					v108 = cne_r(v107, splat(0u32 as u32));
					v109 = v108;
					v110 = bic_r(v102, v109);
					v112 = lda_u32(add64(v90, splat64(364u64 as u64)), v110);
					v115 = bsl_r(v102, orr_r(v108, cne_r(v112, splat(0u32 as u32))), v100);
					v118 = v115;
					break 'b7;
				} else {
					v118 = v100;
					break 'b7;
				}
			}
			v119 = v118;
			v120 = and_r(v61, v119);
			v121 = orr_r(v60, v120);
			v122 = bic_r(v61, v121);
			v123 = any(&v122);
			if v123 {
				v126 = lda_u32(add64(v74, splat64(0u64 as u64)), v122);
				v127 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v122, v51, v126);
				v128 = add64(v127, splat64(328u64 as u64));
				v129 = lda_u64(v80, v122);
				sta_u64(v128, v122, v129);
				sta_u64(add64(v127, splat64(336u64 as u64)), v122, splat64(0u64 as u64));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		icb302fd8bdde0218(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `rr_counted`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i518ce7f6fcbfc449(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
			v16 = ceq_r(cne_r(and_r(v13, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
			v17 = v16;
			v18 = and_r(v0, v17);
			v19 = any(&v18);
			if v19 {
				v25 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, a1);
				v28 = bsl_r(v18, clt_r(and_r(v25, splat(65535u32 as u32)), splat(51u32 as u32)), v16);
				v23 = v28;
				break 'b5;
			} else {
				v23 = v16;
				break 'b5;
			}
		} else {
			v21 = i05f5508fec541e97(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `wave_source_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51a529620de04c3e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v110);
								v146 = bsl_r(v110, v145, v79);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v79;
								break 'b25;
							}
						}
						v150 = bsl_r(v133, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v58)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
						if v59 {
							v154 = v77.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									(v77, v78, v79) = (v154, v108, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51aac000fef2f7d1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20, v21) = (v1, splat(v15 as u32), splat(v7 as u32), v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v23 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v26 = and_r(v23, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v27 = cat_w(v26, R([vdupq_n_u32(0); 1]));
			v30 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v27, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
			v33 = and_r(v17, v32);
			v34 = bsl_r(v33, splat(4294967295u32 as u32), v19);
			v35 = orr_r(v20, v33);
			v36 = bic_r(v17, v35);
			v37 = any(&v36);
			if v37 {
				v40 = { let a = [(v14 as u64); 8]; let xs = words1(v18); let ys = words1(add_r(v26, a2)); let b = bits(&v36); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = bsl_r(v36, v40, v21);
				v43 = ceq_r(v41, v18);
				v44 = and_r(v36, v43);
				v45 = bsl_r(v44, v26, v34);
				v46 = orr_r(v35, v44);
				v47 = bic_r(v36, v46);
				v48 = bsl_r(v47, v41, v18);
				(v51, v52, v53, v54) = (v46, v48, v45, v41);
				break 'b4;
			} else {
				(v51, v52, v53, v54) = (v35, v18, v34, v21);
				break 'b4;
			}
		}
		v55 = bic_r(v17, v51);
		v56 = any(&v55);
		if v56 {
			(v17, v18, v19, v20, v21) = (v55, v52, v53, v51, v54);
			continue 'l1;
		} else {
			return v53;
		}
	}
}

/// `src_place_pass`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51ccecc7684360de(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v25: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = splat(a4 as u32);
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = splat(a4 as u32);
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = i1a2da4605183fe7e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(v25, mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 1])));
	v35 = add_r(v19, mul_r(splat(4u32 as u32), a7));
	v38 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	{ let i = words1(v31); stj_u32(v0, v38, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `chains_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i524f37adda2b5569(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v93: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v197: R<1>;
	let mut v202: bool;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v206: R<1>;
	let mut v207: u32;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v219: u64;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v255: R<1>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v262: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v307: bool;
	let mut v270: bool;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v343: R<1>;
	let mut v298: R<1>;
	let mut v302: R<1>;
	v13 = k;
	v58 = (l64(a3)[first(&v13)] as u64);
	v60 = eq64(a3, splat64(v58 as u64));
	v61 = bic_r(v13, v60);
	v62 = any(&v61);
	if v62 {
		v64 = (cx.fp as u64 + 7936);
		v65 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v67 = (cx.fp as u64 + 42496);
		{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v65 as u64) as *mut u8, 176); }
		{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v64 as u64) as *mut u8, 176); }
		v70 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, a27);
		v72 = ceq_r(v70, splat(4294967295u32 as u32));
		v73 = and_r(v13, v72);
		v74 = bic_r(v13, v73);
		v75 = any(&v74);
		if v75 {
			'b7: {
				v79 = (words1(v70)[first(&v74)] as u32);
				v80 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v74, a5, a3, v79);
				v82 = lda_u32(add64(a3, splat64(12u64 as u64)), v74);
				v87 = bsl_w(v74, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v70, v82), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v89 = lda_u32(add64(a3, splat64(16u64 as u64)), v74);
				v93 = bsl_w(v74, add64(splat64(a2 as u64), cat_w(mul_r(v70, v89), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v99 = mul64(cat_w(mul_r(v70, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v101 = bsl_w(v74, add64(splat64(a4 as u64), v99), splat64(a4 as u64));
				v103 = bsl_w(v74, add64(splat64(a5 as u64), v99), splat64(a5 as u64));
				v106 = add_r(mul_r(sub_r(splat(a27 as u32), v80), splat(8u32 as u32)), a28);
				v107 = lda_u32(a3, v74);
				v112 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(0u32 as u32), v107), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v74);
				v113 = cge_r(v106, v112);
				v114 = v113;
				v115 = bic_r(v74, v114);
				v116 = any(&v115);
				if v116 {
					v120 = lda_u32(add64(v103, splat64(360u64 as u64)), v115);
					v121 = cne_r(v120, splat(0u32 as u32));
					v122 = v121;
					v123 = bic_r(v115, v122);
					v125 = lda_u32(add64(v103, splat64(364u64 as u64)), v123);
					v128 = bsl_r(v115, orr_r(v121, cne_r(v125, splat(0u32 as u32))), v113);
					v131 = v128;
					break 'b7;
				} else {
					v131 = v113;
					break 'b7;
				}
			}
			v132 = v131;
			v133 = and_r(v74, v132);
			v134 = orr_r(v73, v133);
			v135 = bic_r(v74, v134);
			v136 = any(&v135);
			if v136 {
				v139 = lda_u32(add64(v87, splat64(40u64 as u64)), v135);
				v140 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v64, v139);
				v141 = i0fb6c9939094f9d5(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, splat64(v64 as u64), v93);
				(v144, v145, v146, v147, v148, v149) = (v135, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v150 = any(&v144);
						if v150 {
							v158 = clt_r(v145, v141);
							v159 = and_r(v144, v158);
							v160 = any(&v159);
							if v160 {
								v164 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v145));
								v168 = lda_u32(add64(v140, cat_w(add_r(v164, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v159);
								v172 = lda_u32(add64(v140, cat_w(add_r(v164, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v159);
								v174 = bsl_r(v159, add_r(v146, v168), v146);
								v177 = lda_u32(add64(v140, cat_w(v164, R([vdupq_n_u32(0); 1]))), v159);
								v180 = bsl_r(v159, add_r(v147, mul_r(v168, v177)), v147);
								v181 = cgt_r(v168, splat(0u32 as u32));
								v182 = and_r(v172, splat(65535u32 as u32));
								v185 = and_r(v181, cgt_r(v182, v148));
								v186 = and_r(v159, v185);
								v187 = bsl_r(v186, v182, v148);
								v191 = bsl_r(v159, add_r(v149, mul_r(v168, R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))), v149);
								v192 = bic_r(v159, v134);
								v193 = any(&v192);
								if v193 {
									v197 = bsl_r(v192, add_r(v145, splat(1u32 as u32)), v145);
									(v144, v145, v146, v147, v148, v149) = (v192, v197, v174, v180, v187, v191);
									continue 'l10;
								} else {
									(v152, v153, v154, v155) = (v191, v174, v180, v187);
									break 'b15;
								}
							} else {
								(v152, v153, v154, v155) = (v149, v146, v147, v148);
								break 'b15;
							}
						} else {
							(v152, v153, v154, v155) = (v149, v146, v147, v148);
							break 'b15;
						}
					}
					(v200, v201) = (v135, splat(16u32 as u32));
					'l18: loop {
						'b23: {
							v202 = any(&v200);
							if v202 {
								v230 = clt_r(v201, mul_r(splat(2u32 as u32), v152));
								v231 = and_r(v200, v230);
								v232 = any(&v231);
								if v232 {
									v236 = bsl_r(v231, mul_r(v201, splat(2u32 as u32)), v201);
									v237 = bic_r(v231, v134);
									(v200, v201) = (v237, v236);
									continue 'l18;
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						}
						v206 = add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v141)), splat(7u32 as u32));
						v207 = (!7u32);
						v208 = and_r(v206, splat(v207 as u32));
						v210 = add_r(v208, mul_r(splat(8u32 as u32), v201));
						v211 = mul_r(splat(4u32 as u32), v153);
						v212 = add_r(v210, v211);
						v215 = and_r(add_r(add_r(v212, v211), splat(7u32 as u32)), splat(v207 as u32));
						v217 = add_r(v215, mul_r(splat(4u32 as u32), v154));
						v218 = cat_w(v217, R([vdupq_n_u32(0); 1]));
						v219 = (l64(v103)[first(&v135)] as u64);
						v220 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v219, 10u32, v218);
						v222 = ceq_r(v220, R([vdupq_n_u32(0); 1]));
						v223 = and_r(v135, v222);
						v224 = orr_r(v134, v223);
						v225 = bic_r(v135, v224);
						v226 = any(&v225);
						if v226 {
							(v242, v243, v244, v245) = (v225, splat(0u32 as u32), splat(0u32 as u32), v215);
							'l26: loop {
								'b31: {
									v246 = any(&v242);
									if v246 {
										v249 = clt_r(v243, v141);
										v250 = and_r(v242, v249);
										v251 = any(&v250);
										if v251 {
											v255 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v243));
											v257 = add64(v140, cat_w(v255, R([vdupq_n_u32(0); 1])));
											v258 = lda_u32(v257, v250);
											v262 = lda_u32(add64(v140, cat_w(add_r(v255, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v250);
											sta_u32(v257, v250, v244);
											(v266, v267, v268, v269) = (v250, splat(0u32 as u32), v244, v245);
											'l32: loop {
												'b42: {
													v270 = any(&v266);
													if v270 {
														v278 = clt_r(v267, v262);
														v279 = and_r(v266, v278);
														v280 = any(&v279);
														if v280 {
															sta_u32(add64(v140, cat_w(add_r(v210, mul_r(splat(4u32 as u32), v268)), R([vdupq_n_u32(0); 1]))), v279, v269);
															v289 = bsl_r(v279, add_r(v268, splat(1u32 as u32)), v268);
															v292 = bsl_r(v279, add_r(v269, mul_r(splat(4u32 as u32), v258)), v269);
															v293 = bic_r(v279, v224);
															v294 = any(&v293);
															if v294 {
																v298 = bsl_r(v293, add_r(v267, splat(1u32 as u32)), v267);
																(v266, v267, v268, v269) = (v293, v298, v289, v292);
																continue 'l32;
															} else {
																(v272, v273) = (v289, v292);
																break 'b42;
															}
														} else {
															(v272, v273) = (v268, v269);
															break 'b42;
														}
													} else {
														(v272, v273) = (v268, v269);
														break 'b42;
													}
												}
												v274 = bic_r(v250, v224);
												v275 = any(&v274);
												if v275 {
													v302 = bsl_r(v274, add_r(v243, splat(1u32 as u32)), v243);
													(v242, v243, v244, v245) = (v274, v302, v272, v273);
													continue 'l26;
												} else {
													(v305, v306) = (v225, splat(0u32 as u32));
													break 'b31;
												}
											}
										} else {
											(v305, v306) = (v225, splat(0u32 as u32));
											break 'b31;
										}
									} else {
										(v305, v306) = (v225, splat(0u32 as u32));
										break 'b31;
									}
								}
								'l31: loop {
									'b39: {
										v307 = any(&v305);
										if v307 {
											v328 = clt_r(v306, mul_r(splat(2u32 as u32), v201));
											v329 = and_r(v305, v328);
											v330 = any(&v329);
											if v330 {
												sta_u32(add64(v140, cat_w(add_r(v208, mul_r(splat(4u32 as u32), v306)), R([vdupq_n_u32(0); 1]))), v329, splat(0u32 as u32));
												v338 = bic_r(v329, v224);
												v339 = any(&v338);
												if v339 {
													v343 = bsl_r(v338, add_r(v306, splat(1u32 as u32)), v306);
													(v305, v306) = (v338, v343);
													continue 'l31;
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
									sta_u32(add64(v140, splat64(448u64 as u64)), v225, v141);
									sta_u32(add64(v140, splat64(452u64 as u64)), v225, v153);
									sta_u32(add64(v140, splat64(456u64 as u64)), v225, v155);
									sta_u32(add64(v140, splat64(480u64 as u64)), v225, v201);
									sta_u32(add64(v140, splat64(484u64 as u64)), v225, v208);
									sta_u32(add64(v140, splat64(488u64 as u64)), v225, v210);
									sta_u32(add64(v140, splat64(504u64 as u64)), v225, v212);
									sta_u32(add64(v140, splat64(492u64 as u64)), v225, v217);
									return ;
								}
							}
						} else {
							return ;
						}
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i199398a159e76391(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v58, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `state_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52680b19c3cd6b6b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<1>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v11 = ia7bcc698afa66a39(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
				v12 = fla(cx.fp as u64 + 6400, 80);
				if v9 {
					ieecb602ac9f4e84f(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v11);
					v19 = fla(cx.fp as u64 + 18432, 80);
					cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v0, 80);
					break 'b6;
				} else {
					i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v5, v11);
					v23 = fla(cx.fp as u64 + 18432, 80);
					cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v0, 80);
					break 'b6;
				}
			}
			v26 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v12, a2, a3);
			v16 = v26;
			break 'b5;
		} else {
			v14 = i3804ebe29818d823(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1, a2, a3);
			v16 = v14;
			break 'b5;
		}
	}
	return v16;
}

/// `wv_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52c3cce4914d4b4c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v18: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v115: R<1>;
	'b5: {
		v1 = k;
		v18 = 0u32;
		v21 = (l64(a0)[first(&v1)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = (l64(a1)[first(&v1)] as u64);
		v27 = eq64(a1, splat64(v25 as u64));
		v28 = bic_r(v1, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a2)[first(&v1)] as u64);
		v32 = eq64(a2, splat64(v30 as u64));
		v33 = bic_r(v1, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a3)[first(&v1)] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v1, v37);
		v39 = orr_r(v34, v38);
		v40 = (l64(a4)[first(&v1)] as u64);
		v42 = eq64(a4, splat64(v40 as u64));
		v43 = bic_r(v1, v42);
		v44 = orr_r(v39, v43);
		v45 = (l64(a5)[first(&v1)] as u64);
		v47 = eq64(a5, splat64(v45 as u64));
		v48 = bic_r(v1, v47);
		v49 = orr_r(v44, v48);
		v50 = (l64(a6)[first(&v1)] as u64);
		v52 = eq64(a6, splat64(v50 as u64));
		v53 = bic_r(v1, v52);
		v54 = orr_r(v49, v53);
		v55 = any(&v54);
		if v55 {
			'b6: {
				v58 = lda_u32(add64(a6, splat64(324u64 as u64)), v1);
				v65 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v58, a10), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v66 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, v65, splat(a11 as u32));
				v67 = ib3decb24c864ca80(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, a4, a6, a10, a11, a12);
				v68 = ceq_r(v67, a9);
				v69 = v68;
				v70 = and_r(v1, v69);
				v71 = any(&v70);
				if v71 {
					v80 = lda_u32(add64(a1, cat_w(add_r(v66, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
					v84 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
					v86 = bsl_r(v70, ceq_r(v80, v84), v68);
					(v89, v90, v91, v92) = (v1, splat(0u32 as u32), splat(v18 as u32), v86);
					break 'b6;
				} else {
					(v89, v90, v91, v92) = (v1, splat(0u32 as u32), splat(v18 as u32), v68);
					break 'b6;
				}
			}
			'l6: loop {
				v93 = any(&v89);
				if v93 {
					v98 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v89);
					v99 = bsl_r(v89, v98, v91);
					v102 = and_r(clt_r(v90, v99), v92);
					v103 = and_r(v89, v102);
					v104 = any(&v103);
					if v104 {
						v107 = (words1(v90)[first(&v103)] as u32);
						v108 = i4e1f93b5fa0c1a22(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v103, a0, a1, a2, a3, a4, a5, a6, a7, a8, v107);
						v109 = i4e1f93b5fa0c1a22(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v103, a0, a1, a2, a3, a4, a5, a6, a10, v66, v107);
						v111 = bsl_r(v103, eq64(v108, v109), v92);
						if v104 {
							v115 = bsl_r(v103, add_r(v90, splat(1u32 as u32)), v90);
							(v89, v90, v91, v92) = (v103, v115, v99, v111);
							continue 'l6;
						} else {
							v75 = v111;
							break 'b5;
						}
					} else {
						v75 = v92;
						break 'b5;
					}
				} else {
					v75 = v92;
					break 'b5;
				}
			}
		} else {
			v73 = i5a30b0d96f04b0de(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v21, v25, v30, v35, v40, v45, v50, a7, a8, a9, a10, a11, a12);
			v75 = v73;
			break 'b5;
		}
	}
	return v75;
}

/// `enc_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52f57e646a554332(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	v0 = k;
	v10 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
	v21 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(add_r(splat(v14 as u32), a1), splat(v16 as u32)), a2)));
	v24 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v21), 1);
	return bsl_r(v0, { let w0 = words1(v24); let w1 = words1(splat(v16 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
}

/// `clif_t_hop`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52fb688ab0f84e24(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v45: R<1>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0)] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = add_r(a3, a4);
			v26 = add_r(a3, splat(1u32 as u32));
			v28 = clt_r(v25, v26);
			v29 = bic_r(v0, v28);
			v30 = bsl_r(v29, v25, v26);
			v35 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v37 = clt_r(v30, v35);
			v38 = bic_r(v0, v37);
			v39 = bsl_r(v38, v35, v30);
			v41 = clt_r(v39, v26);
			v42 = bic_r(v0, v41);
			v43 = bsl_r(v42, v39, v26);
			v47 = v43;
			break 'b3;
		} else {
			v45 = idc66d52ea67899bf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, v18, a3, a4);
			v47 = v45;
			break 'b3;
		}
	}
	return v47;
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5340ab61083355c1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: i32;
	let mut v20: i64;
	let mut v23: i32;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = (0i64 as i32);
			break 'b3;
		} else {
			v20 = ((a2 as i64)).wrapping_sub(v13);
			v23 = (v20.checked_div(((a4 as i64))).unwrap_or(0) as i32);
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned(v25);
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `change_rows_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i536bd470a8eff99b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v3 = k;
		v13 = (((a2.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `wv_xval`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53804d84a7efa3e0(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v7: i64;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v56: R<2>;
	'b5: {
		v1 = k;
		v7 = 0i64;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = add64(a0, splat64(176u64 as u64));
				v17 = lda_u64(v16, v1);
				v20 = lda_u32(add64(v17, cat_w(a1, R([vdupq_n_u32(0); 1]))), v1);
				v22 = ceq_r(v20, splat(2u32 as u32));
				v23 = and_r(v1, v22);
				v24 = bic_r(v1, v22);
				v25 = any(&v23);
				if v25 {
					v31 = lda_u64(v16, v23);
					v35 = lda_u32(add64(v31, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v23);
					v36 = i19227e8a39d9010f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v23, a0, v35);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v40 = any(&v24);
			if v40 {
				v42 = lda_u64(v16, v24);
				v46 = lda_u32(add64(v42, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v24);
				v47 = cat_w(v46, R([vdupq_n_u32(0); 1]));
				v51 = lda_u32(add64(v42, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v24);
				v56 = bsl_w(v24, orr_r(v47, shl64(cat_w(v51, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v39);
				v29 = v56;
				break 'b5;
			} else {
				v29 = v39;
				break 'b5;
			}
		} else {
			v27 = i29ea65dd5d421948(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

