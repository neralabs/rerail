//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_text`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i000b632006ceb408(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v12: R<1>;
	v0 = k;
	v7 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v9 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a1));
	v12 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v9), 1);
	return cat_w(v12, R([vdupq_n_u32(0); 1]));
}

/// `same_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i003f4d4d5c4ee50e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v23: R<1>;
	let mut v49: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, splat(0u32 as u32), splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(v16, splat(a2 as u32));
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v36 = and_r((lo::<1, 2>(shrv64(splat64(a1 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v16), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32));
					v37 = i50053a26f2395a45(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v28, a0, a3, v36);
					v38 = i50053a26f2395a45(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v28, a0, a4, v36);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v49 = bsl_r(v44, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18) = (v44, v49, v42, v43);
						continue 'l1;
					} else {
						(v21, v22) = (v43, v42);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v22);
	}
}

/// `wv_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00444c04760dcc3c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v15: R<1>;
	let mut v19: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: u64;
	let mut v46: u32;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: u32;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v107: u32;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v124: R<1>;
	let mut v127: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	'b3: {
		v3 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v29 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, a9), 1);
		v30 = ceq_r(v29, splat(6u32 as u32));
		v33 = orr_r(v30, ceq_r(v29, splat(8u32 as u32)));
		v34 = and_r(v3, v33);
		v35 = any(&v34);
		if v35 {
			v37 = i3901b7bc97e1dc8f(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v34, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
			(v40, v41) = (v34, v37);
			break 'b3;
		} else {
			(v40, v41) = (v15, splat(v19 as u32));
			break 'b3;
		}
	}
	'b8: {
		v42 = bic_r(v3, v40);
		v43 = any(&v42);
		if v43 {
			'b11: {
				v45 = a7.wrapping_add(324u64);
				v46 = (((v45 as u64)) as *const u32).read_unaligned();
				v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v46 as u32), a8), splat(0u32 as u32))));
				v53 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v42, v50), 1);
				v55 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v57 = add_r(splat(v55 as u32), mul_r(splat(4u32 as u32), v53));
				v60 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v42, v57), 1);
				v61 = add_r(v60, splat(20u32 as u32));
				v64 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v42, v61), 1);
				v66 = ceq_r(v64, splat(0u32 as u32));
				v67 = and_r(v42, v66);
				v68 = any(&v67);
				if v68 {
					v73 = ceq_r(v29, splat(3u32 as u32));
					v76 = orr_r(v73, ceq_r(v29, splat(4u32 as u32)));
					v77 = and_r(v67, v76);
					v78 = bsl_r(v77, splat(1u32 as u32), v41);
					v79 = orr_r(v40, v77);
					v80 = bic_r(v67, v79);
					v81 = any(&v80);
					if v81 {
						'b16: {
							v89 = cne_r(v29, splat(1u32 as u32));
							v92 = and_r(v89, cne_r(v29, splat(2u32 as u32)));
							v93 = and_r(v80, v92);
							v94 = any(&v93);
							if v94 {
								v97 = i3901b7bc97e1dc8f(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v93, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
								v98 = bsl_r(v93, v97, v78);
								v99 = orr_r(v79, v93);
								(v102, v103) = (v99, v98);
								break 'b16;
							} else {
								(v102, v103) = (v79, v78);
								break 'b16;
							}
						}
						v104 = bic_r(v80, v102);
						v105 = any(&v104);
						if v105 {
							v107 = (((v45 as u64)) as *const u32).read_unaligned();
							v111 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v107 as u32), a8), splat(1u32 as u32))));
							v114 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v104, v111), 1);
							v115 = fla((cx.fp as u64).wrapping_add(9984), 168);
							v116 = fla((cx.fp as u64).wrapping_add(15360), 168);
							i71c191249b15d785(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v104, a0, a2, v114, a3);
							v118 = fla((cx.fp as u64).wrapping_add(40448), 168);
							cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(40448), &v104, 168);
							cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(15360), &v104, 168);
							v124 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v114), splat(0u32 as u32))));
							v127 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v104, v124), 1);
							v129 = i39ef6689b512f993(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v104, splat64(a1 as u64), v115, v127, splat64(a7 as u64), a8, a9);
							v130 = bsl_r(v104, v129, v103);
							v131 = orr_r(v102, v104);
							(v84, v85) = (v131, v130);
							break 'b11;
						} else {
							(v84, v85) = (v102, v103);
							break 'b11;
						}
					} else {
						(v84, v85) = (v79, v78);
						break 'b11;
					}
				} else {
					(v84, v85) = (v40, v41);
					break 'b11;
				}
			}
			v86 = bic_r(v42, v84);
			v87 = any(&v86);
			if v87 {
				'b21: {
					v135 = ceq_r(v29, splat(1u32 as u32));
					v136 = and_r(v86, v135);
					v137 = any(&v136);
					if v137 {
						v140 = fla((cx.fp as u64).wrapping_add(9728), 280);
						ib68fcc1044b6e722(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v136, a0, a1, a4, a7, a8, a6);
						v142 = fla((cx.fp as u64).wrapping_add(46080), 280);
						cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(46080), &v136, 280);
						v144 = i9e7835553e53727a(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v136, v140, a9);
						v145 = bsl_r(v136, v144, v85);
						v146 = orr_r(v84, v136);
						(v149, v150) = (v146, v145);
						break 'b21;
					} else {
						(v149, v150) = (v84, v85);
						break 'b21;
					}
				}
				v151 = bic_r(v86, v149);
				v152 = any(&v151);
				if v152 {
					'b26: {
						v155 = ceq_r(v29, splat(2u32 as u32));
						v156 = and_r(v151, v155);
						v157 = any(&v156);
						if v157 {
							v160 = fla((cx.fp as u64).wrapping_add(18688), 4);
							{ let i = words1(iota(0)); stj_u32(v156, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(18688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v162 = fla((cx.fp as u64).wrapping_add(18944), 4);
							{ let i = words1(iota(0)); stj_u32(v156, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(18944)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v164 = fla((cx.fp as u64).wrapping_add(19200), 280);
							ib68fcc1044b6e722(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v156, a0, a1, a4, a7, a8, a6);
							v166 = fla((cx.fp as u64).wrapping_add(46080), 280);
							cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(46080), &v156, 280);
							v168 = i72cfec4664bb67cd(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v156, v164, a9, v160, v162);
							v169 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18688)) as *const u32).add(16 * r))));
							v170 = bsl_r(v156, v169, v150);
							v171 = orr_r(v149, v156);
							(v174, v175) = (v171, v170);
							break 'b26;
						} else {
							(v174, v175) = (v149, v150);
							break 'b26;
						}
					}
					v176 = bic_r(v151, v174);
					v177 = any(&v176);
					if v177 {
						v179 = ceq_r(v29, splat(3u32 as u32));
						v182 = orr_r(v179, ceq_r(v29, splat(4u32 as u32)));
						v183 = and_r(v176, v182);
						v184 = bsl_r(v183, splat(1u32 as u32), v175);
						v185 = orr_r(v174, v183);
						v186 = bic_r(v176, v185);
						v187 = any(&v186);
						if v187 {
							v190 = i3901b7bc97e1dc8f(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v186, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
							v191 = bsl_r(v186, v190, v184);
							v71 = v191;
							break 'b8;
						} else {
							v71 = v184;
							break 'b8;
						}
					} else {
						v71 = v175;
						break 'b8;
					}
				} else {
					v71 = v150;
					break 'b8;
				}
			} else {
				v71 = v85;
				break 'b8;
			}
		} else {
			v71 = v41;
			break 'b8;
		}
	}
	return v71;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i004d9b7bced2db35(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v26: R<1>;
	let mut v57: R<1>;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v100: u64;
	let mut v103: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: R<1>;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: u32;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v142: R<1>;
	let mut v138: u32;
	let mut v140: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: u64;
	let mut v154: u64;
	let mut v156: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v240: bool;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v215: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v226: u32;
	let mut v227: bool;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v216: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v297: bool;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v273: u32;
	let mut v274: bool;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v352: bool;
	let mut v283: R<1>;
	let mut v325: u32;
	let mut v326: bool;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v365: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v393: bool;
	let mut v292: R<1>;
	let mut v335: R<1>;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v373: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v408: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v347: R<1>;
	let mut v383: R<1>;
	let mut v428: u32;
	let mut v429: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v568: R<1>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v447: bool;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v588: bool;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v564: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: bool;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v478: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v483: R<1>;
	let mut v604: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v615: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: bool;
	let mut v487: R<1>;
	let mut v490: R<1>;
	let mut v623: R<1>;
	let mut v624: u64;
	let mut v625: u32;
	let mut v626: R<2>;
	let mut v628: R<1>;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v633: R<2>;
	let mut v634: R<1>;
	let mut v635: u32;
	let mut v637: R<1>;
	let mut v640: R<2>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v972: u64;
	let mut v973: u32;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v1001: bool;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: bool;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v665: u32;
	let mut v666: bool;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v1012: u64;
	let mut v1014: u32;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: bool;
	let mut v530: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v544: R<1>;
	let mut v526: R<1>;
	let mut v527: bool;
	let mut v688: bool;
	let mut v676: R<1>;
	let mut v677: bool;
	let mut v1022: u64;
	let mut v550: u32;
	let mut v551: u32;
	let mut v552: bool;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v548: R<1>;
	let mut v560: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: bool;
	let mut v969: R<1>;
	let mut v557: R<1>;
	let mut v696: R<1>;
	let mut v698: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v710: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v724: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v729: R<1>;
	let mut v733: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: bool;
	let mut v743: R<1>;
	let mut v745: R<2>;
	let mut v746: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v762: bool;
	let mut v756: R<1>;
	let mut v757: bool;
	let mut v790: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: bool;
	let mut v764: R<1>;
	let mut v965: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v803: R<1>;
	let mut v806: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: bool;
	let mut v765: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v778: R<2>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: bool;
	let mut v817: R<1>;
	let mut v821: R<1>;
	let mut v823: R<1>;
	let mut v829: R<1>;
	let mut v830: bool;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: bool;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v845: R<1>;
	let mut v847: R<1>;
	let mut v853: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v854: bool;
	let mut v929: bool;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: bool;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v936: bool;
	let mut v931: R<1>;
	let mut v862: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: bool;
	let mut v873: R<1>;
	let mut v939: R<1>;
	let mut v942: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v949: bool;
	let mut v879: u32;
	let mut v880: u32;
	let mut v881: bool;
	let mut v882: R<1>;
	let mut v885: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: bool;
	let mut v953: R<1>;
	let mut v956: R<1>;
	let mut v958: R<2>;
	let mut v959: R<1>;
	let mut v886: R<1>;
	let mut v889: R<1>;
	let mut v891: R<1>;
	let mut v897: R<1>;
	let mut v898: bool;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: bool;
	let mut v906: R<1>;
	let mut v908: R<1>;
	let mut v914: R<1>;
	let mut v915: bool;
	let mut v918: R<1>;
	let mut v920: R<1>;
	v26 = k;
	v57 = R([vdupq_n_u32(0); 1]);
	v82 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3 as u64)) as *const u32).read_unaligned();
	v86 = (cx.fp as u64).wrapping_add(7936);
	v87 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v89 = (cx.fp as u64).wrapping_add(60928);
	core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	core::ptr::copy((v87 as u64) as *const u8, (v86 as u64) as *mut u8, 176);
	v92 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a5, a3, a27);
	if ((v92 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v96 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a5, a3, v92);
			v100 = a1.wrapping_add((((v92.wrapping_mul(v82) as u64)).wrapping_mul(4u64)));
			v103 = a2.wrapping_add(((v92.wrapping_mul(v84) as u64)));
			v109 = ((v92.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v110 = a4.wrapping_add(v109);
			v111 = a5.wrapping_add(v109);
			v114 = add_r(splat(a27.wrapping_sub(v96).wrapping_mul(16u32) as u32), a28);
			v119 = (((v110.wrapping_add((((0u32.wrapping_add(v85) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v114, splat(v119 as u32));
			v121 = v120;
			v122 = bic_r(v26, v121);
			v123 = any(&v122);
			if v123 {
				'b8: {
					v126 = (((v111.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v127 = (v126 != 0u32);
					if v127 {
						v142 = splat(if v127 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v138 = (((v111.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v140 = bsl_r(v122, splat(if ((v138 != 0u32)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
						v142 = v140;
						break 'b8;
					}
				}
				v143 = bsl_r(v122, v142, v120);
				v130 = v143;
				break 'b7;
			} else {
				v130 = v120;
				break 'b7;
			}
		}
		v131 = v130;
		v132 = and_r(v26, v131);
		v133 = bic_r(v26, v132);
		v134 = any(&v133);
		if v134 {
			v146 = cne_r(v114, splat(0u32 as u32));
			v147 = and_r(v133, v146);
			v148 = orr_r(v132, v147);
			v149 = bic_r(v133, v148);
			v150 = any(&v149);
			if v150 {
				v153 = (cx.fp as u64).wrapping_add(19968);
				v154 = (cx.fp as u64).wrapping_add(26880);
				i23d41abef7242429(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v149, v86, v103);
				v156 = (cx.fp as u64).wrapping_add(58880);
				core::ptr::copy((v156 as u64) as *const u8, (v154 as u64) as *mut u8, 216);
				core::ptr::copy((v154 as u64) as *const u8, (v153 as u64) as *mut u8, 216);
				v160 = (((v100.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v161 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v149, v86, v160);
				v162 = i666e257ced5879aa(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v149, v86, v103);
				v164 = (((v161.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v165 = v161.wrapping_add(504u64);
				v166 = (((v165 as u64)) as *const u32).read_unaligned();
				(v169, v170) = (v149, splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v171 = any(&v169);
						if v171 {
							v174 = clt_r(v170, splat(v162 as u32));
							v175 = and_r(v169, v174);
							v176 = any(&v175);
							if v176 {
								'b25: {
									v180 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v170));
									v183 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v175, v180), 1);
									v184 = add_r(v180, splat(4u32 as u32));
									v187 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v175, v184), 1);
									v188 = add_r(v180, splat(12u32 as u32));
									v191 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v175, v188), 1);
									v192 = ceq_r(v191, splat(0u32 as u32));
									v195 = and_r(v192, cgt_r(v187, splat(0u32 as u32)));
									v196 = and_r(v175, v195);
									v197 = any(&v196);
									if v197 {
										'b29: {
											v201 = add_r(splat(v164 as u32), mul_r(splat(4u32 as u32), v183));
											v204 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v196, v201), 1);
											v205 = add_r(v204, splat(20u32 as u32));
											v208 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v196, v205), 1);
											v209 = cne_r(v208, splat(0u32 as u32));
											v210 = v209;
											v211 = and_r(v196, v210);
											v212 = any(&v211);
											if v212 {
												v226 = (words1(v204)[first(&v211) & 15] as u32);
												v227 = i7db1a49186c12eb7(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v211, v161, v226);
												v228 = bsl_r(v211, splat(if v227 { u32::MAX } else { 0 }), v209);
												v231 = v228;
												break 'b29;
											} else {
												v231 = v209;
												break 'b29;
											}
										}
										v232 = bsl_r(v196, v231, splat(if false { u32::MAX } else { 0 }));
										v215 = v232;
										break 'b25;
									} else {
										v215 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v216 = add_r(v180, splat(8u32 as u32));
								v218 = add64(splat64(v161 as u64), cat_w(v216, R([vdupq_n_u32(0); 1])));
								v219 = v215;
								v220 = bic_r(v175, v219);
								{ let i = words1(v216); stj_u32(v175, bsl_r(v220, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v223 = bic_r(v175, v148);
								v224 = any(&v223);
								if v224 {
									v235 = bsl_r(v223, add_r(v170, splat(1u32 as u32)), v170);
									(v169, v170) = (v223, v235);
									continue 'l13;
								} else {
									(v238, v239) = (v149, splat(0u32 as u32));
									break 'b18;
								}
							} else {
								(v238, v239) = (v149, splat(0u32 as u32));
								break 'b18;
							}
						} else {
							(v238, v239) = (v149, splat(0u32 as u32));
							break 'b18;
						}
					}
					'l18: loop {
						'b28: {
							v240 = any(&v238);
							if v240 {
								v243 = clt_r(v239, splat(v162 as u32));
								v244 = and_r(v238, v243);
								v245 = any(&v244);
								if v245 {
									'b36: {
										v249 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v239));
										v250 = add_r(v249, splat(8u32 as u32));
										v252 = add64(splat64(v161 as u64), cat_w(v250, R([vdupq_n_u32(0); 1])));
										v253 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v244, v250), 1);
										v255 = cne_r(and_r(v253, splat(1u32 as u32)), splat(0u32 as u32));
										v256 = v255;
										v257 = and_r(v244, v256);
										v258 = any(&v257);
										if v258 {
											v263 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v257, v249), 1);
											v265 = add_r(splat(v164 as u32), mul_r(splat(4u32 as u32), v263));
											v268 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v257, v265), 1);
											v269 = add_r(v268, splat(8u32 as u32));
											v272 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v257, v269), 1);
											v273 = (words1(v272)[first(&v257) & 15] as u32);
											v274 = i5681da0be10e99cc(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v257, v161, v162, v164, v273, v273);
											v275 = bsl_r(v257, splat(if v274 { u32::MAX } else { 0 }), v255);
											v278 = v275;
											break 'b36;
										} else {
											v278 = v255;
											break 'b36;
										}
									}
									'b46: {
										v279 = v278;
										v280 = and_r(v244, v279);
										v281 = any(&v280);
										if v281 {
											v283 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v280, v250), 1);
											{ let i = words1(v250); stj_u32(v280, orr_r(v283, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b46;
										} else {
											break 'b46;
										}
									}
									v288 = bic_r(v244, v148);
									v289 = any(&v288);
									if v289 {
										v292 = bsl_r(v288, add_r(v239, splat(1u32 as u32)), v239);
										(v238, v239) = (v288, v292);
										continue 'l18;
									} else {
										(v295, v296) = (v149, splat(0u32 as u32));
										break 'b28;
									}
								} else {
									(v295, v296) = (v149, splat(0u32 as u32));
									break 'b28;
								}
							} else {
								(v295, v296) = (v149, splat(0u32 as u32));
								break 'b28;
							}
						}
						'l28: loop {
							'b39: {
								v297 = any(&v295);
								if v297 {
									v300 = clt_r(v296, splat(v162 as u32));
									v301 = and_r(v295, v300);
									v302 = any(&v301);
									if v302 {
										'b47: {
											v306 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v296));
											v307 = add_r(v306, splat(12u32 as u32));
											v310 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v301, v307), 1);
											v311 = ceq_r(v310, splat(0u32 as u32));
											v312 = v311;
											v313 = and_r(v301, v312);
											v314 = add_r(v306, splat(4u32 as u32));
											v317 = ld_u32(base_on(&v313, 0u64.wrapping_add((v161 as u64))), ix_on(v313, v314), 1);
											v319 = and_r(v311, cgt_r(v317, splat(0u32 as u32)));
											v320 = v319;
											v321 = and_r(v301, v320);
											v322 = any(&v321);
											if v322 {
												v325 = (words1(v296)[first(&v321) & 15] as u32);
												v326 = i9409bfc0ec25e47f(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v321, v161, v162, v164, v325);
												v327 = bsl_r(v321, splat(if v326 { u32::MAX } else { 0 }), v319);
												v330 = v327;
												break 'b47;
											} else {
												v330 = v319;
												break 'b47;
											}
										}
										'b59: {
											v331 = v330;
											v332 = and_r(v301, v331);
											v333 = any(&v332);
											if v333 {
												v335 = add_r(v306, splat(8u32 as u32));
												v337 = add64(splat64(v161 as u64), cat_w(v335, R([vdupq_n_u32(0); 1])));
												v338 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v332, v335), 1);
												{ let i = words1(v335); stj_u32(v332, orr_r(v338, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v343 = bic_r(v301, v148);
										v344 = any(&v343);
										if v344 {
											v347 = bsl_r(v343, add_r(v296, splat(1u32 as u32)), v296);
											(v295, v296) = (v343, v347);
											continue 'l28;
										} else {
											(v350, v351) = (v149, splat(0u32 as u32));
											break 'b39;
										}
									} else {
										(v350, v351) = (v149, splat(0u32 as u32));
										break 'b39;
									}
								} else {
									(v350, v351) = (v149, splat(0u32 as u32));
									break 'b39;
								}
							}
							'l39: loop {
								'b50: {
									v352 = any(&v350);
									if v352 {
										v355 = clt_r(v351, splat(v162 as u32));
										v356 = and_r(v350, v355);
										v357 = any(&v356);
										if v357 {
											'b60: {
												v361 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v351));
												v362 = add_r(v361, splat(8u32 as u32));
												v365 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v356, v362), 1);
												v368 = cne_r(and_r(v365, splat(8u32 as u32)), splat(0u32 as u32));
												v369 = and_r(v356, v368);
												v370 = any(&v369);
												if v370 {
													v373 = add_r(v361, splat(12u32 as u32));
													{ let i = words1(v373); stj_u32(v369, splat(9u32 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v379 = bic_r(v356, v148);
											v380 = any(&v379);
											if v380 {
												v383 = bsl_r(v379, add_r(v351, splat(1u32 as u32)), v351);
												(v350, v351) = (v379, v383);
												continue 'l39;
											} else {
												(v386, v387, v388, v389, v390, v391, v392) = (v149, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b50;
											}
										} else {
											(v386, v387, v388, v389, v390, v391, v392) = (v149, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b50;
										}
									} else {
										(v386, v387, v388, v389, v390, v391, v392) = (v149, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b50;
									}
								}
								'l50: loop {
									'b63: {
										v393 = any(&v386);
										if v393 {
											v402 = clt_r(v387, splat(v162 as u32));
											v403 = and_r(v386, v402);
											v404 = any(&v403);
											if v404 {
												'b73: {
													v408 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v387));
													v411 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v403, v408), 1);
													v412 = add_r(v408, splat(4u32 as u32));
													v415 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v403, v412), 1);
													v416 = add_r(v408, splat(12u32 as u32));
													v419 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v403, v416), 1);
													v421 = cne_r(v419, splat(0u32 as u32));
													v422 = and_r(v403, v421);
													v423 = bic_r(v403, v422);
													v424 = bic_r(v423, v148);
													v425 = any(&v424);
													if v425 {
														v428 = (words1(v387)[first(&v424) & 15] as u32);
														v429 = i4f6fbe47bd1ea936(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v424, v161, v162, v164, v428);
														(v440, v441, v442, v443, v444, v445, v446) = (v424, splat(0u32 as u32), v388, v389, v390, v391, v392);
														'l72: loop {
															v447 = any(&v440);
															if v447 {
																v450 = clt_r(v441, v415);
																v451 = and_r(v440, v450);
																v452 = any(&v451);
																if v452 {
																	'b92: {
																		v457 = add_r(splat(v164 as u32), mul_r(splat(4u32 as u32), add_r(v411, v441)));
																		v460 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v451, v457), 1);
																		v461 = add_r(v460, splat(20u32 as u32));
																		v464 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v451, v461), 1);
																		v466 = ceq_r(v464, splat(0u32 as u32));
																		v467 = and_r(v451, v466);
																		v468 = bic_r(v451, v467);
																		v470 = ceq_r(v464, splat(2u32 as u32));
																		v471 = and_r(v468, v470);
																		v472 = bsl_r(v471, splat(3u32 as u32), splat(0u32 as u32));
																		v473 = orr_r(v467, v471);
																		v474 = bic_r(v468, v473);
																		v475 = add_r(v460, splat(16u32 as u32));
																		v478 = ld_u32(base_on(&v474, 0u64.wrapping_add((v161 as u64))), ix_on(v474, v475), 1);
																		v480 = ceq_r(v478, splat(4294967295u32 as u32));
																		v481 = bic_r(v474, v480);
																		v483 = bsl_r(v474, bsl_r(v481, splat(2u32 as u32), splat(1u32 as u32)), v472);
																		if v429 {
																			v487 = bsl_r(v451, ceq_r(v483, splat(3u32 as u32)), splat(if v429 { u32::MAX } else { 0 }));
																			v490 = v487;
																			break 'b92;
																		} else {
																			v490 = splat(if v429 { u32::MAX } else { 0 });
																			break 'b92;
																		}
																	}
																	'b103: {
																		v491 = v490;
																		v492 = and_r(v451, v491);
																		v493 = bic_r(v451, v492);
																		v494 = bic_r(v493, v148);
																		v495 = any(&v494);
																		if v495 {
																			'b110: {
																				v498 = ceq_r(v483, splat(0u32 as u32));
																				v499 = and_r(v494, v498);
																				v500 = bic_r(v494, v498);
																				v502 = bsl_r(v499, add_r(v442, splat(1u32 as u32)), v442);
																				v504 = ceq_r(v483, splat(1u32 as u32));
																				v505 = and_r(v500, v504);
																				v506 = bic_r(v500, v504);
																				v508 = bsl_r(v505, add_r(v443, splat(1u32 as u32)), v443);
																				v509 = ceq_r(v483, splat(2u32 as u32));
																				v510 = v509;
																				v511 = and_r(v506, v510);
																				v512 = bic_r(v506, v510);
																				v514 = bsl_r(v511, add_r(v444, splat(1u32 as u32)), v444);
																				v516 = bsl_r(v512, add_r(v445, splat(1u32 as u32)), v445);
																				v517 = and_r(v494, v510);
																				v518 = any(&v517);
																				if v518 {
																					'b117: {
																						v530 = add_r(add_r(v460, splat(48u32 as u32)), splat(4u32 as u32));
																						v533 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v517, v530), 1);
																						v534 = add_r(v460, splat(8u32 as u32));
																						v537 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v517, v534), 1);
																						v538 = ceq_r(v533, v537);
																						v539 = v538;
																						v540 = bic_r(v517, v539);
																						v541 = any(&v540);
																						if v541 {
																							v550 = (words1(v533)[first(&v540) & 15] as u32);
																							v551 = (words1(v537)[first(&v540) & 15] as u32);
																							v552 = i5681da0be10e99cc(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v540, v161, v162, v164, v550, v551);
																							v553 = bsl_r(v540, splat(if v552 { u32::MAX } else { 0 }), v538);
																							v556 = v553;
																							break 'b117;
																						} else {
																							v556 = v538;
																							break 'b117;
																						}
																					}
																					v557 = bsl_r(v517, v556, v509);
																					v544 = v557;
																					break 'b110;
																				} else {
																					v544 = v509;
																					break 'b110;
																				}
																			}
																			v545 = v544;
																			v546 = and_r(v494, v545);
																			v548 = bsl_r(v546, add_r(v446, splat(1u32 as u32)), v446);
																			(v521, v522, v523, v524, v525) = (v502, v508, v514, v516, v548);
																			break 'b103;
																		} else {
																			(v521, v522, v523, v524, v525) = (v442, v443, v444, v445, v446);
																			break 'b103;
																		}
																	}
																	v526 = bic_r(v451, v148);
																	v527 = any(&v526);
																	if v527 {
																		v560 = bsl_r(v526, add_r(v441, splat(1u32 as u32)), v441);
																		(v440, v441, v442, v443, v444, v445, v446) = (v526, v560, v521, v522, v523, v524, v525);
																		continue 'l72;
																	} else {
																		(v432, v433, v434, v435, v436) = (v521, v522, v523, v524, v525);
																		break 'b73;
																	}
																} else {
																	(v432, v433, v434, v435, v436) = (v442, v443, v444, v445, v446);
																	break 'b73;
																}
															} else {
																(v432, v433, v434, v435, v436) = (v442, v443, v444, v445, v446);
																break 'b73;
															}
														}
													} else {
														(v432, v433, v434, v435, v436) = (v388, v389, v390, v391, v392);
														break 'b73;
													}
												}
												v437 = bic_r(v403, v148);
												v438 = any(&v437);
												if v438 {
													v564 = bsl_r(v437, add_r(v387, splat(1u32 as u32)), v387);
													(v386, v387, v388, v389, v390, v391, v392) = (v437, v564, v432, v433, v434, v435, v436);
													continue 'l50;
												} else {
													(v395, v396, v397, v398, v399) = (v432, v433, v434, v436, v435);
													break 'b63;
												}
											} else {
												(v395, v396, v397, v398, v399) = (v388, v389, v390, v392, v391);
												break 'b63;
											}
										} else {
											(v395, v396, v397, v398, v399) = (v388, v389, v390, v392, v391);
											break 'b63;
										}
									}
									if v150 {
										v568 = add_r(splat(v166 as u32), mul_r(splat(4u32 as u32), v395));
										v570 = add_r(v568, mul_r(splat(4u32 as u32), v396));
										v572 = add_r(v570, mul_r(splat(4u32 as u32), v397));
										(v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587) = (v149, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v398, splat(0u32 as u32));
										'l74: loop {
											'b85: {
												v588 = any(&v575);
												if v588 {
													v598 = clt_r(v576, splat(v162 as u32));
													v599 = and_r(v575, v598);
													v600 = any(&v599);
													if v600 {
														'b93: {
															v604 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v576));
															v607 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v599, v604), 1);
															v608 = add_r(v604, splat(4u32 as u32));
															v611 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v599, v608), 1);
															v612 = add_r(v604, splat(12u32 as u32));
															v615 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v599, v612), 1);
															v617 = cne_r(v615, splat(0u32 as u32));
															v618 = and_r(v599, v617);
															v619 = any(&v618);
															if v619 {
																v623 = bsl_r(v618, add_r(v577, splat(1u32 as u32)), v577);
																v624 = (cx.fp as u64).wrapping_add(20144);
																v625 = (((v624 as u64)) as *const u32).read_unaligned();
																v626 = fla((cx.fp as u64).wrapping_add(44032), 176);
																cpy(at((cx.fp as u64).wrapping_add(44032), iota(0), 176), [(v86 as u64); 16], &v618, 176);
																v628 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v618, v626, splat(v625 as u32), v576);
																v629 = fla((cx.fp as u64).wrapping_add(50432), 80);
																i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v618, v626, v628);
																v631 = fla((cx.fp as u64).wrapping_add(62464), 80);
																cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v618, 80);
																v633 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v618, v629, v576, splat(0u32 as u32));
																v634 = lo::<1, 2>(v633);
																v635 = (((v624 as u64)) as *const u32).read_unaligned();
																cpy(at((cx.fp as u64).wrapping_add(44032), iota(0), 176), [(v86 as u64); 16], &v618, 176);
																v637 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v618, v626, splat(v635 as u32), v576);
																i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v618, v626, v637);
																cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v618, 80);
																v640 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v618, v629, v576, splat(1u32 as u32));
																v641 = lo::<1, 2>(v640);
																v642 = ceq_r(v578, splat(0u32 as u32));
																v644 = orr_r(v642, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v634.0[r]), vreinterpretq_s32_u32(v579.0[r])))));
																v645 = ceq_r(v634, v579);
																v649 = orr_r(v644, and_r(v645, clt_r(v641, v580)));
																v650 = and_r(v618, v649);
																v651 = bsl_r(v650, v634, v579);
																v652 = bsl_r(v650, v641, v580);
																v653 = bsl_r(v650, v615, v578);
																(v656, v657, v658, v659, v660) = (v618, v623, v653, v651, v652);
																break 'b93;
															} else {
																(v656, v657, v658, v659, v660) = (v57, v577, v578, v579, v580);
																break 'b93;
															}
														}
														'b105: {
															v661 = bic_r(v599, v656);
															v662 = bic_r(v661, v148);
															v663 = any(&v662);
															if v663 {
																v665 = (words1(v576)[first(&v662) & 15] as u32);
																v666 = i4f6fbe47bd1ea936(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v662, v161, v162, v164, v665);
																(v679, v680, v681, v682, v683, v684, v685, v686, v687) = (v662, splat(0u32 as u32), v581, v582, v583, v584, v585, v586, v587);
																'l104: loop {
																	v688 = any(&v679);
																	if v688 {
																		v691 = clt_r(v680, v611);
																		v692 = and_r(v679, v691);
																		v693 = any(&v692);
																		if v693 {
																			'b122: {
																				v696 = add_r(v607, v680);
																				v698 = add_r(splat(v164 as u32), mul_r(splat(4u32 as u32), v696));
																				v701 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v692, v698), 1);
																				v702 = add_r(v701, splat(24u32 as u32));
																				v705 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v692, v702), 1);
																				v706 = add_r(v701, splat(48u32 as u32));
																				v707 = add_r(v701, splat(20u32 as u32));
																				v710 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v692, v707), 1);
																				v712 = ceq_r(v710, splat(0u32 as u32));
																				v713 = and_r(v692, v712);
																				v714 = bic_r(v692, v713);
																				v716 = ceq_r(v710, splat(2u32 as u32));
																				v717 = and_r(v714, v716);
																				v718 = bsl_r(v717, splat(3u32 as u32), splat(0u32 as u32));
																				v719 = orr_r(v713, v717);
																				v720 = bic_r(v714, v719);
																				v721 = add_r(v701, splat(16u32 as u32));
																				v724 = ld_u32(base_on(&v720, 0u64.wrapping_add((v161 as u64))), ix_on(v720, v721), 1);
																				v726 = ceq_r(v724, splat(4294967295u32 as u32));
																				v727 = bic_r(v720, v726);
																				v729 = bsl_r(v720, bsl_r(v727, splat(2u32 as u32), splat(1u32 as u32)), v718);
																				if v666 {
																					v733 = bsl_r(v692, ceq_r(v729, splat(3u32 as u32)), splat(if v666 { u32::MAX } else { 0 }));
																					v736 = v733;
																					break 'b122;
																				} else {
																					v736 = splat(if v666 { u32::MAX } else { 0 });
																					break 'b122;
																				}
																			}
																			'b126: {
																				v737 = v736;
																				v738 = and_r(v692, v737);
																				v739 = bic_r(v692, v738);
																				v740 = bic_r(v739, v148);
																				v741 = any(&v740);
																				if v741 {
																					v743 = add_r(v701, splat(8u32 as u32));
																					v745 = add64(splat64(v161 as u64), cat_w(v743, R([vdupq_n_u32(0); 1])));
																					v746 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v740, v743), 1);
																					(v759, v760, v761) = (v740, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l125: loop {
																						'b133: {
																							v762 = any(&v759);
																							if v762 {
																								v790 = clt_r(v760, splat(8u32 as u32));
																								v793 = and_r(v790, ceq_r(v761, splat(4294967295u32 as u32)));
																								v794 = and_r(v759, v793);
																								v795 = any(&v794);
																								if v795 {
																									v798 = cne_r(v746, splat(0u32 as u32));
																									v799 = v798;
																									v800 = and_r(v794, v799);
																									v803 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v760)));
																									v806 = ld_u32(base_on(&v800, 0u64.wrapping_add((v161 as u64))), ix_on(v800, v803), 1);
																									v809 = and_r(v798, ceq_r(v806, v746));
																									v810 = and_r(v794, v809);
																									v811 = bsl_r(v810, v760, v761);
																									v812 = bic_r(v794, v148);
																									v813 = any(&v812);
																									if v813 {
																										v817 = bsl_r(v812, add_r(v760, splat(1u32 as u32)), v760);
																										(v759, v760, v761) = (v812, v817, v811);
																										continue 'l125;
																									} else {
																										v764 = v811;
																										break 'b133;
																									}
																								} else {
																									v764 = v761;
																									break 'b133;
																								}
																							} else {
																								v764 = v761;
																								break 'b133;
																							}
																						}
																						'b138: {
																							v765 = add_r(v701, splat(44u32 as u32));
																							{ let i = words1(v765); stj_u32(v740, v764, |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v769 = ceq_r(v764, splat(4294967295u32 as u32));
																							v770 = ceq_r(v729, splat(0u32 as u32));
																							v772 = and_r(v769, v770);
																							v773 = and_r(v740, v772);
																							v775 = bsl_r(v773, add_r(v681, splat(1u32 as u32)), v681);
																							v776 = add_r(v701, splat(28u32 as u32));
																							v778 = add64(splat64(v161 as u64), cat_w(v776, R([vdupq_n_u32(0); 1])));
																							v779 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v740, v776), 1);
																							v781 = cgt_r(v779, v682);
																							v782 = and_r(v740, v781);
																							v783 = ld_u32(base_on(&v782, 0u64.wrapping_add((v161 as u64))), ix_on(v782, v776), 1);
																							v784 = bsl_r(v782, v783, v682);
																							v785 = v770;
																							v786 = and_r(v740, v785);
																							v787 = bic_r(v740, v785);
																							v788 = any(&v786);
																							if v788 {
																								v821 = bsl_r(v786, add_r(v683, splat(1u32 as u32)), v683);
																								v823 = add_r(splat(v166 as u32), mul_r(splat(4u32 as u32), v683));
																								{ let i = words1(v823); stj_u32(v786, v696, |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v829 = v821;
																								break 'b138;
																							} else {
																								v829 = v683;
																								break 'b138;
																							}
																						}
																						'b143: {
																							v830 = any(&v787);
																							if v830 {
																								'b144: {
																									v833 = ceq_r(v729, splat(1u32 as u32));
																									v834 = and_r(v787, v833);
																									v835 = bic_r(v787, v833);
																									v836 = any(&v834);
																									if v836 {
																										v845 = bsl_r(v834, add_r(v684, splat(1u32 as u32)), v684);
																										v847 = add_r(v568, mul_r(splat(4u32 as u32), v684));
																										{ let i = words1(v847); stj_u32(v834, v696, |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v853 = v845;
																										break 'b144;
																									} else {
																										v853 = v684;
																										break 'b144;
																									}
																								}
																								v854 = any(&v835);
																								if v854 {
																									'b157: {
																										v856 = ceq_r(v729, splat(2u32 as u32));
																										v857 = v856;
																										v858 = and_r(v835, v857);
																										v859 = any(&v858);
																										if v859 {
																											'b162: {
																												v862 = add_r(v706, splat(4u32 as u32));
																												v865 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v858, v862), 1);
																												v866 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v858, v743), 1);
																												v867 = ceq_r(v865, v866);
																												v868 = v867;
																												v869 = bic_r(v858, v868);
																												v870 = any(&v869);
																												if v870 {
																													v879 = (words1(v865)[first(&v869) & 15] as u32);
																													v880 = (words1(v866)[first(&v869) & 15] as u32);
																													v881 = i5681da0be10e99cc(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v869, v161, v162, v164, v879, v880);
																													v882 = bsl_r(v869, splat(if v881 { u32::MAX } else { 0 }), v867);
																													v885 = v882;
																													break 'b162;
																												} else {
																													v885 = v867;
																													break 'b162;
																												}
																											}
																											v886 = bsl_r(v858, v885, v856);
																											v873 = v886;
																											break 'b157;
																										} else {
																											v873 = v856;
																											break 'b157;
																										}
																									}
																									'b165: {
																										v874 = v873;
																										v875 = and_r(v835, v874);
																										v876 = bic_r(v835, v874);
																										v877 = any(&v875);
																										if v877 {
																											v889 = bsl_r(v875, add_r(v685, splat(1u32 as u32)), v685);
																											v891 = add_r(v570, mul_r(splat(4u32 as u32), v685));
																											{ let i = words1(v891); stj_u32(v875, v696, |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v897 = v889;
																											break 'b165;
																										} else {
																											v897 = v685;
																											break 'b165;
																										}
																									}
																									v898 = any(&v876);
																									if v898 {
																										'b170: {
																											v900 = and_r(v876, v857);
																											v901 = bic_r(v876, v857);
																											v902 = any(&v900);
																											if v902 {
																												v906 = bsl_r(v900, add_r(v686, splat(1u32 as u32)), v686);
																												v908 = add_r(v570, mul_r(splat(4u32 as u32), v686));
																												{ let i = words1(v908); stj_u32(v900, v696, |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v914 = v906;
																												break 'b170;
																											} else {
																												v914 = v686;
																												break 'b170;
																											}
																										}
																										v915 = any(&v901);
																										if v915 {
																											v918 = bsl_r(v901, add_r(v687, splat(1u32 as u32)), v687);
																											v920 = add_r(v572, mul_r(splat(4u32 as u32), v687));
																											{ let i = words1(v920); stj_u32(v901, v696, |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v839, v840, v841, v842) = (v853, v897, v914, v918);
																											break 'b143;
																										} else {
																											(v839, v840, v841, v842) = (v853, v897, v914, v687);
																											break 'b143;
																										}
																									} else {
																										(v839, v840, v841, v842) = (v853, v897, v686, v687);
																										break 'b143;
																									}
																								} else {
																									(v839, v840, v841, v842) = (v853, v685, v686, v687);
																									break 'b143;
																								}
																							} else {
																								(v839, v840, v841, v842) = (v684, v685, v686, v687);
																								break 'b143;
																							}
																						}
																						(v926, v927, v928) = (v740, splat(0u32 as u32), v706);
																						'l145: loop {
																							'b154: {
																								v929 = any(&v926);
																								if v929 {
																									v934 = clt_r(v927, v705);
																									v935 = and_r(v926, v934);
																									v936 = any(&v935);
																									if v936 {
																										v939 = add_r(v928, splat(8u32 as u32));
																										v942 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v935, v939), 1);
																										v947 = bsl_r(v935, add_r(v928, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v942)))), v928);
																										v948 = bic_r(v935, v148);
																										v949 = any(&v948);
																										if v949 {
																											v953 = bsl_r(v948, add_r(v927, splat(1u32 as u32)), v927);
																											(v926, v927, v928) = (v948, v953, v947);
																											continue 'l145;
																										} else {
																											v931 = v947;
																											break 'b154;
																										}
																									} else {
																										v931 = v928;
																										break 'b154;
																									}
																								} else {
																									v931 = v928;
																									break 'b154;
																								}
																							}
																							if v666 {
																								v956 = add_r(v931, splat(12u32 as u32));
																								v958 = add64(splat64(v161 as u64), cat_w(v956, R([vdupq_n_u32(0); 1])));
																								v959 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v740, v956), 1);
																								{ let i = words1(v956); stj_u32(v740, orr_r(v959, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v749, v750, v751, v752, v753, v754, v755) = (v775, v784, v829, v839, v840, v841, v842);
																								break 'b126;
																							} else {
																								(v749, v750, v751, v752, v753, v754, v755) = (v775, v784, v829, v839, v840, v841, v842);
																								break 'b126;
																							}
																						}
																					}
																				} else {
																					(v749, v750, v751, v752, v753, v754, v755) = (v681, v682, v683, v684, v685, v686, v687);
																					break 'b126;
																				}
																			}
																			v756 = bic_r(v692, v148);
																			v757 = any(&v756);
																			if v757 {
																				v965 = bsl_r(v756, add_r(v680, splat(1u32 as u32)), v680);
																				(v679, v680, v681, v682, v683, v684, v685, v686, v687) = (v756, v965, v749, v750, v751, v752, v753, v754, v755);
																				continue 'l104;
																			} else {
																				(v669, v670, v671, v672, v673, v674, v675) = (v749, v750, v751, v752, v753, v754, v755);
																				break 'b105;
																			}
																		} else {
																			(v669, v670, v671, v672, v673, v674, v675) = (v681, v682, v683, v684, v685, v686, v687);
																			break 'b105;
																		}
																	} else {
																		(v669, v670, v671, v672, v673, v674, v675) = (v681, v682, v683, v684, v685, v686, v687);
																		break 'b105;
																	}
																}
															} else {
																(v669, v670, v671, v672, v673, v674, v675) = (v581, v582, v583, v584, v585, v586, v587);
																break 'b105;
															}
														}
														v676 = bic_r(v599, v148);
														v677 = any(&v676);
														if v677 {
															v969 = bsl_r(v676, add_r(v576, splat(1u32 as u32)), v576);
															(v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587) = (v676, v969, v657, v658, v659, v660, v669, v670, v671, v672, v673, v674, v675);
															continue 'l74;
														} else {
															(v590, v591, v592, v593, v594, v595) = (v657, v670, v669, v658, v659, v660);
															break 'b85;
														}
													} else {
														(v590, v591, v592, v593, v594, v595) = (v577, v582, v581, v578, v579, v580);
														break 'b85;
													}
												} else {
													(v590, v591, v592, v593, v594, v595) = (v577, v582, v581, v578, v579, v580);
													break 'b85;
												}
											}
											if v150 {
												'b100: {
													v972 = v161.wrapping_add(476u64);
													v973 = ib2a77883cb064055(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v149, v161, v162);
													(((v972 as u64)) as *mut u32).write_unaligned(v973);
													(((v161.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v590)[last(&v149)] as u32));
													(((v161.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v591)[last(&v149)] as u32));
													(((v161.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v395)[last(&v149)] as u32));
													(((v165 as u64)) as *mut u32).write_unaligned(v166);
													(((v161.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v396)[last(&v149)] as u32));
													(((v161.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v568)[last(&v149)] as u32));
													(((v161.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v397)[last(&v149)] as u32));
													(((v161.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v570)[last(&v149)] as u32));
													(((v161.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v399)[last(&v149)] as u32));
													(((v161.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v572)[last(&v149)] as u32));
													(((v161.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v592)[last(&v149)] as u32));
													(((v161.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v398)[last(&v149)] as u32));
													v999 = cne_r(v593, splat(0u32 as u32));
													v1000 = and_r(v149, v999);
													v1001 = any(&v1000);
													if v1001 {
														(((v161.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v593)[last(&v1000)] as u32));
														(((v161.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v594)[last(&v1000)] as i32));
														(((v161.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v595)[last(&v1000)] as u32));
														break 'b100;
													} else {
														break 'b100;
													}
												}
												v1012 = v111.wrapping_add(412u64);
												v1014 = (((v161.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1012 as u64)) as *mut u32).write_unaligned(v1014.wrapping_sub(320u32));
												v1018 = cne_r(v590, splat(0u32 as u32));
												v1019 = and_r(v149, v1018);
												v1020 = any(&v1019);
												if v1020 {
													v1022 = v111.wrapping_add(360u64);
													(((v1022 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v593))[last(&v1019)] as u32));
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
		} else {
			return ;
		}
	}
}

