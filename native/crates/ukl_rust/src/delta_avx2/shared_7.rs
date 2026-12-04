//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_filter_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0dbd4df9efbed267(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	v6 = k;
	v37 = 0u32;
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
						sta_u32(add64(v72, splat64(0u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(4u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(8u64 as u64)), v75, splat(0u32 as u32));
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v91 = any(&v87);
					if v91 {
						v96 = lda_u32(add64(a3, splat64(8u64 as u64)), v87);
						v98 = clt_r(v88, v96);
						v99 = and_r(v87, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v106 = mul_r(v88, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v99);
								v117 = cne_r(v116, splat(0u32 as u32));
								v118 = v117;
								v119 = and_r(v99, v118);
								v120 = any(&v119);
								if v120 {
									v124 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v119, v106), 4);
									v125 = cne_r(v124, splat(0u32 as u32));
									v126 = v125;
									v127 = bic_r(v119, v126);
									v129 = ld_u32(base_on(&v127, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v127, v106), 4);
									v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v89);
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 1])), v117);
									(v137, v138) = (v134, v132);
									break 'b17;
								} else {
									(v137, v138) = (v117, v89);
									break 'b17;
								}
							}
							'b20: {
								v139 = v137;
								v140 = and_r(v99, v139);
								v141 = any(&v140);
								if v141 {
									v143 = lda_u32(a3, v140);
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v148 = lda_u32(v147, v140);
									sta_u32(v147, v140, add_r(v148, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v153 = bic_r(v99, v139);
								if v141 {
									v155 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v140, 176);
									v157 = bsl_r(v140, splat(1u32 as u32), v90);
									v160 = v157;
									break 'b23;
								} else {
									v160 = v90;
									break 'b23;
								}
							}
							v161 = bsl_r(v153, splat(0u32 as u32), v160);
							v162 = (l64(v109)[first(&v99)] as u64);
							v163 = (words1(v161)[first(&v99)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
							v165 = bic_r(v99, v57);
							v166 = any(&v165);
							if v166 {
								v169 = bsl_r(v165, add_r(v88, splat(1u32 as u32)), v88);
								(v87, v88, v89, v90) = (v165, v169, v138, v161);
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
		idc459be869f43206(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `drop_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0dc7c74497433568(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: R<1>, a5: i32) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v20: i64;
	let mut v23: u32;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v75: bool;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v55: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v77: R<1>;
	let mut v57: u32;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v208: R<1>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v214: R<1>;
	let mut v216: u64;
	let mut v217: R<1>;
	let mut v241: R<1>;
	'b4: {
		v3 = k;
		v11 = 0u32;
		v12 = R([vdupq_n_u32(0); 1]);
		v20 = 0i64;
		if ((0u32 < a1)) {
			v23 = 0u32;
			'l3: loop {
				'b8: {
					v24 = fla(cx.fp as u64 + 18944, 8);
					v25 = (v23 as u64);
					v27 = a0.wrapping_add(v25.wrapping_mul(80u64));
					v28 = fla(cx.fp as u64 + 19200, 8);
					v30 = splat(if ((v27 == v27)) { u32::MAX } else { 0 });
					v31 = bic_r(v3, v30);
					v32 = any(&v31);
					if v32 {
						i2152d56e8881d662(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, splat64(v27 as u64), a2);
						v37 = fla(cx.fp as u64 + 23552, 8);
						cpy(at((cx.fp as u64 + 19200), iota(0), 8), at((cx.fp as u64 + 23552), iota(0), 8), &v3, 8);
						break 'b8;
					} else {
						ib87802f97d5db8eb(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v27, a2);
						v41 = fla(cx.fp as u64 + 23552, 8);
						cpy(at((cx.fp as u64 + 19200), iota(0), 8), at((cx.fp as u64 + 23552), iota(0), 8), &v3, 8);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 18944), iota(0), 8), at((cx.fp as u64 + 19200), iota(0), 8), &v3, 8);
				v45 = fla(cx.fp as u64 + 1536, 260);
				v46 = v25.wrapping_mul(4u64);
				v47 = add64(v45, splat64(v46 as u64));
				v48 = ld_u32(((cx.fp as u64 + 18944)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v3, v48, |j| (((cx.fp as u64 + 1536).wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v50 = fla(cx.fp as u64 + 9984, 260);
				v51 = add64(v50, splat64(v46 as u64));
				v52 = fla(cx.fp as u64 + 18948, 8);
				v53 = ld_u32(((cx.fp as u64 + 18948)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v3, v53, |j| (((cx.fp as u64 + 9984).wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v55 = any(&v3);
				if v55 {
					v57 = v23.wrapping_add(1u32);
					if v55 {
						if ((v57 < a1)) {
							v23 = v57;
							continue 'l3;
						} else {
							(v65, v66, v67, v68, v69, v70) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
							break 'b4;
						}
					} else {
						(v65, v66, v67, v68, v69, v70) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
						break 'b4;
					}
				} else {
					(v65, v66, v67, v68, v69, v70) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
					break 'b4;
				}
			}
		} else {
			(v65, v66, v67, v68, v69, v70) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		(v72, v73, v74) = (v65, splat(0u32 as u32), splat(4294967295u32 as u32));
		'l7: loop {
			'b15: {
				v75 = any(&v72);
				if v75 {
					v88 = clt_r(v73, splat(a1 as u32));
					v89 = and_r(v72, v88);
					v90 = any(&v89);
					if v90 {
						'b26: {
							v93 = fla(cx.fp as u64 + 1536, 260);
							v94 = cat_w(v73, R([vdupq_n_u32(0); 1]));
							v95 = mul64(v94, splat64(4u64 as u64));
							v96 = add64(v93, v95);
							v97 = lda_u32(v96, v89);
							v98 = fla(cx.fp as u64 + 9984, 260);
							v100 = lda_u32(add64(v98, v95), v89);
							v101 = clt_r(v97, v100);
							v102 = v101;
							v103 = and_r(v89, v102);
							v104 = any(&v103);
							if v104 {
								'b30: {
									v107 = ceq_r(v74, splat(4294967295u32 as u32));
									v108 = v107;
									v109 = bic_r(v103, v108);
									v110 = any(&v109);
									if v110 {
										v121 = add64(splat64(a0 as u64), mul64(v94, splat64(80u64 as u64)));
										v122 = lda_u32(v96, v109);
										v123 = cat_w(v74, R([vdupq_n_u32(0); 1]));
										v125 = add64(splat64(a0 as u64), mul64(v123, splat64(80u64 as u64)));
										v128 = lda_u32(add64(v93, mul64(v123, splat64(4u64 as u64))), v109);
										v129 = i660b28c4a4f49f53(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v109, v121, v122, v125, v128);
										v130 = bsl_r(v109, v129, v107);
										v133 = v130;
										break 'b30;
									} else {
										v133 = v107;
										break 'b30;
									}
								}
								v134 = bsl_r(v103, v133, v101);
								v113 = v134;
								break 'b26;
							} else {
								v113 = v101;
								break 'b26;
							}
						}
						v114 = v113;
						v115 = and_r(v89, v114);
						v116 = bsl_r(v115, v73, v74);
						v117 = bic_r(v89, v66);
						v118 = any(&v117);
						if v118 {
							v137 = bsl_r(v117, add_r(v73, splat(1u32 as u32)), v73);
							(v72, v73, v74) = (v117, v137, v116);
							continue 'l7;
						} else {
							v77 = v116;
							break 'b15;
						}
					} else {
						v77 = v74;
						break 'b15;
					}
				} else {
					v77 = v74;
					break 'b15;
				}
			}
			'b29: {
				v78 = bic_r(v65, v66);
				v80 = ceq_r(v77, splat(4294967295u32 as u32));
				v81 = and_r(v78, v80);
				v82 = bsl_r(v81, v67, v68);
				v83 = orr_r(v66, v81);
				v84 = bic_r(v78, v83);
				v85 = any(&v84);
				if v85 {
					'b35: {
						v140 = fla(cx.fp as u64 + 1536, 260);
						v141 = cat_w(v77, R([vdupq_n_u32(0); 1]));
						v143 = add64(v140, mul64(v141, splat64(4u64 as u64)));
						v144 = lda_u32(v143, v84);
						sta_u32(v143, v84, add_r(v144, splat(1u32 as u32)));
						v148 = add64(splat64(a0 as u64), mul64(v141, splat64(80u64 as u64)));
						v150 = cne_r(ld_u8((0u64.wrapping_add((a0 as u64)).wrapping_add(64u64)) as *const u8, ix_on(v84, v77), 80), R([vdupq_n_u32(0); 1]));
						v151 = v150;
						v152 = and_r(v84, v151);
						v153 = any(&v152);
						if v153 {
							'b38: {
								v162 = fla(cx.fp as u64 + 19968, 80);
								cpy(at((cx.fp as u64 + 19968), iota(0), 80), at(0u64.wrapping_add((a0 as u64)), v77, 80), &v152, 80);
								v164 = fla(cx.fp as u64 + 20028, 80);
								v165 = ld_u32(((cx.fp as u64 + 20028)) as *const u8, iota(0), 80);
								v167 = ceq_r(v165, splat(4294967295u32 as u32));
								v168 = and_r(v152, v167);
								v169 = bic_r(v152, v167);
								v170 = bsl_w(v168, splat64((0i64 as i64) as u64), v69);
								v171 = any(&v169);
								if v171 {
									v183 = ld_u32(((cx.fp as u64 + 20028)) as *const u8, iota(0), 80);
									v184 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v169, v162, v144, v183);
									v185 = bsl_w(v169, v184, v170);
									v188 = v185;
									break 'b38;
								} else {
									v188 = v170;
									break 'b38;
								}
							}
							v189 = bsl_w(v152, v188, v70);
							v191 = bsl_r(v152, ne64(v189, a2), v150);
							(v174, v175, v176) = (v191, v188, v189);
							break 'b35;
						} else {
							(v174, v175, v176) = (v150, v69, v70);
							break 'b35;
						}
					}
					v177 = v174;
					v178 = and_r(v84, v177);
					v179 = bic_r(v84, v178);
					v180 = bic_r(v179, v83);
					v181 = any(&v180);
					if v181 {
						v193 = i59add2eac3b4dbf5(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v180, splat64(a0 as u64), v77, a2, v144);
						v194 = v193;
						v195 = and_r(v180, v194);
						v196 = orr_r(v178, v195);
						v197 = bic_r(v180, v196);
						v198 = bic_r(v197, v83);
						v199 = any(&v198);
						if v199 {
							'b46: {
								if ((a3 != 0u64)) {
									(v210, v211) = (v198, splat(0u32 as u32));
									'l45: loop {
										'b51: {
											v212 = any(&v210);
											if v212 {
												v226 = ld_u32((0u64.wrapping_add((a0 as u64)).wrapping_add(56u64)) as *const u8, ix_on(v210, v77), 80);
												v228 = clt_r(v211, v226);
												v229 = and_r(v210, v228);
												v230 = any(&v229);
												if v230 {
													v233 = add_r(a4, v67);
													v234 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v229, v148, v144, v211);
													ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v229, splat64(a3 as u64), v233, v211, v234);
													v236 = bic_r(v229, v83);
													v237 = any(&v236);
													if v237 {
														v241 = bsl_r(v236, add_r(v211, splat(1u32 as u32)), v211);
														(v210, v211) = (v236, v241);
														continue 'l45;
													} else {
														break 'b51;
													}
												} else {
													break 'b51;
												}
											} else {
												break 'b51;
											}
										}
										v214 = add_r(a4, v67);
										v216 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v217 = mul_r(splat(4u32 as u32), v214);
										{ let i = words1(v217); stj_u32(v198, splat(a5 as u32), |j| ((0u64.wrapping_add((v216 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v198, splat64(a3 as u64), v214, splat(a5 as u32));
										break 'b46;
									}
								} else {
									break 'b46;
								}
							}
							v208 = bsl_r(v198, add_r(v67, splat(1u32 as u32)), v67);
							(v156, v157, v158) = (v208, v175, v176);
							break 'b29;
						} else {
							(v156, v157, v158) = (v67, v175, v176);
							break 'b29;
						}
					} else {
						(v156, v157, v158) = (v67, v175, v176);
						break 'b29;
					}
				} else {
					(v156, v157, v158) = (v67, v69, v70);
					break 'b29;
				}
			}
			v159 = bic_r(v65, v83);
			v160 = any(&v159);
			if v160 {
				(v65, v66, v67, v68, v69, v70) = (v159, v83, v156, v82, v157, v158);
				continue 'l4;
			} else {
				return v82;
			}
		}
	}
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0dd05c411d4843c3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v40: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0)] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i300d517e27a9f21d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v25 = i1762c2a5008efc72(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v27 = clt_r(v25, v24);
			v28 = bic_r(v0, v27);
			v29 = bsl_r(v28, v25, v24);
			v34 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v36 = clt_r(v29, v34);
			v37 = bic_r(v0, v36);
			v38 = bsl_r(v37, v34, v29);
			v42 = v38;
			break 'b3;
		} else {
			v40 = id0a0979a90ef3934(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v42 = v40;
			break 'b3;
		}
	}
	return v42;
}

/// `ch_next_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0deb6192c1dca856(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v28: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	'b3: {
		v1 = k;
		v14 = false;
		v16 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v16 == 4294967295u32)) {
			v28 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v20 = fla(cx.fp as u64 + 8960, 368);
			v21 = fla(cx.fp as u64 + 20736, 368);
			i97d0d46151edf6b7(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, a0, v16, 0u32, a1, 1u32, a2);
			v23 = fla(cx.fp as u64 + 64512, 368);
			cpy(at((cx.fp as u64 + 20736), iota(0), 368), at((cx.fp as u64 + 64512), iota(0), 368), &v1, 368);
			cpy(at((cx.fp as u64 + 8960), iota(0), 368), at((cx.fp as u64 + 20736), iota(0), 368), &v1, 368);
			v26 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, v20);
			(v30, v31, v32, v33, v34, v35) = (v1, v26, splat(if v14 { u32::MAX } else { 0 }), splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v36 = any(&v30);
				if v36 {
					v39 = cne_r(v31, splat(4294967295u32 as u32));
					v40 = and_r(v30, v39);
					v41 = any(&v40);
					if v41 {
						'b11: {
							v44 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v40, a0, v16, v31, 2u32);
							v45 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v40, a0, v16, v31, 3u32);
							v46 = (!a3);
							if v46 {
								v49 = lt64s(a4, v44);
								v50 = eq64(a4, v44);
								v54 = bsl_r(v40, orr_r(v49, and_r(v50, lt64s(a5, v45))), v32);
								v56 = bsl_r(v40, ceq_r(v54, R([vdupq_n_u32(0); 1])), splat(if v46 { u32::MAX } else { 0 }));
								(v59, v60) = (v56, v54);
								break 'b11;
							} else {
								(v59, v60) = (splat(if v46 { u32::MAX } else { 0 }), v32);
								break 'b11;
							}
						}
						'b16: {
							v61 = v59;
							v62 = and_r(v40, v61);
							v63 = bic_r(v40, v62);
							v64 = any(&v63);
							if v64 {
								'b17: {
									v66 = ceq_r(v33, splat(4294967295u32 as u32));
									v67 = v66;
									v68 = bic_r(v63, v67);
									v69 = any(&v68);
									if v69 {
										v76 = lt64s(v44, v34);
										v77 = eq64(v44, v34);
										v81 = bsl_r(v68, orr_r(v76, and_r(v77, lt64s(v45, v35))), v66);
										v84 = v81;
										break 'b17;
									} else {
										v84 = v66;
										break 'b17;
									}
								}
								v85 = v84;
								v86 = and_r(v63, v85);
								v87 = bsl_r(v86, v31, v33);
								v88 = bsl_w(v86, v44, v34);
								v89 = bsl_w(v86, v45, v35);
								(v72, v73, v74) = (v87, v88, v89);
								break 'b16;
							} else {
								(v72, v73, v74) = (v33, v34, v35);
								break 'b16;
							}
						}
						if v41 {
							v91 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v40, v20);
							v92 = bsl_r(v40, v91, v31);
							(v30, v31, v32, v33, v34, v35) = (v40, v92, v60, v72, v73, v74);
							continue 'l4;
						} else {
							v28 = v72;
							break 'b3;
						}
					} else {
						v28 = v33;
						break 'b3;
					}
				} else {
					v28 = v33;
					break 'b3;
				}
			}
		}
	}
	return v28;
}

