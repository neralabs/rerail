//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `rr_view`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74514150c6f001b0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) {
	let mut v24: R<1>;
	let mut v29: u32;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u32;
	let mut v68: bool;
	let mut v95: u32;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v124: R<2>;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v188: u32;
	let mut v189: R<1>;
	let mut v200: R<1>;
	let mut v180: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v196: u32;
	let mut v198: R<1>;
	let mut v205: R<2>;
	let mut v207: R<1>;
	let mut v211: R<2>;
	let mut v212: R<1>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v222: R<1>;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v227: u32;
	let mut v235: u32;
	let mut v236: R<1>;
	let mut v240: R<2>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v249: R<2>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v259: u32;
	v24 = k;
	v29 = 0u32;
	v49 = (l64(a0)[first(&v24)] as u64);
	v51 = eq64(a0, splat64(v49 as u64));
	v52 = bic_r(v24, v51);
	v53 = (l64(a2)[first(&v24)] as u64);
	v55 = eq64(a2, splat64(v53 as u64));
	v56 = bic_r(v24, v55);
	v57 = orr_r(v52, v56);
	v58 = any(&v57);
	if v58 {
		v63 = 0u32;
		'l3: loop {
			'b8: {
				sta_u32(add64(a2, splat64((((v63 as u64)).wrapping_mul(4u64)) as u64)), v24, splat(0u32 as u32));
				v68 = any(&v24);
				if v68 {
					v95 = v63.wrapping_add(1u32);
					if v68 {
						if ((v95 < 34u32)) {
							v63 = v95;
							continue 'l3;
						} else {
							v70 = v95;
							break 'b8;
						}
					} else {
						v70 = v95;
						break 'b8;
					}
				} else {
					v70 = v63;
					break 'b8;
				}
			}
			'b13: {
				v71 = add64(a2, splat64(4u64 as u64));
				v73 = lda_u32(add64(a0, splat64(24u64 as u64)), v24);
				sta_u32(v71, v24, v73);
				sta_u32(add64(a2, splat64(76u64 as u64)), v24, splat(255u32 as u32));
				sta_u32(add64(a2, splat64(80u64 as u64)), v24, splat(14641u32 as u32));
				v79 = add64(a2, splat64(92u64 as u64));
				v81 = lda_u32(add64(a0, splat64(16u64 as u64)), v24);
				sta_u32(v79, v24, v81);
				v83 = add64(a2, splat64(100u64 as u64));
				v85 = lda_u32(add64(a0, splat64(12u64 as u64)), v24);
				sta_u32(v83, v24, add_r(v85, splat(1u32 as u32)));
				v89 = lda_u32(add64(a0, splat64(0u64 as u64)), v24);
				v90 = ceq_r(v89, splat(1414548820u32 as u32));
				v91 = v90;
				v92 = and_r(v24, v91);
				v93 = any(&v92);
				if v93 {
					v104 = lda_u32(add64(a0, splat64(4u64 as u64)), v92);
					v106 = bsl_r(v92, ceq_r(v104, splat(927092801u32 as u32)), v90);
					v109 = v106;
					break 'b13;
				} else {
					v109 = v90;
					break 'b13;
				}
			}
			'b16: {
				v110 = v109;
				v111 = and_r(v24, v110);
				v112 = bic_r(v24, v110);
				v113 = any(&v111);
				if v113 {
					v115 = add64(a0, splat64(60u64 as u64));
					v116 = lda_u32(v115, v111);
					v117 = ceq_r(v116, splat(1u32 as u32));
					sta_u32(add64(a2, splat64(12u64 as u64)), v111, splat(17u32 as u32));
					v120 = add64(a2, splat64(20u64 as u64));
					v122 = lda_u32(add64(a0, splat64(32u64 as u64)), v111);
					sta_u32(v120, v111, v122);
					v124 = add64(a2, splat64(24u64 as u64));
					v126 = lda_u32(add64(a0, splat64(36u64 as u64)), v111);
					sta_u32(v124, v111, v126);
					v128 = add64(a2, splat64(28u64 as u64));
					v130 = lda_u32(add64(a0, splat64(56u64 as u64)), v111);
					sta_u32(v128, v111, v130);
					v132 = add64(a2, splat64(32u64 as u64));
					v133 = lda_u32(v115, v111);
					sta_u32(v132, v111, v133);
					v135 = add64(a2, splat64(36u64 as u64));
					v137 = lda_u32(add64(a0, splat64(64u64 as u64)), v111);
					sta_u32(v135, v111, v137);
					v139 = add64(a2, splat64(40u64 as u64));
					v140 = v117;
					v141 = bic_r(v111, v140);
					sta_u32(v139, v111, bsl_r(v141, splat(15u32 as u32), splat(12u32 as u32)));
					v144 = add64(a2, splat64(44u64 as u64));
					sta_u32(v144, v111, bsl_r(v141, splat(2290649225u32 as u32), splat(2863311531u32 as u32)));
					v147 = add64(a2, splat64(96u64 as u64));
					v149 = lda_u32(add64(a0, splat64(40u64 as u64)), v111);
					sta_u32(v147, v111, v149);
					v152 = lda_u32(add64(a0, splat64(48u64 as u64)), v111);
					v153 = bsl_r(v111, v152, splat(v70 as u32));
					v156 = v153;
					break 'b16;
				} else {
					v156 = splat(v70 as u32);
					break 'b16;
				}
			}
			'b21: {
				v157 = any(&v112);
				if v157 {
					'b23: {
						v160 = lda_u8(add64(a0, splat64(36u64 as u64)), v112);
						v161 = v160;
						v163 = lda_u8(add64(a0, splat64(37u64 as u64)), v112);
						v164 = v163;
						v166 = lda_u8(add64(a0, splat64(38u64 as u64)), v112);
						v167 = v166;
						v169 = orr_r(v161, R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))));
						v171 = orr_r(v169, R(core::array::from_fn(|r| vshlq_u32(v167.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v173 = lda_u8(add64(a0, splat64(10u64 as u64)), v112);
						v176 = orr_r(v171, R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))))));
						if v157 {
							(v188, v189) = (0u32, v176);
							'l22: loop {
								v193 = lda_u8(add64(a0, splat64(((32u32.wrapping_add(v188) as u64)) as u64)), v112);
								v194 = v193;
								v196 = 16u32.wrapping_add(4u32.wrapping_mul(v188));
								v198 = orr_r(v189, R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((v196 as u32) % 32) as i32))))));
								if v157 {
									v227 = v188.wrapping_add(1u32);
									if v157 {
										if ((v227 < 4u32)) {
											(v188, v189) = (v227, v198);
											continue 'l22;
										} else {
											v200 = v198;
											break 'b23;
										}
									} else {
										v200 = v198;
										break 'b23;
									}
								} else {
									v200 = v198;
									break 'b23;
								}
							}
						} else {
							v200 = v176;
							break 'b23;
						}
					}
					'b34: {
						sta_u32(add64(a2, splat64(12u64 as u64)), v112, splat(16u32 as u32));
						sta_u32(add64(a2, splat64(16u64 as u64)), v112, v200);
						v205 = add64(a2, splat64(20u64 as u64));
						v207 = lda_u32(add64(a0, splat64(44u64 as u64)), v112);
						sta_u32(v205, v112, v207);
						sta_u32(add64(a2, splat64(24u64 as u64)), v112, splat(1u32 as u32));
						v211 = add64(a2, splat64(28u64 as u64));
						v212 = add_r(splat(1u32 as u32), v161);
						sta_u32(v211, v112, v212);
						v214 = add64(a2, splat64(32u64 as u64));
						v215 = add_r(v212, v164);
						sta_u32(v214, v112, v215);
						v217 = add64(a2, splat64(36u64 as u64));
						sta_u32(v217, v112, add_r(v215, v167));
						v220 = add64(a2, splat64(40u64 as u64));
						v222 = lda_u32(add64(a0, splat64(40u64 as u64)), v112);
						sta_u32(v220, v112, v222);
						if v157 {
							(v235, v236) = (0u32, splat(v29 as u32));
							'l33: loop {
								v240 = add64(a2, splat64((((11u32.wrapping_add(v235) as u64)).wrapping_mul(4u64)) as u64));
								v245 = lda_u32(add64(a0, splat64(((48u32.wrapping_add(4u32.wrapping_mul(v235)) as u64)) as u64)), v112);
								v246 = bsl_r(v112, v245, v236);
								sta_u32(v240, v112, v246);
								if v157 {
									v259 = v235.wrapping_add(1u32);
									if v157 {
										if ((v259 < 8u32)) {
											(v235, v236) = (v259, v246);
											continue 'l33;
										} else {
											break 'b34;
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
						} else {
							break 'b34;
						}
					}
					v249 = add64(a2, splat64(96u64 as u64));
					v251 = lda_u32(add64(a0, splat64(80u64 as u64)), v112);
					sta_u32(v249, v112, v251);
					v254 = lda_u32(add64(a0, splat64(84u64 as u64)), v112);
					v255 = bsl_r(v112, v254, v156);
					v179 = v255;
					break 'b21;
				} else {
					v179 = v156;
					break 'b21;
				}
			}
			'b30: {
				v180 = add64(a2, splat64(120u64 as u64));
				v183 = lt64(cat_w(v179, R([vdupq_n_u32(0); 1])), a1);
				v184 = and_r(v24, v183);
				v185 = bic_r(v24, v183);
				v186 = any(&v184);
				if v186 {
					v269 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v179, splat(7u32 as u32)).0[r], vdupq_n_s32(-3)))), splat(8u32 as u32));
					v272 = v269;
					break 'b30;
				} else {
					v272 = splat(v29 as u32);
					break 'b30;
				}
			}
			sta_u32(v180, v24, bsl_r(v185, splat(0u32 as u32), v272));
			return ;
		}
	} else {
		ib5d791ec309f318e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v49, a1, v53);
		return ;
	}
}

