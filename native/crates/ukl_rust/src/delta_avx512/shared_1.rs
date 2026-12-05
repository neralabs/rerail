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

/// `consolidate_passes_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0034f7674165d7b6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v46: u32;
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
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v93: u32;
	let mut v94: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: u32;
	let mut v100: bool;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v103: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v122: u64;
	let mut v125: u64;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v134: R<1>;
	let mut v158: u32;
	let mut v142: u64;
	let mut v143: u32;
	let mut v149: u32;
	let mut v150: R<1>;
	let mut v154: R<1>;
	let mut v152: R<1>;
	let mut v155: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v36 = 0u32;
	v44 = false;
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v5, v59);
	v61 = bic_r(v5, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if v62 {
				if ((0u32 < v46)) {
					(v66, v67, v68, v69) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l8: loop {
						'b13: {
							v75 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v76 = a4.wrapping_add(v75);
							v77 = a5.wrapping_add(v75);
							v81 = v76.wrapping_add((((32u32.wrapping_add(v47) as u64)).wrapping_mul(4u64)));
							v82 = (((v81 as u64)) as *const u32).read_unaligned();
							v83 = (v82 == 0u32);
							if v83 {
								(v105, v106) = (splat(if v83 { u32::MAX } else { 0 }), v67);
								break 'b13;
							} else {
								v93 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v94 = (v93 != 0u32);
								v95 = splat(if v94 { u32::MAX } else { 0 });
								v96 = bic_r(v61, v95);
								v98 = (((base_on(&v96, (v77.wrapping_add(364u64) as u64)) as u64)) as *const u32).read_unaligned();
								v100 = (v94 | ((v98 != 0u32)));
								v101 = bsl_r(v61, splat(if v100 { u32::MAX } else { 0 }), v67);
								v102 = v100;
								v103 = bsl_r(v61, splat(if v102 { u32::MAX } else { 0 }), splat(if v83 { u32::MAX } else { 0 }));
								(v105, v106) = (v103, v101);
								break 'b13;
							}
						}
						'b16: {
							v107 = v105;
							v108 = and_r(v61, v107);
							v109 = any(&v108);
							if v109 {
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v108, v76, a3, 0u32);
								v114 = v108;
								break 'b16;
							} else {
								v114 = v35;
								break 'b16;
							}
						}
						'b21: {
							v115 = bic_r(v61, v114);
							v116 = bic_r(v115, v60);
							v117 = any(&v116);
							if v117 {
								'b22: {
									v122 = a1.wrapping_add((((v66.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
									v125 = a2.wrapping_add(((v66.wrapping_mul(v51) as u64)));
									v126 = i0c2d9383d9e27cc4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v116, v52, v122, v125, a3, v76, v77);
									if v126 {
										v132 = bsl_r(v116, splat(1u32 as u32), v68);
										v136 = v132;
										break 'b22;
									} else {
										v134 = bsl_r(v116, splat(0u32 as u32), v68);
										v136 = v134;
										break 'b22;
									}
								}
								'b29: {
									(((v81 as u64)) as *mut u32).write_unaligned((words1(v136)[last(&v116)] as u32));
									if v126 {
										v142 = v76.wrapping_add((((160u32.wrapping_add(v47) as u64)).wrapping_mul(4u64)));
										v143 = (((v142 as u64)) as *const u32).read_unaligned();
										(((v142 as u64)) as *mut u32).write_unaligned(v143.wrapping_add(1u32));
										break 'b29;
									} else {
										break 'b29;
									}
								}
								'b34: {
									if v126 {
										v149 = id485317f116f11a0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v116, v52, v122, v125, a3, v76, v77);
										v150 = bsl_r(v116, splat(v149 as u32), v69);
										v154 = v150;
										break 'b34;
									} else {
										v152 = bsl_r(v116, splat(0u32 as u32), v69);
										v154 = v152;
										break 'b34;
									}
								}
								v155 = (words1(v154)[first(&v116) & 15] as u32);
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v116, v76, a3, v155);
								(v129, v130) = (v136, v154);
								break 'b21;
							} else {
								(v129, v130) = (v68, v69);
								break 'b21;
							}
						}
						if v62 {
							v158 = v66.wrapping_add(1u32);
							if v62 {
								if ((v158 < v46)) {
									(v66, v67, v68, v69) = (v158, v106, v129, v130);
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v62 {
			i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `state_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0048afd47fb3751c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	'b3: {
		v0 = k;
		v5 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = i08059ca68a0b3f78(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, splat64(a0 as u64), splat(a1 as u32), v5, v11, a2);
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `enc_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0077703427c20210(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v46: u32;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v57: u32;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v194: R<2>;
	let mut v195: u64;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v202: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v205: R<2>;
	let mut v209: u64;
	let mut v73: bool;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v81: R<1>;
	let mut v93: bool;
	let mut v239: bool;
	let mut v88: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v110: R<1>;
	let mut v95: R<1>;
	let mut v99: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v247: R<1>;
	let mut v259: bool;
	let mut v117: R<1>;
	let mut v124: bool;
	let mut v254: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v267: R<1>;
	let mut v279: bool;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v274: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v304: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v289: R<1>;
	let mut v293: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v155: bool;
	let mut v311: R<1>;
	let mut v316: bool;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v185: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v174: R<1>;
	let mut v157: R<1>;
	let mut v161: R<1>;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v334: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v347: bool;
	let mut v181: R<1>;
	let mut v342: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v367: R<1>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v349: R<1>;
	let mut v357: R<1>;
	let mut v378: R<1>;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v28 = add64(a0, splat64(184u64 as u64));
		v29 = lda_u64(v28, v3);
		v31 = lda_u32(add64(v29, splat64(0u64 as u64)), v3);
		v33 = cgt_r(v31, splat(1u32 as u32));
		v34 = bic_r(v3, v33);
		v35 = bsl_r(v34, splat(1u32 as u32), v31);
		v36 = lda_u64(v28, v3);
		v38 = lda_u32(add64(v36, splat64(12u64 as u64)), v3);
		v40 = ceq_r(v38, splat(2u32 as u32));
		v41 = and_r(v3, v40);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v46 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
				if ((v46 > 1u32)) {
					v57 = v46;
					break 'b6;
				} else {
					v57 = 1u32;
					break 'b6;
				}
			}
			v58 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v41, a3, 1u32, 16u32, 4u32);
			v59 = mul_r(splat(24u32 as u32), v35);
			v60 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v41, a3, 1u32, v59, 4u32);
			v61 = ceq_r(v58, splat(4294967295u32 as u32));
			v64 = orr_r(v61, ceq_r(v60, splat(4294967295u32 as u32)));
			v65 = and_r(v41, v64);
			v66 = bic_r(v41, v65);
			v67 = any(&v66);
			if v67 {
				(v71, v72) = (v66, splat(0u32 as u32));
				'l14: loop {
					'b22: {
						v73 = any(&v71);
						if v73 {
							v76 = clt_r(v72, splat(16u32 as u32));
							v77 = and_r(v71, v76);
							v78 = any(&v77);
							if v78 {
								v81 = add_r(v58, v72);
								{ let i = words1(v81); stj_u32(v77, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v78 {
									v88 = bsl_r(v77, add_r(v72, splat(4u32 as u32)), v72);
									(v71, v72) = (v77, v88);
									continue 'l14;
								} else {
									(v91, v92) = (v66, splat(0u32 as u32));
									break 'b22;
								}
							} else {
								(v91, v92) = (v66, splat(0u32 as u32));
								break 'b22;
							}
						} else {
							(v91, v92) = (v66, splat(0u32 as u32));
							break 'b22;
						}
					}
					'l22: loop {
						'b32: {
							v93 = any(&v91);
							if v93 {
								v105 = clt_r(v92, v59);
								v106 = and_r(v91, v105);
								v107 = any(&v106);
								if v107 {
									v110 = add_r(v60, v92);
									{ let i = words1(v110); stj_u32(v106, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v107 {
										v117 = bsl_r(v106, add_r(v92, splat(4u32 as u32)), v92);
										(v91, v92) = (v106, v117);
										continue 'l22;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							} else {
								break 'b32;
							}
						}
						v95 = add_r(v58, splat(0u32 as u32));
						{ let i = words1(v95); stj_u32(v66, v31, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v99 = add_r(v58, splat(4u32 as u32));
						{ let i = words1(v99); stj_u32(v66, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v120, v121, v122, v123) = (v66, splat(0u32 as u32), splat(4294967295u32 as u32), v65);
						'l38: loop {
							'b50: {
								v124 = any(&v120);
								if v124 {
									v132 = clt_r(v121, v31);
									v133 = and_r(v120, v132);
									v134 = any(&v133);
									if v134 {
										'b63: {
											v138 = add_r(v60, mul_r(v121, splat(24u32 as u32)));
											v139 = 64u32.wrapping_mul(v57);
											v140 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v133, a3, 1u32, v139, 8u32);
											v142 = ceq_r(v140, splat(4294967295u32 as u32));
											v143 = and_r(v133, v142);
											v144 = bsl_r(v143, splat(4294967295u32 as u32), v122);
											v145 = orr_r(v123, v143);
											v146 = bic_r(v133, v145);
											v147 = any(&v146);
											if v147 {
												(v153, v154) = (v146, splat(0u32 as u32));
												'l62: loop {
													'b75: {
														v155 = any(&v153);
														if v155 {
															v169 = clt_r(v154, splat(v139 as u32));
															v170 = and_r(v153, v169);
															v171 = any(&v170);
															if v171 {
																v174 = add_r(v140, v154);
																{ let i = words1(v174); stj_u32(v170, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v171 {
																	v181 = bsl_r(v170, add_r(v154, splat(4u32 as u32)), v154);
																	(v153, v154) = (v170, v181);
																	continue 'l62;
																} else {
																	break 'b75;
																}
															} else {
																break 'b75;
															}
														} else {
															break 'b75;
														}
													}
													v157 = add_r(v138, splat(0u32 as u32));
													{ let i = words1(v157); stj_u32(v146, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v161 = add_r(v138, splat(8u32 as u32));
													{ let i = words1(v161); stj_u32(v146, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													i5ee344bfe84cbff9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v146, a1, add_r(v138, splat(16u32 as u32)), v140, v46, 8u32);
													break 'b63;
												}
											} else {
												break 'b63;
											}
										}
										if v147 {
											v185 = bsl_r(v146, add_r(v121, splat(1u32 as u32)), v121);
											(v120, v121, v122, v123) = (v146, v185, v144, v145);
											continue 'l38;
										} else {
											(v126, v127) = (v145, v144);
											break 'b50;
										}
									} else {
										(v126, v127) = (v123, v122);
										break 'b50;
									}
								} else {
									(v126, v127) = (v123, v122);
									break 'b50;
								}
							}
							v128 = bic_r(v66, v126);
							v129 = any(&v128);
							if v129 {
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v128, a1, add_r(v58, splat(8u32 as u32)), v60, v31, 4u32);
								v190 = bsl_r(v128, v58, v127);
								v191 = orr_r(v126, v128);
								(v50, v51) = (v191, v190);
								break 'b5;
							} else {
								(v50, v51) = (v126, v127);
								break 'b5;
							}
						}
					}
				}
			} else {
				(v50, v51) = (v65, splat(4294967295u32 as u32));
				break 'b5;
			}
		} else {
			(v50, v51) = (v8, splat(v11 as u32));
			break 'b5;
		}
	}
	'b13: {
		v52 = bic_r(v3, v50);
		v53 = any(&v52);
		if v53 {
			'b15: {
				v194 = fla((cx.fp as u64).wrapping_add(8192), 216);
				v195 = (l64(a0)[first(&v52) & 15] as u64);
				v197 = eq64(a0, splat64(v195 as u64));
				v198 = bic_r(v52, v197);
				v199 = any(&v198);
				if v199 {
					i50228387161a5d49(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a0);
					v205 = fla((cx.fp as u64).wrapping_add(32768), 216);
					cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(32768), &v52, 216);
					break 'b15;
				} else {
					idcd791811c813085(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, v195);
					v209 = (cx.fp as u64).wrapping_add(32768);
					cpy(at((cx.fp as u64).wrapping_add(8192), iota(0), 216), [(v209 as u64); 16], &v52, 216);
					break 'b15;
				}
			}
			v213 = ld_u32(((cx.fp as u64).wrapping_add(8192).wrapping_add(12u64)) as *const u8, iota(0), 216);
			v215 = cgt_r(v213, splat(1u32 as u32));
			v216 = bic_r(v52, v215);
			v217 = bsl_r(v216, splat(1u32 as u32), v213);
			v218 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a3, 1u32, 112u32, 8u32);
			v219 = mul_r(splat(136u32 as u32), v35);
			v220 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a3, 1u32, v219, 8u32);
			v221 = mul_r(splat(200u32 as u32), v217);
			v222 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a3, 1u32, v221, 8u32);
			v223 = ceq_r(v218, splat(4294967295u32 as u32));
			v225 = orr_r(v223, ceq_r(v220, splat(4294967295u32 as u32)));
			v228 = orr_r(v225, ceq_r(v222, splat(4294967295u32 as u32)));
			v229 = and_r(v52, v228);
			v230 = bsl_r(v229, splat(4294967295u32 as u32), v51);
			v231 = orr_r(v50, v229);
			v232 = bic_r(v52, v231);
			v233 = any(&v232);
			if v233 {
				(v237, v238) = (v232, splat(0u32 as u32));
				'l23: loop {
					'b35: {
						v239 = any(&v237);
						if v239 {
							v242 = clt_r(v238, splat(112u32 as u32));
							v243 = and_r(v237, v242);
							v244 = any(&v243);
							if v244 {
								v247 = add_r(v218, v238);
								{ let i = words1(v247); stj_u32(v243, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v244 {
									v254 = bsl_r(v243, add_r(v238, splat(4u32 as u32)), v238);
									(v237, v238) = (v243, v254);
									continue 'l23;
								} else {
									(v257, v258) = (v232, splat(0u32 as u32));
									break 'b35;
								}
							} else {
								(v257, v258) = (v232, splat(0u32 as u32));
								break 'b35;
							}
						} else {
							(v257, v258) = (v232, splat(0u32 as u32));
							break 'b35;
						}
					}
					'l35: loop {
						'b47: {
							v259 = any(&v257);
							if v259 {
								v262 = clt_r(v258, v219);
								v263 = and_r(v257, v262);
								v264 = any(&v263);
								if v264 {
									v267 = add_r(v220, v258);
									{ let i = words1(v267); stj_u32(v263, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v264 {
										v274 = bsl_r(v263, add_r(v258, splat(4u32 as u32)), v258);
										(v257, v258) = (v263, v274);
										continue 'l35;
									} else {
										(v277, v278) = (v232, splat(0u32 as u32));
										break 'b47;
									}
								} else {
									(v277, v278) = (v232, splat(0u32 as u32));
									break 'b47;
								}
							} else {
								(v277, v278) = (v232, splat(0u32 as u32));
								break 'b47;
							}
						}
						'l47: loop {
							'b61: {
								v279 = any(&v277);
								if v279 {
									v299 = clt_r(v278, v221);
									v300 = and_r(v277, v299);
									v301 = any(&v300);
									if v301 {
										v304 = add_r(v222, v278);
										{ let i = words1(v304); stj_u32(v300, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v301 {
											v311 = bsl_r(v300, add_r(v278, splat(4u32 as u32)), v278);
											(v277, v278) = (v300, v311);
											continue 'l47;
										} else {
											break 'b61;
										}
									} else {
										break 'b61;
									}
								} else {
									break 'b61;
								}
							}
							v282 = clt_r(v31, splat(8u32 as u32));
							v283 = bic_r(v232, v282);
							v284 = bsl_r(v283, splat(8u32 as u32), v31);
							v285 = add_r(v218, splat(0u32 as u32));
							{ let i = words1(v285); stj_u32(v232, v31, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v289 = add_r(v218, splat(4u32 as u32));
							{ let i = words1(v289); stj_u32(v232, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v293 = add_r(v218, splat(8u32 as u32));
							{ let i = words1(v293); stj_u32(v232, v284, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							(v314, v315) = (v232, splat(0u32 as u32));
							'l66: loop {
								'b78: {
									v316 = any(&v314);
									if v316 {
										v319 = clt_r(v315, v284);
										v320 = and_r(v314, v319);
										v321 = any(&v320);
										if v321 {
											v326 = add64(add64(splat64(a1 as u64), cat_w(v218, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
											v329 = add64(v326, cat_w(mul_r(splat(2u32 as u32), v315), R([vdupq_n_u32(0); 1])));
											v330 = lda_u64(v28, v320);
											v334 = lda_u8(add64(v330, cat_w(add_r(splat(48u32 as u32), v315), R([vdupq_n_u32(0); 1]))), v320);
											sta_u16(v329, v320, v334);
											v337 = bic_r(v320, v231);
											v338 = any(&v337);
											if v338 {
												v342 = bsl_r(v337, add_r(v315, splat(1u32 as u32)), v315);
												(v314, v315) = (v337, v342);
												continue 'l66;
											} else {
												(v345, v346) = (v232, splat(0u32 as u32));
												break 'b78;
											}
										} else {
											(v345, v346) = (v232, splat(0u32 as u32));
											break 'b78;
										}
									} else {
										(v345, v346) = (v232, splat(0u32 as u32));
										break 'b78;
									}
								}
								'l78: loop {
									'b87: {
										v347 = any(&v345);
										if v347 {
											v360 = clt_r(v346, v213);
											v361 = and_r(v345, v360);
											v362 = any(&v361);
											if v362 {
												v367 = add_r(add_r(v222, mul_r(v346, splat(200u32 as u32))), splat(0u32 as u32));
												v369 = add64(splat64(a1 as u64), cat_w(v367, R([vdupq_n_u32(0); 1])));
												v370 = lda_u64(v28, v361);
												v371 = i8d06c08f4ea0c26c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v361, v370, v346);
												{ let i = words1(v367); stj_u32(v361, v371, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v373 = bic_r(v361, v231);
												v374 = any(&v373);
												if v374 {
													v378 = bsl_r(v373, add_r(v346, splat(1u32 as u32)), v346);
													(v345, v346) = (v373, v378);
													continue 'l78;
												} else {
													break 'b87;
												}
											} else {
												break 'b87;
											}
										} else {
											break 'b87;
										}
									}
									v349 = add_r(v218, splat(12u32 as u32));
									{ let i = words1(v349); stj_u32(v232, v213, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v232, a1, add_r(v218, splat(32u32 as u32)), v220, v31, 8u32);
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v232, a1, add_r(v218, splat(40u32 as u32)), v222, v213, 8u32);
									v357 = bsl_r(v232, v218, v230);
									v202 = v357;
									break 'b13;
								}
							}
						}
					}
				}
			} else {
				v202 = v230;
				break 'b13;
			}
		} else {
			v202 = v51;
			break 'b13;
		}
	}
	return v202;
}

/// `wv_xemit`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00983417a65960ab(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: u64, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((a4 != 0u64)) {
			v22 = add_r(a5, a6);
			v23 = add_r(a1, splat(24u32 as u32));
			v26 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v1, v23), 1);
			ia9a1975db6c7aec2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, v15, v17, a4, v22, a3, v26, a2);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	return add_r(a6, splat(1u32 as u32));
}