/// `chains_finish_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00b8d32773c15635(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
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
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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

/// `consolidate_sort`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00bc59f48b86cc84(cx: Cx) {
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
	i756f251f6c3bb204(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00d4b519153827d8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: i64;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: R<1>;
	let mut v180: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: i64;
	let mut v202: bool;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v225: R<2>;
	let mut v230: R<1>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v248: R<2>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v266: R<2>;
	let mut v273: R<1>;
	let mut v275: R<2>;
	let mut v276: R<1>;
	let mut v262: R<1>;
	let mut v264: R<2>;
	'b5: {
		v2 = k;
		v30 = (l64(a0)[first(&v2) & 15] as u64);
		v32 = eq64(a0, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = (l64(a1)[first(&v2) & 15] as u64);
		v36 = eq64(a1, splat64(v34 as u64));
		v37 = bic_r(v2, v36);
		v38 = orr_r(v33, v37);
		v39 = any(&v38);
		if v39 {
			v42 = ceq_r(a5, splat(0u32 as u32));
			v43 = and_r(v2, v42);
			v44 = bic_r(v2, v43);
			v45 = any(&v44);
			if v45 {
				v52 = ceq_r(a3, splat(6u32 as u32));
				v53 = and_r(v44, v52);
				v54 = add64(a1, splat64(16u64 as u64));
				v55 = lda_u64(v54, v53);
				v56 = ceq_r(a5, splat(1u32 as u32));
				v57 = v56;
				v58 = bic_r(v53, v57);
				v62 = lda_u32(add64(v55, cat_w(bsl_r(v58, splat(324u32 as u32), splat(320u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v64 = bsl_w(v53, cat_w(v62, R([vdupq_n_u32(0); 1])), a2);
				v65 = orr_r(v43, v53);
				v66 = bic_r(v44, v65);
				v67 = any(&v66);
				if v67 {
					'b10: {
						v70 = cle_r(a3, splat(1u32 as u32));
						v71 = ceq_r(a5, splat(2u32 as u32));
						v73 = and_r(v70, v71);
						v74 = and_r(v66, v73);
						v75 = any(&v74);
						if v75 {
							v78 = if0e058276178d9f7(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v74, a1, a4);
							v84 = lda_u32(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v78, splat(65535u32 as u32)))), R([vdupq_n_u32(0); 1]))), v74);
							v86 = bsl_w(v74, cat_w(v84, R([vdupq_n_u32(0); 1])), v64);
							v87 = orr_r(v65, v74);
							(v90, v91) = (v87, v86);
							break 'b10;
						} else {
							(v90, v91) = (v65, v64);
							break 'b10;
						}
					}
					v92 = bic_r(v66, v90);
					v93 = any(&v92);
					if v93 {
						'b15: {
							v95 = ceq_r(a3, splat(0u32 as u32));
							v96 = ceq_r(a5, splat(3u32 as u32));
							v98 = and_r(v95, v96);
							v99 = and_r(v92, v98);
							v100 = any(&v99);
							if v100 {
								v103 = add64(a1, splat64(8u64 as u64));
								v104 = lda_u64(v103, v99);
								v105 = add64(a1, splat64(32u64 as u64));
								v106 = lda_u64(v103, v99);
								v107 = i8992e1fb428eafb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v99, v104, v105, v106, a4);
								v109 = bsl_w(v99, cat_w(v107, R([vdupq_n_u32(0); 1])), v91);
								v110 = orr_r(v90, v99);
								(v113, v114) = (v110, v109);
								break 'b15;
							} else {
								(v113, v114) = (v90, v91);
								break 'b15;
							}
						}
						v115 = bic_r(v92, v113);
						v116 = any(&v115);
						if v116 {
							'b20: {
								v120 = and_r(v95, ceq_r(a5, splat(4u32 as u32)));
								v121 = and_r(v115, v120);
								v122 = any(&v121);
								if v122 {
									v125 = add64(a1, splat64(8u64 as u64));
									v126 = lda_u64(v125, v121);
									v127 = add64(a1, splat64(32u64 as u64));
									v128 = lda_u64(v125, v121);
									v129 = i95f2562492dd9ceb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v121, v126, v127, v128, a4);
									v131 = bsl_w(v121, cat_w(v129, R([vdupq_n_u32(0); 1])), v114);
									v132 = orr_r(v113, v121);
									(v135, v136) = (v132, v131);
									break 'b20;
								} else {
									(v135, v136) = (v113, v114);
									break 'b20;
								}
							}
							v137 = bic_r(v115, v135);
							v138 = any(&v137);
							if v138 {
								'b25: {
									v140 = ceq_r(a3, splat(2u32 as u32));
									v141 = ceq_r(a3, splat(3u32 as u32));
									v144 = and_r(orr_r(v140, v141), v56);
									v145 = and_r(v137, v144);
									v146 = any(&v145);
									if v146 {
										v149 = i86606a0769b52401(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v145, a1, a4);
										v151 = ceq_r(v149, splat(4294967295u32 as u32));
										v152 = bic_r(v145, v151);
										v153 = ((-1i64 as i32) as i64);
										v156 = bsl_w(v145, bsl_w(v152, cat_w(v149, R([vdupq_n_u32(0); 1])), splat64(v153 as u64)), v136);
										v157 = orr_r(v135, v145);
										(v160, v161) = (v157, v156);
										break 'b25;
									} else {
										(v160, v161) = (v135, v136);
										break 'b25;
									}
								}
								v162 = bic_r(v137, v160);
								v163 = any(&v162);
								if v163 {
									'b30: {
										v166 = and_r(v140, v71);
										v167 = and_r(v162, v166);
										v168 = any(&v167);
										if v168 {
											v171 = if0e058276178d9f7(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v167, a1, a4);
											v180 = lda_u32(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v171, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))))), R([vdupq_n_u32(0); 1]))), v167);
											v182 = bsl_w(v167, cat_w(v180, R([vdupq_n_u32(0); 1])), v161);
											v183 = orr_r(v160, v167);
											(v186, v187) = (v183, v182);
											break 'b30;
										} else {
											(v186, v187) = (v160, v161);
											break 'b30;
										}
									}
									v188 = bic_r(v162, v186);
									v189 = any(&v188);
									if v189 {
										'b37: {
											v192 = and_r(v141, v96);
											v193 = and_r(v188, v192);
											v194 = any(&v193);
											if v194 {
												'b38: {
													v197 = i86606a0769b52401(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v193, a1, a4);
													v199 = ceq_r(v197, splat(4294967295u32 as u32));
													v200 = bic_r(v193, v199);
													v201 = ((-1i64 as i32) as i64);
													v202 = any(&v200);
													if v202 {
														v210 = i3095e96d21059d18(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v200, a1, v197, a4);
														v211 = bsl_w(v200, v210, splat64(v201 as u64));
														v214 = v211;
														break 'b38;
													} else {
														v214 = splat64(v201 as u64);
														break 'b38;
													}
												}
												v215 = bsl_w(v193, v214, v187);
												v216 = orr_r(v186, v193);
												(v205, v206) = (v216, v215);
												break 'b37;
											} else {
												(v205, v206) = (v186, v187);
												break 'b37;
											}
										}
										v207 = bic_r(v188, v205);
										v208 = any(&v207);
										if v208 {
											'b43: {
												v220 = and_r(ceq_r(a3, splat(4u32 as u32)), v71);
												v221 = and_r(v207, v220);
												v222 = any(&v221);
												if v222 {
													v225 = lda_u64(v54, v221);
													v230 = lda_u32(add64(v225, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v221);
													v232 = bsl_w(v221, cat_w(v230, R([vdupq_n_u32(0); 1])), v206);
													v233 = orr_r(v205, v221);
													(v236, v237) = (v233, v232);
													break 'b43;
												} else {
													(v236, v237) = (v205, v206);
													break 'b43;
												}
											}
											v238 = bic_r(v207, v236);
											v239 = any(&v238);
											if v239 {
												'b50: {
													v243 = and_r(ceq_r(a3, splat(5u32 as u32)), v71);
													v244 = and_r(v238, v243);
													v245 = any(&v244);
													if v245 {
														v248 = fla((cx.fp as u64).wrapping_add(1536), 8);
														{ let i = words1(iota(0)); stj_u64(v244, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v250 = ia354d475669a2a09(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v244, a1, a4, v248);
														v251 = v250;
														v252 = and_r(v244, v251);
														v253 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
														v254 = bsl_w(v252, v253, v237);
														v255 = orr_r(v236, v252);
														v256 = bic_r(v244, v255);
														v257 = any(&v256);
														if v257 {
															v266 = lda_u64(v54, v256);
															v273 = lda_u32(add64(v266, add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v256);
															v275 = bsl_w(v256, cat_w(v273, R([vdupq_n_u32(0); 1])), v254);
															v276 = orr_r(v255, v256);
															(v260, v261) = (v276, v275);
															break 'b50;
														} else {
															(v260, v261) = (v255, v254);
															break 'b50;
														}
													} else {
														(v260, v261) = (v236, v237);
														break 'b50;
													}
												}
												v262 = bic_r(v238, v260);
												v264 = bsl_w(v262, cat_w(a4, R([vdupq_n_u32(0); 1])), v261);
												v49 = v264;
												break 'b5;
											} else {
												v49 = v237;
												break 'b5;
											}
										} else {
											v49 = v206;
											break 'b5;
										}
									} else {
										v49 = v187;
										break 'b5;
									}
								} else {
									v49 = v161;
									break 'b5;
								}
							} else {
								v49 = v136;
								break 'b5;
							}
						} else {
							v49 = v114;
							break 'b5;
						}
					} else {
						v49 = v91;
						break 'b5;
					}
				} else {
					v49 = v64;
					break 'b5;
				}
			} else {
				v49 = a2;
				break 'b5;
			}
		} else {
			v47 = i08f94ad9418b684a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v30, v34, a2, a3, a4, a5);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `wave_retract_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00db7bbe060d9792(cx: Cx) {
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
	i3c57ae6faa76ee88(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `text_hex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0106a54539b5c076(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v103: R<1>;
	'b5: {
		v4 = k;
		v16 = (l64(a0)[first(&v4) & 15] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v4, v18);
		v20 = any(&v19);
		if v20 {
			v22 = clt_r(a1, a2);
			v23 = v22;
			v24 = and_r(v4, v23);
			v27 = lda_u8(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v24);
			v31 = and_r(v22, ceq_r(v27, splat((43i64 as i32) as u32)));
			v32 = and_r(v4, v31);
			v34 = bsl_r(v32, add_r(a1, splat(1u32 as u32)), a1);
			v36 = ceq_r(v34, a2);
			v37 = and_r(v4, v36);
			v38 = bic_r(v4, v37);
			v39 = any(&v38);
			if v39 {
				(v47, v48, v49, v50, v51) = (v38, v34, splat(4294967295u32 as u32), v37, splat64(0u64 as u64));
				'l6: loop {
					'b11: {
						v52 = any(&v47);
						if v52 {
							v62 = clt_r(v48, a2);
							v63 = and_r(v47, v62);
							v64 = any(&v63);
							if v64 {
								v69 = lda_u8(add64(a0, cat_w(v48, R([vdupq_n_u32(0); 1]))), v63);
								v70 = v69;
								v71 = sub_r(v70, splat(48u32 as u32));
								v73 = clt_r(v71, splat(10u32 as u32));
								v74 = bic_r(v63, v73);
								v76 = sub_r(orr_r(v70, splat(32u32 as u32)), splat(97u32 as u32));
								v78 = clt_r(v76, splat(6u32 as u32));
								v79 = bic_r(v74, v78);
								v82 = bsl_r(v74, bsl_r(v79, splat(16u32 as u32), add_r(v76, splat(10u32 as u32))), v71);
								v84 = ceq_r(v82, splat(16u32 as u32));
								v85 = and_r(v63, v84);
								v86 = bsl_r(v85, splat(4294967295u32 as u32), v49);
								v87 = orr_r(v50, v85);
								v88 = bic_r(v63, v87);
								v89 = mul64(v51, splat64(16u64 as u64));
								v92 = bsl_w(v88, add64(v89, cat_w(v82, R([vdupq_n_u32(0); 1]))), v51);
								v94 = lt64(splat64(4294967295u64 as u64), v92);
								v95 = and_r(v88, v94);
								v96 = bsl_r(v95, splat(4294967295u32 as u32), v86);
								v97 = orr_r(v87, v95);
								v98 = bic_r(v63, v97);
								v99 = any(&v98);
								if v99 {
									v103 = bsl_r(v98, add_r(v48, splat(1u32 as u32)), v48);
									(v47, v48, v49, v50, v51) = (v98, v103, v96, v97, v92);
									continue 'l6;
								} else {
									(v54, v55, v56) = (v97, v92, v96);
									break 'b11;
								}
							} else {
								(v54, v55, v56) = (v50, v51, v49);
								break 'b11;
							}
						} else {
							(v54, v55, v56) = (v50, v51, v49);
							break 'b11;
						}
					}
					v57 = bic_r(v38, v54);
					v59 = bsl_r(v57, (lo::<1, 2>(v55)), v56);
					v43 = v59;
					break 'b5;
				}
			} else {
				v43 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v41 = iaa5545fa7ba5545c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v16, a1, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `rl_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0130cf6b9bd99b69(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v19: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v31: u32;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: u32;
	let mut v54: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		if ((a1 == 0u32)) {
			v19 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v15 = a0.wrapping_add(320u64);
				v16 = (((v15 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v16)) {
					(v21, v22, v23, v24) = (v1, 0u32, v10, v6);
					'l6: loop {
						'b10: {
							v31 = (((base_on(&v21, (a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v22).wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							if ((v31 == a1)) {
								v41 = if any(&v21) { v22 } else { v23 };
								v42 = orr_r(v24, v21);
								(v45, v46) = (v42, v41);
								break 'b10;
							} else {
								(v45, v46) = (v24, v23);
								break 'b10;
							}
						}
						v47 = bic_r(v21, v45);
						v48 = any(&v47);
						if v48 {
							v51 = if any(&v47) { v22.wrapping_add(1u32) } else { v22 };
							if v48 {
								v54 = (((v15 as u64)) as *const u32).read_unaligned();
								if ((v51 < v54)) {
									(v21, v22, v23, v24) = (v47, v51, v46, v45);
									continue 'l6;
								} else {
									(v34, v35) = (v45, v46);
									break 'b7;
								}
							} else {
								(v34, v35) = (v45, v46);
								break 'b7;
							}
						} else {
							(v34, v35) = (v45, v46);
							break 'b7;
						}
					}
				} else {
					(v34, v35) = (v6, v10);
					break 'b7;
				}
			}
			v36 = bic_r(v1, v34);
			v37 = if any(&v36) { 4294967295u32 } else { v35 };
			v19 = v37;
			break 'b3;
		}
	}
	return v19;
}

/// `ix_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01373e580b5ef9bc(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: u64;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v100: bool;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v143: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v117: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: u64;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v139: R<1>;
	'b5: {
		v0 = k;
		v19 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(256u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a0.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0 as u64)) as *const u64).read_unaligned();
		v32 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v35 = bsl_r(v0, { let w0 = words1(a1); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v36 = bsl_r(v0, { let w0 = words1(a2); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v38 = cne_r(v35, v36);
		v39 = and_r(v0, v38);
		v40 = clt_r(v35, v36);
		v41 = bic_r(v0, v39);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v45 = cge_r(v35, splat(v21 as u32));
				v46 = and_r(v41, v45);
				v47 = any(&v46);
				if v47 {
					v53 = ia06023fe4ed3e2b5(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, v23, sub_r(v35, splat(v21 as u32)));
					v54 = a0.wrapping_add(40u64);
					v56 = i83b85e3ba099451b(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, v54, bsl_r(v46, { let w0 = words1(a1); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v53);
					v58 = i83b85e3ba099451b(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, v54, bsl_r(v46, { let w0 = words1(a2); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v53);
					v60 = ne64(v56, v58);
					v61 = bic_r(v46, v60);
					v63 = and_r(lt64s(v56, v58), splat(1));
					v68 = bsl_r(v46, cne_r(bsl_r(v61, and_r(clt_r(a1, a2), splat(1)), v63), R([vdupq_n_u32(0); 1])), v40);
					v69 = orr_r(v39, v46);
					(v72, v73) = (v69, v68);
					break 'b6;
				} else {
					(v72, v73) = (v39, v40);
					break 'b6;
				}
			}
			v74 = bic_r(v41, v72);
			v75 = any(&v74);
			if v75 {
				'b12: {
					v78 = cge_r(v35, splat(v25 as u32));
					v79 = and_r(v74, v78);
					v80 = any(&v79);
					if v80 {
						v84 = add_r(splat(v27 as u32), mul_r(v35, splat(120u32 as u32)));
						v85 = add_r(v84, splat(0u32 as u32));
						v88 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v79, v85), 1);
						(v96, v97, v98, v99) = (v79, splat(0u32 as u32), v73, v72);
						'l11: loop {
							'b19: {
								v100 = any(&v96);
								if v100 {
									v110 = clt_r(v97, v88);
									v111 = and_r(v96, v110);
									v112 = any(&v111);
									if v112 {
										v117 = add64(add64(splat64(v29 as u64), cat_w(v84, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
										v121 = lda_u16(add64(v117, cat_w(mul_r(splat(2u32 as u32), v97), R([vdupq_n_u32(0); 1]))), v111);
										v122 = v121;
										v123 = a0.wrapping_add(40u64);
										v125 = i83b85e3ba099451b(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v111, v123, bsl_r(v111, { let w0 = words1(a1); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v122);
										v127 = i83b85e3ba099451b(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v111, v123, bsl_r(v111, { let w0 = words1(a2); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v122);
										v129 = ne64(v125, v127);
										v130 = and_r(v111, v129);
										v132 = bsl_r(v130, lt64s(v125, v127), v98);
										v133 = orr_r(v99, v130);
										v134 = bic_r(v111, v133);
										v135 = any(&v134);
										if v135 {
											v139 = bsl_r(v134, add_r(v97, splat(1u32 as u32)), v97);
											(v96, v97, v98, v99) = (v134, v139, v132, v133);
											continue 'l11;
										} else {
											(v102, v103) = (v133, v132);
											break 'b19;
										}
									} else {
										(v102, v103) = (v99, v98);
										break 'b19;
									}
								} else {
									(v102, v103) = (v99, v98);
									break 'b19;
								}
							}
							v104 = bic_r(v79, v102);
							v106 = bsl_r(v104, clt_r(a1, a2), v103);
							v107 = orr_r(v102, v104);
							(v91, v92) = (v107, v106);
							break 'b12;
						}
					} else {
						(v91, v92) = (v72, v73);
						break 'b12;
					}
				}
				v93 = bic_r(v74, v91);
				v94 = any(&v93);
				if v94 {
					v143 = add_r(splat(v32 as u32), mul_r(splat(8u32 as u32), a1));
					v146 = ld_u64((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v93, v143), 1);
					v148 = and_r((lo::<1, 2>(v146)), splat(v34 as u32));
					v150 = add_r(splat(v32 as u32), mul_r(splat(8u32 as u32), a2));
					v153 = ld_u64((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v93, v150), 1);
					v155 = and_r((lo::<1, 2>(v153)), splat(v34 as u32));
					v157 = cne_r(v148, v155);
					v158 = and_r(v93, v157);
					v160 = bsl_r(v158, clt_r(v148, v155), v92);
					v161 = orr_r(v91, v158);
					v162 = bic_r(v93, v161);
					v164 = bsl_r(v162, clt_r(a1, a2), v160);
					v50 = v164;
					break 'b5;
				} else {
					v50 = v92;
					break 'b5;
				}
			} else {
				v50 = v73;
				break 'b5;
			}
		} else {
			v50 = v40;
			break 'b5;
		}
	}
	return v50;
}

/// `enc_dict_limit`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0165348bb16c24c4(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v4: R<1>;
	let mut v13: bool;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u64;
	let mut v24: u64;
	let mut v22: bool;
	let mut v38: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v43: u64;
	let mut v47: bool;
	let mut v44: bool;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v65: u32;
	let mut v60: u64;
	let mut v72: u32;
	'b3: {
		v4 = k;
		v13 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v15 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		if v13 {
			v24 = 0u64;
			break 'b3;
		} else {
			'b6: {
				v22 = (v15 < 32u32);
				if v22 {
					v38 = v15;
					break 'b6;
				} else {
					v38 = 32u32;
					break 'b6;
				}
			}
			if ((1u32 < v38)) {
				(v26, v27) = (1u32, 0u64);
				'l9: loop {
					'b12: {
						v28 = (v17 as u64);
						v29 = (v26 as u64);
						v33 = v28.wrapping_mul(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
						if ((v33 >= v19)) {
							v43 = v27;
							break 'b12;
						} else {
							v47 = any(&v4);
							if v47 {
								'b21: {
									v51 = v19.wrapping_sub(v33).wrapping_sub(1u64).wrapping_mul(64u64);
									v53 = v51.checked_div(((v15 as u64))).unwrap_or(0);
									v54 = 1u64.wrapping_shl(v29 as u32);
									if ((v54 < v53)) {
										v60 = v54;
										break 'b21;
									} else {
										v60 = v53;
										break 'b21;
									}
								}
								if ((v60 > v27)) {
									v43 = v60;
									break 'b12;
								} else {
									v43 = v27;
									break 'b12;
								}
							} else {
								v43 = v27;
								break 'b12;
							}
						}
					}
					v44 = any(&v4);
					if v44 {
						v65 = v26.wrapping_add(1u32);
						if v44 {
							'b26: {
								if v22 {
									v72 = v15;
									break 'b26;
								} else {
									v72 = 32u32;
									break 'b26;
								}
							}
							if ((v65 < v72)) {
								(v26, v27) = (v65, v43);
								continue 'l9;
							} else {
								v24 = v43;
								break 'b3;
							}
						} else {
							v24 = v43;
							break 'b3;
						}
					} else {
						v24 = v43;
						break 'b3;
					}
				}
			} else {
				v24 = 0u64;
				break 'b3;
			}
		}
	}
	return v24;
}