/// `layer_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e43eaaa788dc3e8(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	'b3: {
		v21 = k;
		v24 = R([vdupq_n_u32(0); 1]);
		v30 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
		v31 = fla(cx.fp as u64 + 6216, 80);
		v32 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v32 as u64), |j| (((cx.fp as u64 + 6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v35 = lda_u32(add64(v30, splat64(328u64 as u64)), v21);
		v37 = ceq_r(v35, splat(810440018u32 as u32));
		v38 = and_r(v21, v37);
		v39 = any(&v38);
		if v39 {
			v41 = fla(cx.fp as u64 + 6208, 80);
			{ let i = words1(iota(0)); stj_u8(v38, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla(cx.fp as u64 + 6144, 80);
			{ let i = words1(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64 + 6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla(cx.fp as u64 + 6152, 80);
			{ let i = words1(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v47 = fla(cx.fp as u64 + 6160, 80);
			{ let i = words1(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v49 = fla(cx.fp as u64 + 6196, 80);
			v51 = lda_u32(add64(v30, splat64(64u64 as u64)), v38);
			v52 = ceq_r(v51, splat(809911634u32 as u32));
			v53 = v52;
			v54 = and_r(v38, v53);
			v56 = lda_u32(add64(v30, splat64(68u64 as u64)), v54);
			v59 = and_r(v52, cgt_r(v56, splat(0u32 as u32)));
			v60 = and_r(v38, v59);
			v61 = bic_r(v38, v59);
			v63 = lda_u32(add64(v30, splat64(72u64 as u64)), v60);
			{ let i = words1(iota(0)); stj_u32(v38, bsl_r(v61, splat(4294967295u32 as u32), v63), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v66 = fla(cx.fp as u64 + 6188, 80);
			v67 = ld_u32(((cx.fp as u64 + 6196)) as *const u8, iota(0), 80);
			v68 = i27e0bf1315d40efb(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, v67);
			{ let i = words1(iota(0)); stj_u32(v38, v68, |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v70 = fla(cx.fp as u64 + 6192, 80);
			v71 = ld_u32(((cx.fp as u64 + 6188)) as *const u8, iota(0), 80);
			v73 = lda_u32(add64(v30, splat64(336u64 as u64)), v38);
			v75 = lda_u32(add64(v30, splat64(332u64 as u64)), v38);
			v77 = clt_r(v73, v75);
			v78 = bic_r(v38, v77);
			{ let i = words1(iota(0)); stj_u32(v38, add_r(v71, bsl_r(v78, v75, v73)), |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v82 = fla(cx.fp as u64 + 6200, 80);
			v83 = add64(v30, splat64(344u64 as u64));
			v84 = lda_u32(v83, v38);
			{ let i = words1(iota(0)); stj_u32(v38, v84, |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v86 = fla(cx.fp as u64 + 6204, 80);
			v88 = lda_u32(add64(v30, splat64(348u64 as u64)), v38);
			{ let i = words1(iota(0)); stj_u32(v38, v88, |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v90 = fla(cx.fp as u64 + 6168, 80);
			{ let i = words1(iota(0)); stj_u64(v38, add64(v83, splat64(48u64 as u64)), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v93 = fla(cx.fp as u64 + 6176, 80);
			{ let i = words1(iota(0)); stj_u64(v38, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v95 = fla(cx.fp as u64 + 6184, 80);
			{ let i = words1(iota(0)); stj_u32(v38, splat(0u32 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v97 = fla(cx.fp as u64 + 8704, 80);
			cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 6144), iota(0), 80), &v38, 80);
			v101 = v38;
			break 'b3;
		} else {
			v101 = v24;
			break 'b3;
		}
	}
	v102 = bic_r(v21, v101);
	v103 = any(&v102);
	if v103 {
		v105 = fla(cx.fp as u64 + 6208, 80);
		{ let i = words1(iota(0)); stj_u8(v102, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v107 = fla(cx.fp as u64 + 6144, 80);
		v109 = lda_u64(add64(v30, splat64(336u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v30, v109), |j| (((cx.fp as u64 + 6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla(cx.fp as u64 + 6152, 80);
		v115 = lda_u64(add64(v30, splat64(344u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v30, v115), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v119 = fla(cx.fp as u64 + 6160, 80);
		v121 = lda_u64(add64(v30, splat64(352u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v30, v121), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v125 = fla(cx.fp as u64 + 6188, 80);
		v126 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v128 = lda_u32(add64(v126, splat64(8u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u32(v102, v128, |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v130 = fla(cx.fp as u64 + 6184, 80);
		v132 = lda_u32(add64(v30, splat64(444u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u32(v102, v132, |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v134 = fla(cx.fp as u64 + 6176, 80);
		v135 = ld_u32(((cx.fp as u64 + 6184)) as *const u8, iota(0), 80);
		v136 = cne_r(v135, splat(0u32 as u32));
		v137 = v136;
		v138 = and_r(v102, v137);
		v139 = add64(v30, splat64(392u64 as u64));
		v140 = lda_u64(v139, v138);
		v143 = and_r(v136, ne64(v140, splat64(0u64 as u64)));
		v144 = and_r(v102, v143);
		v145 = bic_r(v102, v143);
		v146 = lda_u64(v139, v144);
		{ let i = words1(iota(0)); stj_u64(v102, bsl_w(v145, splat64(0u64 as u64), add64(v30, v146)), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v151 = fla(cx.fp as u64 + 6192, 80);
		v152 = id5d40b1f59d4dba5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v102, v30);
		{ let i = words1(iota(0)); stj_u32(v102, v152, |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v154 = fla(cx.fp as u64 + 6196, 80);
		v155 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v157 = lda_u32(add64(v155, splat64(4u64 as u64)), v102);
		v160 = cne_r(and_r(v157, splat(64u32 as u32)), splat(0u32 as u32));
		v161 = and_r(v102, v160);
		v162 = bic_r(v102, v160);
		v163 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v165 = lda_u32(add64(v163, splat64(208u64 as u64)), v161);
		{ let i = words1(iota(0)); stj_u32(v102, bsl_r(v162, splat(4294967295u32 as u32), v165), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla(cx.fp as u64 + 6200, 80);
		v169 = add64(v30, splat64(432u64 as u64));
		v170 = lda_u32(v169, v102);
		{ let i = words1(iota(0)); stj_u32(v102, v170, |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla(cx.fp as u64 + 6204, 80);
		v174 = lda_u32(add64(v30, splat64(436u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u32(v102, v174, |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v176 = fla(cx.fp as u64 + 6168, 80);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v169, splat64(48u64 as u64)), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v179 = fla(cx.fp as u64 + 8704, 80);
		cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 6144), iota(0), 80), &v102, 80);
		return ;
	} else {
		return ;
	}
}

/// `scan_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e97ad93c9529649(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>) {
	let mut v4: R<1>;
	let mut v11: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: u64;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v194: R<2>;
	let mut v198: R<2>;
	'b3: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v22 = fla(cx.fp as u64 + 1304, 32);
		{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v24 = fla(cx.fp as u64 + 1305, 32);
		{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v26 = fla(cx.fp as u64 + 1308, 32);
		{ let i = words1(iota(0)); stj_u32(v4, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v29 = clt_r(a4, a3);
		v30 = and_r(v4, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 1280, 32);
			v35 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
			v36 = fla(cx.fp as u64 + 2304, 24);
			i5820270161bbd486(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v30, v35, a4);
			v38 = fla(cx.fp as u64 + 11264, 24);
			cpy(at((cx.fp as u64 + 2304), iota(0), 24), at((cx.fp as u64 + 11264), iota(0), 24), &v30, 24);
			cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2304), iota(0), 24), &v30, 24);
			v41 = fla(cx.fp as u64 + 7680, 32);
			cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v30, 32);
			v45 = v30;
			break 'b3;
		} else {
			v45 = v11;
			break 'b3;
		}
	}
	v46 = bic_r(v4, v45);
	v47 = any(&v46);
	if v47 {
		'b8: {
			v50 = bsl_r(v46, sub_r(a4, a3), a4);
			v52 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v54 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v56 = ceq_r(v50, splat(0u32 as u32));
			v57 = and_r(v46, v56);
			v58 = any(&v57);
			if v58 {
				v61 = fla(cx.fp as u64 + 1280, 32);
				v62 = 328u32.wrapping_add(v52);
				v63 = fla(cx.fp as u64 + 9472, 24);
				zro(at((cx.fp as u64 + 9472), iota(0), 24), &v57, 24);
				{ let i = words1(iota(0)); stj_u64(v57, splat64(a2 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v66 = fla(cx.fp as u64 + 9480, 24);
				{ let i = words1(iota(0)); stj_u32(v57, splat(328u32 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v68 = fla(cx.fp as u64 + 9484, 24);
				{ let i = words1(iota(0)); stj_u32(v57, splat(v62 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v70 = fla(cx.fp as u64 + 9488, 24);
				{ let i = words1(iota(0)); stj_u8(v57, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v72 = fla(cx.fp as u64 + 10240, 24);
				cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 9472), iota(0), 24), &v57, 24);
				v74 = fla(cx.fp as u64 + 2816, 24);
				cpy(at((cx.fp as u64 + 2816), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v57, 24);
				cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2816), iota(0), 24), &v57, 24);
				{ let i = words1(iota(0)); stj_u32(v57, splat(320u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v78 = fla(cx.fp as u64 + 7680, 32);
				cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v57, 32);
				v80 = orr_r(v45, v57);
				v83 = v80;
				break 'b8;
			} else {
				v83 = v45;
				break 'b8;
			}
		}
		v84 = bic_r(v46, v83);
		v85 = any(&v84);
		if v85 {
			'b13: {
				v88 = ceq_r(v50, splat(1u32 as u32));
				v89 = and_r(v84, v88);
				v90 = any(&v89);
				if v90 {
					v93 = fla(cx.fp as u64 + 1280, 32);
					v94 = 328u32.wrapping_add(v52);
					v95 = v94.wrapping_add(v54);
					v96 = fla(cx.fp as u64 + 9472, 24);
					zro(at((cx.fp as u64 + 9472), iota(0), 24), &v89, 24);
					{ let i = words1(iota(0)); stj_u64(v89, splat64(a2 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v99 = fla(cx.fp as u64 + 9480, 24);
					{ let i = words1(iota(0)); stj_u32(v89, splat(v94 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v101 = fla(cx.fp as u64 + 9484, 24);
					{ let i = words1(iota(0)); stj_u32(v89, splat(v95 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v103 = fla(cx.fp as u64 + 9488, 24);
					{ let i = words1(iota(0)); stj_u8(v89, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v105 = fla(cx.fp as u64 + 10240, 24);
					cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 9472), iota(0), 24), &v89, 24);
					v107 = fla(cx.fp as u64 + 2816, 24);
					cpy(at((cx.fp as u64 + 2816), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v89, 24);
					cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2816), iota(0), 24), &v89, 24);
					{ let i = words1(iota(0)); stj_u32(v89, splat(324u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v111 = fla(cx.fp as u64 + 7680, 32);
					cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v89, 32);
					v113 = orr_r(v83, v89);
					v116 = v113;
					break 'b13;
				} else {
					v116 = v83;
					break 'b13;
				}
			}
			v117 = bic_r(v84, v116);
			v118 = any(&v117);
			if v118 {
				'b18: {
					v120 = sub_r(v50, splat(2u32 as u32));
					v121 = R(core::array::from_fn(|r| vshlq_u32(v120.0[r], vdupq_n_s32(-1))));
					v123 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v121));
					v124 = and_r(v120, splat(1));
					v126 = add_r(v123, mul_r(splat(4u32 as u32), v124));
					v129 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v117, v126), 1);
					v130 = ceq_r(v124, splat(1u32 as u32));
					v131 = v130;
					v132 = bic_r(v117, v131);
					{ let i = words1(iota(0)); stj_u32(v117, add_r(v123, bsl_r(v132, splat(0u32 as u32), splat(4u32 as u32))), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v136 = ceq_r(v129, splat(4294967295u32 as u32));
					v137 = and_r(v136, splat(1));
					{ let i = words1(iota(0)); stj_u8(v117, and_r(cne_r(bsl_r(v132, and_r(orr_r(v136, ceq_r(v129, splat(4294967294u32 as u32))), splat(1)), v137), R([vdupq_n_u32(0); 1])), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v144 = cne_r(ld_u8(((cx.fp as u64 + 1304)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
					v146 = ceq_r(v144, R([vdupq_n_u32(0); 1]));
					v147 = and_r(v117, v146);
					v148 = any(&v147);
					if v148 {
						v151 = fla(cx.fp as u64 + 1280, 32);
						v152 = fla(cx.fp as u64 + 9472, 24);
						zro(at((cx.fp as u64 + 9472), iota(0), 24), &v147, 24);
						{ let i = words1(iota(0)); stj_u64(v147, splat64(a1 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v155 = fla(cx.fp as u64 + 9480, 24);
						{ let i = words1(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v157 = fla(cx.fp as u64 + 9484, 24);
						{ let i = words1(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v159 = fla(cx.fp as u64 + 9488, 24);
						{ let i = words1(iota(0)); stj_u8(v147, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v161 = fla(cx.fp as u64 + 10240, 24);
						cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 9472), iota(0), 24), &v147, 24);
						v163 = fla(cx.fp as u64 + 3840, 24);
						cpy(at((cx.fp as u64 + 3840), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v147, 24);
						cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 3840), iota(0), 24), &v147, 24);
						v166 = fla(cx.fp as u64 + 7680, 32);
						cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v147, 32);
						v168 = orr_r(v116, v147);
						v171 = v168;
						break 'b18;
					} else {
						v171 = v116;
						break 'b18;
					}
				}
				v172 = bic_r(v117, v171);
				v173 = any(&v172);
				if v173 {
					v175 = fla(cx.fp as u64 + 3840, 56);
					v176 = fla(cx.fp as u64 + 5632, 56);
					i85d00446eb1fe8be(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v172, a0, v121);
					v178 = fla(cx.fp as u64 + 12288, 56);
					cpy(at((cx.fp as u64 + 5632), iota(0), 56), at((cx.fp as u64 + 12288), iota(0), 56), &v172, 56);
					cpy(at((cx.fp as u64 + 3840), iota(0), 56), at((cx.fp as u64 + 5632), iota(0), 56), &v172, 56);
					v181 = and_r(v172, v131);
					v182 = bic_r(v172, v131);
					v183 = fla(cx.fp as u64 + 3890, 56);
					v184 = cne_r(ld_u8(((cx.fp as u64 + 3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v185 = and_r(v184, splat(1));
					v186 = fla(cx.fp as u64 + 3888, 56);
					v187 = cne_r(ld_u8(((cx.fp as u64 + 3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					{ let i = words1(iota(0)); stj_u8(v172, and_r(cne_r(bsl_r(v182, and_r(v187, splat(1)), v185), R([vdupq_n_u32(0); 1])), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u8(v172, and_r(orr_r(v130, v136), splat(1)), |j| (((cx.fp as u64 + 1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v194 = fla(cx.fp as u64 + 1280, 32);
					cpy(at((cx.fp as u64 + 1280), iota(0), 32), l64(bsl_w(v182, v175, add64(v175, splat64(24u64 as u64)))), &v172, 24);
					v198 = fla(cx.fp as u64 + 7680, 32);
					cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v172, 32);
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
		return ;
	}
}

/// `layer_serves`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ebe00e1e7a935e2(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v13: u32;
	let mut v22: i32;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: bool;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v43: R<1>;
	let mut v48: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v50: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v115: u32;
	let mut v113: u32;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v141: u32;
	let mut v142: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v149: R<1>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v190: u64;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v209: R<1>;
	let mut v213: R<1>;
	'b4: {
		v7 = k;
		v13 = 0u32;
		v22 = 0i32;
		v24 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v32 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v33 = (((a0 as u64)) as *const u64).read_unaligned();
		v35 = ceq_r(a2, splat(0u32 as u32));
		v36 = and_r(v7, v35);
		v37 = bic_r(v7, v36);
		v38 = any(&v37);
		if v38 {
			v40 = cle_r(a2, splat(v24 as u32));
			(v45, v46, v47) = (v37, splat(0u32 as u32), v40);
			'l3: loop {
				'b9: {
					v48 = any(&v45);
					if v48 {
						v60 = and_r(clt_r(v46, a2), v47);
						v61 = and_r(v45, v60);
						v62 = any(&v61);
						if v62 {
							v67 = ld_u8((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v61, v46), 1);
							v68 = v67;
							v75 = bsl_r(v61, ceq_r(v68, and_r((lo::<1, 2>(shrv64(a1, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v46), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v47);
							v76 = bic_r(v61, v36);
							v77 = any(&v76);
							if v77 {
								v81 = bsl_r(v76, add_r(v46, splat(1u32 as u32)), v46);
								(v45, v46, v47) = (v76, v81, v75);
								continue 'l3;
							} else {
								v50 = v75;
								break 'b9;
							}
						} else {
							v50 = v47;
							break 'b9;
						}
					} else {
						v50 = v47;
						break 'b9;
					}
				}
				v51 = v50;
				v52 = and_r(v37, v51);
				v53 = bsl_r(v52, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v54 = orr_r(v36, v52);
				v55 = bic_r(v37, v54);
				v56 = any(&v55);
				if v56 {
					'b16: {
						v84 = ceq_r(a2, splat(1u32 as u32));
						v86 = and_r(v84, splat(if ((v28 != 0u64)) { u32::MAX } else { 0 }));
						v88 = and_r(v86, splat(if ((v30 != 2u32)) { u32::MAX } else { 0 }));
						v89 = v88;
						v90 = and_r(v55, v89);
						v91 = any(&v90);
						if v91 {
							v96 = idc6ced3f5c43f40c(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v90, v28, and_r((lo::<1, 2>(a1)), splat(15u32 as u32)));
							v98 = bsl_r(v90, ne64(v96, splat64(0u64 as u64)), v88);
							v101 = v98;
							break 'b16;
						} else {
							v101 = v88;
							break 'b16;
						}
					}
					v102 = v101;
					v103 = and_r(v55, v102);
					v104 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), v53);
					v105 = orr_r(v54, v103);
					v106 = bic_r(v55, v105);
					v107 = any(&v106);
					if v107 {
						'b21: {
							if v32 {
								v115 = 0u32;
								break 'b21;
							} else {
								v113 = (((v33.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v115 = v113;
								break 'b21;
							}
						}
						(v117, v118, v119, v120, v121, v122) = (v106, splat(0u32 as u32), splat(v22 as u32), splat(v13 as u32), v105, v104);
						'l22: loop {
							'b27: {
								v123 = any(&v117);
								if v123 {
									v131 = clt_r(v118, splat(v115 as u32));
									v132 = and_r(v117, v131);
									v133 = any(&v132);
									if v133 {
										'b30: {
											v136 = (words1(v118)[first(&v132)] as u32);
											v137 = ic1941d70578c9e0d(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v132, a0, v136);
											v139 = (((v137.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
											v141 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
											v142 = (v141 == 2u32);
											if v142 {
												v149 = splat(if v142 { u32::MAX } else { 0 });
												break 'b30;
											} else {
												v147 = bsl_r(v132, splat(if ((v141 == 3u32)) { u32::MAX } else { 0 }), splat(if v142 { u32::MAX } else { 0 }));
												v149 = v147;
												break 'b30;
											}
										}
										'b33: {
											v150 = v149;
											v151 = and_r(v132, v150);
											v152 = bic_r(v132, v150);
											v155 = bsl_r(v151, and_r(cge_r(splat(v139 as u32), a2), splat(1)), v119);
											v156 = (v141 == 0u32);
											if v156 {
												v159 = bsl_r(v152, ceq_r(splat(v139 as u32), a2), splat(if v156 { u32::MAX } else { 0 }));
												v162 = v159;
												break 'b33;
											} else {
												v162 = splat(if v156 { u32::MAX } else { 0 });
												break 'b33;
											}
										}
										v164 = bsl_r(v152, and_r(v162, splat(1)), v155);
										v165 = cne_r(v164, R([vdupq_n_u32(0); 1]));
										(v167, v168, v169, v170) = (v132, splat(0u32 as u32), v165, v120);
										'l34: loop {
											'b39: {
												v171 = any(&v167);
												if v171 {
													v185 = and_r(clt_r(v168, a2), v169);
													v186 = and_r(v167, v185);
													v187 = any(&v186);
													if v187 {
														v190 = v137.wrapping_add(8u64);
														v191 = mul_r(splat(2u32 as u32), v168);
														v194 = ld_u16((0u64.wrapping_add((v190 as u64))) as *const u8, ix_on(v186, v191), 1);
														v196 = bsl_r(v186, v194, v170);
														v203 = bsl_r(v186, ceq_r(v196, and_r((lo::<1, 2>(shrv64(a1, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v168), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v169);
														v204 = bic_r(v186, v121);
														v205 = any(&v204);
														if v205 {
															v209 = bsl_r(v204, add_r(v168, splat(1u32 as u32)), v168);
															(v167, v168, v169, v170) = (v204, v209, v203, v196);
															continue 'l34;
														} else {
															(v173, v174) = (v203, v196);
															break 'b39;
														}
													} else {
														(v173, v174) = (v169, v170);
														break 'b39;
													}
												} else {
													(v173, v174) = (v169, v170);
													break 'b39;
												}
											}
											v175 = bic_r(v132, v121);
											v176 = v173;
											v177 = and_r(v175, v176);
											v178 = bsl_r(v177, splat(if true { u32::MAX } else { 0 }), v122);
											v179 = orr_r(v121, v177);
											v180 = bic_r(v132, v179);
											v181 = any(&v180);
											if v181 {
												v213 = bsl_r(v180, add_r(v118, splat(1u32 as u32)), v118);
												(v117, v118, v119, v120, v121, v122) = (v180, v213, v164, v174, v179, v178);
												continue 'l22;
											} else {
												(v125, v126) = (v179, v178);
												break 'b27;
											}
										}
									} else {
										(v125, v126) = (v121, v122);
										break 'b27;
									}
								} else {
									(v125, v126) = (v121, v122);
									break 'b27;
								}
							}
							v127 = bic_r(v106, v125);
							v128 = bsl_r(v127, splat(if false { u32::MAX } else { 0 }), v126);
							v43 = v128;
							break 'b4;
						}
					} else {
						v43 = v104;
						break 'b4;
					}
				} else {
					v43 = v53;
					break 'b4;
				}
			}
		} else {
			v43 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v43;
}

/// `clif_rows_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ef08973f976084a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v46: bool;
	let mut v56: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	'b5: {
		v3 = k;
		v12 = add_r(a1, splat(4u32 as u32));
		v15 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v12), 1);
		v16 = add_r(a1, splat(20u32 as u32));
		v19 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v16), 1);
		v21 = and_r(clt_r(a2, v15), splat(1));
		v28 = cne_r(and_r(and_r(v21, and_r(clt_r(splat(a3 as u32), v19), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
		v29 = and_r(v3, v28);
		v30 = bic_r(v3, v28);
		v31 = any(&v29);
		if v31 {
			'b6: {
				v33 = ib4f229a510a30cc4(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, a0, a1, a2, a3);
				v34 = bsl_r(v29, v33, splat(0u32 as u32));
				v35 = i93e654400e83ef09(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, a0, a1, a3);
				v39 = cne_r(and_r(ceq_r(v35, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v40 = and_r(v29, v39);
				v41 = bic_r(v29, v39);
				v42 = any(&v40);
				if v42 {
					v48 = lo::<1, 2>(a4);
					v49 = cat_w(v34, R([vdupq_n_u32(0); 1]));
					ie0fe530915cb73a6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v40, a0, v49, cat_w(v48, R([vdupq_n_u32(0); 1])));
					v52 = bsl_r(v40, splat(1u32 as u32), splat(0u32 as u32));
					v55 = v52;
					break 'b6;
				} else {
					v55 = splat(0u32 as u32);
					break 'b6;
				}
			}
			'b12: {
				v56 = any(&v41);
				if v56 {
					ia60904daa27aeb85(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v41, a0, cat_w(v34, R([vdupq_n_u32(0); 1])), a4);
					v60 = bsl_r(v41, splat(1u32 as u32), v55);
					v63 = v60;
					break 'b12;
				} else {
					v63 = v55;
					break 'b12;
				}
			}
			v64 = bsl_r(v29, v63, splat(0u32 as u32));
			v45 = v64;
			break 'b5;
		} else {
			v45 = splat(0u32 as u32);
			break 'b5;
		}
	}
	'b11: {
		v46 = any(&v30);
		if v46 {
			v68 = i5bbf7ee7d3712829(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v30, a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), 1u32);
			v69 = bsl_r(v30, splat(0u32 as u32), v45);
			v72 = v69;
			break 'b11;
		} else {
			v72 = v45;
			break 'b11;
		}
	}
	return v72;
}

/// `plan_order_patterns_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f02d23e0d3db0b7(cx: Cx) {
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
	i3e78c4c39378c7dc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `chains_names_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f1689f9f41827fb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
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
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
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
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words1(v141)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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

/// `merge_sort_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f1962987cb7a453(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: bool;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 216);
		v11 = fla(cx.fp as u64 + 14336, 216);
		i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, a1, a2, false);
		v13 = fla(cx.fp as u64 + 46592, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46592), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v16 = fla(cx.fp as u64 + 21248, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7636, 216);
		v21 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v22 = fla(cx.fp as u64 + 23296, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 29696, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29696), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 29696, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29696), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v38 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v37);
	v39 = i48732b765aa0a943(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v10, v16, a5);
	v40 = fla(cx.fp as u64 + 7616, 216);
	v41 = ld_u64(((cx.fp as u64 + 7616)) as *const u8, iota(0), 216);
	v43 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v44 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v43);
	v46 = (((a2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = v38.wrapping_add(432u64);
	v48 = (((cx.fp as u64 + 7616).wrapping_add(first(&v3) as u64 * 216)) as *const u64).read_unaligned();
	v49 = i1cca6f2e0e0ce44c(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v48, v44, v46, v47);
	return v39;
}

/// `consolidate_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f38442a72f23f2f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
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
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = i82b0f7603a269bc6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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

/// `rl_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f4fb58d71d2573b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v10: i64;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: u32;
	let mut v52: R<2>;
	let mut v54: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v97: R<2>;
	'b5: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = (l64(a0)[first(&v1)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = i6956365a51d6442f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
				v33 = cne_r(v31, splat(4294967295u32 as u32));
				v34 = and_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v34, a0, a3, a4, v31);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v8, splat64(v10 as u64));
					break 'b6;
				}
			}
			v46 = bic_r(v1, v44);
			v47 = any(&v46);
			if v47 {
				'b12: {
					if v47 {
						v51 = 0u32;
						'l11: loop {
							v52 = fla(cx.fp as u64 + 7168, 32);
							v54 = ((v51 as u64)).wrapping_mul(8u64);
							v55 = add64(v52, splat64(v54 as u64));
							v57 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v46, a0, a3, a4, splat(11u32.wrapping_add(v51) as u32));
							{ let i = words1(iota(0)); stj_u64(v46, v57, |j| (((cx.fp as u64 + 7168).wrapping_add((v54 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
							if v47 {
								v80 = v51.wrapping_add(1u32);
								if v47 {
									if ((v80 < 4u32)) {
										v51 = v80;
										continue 'l11;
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
				}
				v66 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v46);
				v67 = fla(cx.fp as u64 + 7168, 32);
				v68 = fla(cx.fp as u64 + 8192, 12);
				v69 = i715379d6aaa63d9b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v46, a0, v66, v67, v68);
				v71 = ceq_r(v69, R([vdupq_n_u32(0); 1]));
				v72 = and_r(v46, v71);
				v73 = bsl_w(v72, splat64((0i64 as i64) as u64), v45);
				v74 = orr_r(v44, v72);
				v75 = bic_r(v46, v74);
				v76 = any(&v75);
				if v76 {
					v88 = ld_u32(((cx.fp as u64 + 8192)) as *const u8, iota(0), 12);
					v89 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v75, a0, v88);
					v90 = fla(cx.fp as u64 + 8196, 12);
					v91 = ld_u32(((cx.fp as u64 + 8196)) as *const u8, iota(0), 12);
					v95 = lda_u32(add64(v89, cat_w(add_r(v91, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v75);
					v97 = bsl_w(v75, cat_w(v95, R([vdupq_n_u32(0); 1])), v73);
					v39 = v97;
					break 'b5;
				} else {
					v39 = v73;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i7bae118927eef72c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `phase_ranges`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f71e30b204517f6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v3: R<1>;
	let mut v14: i64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v41: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: i64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v108: R<1>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<2>;
	let mut v84: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v133: R<1>;
	v3 = k;
	v14 = 0i64;
	v20 = (((a1 as u64)) as *const u64).read_unaligned();
	v22 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v23 = (cx.fp as u64 + 3584);
	{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v3)] as *const u8, (v23 as u64) as *mut u8, 288); }
	(v26, v27, v28, v29) = (v3, a3, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v30 = any(&v26);
			if v30 {
				v41 = v23.wrapping_add(12u64);
				v43 = mul64(cat_w(v28, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v44 = add64(splat64(v41 as u64), v43);
				v45 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v26, v28), 4);
				v47 = cge_r(v27, v45);
				v48 = and_r(v26, v47);
				v49 = any(&v48);
				if v49 {
					v52 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v48, v28), 4);
					v53 = v23.wrapping_add(24u64);
					v55 = ld_u32((0u64.wrapping_add((v53 as u64))) as *const u8, ix_on(v48, v28), 4);
					v58 = bsl_r(v48, add_r(v29, mul_r(v52, v55)), v29);
					v59 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v48, v28), 4);
					v61 = bsl_r(v48, sub_r(v27, v59), v27);
					v63 = bsl_r(v48, add_r(v28, splat(1u32 as u32)), v28);
					(v26, v27, v28, v29) = (v48, v61, v63, v58);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v32 = v23.wrapping_add(24u64);
		v34 = mul64(cat_w(v28, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v35 = add64(splat64(v32 as u64), v34);
		v36 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v3, v28), 4);
		v38 = add_r(v29, mul_r(v27, v36));
		v39 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(v66, v67, v68, v69, v70, v71) = (v3, splat(0u32 as u32), splat64((9223372036854775807i64 as i64) as u64), splat64(v14 as u64), splat64(v39 as u64), splat64(v14 as u64));
		'l7: loop {
			'b12: {
				v72 = any(&v66);
				if v72 {
					v99 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v66, v28), 4);
					v101 = clt_r(v67, v99);
					v102 = and_r(v66, v101);
					v103 = any(&v102);
					if v103 {
						v108 = add_r(splat(v22 as u32), mul_r(splat(16u32 as u32), add_r(v38, v67)));
						v111 = ld_u64((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v102, v108), 1);
						v112 = add_r(v108, splat(8u32 as u32));
						v115 = ld_u64((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v102, v112), 1);
						v117 = lt64s(v111, v68);
						v118 = and_r(v102, v117);
						v119 = bic_r(v102, v117);
						v121 = bsl_w(v119, v68, bsl_w(v118, v111, v69));
						v122 = bsl_w(v102, v121, v68);
						v124 = lt64s(v70, v115);
						v125 = and_r(v102, v124);
						v126 = bic_r(v102, v124);
						v128 = bsl_w(v126, v70, bsl_w(v125, v115, v71));
						v129 = bsl_w(v102, v128, v70);
						if v103 {
							v133 = bsl_r(v102, add_r(v67, splat(1u32 as u32)), v67);
							(v66, v67, v68, v69, v70, v71) = (v102, v133, v122, v121, v129, v128);
							continue 'l7;
						} else {
							(v74, v75) = (v122, v129);
							break 'b12;
						}
					} else {
						(v74, v75) = (v68, v70);
						break 'b12;
					}
				} else {
					(v74, v75) = (v68, v70);
					break 'b12;
				}
			}
			v77 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v3, v28), 4);
			v78 = add_r(v77, splat(120u32 as u32));
			v81 = cat_w(and_r(v78, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v78), 1);
			v88 = lo::<1, 2>(add64(v81, mul64(sx64(v84), splat64((8i64 as i64) as u64))));
			v90 = add_r(v88, mul_r(splat(16u32 as u32), v27));
			{ let i = words1(v90); stj_u64(v3, v74, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v94 = add_r(v90, splat(8u32 as u32));
			{ let i = words1(v94); stj_u64(v3, v75, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	}
}

/// `po_group_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f831eb46d389695(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v13: u64;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v252: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v227: u32;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v119: R<1>;
	let mut v134: R<2>;
	let mut v136: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	'b5: {
		v4 = k;
		v10 = 0u32;
		v13 = 0u64;
		v18 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v19 = icfa02f9be4e3df1b(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v20 = i356d17aa216ab58f(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v21 = v20;
		v22 = and_r(v4, v21);
		v23 = bic_r(v4, v22);
		v24 = any(&v23);
		if v24 {
			'b8: {
				v28 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(a2, R([vdupq_n_u32(0); 1]))), splat(63))));
				if v24 {
					if ((0u32 < v18)) {
						(v33, v34, v35, v36, v37, v38) = (0u32, splat(v10 as u32), a4, splat64(0u64 as u64), splat64(v13 as u64), splat(0u32 as u32));
						'l9: loop {
							'b16: {
								v39 = fla(cx.fp as u64 + 11264, 4);
								{ let i = words1(iota(0)); stj_u32(v23, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 11264)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v41 = fla(cx.fp as u64 + 11520, 4);
								{ let i = words1(iota(0)); stj_u32(v23, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 11520)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v43 = fla(cx.fp as u64 + 11776, 4);
								{ let i = words1(iota(0)); stj_u32(v23, splat(0u32 as u32), |j| (((cx.fp as u64 + 11776)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v45 = ceq_r(splat(v33 as u32), a2);
								v46 = (v33 as u64);
								v50 = orr_r(v45, ne64(and_r(shr64(a3, (v46 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
								v51 = v50;
								v52 = bic_r(v23, v51);
								v53 = any(&v52);
								if v53 {
									v64 = i1f3593ede9aeb62a(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v52, a0, a1, v33);
									v66 = bsl_r(v52, ceq_r(v64, R([vdupq_n_u32(0); 1])), v50);
									v69 = v66;
									break 'b16;
								} else {
									v69 = v50;
									break 'b16;
								}
							}
							'b20: {
								v70 = v69;
								v71 = bic_r(v23, v70);
								v72 = any(&v71);
								if v72 {
									v74 = if6401c1093a3d211(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v71, a0, a1, v33);
									v75 = bsl_r(v71, v74, v69);
									v78 = v75;
									break 'b20;
								} else {
									v78 = v69;
									break 'b20;
								}
							}
							'b23: {
								v79 = v78;
								v80 = bic_r(v23, v79);
								v81 = any(&v80);
								if v81 {
									v83 = icc1cf87ac40175fa(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v80, splat64(a0 as u64), splat64(a1 as u64), splat(v33 as u32), v39, v41);
									v85 = bsl_r(v80, ceq_r(v83, splat(4294967295u32 as u32)), v78);
									v88 = v85;
									break 'b23;
								} else {
									v88 = v78;
									break 'b23;
								}
							}
							'b28: {
								v89 = v88;
								v90 = and_r(v23, v89);
								v91 = bic_r(v23, v90);
								v92 = bic_r(v91, v22);
								v93 = any(&v92);
								if v93 {
									v95 = i513eb84b1df6746f(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v92, splat64(a0 as u64), splat64(a1 as u64), splat(v33 as u32), v28, v43);
									v96 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11776)) as *const u32).add(8 * r))));
									v98 = ceq_r(v96, splat(0u32 as u32));
									v99 = and_r(v92, v98);
									v100 = orr_r(v90, v99);
									v101 = bic_r(v92, v100);
									v102 = bic_r(v101, v22);
									v103 = any(&v102);
									if v103 {
										(v114, v115, v116) = (v102, splat(0u32 as u32), splat(0u32 as u32));
										'l29: loop {
											'b38: {
												v117 = any(&v114);
												if v117 {
													v129 = clt_r(v115, v19);
													v130 = and_r(v114, v129);
													v131 = any(&v130);
													if v131 {
														'b45: {
															v134 = fla(cx.fp as u64 + 12544, 8);
															{ let i = words1(iota(0)); stj_u64(v130, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 12544)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v136 = (words1(v115)[first(&v130)] as u32);
															v137 = i70bdbe00a8329543(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v130, splat64(a0 as u64), splat64(a1 as u64), a2, v136, v134);
															v138 = ceq_r(v137, splat(1u32 as u32));
															v139 = v138;
															v140 = and_r(v130, v139);
															v141 = any(&v140);
															if v141 {
																v144 = ld64n((cx.fp as u64 + 12544) as u64);
																v145 = i5ea4a850c92ef15f(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v140, a0, a1, v144, a3);
																v147 = bsl_r(v140, ceq_r(v145, R([vdupq_n_u32(0); 1])), v138);
																v150 = v147;
																break 'b45;
															} else {
																v150 = v138;
																break 'b45;
															}
														}
														'b52: {
															v151 = v150;
															v152 = and_r(v130, v151);
															v153 = any(&v152);
															if v153 {
																v155 = ld64n((cx.fp as u64 + 12544) as u64);
																v156 = ie74e91759fa414b8(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v152, a0, a1, v33, v155);
																v158 = bsl_r(v152, ceq_r(v156, R([vdupq_n_u32(0); 1])), v150);
																v161 = v158;
																break 'b52;
															} else {
																v161 = v150;
																break 'b52;
															}
														}
														v162 = v161;
														v163 = and_r(v130, v162);
														v164 = bsl_r(v163, splat(1u32 as u32), v116);
														v165 = bic_r(v130, v22);
														v166 = any(&v165);
														if v166 {
															v169 = bsl_r(v165, add_r(v115, splat(1u32 as u32)), v115);
															(v114, v115, v116) = (v165, v169, v164);
															continue 'l29;
														} else {
															v119 = v164;
															break 'b38;
														}
													} else {
														v119 = v116;
														break 'b38;
													}
												} else {
													v119 = v116;
													break 'b38;
												}
											}
											v121 = cne_r(v119, splat(0u32 as u32));
											v122 = and_r(v102, v121);
											v123 = orr_r(v100, v122);
											v124 = bic_r(v102, v123);
											v125 = bic_r(v124, v22);
											v126 = any(&v125);
											if v126 {
												v172 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11520)) as *const u32).add(8 * r))));
												v174 = cne_r(v172, splat(4294967295u32 as u32));
												v175 = and_r(v125, v174);
												v176 = bic_r(v125, v174);
												v177 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11520)) as *const u32).add(8 * r))));
												v178 = bsl_r(v175, v177, v34);
												v179 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11264)) as *const u32).add(8 * r))));
												v180 = bsl_r(v176, v179, v178);
												v182 = ceq_r(v180, splat(4294967295u32 as u32));
												v183 = and_r(v125, v182);
												v184 = orr_r(v123, v183);
												v185 = bic_r(v125, v184);
												v186 = bic_r(v185, v22);
												v187 = any(&v186);
												if v187 {
													v190 = i513eb84b1df6746f(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v186, splat64(a0 as u64), splat64(a1 as u64), splat(v33 as u32), a3, v43);
													v192 = ceq_r(v190, splat(0u32 as u32));
													v193 = and_r(v186, v192);
													v194 = orr_r(v184, v193);
													v195 = bic_r(v186, v194);
													v196 = bic_r(v195, v22);
													v197 = any(&v196);
													if v197 {
														v200 = fla(cx.fp as u64 + 12800, 4);
														{ let i = words1(iota(0)); stj_u32(v196, splat(0u32 as u32), |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v202 = fla(cx.fp as u64 + 13056, 4);
														{ let i = words1(iota(0)); stj_u32(v196, splat(0u32 as u32), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v204 = fla(cx.fp as u64 + 13312, 8);
														{ let i = words1(iota(0)); stj_u64(v196, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v206 = i3055e95bf0d908a1(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v196, a0, a1, v33);
														v207 = i8e9b3ea99df132b5(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v196, v206, v190, v200);
														v208 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12800)) as *const u32).add(8 * r))));
														v209 = id32d7ae4e3b89ce0(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v196, splat64(a0 as u64), v180, v207, v208, v204);
														v210 = ia0be500b7b894a65(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v196, a0, v180, 0u64, 0u32);
														v211 = ib8711c2b2885aa93(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v196, splat64(a0 as u64), splat64(a1 as u64), splat(v33 as u32), v180, v190, v210, v202);
														v213 = lt64(v211, v35);
														v214 = and_r(v196, v213);
														v215 = bsl_w(v214, v211, v35);
														v216 = add64(v36, v209);
														v218 = lt64(v216, v36);
														v219 = and_r(v196, v218);
														v220 = bic_r(v196, v218);
														v222 = bsl_w(v220, v216, bsl_w(v219, splat64(18446744073709551615u64 as u64), v37));
														v223 = bsl_w(v196, v222, v36);
														v224 = bsl_r(v196, splat(1u32 as u32), v38);
														(v106, v107, v108, v109, v110) = (v180, v215, v223, v222, v224);
														break 'b28;
													} else {
														(v106, v107, v108, v109, v110) = (v180, v35, v36, v37, v38);
														break 'b28;
													}
												} else {
													(v106, v107, v108, v109, v110) = (v180, v35, v36, v37, v38);
													break 'b28;
												}
											} else {
												(v106, v107, v108, v109, v110) = (v34, v35, v36, v37, v38);
												break 'b28;
											}
										}
									} else {
										(v106, v107, v108, v109, v110) = (v34, v35, v36, v37, v38);
										break 'b28;
									}
								} else {
									(v106, v107, v108, v109, v110) = (v34, v35, v36, v37, v38);
									break 'b28;
								}
							}
							if v24 {
								v227 = v33.wrapping_add(1u32);
								if v24 {
									if ((v227 < v18)) {
										(v33, v34, v35, v36, v37, v38) = (v227, v106, v107, v108, v109, v110);
										continue 'l9;
									} else {
										(v55, v56, v57) = (v110, v107, v108);
										break 'b8;
									}
								} else {
									(v55, v56, v57) = (v110, v107, v108);
									break 'b8;
								}
							} else {
								(v55, v56, v57) = (v110, v107, v108);
								break 'b8;
							}
						}
					} else {
						(v55, v56, v57) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
						break 'b8;
					}
				} else {
					(v55, v56, v57) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
					break 'b8;
				}
			}
			if v24 {
				'b17: {
					v236 = cne_r(v55, splat(0u32 as u32));
					v237 = and_r(v23, v236);
					v238 = bic_r(v23, v236);
					v239 = any(&v237);
					if v239 {
						v242 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v237, v57, 65536u64);
						v243 = add64(v56, v242);
						v245 = lt64(v243, v56);
						v246 = bic_r(v237, v245);
						v247 = bsl_w(v246, v243, splat64(18446744073709551615u64 as u64));
						v250 = v247;
						break 'b17;
					} else {
						v250 = splat64(v13 as u64);
						break 'b17;
					}
				}
				v252 = bsl_w(v23, bsl_w(v238, splat64(18446744073709551615u64 as u64), v250), splat64(18446744073709551615u64 as u64));
				v31 = v252;
				break 'b5;
			} else {
				v31 = splat64(18446744073709551615u64 as u64);
				break 'b5;
			}
		} else {
			v31 = splat64(18446744073709551615u64 as u64);
			break 'b5;
		}
	}
	return v31;
}

/// `ungiven_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fa996a2a426deca(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<2>, a4: u32, a5: R<2>, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v16: i32;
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
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v74: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v101: R<1>;
	let mut v116: bool;
	let mut v112: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v118: R<1>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v126: R<2>;
	let mut v127: i32;
	let mut v144: R<1>;
	'b5: {
		v4 = k;
		v16 = 0i32;
		v18 = (l64(a0)[first(&v4)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = (l64(a3)[first(&v4)] as u64);
		v24 = eq64(a3, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a5)[first(&v4)] as u64);
		v29 = eq64(a5, splat64(v27 as u64));
		v30 = bic_r(v4, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			v34 = if95ffba7cba35ed2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v4, a0, splat(a1 as u32), a2);
			v36 = ceq_r(v34, R([vdupq_n_u32(0); 1]));
			v37 = and_r(v4, v36);
			v38 = bic_r(v4, v37);
			v39 = any(&v38);
			if v39 {
				v46 = lda_u32(add64(a3, splat64(336u64 as u64)), v38);
				v48 = lda_u32(add64(a3, splat64(332u64 as u64)), v38);
				v50 = clt_r(v46, v48);
				v51 = bic_r(v38, v50);
				v52 = bsl_r(v51, v48, v46);
				(v55, v56, v57, v58, v59) = (v38, splat(0u32 as u32), splat(v16 as u32), splat(0u32 as u32), v37);
				'l6: loop {
					'b11: {
						v60 = any(&v55);
						if v60 {
							v68 = clt_r(v56, v52);
							v69 = and_r(v55, v68);
							v70 = any(&v69);
							if v70 {
								'b16: {
									v74 = lda_u64(add64(a3, splat64(600u64 as u64)), v69);
									v80 = lda_u32(add64(a3, add64(v74, cat_w(mul_r(splat(4u32 as u32), v56), R([vdupq_n_u32(0); 1])))), v69);
									v81 = bsl_r(v69, v80, v57);
									v82 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v81.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v83 = v82;
									v84 = and_r(v69, v83);
									v85 = any(&v84);
									if v85 {
										v88 = ide6e963de5a95280(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v84, a0, a1, a2, a3, v56, a4);
										v89 = bsl_r(v84, v88, v82);
										v92 = v89;
										break 'b16;
									} else {
										v92 = v82;
										break 'b16;
									}
								}
								v93 = v92;
								v94 = and_r(v69, v93);
								v95 = bsl_r(v94, splat(0u32 as u32), v58);
								v96 = orr_r(v59, v94);
								v97 = bic_r(v69, v96);
								v98 = any(&v97);
								if v98 {
									v101 = bsl_r(v97, add_r(v56, splat(1u32 as u32)), v56);
									(v55, v56, v57, v58, v59) = (v97, v101, v81, v95, v96);
									continue 'l6;
								} else {
									(v62, v63) = (v96, v95);
									break 'b11;
								}
							} else {
								(v62, v63) = (v59, v58);
								break 'b11;
							}
						} else {
							(v62, v63) = (v59, v58);
							break 'b11;
						}
					}
					v64 = bic_r(v38, v62);
					v65 = any(&v64);
					if v65 {
						'b22: {
							v105 = ne64(a5, splat64(0u64 as u64));
							v106 = and_r(v64, v105);
							v107 = any(&v106);
							if v107 {
								(v114, v115) = (v106, splat(0u32 as u32));
								'l21: loop {
									'b27: {
										v116 = any(&v114);
										if v116 {
											v132 = clt_r(v115, splat(a4 as u32));
											v133 = and_r(v114, v132);
											v134 = any(&v133);
											if v134 {
												v137 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v133, a0, splat(a1 as u32), a2, v115);
												ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v133, a5, a6, v115, v137);
												v139 = bic_r(v133, v62);
												v140 = any(&v139);
												if v140 {
													v144 = bsl_r(v139, add_r(v115, splat(1u32 as u32)), v115);
													(v114, v115) = (v139, v144);
													continue 'l21;
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
									v118 = bic_r(v106, v62);
									v119 = ((-1i64 as i32) as u32);
									v121 = lda_u64(add64(a5, splat64(600u64 as u64)), v118);
									v126 = add64(a5, add64(v121, cat_w(mul_r(splat(4u32 as u32), a6), R([vdupq_n_u32(0); 1]))));
									v127 = (v119 as i32);
									sta_u32(v126, v118, splat(v127 as u32));
									i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v118, a5, a6, splat(v127 as u32));
									break 'b22;
								}
							} else {
								break 'b22;
							}
						}
						v112 = bsl_r(v64, splat(1u32 as u32), v63);
						v43 = v112;
						break 'b5;
					} else {
						v43 = v63;
						break 'b5;
					}
				}
			} else {
				v43 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v41 = i8968b7c0de36aa5d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v18, a1, a2, v22, a4, v27, a6);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `wv_group_work`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fddafa84c1aa18d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: u64;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: u64;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: u64;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: u64;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v105: R<2>;
	let mut v109: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a1)[first(&v1)] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = (l64(a2)[first(&v1)] as u64);
		v25 = eq64(a2, splat64(v23 as u64));
		v26 = bic_r(v1, v25);
		v27 = orr_r(v22, v26);
		v28 = (l64(a3)[first(&v1)] as u64);
		v30 = eq64(a3, splat64(v28 as u64));
		v31 = bic_r(v1, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a4)[first(&v1)] as u64);
		v35 = eq64(a4, splat64(v33 as u64));
		v36 = bic_r(v1, v35);
		v37 = orr_r(v32, v36);
		v38 = any(&v37);
		if v38 {
			'b6: {
				v42 = lda_u32(add64(a1, cat_w(a6, R([vdupq_n_u32(0); 1]))), v1);
				v43 = cne_r(v42, splat(2u32 as u32));
				v44 = v43;
				v45 = bic_r(v1, v44);
				v46 = any(&v45);
				if v46 {
					v53 = lda_u32(add64(a4, splat64(324u64 as u64)), v45);
					v60 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v53, a5), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v45);
					v61 = i5d834b8bb1a14319(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v45, a1, v60);
					v63 = bsl_r(v45, ceq_r(v61, splat(0u32 as u32)), v43);
					v66 = v63;
					break 'b6;
				} else {
					v66 = v43;
					break 'b6;
				}
			}
			v67 = v66;
			v68 = and_r(v1, v67);
			v69 = bic_r(v1, v68);
			v70 = any(&v69);
			if v70 {
				'b11: {
					v72 = fla(cx.fp as u64 + 8448, 4);
					{ let i = words1(iota(0)); stj_u32(v69, splat(0u32 as u32), |j| (((cx.fp as u64 + 8448)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v74 = fla(cx.fp as u64 + 8704, 4);
					{ let i = words1(iota(0)); stj_u32(v69, splat(0u32 as u32), |j| (((cx.fp as u64 + 8704)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v76 = fla(cx.fp as u64 + 9216, 280);
					v77 = (l64(a0)[first(&v69)] as u64);
					v79 = eq64(a0, splat64(v77 as u64));
					v80 = bic_r(v69, v79);
					v81 = (l64(a1)[first(&v69)] as u64);
					v83 = eq64(a1, splat64(v81 as u64));
					v84 = bic_r(v69, v83);
					v85 = orr_r(v80, v84);
					v86 = (l64(a2)[first(&v69)] as u64);
					v88 = eq64(a2, splat64(v86 as u64));
					v89 = bic_r(v69, v88);
					v90 = orr_r(v85, v89);
					v91 = (l64(a4)[first(&v69)] as u64);
					v93 = eq64(a4, splat64(v91 as u64));
					v94 = bic_r(v69, v93);
					v95 = orr_r(v90, v94);
					v96 = (l64(a3)[first(&v69)] as u64);
					v98 = eq64(a3, splat64(v96 as u64));
					v99 = bic_r(v69, v98);
					v100 = orr_r(v95, v99);
					v101 = any(&v100);
					if v101 {
						i09a80e36369e292b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v69, a0, a1, a2, a4, a5, a3);
						v105 = fla(cx.fp as u64 + 36352, 280);
						cpy(at((cx.fp as u64 + 9216), iota(0), 280), at((cx.fp as u64 + 36352), iota(0), 280), &v69, 280);
						break 'b11;
					} else {
						i0114e1d132db2539(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v69, v77, v81, v86, v91, a5, v96);
						v109 = fla(cx.fp as u64 + 36352, 280);
						cpy(at((cx.fp as u64 + 9216), iota(0), 280), at((cx.fp as u64 + 36352), iota(0), 280), &v69, 280);
						break 'b11;
					}
				}
				v112 = idb4fd790d2126a31(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v69, v76, a6, v72, v74);
				v113 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 8704)) as *const u32).add(8 * r))));
				v115 = cne_r(v112, splat(4294967295u32 as u32));
				v116 = and_r(v69, v115);
				v117 = bic_r(v69, v115);
				v118 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 8448)) as *const u32).add(8 * r))));
				v121 = bsl_r(v69, add_r(v113, bsl_r(v117, splat(0u32 as u32), v118)), splat(0u32 as u32));
				v50 = v121;
				break 'b5;
			} else {
				v50 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v48 = i019a86a1702d1315(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, v18, v23, v28, v33, a5, a6);
			v50 = v48;
			break 'b5;
		}
	}
	return v50;
}

/// `kept_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fe90530287ef413(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: R<1>, a6: u64, a7: u32, a8: u64, a9: u32, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v36: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v55: R<1>;
	let mut v59: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v61: u32;
	let mut v66: R<1>;
	let mut v68: u64;
	let mut v69: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v82: u32;
	let mut v102: R<1>;
	let mut v109: R<1>;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = fla(cx.fp as u64 + 8192, 368);
	v24 = fla(cx.fp as u64 + 19968, 368);
	i21044f4f82631d4c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, a0, v22, a2, a4);
	v26 = fla(cx.fp as u64 + 63488, 368);
	cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v2, 368);
	cpy(at((cx.fp as u64 + 8192), iota(0), 368), at((cx.fp as u64 + 19968), iota(0), 368), &v2, 368);
	v29 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, v23);
	(v31, v32, v33) = (v2, v29, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v34 = any(&v31);
			if v34 {
				v39 = cne_r(v32, splat(4294967295u32 as u32));
				v40 = and_r(v31, v39);
				v41 = any(&v40);
				if v41 {
					'b11: {
						v44 = if9d40ef1154e0f22(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v40, a0, a1, v32);
						v46 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
						v47 = and_r(v40, v46);
						v48 = bic_r(v40, v47);
						v49 = any(&v48);
						if v49 {
							'b14: {
								if ((a6 != 0u64)) {
									'b19: {
										if v49 {
											if ((0u32 < a3)) {
												v61 = 0u32;
												'l22: loop {
													v62 = add_r(splat(a7 as u32), v33);
													v63 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v48, a0, v22, v32, v61);
													ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v48, splat64(a6 as u64), v62, splat(v61 as u32), v63);
													if v49 {
														v82 = v61.wrapping_add(1u32);
														if v49 {
															if ((v82 < a3)) {
																v61 = v82;
																continue 'l22;
															} else {
																break 'b19;
															}
														} else {
															break 'b19;
														}
													} else {
														break 'b19;
													}
												}
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v66 = add_r(splat(a7 as u32), v33);
									v68 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v69 = mul_r(splat(4u32 as u32), v66);
									{ let i = words1(v69); stj_u32(v48, a5, |j| ((0u64.wrapping_add((v68 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v48, splat64(a6 as u64), v66, a5);
									break 'b14;
								} else {
									break 'b14;
								}
							}
							'b23: {
								v59 = (a8 != 0u64);
								if v59 {
									v92 = bsl_r(v48, ceq_r(a5, splat(a10 as u32)), splat(if v59 { u32::MAX } else { 0 }));
									v95 = v92;
									break 'b23;
								} else {
									v95 = splat(if v59 { u32::MAX } else { 0 });
									break 'b23;
								}
							}
							'b30: {
								v96 = v95;
								v97 = and_r(v48, v96);
								v98 = any(&v97);
								if v98 {
									v102 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(a9 as u32), v33)));
									{ let i = words1(v102); stj_u64(v97, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b30;
								} else {
									break 'b30;
								}
							}
							v109 = bsl_r(v48, add_r(v33, splat(1u32 as u32)), v33);
							v55 = v109;
							break 'b11;
						} else {
							v55 = v33;
							break 'b11;
						}
					}
					if v41 {
						v111 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v40, v23);
						v112 = bsl_r(v40, v111, v32);
						(v31, v32, v33) = (v40, v112, v55);
						continue 'l1;
					} else {
						v36 = v55;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		return v36;
	}
}