/// `ukl_stc_window`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00aaa0637410a674(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) {
	let mut v3: R<1>;
	let mut v13: R<2>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	'b3: {
		v3 = k;
		v13 = add64(splat64(a0 as u64), a1);
		v17 = lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 1])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 1]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<1, 2>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<1, 2>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 1]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<1, 2>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<1, 2>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `order_rank_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00be9fd20de97e08(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v67: u64;
	let mut v69: u64;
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
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i329bad10a4e17b06(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `wv_outputs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00d378a879e63620(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>, a8: R<1>, a9: R<1>, a10: u32, a11: R<2>, a12: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v36: u64;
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
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: u64;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: u64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: u64;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: u32;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v152: R<1>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: u64;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v218: R<1>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v268: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v219: R<1>;
	let mut v274: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v239: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v276: R<1>;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v302: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v324: R<1>;
	'b5: {
		v5 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v20 = 0u32;
		v36 = (l64(a0)[first(&v5) & 15] as u64);
		v38 = eq64(a0, splat64(v36 as u64));
		v39 = bic_r(v5, v38);
		v40 = (l64(a1)[first(&v5) & 15] as u64);
		v42 = eq64(a1, splat64(v40 as u64));
		v43 = bic_r(v5, v42);
		v44 = orr_r(v39, v43);
		v45 = (l64(a2)[first(&v5) & 15] as u64);
		v47 = eq64(a2, splat64(v45 as u64));
		v48 = bic_r(v5, v47);
		v49 = orr_r(v44, v48);
		v50 = (l64(a3)[first(&v5) & 15] as u64);
		v52 = eq64(a3, splat64(v50 as u64));
		v53 = bic_r(v5, v52);
		v54 = orr_r(v49, v53);
		v55 = (l64(a4)[first(&v5) & 15] as u64);
		v57 = eq64(a4, splat64(v55 as u64));
		v58 = bic_r(v5, v57);
		v59 = orr_r(v54, v58);
		v60 = (l64(a5)[first(&v5) & 15] as u64);
		v62 = eq64(a5, splat64(v60 as u64));
		v63 = bic_r(v5, v62);
		v64 = orr_r(v59, v63);
		v65 = (l64(a6)[first(&v5) & 15] as u64);
		v67 = eq64(a6, splat64(v65 as u64));
		v68 = bic_r(v5, v67);
		v69 = orr_r(v64, v68);
		v70 = (l64(a7)[first(&v5) & 15] as u64);
		v72 = eq64(a7, splat64(v70 as u64));
		v73 = bic_r(v5, v72);
		v74 = orr_r(v69, v73);
		v75 = (l64(a11)[first(&v5) & 15] as u64);
		v77 = eq64(a11, splat64(v75 as u64));
		v78 = bic_r(v5, v77);
		v79 = orr_r(v74, v78);
		v80 = any(&v79);
		if v80 {
			'b8: {
				v84 = lda_u32(add64(a1, cat_w(a9, R([vdupq_n_u32(0); 1]))), v5);
				v85 = ceq_r(v84, splat(6u32 as u32));
				v88 = orr_r(v85, ceq_r(v84, splat(8u32 as u32)));
				v89 = and_r(v5, v88);
				v90 = any(&v89);
				if v90 {
					v97 = ne64(a11, splat64(0u64 as u64));
					v98 = and_r(v89, v97);
					v99 = any(&v98);
					if v99 {
						i9a1c0fd0ab9b7349(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
						(v102, v103) = (v89, 1u32);
						break 'b8;
					} else {
						(v102, v103) = (v89, 1u32);
						break 'b8;
					}
				} else {
					(v102, v103) = (v19, v20);
					break 'b8;
				}
			}
			v104 = bic_r(v5, v102);
			v105 = any(&v104);
			if v105 {
				'b13: {
					v110 = add64(a7, splat64(324u64 as u64));
					v111 = lda_u32(v110, v104);
					v118 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v111, a8), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v104);
					v119 = ia1ff9040af5c485e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v104, a1, v118);
					v121 = cne_r(v119, splat(0u32 as u32));
					v122 = and_r(v104, v121);
					v123 = any(&v122);
					if v123 {
						v126 = fla((cx.fp as u64).wrapping_add(39936), 256);
						cpy(at((cx.fp as u64).wrapping_add(39936), iota(0), 256), l64(a0), &v122, 176);
						v128 = fla((cx.fp as u64).wrapping_add(40112), 256);
						{ let i = words1(iota(0)); stj_u64(v122, a1, |j| (((cx.fp as u64).wrapping_add(40112)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
						v130 = fla((cx.fp as u64).wrapping_add(40120), 256);
						{ let i = words1(iota(0)); stj_u64(v122, a4, |j| (((cx.fp as u64).wrapping_add(40120)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
						v132 = fla((cx.fp as u64).wrapping_add(40128), 256);
						{ let i = words1(iota(0)); stj_u64(v122, a7, |j| (((cx.fp as u64).wrapping_add(40128)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
						v134 = fla((cx.fp as u64).wrapping_add(40136), 256);
						{ let i = words1(iota(0)); stj_u32(v122, a8, |j| (((cx.fp as u64).wrapping_add(40136)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
						cpy(at((cx.fp as u64).wrapping_add(39936).wrapping_add(208u64), iota(0), 256), l64(a6), &v122, 48);
						v138 = fla((cx.fp as u64).wrapping_add(48128), 256);
						cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(39936), &v122, 256);
						v140 = fla((cx.fp as u64).wrapping_add(9984), 256);
						cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(48128), &v122, 256);
						v142 = iefce095010e51dda(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v122, v140, a5, a9, a11, a12);
						v143 = bsl_r(v122, v142, splat(v103 as u32));
						v144 = orr_r(v102, v122);
						(v147, v148) = (v144, v143);
						break 'b13;
					} else {
						(v147, v148) = (v102, splat(v103 as u32));
						break 'b13;
					}
				}
				v149 = bic_r(v104, v147);
				v150 = any(&v149);
				if v150 {
					'b18: {
						v152 = lda_u32(v110, v149);
						v159 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v152, a8), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v149);
						v160 = fla((cx.fp as u64).wrapping_add(18432), 168);
						v161 = fla((cx.fp as u64).wrapping_add(23808), 168);
						v162 = (l64(a0)[first(&v149) & 15] as u64);
						v164 = eq64(a0, splat64(v162 as u64));
						v165 = bic_r(v149, v164);
						v166 = (l64(a2)[first(&v149) & 15] as u64);
						v168 = eq64(a2, splat64(v166 as u64));
						v169 = bic_r(v149, v168);
						v170 = orr_r(v165, v169);
						v171 = (l64(a3)[first(&v149) & 15] as u64);
						v173 = eq64(a3, splat64(v171 as u64));
						v174 = bic_r(v149, v173);
						v175 = orr_r(v170, v174);
						v176 = any(&v175);
						if v176 {
							ib66a7f0543fbdb4c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, a0, a2, v159, a3);
							v180 = fla((cx.fp as u64).wrapping_add(43520), 168);
							cpyb((cx.fp as u64).wrapping_add(23808), (cx.fp as u64).wrapping_add(43520), &v149, 168);
							break 'b18;
						} else {
							ibb85d01645621b28(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v162, v166, v159, v171);
							v184 = fla((cx.fp as u64).wrapping_add(43520), 168);
							cpyb((cx.fp as u64).wrapping_add(23808), (cx.fp as u64).wrapping_add(43520), &v149, 168);
							break 'b18;
						}
					}
					'b21: {
						cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(23808), &v149, 168);
						v194 = lda_u64(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v159), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v149);
						v195 = v194;
						if ((a10 == 1u32)) {
							break 'b21;
						} else {
							if ((a10 == 2u32)) {
								break 'b21;
							} else {
								if v150 {
									'b35: {
										if ((a10 == 3u32)) {
											v257 = i53f43baeba3393bd(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, a1, v160, v195, a7, a8, a9);
											v258 = lo::<1, 2>(v257);
											v260 = lo::<1, 2>(shr64(v257, (32u64 as u32) % 64));
											v261 = if3530f56a1be08ef(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v160, v260, v258);
											(v270, v271, v272, v273) = (v149, v261, splat(if false { u32::MAX } else { 0 }), v19);
											'l34: loop {
												'b47: {
													v274 = any(&v270);
													if v274 {
														v279 = cne_r(v271, splat(4294967295u32 as u32));
														v280 = and_r(v270, v279);
														v281 = any(&v280);
														if v281 {
															v284 = ib6902a298ca7556a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v280, a1, v160, v195, a7, a8, a9, v271);
															v285 = v284;
															v286 = and_r(v280, v285);
															v287 = bsl_r(v286, splat(if true { u32::MAX } else { 0 }), v272);
															v288 = orr_r(v273, v286);
															v289 = bic_r(v280, v288);
															v290 = bic_r(v289, v147);
															v291 = any(&v290);
															if v291 {
																v294 = ia4a88285ae1d0d68(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v290, v160, v260, v258, v271);
																v295 = bsl_r(v290, v294, v271);
																(v270, v271, v272, v273) = (v290, v295, v287, v288);
																continue 'l34;
															} else {
																v276 = v287;
																break 'b47;
															}
														} else {
															v276 = v272;
															break 'b47;
														}
													} else {
														v276 = v272;
														break 'b47;
													}
												}
												if v150 {
													v298 = and_r(v276, splat(1));
													v302 = lda_u32(add64(a1, cat_w(add_r(a9, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v149);
													v308 = cne_r(v298, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v302.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
													v309 = bic_r(v149, v308);
													v310 = bsl_r(v309, splat(0u32 as u32), splat(1u32 as u32));
													v268 = v310;
													break 'b35;
												} else {
													v268 = splat(0u32 as u32);
													break 'b35;
												}
											}
										} else {
											v263 = i528b3739a70a8dcd(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, a1, v160, v195, a7, a8, a9);
											v264 = v263;
											v265 = bic_r(v149, v264);
											v266 = bsl_r(v265, splat(0u32 as u32), splat(1u32 as u32));
											v268 = v266;
											break 'b35;
										}
									}
									if v150 {
										'b57: {
											v313 = ceq_r(v268, splat(1u32 as u32));
											v316 = and_r(v313, ne64(a11, splat64(0u64 as u64)));
											v317 = and_r(v149, v316);
											v318 = any(&v317);
											if v318 {
												i9a1c0fd0ab9b7349(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v317, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
												break 'b57;
											} else {
												break 'b57;
											}
										}
										v324 = bsl_r(v149, v268, v148);
										v94 = v324;
										break 'b5;
									} else {
										v94 = v148;
										break 'b5;
									}
								} else {
									v94 = v148;
									break 'b5;
								}
							}
						}
					}
					v201 = lda_u32(add64(a1, cat_w(add_r(a9, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v149);
					v202 = i53f43baeba3393bd(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, a1, v160, v195, a7, a8, a9);
					v203 = lo::<1, 2>(v202);
					v205 = lo::<1, 2>(shr64(v202, (32u64 as u32) % 64));
					v206 = if3530f56a1be08ef(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v160, v205, v203);
					(v213, v214, v215) = (v149, v206, splat(0u32 as u32));
					'l24: loop {
						'b33: {
							v216 = any(&v213);
							if v216 {
								v222 = cne_r(v214, splat(4294967295u32 as u32));
								v223 = and_r(v213, v222);
								v224 = any(&v223);
								if v224 {
									'b44: {
										v227 = ib6902a298ca7556a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v223, a1, v160, v195, a7, a8, a9, v214);
										v228 = v227;
										v229 = and_r(v223, v228);
										v230 = any(&v229);
										if v230 {
											'b50: {
												v234 = ne64(a11, splat64(0u64 as u64));
												v235 = and_r(v229, v234);
												v236 = any(&v235);
												if v236 {
													i9a1c0fd0ab9b7349(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v235, a7, a8, a11, add_r(a12, v215), splat((1i64 as i32) as u32), v201, v214);
													break 'b50;
												} else {
													break 'b50;
												}
											}
											v248 = bsl_r(v229, add_r(v215, splat(1u32 as u32)), v215);
											v239 = v248;
											break 'b44;
										} else {
											v239 = v215;
											break 'b44;
										}
									}
									v240 = bic_r(v223, v147);
									v241 = any(&v240);
									if v241 {
										v250 = ia4a88285ae1d0d68(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v240, v160, v205, v203, v214);
										v251 = bsl_r(v240, v250, v214);
										(v213, v214, v215) = (v240, v251, v239);
										continue 'l24;
									} else {
										v218 = v239;
										break 'b33;
									}
								} else {
									v218 = v215;
									break 'b33;
								}
							} else {
								v218 = v215;
								break 'b33;
							}
						}
						v219 = bsl_r(v149, v218, v148);
						v94 = v219;
						break 'b5;
					}
				} else {
					v94 = v148;
					break 'b5;
				}
			} else {
				v94 = splat(v103 as u32);
				break 'b5;
			}
		} else {
			v92 = i9eb468b8e71a2500(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v36, v40, v45, v50, v55, v60, v65, v70, a8, a9, a10, v75, a12);
			v94 = v92;
			break 'b5;
		}
	}
	return v94;
}