/// `chains_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7491f6b00f1a8efa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v189: R<1>;
	let mut v194: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v198: R<1>;
	let mut v199: u32;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v246: R<1>;
	let mut v248: R<2>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v298: bool;
	let mut v261: bool;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v325: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v275: R<1>;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v334: R<1>;
	let mut v289: R<1>;
	let mut v293: R<1>;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64 + 7936);
	v64 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64 + 42496);
	{ let f = [(v66 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v64 as u64) as *mut u8, 176); }
	{ let f = [(v64 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v63 as u64) as *mut u8, 176); }
	v69 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(16u32) as u32), a28);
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
			v123 = cne_r(v91, splat(0u32 as u32));
			v124 = and_r(v110, v123);
			v125 = orr_r(v109, v124);
			v126 = bic_r(v110, v125);
			v127 = any(&v126);
			if v127 {
				v131 = (((v77.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v63, v131);
				v133 = id042868f1661f654(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, splat64(v63 as u64), splat64(v80 as u64));
				(v136, v137, v138, v139, v140, v141) = (v126, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v142 = any(&v136);
						if v142 {
							v150 = clt_r(v137, v133);
							v151 = and_r(v136, v150);
							v152 = any(&v151);
							if v152 {
								v156 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v137));
								v157 = add_r(v156, splat(4u32 as u32));
								v160 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v151, v157), 1);
								v161 = add_r(v156, splat(8u32 as u32));
								v164 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v151, v161), 1);
								v166 = bsl_r(v151, add_r(v138, v160), v138);
								v169 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v151, v156), 1);
								v172 = bsl_r(v151, add_r(v139, mul_r(v160, v169)), v139);
								v173 = cgt_r(v160, splat(0u32 as u32));
								v174 = and_r(v164, splat(65535u32 as u32));
								v177 = and_r(v173, cgt_r(v174, v140));
								v178 = and_r(v151, v177);
								v179 = bsl_r(v178, v174, v140);
								v183 = bsl_r(v151, add_r(v141, mul_r(v160, R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))), v141);
								v184 = bic_r(v151, v125);
								v185 = any(&v184);
								if v185 {
									v189 = bsl_r(v184, add_r(v137, splat(1u32 as u32)), v137);
									(v136, v137, v138, v139, v140, v141) = (v184, v189, v166, v172, v179, v183);
									continue 'l13;
								} else {
									(v144, v145, v146, v147) = (v183, v166, v172, v179);
									break 'b18;
								}
							} else {
								(v144, v145, v146, v147) = (v141, v138, v139, v140);
								break 'b18;
							}
						} else {
							(v144, v145, v146, v147) = (v141, v138, v139, v140);
							break 'b18;
						}
					}
					(v192, v193) = (v126, splat(16u32 as u32));
					'l21: loop {
						'b26: {
							v194 = any(&v192);
							if v194 {
								v221 = clt_r(v193, mul_r(splat(2u32 as u32), v144));
								v222 = and_r(v192, v221);
								v223 = any(&v222);
								if v223 {
									v227 = bsl_r(v222, mul_r(v193, splat(2u32 as u32)), v193);
									v228 = bic_r(v222, v125);
									(v192, v193) = (v228, v227);
									continue 'l21;
								} else {
									break 'b26;
								}
							} else {
								break 'b26;
							}
						}
						v198 = add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v133)), splat(7u32 as u32));
						v199 = (!7u32);
						v200 = and_r(v198, splat(v199 as u32));
						v202 = add_r(v200, mul_r(splat(8u32 as u32), v193));
						v203 = mul_r(splat(4u32 as u32), v145);
						v204 = add_r(v202, v203);
						v207 = and_r(add_r(add_r(v204, v203), splat(7u32 as u32)), splat(v199 as u32));
						v209 = add_r(v207, mul_r(splat(4u32 as u32), v146));
						v211 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v88, 10u32, cat_w(v209, R([vdupq_n_u32(0); 1])));
						v213 = ceq_r(v211, R([vdupq_n_u32(0); 1]));
						v214 = and_r(v126, v213);
						v215 = orr_r(v125, v214);
						v216 = bic_r(v126, v215);
						v217 = any(&v216);
						if v217 {
							(v233, v234, v235, v236) = (v216, splat(0u32 as u32), splat(0u32 as u32), v207);
							'l29: loop {
								'b34: {
									v237 = any(&v233);
									if v237 {
										v240 = clt_r(v234, v133);
										v241 = and_r(v233, v240);
										v242 = any(&v241);
										if v242 {
											v246 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v234));
											v248 = add64(splat64(v132 as u64), cat_w(v246, R([vdupq_n_u32(0); 1])));
											v249 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v241, v246), 1);
											v250 = add_r(v246, splat(4u32 as u32));
											v253 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v241, v250), 1);
											{ let i = words1(v246); stj_u32(v241, v235, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											(v257, v258, v259, v260) = (v241, splat(0u32 as u32), v235, v236);
											'l35: loop {
												'b45: {
													v261 = any(&v257);
													if v261 {
														v269 = clt_r(v258, v253);
														v270 = and_r(v257, v269);
														v271 = any(&v270);
														if v271 {
															v275 = add_r(v202, mul_r(splat(4u32 as u32), v259));
															{ let i = words1(v275); stj_u32(v270, v260, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v280 = bsl_r(v270, add_r(v259, splat(1u32 as u32)), v259);
															v283 = bsl_r(v270, add_r(v260, mul_r(splat(4u32 as u32), v249)), v260);
															v284 = bic_r(v270, v215);
															v285 = any(&v284);
															if v285 {
																v289 = bsl_r(v284, add_r(v258, splat(1u32 as u32)), v258);
																(v257, v258, v259, v260) = (v284, v289, v280, v283);
																continue 'l35;
															} else {
																(v263, v264) = (v280, v283);
																break 'b45;
															}
														} else {
															(v263, v264) = (v259, v260);
															break 'b45;
														}
													} else {
														(v263, v264) = (v259, v260);
														break 'b45;
													}
												}
												v265 = bic_r(v241, v215);
												v266 = any(&v265);
												if v266 {
													v293 = bsl_r(v265, add_r(v234, splat(1u32 as u32)), v234);
													(v233, v234, v235, v236) = (v265, v293, v263, v264);
													continue 'l29;
												} else {
													(v296, v297) = (v216, splat(0u32 as u32));
													break 'b34;
												}
											}
										} else {
											(v296, v297) = (v216, splat(0u32 as u32));
											break 'b34;
										}
									} else {
										(v296, v297) = (v216, splat(0u32 as u32));
										break 'b34;
									}
								}
								'l34: loop {
									'b42: {
										v298 = any(&v296);
										if v298 {
											v319 = clt_r(v297, mul_r(splat(2u32 as u32), v193));
											v320 = and_r(v296, v319);
											v321 = any(&v320);
											if v321 {
												v325 = add_r(v200, mul_r(splat(4u32 as u32), v297));
												{ let i = words1(v325); stj_u32(v320, splat(0u32 as u32), |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v329 = bic_r(v320, v215);
												v330 = any(&v329);
												if v330 {
													v334 = bsl_r(v329, add_r(v297, splat(1u32 as u32)), v297);
													(v296, v297) = (v329, v334);
													continue 'l34;
												} else {
													break 'b42;
												}
											} else {
												break 'b42;
											}
										} else {
											break 'b42;
										}
									}
									(((v132.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned((words1(v133)[last(&v216)] as u32));
									(((v132.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned((words1(v145)[last(&v216)] as u32));
									(((v132.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned((words1(v147)[last(&v216)] as u32));
									(((v132.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned((words1(v193)[last(&v216)] as u32));
									(((v132.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned((words1(v200)[last(&v216)] as u32));
									(((v132.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned((words1(v202)[last(&v216)] as u32));
									(((v132.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words1(v204)[last(&v216)] as u32));
									(((v132.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words1(v209)[last(&v216)] as u32));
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
	}
}

/// `house_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75494ba3e5e6248f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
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
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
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
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i36baedfdd19ee0a9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `consolidate_enckeys_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i755e65a987aedd7a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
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
	let mut v39: R<2>;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 208);
		v11 = fla(cx.fp as u64 + 14080, 208);
		i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 51712, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v3, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
		v16 = fla(cx.fp as u64 + 20736, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7628, 208);
		v21 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v22 = fla(cx.fp as u64 + 22784, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v3, 64);
			break 'b3;
		} else {
			i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v37);
		v39 = fla(cx.fp as u64 + 25088, 104);
		v41 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v42 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v41);
		v43 = fla(cx.fp as u64 + 32256, 64);
		cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v3, 64);
		v45 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v47 = lda_u32(add64(v45, splat64(4u64 as u64)), v3);
		v48 = fla(cx.fp as u64 + 28416, 104);
		v50 = splat(if ((v42 == v42)) { u32::MAX } else { 0 });
		v51 = bic_r(v3, v50);
		v52 = (l64(v10)[first(&v3)] as u64);
		v54 = eq64(v10, splat64(v52 as u64));
		v55 = bic_r(v3, v54);
		v56 = orr_r(v51, v55);
		v57 = any(&v56);
		if v57 {
			ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, splat64(v42 as u64), v10, v47);
			v60 = fla(cx.fp as u64 + 57856, 104);
			cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v3, 104);
			break 'b6;
		} else {
			i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v42, v52, v47);
			v64 = fla(cx.fp as u64 + 57856, 104);
			cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v3, 104);
			break 'b6;
		}
	}
	cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v3, 104);
	cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v3, 64);
	v69 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
	v71 = lda_u32(add64(v69, splat64(8u64 as u64)), v3);
	v73 = cne_r(v71, splat(0u32 as u32));
	v74 = bic_r(v3, v73);
	v75 = fla(cx.fp as u64 + 25164, 104);
	v76 = ld_u32(((cx.fp as u64 + 25164)) as *const u8, iota(0), 104);
	v77 = mul_r(splat(2u32 as u32), v76);
	v78 = fla(cx.fp as u64 + 25180, 104);
	v79 = ld_u32(((cx.fp as u64 + 25180)) as *const u8, iota(0), 104);
	return bsl_r(v74, mul_r(v77, v79), splat(0u32 as u32));
}

/// `wave_retract_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75a7a1004ed0c7d2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
	let mut v42: u32;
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
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v182: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v210: R<2>;
	let mut v211: R<1>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v216: R<1>;
	let mut v224: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v256: R<2>;
	let mut v258: R<1>;
	let mut v266: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v294: R<2>;
	let mut v295: R<1>;
	let mut v296: R<2>;
	let mut v297: R<1>;
	let mut v298: R<2>;
	let mut v300: R<1>;
	let mut v308: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v318: R<1>;
	let mut v319: R<2>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v336: R<2>;
	let mut v337: R<1>;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v340: R<2>;
	let mut v342: R<1>;
	let mut v350: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v360: R<1>;
	let mut v361: R<2>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v378: R<2>;
	let mut v379: R<1>;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v382: R<2>;
	let mut v384: R<1>;
	let mut v392: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v402: R<1>;
	let mut v403: R<2>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v420: R<2>;
	let mut v421: R<1>;
	let mut v422: R<2>;
	let mut v423: R<1>;
	let mut v424: R<2>;
	let mut v426: R<1>;
	let mut v434: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v444: R<1>;
	let mut v445: R<2>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: bool;
	let mut v462: R<2>;
	let mut v463: R<1>;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v466: R<2>;
	let mut v468: R<1>;
	v12 = k;
	v42 = 0u32;
	v58 = (l64(a3)[first(&v12)] as u64);
	v60 = eq64(a3, splat64(v58 as u64));
	v61 = bic_r(v12, v60);
	v62 = any(&v61);
	if v62 {
		v64 = (cx.fp as u64 + 7936);
		v65 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v67 = (cx.fp as u64 + 37376);
		{ let f = [(v67 as u64); 16]; core::ptr::copy(f[first(&v12)] as *const u8, (v65 as u64) as *mut u8, 176); }
		{ let f = [(v65 as u64); 16]; core::ptr::copy(f[first(&v12)] as *const u8, (v64 as u64) as *mut u8, 176); }
		v70 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, a27);
		v72 = ceq_r(v70, splat(4294967295u32 as u32));
		v73 = and_r(v12, v72);
		v74 = bic_r(v12, v73);
		v75 = any(&v74);
		if v75 {
			'b7: {
				v79 = (words1(v70)[first(&v74)] as u32);
				v80 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v74, a5, a3, v79);
				v82 = lda_u32(add64(a3, splat64(12u64 as u64)), v74);
				v87 = bsl_w(v74, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v70, v82), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v89 = lda_u32(add64(a3, splat64(16u64 as u64)), v74);
				v93 = bsl_w(v74, add64(splat64(a2 as u64), cat_w(mul_r(v70, v89), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v99 = mul64(cat_w(mul_r(v70, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v101 = bsl_w(v74, add64(splat64(a4 as u64), v99), splat64(a4 as u64));
				v103 = bsl_w(v74, add64(splat64(a5 as u64), v99), splat64(a5 as u64));
				v106 = add_r(mul_r(sub_r(splat(a27 as u32), v80), splat(16u32 as u32)), a28);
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
				'b12: {
					v138 = add64(v93, splat64(20u64 as u64));
					v139 = lda_u32(v138, v135);
					v143 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v139.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v144 = and_r(v135, v143);
					v145 = bic_r(v135, v143);
					v146 = any(&v144);
					if v146 {
						v150 = lda_u32(add64(v87, splat64(8u64 as u64)), v144);
						v151 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v64, v150);
						v153 = lda_u32(add64(v151, splat64(320u64 as u64)), v144);
						v154 = add_r(splat(320u32 as u32), v153);
						v156 = lda_u32(add64(v151, splat64(616u64 as u64)), v144);
						v158 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v154, v156).0[r], vdupq_n_s32(-2))));
						v161 = v158;
						break 'b12;
					} else {
						v161 = splat(v42 as u32);
						break 'b12;
					}
				}
				'b15: {
					v164 = clt_r(v106, bsl_r(v145, splat(0u32 as u32), v161));
					v165 = and_r(v135, v164);
					v166 = any(&v165);
					if v166 {
						v168 = add64(v87, splat64(8u64 as u64));
						v169 = lda_u32(v168, v165);
						v170 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v165, v64, v169);
						v171 = lda_u32(v168, v165);
						v172 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v165, v64, v171);
						v174 = lda_u32(add64(v172, splat64(616u64 as u64)), v165);
						sta_u32(add64(v170, cat_w(add_r(v174, mul_r(splat(4u32 as u32), v106)), R([vdupq_n_u32(0); 1]))), v165, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v182 = lda_u32(v138, v135);
					v186 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v182.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v187 = and_r(v135, v186);
					v188 = bic_r(v135, v186);
					v189 = any(&v187);
					if v189 {
						v192 = lda_u32(add64(v87, splat64(12u64 as u64)), v187);
						v193 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v187, v64, v192);
						v195 = lda_u32(add64(v193, splat64(320u64 as u64)), v187);
						v196 = add_r(splat(320u32 as u32), v195);
						v198 = lda_u32(add64(v193, splat64(616u64 as u64)), v187);
						v200 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v196, v198).0[r], vdupq_n_s32(-2))));
						v203 = v200;
						break 'b18;
					} else {
						v203 = splat(v42 as u32);
						break 'b18;
					}
				}
				'b21: {
					v206 = clt_r(v106, bsl_r(v188, splat(0u32 as u32), v203));
					v207 = and_r(v135, v206);
					v208 = any(&v207);
					if v208 {
						v210 = add64(v87, splat64(12u64 as u64));
						v211 = lda_u32(v210, v207);
						v212 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v207, v64, v211);
						v213 = lda_u32(v210, v207);
						v214 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v207, v64, v213);
						v216 = lda_u32(add64(v214, splat64(616u64 as u64)), v207);
						sta_u32(add64(v212, cat_w(add_r(v216, mul_r(splat(4u32 as u32), v106)), R([vdupq_n_u32(0); 1]))), v207, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v224 = lda_u32(v138, v135);
					v228 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v224.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v229 = and_r(v135, v228);
					v230 = bic_r(v135, v228);
					v231 = any(&v229);
					if v231 {
						v234 = lda_u32(add64(v87, splat64(16u64 as u64)), v229);
						v235 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v229, v64, v234);
						v237 = lda_u32(add64(v235, splat64(320u64 as u64)), v229);
						v238 = add_r(splat(320u32 as u32), v237);
						v240 = lda_u32(add64(v235, splat64(616u64 as u64)), v229);
						v242 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v238, v240).0[r], vdupq_n_s32(-2))));
						v245 = v242;
						break 'b24;
					} else {
						v245 = splat(v42 as u32);
						break 'b24;
					}
				}
				'b27: {
					v248 = clt_r(v106, bsl_r(v230, splat(0u32 as u32), v245));
					v249 = and_r(v135, v248);
					v250 = any(&v249);
					if v250 {
						v252 = add64(v87, splat64(16u64 as u64));
						v253 = lda_u32(v252, v249);
						v254 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v249, v64, v253);
						v255 = lda_u32(v252, v249);
						v256 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v249, v64, v255);
						v258 = lda_u32(add64(v256, splat64(616u64 as u64)), v249);
						sta_u32(add64(v254, cat_w(add_r(v258, mul_r(splat(4u32 as u32), v106)), R([vdupq_n_u32(0); 1]))), v249, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v266 = lda_u32(v138, v135);
					v270 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v266.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v271 = and_r(v135, v270);
					v272 = bic_r(v135, v270);
					v273 = any(&v271);
					if v273 {
						v276 = lda_u32(add64(v87, splat64(20u64 as u64)), v271);
						v277 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v271, v64, v276);
						v279 = lda_u32(add64(v277, splat64(320u64 as u64)), v271);
						v280 = add_r(splat(320u32 as u32), v279);
						v282 = lda_u32(add64(v277, splat64(616u64 as u64)), v271);
						v284 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v280, v282).0[r], vdupq_n_s32(-2))));
						v287 = v284;
						break 'b30;
					} else {
						v287 = splat(v42 as u32);
						break 'b30;
					}
				}
				'b33: {
					v290 = clt_r(v106, bsl_r(v272, splat(0u32 as u32), v287));
					v291 = and_r(v135, v290);
					v292 = any(&v291);
					if v292 {
						v294 = add64(v87, splat64(20u64 as u64));
						v295 = lda_u32(v294, v291);
						v296 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v64, v295);
						v297 = lda_u32(v294, v291);
						v298 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v64, v297);
						v300 = lda_u32(add64(v298, splat64(616u64 as u64)), v291);
						sta_u32(add64(v296, cat_w(add_r(v300, mul_r(splat(4u32 as u32), v106)), R([vdupq_n_u32(0); 1]))), v291, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v308 = lda_u32(v138, v135);
					v312 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v308.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v313 = and_r(v135, v312);
					v314 = bic_r(v135, v312);
					v315 = any(&v313);
					if v315 {
						v318 = lda_u32(add64(v87, splat64(24u64 as u64)), v313);
						v319 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v313, v64, v318);
						v321 = lda_u32(add64(v319, splat64(320u64 as u64)), v313);
						v322 = add_r(splat(320u32 as u32), v321);
						v324 = lda_u32(add64(v319, splat64(616u64 as u64)), v313);
						v326 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v322, v324).0[r], vdupq_n_s32(-2))));
						v329 = v326;
						break 'b36;
					} else {
						v329 = splat(v42 as u32);
						break 'b36;
					}
				}
				'b39: {
					v332 = clt_r(v106, bsl_r(v314, splat(0u32 as u32), v329));
					v333 = and_r(v135, v332);
					v334 = any(&v333);
					if v334 {
						v336 = add64(v87, splat64(24u64 as u64));
						v337 = lda_u32(v336, v333);
						v338 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v333, v64, v337);
						v339 = lda_u32(v336, v333);
						v340 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v333, v64, v339);
						v342 = lda_u32(add64(v340, splat64(616u64 as u64)), v333);
						sta_u32(add64(v338, cat_w(add_r(v342, mul_r(splat(4u32 as u32), v106)), R([vdupq_n_u32(0); 1]))), v333, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v350 = lda_u32(v138, v135);
					v354 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v350.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v355 = and_r(v135, v354);
					v356 = bic_r(v135, v354);
					v357 = any(&v355);
					if v357 {
						v360 = lda_u32(add64(v87, splat64(28u64 as u64)), v355);
						v361 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v355, v64, v360);
						v363 = lda_u32(add64(v361, splat64(320u64 as u64)), v355);
						v364 = add_r(splat(320u32 as u32), v363);
						v366 = lda_u32(add64(v361, splat64(616u64 as u64)), v355);
						v368 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v364, v366).0[r], vdupq_n_s32(-2))));
						v371 = v368;
						break 'b42;
					} else {
						v371 = splat(v42 as u32);
						break 'b42;
					}
				}
				'b45: {
					v374 = clt_r(v106, bsl_r(v356, splat(0u32 as u32), v371));
					v375 = and_r(v135, v374);
					v376 = any(&v375);
					if v376 {
						v378 = add64(v87, splat64(28u64 as u64));
						v379 = lda_u32(v378, v375);
						v380 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v375, v64, v379);
						v381 = lda_u32(v378, v375);
						v382 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v375, v64, v381);
						v384 = lda_u32(add64(v382, splat64(616u64 as u64)), v375);
						sta_u32(add64(v380, cat_w(add_r(v384, mul_r(splat(4u32 as u32), v106)), R([vdupq_n_u32(0); 1]))), v375, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v392 = lda_u32(v138, v135);
					v396 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v392.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v397 = and_r(v135, v396);
					v398 = bic_r(v135, v396);
					v399 = any(&v397);
					if v399 {
						v402 = lda_u32(add64(v87, splat64(32u64 as u64)), v397);
						v403 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v397, v64, v402);
						v405 = lda_u32(add64(v403, splat64(320u64 as u64)), v397);
						v406 = add_r(splat(320u32 as u32), v405);
						v408 = lda_u32(add64(v403, splat64(616u64 as u64)), v397);
						v410 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v406, v408).0[r], vdupq_n_s32(-2))));
						v413 = v410;
						break 'b48;
					} else {
						v413 = splat(v42 as u32);
						break 'b48;
					}
				}
				'b51: {
					v416 = clt_r(v106, bsl_r(v398, splat(0u32 as u32), v413));
					v417 = and_r(v135, v416);
					v418 = any(&v417);
					if v418 {
						v420 = add64(v87, splat64(32u64 as u64));
						v421 = lda_u32(v420, v417);
						v422 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v417, v64, v421);
						v423 = lda_u32(v420, v417);
						v424 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v417, v64, v423);
						v426 = lda_u32(add64(v424, splat64(616u64 as u64)), v417);
						sta_u32(add64(v422, cat_w(add_r(v426, mul_r(splat(4u32 as u32), v106)), R([vdupq_n_u32(0); 1]))), v417, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v434 = lda_u32(v138, v135);
					v438 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v434.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v439 = and_r(v135, v438);
					v440 = bic_r(v135, v438);
					v441 = any(&v439);
					if v441 {
						v444 = lda_u32(add64(v87, splat64(36u64 as u64)), v439);
						v445 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v439, v64, v444);
						v447 = lda_u32(add64(v445, splat64(320u64 as u64)), v439);
						v448 = add_r(splat(320u32 as u32), v447);
						v450 = lda_u32(add64(v445, splat64(616u64 as u64)), v439);
						v452 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v448, v450).0[r], vdupq_n_s32(-2))));
						v455 = v452;
						break 'b54;
					} else {
						v455 = splat(v42 as u32);
						break 'b54;
					}
				}
				v458 = clt_r(v106, bsl_r(v440, splat(0u32 as u32), v455));
				v459 = and_r(v135, v458);
				v460 = any(&v459);
				if v460 {
					v462 = add64(v87, splat64(36u64 as u64));
					v463 = lda_u32(v462, v459);
					v464 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v459, v64, v463);
					v465 = lda_u32(v462, v459);
					v466 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v459, v64, v465);
					v468 = lda_u32(add64(v466, splat64(616u64 as u64)), v459);
					sta_u32(add64(v464, cat_w(add_r(v468, mul_r(splat(4u32 as u32), v106)), R([vdupq_n_u32(0); 1]))), v459, splat(0u32 as u32));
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
		i7b5d1754c49a1761(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v12, a0, a1, a2, v58, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `order_seal_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75bd0ad5d0342b8b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 7424, 144);
	v8 = fla(cx.fp as u64 + 12032, 144);
	ife52b3ec5c8f1f91(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
	v10 = fla(cx.fp as u64 + 31744, 144);
	cpyb((cx.fp as u64 + 12032), (cx.fp as u64 + 31744), &v0, 144);
	cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 12032), &v0, 144);
	v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v15 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v14);
	v16 = fla(cx.fp as u64 + 7560, 144);
	v17 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
	v18 = v17;
	v19 = bic_r(v0, v18);
	return bsl_r(v19, splat(1u32 as u32), splat(0u32 as u32));
}

/// `seq_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75f15a8211aaaf77(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) {
	let mut v0: R<1>;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	'b3: {
		v0 = k;
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		v28 = fla(cx.fp as u64 + 3840, 32);
		if ((a2 == 0u32)) {
			v33 = 3u32;
			break 'b3;
		} else {
			v33 = 4u32;
			break 'b3;
		}
	}
	{ let i = words1(iota(0)); stj_u32(v0, splat(v33 as u32), |j| (((cx.fp as u64 + 3840)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 3844, 32);
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64 + 3844)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 3848, 32);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a2 as u32), |j| (((cx.fp as u64 + 3848)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 3852, 32);
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64 + 3852)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v41 = fla(cx.fp as u64 + 3856, 32);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64 + 3856)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v43 = fla(cx.fp as u64 + 3860, 32);
	v51 = add_r(add_r(splat(v21 as u32), mul_r(add_r(mul_r(add_r(mul_r(add_r(splat(v19 as u32), a1), splat(v23 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
	v54 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v51), 1);
	{ let i = words1(iota(0)); stj_u32(v0, add_r(v54, splat(a2 as u32)), |j| (((cx.fp as u64 + 3860)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v57 = fla(cx.fp as u64 + 3864, 32);
	{ let i = words1(iota(0)); stj_u32(v0, add_r(splat(v25 as u32), mul_r(add_r(mul_r(add_r(mul_r(splat(2u32 as u32), a1), splat(a2 as u32)), splat(v27 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64 + 3864)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v65 = fla(cx.fp as u64 + 3868, 32);
	{ let i = words1(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64 + 3868)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v67 = fla(cx.fp as u64 + 5120, 32);
	cpyb((cx.fp as u64 + 5120), (cx.fp as u64 + 3840), &v0, 32);
	return ;
}

/// `consolidate_passes`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7615a56b9d1aab54(cx: Cx) {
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
	ie405b2c5ef383035(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `change_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i761c012874cb3617(cx: Cx) {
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
	i5609b9f54fee548a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `semi_change_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7621a1bbdccbb594(cx: Cx) {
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
	i67e4f029bb15c4b4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `digest_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7646dbfb8287f918(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v32: u64;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v42: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v12 = (((a0 as u64)) as *const u64).read_unaligned();
		v13 = (((a1 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v19 = (((v12.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v21 = ceq_r(a2, splat(v19 as u32));
		v22 = and_r(v1, v21);
		v23 = any(&v22);
		if v23 {
			v32 = (((v13.wrapping_add(((v15.wrapping_add(8u32.wrapping_mul(v19.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0))) as u64))) as u64)) as *const u64).read_unaligned();
			(v35, v36) = (v22, v32);
			break 'b3;
		} else {
			(v35, v36) = (v5, v10);
			break 'b3;
		}
	}
	'b6: {
		v37 = bic_r(v1, v35);
		v38 = any(&v37);
		if v38 {
			v42 = add_r(splat(v15 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-6))))));
			v45 = ld_u64((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v37, v42), 1);
			v47 = add_r(splat(v17 as u32), mul_r(splat(8u32 as u32), a2));
			v50 = ld_u64((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v37, v47), 1);
			v52 = bsl_w(v37, add64(v45, v50), splat64(v36 as u64));
			v55 = v52;
			break 'b6;
		} else {
			v55 = splat64(v36 as u64);
			break 'b6;
		}
	}
	return v55;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7694a6538bc99593(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	v3 = k;
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
	v19 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v21 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
	v23 = add64(shrv64(v19, and_r(lo::<1, 2>(v21), splat(63))), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v24)));
	v32 = sub64(v19, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v21), splat(63))));
	v33 = add_r(a2, v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<1, 2>(shrv64(v32, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<1, 2>(v32)), v49);
	v54 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}

/// `order_seal`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76b0b072ae37c8e1(cx: Cx) {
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
	i9e20e2a1afdf17b9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_sketch_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76e25806fb54badc(cx: Cx) {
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
	icb16497588fccc43(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_pscan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77096674a843a584(cx: Cx) {
	let mut v11: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v78: u32;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v94: u32;
	let mut v95: u64;
	let mut v96: u64;
	let mut v98: u64;
	let mut v101: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v105: u32;
	let mut v109: u64;
	let mut v112: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v126: u64;
	let mut v131: u32;
	let mut v132: bool;
	let mut v146: R<1>;
	let mut v143: u32;
	let mut v144: bool;
	let mut v137: u32;
	let mut v138: bool;
	let mut v147: bool;
	let mut v155: R<1>;
	let mut v151: u32;
	let mut v153: R<1>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v179: u32;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v163: u32;
	let mut v157: i32;
	let mut v159: R<1>;
	let mut v187: R<2>;
	let mut v191: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v197: R<2>;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: u64;
	let mut v206: u32;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: u64;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<2>;
	let mut v223: u64;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: u64;
	let mut v233: u32;
	let mut v236: u32;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: u32;
	let mut v263: u32;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: u32;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v271: R<2>;
	let mut v276: R<1>;
	let mut v277: u32;
	let mut v278: R<1>;
	let mut v274: R<2>;
	let mut v316: R<1>;
	let mut v317: u32;
	let mut v318: R<1>;
	let mut v482: R<2>;
	let mut v483: u64;
	let mut v484: R<2>;
	let mut v485: R<1>;
	let mut v486: u32;
	let mut v492: R<2>;
	let mut v493: u64;
	let mut v497: u64;
	let mut v499: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: u32;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v330: u32;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v508: u64;
	let mut v510: u32;
	let mut v513: u32;
	let mut v294: R<1>;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v300: R<1>;
	let mut v301: u32;
	let mut v303: R<2>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v516: u32;
	let mut v517: R<2>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<2>;
	let mut v521: u64;
	let mut v541: u64;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v314: bool;
	let mut v341: R<2>;
	let mut v342: R<1>;
	let mut v522: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: u32;
	let mut v545: R<2>;
	let mut v546: u32;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v556: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v563: R<2>;
	let mut v565: R<2>;
	let mut v567: R<1>;
	let mut v569: R<2>;
	let mut v570: u32;
	let mut v667: R<2>;
	let mut v668: u64;
	let mut v669: R<2>;
	let mut v670: R<1>;
	let mut v671: u32;
	let mut v675: u64;
	let mut v676: u64;
	let mut v678: R<2>;
	let mut v679: u64;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v449: R<2>;
	let mut v450: R<1>;
	let mut v451: u32;
	let mut v452: u32;
	let mut v453: u32;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v367: R<1>;
	let mut v368: u32;
	let mut v369: R<1>;
	let mut v575: R<1>;
	let mut v576: bool;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<1>;
	let mut v473: R<2>;
	let mut v474: R<1>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v375: R<1>;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v380: u32;
	let mut v578: R<1>;
	let mut v581: R<2>;
	let mut v584: R<1>;
	let mut v587: R<2>;
	let mut v384: R<2>;
	let mut v385: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v392: R<2>;
	let mut v393: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v424: u32;
	let mut v399: R<2>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v408: R<2>;
	let mut v412: u32;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v415: u32;
	let mut v416: u32;
	let mut v596: u32;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: u64;
	let mut v624: R<2>;
	let mut v625: u64;
	let mut v626: R<2>;
	let mut v419: u64;
	let mut v420: u32;
	let mut v422: u32;
	let mut v600: u32;
	let mut v605: u32;
	let mut v607: u64;
	let mut v611: u32;
	let mut v613: u64;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: u64;
	let mut v621: u32;
	let mut v628: R<2>;
	let mut v632: R<2>;
	let mut v634: R<2>;
	let mut v636: R<2>;
	let mut v639: bool;
	let mut v435: u32;
	let mut v645: R<2>;
	let mut v646: R<1>;
	let mut v649: R<2>;
	let mut v650: u64;
	let mut v651: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: u64;
	let mut v661: u64;
	let mut v662: u32;
	'b5: {
		v11 = R([vdupq_n_u32(u32::MAX); 1]);
		v12 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(3) as u64);
		v16 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v44 = (cx.tg as u64 + 0);
		v45 = (cx.tg as u64 + 272);
		v46 = 0u32;
		v56 = 0u64;
		v58 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v15.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v61 = (((v15 as u64)) as *const u32).read_unaligned();
		if ((v39 != 0)) {
			v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v68 = (((v39.wrapping_add((((v40 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v64 >= v68)) {
				return;
			} else {
				v73 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v78 = (((v39.wrapping_add((((v40.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v73 >= v78)) {
					return;
				} else {
					v82 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v87 = (((v39.wrapping_add((((v40.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v82 >= v87)) {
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
	v92 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v93 = iota(cx.lid0);
	v94 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v95 = (cx.fp as u64 + 16896);
	v96 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v11, v12, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38);
	v98 = (cx.fp as u64 + 71168);
	{ let f = [(v98 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v96 as u64) as *mut u8, 176); }
	{ let f = [(v96 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v95 as u64) as *mut u8, 176); }
	v101 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v11, v17, v15, v92);
	if ((v101 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v105 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v11, v17, v15, v101);
			v109 = v13.wrapping_add((((v101.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v112 = v14.wrapping_add(((v101.wrapping_mul(v60) as u64)));
			v118 = ((v101.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v119 = v16.wrapping_add(v118);
			v120 = v17.wrapping_add(v118);
			v121 = v92.wrapping_sub(v105);
			v123 = ceq_r(v93, splat(0u32 as u32));
			v124 = any(&v123);
			if v124 {
				'b17: {
					v126 = v44.wrapping_add(0u64);
					v131 = (((v119.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v132 = (v121 >= v131);
					if v132 {
						v146 = splat(if v132 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v143 = (((v120.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v144 = (v143 != 0u32);
							if v144 {
								v155 = splat(if v144 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v151 = (((v120.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v153 = bsl_r(v123, splat(if ((v151 != 0u32)) { u32::MAX } else { 0 }), splat(if v144 { u32::MAX } else { 0 }));
								v155 = v153;
								break 'b24;
							}
						}
						v157 = (words1(and_r(v155, splat(1)))[first(&v123)] as i32);
						v159 = bsl_r(v123, splat(if ((v157 != 0)) { u32::MAX } else { 0 }), splat(if v132 { u32::MAX } else { 0 }));
						v146 = v159;
						break 'b17;
					}
				}
				'b27: {
					v147 = (words1(v146)[first(&v123)] != 0);
					if v147 {
						v163 = 1u32;
						break 'b27;
					} else {
						v163 = 0u32;
						break 'b27;
					}
				}
				(((v126 as u64)) as *mut u32).write_unaligned(v163);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v137 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v138 = (v137 != 0u32);
		if v138 {
			return;
		} else {
			'b28: {
				v167 = fla(cx.fp as u64 + 29184, 208);
				v168 = fla(cx.fp as u64 + 35840, 208);
				i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v11, v95, v109, v112, true);
				v170 = fla(cx.fp as u64 + 73728, 208);
				cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 73728), &v11, 208);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 35840), &v11, 208);
				v173 = fla(cx.fp as u64 + 42496, 64);
				v174 = v109.wrapping_add(4u64);
				v175 = (((v174 as u64)) as *const u32).read_unaligned();
				v176 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v11, v95, v175);
				v177 = fla(cx.fp as u64 + 29388, 208);
				v178 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v179 = (((cx.fp as u64 + 29388).wrapping_add(first(&v11) as u64 * 208)) as *const u32).read_unaligned();
				v180 = fla(cx.fp as u64 + 44544, 64);
				v182 = splat(if ((v176 == v176)) { u32::MAX } else { 0 });
				v183 = bic_r(v11, v182);
				v184 = any(&v183);
				if v184 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v11, splat64(v176 as u64), splat(v179 as u32));
					v187 = fla(cx.fp as u64 + 57344, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 57344), &v11, 64);
					break 'b28;
				} else {
					id5b9d69bea2466c0(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v11, v176, v179);
					v191 = (cx.fp as u64 + 57344);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), [(v191 as u64); 16], &v11, 64);
					break 'b28;
				}
			}
			'b31: {
				cpyb((cx.fp as u64 + 42496), (cx.fp as u64 + 44544), &v11, 64);
				v195 = (((v174 as u64)) as *const u32).read_unaligned();
				v196 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v11, v95, v195);
				v197 = fla(cx.fp as u64 + 46848, 104);
				v199 = (((v109.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v200 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v11, v95, v199);
				v201 = fla(cx.fp as u64 + 54272, 64);
				cpyb((cx.fp as u64 + 54272), (cx.fp as u64 + 42496), &v11, 64);
				v203 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
				v204 = (((cx.fp as u64 + 54272).wrapping_add(first(&v11) as u64 * 64)) as *const u64).read_unaligned();
				v206 = (((v204.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v207 = fla(cx.fp as u64 + 50176, 104);
				v209 = splat(if ((v200 == v200)) { u32::MAX } else { 0 });
				v210 = bic_r(v11, v209);
				v211 = (l64(v167)[first(&v11)] as u64);
				v213 = eq64(v167, splat64(v211 as u64));
				v214 = bic_r(v11, v213);
				v215 = orr_r(v210, v214);
				v216 = any(&v215);
				if v216 {
					ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v11, splat64(v200 as u64), v167, splat(v206 as u32));
					v219 = fla(cx.fp as u64 + 79872, 104);
					cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 79872), &v11, 104);
					break 'b31;
				} else {
					i5f3ae0846958dcbb(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v11, v200, v211, v206);
					v223 = (cx.fp as u64 + 79872);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), [(v223 as u64); 16], &v11, 104);
					break 'b31;
				}
			}
			'b35: {
				cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 50176), &v11, 104);
				cpyb((cx.fp as u64 + 54272), (cx.fp as u64 + 42496), &v11, 64);
				v228 = fla(cx.fp as u64 + 59904, 64);
				cpyb((cx.fp as u64 + 59904), (cx.fp as u64 + 54272), &v11, 64);
				v230 = ld_u64(((cx.fp as u64 + 59904)) as *const u8, iota(0), 64);
				v231 = (((cx.fp as u64 + 59904).wrapping_add(first(&v11) as u64 * 64)) as *const u64).read_unaligned();
				v233 = (((v231.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v233)) {
					(v236, v237, v238, v239, v240, v241, v242) = (0u32, splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), 0u32);
					'l34: loop {
						'b49: {
							v243 = add_r(splat(v236 as u32), v93);
							v245 = clt_r(v243, splat(v233 as u32));
							v246 = bic_r(v11, v245);
							v247 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v248 = fla(cx.fp as u64 + 54324, 64);
							v249 = ld_u32(((cx.fp as u64 + 54324)) as *const u8, iota(0), 64);
							v250 = mul_r(splat(4u32 as u32), v243);
							v254 = lda_u32(add64(v247, cat_w(add_r(v249, v250), R([vdupq_n_u32(0); 1]))), v245);
							v256 = bsl_r(v246, splat(0u32 as u32), bsl_r(v245, v254, v237));
							v257 = fla(cx.fp as u64 + 58880, 8);
							v258 = and_r(v93, splat(15));
							v259 = R(core::array::from_fn(|r| vshlq_u32(v93.0[r], vdupq_n_s32(-4))));
							v260 = v94.checked_div(16u32).unwrap_or(0);
							if ((v260 <= 1u32)) {
								v271 = fla(cx.fp as u64 + 61952, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(16 * r), v.0[r]); } }
								(v276, v277, v278) = (v256, 1u32, v238);
								'l40: loop {
									v279 = { let v = words1(v276); let l = words1(splat(v277 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v280 = iota(cx.lid0 % 32);
									v282 = cge_r(v280, splat(v277 as u32));
									v283 = bic_r(v11, v282);
									v285 = bsl_r(v283, v276, bsl_r(v282, v279, v278));
									v287 = cge_r(v258, splat(v277 as u32));
									v289 = bsl_r(v287, add_r(v276, v285), v276);
									v290 = v277.wrapping_shl(1u32 as u32);
									if ((v290 < 16u32)) {
										(v276, v277, v278) = (v289, v290, v285);
										continue 'l40;
									} else {
										v294 = { let v = words1(v289); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v294; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(16 * r), v.0[r]); } }
										v296 = fla(cx.fp as u64 + 61696, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v289, v256), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v299 = fla(cx.fp as u64 + 61700, 8);
										v300 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(16 * r))));
										v301 = (((cx.fp as u64 + 61952).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v301 as u32), |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v303 = fla(cx.fp as u64 + 62976, 8);
										cpyb((cx.fp as u64 + 62976), (cx.fp as u64 + 61696), &v11, 8);
										(v306, v307, v308, v309) = (v285, v239, v240, v241);
										break 'b49;
									}
								}
							} else {
								v274 = fla(cx.fp as u64 + 61952, 4);
								(v316, v317, v318) = (v256, 1u32, v239);
								'l41: loop {
									v319 = { let v = words1(v316); let l = words1(splat(v317 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v320 = iota(cx.lid0 % 32);
									v322 = cge_r(v320, splat(v317 as u32));
									v323 = bic_r(v11, v322);
									v325 = bsl_r(v323, v316, bsl_r(v322, v319, v318));
									v327 = cge_r(v258, splat(v317 as u32));
									v329 = bsl_r(v327, add_r(v316, v325), v316);
									v330 = v317.wrapping_shl(1u32 as u32);
									if ((v330 < 16u32)) {
										(v316, v317, v318) = (v329, v330, v325);
										continue 'l41;
									} else {
										'b56: {
											{ let v: R<1> = v329; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 61952)) as *mut u32).add(16 * r), v.0[r]); } }
											v336 = ceq_r(v258, splat(15u32 as u32));
											v337 = any(&v336);
											if v337 {
												v341 = add64(splat64(v44 as u64), mul64(cat_w(v259, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v342 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(16 * r))));
												{ let i = words1(v259); stj_u32(v336, v342, |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b56;
											} else {
												break 'b56;
											}
										}
										'b81: {
											if ((v260 <= 16u32)) {
												v350 = clt_r(v258, splat(v260 as u32));
												v351 = bic_r(v11, v350);
												v355 = ld_u32(base_on(&v350, 0u64.wrapping_add((v44 as u64))), ix_on(v350, v258), 4);
												v357 = bsl_r(v351, splat(0u32 as u32), bsl_r(v350, v355, v240));
												(v367, v368, v369) = (v357, 1u32, v241);
												'l70: loop {
													v370 = { let v = words1(v367); let l = words1(splat(v368 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v372 = cge_r(v320, splat(v368 as u32));
													v373 = bic_r(v11, v372);
													v375 = bsl_r(v373, v367, bsl_r(v372, v370, v369));
													v377 = cge_r(v258, splat(v368 as u32));
													v379 = bsl_r(v377, add_r(v367, v375), v367);
													v380 = v368.wrapping_shl(1u32 as u32);
													if ((v380 < 16u32)) {
														(v367, v368, v369) = (v379, v380, v375);
														continue 'l70;
													} else {
														v384 = fla(cx.fp as u64 + 61696, 8);
														v385 = sub_r(v379, v357);
														v387 = { let v = words1(v385); let l = words1(and_r(v259, splat(15u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v388 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v387, v388), v256), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v392 = fla(cx.fp as u64 + 61700, 8);
														v393 = { let v = words1(v379); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v393, |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v360, v361) = (v357, v375);
														break 'b81;
													}
												}
											} else {
												'b79: {
													if v124 {
														'b84: {
															if v124 {
																if ((0u32 < v260)) {
																	(v415, v416) = (0u32, 0u32);
																	'l87: loop {
																		v419 = v44.wrapping_add((((v415 as u64)).wrapping_mul(4u64)));
																		v420 = (((v419 as u64)) as *const u32).read_unaligned();
																		(((v419 as u64)) as *mut u32).write_unaligned(v416);
																		v422 = v416.wrapping_add(v420);
																		if v124 {
																			v435 = v415.wrapping_add(1u32);
																			if v124 {
																				if ((v435 < v260)) {
																					(v415, v416) = (v435, v422);
																					continue 'l87;
																				} else {
																					v424 = v422;
																					break 'b84;
																				}
																			} else {
																				v424 = v422;
																				break 'b84;
																			}
																		} else {
																			v424 = v422;
																			break 'b84;
																		}
																	}
																} else {
																	v424 = 0u32;
																	break 'b84;
																}
															} else {
																v424 = 0u32;
																break 'b84;
															}
														}
														(((v44.wrapping_add((((v260 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v424);
														break 'b79;
													} else {
														break 'b79;
													}
												}
												v399 = fla(cx.fp as u64 + 61696, 8);
												v403 = ld_u32((0u64.wrapping_add((v44 as u64))) as *const u8, v259, 4);
												v404 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61952)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v403, v404), v256), |j| (((cx.fp as u64 + 61696)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v408 = fla(cx.fp as u64 + 61700, 8);
												v412 = (((v44.wrapping_add((((v260 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v412 as u32), |j| (((cx.fp as u64 + 61700)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v360, v361) = (v240, v241);
												break 'b81;
											}
										}
										v363 = fla(cx.fp as u64 + 61696, 8);
										v364 = fla(cx.fp as u64 + 62976, 8);
										cpyb((cx.fp as u64 + 62976), (cx.fp as u64 + 61696), &v11, 8);
										(v306, v307, v308, v309) = (v238, v325, v360, v361);
										break 'b49;
									}
								}
							}
						}
						'b62: {
							v310 = fla(cx.fp as u64 + 62976, 8);
							v311 = fla(cx.fp as u64 + 59136, 8);
							cpyb((cx.fp as u64 + 59136), (cx.fp as u64 + 62976), &v11, 8);
							cpyb((cx.fp as u64 + 58880), (cx.fp as u64 + 59136), &v11, 8);
							v314 = any(&v245);
							if v314 {
								'b67: {
									v444 = cne_r(v256, splat(0u32 as u32));
									v445 = and_r(v245, v444);
									v446 = any(&v445);
									if v446 {
										v456 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
										v457 = fla(cx.fp as u64 + 54328, 64);
										v458 = ld_u32(((cx.fp as u64 + 54328)) as *const u8, iota(0), 64);
										v459 = ld_u32(((cx.fp as u64 + 58880)) as *const u8, iota(0), 8);
										sta_u32(add64(v456, cat_w(add_r(v458, mul_r(splat(4u32 as u32), add_r(splat(v242 as u32), v459))), R([vdupq_n_u32(0); 1]))), v445, v243);
										break 'b67;
									} else {
										break 'b67;
									}
								}
								v468 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
								v469 = fla(cx.fp as u64 + 54296, 64);
								v470 = ld_u32(((cx.fp as u64 + 54296)) as *const u8, iota(0), 64);
								v473 = add64(v468, cat_w(add_r(v470, v250), R([vdupq_n_u32(0); 1])));
								v474 = ld_u32(((cx.fp as u64 + 58880)) as *const u8, iota(0), 8);
								sta_u32(v473, v245, sub_r(add_r(add_r(splat(v242 as u32), v474), v256), splat(1u32 as u32)));
								break 'b62;
							} else {
								break 'b62;
							}
						}
						v449 = fla(cx.fp as u64 + 58884, 8);
						v450 = ld_u32(((cx.fp as u64 + 58884)) as *const u8, iota(0), 8);
						v451 = (((cx.fp as u64 + 58884).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
						v452 = v242.wrapping_add(v451);
						v453 = v236.wrapping_add(v94);
						if ((v453 < v233)) {
							(v236, v237, v238, v239, v240, v241, v242) = (v453, v256, v306, v307, v308, v309, v452);
							continue 'l34;
						} else {
							v263 = v452;
							break 'b35;
						}
					}
				} else {
					v263 = 0u32;
					break 'b35;
				}
			}
			'b42: {
				v265 = cne_r(v93, splat(0u32 as u32));
				v266 = bic_r(v11, v265);
				v267 = any(&v266);
				if v267 {
					v482 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
					v483 = (((cx.fp as u64 + 54272).wrapping_add(first(&v266) as u64 * 64)) as *const u64).read_unaligned();
					v484 = fla(cx.fp as u64 + 54328, 64);
					v485 = ld_u32(((cx.fp as u64 + 54328)) as *const u8, iota(0), 64);
					v486 = (((cx.fp as u64 + 54328).wrapping_add(first(&v266) as u64 * 64)) as *const u32).read_unaligned();
					(((v483.wrapping_add(((v486.wrapping_add(4u32.wrapping_mul(v263)) as u64))) as u64)) as *mut u32).write_unaligned(v233);
					v492 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
					v493 = (((cx.fp as u64 + 54272).wrapping_add(first(&v266) as u64 * 64)) as *const u64).read_unaligned();
					(((v493.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v263);
					v497 = (((v196.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v499 = i496c78faaa78519f(Cx { fp: cx.fp.wrapping_add(59904), ..cx }, v266, v196, v120, 1u32, ((v497 as u32)), v263);
					break 'b42;
				} else {
					break 'b42;
				}
			}
			'b53: {
				cpyb((cx.fp as u64 + 54272), (cx.fp as u64 + 42496), &v11, 64);
				v503 = fla(cx.fp as u64 + 56320, 104);
				cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 46848), &v11, 104);
				v505 = fla(cx.fp as u64 + 63488, 64);
				cpyb((cx.fp as u64 + 63488), (cx.fp as u64 + 54272), &v11, 64);
				v507 = ld_u64(((cx.fp as u64 + 63488)) as *const u8, iota(0), 64);
				v508 = (((cx.fp as u64 + 63488).wrapping_add(first(&v11) as u64 * 64)) as *const u64).read_unaligned();
				v510 = (((v508.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v513 = v510.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
				if ((0u32 < v513)) {
					(v516, v517, v518, v519, v520, v521) = (0u32, splat64(v56 as u64), splat(v46 as u32), splat(v46 as u32), splat64(v56 as u64), 0u64);
					'l52: loop {
						v522 = add_r(splat(v516 as u32), v93);
						v524 = clt_r(v522, splat(v513 as u32));
						v525 = bic_r(v11, v524);
						v526 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 104);
						v527 = fla(cx.fp as u64 + 56332, 104);
						v528 = ld_u32(((cx.fp as u64 + 56332)) as *const u8, iota(0), 104);
						v529 = mul_r(splat(8u32 as u32), v522);
						v533 = lda_u64(add64(v526, cat_w(add_r(v528, v529), R([vdupq_n_u32(0); 1]))), v524);
						v535 = bsl_w(v525, splat64(0u64 as u64), bsl_w(v524, v533, v517));
						v536 = fla(cx.fp as u64 + 61696, 16);
						v537 = and_r(v93, splat(15));
						v538 = R(core::array::from_fn(|r| vshlq_u32(v93.0[r], vdupq_n_s32(-4))));
						v539 = v94.checked_div(16u32).unwrap_or(0);
						(v545, v546, v547, v548) = (v535, 1u32, v518, v519);
						'l57: loop {
							v549 = lo::<1, 2>(v545);
							v550 = { let v = words1(v549); let l = words1(splat(v546 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v551 = iota(cx.lid0 % 32);
							v553 = cge_r(v551, splat(v546 as u32));
							v554 = bic_r(v11, v553);
							v556 = bsl_r(v554, v549, bsl_r(v553, v550, v547));
							v558 = lo::<1, 2>(shr64(v545, (32u64 as u32) % 64));
							v559 = { let v = words1(v558); let l = words1(splat(v546 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v561 = bsl_r(v554, v558, bsl_r(v553, v559, v548));
							v563 = shl64(cat_w(v561, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
							v565 = orr_r(v563, cat_w(v556, R([vdupq_n_u32(0); 1])));
							v567 = cge_r(v537, splat(v546 as u32));
							v569 = bsl_w(v567, add64(v545, v565), v545);
							v570 = v546.wrapping_shl(1u32 as u32);
							if ((v570 < 16u32)) {
								(v545, v546, v547, v548) = (v569, v570, v556, v561);
								continue 'l57;
							} else {
								'b80: {
									v575 = ceq_r(v537, splat(15u32 as u32));
									v576 = any(&v575);
									if v576 {
										v578 = mul_r(splat(2u32 as u32), v538);
										v581 = add64(splat64(v45 as u64), mul64(cat_w(v578, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v578); stj_u32(v575, (lo::<1, 2>(v569)), |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v584 = add_r(v578, splat(1u32 as u32));
										v587 = add64(splat64(v45 as u64), mul64(cat_w(v584, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v584); stj_u32(v575, (lo::<1, 2>(shr64(v569, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b80;
									} else {
										break 'b80;
									}
								}
								'b89: {
									if ((0u32 < v539)) {
										(v596, v597, v598, v599) = (0u32, v520, splat64(0u64 as u64), 0u64);
										'l88: loop {
											v600 = 2u32.wrapping_mul(v596);
											v605 = (((v45.wrapping_add((((v600.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v607 = ((v605 as u64)).wrapping_shl(32u64 as u32);
											v611 = (((v45.wrapping_add((((v600 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v613 = (v607 | ((v611 as u64)));
											v615 = clt_r(splat(v596 as u32), v538);
											v616 = bic_r(v11, v615);
											v618 = bsl_w(v616, splat64(0u64 as u64), bsl_w(v615, splat64(v613 as u64), v597));
											v619 = add64(v598, v618);
											v620 = v599.wrapping_add(v613);
											v621 = v596.wrapping_add(1u32);
											if ((v621 < v539)) {
												(v596, v597, v598, v599) = (v621, v618, v619, v620);
												continue 'l88;
											} else {
												(v624, v625, v626) = (v619, v620, v618);
												break 'b89;
											}
										}
									} else {
										(v624, v625, v626) = (splat64(0u64 as u64), 0u64, v520);
										break 'b89;
									}
								}
								'b98: {
									v628 = fla(cx.fp as u64 + 66048, 16);
									{ let i = words1(iota(0)); stjf_u64(sub64(add64(v624, v569), v535), |j| (((cx.fp as u64 + 66048)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v632 = fla(cx.fp as u64 + 66056, 16);
									{ let i = words1(iota(0)); stjf_u64(splat64(v625 as u64), |j| (((cx.fp as u64 + 66056)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v634 = fla(cx.fp as u64 + 66560, 16);
									cpyb((cx.fp as u64 + 66560), (cx.fp as u64 + 66048), &v11, 16);
									v636 = fla(cx.fp as u64 + 62208, 16);
									cpyb((cx.fp as u64 + 62208), (cx.fp as u64 + 66560), &v11, 16);
									cpyb((cx.fp as u64 + 61696), (cx.fp as u64 + 62208), &v11, 16);
									v639 = any(&v524);
									if v639 {
										v645 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 104);
										v646 = ld_u32(((cx.fp as u64 + 56332)) as *const u8, iota(0), 104);
										v649 = add64(v645, cat_w(add_r(v646, v529), R([vdupq_n_u32(0); 1])));
										v650 = (v521 as u64);
										v651 = ld_u64(((cx.fp as u64 + 61696)) as *const u8, iota(0), 16);
										sta_u64(v649, v524, add64(splat64(v650 as u64), v651));
										break 'b98;
									} else {
										break 'b98;
									}
								}
								v656 = fla(cx.fp as u64 + 61704, 16);
								v657 = ld_u64(((cx.fp as u64 + 61704)) as *const u8, iota(0), 16);
								v658 = (((cx.fp as u64 + 61704).wrapping_add(first(&v11) as u64 * 16)) as *const u64).read_unaligned();
								v661 = ((((v521 as u64)).wrapping_add(v658)) as u64);
								v662 = v516.wrapping_add(v94);
								if ((v662 < v513)) {
									(v516, v517, v518, v519, v520, v521) = (v662, v535, v556, v561, v626, v661);
									continue 'l52;
								} else {
									v541 = v661;
									break 'b53;
								}
							}
						}
					}
				} else {
					v541 = 0u64;
					break 'b53;
				}
			}
			if v267 {
				v667 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 104);
				v668 = (((cx.fp as u64 + 56320).wrapping_add(first(&v266) as u64 * 104)) as *const u64).read_unaligned();
				v669 = fla(cx.fp as u64 + 56332, 104);
				v670 = ld_u32(((cx.fp as u64 + 56332)) as *const u8, iota(0), 104);
				v671 = (((cx.fp as u64 + 56332).wrapping_add(first(&v266) as u64 * 104)) as *const u32).read_unaligned();
				v675 = v668.wrapping_add(((v671.wrapping_add(8u32.wrapping_mul(v513)) as u64)));
				v676 = (v541 as u64);
				(((v675 as u64)) as *mut u64).write_unaligned(v676);
				v678 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
				v679 = (((cx.fp as u64 + 54272).wrapping_add(first(&v266) as u64 * 64)) as *const u64).read_unaligned();
				(((v679.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v676);
				return;
			} else {
				return;
			}
		}
	}
}

