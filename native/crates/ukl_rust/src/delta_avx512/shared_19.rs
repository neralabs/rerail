//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_filter_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39b5cdc45f2f3c9f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 15] as u64);
				v66 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 15] as u64);
								v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `chains_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a660c18465b22e0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: u64;
	let mut v124: u64;
	let mut v127: u32;
	let mut v128: u64;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(44544);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v5, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v5, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v5, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v5, v95);
		v97 = bic_r(v5, v96);
		v98 = any(&v97);
		if v98 {
			v113 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v97, v75, 11u32, cat_w(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), add_r(v78, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
			v115 = ceq_r(v113, R([vdupq_n_u32(0); 1]));
			v116 = and_r(v97, v115);
			v117 = orr_r(v96, v116);
			v118 = bic_r(v97, v117);
			v119 = any(&v118);
			if v119 {
				v122 = (cx.fp as u64).wrapping_add(19968);
				i23d41abef7242429(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v118, v50, v67);
				v124 = (cx.fp as u64).wrapping_add(42496);
				core::ptr::copy((v124 as u64) as *const u8, (v122 as u64) as *mut u8, 216);
				v127 = (((v64.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v118, v50, v127);
				i1c13d6f9a9b9462b(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v118, v122, v128, v78);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `phase_enc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a75605ae3d54e05(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v6: R<1>;
	let mut v20: i64;
	let mut v27: u64;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v153: R<2>;
	let mut v164: R<1>;
	let mut v165: u32;
	let mut v162: R<2>;
	let mut v166: bool;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v174: R<2>;
	let mut v175: u64;
	let mut v176: u64;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: i64;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v229: bool;
	let mut v218: u32;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v231: R<1>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v399: R<1>;
	let mut v400: u32;
	let mut v251: R<2>;
	let mut v252: R<1>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v401: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: u32;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v277: bool;
	let mut v409: R<2>;
	let mut v411: R<2>;
	let mut v412: R<1>;
	let mut v413: R<2>;
	let mut v414: R<1>;
	let mut v420: R<1>;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: u64;
	let mut v426: u64;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: u64;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v481: R<1>;
	let mut v484: R<1>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: u64;
	let mut v296: u64;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v315: u64;
	let mut v316: R<2>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v370: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v393: u32;
	let mut v396: R<1>;
	let mut v493: u32;
	v6 = k;
	v20 = 0i64;
	v27 = 0u64;
	v35 = add64(a0, splat64(336u64 as u64));
	v36 = lda_u32(v35, v6);
	v37 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v36); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v38 = lda_u32(v35, v6);
	v39 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v38); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v40 = add64(a0, splat64(248u64 as u64));
	v42 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v43 = i7ba69dea52244dc6(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v6, v40, v42, v37);
	v45 = ceq_r(v43, splat(0u32 as u32));
	v46 = and_r(v6, v45);
	v47 = bic_r(v6, v46);
	v48 = any(&v47);
	if v48 {
		'b5: {
			v50 = fla((cx.fp as u64).wrapping_add(12544), 32);
			v52 = lda_u32(add64(a0, splat64(320u64 as u64)), v47);
			v54 = ceq_r(v52, splat(2u32 as u32));
			v55 = bic_r(v47, v54);
			v56 = mul_r(v39, splat(128u32 as u32));
			v58 = bsl_r(v55, splat(0u32 as u32), R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v56.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
			v59 = fla((cx.fp as u64).wrapping_add(13568), 32);
			v60 = (l64(v40)[first(&v47) & 15] as u64);
			v62 = eq64(v40, splat64(v60 as u64));
			v63 = bic_r(v47, v62);
			v64 = any(&v63);
			if v64 {
				i7e46ef77fef06670(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v47, v40, v37, splat(0u32 as u32), v58);
				v68 = fla((cx.fp as u64).wrapping_add(42496), 32);
				cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(42496), &v47, 32);
				break 'b5;
			} else {
				i8d65bf26e890cd55(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v47, v60, v37, splat(0u32 as u32), v58);
				v72 = fla((cx.fp as u64).wrapping_add(42496), 32);
				cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(42496), &v47, 32);
				break 'b5;
			}
		}
		'b8: {
			cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13568), &v47, 32);
			v77 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(16u64)) as *const u8, iota(0), 32);
			v79 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(20u64)) as *const u8, iota(0), 32);
			v80 = sub_r(v56, v77);
			v81 = add_r(v80, splat(128u32 as u32));
			v83 = clt_r(v79, v81);
			v84 = bic_r(v47, v83);
			v85 = bsl_r(v84, v81, v79);
			v86 = ceq_r(v43, splat(6u32 as u32));
			v87 = i4820b87cc2218642(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v47, a0, v50, splat(0u32 as u32));
			v88 = fla((cx.fp as u64).wrapping_add(48896), 32);
			cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(12544), &v47, 32);
			v90 = v86;
			v91 = and_r(v47, v90);
			v92 = ld_u32(((cx.fp as u64).wrapping_add(48896)) as *const u8, iota(0), 32);
			v95 = and_r(v86, ceq_r(v92, splat(0u32 as u32)));
			v96 = and_r(v47, v95);
			v97 = bic_r(v47, v95);
			v98 = any(&v96);
			if v98 {
				v100 = fla((cx.fp as u64).wrapping_add(48912), 32);
				v101 = ld_u32(((cx.fp as u64).wrapping_add(48912)) as *const u8, iota(0), 32);
				v103 = ice9a55838fff5537(Cx { fp: cx.fp.wrapping_add(51200), ..cx }, v96, a0, add_r(v101, splat(0u32 as u32)), splat(0u32 as u32));
				v106 = v103;
				break 'b8;
			} else {
				v106 = splat64(v20 as u64);
				break 'b8;
			}
		}
		'b11: {
			v107 = bsl_w(v97, splat64((0i64 as i64) as u64), v106);
			v108 = sub_r(v79, splat(1u32 as u32));
			v109 = i4820b87cc2218642(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v47, a0, v50, v108);
			cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(12544), &v47, 32);
			v111 = ld_u32(((cx.fp as u64).wrapping_add(48896)) as *const u8, iota(0), 32);
			v114 = and_r(v86, ceq_r(v111, splat(0u32 as u32)));
			v115 = and_r(v47, v114);
			v116 = bic_r(v47, v114);
			v117 = any(&v115);
			if v117 {
				v119 = fla((cx.fp as u64).wrapping_add(48912), 32);
				v120 = ld_u32(((cx.fp as u64).wrapping_add(48912)) as *const u8, iota(0), 32);
				v122 = ice9a55838fff5537(Cx { fp: cx.fp.wrapping_add(51200), ..cx }, v115, a0, add_r(v120, v108), splat(0u32 as u32));
				v125 = v122;
				break 'b11;
			} else {
				v125 = splat64(v20 as u64);
				break 'b11;
			}
		}
		'b14: {
			v126 = bsl_w(v116, splat64((0i64 as i64) as u64), v125);
			v127 = cgt_r(v80, splat(0u32 as u32));
			v128 = v127;
			v129 = and_r(v47, v128);
			v130 = bic_r(v47, v128);
			v131 = any(&v129);
			if v131 {
				v134 = i4820b87cc2218642(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v129, a0, v50, sub_r(v80, splat(1u32 as u32)));
				v137 = v134;
				break 'b14;
			} else {
				v137 = splat64(v20 as u64);
				break 'b14;
			}
		}
		'b19: {
			v138 = bsl_w(v130, splat64((0i64 as i64) as u64), v137);
			if v131 {
				'b20: {
					v140 = sub_r(v80, splat(1u32 as u32));
					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(12544), &v129, 32);
					v142 = and_r(v129, v90);
					v143 = ld_u32(((cx.fp as u64).wrapping_add(48896)) as *const u8, iota(0), 32);
					v146 = and_r(v86, ceq_r(v143, splat(0u32 as u32)));
					v147 = and_r(v129, v146);
					v148 = bic_r(v129, v146);
					v149 = any(&v147);
					if v149 {
						v155 = fla((cx.fp as u64).wrapping_add(48912), 32);
						v156 = ld_u32(((cx.fp as u64).wrapping_add(48912)) as *const u8, iota(0), 32);
						v158 = ice9a55838fff5537(Cx { fp: cx.fp.wrapping_add(51200), ..cx }, v147, a0, add_r(v156, v140), splat(0u32 as u32));
						v161 = v158;
						break 'b20;
					} else {
						v161 = splat64(v20 as u64);
						break 'b20;
					}
				}
				v162 = bsl_w(v148, splat64((0i64 as i64) as u64), v161);
				v152 = v162;
				break 'b19;
			} else {
				v152 = splat64(v20 as u64);
				break 'b19;
			}
		}
		v153 = bsl_w(v130, splat64((0i64 as i64) as u64), v152);
		(v164, v165) = (v47, 0u32);
		'l21: loop {
			'b26: {
				v166 = any(&v164);
				if v166 {
					v169 = clt_r(splat(v165 as u32), v43);
					v170 = and_r(v164, v169);
					v171 = any(&v170);
					if v171 {
						v174 = fla((cx.fp as u64).wrapping_add(15360), 48);
						v175 = (v165 as u64);
						v176 = v175.wrapping_mul(8u64);
						v177 = add64(v174, splat64(v176 as u64));
						v178 = ib98cd0dd727bba00(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v170, v165, v87, v107);
						{ let i = words1(iota(0)); stj_u64(v170, v178, |j| (((cx.fp as u64).wrapping_add(15360).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v180 = fla((cx.fp as u64).wrapping_add(16896), 48);
						v181 = add64(v180, splat64(v176 as u64));
						v182 = ld_u64(((cx.fp as u64).wrapping_add(15360).wrapping_add((v176 as u64))) as *const u8, iota(0), 48);
						v183 = ib98cd0dd727bba00(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v170, v165, v109, v126);
						v184 = ic3c4479db953fef4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v170, v182, v183, v79);
						{ let i = words1(iota(0)); stj_u64(v170, v184, |j| (((cx.fp as u64).wrapping_add(16896).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v186 = fla((cx.fp as u64).wrapping_add(18432), 48);
						{ let i = words1(iota(0)); stj_u64(v170, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(18432).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v189 = fla((cx.fp as u64).wrapping_add(19968), 48);
						v190 = add64(v189, splat64(v176 as u64));
						v191 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						{ let i = words1(iota(0)); stj_u64(v170, splat64(v191 as u64), |j| (((cx.fp as u64).wrapping_add(19968).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v193 = fla((cx.fp as u64).wrapping_add(21504), 48);
						v194 = add64(v193, splat64(v176 as u64));
						v195 = ib98cd0dd727bba00(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v170, v165, v138, v153);
						{ let i = words1(iota(0)); stj_u64(v170, v195, |j| (((cx.fp as u64).wrapping_add(21504).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v197 = fla((cx.fp as u64).wrapping_add(23040), 48);
						v198 = add64(v197, splat64(v176 as u64));
						{ let i = words1(iota(0)); stj_u64(v170, splat64(((!0u64)) as u64), |j| (((cx.fp as u64).wrapping_add(23040).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v201 = fla((cx.fp as u64).wrapping_add(26112), 48);
						{ let i = words1(iota(0)); stj_u64(v170, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v204 = fla((cx.fp as u64).wrapping_add(24576), 48);
						{ let i = words1(iota(0)); stj_u64(v170, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(24576).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v207 = fla((cx.fp as u64).wrapping_add(27648), 48);
						{ let i = words1(iota(0)); stj_u64(v170, splat64(v191 as u64), |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v210 = fla((cx.fp as u64).wrapping_add(29184), 24);
						v211 = v175.wrapping_mul(4u64);
						{ let i = words1(iota(0)); stj_u32(v170, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(29184).wrapping_add((v211 as u64))).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v214 = bic_r(v170, v46);
						v215 = any(&v214);
						if v215 {
							v218 = v165.wrapping_add(1u32);
							(v164, v165) = (v214, v218);
							continue 'l21;
						} else {
							(v221, v222, v223, v224, v225, v226, v227, v228) = (v47, v80, splat(if false { u32::MAX } else { 0 }), v127, splat64(v27 as u64), splat64(v20 as u64), splat64(v27 as u64), splat64(v20 as u64));
							break 'b26;
						}
					} else {
						(v221, v222, v223, v224, v225, v226, v227, v228) = (v47, v80, splat(if false { u32::MAX } else { 0 }), v127, splat64(v27 as u64), splat64(v20 as u64), splat64(v27 as u64), splat64(v20 as u64));
						break 'b26;
					}
				} else {
					(v221, v222, v223, v224, v225, v226, v227, v228) = (v47, v80, splat(if false { u32::MAX } else { 0 }), v127, splat64(v27 as u64), splat64(v20 as u64), splat64(v27 as u64), splat64(v20 as u64));
					break 'b26;
				}
			}
			'l26: loop {
				'b33: {
					v229 = any(&v221);
					if v229 {
						v234 = clt_r(v222, v85);
						v235 = and_r(v221, v234);
						v236 = any(&v235);
						if v236 {
							'b37: {
								v239 = i4820b87cc2218642(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v235, a0, v50, v222);
								cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(12544), &v235, 32);
								v241 = and_r(v235, v90);
								v242 = ld_u32(((cx.fp as u64).wrapping_add(48896)) as *const u8, iota(0), 32);
								v245 = and_r(v86, ceq_r(v242, splat(0u32 as u32)));
								v246 = and_r(v235, v245);
								v247 = bic_r(v235, v245);
								v248 = any(&v246);
								if v248 {
									v251 = fla((cx.fp as u64).wrapping_add(48912), 32);
									v252 = ld_u32(((cx.fp as u64).wrapping_add(48912)) as *const u8, iota(0), 32);
									v254 = ice9a55838fff5537(Cx { fp: cx.fp.wrapping_add(51200), ..cx }, v246, a0, add_r(v252, v222), splat(0u32 as u32));
									v257 = v254;
									break 'b37;
								} else {
									v257 = splat64(v20 as u64);
									break 'b37;
								}
							}
							v258 = bsl_w(v247, splat64((0i64 as i64) as u64), v257);
							v259 = v239;
							v262 = sub64(v259, v258);
							v263 = eor_r(v239, v258);
							v269 = bsl_r(v235, orr_r(v223, and_r(v86, lt64s(and_r(v263, eor_r(v239, v262)), splat64((0i64 as i64) as u64)))), v223);
							(v271, v272, v273, v274, v275, v276) = (v235, 0u32, v225, v226, v227, v228);
							'l40: loop {
								'b49: {
									v277 = any(&v271);
									if v277 {
										v288 = clt_r(splat(v272 as u32), v43);
										v289 = and_r(v271, v288);
										v290 = any(&v289);
										if v290 {
											v293 = ib98cd0dd727bba00(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v289, v272, v239, v258);
											v294 = fla((cx.fp as u64).wrapping_add(18432), 48);
											v295 = (v272 as u64);
											v296 = v295.wrapping_mul(8u64);
											v297 = add64(v294, splat64(v296 as u64));
											v298 = ld_u64(((cx.fp as u64).wrapping_add(18432).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											v300 = lt64s(v293, v298);
											v301 = bic_r(v289, v300);
											v302 = ld_u64(((cx.fp as u64).wrapping_add(18432).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v289, bsl_w(v301, v302, v293), |j| (((cx.fp as u64).wrapping_add(18432).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v305 = fla((cx.fp as u64).wrapping_add(19968), 48);
											v306 = add64(v305, splat64(v296 as u64));
											v307 = ld_u64(((cx.fp as u64).wrapping_add(19968).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											v309 = lt64s(v307, v293);
											v310 = bic_r(v289, v309);
											v311 = ld_u64(((cx.fp as u64).wrapping_add(19968).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v289, bsl_w(v310, v311, v293), |j| (((cx.fp as u64).wrapping_add(19968).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v314 = fla((cx.fp as u64).wrapping_add(29184), 24);
											v315 = v295.wrapping_mul(4u64);
											v316 = add64(v314, splat64(v315 as u64));
											v317 = ceq_r(v224, R([vdupq_n_u32(0); 1]));
											v318 = v317;
											v319 = bic_r(v289, v318);
											v320 = fla((cx.fp as u64).wrapping_add(21504), 48);
											v321 = add64(v320, splat64(v296 as u64));
											v322 = ld_u64(((cx.fp as u64).wrapping_add(21504).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											v325 = orr_r(v317, ne64(v293, v322));
											v326 = bic_r(v289, v325);
											v327 = bsl_r(v326, splat(0u32 as u32), splat(1u32 as u32));
											v328 = ld_u32(((cx.fp as u64).wrapping_add(29184).wrapping_add((v315 as u64))) as *const u8, iota(0), 24);
											{ let i = words1(iota(0)); stj_u32(v289, add_r(v328, v327), |j| (((cx.fp as u64).wrapping_add(29184).wrapping_add((v315 as u64))).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
											{ let i = words1(iota(0)); stj_u64(v289, v293, |j| (((cx.fp as u64).wrapping_add(21504).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v332 = fla((cx.fp as u64).wrapping_add(33536), 16);
											v333 = fla((cx.fp as u64).wrapping_add(15360), 48);
											v335 = ld_u64(((cx.fp as u64).wrapping_add(15360).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											v336 = fla((cx.fp as u64).wrapping_add(16896), 48);
											v338 = ld_u64(((cx.fp as u64).wrapping_add(16896).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											v339 = fla((cx.fp as u64).wrapping_add(34048), 16);
											ia301f3f18516370a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v289, v293, v335, v222, v338);
											v341 = fla((cx.fp as u64).wrapping_add(41984), 16);
											cpyb((cx.fp as u64).wrapping_add(34048), (cx.fp as u64).wrapping_add(41984), &v289, 16);
											cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(34048), &v289, 16);
											v344 = fla((cx.fp as u64).wrapping_add(34560), 16);
											v345 = fla((cx.fp as u64).wrapping_add(23040), 48);
											v346 = add64(v345, splat64(v296 as u64));
											v347 = ld_u64(((cx.fp as u64).wrapping_add(23040).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v289, v347, |j| (((cx.fp as u64).wrapping_add(34560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v349 = fla((cx.fp as u64).wrapping_add(34568), 16);
											v350 = fla((cx.fp as u64).wrapping_add(26112), 48);
											v351 = add64(v350, splat64(v296 as u64));
											v352 = ld_u64(((cx.fp as u64).wrapping_add(26112).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v289, v352, |j| (((cx.fp as u64).wrapping_add(34568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v354 = fla((cx.fp as u64).wrapping_add(35072), 16);
											v355 = fla((cx.fp as u64).wrapping_add(24576), 48);
											v356 = add64(v355, splat64(v296 as u64));
											v357 = ld_u64(((cx.fp as u64).wrapping_add(24576).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v289, v357, |j| (((cx.fp as u64).wrapping_add(35072)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v359 = fla((cx.fp as u64).wrapping_add(35080), 16);
											v360 = fla((cx.fp as u64).wrapping_add(27648), 48);
											v361 = add64(v360, splat64(v296 as u64));
											v362 = ld_u64(((cx.fp as u64).wrapping_add(27648).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v289, v362, |j| (((cx.fp as u64).wrapping_add(35080)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v364 = fla((cx.fp as u64).wrapping_add(35584), 16);
											i725414b8295df772(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v289, v344, v332);
											v366 = fla((cx.fp as u64).wrapping_add(38912), 16);
											cpyb((cx.fp as u64).wrapping_add(35584), (cx.fp as u64).wrapping_add(38912), &v289, 16);
											cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(35584), &v289, 16);
											v370 = ld_u64(((cx.fp as u64).wrapping_add(35584).wrapping_add(0u64)) as *const u8, iota(0), 16);
											v372 = ld_u64(((cx.fp as u64).wrapping_add(35584).wrapping_add(8u64)) as *const u8, iota(0), 16);
											v373 = bsl_w(v289, v370, v273);
											v374 = bsl_w(v289, v372, v274);
											v375 = fla((cx.fp as u64).wrapping_add(36096), 16);
											i48c8586407468ada(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v289, v354, v332);
											cpyb((cx.fp as u64).wrapping_add(36096), (cx.fp as u64).wrapping_add(38912), &v289, 16);
											cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(36096), &v289, 16);
											v380 = ld_u64(((cx.fp as u64).wrapping_add(36096).wrapping_add(0u64)) as *const u8, iota(0), 16);
											v382 = ld_u64(((cx.fp as u64).wrapping_add(36096).wrapping_add(8u64)) as *const u8, iota(0), 16);
											v383 = bsl_w(v289, v380, v275);
											v384 = bsl_w(v289, v382, v276);
											{ let i = words1(iota(0)); stj_u64(v289, v373, |j| (((cx.fp as u64).wrapping_add(23040).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											{ let i = words1(iota(0)); stj_u64(v289, v374, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											{ let i = words1(iota(0)); stj_u64(v289, v383, |j| (((cx.fp as u64).wrapping_add(24576).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											{ let i = words1(iota(0)); stj_u64(v289, v384, |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v389 = bic_r(v289, v46);
											v390 = any(&v389);
											if v390 {
												v393 = v272.wrapping_add(1u32);
												(v271, v272, v273, v274, v275, v276) = (v389, v393, v373, v374, v383, v384);
												continue 'l40;
											} else {
												(v279, v280, v281, v282) = (v373, v374, v383, v384);
												break 'b49;
											}
										} else {
											(v279, v280, v281, v282) = (v273, v274, v275, v276);
											break 'b49;
										}
									} else {
										(v279, v280, v281, v282) = (v273, v274, v275, v276);
										break 'b49;
									}
								}
								v283 = bic_r(v235, v46);
								v284 = bsl_r(v283, splat(if true { u32::MAX } else { 0 }), v224);
								v285 = any(&v283);
								if v285 {
									v396 = add_r(v222, splat(1u32 as u32));
									(v221, v222, v223, v224, v225, v226, v227, v228) = (v283, v396, v269, v284, v279, v280, v281, v282);
									continue 'l26;
								} else {
									v231 = v269;
									break 'b33;
								}
							}
						} else {
							v231 = v223;
							break 'b33;
						}
					} else {
						v231 = v223;
						break 'b33;
					}
				}
				(v399, v400) = (v47, 0u32);
				'l36: loop {
					v401 = any(&v399);
					if v401 {
						v404 = clt_r(splat(v400 as u32), v43);
						v405 = and_r(v399, v404);
						v406 = any(&v405);
						if v406 {
							'b50: {
								v409 = fla((cx.fp as u64).wrapping_add(37376), 104);
								cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 104), l64(v40), &v405, 104);
								v411 = fla((cx.fp as u64).wrapping_add(37412), 104);
								v412 = ld_u32(((cx.fp as u64).wrapping_add(37412)) as *const u8, iota(0), 104);
								v413 = fla((cx.fp as u64).wrapping_add(37464), 104);
								v414 = ld_u32(((cx.fp as u64).wrapping_add(37464)) as *const u8, iota(0), 104);
								v420 = add_r(v412, mul_r(add_r(mul_r(add_r(mul_r(v37, v414), v39), splat(6u32 as u32)), splat(v400 as u32)), splat(64u32 as u32)));
								v421 = lda_u64(v40, v405);
								v423 = add64(v421, cat_w(v420, R([vdupq_n_u32(0); 1])));
								v424 = fla((cx.fp as u64).wrapping_add(18432), 48);
								v425 = (v400 as u64);
								v426 = v425.wrapping_mul(8u64);
								v428 = ld_u64(((cx.fp as u64).wrapping_add(18432).wrapping_add((v426 as u64))) as *const u8, iota(0), 48);
								sta_u64(v423, v405, v428);
								v430 = lda_u64(v40, v405);
								v433 = add64(v430, cat_w(add_r(v420, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
								v434 = fla((cx.fp as u64).wrapping_add(19968), 48);
								v436 = ld_u64(((cx.fp as u64).wrapping_add(19968).wrapping_add((v426 as u64))) as *const u8, iota(0), 48);
								sta_u64(v433, v405, v436);
								v438 = lda_u64(v40, v405);
								v441 = add64(v438, cat_w(add_r(v420, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
								v442 = fla((cx.fp as u64).wrapping_add(23040), 48);
								v444 = ld_u64(((cx.fp as u64).wrapping_add(23040).wrapping_add((v426 as u64))) as *const u8, iota(0), 48);
								sta_u64(v441, v405, v444);
								v446 = lda_u64(v40, v405);
								v449 = add64(v446, cat_w(add_r(v420, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
								v450 = fla((cx.fp as u64).wrapping_add(26112), 48);
								v452 = ld_u64(((cx.fp as u64).wrapping_add(26112).wrapping_add((v426 as u64))) as *const u8, iota(0), 48);
								sta_u64(v449, v405, v452);
								v454 = lda_u64(v40, v405);
								v457 = add64(v454, cat_w(add_r(v420, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
								v458 = fla((cx.fp as u64).wrapping_add(24576), 48);
								v460 = ld_u64(((cx.fp as u64).wrapping_add(24576).wrapping_add((v426 as u64))) as *const u8, iota(0), 48);
								sta_u64(v457, v405, v460);
								v462 = lda_u64(v40, v405);
								v465 = add64(v462, cat_w(add_r(v420, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
								v466 = fla((cx.fp as u64).wrapping_add(27648), 48);
								v468 = ld_u64(((cx.fp as u64).wrapping_add(27648).wrapping_add((v426 as u64))) as *const u8, iota(0), 48);
								sta_u64(v465, v405, v468);
								v470 = lda_u64(v40, v405);
								v473 = add64(v470, cat_w(add_r(v420, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
								v474 = fla((cx.fp as u64).wrapping_add(29184), 24);
								v475 = v425.wrapping_mul(4u64);
								v477 = ld_u32(((cx.fp as u64).wrapping_add(29184).wrapping_add((v475 as u64))) as *const u8, iota(0), 24);
								v478 = (v400 == 0u32);
								if v478 {
									v481 = bsl_r(v405, v231, splat(if v478 { u32::MAX } else { 0 }));
									v484 = v481;
									break 'b50;
								} else {
									v484 = splat(if v478 { u32::MAX } else { 0 });
									break 'b50;
								}
							}
							v485 = v484;
							v486 = bic_r(v405, v485);
							sta_u32(v473, v405, orr_r(v477, bsl_r(v486, splat(0u32 as u32), splat(65536u32 as u32))));
							v490 = bic_r(v405, v46);
							v491 = any(&v490);
							if v491 {
								v493 = v400.wrapping_add(1u32);
								(v399, v400) = (v490, v493);
								continue 'l36;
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
		}
	} else {
		return ;
	}
}

/// `wv_adder`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a9441b2595e4032(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(((v13.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((v18.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 <= v22)) {
			(v25, v26, v27) = (0u32, v5, v11);
			'l3: loop {
				'b7: {
					v28 = ie44c73a2d1fb6cbc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, v25);
					v32 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v32 == a2)) {
						v42 = orr_r(v26, v1);
						(v45, v46) = (v42, v28);
						break 'b7;
					} else {
						(v45, v46) = (v26, v27);
						break 'b7;
					}
				}
				v47 = bic_r(v1, v45);
				v48 = any(&v47);
				if v48 {
					v50 = v25.wrapping_add(1u32);
					if v48 {
						if ((v50 <= v22)) {
							(v25, v26, v27) = (v50, v45, v46);
							continue 'l3;
						} else {
							(v35, v36) = (v45, v46);
							break 'b4;
						}
					} else {
						(v35, v36) = (v45, v46);
						break 'b4;
					}
				} else {
					(v35, v36) = (v45, v46);
					break 'b4;
				}
			}
		} else {
			(v35, v36) = (v5, v11);
			break 'b4;
		}
	}
	v37 = bic_r(v1, v35);
	return (if any(&v37) { 4294967295u32 } else { v36 });
}

/// `wv_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3aa08fd79769a23b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: i64, a3: u64, a4: u32, a5: u32) -> i64 {
	let mut v1: R<1>;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: i64;
	let mut v37: i64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v35: i64;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(((a5 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 2u32)) {
			v20 = (((a0.wrapping_add(((a5.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = iffc70332586c1cbc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4, v20);
			v37 = v21;
			break 'b3;
		} else {
			v26 = (((a0.wrapping_add(((a5.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = (v26 as u64);
			v31 = (((a0.wrapping_add(((a5.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = (((v27 | (((v31 as u64)).wrapping_shl(32u64 as u32)))) as i64);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `packed_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3aae1294d19b8818(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v11: i64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	'b5: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = (l64(a0)[first(&v5) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v5, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = i4ca89ad8c10d49ee(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
				v20 = lda_u32(add64(v18, splat64(4u64 as u64)), v5);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v5, v22);
				v24 = any(&v23);
				if v24 {
					v30 = ie47764f6d07f4773(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, v18, a1);
					(v33, v34) = (v23, v30);
					break 'b6;
				} else {
					(v33, v34) = (v9, splat64(v11 as u64));
					break 'b6;
				}
			}
			v35 = bic_r(v5, v33);
			v36 = any(&v35);
			if v36 {
				v38 = i4ca89ad8c10d49ee(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, a0, splat(0u32 as u32));
				v39 = ie47764f6d07f4773(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, v38, a1);
				v41 = i06e17725fbc21463(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, add64(v18, splat64(8u64 as u64)), a1);
				v43 = lda_u32(add64(v18, splat64(0u64 as u64)), v35);
				v45 = ceq_r(v43, splat(0u32 as u32));
				v46 = and_r(v35, v45);
				v48 = bsl_w(v46, add64(v41, v39), v34);
				v49 = orr_r(v33, v46);
				v50 = bic_r(v35, v49);
				v51 = any(&v50);
				if v51 {
					v55 = i06e17725fbc21463(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v50, add64(v18, splat64(72u64 as u64)), a1);
					v56 = cat_w(v43, R([vdupq_n_u32(0); 1]));
					v60 = add64(v55, and_r(v39, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v56), splat(63))), splat64((1i64 as i64) as u64))));
					v63 = add64(v41, sarv64(v39, and_r(lo::<1, 2>(v56), splat(63))));
					v65 = shlv64(v63, and_r(lo::<1, 2>(cat_w(v43, R([vdupq_n_u32(0); 1]))), splat(63)));
					v69 = bsl_w(v50, orr_r(v65, v60), v48);
					v28 = v69;
					break 'b5;
				} else {
					v28 = v48;
					break 'b5;
				}
			} else {
				v28 = v34;
				break 'b5;
			}
		} else {
			v26 = i727a68e02037803d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v12, a1, a2);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `drop_parts_drop_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b095bf0ef83b050(cx: Cx) {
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
	i1fa326ca2e98d29e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_view_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b5ca8318c6832a5(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v27: bool;
	let mut v32: u32;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v46: R<1>;
	let mut v57: R<1>;
	let mut v55: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v63: R<1>;
	let mut v70: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v29: R<1>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v11 = 0u32;
	(v17, v18, v19, v20) = (v1, 0u32, splat(v11 as u32), v6);
	'l1: loop {
		'b4: {
			v24 = a0.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v18)) as u64)));
			v25 = (((base_on(&v17, (v24 as u64)) as u64)) as *const u32).read_unaligned();
			v27 = (((v25 as i64)) != (0i64 as i64));
			if v27 {
				v32 = (((base_on(&v17, (v24 as u64)) as u64)) as *const u32).read_unaligned();
				v35 = bsl_r(v17, eq64(splat64(((v32 as i64)) as u64), a1), splat(if v27 { u32::MAX } else { 0 }));
				v38 = v35;
				break 'b4;
			} else {
				v38 = splat(if v27 { u32::MAX } else { 0 });
				break 'b4;
			}
		}
		'b9: {
			v39 = v38;
			v40 = and_r(v17, v39);
			v41 = any(&v40);
			if v41 {
				'b10: {
					if ((v18 == 0u32)) {
						v57 = splat(5u32 as u32);
						break 'b10;
					} else {
						'b15: {
							v55 = (v18 == 2u32);
							if v55 {
								v65 = splat(if v55 { u32::MAX } else { 0 });
								break 'b15;
							} else {
								v63 = bsl_r(v40, splat(if ((v18 == 3u32)) { u32::MAX } else { 0 }), splat(if v55 { u32::MAX } else { 0 }));
								v65 = v63;
								break 'b15;
							}
						}
						v66 = v65;
						v67 = bic_r(v40, v66);
						v68 = bsl_r(v67, splat(3u32 as u32), splat(4u32 as u32));
						v57 = v68;
						break 'b10;
					}
				}
				v59 = bsl_r(v40, ceq_r(v57, a2), v38);
				v46 = v59;
				break 'b9;
			} else {
				v46 = v38;
				break 'b9;
			}
		}
		'b18: {
			v47 = v46;
			v48 = and_r(v17, v47);
			v49 = bsl_r(v48, splat(v18 as u32), v19);
			v50 = orr_r(v20, v48);
			v51 = bic_r(v17, v50);
			v52 = any(&v51);
			if v52 {
				v70 = v18.wrapping_add(1u32);
				if v52 {
					if ((v70 < 7u32)) {
						(v17, v18, v19, v20) = (v51, v70, v49, v50);
						continue 'l1;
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
		v29 = bic_r(v1, v50);
		return bsl_r(v29, splat(4294967295u32 as u32), v49);
	}
}

/// `wave_head_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b6d8cb8aa8ef176(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v10: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v31 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v54 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v77 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v100 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v146 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v192 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `rl_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b9f42a83c9e7232(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v18: R<1>;
	let mut v44: u64;
	let mut v45: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v51: u32;
	let mut v54: u32;
	'b5: {
		v1 = k;
		v11 = ceq_r(a1, splat(0u32 as u32));
		v12 = and_r(v1, v11);
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b8: {
				if v14 {
					v44 = a0.wrapping_add(320u64);
					v45 = (((v44 as u64)) as *const u32).read_unaligned();
					if ((0u32 < v45)) {
						(v20, v21, v22, v23) = (v13, 0u32, splat(4294967295u32 as u32), v12);
						'l9: loop {
							v30 = (((base_on(&v20, (a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v32 = ceq_r(splat(v30 as u32), a1);
							v33 = and_r(v20, v32);
							v34 = bsl_r(v33, splat(v21 as u32), v22);
							v35 = orr_r(v23, v33);
							v36 = bic_r(v20, v35);
							v37 = any(&v36);
							if v37 {
								v51 = v21.wrapping_add(1u32);
								if v37 {
									v54 = (((v44 as u64)) as *const u32).read_unaligned();
									if ((v51 < v54)) {
										(v20, v21, v22, v23) = (v36, v51, v34, v35);
										continue 'l9;
									} else {
										(v39, v40) = (v35, v34);
										break 'b8;
									}
								} else {
									(v39, v40) = (v35, v34);
									break 'b8;
								}
							} else {
								(v39, v40) = (v35, v34);
								break 'b8;
							}
						}
					} else {
						(v39, v40) = (v12, splat(4294967295u32 as u32));
						break 'b8;
					}
				} else {
					(v39, v40) = (v12, splat(4294967295u32 as u32));
					break 'b8;
				}
			}
			v41 = bic_r(v13, v39);
			v42 = bsl_r(v41, splat(4294967295u32 as u32), v40);
			v18 = v42;
			break 'b5;
		} else {
			v18 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v18;
}

/// `k0_pass_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3bc5c76b3daffd37(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i279bf6110dc6d56c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_rowsout`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c008cc2a2937bd5(cx: Cx) {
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
	i3097686c598e8a14(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `choice_const`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c15452bb0c5e081(cx: Cx, k: R<1>, a0: u32, a1: i64) {
	let mut v3: R<1>;
	let mut v17: u64;
	v3 = k;
	v17 = (cx.fp as u64).wrapping_add(2560);
	(((v17.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(a0);
	(((v17.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned(a1);
	(((v17.wrapping_add(32u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v17.wrapping_add(40u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v17.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(1u64);
	(((v17.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(0u64);
	return ;
}

/// `merge_place_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c288f4b0645e2ae(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<1>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: u32;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v117: R<1>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(56832);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words1(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 15] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v121 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i47f5dbeed8c18096(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v51, v65, v68, false);
			v123 = fla((cx.fp as u64).wrapping_add(59904), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(59904), &v6, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v6, 216);
			v127 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v128 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v129 = v65.wrapping_add(4u64);
			v130 = (((v129 as u64)) as *const u32).read_unaligned();
			v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v51, v130);
			v132 = fla((cx.fp as u64).wrapping_add(36864), 64);
			icf6c154e9c638239(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v131, v127);
			v134 = fla((cx.fp as u64).wrapping_add(43008), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(43008), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v6, 64);
			v137 = (((v129 as u64)) as *const u32).read_unaligned();
			v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v51, v137);
			i94ccf82678756346(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v120, v128, splat64(v138 as u64), v77, a30, a31, a27);
			return ;
		}
	}
}

/// `rl_head`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c36ca03f44db9be(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: i32) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v79: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					if ((a3 > (0i64 as i32))) {
						v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v69 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v66), 1);
						v79 = v69;
						break 'b14;
					} else {
						v74 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v77 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v74), 1);
						v79 = v77;
						break 'b14;
					}
				}
				v80 = bsl_r(v57, v79, v56);
				v42 = v80;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `member_kill`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c470b136a418b37(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v40: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v81: R<1>;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v84: bool;
	let mut v95: bool;
	let mut v86: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v118: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: u32;
	'b3: {
		v3 = k;
		v17 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v19 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a1 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		if ((!v17)) {
			v28 = (((v19.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = i61eb9f4ecf81e333(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v3, v19, 0u32, add_r(splat(v28 as u32), a2), 1u32, 0u64);
			v32 = lo::<1, 2>(v30);
			v40 = v32;
			break 'b3;
		} else {
			'b6: {
				v34 = i188aea2998c11a4b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v3, v20, a2);
				v35 = ceq_r(v34, R([vdupq_n_u32(0); 1]));
				v36 = v35;
				v37 = bic_r(v3, v36);
				v38 = any(&v37);
				if v38 {
					v42 = i779acf4345e9dbbd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v37, v20, a2);
					v44 = bsl_r(v37, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v42.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v35);
					v47 = v44;
					break 'b6;
				} else {
					v47 = v35;
					break 'b6;
				}
			}
			v48 = v47;
			v49 = and_r(v3, v48);
			v50 = bic_r(v3, v49);
			v51 = any(&v50);
			if v51 {
				v53 = fla((cx.fp as u64).wrapping_add(8448), 368);
				v54 = fla((cx.fp as u64).wrapping_add(20224), 368);
				i936bc77f71cc0b9b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v50, a0, splat(v22 as u32), v20, a2, v24);
				v56 = fla((cx.fp as u64).wrapping_add(52224), 368);
				cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(52224), &v50, 368);
				cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(20224), &v50, 368);
				v59 = i58cc0e92cb7f325c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v50, v53);
				(v62, v63, v64, v65) = (v50, v59, v49, splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v66 = any(&v62);
						if v66 {
							v74 = cne_r(v63, splat(4294967295u32 as u32));
							v75 = and_r(v62, v74);
							v76 = any(&v75);
							if v76 {
								(v81, v82, v83) = (v75, 0u32, splat(if true { u32::MAX } else { 0 }));
								'l15: loop {
									'b20: {
										v84 = any(&v81);
										if v84 {
											'b21: {
												v95 = (v82 < v24);
												if v95 {
													v98 = bsl_r(v81, v83, splat(if v95 { u32::MAX } else { 0 }));
													v101 = v98;
													break 'b21;
												} else {
													v101 = splat(if v95 { u32::MAX } else { 0 });
													break 'b21;
												}
											}
											v102 = v101;
											v103 = and_r(v81, v102);
											v104 = any(&v103);
											if v104 {
												v107 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v103, add64(v53, splat64(184u64 as u64)), v63, splat(v82 as u32));
												v108 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v103, v20, a2, v82);
												v110 = bsl_r(v103, eq64(v107, v108), v83);
												v111 = bic_r(v103, v64);
												v112 = any(&v111);
												if v112 {
													v115 = v82.wrapping_add(1u32);
													(v81, v82, v83) = (v111, v115, v110);
													continue 'l15;
												} else {
													v86 = v110;
													break 'b20;
												}
											} else {
												v86 = v83;
												break 'b20;
											}
										} else {
											v86 = v83;
											break 'b20;
										}
									}
									v87 = bic_r(v75, v64);
									v88 = v86;
									v89 = and_r(v87, v88);
									v90 = bsl_r(v89, v63, v65);
									v91 = orr_r(v64, v89);
									v92 = bic_r(v75, v91);
									v93 = any(&v92);
									if v93 {
										v118 = i58cc0e92cb7f325c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v92, v53);
										(v62, v63, v64, v65) = (v92, v118, v91, v90);
										continue 'l9;
									} else {
										(v68, v69) = (v91, v90);
										break 'b14;
									}
								}
							} else {
								(v68, v69) = (v64, v65);
								break 'b14;
							}
						} else {
							(v68, v69) = (v64, v65);
							break 'b14;
						}
					}
					v70 = bic_r(v50, v68);
					v71 = bsl_r(v70, splat(4294967295u32 as u32), v69);
					v40 = v71;
					break 'b3;
				}
			} else {
				v40 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v40;
}

/// `merge_xpasses_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c90447eacd064dc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> bool {
	let mut v5: R<1>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v53: bool;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v64: bool;
	let mut v56: u32;
	let mut v58: u64;
	let mut v59: u32;
	let mut v62: bool;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u32;
	let mut v70: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: u64;
	let mut v82: u32;
	let mut v94: bool;
	let mut v86: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v92: bool;
	'b3: {
		v5 = k;
		v16 = (cx.fp as u64).wrapping_add(7424);
		v17 = (cx.fp as u64).wrapping_add(14336);
		iad23a0119a22a972(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, a0, a1, a2, false);
		v19 = (cx.fp as u64).wrapping_add(60416);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 216);
		core::ptr::copy((v17 as u64) as *const u8, (v16 as u64) as *mut u8, 216);
		v23 = (((v17.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v24 = (cx.fp as u64).wrapping_add(21248);
		v25 = a1.wrapping_add(4u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		v27 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, a0, v26);
		v28 = (cx.fp as u64).wrapping_add(23296);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, v27, v23);
		v30 = (cx.fp as u64).wrapping_add(43520);
		core::ptr::copy((v30 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		core::ptr::copy((v28 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		v34 = (((v28.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v35 = (((v25 as u64)) as *const u32).read_unaligned();
		v36 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, a0, v35);
		v37 = (cx.fp as u64).wrapping_add(40448);
		core::ptr::copy((v24 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
		v39 = (((v37 as u64)) as *const u64).read_unaligned();
		v41 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v41 != 0u32)) {
			v53 = false;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v24 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v46 = (((v37 as u64)) as *const u64).read_unaligned();
				v48 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v49 = v34.wrapping_add(24u64);
				v50 = (((v49 as u64)) as *const u32).read_unaligned();
				if ((v50 >= v48)) {
					v64 = false;
					break 'b6;
				} else {
					v56 = 16u32.wrapping_mul(v50);
					(((v49 as u64)) as *mut u32).write_unaligned(v56);
					v58 = v34.wrapping_add(28u64);
					v59 = (((v58 as u64)) as *const u32).read_unaligned();
					(((v58 as u64)) as *mut u32).write_unaligned(((v59 ^ 1u32)));
					v62 = (v56 < v48);
					v64 = v62;
					break 'b6;
				}
			}
			'b9: {
				v65 = (cx.fp as u64).wrapping_add(26112);
				i75a994a4a26ba549(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, v16);
				v67 = (cx.fp as u64).wrapping_add(56320);
				core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 216);
				v69 = (((v65 as u64)) as *const u32).read_unaligned();
				v70 = (cx.fp as u64).wrapping_add(33024);
				i75a994a4a26ba549(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, v16);
				core::ptr::copy((v67 as u64) as *const u8, (v70 as u64) as *mut u8, 216);
				v74 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v75 = v69.wrapping_add(v74);
				core::ptr::copy((v24 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v77 = (((v37 as u64)) as *const u64).read_unaligned();
				v79 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v80 = v75.wrapping_mul(v79);
				v81 = v34.wrapping_add(32u64);
				v82 = (((v81 as u64)) as *const u32).read_unaligned();
				if ((v82 >= v80)) {
					v94 = false;
					break 'b9;
				} else {
					v86 = 16u32.wrapping_mul(v82);
					(((v81 as u64)) as *mut u32).write_unaligned(v86);
					v88 = v34.wrapping_add(36u64);
					v89 = (((v88 as u64)) as *const u32).read_unaligned();
					(((v88 as u64)) as *mut u32).write_unaligned(((v89 ^ 1u32)));
					v92 = (v86 < v80);
					v94 = v92;
					break 'b9;
				}
			}
			if v64 {
				v53 = v64;
				break 'b3;
			} else {
				v53 = v94;
				break 'b3;
			}
		}
	}
	return v53;
}

/// `uglycl_gate_run_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ccf2f03f91bfe76(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 15] as u64);
				v61 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_encsum_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cdd5445c1e0f3c3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v77: R<1>;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v105: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: R<2>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v77 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(16u32) as u32), a28);
			v82 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = cge_r(v77, splat(v82 as u32));
			v84 = v83;
			v85 = bic_r(v6, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v89 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v90 = (v89 != 0u32);
					if v90 {
						v105 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v101 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v103 = bsl_r(v85, splat(if ((v101 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
						v105 = v103;
						break 'b8;
					}
				}
				v106 = bsl_r(v85, v105, v83);
				v93 = v106;
				break 'b7;
			} else {
				v93 = v83;
				break 'b7;
			}
		}
		v94 = v93;
		v95 = and_r(v6, v94);
		v96 = bic_r(v6, v95);
		v97 = any(&v96);
		if v97 {
			v108 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v109 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i47f5dbeed8c18096(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v49, v63, v66, false);
			v111 = fla((cx.fp as u64).wrapping_add(76800), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(76800), &v96, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v96, 216);
			v115 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v116 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v117 = v63.wrapping_add(4u64);
			v118 = (((v117 as u64)) as *const u32).read_unaligned();
			v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v49, v118);
			v120 = fla((cx.fp as u64).wrapping_add(35840), 64);
			icf6c154e9c638239(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v119, v115);
			v122 = fla((cx.fp as u64).wrapping_add(59904), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(59904), &v96, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v96, 64);
			v125 = (((v117 as u64)) as *const u32).read_unaligned();
			v126 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v49, v125);
			v127 = fla((cx.fp as u64).wrapping_add(38144), 104);
			v129 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v130 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v49, v129);
			v131 = fla((cx.fp as u64).wrapping_add(56832), 64);
			cpyb((cx.fp as u64).wrapping_add(56832), (cx.fp as u64).wrapping_add(33792), &v96, 64);
			v133 = ld_u64(((cx.fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
			v135 = lda_u32(add64(v133, splat64(4u64 as u64)), v96);
			v136 = fla((cx.fp as u64).wrapping_add(41472), 104);
			ie232ef1d4e2127b0(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, splat64(v130 as u64), v108, v135);
			v138 = fla((cx.fp as u64).wrapping_add(82944), 104);
			cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(82944), &v96, 104);
			cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v96, 104);
			v141 = fla((cx.fp as u64).wrapping_add(44800), 360);
			i5e0402bcee7bf5cb(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v108, v116, splat64(v126 as u64), v127);
			v143 = fla((cx.fp as u64).wrapping_add(89088), 360);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(89088), &v96, 360);
			ie121e61059e2fb74(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v141, v77);
			return ;
		} else {
			return ;
		}
	}
}

/// `wave_seed_seed_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d1aa5459a8b4547(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v83: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v124: R<1>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v135: R<1>;
	let mut v140: u64;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u32;
	let mut v164: u32;
	let mut v166: u32;
	let mut v169: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = (l64(v67)[first(&v61) & 15] as u64);
				v70 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v69);
				if ((v70 != 0u64)) {
					(((v70.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v83 = 0u32;
					'l13: loop {
						'b18: {
							v89 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v90 = a4.wrapping_add(v89);
							v91 = a5.wrapping_add(v89);
							v96 = (((v90.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v97 = (v96 != 0u32);
							if v97 {
								'b19: {
									v107 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v108 = (v107 != 0u32);
									if v108 {
										v122 = splat(if v108 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v124 = bsl_r(v61, ceq_r(v122, R([vdupq_n_u32(0); 1])), splat(if v97 { u32::MAX } else { 0 }));
								v111 = v124;
								break 'b18;
							} else {
								v111 = splat(if v97 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v112 = v111;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v129 = v90.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v130 = (((v129 as u64)) as *const u32).read_unaligned();
								(((v129 as u64)) as *mut u32).write_unaligned(v130.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v135 = bic_r(v61, v112);
							if v114 {
								v140 = a1.wrapping_add((((v83.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = a2.wrapping_add(((v83.wrapping_mul(v51) as u64)));
								v144 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 16], &v113, 176);
								v147 = (((v140.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v148 = (l64(v144)[first(&v113) & 15] as u64);
								v149 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v113, v148, v147);
								v151 = (((v140.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v152 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v113, v148, v151);
								v154 = (((v140.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v155 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v113, v148, v154);
								v157 = (((v140.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v158 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v113, v148, v157);
								v160 = (((v143.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v161 = i7270e103039ec035(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v113, v149, v152, v155, v158, v160);
								v164 = v161;
								break 'b25;
							} else {
								v164 = v44;
								break 'b25;
							}
						}
						v166 = (words1(bsl_r(v135, splat(0u32 as u32), splat(v164 as u32)))[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v90, a3, v166);
						if v62 {
							v169 = v83.wrapping_add(1u32);
							if v62 {
								if ((v169 < v47)) {
									v83 = v169;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rl_head`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d6bb5194f0c1250(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					v61 = R(core::array::from_fn::<_, 1, _>(|r| vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v62 = and_r(v57, v61);
					v63 = bic_r(v57, v61);
					v64 = any(&v62);
					if v64 {
						v70 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v73 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v62, v70), 1);
						v76 = v73;
						break 'b14;
					} else {
						v76 = splat(v11 as u32);
						break 'b14;
					}
				}
				'b17: {
					v77 = any(&v63);
					if v77 {
						v82 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v85 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v63, v82), 1);
						v86 = bsl_r(v63, v85, v76);
						v89 = v86;
						break 'b17;
					} else {
						v89 = v76;
						break 'b17;
					}
				}
				v90 = bsl_r(v57, v89, v56);
				v42 = v90;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `wv_xv`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d7e6b906100fd50(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	'b3: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v13 = 0i64;
		v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(272u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(276u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(280u64) as u64)) as *const u32).read_unaligned();
		v26 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2)));
		v27 = add_r(a1, splat(v26 as u32));
		v30 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v27), 1);
		v32 = ceq_r(v30, splat(1u32 as u32));
		v33 = and_r(v0, v32);
		v34 = any(&v33);
		if v34 {
			v36 = i806bbb39a9959cc8(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v33, splat64(a0 as u64), a2);
			v37 = i412eb61cf58b8c52(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v33, a0, v17, v19, v21, v23, v36);
			(v40, v41) = (v33, v37);
			break 'b3;
		} else {
			(v40, v41) = (v4, splat64(v13 as u64));
			break 'b3;
		}
	}
	'b6: {
		v42 = bic_r(v0, v40);
		v43 = any(&v42);
		if v43 {
			v45 = id0e1ad0f67599d43(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v42, a0, v27);
			v46 = bsl_w(v42, v45, v41);
			v49 = v46;
			break 'b6;
		} else {
			v49 = v41;
			break 'b6;
		}
	}
	return v49;
}