/// `clif_rows_width`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00d88ccd4bced0c5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v22: R<1>;
	v2 = k;
	v8 = add_r(a1, splat(24u32 as u32));
	v11 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v8), 1);
	v13 = v11;
	v15 = and_r(v8, splat(((18446744073709551608u64 as u32)) as u32));
	v17 = add_r(v15, mul_r(v13, splat(8u32 as u32)));
	v18 = a2.wrapping_mul(776u32);
	v19 = add_r(v17, splat(v18 as u32));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v19), 1);
	return v22;
}

/// `member_kill`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00f058c66f1bbd18(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v10: u32;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v72: u64;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: u64;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v117: bool;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v119: R<1>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	'b3: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v19 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v3), R([vdupq_n_u32(0); 1]));
		v21 = ceq_r(v19, R([vdupq_n_u32(0); 1]));
		v22 = and_r(v3, v21);
		v23 = any(&v22);
		if v23 {
			v25 = add64(a1, splat64(16u64 as u64));
			v26 = lda_u64(v25, v22);
			v27 = lda_u64(v25, v22);
			v29 = lda_u32(add64(v27, splat64(8u64 as u64)), v22);
			v31 = i11115793724d894a(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v22, v26, 0u32, add_r(v29, a2), splat(1u32 as u32), 0u64);
			v33 = lo::<1, 2>(v31);
			(v36, v37) = (v22, v33);
			break 'b3;
		} else {
			(v36, v37) = (v8, splat(v10 as u32));
			break 'b3;
		}
	}
	'b8: {
		v38 = bic_r(v3, v36);
		v39 = any(&v38);
		if v39 {
			'b9: {
				v41 = lda_u64(a1, v38);
				v42 = i2dae0f83930f73ce(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v38, v41, a2);
				v43 = ceq_r(v42, R([vdupq_n_u32(0); 1]));
				v44 = v43;
				v45 = bic_r(v38, v44);
				v46 = any(&v45);
				if v46 {
					v51 = lda_u64(a1, v45);
					v52 = i3029e9864bc4a1b8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v45, v51, a2);
					v54 = bsl_r(v45, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v52.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v43);
					v57 = v54;
					break 'b9;
				} else {
					v57 = v43;
					break 'b9;
				}
			}
			v58 = v57;
			v59 = and_r(v38, v58);
			v60 = bsl_r(v59, splat(4294967295u32 as u32), v37);
			v61 = orr_r(v36, v59);
			v62 = bic_r(v38, v61);
			v63 = any(&v62);
			if v63 {
				'b14: {
					v65 = fla((cx.fp as u64).wrapping_add(8448), 352);
					v67 = lda_u32(add64(a1, splat64(52u64 as u64)), v62);
					v68 = lda_u64(a1, v62);
					v69 = add64(a1, splat64(56u64 as u64));
					v70 = lda_u32(v69, v62);
					v71 = fla((cx.fp as u64).wrapping_add(19712), 352);
					v72 = (l64(a0)[first(&v62) & 15] as u64);
					v74 = eq64(a0, splat64(v72 as u64));
					v75 = bic_r(v62, v74);
					v76 = (l64(v68)[first(&v62) & 15] as u64);
					v78 = eq64(v68, splat64(v76 as u64));
					v79 = bic_r(v62, v78);
					v80 = orr_r(v75, v79);
					v81 = any(&v80);
					if v81 {
						i5f03a9444440453d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v62, a0, v67, v68, a2, v70);
						v85 = fla((cx.fp as u64).wrapping_add(50688), 352);
						cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(50688), &v62, 352);
						break 'b14;
					} else {
						i232e57a912564b5c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v62, v72, v67, v76, a2, v70);
						v89 = fla((cx.fp as u64).wrapping_add(50688), 352);
						cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(50688), &v62, 352);
						break 'b14;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(19712), &v62, 352);
				v93 = id2836391664ed4b4(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v62, v65);
				(v95, v96, v97, v98) = (v62, v93, v61, v60);
				'l15: loop {
					'b20: {
						v99 = any(&v95);
						if v99 {
							v107 = cne_r(v96, splat(4294967295u32 as u32));
							v108 = and_r(v95, v107);
							v109 = any(&v108);
							if v109 {
								(v114, v115, v116) = (v108, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
								'l21: loop {
									'b26: {
										v117 = any(&v114);
										if v117 {
											v128 = lda_u32(v69, v114);
											v131 = and_r(clt_r(v115, v128), v116);
											v132 = and_r(v114, v131);
											v133 = any(&v132);
											if v133 {
												v137 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v132, add64(v65, splat64(184u64 as u64)), v96, v115);
												v138 = lda_u64(a1, v132);
												v139 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v132, v138, a2, v115);
												v141 = bsl_r(v132, eq64(v137, v139), v116);
												v142 = bic_r(v132, v97);
												v143 = any(&v142);
												if v143 {
													v147 = bsl_r(v142, add_r(v115, splat(1u32 as u32)), v115);
													(v114, v115, v116) = (v142, v147, v141);
													continue 'l21;
												} else {
													v119 = v141;
													break 'b26;
												}
											} else {
												v119 = v116;
												break 'b26;
											}
										} else {
											v119 = v116;
											break 'b26;
										}
									}
									v120 = bic_r(v108, v97);
									v121 = v119;
									v122 = and_r(v120, v121);
									v123 = bsl_r(v122, v96, v98);
									v124 = orr_r(v97, v122);
									v125 = bic_r(v108, v124);
									v126 = any(&v125);
									if v126 {
										v150 = id2836391664ed4b4(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v125, v65);
										v151 = bsl_r(v125, v150, v96);
										(v95, v96, v97, v98) = (v125, v151, v124, v123);
										continue 'l15;
									} else {
										(v101, v102) = (v124, v123);
										break 'b20;
									}
								}
							} else {
								(v101, v102) = (v97, v98);
								break 'b20;
							}
						} else {
							(v101, v102) = (v97, v98);
							break 'b20;
						}
					}
					v103 = bic_r(v62, v101);
					v104 = bsl_r(v103, splat(4294967295u32 as u32), v102);
					v49 = v104;
					break 'b8;
				}
			} else {
				v49 = v60;
				break 'b8;
			}
		} else {
			v49 = v37;
			break 'b8;
		}
	}
	return v49;
}