/// `phase_kill`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0194e5c5f0b6c33f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	'b3: {
		v2 = k;
		v18 = (((a1 as u64)) as *const u64).read_unaligned();
		v20 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v31 = mul_r(splat(4u32 as u32), a2);
		v32 = add_r(splat(v20 as u32), v31);
		v35 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v2, v32), 1);
		v36 = i8e5dab67cfca941b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v2, a0, v22, v35);
		v37 = add_r(splat(v24 as u32), v31);
		v40 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v2, v37), 1);
		v41 = cne_r(v40, splat(1u32 as u32));
		v44 = and_r(v41, ceq_r(v36, splat(4294967295u32 as u32)));
		v45 = and_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(2u32 as u32)); let b = bits(&v45); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v52 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
		v55 = and_r(v52, cne_r(v36, splat(4294967295u32 as u32)));
		v56 = and_r(v2, v55);
		v57 = any(&v56);
		if v57 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v56); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v64 = and_r(v52, splat(if ((v26 != 0u64)) { u32::MAX } else { 0 }));
		v65 = v64;
		v66 = and_r(v2, v65);
		v68 = (((base_on(&v66, (v28.wrapping_add(8u64) as u64)) as u64)) as *const u32).read_unaligned();
		v70 = and_r(v64, splat(if ((v68 != 0u32)) { u32::MAX } else { 0 }));
		v71 = v70;
		v72 = and_r(v2, v71);
		v73 = any(&v72);
		if v73 {
			v75 = id33c3a2f71a6ee91(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v72, a0, a1, a2);
			v77 = bsl_r(v72, ceq_r(v75, R([vdupq_n_u32(0); 1])), v70);
			v80 = v77;
			break 'b9;
		} else {
			v80 = v70;
			break 'b9;
		}
	}
	'b12: {
		v81 = v80;
		v82 = and_r(v2, v81);
		v83 = any(&v82);
		if v83 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v82); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b12;
		} else {
			break 'b12;
		}
	}
	v89 = add_r(splat(v30 as u32), v31);
	v91 = add64(splat64(v18 as u64), cat_w(v89, R([vdupq_n_u32(0); 1])));
	v92 = v41;
	v93 = bic_r(v2, v92);
	{ let i = words1(v89); stj_u32(v2, bsl_r(v93, splat(4294967295u32 as u32), v36), |j| ((0u64.wrapping_add((v18 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `order_fences_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01a6fac591a68377(cx: Cx) {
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
	ibb7762337d63eda5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