/// `gone_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i013c7480cbd44144(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v16: R<1>;
	'b3: {
		v0 = k;
		if ((a5 != 0u32)) {
			v14 = ic70c82d8fa183401(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a5.wrapping_sub(1u32), a6, a7);
			v18 = v14;
			break 'b3;
		} else {
			v16 = i3188b433278e0361(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a6, a7);
			v18 = v16;
			break 'b3;
		}
	}
	return v18;
}

/// `consolidate_enckeys_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i019b948eaac09fcc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v67: u64;
	let mut v69: u64;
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
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i0e8ab57d22c0e3db(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `sk_add_shared`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01bf8c6ceb0bec90(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<2> {
	let mut v11: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v41: R<1>;
	let mut v43: u64;
	let mut v46: R<1>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v60: u64;
	let mut v76: u64;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v89: R<1>;
	let mut v118: R<2>;
	let mut v91: u64;
	let mut v92: i64;
	let mut v93: R<2>;
	let mut v95: u64;
	let mut v96: i64;
	let mut v97: R<2>;
	let mut v98: i64;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v113: R<1>;
	let mut v116: R<2>;
	v11 = k;
	v27 = a1;
	v28 = i5a040fc981a5d854(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, 0u64, 0u32, v27);
	v30 = v28;
	v32 = lo::<1, 2>(shr64(v30, (56u64 as u32) % 64));
	v34 = orr_r(shl64(v30, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v36, v37, v38) = (v11, v34, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v39 = any(&v36);
			if v39 {
				v65 = eq64(and_r(v37, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v66 = and_r(v36, v65);
				v67 = any(&v66);
				if v67 {
					v71 = bsl_w(v66, shl64(v37, (1u64 as u32) % 64), v37);
					v73 = bsl_r(v66, add_r(v38, splat(1u32 as u32)), v38);
					(v36, v37, v38) = (v66, v71, v73);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v41 = add_r(v38, splat(1u32 as u32));
			i0572076b7858c01b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v11, a0, v32, v41);
			v43 = a0.wrapping_add(336u64);
			v46 = lo::<1, 2>(and_r(shr64(v30, (8u64 as u32) % 64), splat64(255u64 as u64)));
			v49 = add64(splat64(v43 as u64), mul64(cat_w(v46, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v52 = eq64(and_r(v30, splat64(1u64 as u64)), splat64(0u64 as u64));
			v53 = bic_r(v11, v52);
			v55 = bsl_r(v53, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
			{ let a = at(0u64.wrapping_add((v43 as u64)), v46, 4); let xs = words1(v55); let ys = [0; 16]; let b = bits(&v11); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v60 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v60 == 3u64)) {
				v76 = a0.wrapping_add(51536u64);
				v77 = mul_r(v32, splat(32u32 as u32));
				v79 = clt_r(v41, splat(32u32 as u32));
				v80 = bic_r(v11, v79);
				v83 = sub_r(add_r(v77, bsl_r(v80, splat(32u32 as u32), v41)), splat(1u32 as u32));
				{ let a = at(0u64.wrapping_add((v76 as u64)), v83, 4); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v11); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v118 = splat64(0u64 as u64);
				break 'b9;
			} else {
				v91 = a0.wrapping_add(2384u64);
				v92 = (a0 as i64);
				v93 = v27;
				v95 = ((v92 as u64)).wrapping_add(24u64);
				v96 = (((v95 as u64)) as *const i64).read_unaligned();
				v97 = sub64(v93, splat64(v96 as u64));
				v98 = (((v95 as u64)) as *const i64).read_unaligned();
				v99 = ge64s(v93, splat64(v98 as u64));
				v101 = and_r(v99, ge64s(v97, splat64((0i64 as i64) as u64)));
				v104 = and_r(v101, lt64s(v97, splat64((4096i64 as i64) as u64)));
				v105 = bic_r(v11, v104);
				v107 = bsl_r(v105, splat(4294967295u32 as u32), (lo::<1, 2>(v97)));
				v113 = { let a = at(0u64.wrapping_add((v91 as u64)), v107, 4); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v11); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v116 = add64(mul64(splat64(2u64 as u64), cat_w(v113, R([vdupq_n_u32(0); 1]))), splat64(1u64 as u64));
				v118 = v116;
				break 'b9;
			}
		}
		return v118;
	}
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01fb2039763eea86(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> bool {
	let mut v3: R<1>;
	let mut v10: bool;
	let mut v11: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v31: bool;
	let mut v25: u32;
	let mut v33: u32;
	let mut v34: bool;
	let mut v35: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v36: u64;
	let mut v40: u16;
	let mut v41: u32;
	let mut v45: u32;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: u32;
	'b3: {
		v3 = k;
		v10 = false;
		v11 = R([vdupq_n_u32(0); 1]);
		v17 = a0.wrapping_add(((a1 as u64)));
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		if ((v18 != a2)) {
			v31 = false;
			break 'b3;
		} else {
			v25 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 != a3)) {
				v31 = false;
				break 'b3;
			} else {
				'b9: {
					if ((0u32 < a3)) {
						(v33, v34, v35) = (0u32, v10, v11);
						'l8: loop {
							'b12: {
								v36 = v17.wrapping_add(8u64);
								v40 = (((v36.wrapping_add(((2u32.wrapping_mul(v33) as u64))) as u64)) as *const u16).read_unaligned();
								v41 = (v40 as u32);
								v45 = (((a4.wrapping_add((((v33 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								if ((v41 != v45)) {
									v55 = orr_r(v35, v3);
									(v58, v59) = (v55, false);
									break 'b12;
								} else {
									(v58, v59) = (v35, v34);
									break 'b12;
								}
							}
							v60 = bic_r(v3, v58);
							v61 = any(&v60);
							if v61 {
								v64 = if any(&v60) { v33.wrapping_add(1u32) } else { v33 };
								if v61 {
									if ((v64 < a3)) {
										(v33, v34, v35) = (v64, v59, v58);
										continue 'l8;
									} else {
										(v48, v49) = (v58, v59);
										break 'b9;
									}
								} else {
									(v48, v49) = (v58, v59);
									break 'b9;
								}
							} else {
								(v48, v49) = (v58, v59);
								break 'b9;
							}
						}
					} else {
						(v48, v49) = (v11, v10);
						break 'b9;
					}
				}
				v50 = bic_r(v3, v48);
				v51 = if any(&v50) { true } else { v49 };
				v31 = v51;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `ix_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i021c0209f99900d3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i64;
	let mut v17: i32;
	let mut v21: u32;
	v2 = k;
	v10 = (((a1.wrapping_add(216u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(112u32);
	v14 = (((v11 & ((!7u32)))) as i64);
	v17 = (((a0.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v21 = (v14.wrapping_add((((v17 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	return add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32)));
}

/// `text_ascii`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0225847510e05e3f(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: u32;
	let mut v10: u32;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v23: u8;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v6 = 0u32;
		v10 = a1.wrapping_add(a3);
		if ((v10 < a2)) {
			v15 = v10;
			break 'b3;
		} else {
			v15 = a2;
			break 'b3;
		}
	}
	'b7: {
		if ((a1 < v15)) {
			(v18, v19, v20) = (a1, v6, v5);
			'l6: loop {
				'b10: {
					v23 = (((a0.wrapping_add(((v18 as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v23 as u32)) >= 128u32)) {
						v34 = orr_r(v20, v0);
						(v37, v38) = (v34, 4294967295u32);
						break 'b10;
					} else {
						(v37, v38) = (v20, v19);
						break 'b10;
					}
				}
				v39 = bic_r(v0, v37);
				v40 = any(&v39);
				if v40 {
					v43 = if any(&v39) { v18.wrapping_add(1u32) } else { v18 };
					if v40 {
						if ((v43 < v15)) {
							(v18, v19, v20) = (v43, v38, v37);
							continue 'l6;
						} else {
							(v27, v28) = (v37, v38);
							break 'b7;
						}
					} else {
						(v27, v28) = (v37, v38);
						break 'b7;
					}
				} else {
					(v27, v28) = (v37, v38);
					break 'b7;
				}
			}
		} else {
			(v27, v28) = (v5, v6);
			break 'b7;
		}
	}
	v29 = bic_r(v0, v27);
	return (if any(&v29) { v15 } else { v28 });
}

/// `wave_join_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0261262ad0192b1e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: R<1>;
	let mut v164: u32;
	let mut v168: R<1>;
	let mut v170: R<2>;
	v10 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(16u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v10, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v10, v103);
		v105 = bic_r(v10, v104);
		v106 = any(&v105);
		if v106 {
			v118 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, v118);
			v121 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, v121);
			v123 = v72.wrapping_add(20u64);
			v124 = (((v123 as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, v124);
			v126 = (((v75 as u64)) as *const u32).read_unaligned();
			v127 = iad7a998fc798ab4d(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v119, v125, v122, v86, v126, 2u32);
			v129 = ceq_r(v127, splat(4294967295u32 as u32));
			v130 = and_r(v105, v129);
			v131 = orr_r(v104, v130);
			v132 = bic_r(v105, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (cx.fp as u64).wrapping_add(20736);
				v137 = v72.wrapping_add(24u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v138);
				v141 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v141);
				v144 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v146 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v147 = (cx.fp as u64).wrapping_add(22272);
				i9455de3e6e5dc828(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v72, v139, v142, 8u32, v144, v146);
				v149 = (cx.fp as u64).wrapping_add(27648);
				core::ptr::copy((v149 as u64) as *const u8, (v147 as u64) as *mut u8, 48);
				core::ptr::copy((v147 as u64) as *const u8, (v136 as u64) as *mut u8, 48);
				v153 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v154 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v153);
				v156 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v157 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v156);
				v158 = (((v123 as u64)) as *const u32).read_unaligned();
				v159 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v158);
				v160 = (((v137 as u64)) as *const u32).read_unaligned();
				v161 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v160);
				v162 = icb7f0479504950a3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v119, v154, v157, v159, v161, v136, v122, v86, v127, 2u32, 0u64, 0u32);
				v164 = (((v122.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v168 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v164 as u32), v86), splat(3u32 as u32))));
				v170 = add64(splat64(v122 as u64), cat_w(v168, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v168); stj_u32(v132, orr_r(splat(536870912u32 as u32), v162), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_place_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02a40d6fd852402e(cx: Cx) {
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
	icc99362f0a8dc448(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_sort_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02f21e2a78b52bce(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v67: u64;
	let mut v69: u64;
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
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i6b609de360d2d146(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `sk_page_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03434eea15c775fb(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v17: u64;
	let mut v18: i64;
	let mut v19: R<2>;
	let mut v20: i64;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u64;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v56: u64;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v68: R<1>;
	'b5: {
		v6 = k;
		v17 = a0.wrapping_add(24u64);
		v18 = (((v17 as u64)) as *const i64).read_unaligned();
		v19 = sub64(a1, splat64(v18 as u64));
		v20 = (((v17 as u64)) as *const i64).read_unaligned();
		v21 = ge64s(a1, splat64(v20 as u64));
		v23 = and_r(v21, ge64s(v19, splat64((0i64 as i64) as u64)));
		v26 = and_r(v23, lt64s(v19, splat64((4096i64 as i64) as u64)));
		v27 = bic_r(v6, v26);
		v29 = bsl_r(v27, splat(4294967295u32 as u32), (lo::<1, 2>(v19)));
		v31 = ceq_r(v29, splat(4294967295u32 as u32));
		v32 = and_r(v6, v31);
		v33 = bic_r(v6, v32);
		v34 = any(&v33);
		if v34 {
			'b6: {
				v36 = a0.wrapping_add(2384u64);
				v39 = add64(splat64(v36 as u64), mul64(cat_w(v29, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v40 = ld_u32((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v33, v29), 4);
				v41 = cat_w(v40, R([vdupq_n_u32(0); 1]));
				v43 = eq64(v41, splat64(0u64 as u64));
				v44 = and_r(v33, v43);
				v45 = any(&v44);
				if v45 {
					v50 = a0.wrapping_add(32u64);
					v51 = (((v50 as u64)) as *const u64).read_unaligned();
					(((v50 as u64)) as *mut u64).write_unaligned(v51.wrapping_add(1u64));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v56 = a0.wrapping_add(40u64);
			v58 = mul64(mul64(splat64(2u64 as u64), v41), splat64(a2 as u64));
			v60 = add64(v58, splat64(a2.wrapping_mul(a2) as u64));
			v61 = (((v56 as u64)) as *const u64).read_unaligned();
			(((v56 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v61 as u64), v60))[last(&v33)] as u64));
			v64 = (a2 as u32);
			v65 = ld_u32((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v33, v29), 4);
			{ let i = words1(v29); stj_u32(v33, add_r(v65, splat(v64 as u32)), |j| ((0u64.wrapping_add((v36 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v68 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			v48 = v68;
			break 'b5;
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v48;
}

/// `phase_gone`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i034ced2899f0bbbd(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: R<1>) {
	let mut v2: R<1>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: u32;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v91: R<1>;
	'b3: {
		v2 = k;
		v15 = lda_u64(a1, v2);
		v16 = lda_u64(a1, v2);
		v18 = lda_u32(add64(a1, splat64(16u64 as u64)), v2);
		v20 = lda_u32(add64(a1, splat64(20u64 as u64)), v2);
		v22 = lda_u32(add64(v16, splat64(28u64 as u64)), v2);
		v24 = cne_r(v22, splat(0u32 as u32));
		v25 = bic_r(v2, v24);
		v26 = bsl_r(v25, v18, v20);
		v31 = lda_u32(add64(v15, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 1]))), v2);
		v32 = fla((cx.fp as u64).wrapping_add(9472), 24);
		v33 = lda_u64(a1, v2);
		v35 = lda_u32(add64(a1, splat64(24u64 as u64)), v2);
		v36 = mul_r(splat(4u32 as u32), v31);
		v40 = lda_u32(add64(v33, cat_w(add_r(v35, v36), R([vdupq_n_u32(0); 1]))), v2);
		v41 = fla((cx.fp as u64).wrapping_add(10240), 24);
		v42 = (l64(a1)[first(&v2) & 15] as u64);
		v44 = eq64(a1, splat64(v42 as u64));
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			ide4e30d68286616e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v2, a1, v40);
			v49 = fla((cx.fp as u64).wrapping_add(14848), 24);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(14848), &v2, 24);
			break 'b3;
		} else {
			i5919c260bc70b9f1(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v2, v42, v40);
			v53 = fla((cx.fp as u64).wrapping_add(14848), 24);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(14848), &v2, 24);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(10240), &v2, 24);
	v57 = ld_u32(((cx.fp as u64).wrapping_add(9472)) as *const u8, iota(0), 24);
	v58 = sub_r(a3, v57);
	v59 = fla((cx.fp as u64).wrapping_add(9488), 24);
	v60 = ld_u32(((cx.fp as u64).wrapping_add(9488)) as *const u8, iota(0), 24);
	v62 = cge_r(v58, v60);
	v63 = and_r(v2, v62);
	v64 = bic_r(v2, v63);
	v65 = any(&v64);
	if v65 {
		v67 = a2.wrapping_add(352u64);
		v68 = (((v67 as u64)) as *const u64).read_unaligned();
		v69 = (v68 as u32);
		v70 = fla((cx.fp as u64).wrapping_add(9492), 24);
		v71 = ld_u32(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24);
		v72 = add_r(v71, v58);
		v73 = ld_u32(((cx.fp as u64).wrapping_add(9472)) as *const u8, iota(0), 24);
		v74 = i6aa413699bec7bfe(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v64, a0, a1, v73);
		v75 = v69.wrapping_add(40u32);
		v77 = ib4ba0e07bca16850(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v64, a2, v75, v72, 0u32, v74);
		v78 = (((v67 as u64)) as *const u64).read_unaligned();
		v79 = (v78 as u32);
		v80 = ld_u32(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24);
		v81 = add_r(v80, v58);
		v82 = lda_u64(a1, v64);
		v84 = lda_u32(add64(a1, splat64(44u64 as u64)), v64);
		v88 = lda_u32(add64(v82, cat_w(add_r(v84, v36), R([vdupq_n_u32(0); 1]))), v64);
		v89 = v79.wrapping_add(40u32);
		v91 = ib4ba0e07bca16850(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v64, a2, v89, v81, 1u32, cat_w(v88, R([vdupq_n_u32(0); 1])));
		return ;
	} else {
		return ;
	}
}

/// `consolidate_encwords_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i034e06f16adf0a32(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v54: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v62: u32;
	'b3: {
		v3 = k;
		v10 = (cx.fp as u64).wrapping_add(7424);
		v11 = (cx.fp as u64).wrapping_add(14080);
		i422977d21a9dceb0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
		v13 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		core::ptr::copy((v11 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v16 = (cx.fp as u64).wrapping_add(20736);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(7628);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(22784);
		i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v19, v21);
		v24 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(25088);
		v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v32 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v31);
		v33 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v16 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v38 = (cx.fp as u64).wrapping_add(28416);
		i418f871f84ca4c3b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v32, v10, v37);
		v40 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v40 as u64) as *const u8, (v38 as u64) as *mut u8, 104);
		core::ptr::copy((v38 as u64) as *const u8, (v29 as u64) as *mut u8, 104);
		core::ptr::copy((v16 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v44 = (((v33 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v54 = 0u32;
			break 'b3;
		} else {
			v50 = (cx.fp as u64).wrapping_add(25188);
			v51 = (((v50 as u64)) as *const u32).read_unaligned();
			if ((v51 != 0u32)) {
				v56 = (((v29 as u64)) as *const u64).read_unaligned();
				v57 = (cx.fp as u64).wrapping_add(25148);
				v58 = (((v57 as u64)) as *const u32).read_unaligned();
				v62 = (((v56.wrapping_add(((v58.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v54 = v62;
				break 'b3;
			} else {
				v54 = 0u32;
				break 'b3;
			}
		}
	}
	return v54;
}

/// `wv_own_set_chain`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0381029e4a5d70d9(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	'b5: {
		v3 = k;
		v21 = (l64(a0)[first(&v3) & 15] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v3, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = add64(a0, splat64(192u64 as u64));
				v28 = lda_u64(v27, v3);
				v29 = lda_u64(v27, v3);
				v31 = lda_u32(add64(a0, splat64(200u64 as u64)), v3);
				v33 = lda_u32(add64(v29, splat64(324u64 as u64)), v3);
				v40 = lda_u32(add64(v28, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v33, v31), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v3);
				v41 = add64(a0, splat64(176u64 as u64));
				v42 = lda_u64(v41, v3);
				v43 = lda_u64(v41, v3);
				v44 = lda_u64(v41, v3);
				v46 = lda_u32(add64(v44, splat64(488u64 as u64)), v3);
				v51 = lda_u32(add64(v44, cat_w(add_r(v46, mul_r(splat(4u32 as u32), v40)), R([vdupq_n_u32(0); 1]))), v3);
				v55 = lda_u32(add64(v43, cat_w(add_r(v51, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
				v56 = if767742d7f7ac2e8(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v3, v42, v40, v55);
				v57 = lda_u64(v41, v3);
				v60 = lda_u32(add64(v57, cat_w(v56, R([vdupq_n_u32(0); 1]))), v3);
				v61 = cne_r(v60, splat(6u32 as u32));
				v62 = v61;
				v63 = bic_r(v3, v62);
				v64 = any(&v63);
				if v64 {
					v70 = lda_u64(v41, v63);
					v74 = lda_u32(add64(v70, cat_w(add_r(v56, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v63);
					v77 = bsl_r(v63, cne_r(and_r(v74, splat(16777216u32 as u32)), splat(0u32 as u32)), v61);
					v80 = v77;
					break 'b6;
				} else {
					v80 = v61;
					break 'b6;
				}
			}
			v81 = v80;
			v82 = and_r(v3, v81);
			v83 = bic_r(v3, v82);
			v84 = any(&v83);
			if v84 {
				'b11: {
					v86 = add64(a0, splat64(184u64 as u64));
					v87 = lda_u64(v86, v83);
					v88 = lda_u64(v41, v83);
					v92 = lda_u32(add64(v88, cat_w(add_r(v56, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v83);
					v93 = ie8e579b2d0c171e0(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v83, v87, v92);
					v95 = ceq_r(v93, splat(4294967295u32 as u32));
					v96 = bic_r(v83, v95);
					v97 = any(&v96);
					if v97 {
						v100 = lda_u64(v86, v96);
						v102 = i159bdcc782ae4616(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v96, v100, add64(a0, splat64(208u64 as u64)), v93);
						v103 = bsl_r(v96, v102, splat(4294967295u32 as u32));
						v106 = v103;
						break 'b11;
					} else {
						v106 = splat(4294967295u32 as u32);
						break 'b11;
					}
				}
				'b14: {
					v107 = cne_r(v106, splat(4294967295u32 as u32));
					v108 = v107;
					v109 = and_r(v83, v108);
					v110 = any(&v109);
					if v110 {
						v112 = lda_u64(v86, v109);
						v114 = lda_u32(add64(a0, splat64(236u64 as u64)), v109);
						v116 = add_r(mul_r(v114, splat(8u32 as u32)), v106);
						v118 = lda_u32(add64(v112, splat64(324u64 as u64)), v109);
						v124 = lda_u32(add64(v112, cat_w(add_r(add_r(v118, mul_r(splat(128u32 as u32), v116)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v109);
						v126 = bsl_r(v109, cne_r(v124, splat(0u32 as u32)), v107);
						v129 = v126;
						break 'b14;
					} else {
						v129 = v107;
						break 'b14;
					}
				}
				v130 = bsl_r(v83, v129, splat(if false { u32::MAX } else { 0 }));
				v68 = v130;
				break 'b5;
			} else {
				v68 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v66 = i82200f620b609580(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v21);
			v68 = splat(if v66 { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v68;
}

/// `anti_rows_anti_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03a7d2567bb35337(cx: Cx) {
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
	ie35e660f330a7294(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03c428b34d3f2aff(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = i1b5665a39ffce30c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i6c620c548f488c2b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `clif_t_hop`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03f6c021f1b383ab(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) -> R<1> {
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
		v9 = (l64(a0)[first(&v0) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 15] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0) & 15] as u64);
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
			v45 = i6c620c548f488c2b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, v18, a3, a4);
			v47 = v45;
			break 'b3;
		}
	}
	return v47;
}

/// `runs_claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0409a5a0feefe2a0(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v10: R<1>;
	let mut v11: u32;
	let mut v12: u32;
	let mut v15: u64;
	let mut v25: u32;
	let mut v21: u32;
	let mut v23: R<1>;
	'b5: {
		v3 = k;
		v8 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v10 = { let b = bits(&v3); let x = (a1 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(336u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
		v11 = (words1(v10)[first(&v3) & 15] as u32);
		v12 = v11.wrapping_add(a1);
		if ((v12 > v8)) {
			'b6: {
				v15 = a0.wrapping_add(340u64);
				if ((v11 > v8)) {
					v21 = v11;
					break 'b6;
				} else {
					v21 = v8;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let x = (v12.wrapping_sub(v21) as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			v25 = 4294967295u32;
			break 'b5;
		} else {
			v25 = v11;
			break 'b5;
		}
	}
	return v25;
}

/// `merge_passes_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i054237ef89f6a9cd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v67: u64;
	let mut v69: u64;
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
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = ia0f933558d58a732(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

