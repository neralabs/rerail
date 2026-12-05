//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `house_probe_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e2440a3caffc4e4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v9: R<1>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: u32;
	let mut v71: u32;
	let mut v75: u64;
	let mut v78: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v113: R<1>;
	let mut v110: u32;
	let mut v111: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: u32;
	let mut v126: R<1>;
	let mut v122: u32;
	let mut v124: R<1>;
	let mut v130: u64;
	let mut v132: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v149: u32;
	let mut v127: R<1>;
	let mut v154: u32;
	let mut v156: u32;
	let mut v158: u32;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v170: R<1>;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v171: u32;
	let mut v189: R<1>;
	let mut v192: u64;
	let mut v193: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v241: u32;
	let mut v243: R<1>;
	let mut v244: u32;
	let mut v245: R<1>;
	let mut v248: R<2>;
	let mut v290: R<1>;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v255: u32;
	let mut v263: u32;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v264: u32;
	let mut v265: R<2>;
	let mut v269: u64;
	let mut v270: R<1>;
	let mut v303: u32;
	let mut v280: u32;
	v9 = k;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (cx.fp as u64).wrapping_add(8704);
	v62 = (cx.fp as u64).wrapping_add(14336);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v64 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v64 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	core::ptr::copy((v62 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	v67 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, a5, a3, a29);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v71 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, a5, a3, v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v87 = a29.wrapping_sub(v71);
			v89 = ceq_r(a30, splat(0u32 as u32));
			v90 = and_r(v9, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v93 = a27.wrapping_add(0u64);
					v98 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v99 = (v87 >= v98);
					if v99 {
						v113 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v110 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v111 = (v110 != 0u32);
							if v111 {
								v126 = splat(if v111 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v122 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v124 = bsl_r(v90, splat(if ((v122 != 0u32)) { u32::MAX } else { 0 }), splat(if v111 { u32::MAX } else { 0 }));
								v126 = v124;
								break 'b13;
							}
						}
						v127 = bsl_r(v90, v126, splat(if v99 { u32::MAX } else { 0 }));
						v113 = v127;
						break 'b8;
					}
				}
				v114 = v113;
				v115 = bic_r(v90, v114);
				v117 = (words1(bsl_r(v115, splat(0u32 as u32), splat(1u32 as u32)))[first(&v90) & 7] as u32);
				(((v93 as u64)) as *mut u32).write_unaligned(v117);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v104 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v105 = (v104 != 0u32);
		if v105 {
			return ;
		} else {
			'b16: {
				v130 = (cx.fp as u64).wrapping_add(20992);
				core::ptr::copy((v78 as u64) as *const u8, (v130 as u64) as *mut u8, 144);
				v132 = (cx.fp as u64).wrapping_add(30464);
				core::ptr::copy((v61 as u64) as *const u8, (v132 as u64) as *mut u8, 176);
				v135 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v9, v132, v135);
				v137 = (((v78 as u64)) as *const u64).read_unaligned();
				v139 = v136.wrapping_add(((v137 as u64)));
				v141 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, v61, v141);
				v144 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, v61, v144);
				v147 = (((v139.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v149 = (((v139.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v147 < v149)) {
					v154 = v147;
					break 'b16;
				} else {
					v154 = v149;
					break 'b16;
				}
			}
			'b19: {
				v156 = (((v145.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v158 = (((v145.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v156 < v158)) {
					v163 = v156;
					break 'b19;
				} else {
					v163 = v158;
					break 'b19;
				}
			}
			(v165, v166, v167) = (v9, a30, splat(0u32 as u32));
			'l20: loop {
				'b25: {
					v168 = any(&v165);
					if v168 {
						v174 = clt_r(v166, splat(v154 as u32));
						v175 = and_r(v165, v174);
						v176 = any(&v175);
						if v176 {
							v179 = (cx.fp as u64).wrapping_add(21000);
							v180 = (((v179 as u64)) as *const u32).read_unaligned();
							v181 = i0b1352158c33221c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v175, v61, v142, v145, v163, v180, v166);
							v182 = v181;
							v183 = bic_r(v175, v182);
							v186 = bsl_r(v175, add_r(v167, bsl_r(v183, splat(0u32 as u32), splat(1u32 as u32))), v167);
							if v176 {
								v189 = add_r(v166, splat(a31 as u32));
								(v165, v166, v167) = (v175, v189, v186);
								continue 'l20;
							} else {
								v170 = v186;
								break 'b25;
							}
						} else {
							v170 = v167;
							break 'b25;
						}
					} else {
						v170 = v167;
						break 'b25;
					}
				}
				'b30: {
					v171 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, v170, a30, a31, a27);
					if v91 {
						v192 = a28.wrapping_add(0u64);
						v193 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v90, v145, v171);
						(((v192 as u64)) as *mut u32).write_unaligned(v193);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v199 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v154)) {
					(v202, v203) = (0u32, splat(0u32 as u32));
					'l33: loop {
						'b36: {
							v204 = add_r(splat(v202 as u32), a30);
							v205 = clt_r(v204, splat(v154 as u32));
							v206 = v205;
							v207 = and_r(v9, v206);
							v208 = any(&v207);
							if v208 {
								v212 = (cx.fp as u64).wrapping_add(21000);
								v213 = (((v212 as u64)) as *const u32).read_unaligned();
								v214 = i0b1352158c33221c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v207, v61, v142, v145, v163, v213, v204);
								v215 = bsl_r(v207, v214, v205);
								v218 = v215;
								break 'b36;
							} else {
								v218 = v205;
								break 'b36;
							}
						}
						'b41: {
							v219 = v218;
							v220 = bic_r(v9, v219);
							v221 = bsl_r(v220, splat(0u32 as u32), splat(1u32 as u32));
							v222 = fla((cx.fp as u64).wrapping_add(28416), 8);
							v223 = fla((cx.fp as u64).wrapping_add(28672), 8);
							icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, v221, a30, a31, a27);
							v225 = fla((cx.fp as u64).wrapping_add(33280), 8);
							cpyb((cx.fp as u64).wrapping_add(28672), (cx.fp as u64).wrapping_add(33280), &v9, 8);
							cpyb((cx.fp as u64).wrapping_add(28416), (cx.fp as u64).wrapping_add(28672), &v9, 8);
							v228 = cne_r(v221, splat(0u32 as u32));
							v231 = and_r(v228, splat(if ((v199 != 4294967295u32)) { u32::MAX } else { 0 }));
							v232 = and_r(v9, v231);
							v233 = any(&v232);
							if v233 {
								'b43: {
									v235 = add_r(splat(v199 as u32), v203);
									v236 = ld_u32(((cx.fp as u64).wrapping_add(28416)) as *const u8, iota(0), 8);
									v237 = add_r(v235, v236);
									if v233 {
										v241 = 0u32;
										'l42: loop {
											v243 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v204));
											v244 = 8u32.wrapping_mul(v241);
											v245 = add_r(v243, splat(v244 as u32));
											v248 = ld_u64((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v232, v245), 1);
											i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v232, v145, v237, v241, v248);
											if v233 {
												v255 = v241.wrapping_add(1u32);
												if v233 {
													if ((v255 < 4u32)) {
														v241 = v255;
														continue 'l42;
													} else {
														break 'b43;
													}
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										}
									} else {
										break 'b43;
									}
								}
								'b54: {
									if v233 {
										v263 = 0u32;
										'l53: loop {
											v264 = 4u32.wrapping_add(v263);
											v265 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v232, v139, v204, v263);
											i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v232, v145, v237, v264, v265);
											if v233 {
												v280 = v263.wrapping_add(1u32);
												if v233 {
													if ((v280 < 3u32)) {
														v263 = v280;
														continue 'l53;
													} else {
														break 'b54;
													}
												} else {
													break 'b54;
												}
											} else {
												break 'b54;
											}
										}
									} else {
										break 'b54;
									}
								}
								v269 = (((v145.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v270 = mul_r(splat(4u32 as u32), v237);
								{ let i = words1(v270); stj_u32(v232, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v269 as u64)).wrapping_add((v145 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i934d7ae62d1de20a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v232, v145, v237, (1i64 as i32));
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b50: {
							if v208 {
								v290 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v204)), splat(32u32 as u32));
								v292 = add64(splat64(v142 as u64), cat_w(v290, R([vdupq_n_u32(0); 1])));
								v293 = bic_r(v207, v231);
								{ let i = words1(v290); stj_u32(v207, bsl_r(v293, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v142 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v298 = fla((cx.fp as u64).wrapping_add(28420), 8);
						v299 = ld_u32(((cx.fp as u64).wrapping_add(28420)) as *const u8, iota(0), 8);
						v300 = add_r(v203, v299);
						v301 = any(&v9);
						if v301 {
							v303 = v202.wrapping_add(a31);
							if v301 {
								if ((v303 < v154)) {
									(v202, v203) = (v303, v300);
									continue 'l33;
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
		}
	}
}

/// `ch_lower_fn`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e3509132651cab1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<1>, a7: R<2>, a8: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v13: R<1>;
	let mut v19: u32;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v180: R<2>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v200: R<2>;
	let mut v207: R<2>;
	let mut v214: R<2>;
	let mut v220: R<2>;
	let mut v223: R<1>;
	let mut v224: u32;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v244: R<1>;
	let mut v245: u32;
	let mut v246: R<1>;
	let mut v250: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v270: R<1>;
	let mut v417: R<1>;
	let mut v421: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v283: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v312: R<2>;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v375: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v382: R<1>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v410: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v412: u32;
	'b3: {
		v3 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v36 = add64(a0, splat64(180u64 as u64));
		v37 = lda_u32(v36, v3);
		v38 = i42b42911c2d0afc1(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v3, a0, v37, a6);
		v39 = fla((cx.fp as u64).wrapping_add(29952), 80);
		v40 = (l64(a0)[first(&v3) & 7] as u64);
		v42 = eq64(a0, splat64(v40 as u64));
		v43 = bic_r(v3, v42);
		v44 = any(&v43);
		if v44 {
			i29fa7922f7265c76(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v3, a0, v38);
			v47 = fla((cx.fp as u64).wrapping_add(41984), 80);
			cpyb((cx.fp as u64).wrapping_add(29952), (cx.fp as u64).wrapping_add(41984), &v3, 80);
			break 'b3;
		} else {
			ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v3, v40, v38);
			v51 = fla((cx.fp as u64).wrapping_add(41984), 80);
			cpyb((cx.fp as u64).wrapping_add(29952), (cx.fp as u64).wrapping_add(41984), &v3, 80);
			break 'b3;
		}
	}
	'b6: {
		v54 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v3, v39, a6, splat(2u32 as u32));
		v55 = lda_u32(v36, v3);
		v56 = i42b42911c2d0afc1(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v3, a0, v55, a6);
		if v44 {
			i29fa7922f7265c76(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v3, a0, v56);
			v59 = fla((cx.fp as u64).wrapping_add(41984), 80);
			cpyb((cx.fp as u64).wrapping_add(29952), (cx.fp as u64).wrapping_add(41984), &v3, 80);
			break 'b6;
		} else {
			ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v3, v40, v56);
			v63 = fla((cx.fp as u64).wrapping_add(41984), 80);
			cpyb((cx.fp as u64).wrapping_add(29952), (cx.fp as u64).wrapping_add(41984), &v3, 80);
			break 'b6;
		}
	}
	'b9: {
		v66 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v3, v39, a6, splat(3u32 as u32));
		v67 = lda_u32(v36, v3);
		v68 = i42b42911c2d0afc1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v67, a6);
		v69 = fla((cx.fp as u64).wrapping_add(22272), 80);
		if v44 {
			i29fa7922f7265c76(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v68);
			v72 = fla((cx.fp as u64).wrapping_add(34304), 80);
			cpyb((cx.fp as u64).wrapping_add(22272), (cx.fp as u64).wrapping_add(34304), &v3, 80);
			break 'b9;
		} else {
			ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v40, v68);
			v76 = fla((cx.fp as u64).wrapping_add(34304), 80);
			cpyb((cx.fp as u64).wrapping_add(22272), (cx.fp as u64).wrapping_add(34304), &v3, 80);
			break 'b9;
		}
	}
	'b12: {
		v79 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v69, a6, splat(5u32 as u32));
		v80 = i3539b3104d583434(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a4, a5, v54, v66);
		v81 = fla((cx.fp as u64).wrapping_add(10496), 4);
		{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(10496)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v83 = fla((cx.fp as u64).wrapping_add(9984), 4);
		v84 = fla((cx.fp as u64).wrapping_add(10240), 4);
		v85 = ic93fa4456464b16c(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2, a3, a4, a5, a6, v80, v83, v84);
		v86 = v85;
		v87 = and_r(v3, v86);
		v88 = bic_r(v3, v86);
		v89 = any(&v87);
		if v89 {
			v91 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(9984)) as *const u32).add(8 * r))));
			v92 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10240)) as *const u32).add(8 * r))));
			v93 = ib90bb4220e1df9df(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v87, a1, v79, v80, v91, v92, v81);
			v96 = v93;
			break 'b12;
		} else {
			v96 = splat(v19 as u32);
			break 'b12;
		}
	}
	'b15: {
		v97 = bsl_r(v88, splat(4294967295u32 as u32), v96);
		v99 = ceq_r(v97, splat(4294967295u32 as u32));
		v100 = and_r(v3, v99);
		v101 = any(&v100);
		if v101 {
			v104 = ceq_r(v80, splat(0u32 as u32));
			v105 = bic_r(v100, v104);
			v108 = ie45c48c6c2899f43(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v100, a1, v79, bsl_r(v105, sub_r(v80, splat(1u32 as u32)), splat(0u32 as u32)));
			v110 = ceq_r(v108, splat(4294967295u32 as u32));
			v111 = bic_r(v100, v110);
			v112 = bsl_r(v111, splat(11u32 as u32), splat(10u32 as u32));
			(v115, v116) = (v100, v112);
			break 'b15;
		} else {
			(v115, v116) = (v13, splat(v19 as u32));
			break 'b15;
		}
	}
	'b20: {
		v117 = bic_r(v3, v115);
		v118 = any(&v117);
		if v118 {
			'b21: {
				v120 = sub_r(v80, splat(1u32 as u32));
				v121 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10496)) as *const u32).add(8 * r))));
				v122 = i14a7a20937bf9c8b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v117, a1, v121);
				v123 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10496)) as *const u32).add(8 * r))));
				v129 = lda_u32(add64(a1, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v123)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v117);
				v130 = and_r(v129, splat(255u32 as u32));
				v132 = cne_r(v97, splat(0u32 as u32));
				v133 = and_r(v117, v132);
				v134 = any(&v133);
				if v134 {
					v139 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10496)) as *const u32).add(8 * r))));
					v140 = add_r(splat(1u32 as u32), v97);
					v142 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v139));
					v147 = lda_u32(add64(a1, cat_w(add_r(v142, mul_r(splat(4u32 as u32), v140)), R([vdupq_n_u32(0); 1]))), v133);
					v150 = bsl_r(v133, and_r(R(core::array::from_fn(|r| vshlq_u32(v147.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v130);
					v153 = bsl_r(v133, and_r(R(core::array::from_fn(|r| vshlq_u32(v147.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32)), v120);
					v155 = bsl_r(v133, R(core::array::from_fn(|r| vshlq_u32(v147.0[r], vdupq_n_s32(-(((20u32 as u32) % 32) as i32))))), splat(528u32 as u32));
					v157 = and_r(R(core::array::from_fn(|r| vshlq_u32(v147.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(15u32 as u32));
					v160 = and_r(v122, clt_r(v157, splat(2u32 as u32)));
					v161 = bic_r(v133, v160);
					v164 = bsl_r(v133, bsl_r(v161, v157, sub_r(splat(1u32 as u32), v157)), v120);
					(v167, v168, v169, v170) = (v153, v150, v155, v164);
					break 'b21;
				} else {
					(v167, v168, v169, v170) = (v120, v130, splat(528u32 as u32), v120);
					break 'b21;
				}
			}
			sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 1]))), v117, splat(9u32 as u32));
			v180 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v180, v117, (lo::<1, 2>(v79)));
			v187 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
			v188 = add_r(v167, splat(1u32 as u32));
			sta_u32(v187, v117, v188);
			sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v117, v168);
			v200 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v200, v117, (lo::<1, 2>(v54)));
			v207 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v207, v117, (lo::<1, 2>(v66)));
			v214 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v214, v117, splat(4294967295u32 as u32));
			v220 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v220, v117, splat(0u32 as u32));
			(v223, v224, v225, v226, v227, v228) = (v117, 0u32, splat(4294967295u32 as u32), v116, v115, splat(0u32 as u32));
			'l22: loop {
				'b27: {
					v229 = any(&v223);
					if v229 {
						v239 = cle_r(splat(v224 as u32), v167);
						v240 = and_r(v223, v239);
						v241 = any(&v240);
						if v241 {
							'b34: {
								v244 = add_r(a3, splat(8u32 as u32));
								v245 = 4u32.wrapping_mul(v224);
								v246 = add_r(v244, splat(v245 as u32));
								v250 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v246)), R([vdupq_n_u32(0); 1])));
								sta_u32(v250, v240, splat(0u32 as u32));
								v253 = ceq_r(splat(v224 as u32), v167);
								v254 = bic_r(v240, v253);
								v257 = bsl_r(v254, and_r(R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32(-(((v245 as u32) % 32) as i32))))), splat(15u32 as u32)), splat(4294967295u32 as u32));
								v258 = fla((cx.fp as u64).wrapping_add(14336), 8);
								{ let i = words1(iota(0)); stj_u64(v240, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v261 = cne_r(v257, splat(15u32 as u32));
								v262 = and_r(v240, v261);
								v263 = any(&v262);
								if v263 {
									'b37: {
										v266 = bic_r(v262, v253);
										v267 = any(&v266);
										if v267 {
											'b40: {
												v278 = ceq_r(v257, splat(14u32 as u32));
												v279 = bic_r(v266, v278);
												v280 = any(&v279);
												if v280 {
													v292 = and_r(v122, clt_r(v257, splat(2u32 as u32)));
													v293 = bic_r(v279, v292);
													v296 = bsl_r(v279, bsl_r(v293, v257, sub_r(splat(1u32 as u32), v257)), v120);
													v299 = v296;
													break 'b40;
												} else {
													v299 = v120;
													break 'b40;
												}
											}
											v300 = bsl_r(v266, v299, v170);
											v283 = v300;
											break 'b37;
										} else {
											v283 = v170;
											break 'b37;
										}
									}
									'b46: {
										v284 = ic1e8da0e16c0a9e8(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v262, a0, a1, a4, a5, a6, v283);
										v286 = ceq_r(v284, splat(4294967295u32 as u32));
										v287 = bic_r(v262, v286);
										v288 = any(&v287);
										if v288 {
											v303 = i625179b0e7735b7f(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v287, a0, a4, cat_w(v284, R([vdupq_n_u32(0); 1])), v258);
											v304 = bsl_r(v287, v303, splat(0u32 as u32));
											v307 = v304;
											break 'b46;
										} else {
											v307 = splat(0u32 as u32);
											break 'b46;
										}
									}
									v308 = bsl_r(v262, v307, splat(7u32 as u32));
									v309 = and_r(v262, v286);
									{ let i = words1(iota(0)); stj_u64(v309, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v270 = v308;
									break 'b34;
								} else {
									v270 = splat(7u32 as u32);
									break 'b34;
								}
							}
							'b45: {
								v272 = ceq_r(v270, splat(1u32 as u32));
								v273 = and_r(v240, v272);
								v274 = bic_r(v240, v272);
								v275 = any(&v273);
								if v275 {
									v312 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									v313 = id62b6102dd2a4b0c(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v273, a1, a2, v246, v312);
									v315 = cne_r(v313, splat(4294967295u32 as u32));
									v316 = and_r(v273, v315);
									v317 = bic_r(v273, v315);
									v318 = bsl_r(v316, splat(2u32 as u32), v270);
									v324 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v313, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v316);
									v325 = bsl_r(v316, v324, splat(0u32 as u32));
									v326 = any(&v317);
									if v326 {
										'b51: {
											v351 = and_r(v317, v253);
											v352 = bic_r(v317, v253);
											v353 = any(&v351);
											if v353 {
												v356 = lda_u32(a7, v351);
												v357 = bsl_r(v351, v356, v225);
												v358 = lda_u32(a7, v351);
												sta_u32(a7, v351, add_r(v358, splat(1u32 as u32)));
												v363 = bsl_r(v351, orr_r(orr_r(v357, splat(64768u32 as u32)), splat(0u32 as u32)), v325);
												(v366, v367) = (v363, v357);
												break 'b51;
											} else {
												(v366, v367) = (v325, v225);
												break 'b51;
											}
										}
										v368 = bsl_r(v352, splat(11u32 as u32), v226);
										v369 = orr_r(v227, v352);
										(v329, v330, v331, v332, v333) = (v318, v368, v369, v366, v367);
										break 'b45;
									} else {
										(v329, v330, v331, v332, v333) = (v318, v226, v227, v325, v225);
										break 'b45;
									}
								} else {
									(v329, v330, v331, v332, v333) = (v270, v226, v227, splat(0u32 as u32), v225);
									break 'b45;
								}
							}
							'b52: {
								v335 = ceq_r(v329, splat(6u32 as u32));
								v336 = and_r(v274, v335);
								v337 = bic_r(v274, v335);
								v339 = cne_r(splat(v224 as u32), v167);
								v340 = and_r(v336, v339);
								v341 = bsl_r(v340, splat(11u32 as u32), v330);
								v342 = orr_r(v331, v340);
								v344 = ceq_r(v329, splat(0u32 as u32));
								v345 = and_r(v337, v344);
								v346 = bsl_r(v345, splat(8u32 as u32), v341);
								v347 = orr_r(v342, v345);
								v348 = bic_r(v240, v347);
								v349 = any(&v348);
								if v349 {
									v371 = ceq_r(v329, splat(2u32 as u32));
									v373 = orr_r(v371, ceq_r(v329, splat(4u32 as u32)));
									v375 = orr_r(v373, ceq_r(v329, splat(5u32 as u32)));
									v378 = orr_r(v375, ceq_r(v329, splat(7u32 as u32)));
									v379 = and_r(v348, v378);
									v382 = bsl_r(v379, orr_r(v228, splat(1u32.wrapping_shl(v224 as u32) as u32)), v228);
									sta_u32(v250, v348, v329);
									sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v246, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v348, v332);
									v394 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v246, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
									v395 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									sta_u32(v394, v348, (lo::<1, 2>(v395)));
									v402 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v246, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
									v403 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									sta_u32(v402, v348, (lo::<1, 2>(shr64(v403, (32u64 as u32) % 64))));
									v410 = v382;
									break 'b52;
								} else {
									v410 = v228;
									break 'b52;
								}
							}
							if v349 {
								v412 = v224.wrapping_add(1u32);
								(v223, v224, v225, v226, v227, v228) = (v348, v412, v333, v346, v347, v410);
								continue 'l22;
							} else {
								(v231, v232, v233, v234) = (v347, v333, v410, v346);
								break 'b27;
							}
						} else {
							(v231, v232, v233, v234) = (v227, v225, v228, v226);
							break 'b27;
						}
					} else {
						(v231, v232, v233, v234) = (v227, v225, v228, v226);
						break 'b27;
					}
				}
				v235 = bic_r(v117, v231);
				v236 = any(&v235);
				if v236 {
					sta_u32(v214, v235, v232);
					sta_u32(v220, v235, v233);
					v417 = add_r(a3, splat(8u32 as u32));
					sta_u32(a8, v235, add_r(v417, mul_r(splat(4u32 as u32), v188)));
					v421 = bsl_r(v235, splat(0u32 as u32), v234);
					v137 = v421;
					break 'b20;
				} else {
					v137 = v234;
					break 'b20;
				}
			}
		} else {
			v137 = v116;
			break 'b20;
		}
	}
	return v137;
}

/// `merge_sort_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e5b8f185e12dc5c(cx: Cx) {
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
	ia1ddad5480fb6dd8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `fx_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ec8fdd2d15a0caa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u64) {
	let mut v3: R<1>;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: u64;
	v3 = k;
	v22 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a1.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
	v27 = (cx.fp as u64).wrapping_add(3584);
	(((v27.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v27.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v27.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v27.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(a6);
	(((v27.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(a3);
	(((v27.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(a4);
	(((v27.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v22);
	(((v27.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v24);
	(((v27.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v26);
	(((v27.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(a5);
	return ;
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f0bea9c3d89449c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: u32) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v21: u64;
	let mut v14: u64;
	let mut v18: u64;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v47: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a4)) {
			(v12, v13) = (0u32, 0u64);
			'l3: loop {
				v14 = (v12 as u64);
				v18 = (v13 | v14.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32));
				v19 = any(&v1);
				if v19 {
					v47 = v12.wrapping_add(1u32);
					if v19 {
						if ((v47 < a4)) {
							(v12, v13) = (v47, v18);
							continue 'l3;
						} else {
							v21 = v18;
							break 'b4;
						}
					} else {
						v21 = v18;
						break 'b4;
					}
				} else {
					v21 = v18;
					break 'b4;
				}
			}
		} else {
			v21 = 0u64;
			break 'b4;
		}
	}
	v22 = fla((cx.fp as u64).wrapping_add(37632), 368);
	v23 = fla((cx.fp as u64).wrapping_add(49408), 368);
	i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1, a0, a1);
	v25 = fla((cx.fp as u64).wrapping_add(91136), 368);
	cpyb((cx.fp as u64).wrapping_add(49408), (cx.fp as u64).wrapping_add(91136), &v1, 368);
	cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49408), &v1, 368);
	v28 = fla((cx.fp as u64).wrapping_add(37936), 368);
	{ let i = words1(iota(0)); stj_u32(v1, splat(a4 as u32), |j| (((cx.fp as u64).wrapping_add(37936)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(37808), 368);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(37808)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(37928), 368);
	{ let i = words1(iota(0)); stj_u32(v1, a3, |j| (((cx.fp as u64).wrapping_add(37928)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(37912), 368);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(v21 as u64), |j| (((cx.fp as u64).wrapping_add(37912)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(37920), 368);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(v21 as u64), |j| (((cx.fp as u64).wrapping_add(37920)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(61440), 368);
	cpyb((cx.fp as u64).wrapping_add(61440), (cx.fp as u64).wrapping_add(37632), &v1, 368);
	v40 = fla((cx.fp as u64).wrapping_add(6912), 368);
	cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(61440), &v1, 368);
	v42 = fla((cx.fp as u64).wrapping_add(18944), 368);
	cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(6912), &v1, 368);
	return ;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f25e1f89fc74348(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<1>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: bool;
	let mut v35: bool;
	let mut v37: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v56: bool;
	let mut v54: bool;
	let mut v61: u32;
	let mut v59: u32;
	'b3: {
		v2 = k;
		v16 = ie2aaa09841fb0879(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
		v18 = (v16.wrapping_shr(32u64 as u32) as u32);
		v19 = (v16 as u32);
		v24 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v27 = 4u32.wrapping_add(3u32.wrapping_mul(v24)).wrapping_add(v19);
		v28 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, v27, 1u32);
		v29 = (v28 as u32);
		v30 = (v29 >= 240u32);
		if v30 {
			v32 = (v29 != 255u32);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v30;
			break 'b3;
		}
	}
	'b6: {
		if v35 {
			v37 = v29.wrapping_sub(239u32);
			v40 = v37;
			break 'b6;
		} else {
			v40 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v41 = a3.wrapping_sub(v40);
		v43 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, v27.wrapping_sub(v40), 1u32);
		v44 = (v43 as u32);
		if ((v44 == 255u32)) {
			v47 = i14284b02300658c8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 4u32, v41);
			v50 = v47;
			break 'b9;
		} else {
			v50 = v44;
			break 'b9;
		}
	}
	'b12: {
		v51 = (v50 == 0u32);
		if v51 {
			v56 = v51;
			break 'b12;
		} else {
			v54 = (v50 > v41);
			v56 = v54;
			break 'b12;
		}
	}
	'b15: {
		if v56 {
			v61 = 4294967295u32;
			break 'b15;
		} else {
			v59 = v41.wrapping_sub(v50);
			v61 = v59;
			break 'b15;
		}
	}
	return v61;
}

/// `i128_min`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f522c38f89e7f36(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v6: i64;
	let mut v8: i64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: bool;
	let mut v16: bool;
	let mut v14: bool;
	let mut v18: bool;
	let mut v23: u64;
	let mut v27: i64;
	let mut v28: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v6 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v9 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (((a0 as u64)) as *const u64).read_unaligned();
		v11 = (v6 < v8);
		if v11 {
			v16 = v11;
			break 'b3;
		} else {
			v14 = (v6 == v8);
			if v14 {
				v18 = (v9 < v10);
				v16 = v18;
				break 'b3;
			} else {
				v16 = v14;
				break 'b3;
			}
		}
	}
	'b8: {
		if v16 {
			v23 = v9;
			break 'b8;
		} else {
			v23 = v10;
			break 'b8;
		}
	}
	'b11: {
		if v16 {
			v27 = v6;
			break 'b11;
		} else {
			v27 = v8;
			break 'b11;
		}
	}
	v28 = (cx.fp as u64).wrapping_add(4096);
	(((v28.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v28.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v27);
	v33 = (cx.fp as u64).wrapping_add(1024);
	core::ptr::copy((v28 as u64) as *const u8, (v33 as u64) as *mut u8, 16);
	v35 = (cx.fp as u64).wrapping_add(1536);
	core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
	return ;
}

/// `wv_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f7e21ef9d62801b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v55: R<1>;
	let mut v58: u32;
	'b4: {
		v2 = k;
		v11 = (l64(a0)[first(&v2) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a0, splat64(488u64 as u64)), v2);
			v23 = lda_u32(add64(a0, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v2);
			v27 = lda_u32(add64(a0, cat_w(add_r(v23, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v28 = add_r(v23, splat(48u32 as u32));
			(v34, v35, v36) = (v2, 0u32, v28);
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = clt_r(splat(v35 as u32), a2);
					v42 = and_r(v39, clt_r(splat(v35 as u32), v27));
					v43 = and_r(v34, v42);
					v44 = any(&v43);
					if v44 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v43);
						v55 = bsl_r(v43, add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v50)))), v36);
						if v44 {
							v58 = v35.wrapping_add(1u32);
							(v34, v35, v36) = (v43, v58, v55);
							continue 'l3;
						} else {
							v32 = v55;
							break 'b4;
						}
					} else {
						v32 = v36;
						break 'b4;
					}
				} else {
					v32 = v36;
					break 'b4;
				}
			}
		} else {
			v30 = ib354853c6cff304f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `wv_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f823e0f0fa2fc0a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u64) {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v23: u64;
	let mut v25: u64;
	let mut v31: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v45: u64;
	let mut v51: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v64: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u64;
	let mut v84: u64;
	v1 = k;
	v16 = (cx.fp as u64).wrapping_add(6656);
	v17 = 8u32.wrapping_mul(a2);
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v25 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, ((v23 as u32)));
	v31 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v39 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, ((v37 as u32)));
	v45 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v51 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v59 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, ((v57 as u32)));
	v60 = (cx.fp as u64).wrapping_add(25344);
	(((v60 as u64)) as *mut u64).write_unaligned(v25.wrapping_add(((v31 as u64))));
	v64 = (cx.fp as u64).wrapping_add(25352);
	(((v64 as u64)) as *mut u64).write_unaligned(v39.wrapping_add(((v45 as u64))));
	v68 = (cx.fp as u64).wrapping_add(25360);
	(((v68 as u64)) as *mut u64).write_unaligned(v59);
	v70 = (cx.fp as u64).wrapping_add(25368);
	(((v70 as u64)) as *mut u64).write_unaligned(a3);
	v72 = (cx.fp as u64).wrapping_add(25376);
	(((v72 as u64)) as *mut u64).write_unaligned(0u64);
	v74 = (((v64 as u64)) as *const u64).read_unaligned();
	i20157f5e26775d20(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v1, v74, v51, v60.wrapping_add(40u64));
	v77 = (cx.fp as u64).wrapping_add(31232);
	core::ptr::copy((v60 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v79 = (cx.fp as u64).wrapping_add(12288);
	core::ptr::copy((v77 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	core::ptr::copy((v79 as u64) as *const u8, (v16 as u64) as *mut u8, 176);
	v82 = (cx.fp as u64).wrapping_add(6688);
	(((v82 as u64)) as *mut u64).write_unaligned(a4);
	v84 = (cx.fp as u64).wrapping_add(17920);
	core::ptr::copy((v16 as u64) as *const u8, (v84 as u64) as *mut u8, 176);
	return ;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ff4693c8e8e1ea6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v29: u64;
	let mut v35: u64;
	let mut v33: u64;
	let mut v36: R<2>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = cat_w(a1, R([vdupq_n_u32(0); 1]));
			v18 = id721aa50d200e07a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v15, cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
			if ((a3 >= 8u32)) {
				v23 = v18;
				break 'b5;
			} else {
				'b8: {
					v26 = 8u32.wrapping_mul(a3);
					if ((v26 >= 64u32)) {
						v29 = (!0u64);
						v35 = v29;
						break 'b8;
					} else {
						v33 = 1u64.wrapping_shl(((v26 as u64)) as u32).wrapping_sub(1u64);
						v35 = v33;
						break 'b8;
					}
				}
				v36 = and_r(v18, splat64(v35 as u64));
				v23 = v36;
				break 'b5;
			}
		} else {
			v21 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1, a2, a3);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `sk_clear_form`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i100ab5ef4cb30618(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<1>, a5: u32) {
	let mut v1: R<1>;
	let mut v23: u8;
	let mut v24: u32;
	let mut v27: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v44: u64;
	let mut v58: bool;
	let mut v51: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: u64;
	let mut v73: R<1>;
	'b3: {
		v1 = k;
		if ((a3.wrapping_sub(a2) >= 2u32)) {
			v23 = (((a1.wrapping_add(((a2.wrapping_add(1u32) as u64))) as u64)) as *const u8).read_unaligned();
			v24 = (v23 as u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = 4294967295u32;
			break 'b3;
		}
	}
	'b7: {
		if ((v27 == 1u32)) {
			(v34, v35) = (v1, a4);
			'l6: loop {
				v36 = any(&v34);
				if v36 {
					v39 = clt_r(v35, splat(4096u32 as u32));
					v40 = and_r(v34, v39);
					v41 = any(&v40);
					if v41 {
						v44 = a0.wrapping_add(2384u64);
						{ let i = words1(v35); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						if v41 {
							v51 = add_r(v35, splat(a5 as u32));
							(v34, v35) = (v40, v51);
							continue 'l6;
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
	}
	if ((v27 == 3u32)) {
		(v56, v57) = (v1, a4);
		'l14: loop {
			v58 = any(&v56);
			if v58 {
				v61 = clt_r(v57, splat(8192u32 as u32));
				v62 = and_r(v56, v61);
				v63 = any(&v62);
				if v63 {
					v66 = a0.wrapping_add(51536u64);
					{ let i = words1(v57); stj_u32(v62, splat(0u32 as u32), |j| ((0u64.wrapping_add((v66 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					if v63 {
						v73 = add_r(v57, splat(a5 as u32));
						(v56, v57) = (v62, v73);
						continue 'l14;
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

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i100b40674b17a810(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v26: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v30: u32;
	'b4: {
		v1 = k;
		v10 = ie2aaa09841fb0879(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
		v12 = (v10.wrapping_shr(32u64 as u32) as u32);
		v13 = (v10 as u32);
		v14 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, 0u32, 4u32);
		v15 = (v14 as u32);
		if ((1u32 <= v13)) {
			(v18, v19) = (1u32, splat(v15 as u32));
			'l3: loop {
				v22 = i936bf2d52c986620(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, v12, v18, 1u32, 2u32, a3.wrapping_sub(v13).wrapping_add(v18));
				v23 = add_r(v19, v22);
				v24 = any(&v1);
				if v24 {
					v30 = v18.wrapping_add(1u32);
					if v24 {
						if ((v30 <= v13)) {
							(v18, v19) = (v30, v23);
							continue 'l3;
						} else {
							v26 = v23;
							break 'b4;
						}
					} else {
						v26 = v23;
						break 'b4;
					}
				} else {
					v26 = v23;
					break 'b4;
				}
			}
		} else {
			v26 = splat(v15 as u32);
			break 'b4;
		}
	}
	return v26;
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i100d67d1fa0827ac(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v33: u64;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		(((a0.wrapping_add(((v14.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *mut i64).write_unaligned((l64(a3)[last(&v0)] as i64));
		return ;
	} else {
		v33 = a0.wrapping_add(((v14.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64)));
		(((v33 as u64)) as *mut i32).write_unaligned((words1((lo::<1, 2>(a3)))[last(&v0)] as i32));
		return ;
	}
}

/// `layer_kills`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1016ad30f1d8c140(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v40: R<1>;
	let mut v45: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: R<1>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v68: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v93: R<1>;
	'b4: {
		v3 = k;
		v16 = i02534042422cd217(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, a0, a1);
		v18 = ceq_r(v16, splat(4294967295u32 as u32));
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v23 = add64(a0, splat64(16u64 as u64));
			v24 = lda_u64(v23, v20);
			v26 = lda_u32(add64(v24, splat64(8u64 as u64)), v20);
			v27 = add64(a0, splat64(8u64 as u64));
			v28 = lda_u64(v27, v20);
			v29 = i55f78b1e73e4946f(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v20, v28, 0u32, v16, splat(5u32 as u32), 0u64);
			v32 = add_r(v26, (lo::<1, 2>(v29)));
			v33 = lda_u64(v27, v20);
			v34 = i55f78b1e73e4946f(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v20, v33, 0u32, v16, splat(3u32 as u32), 0u64);
			v37 = add_r(v32, (lo::<1, 2>(v34)));
			(v42, v43, v44) = (v20, v32, v37);
			'l3: loop {
				'b9: {
					v45 = any(&v42);
					if v45 {
						v53 = clt_r(v43, v44);
						v54 = and_r(v42, v53);
						v55 = any(&v54);
						if v55 {
							'b14: {
								v59 = R(core::array::from_fn(|r| vshlq_u32(add_r(v43, v44).0[r], vdupq_n_s32(-1))));
								v61 = lda_u64(add64(a0, splat64(72u64 as u64)), v54);
								v63 = ne64(v61, splat64(0u64 as u64));
								v64 = and_r(v54, v63);
								v65 = any(&v64);
								if v65 {
									{ let a = l64(v61); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v64); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v71 = lda_u64(v23, v54);
							v72 = i55f78b1e73e4946f(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v54, v71, 0u32, v59, splat(1u32 as u32), 0u64);
							v76 = clt_r((lo::<1, 2>(v72)), a2);
							v77 = and_r(v54, v76);
							v78 = bic_r(v54, v76);
							v80 = bsl_r(v77, add_r(v59, splat(1u32 as u32)), v43);
							v81 = bsl_r(v78, v59, v44);
							v82 = bic_r(v54, v19);
							(v42, v43, v44) = (v82, v80, v81);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b15: {
					v47 = clt_r(v43, v37);
					v48 = v47;
					v49 = and_r(v20, v48);
					v50 = any(&v49);
					if v50 {
						v84 = lda_u64(v23, v49);
						v85 = i55f78b1e73e4946f(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v49, v84, 0u32, v43, splat(1u32 as u32), 0u64);
						v89 = bsl_r(v49, ceq_r((lo::<1, 2>(v85)), a2), v47);
						v92 = v89;
						break 'b15;
					} else {
						v92 = v47;
						break 'b15;
					}
				}
				v93 = bsl_r(v20, v92, splat(if false { u32::MAX } else { 0 }));
				v40 = v93;
				break 'b4;
			}
		} else {
			v40 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v40;
}

/// `wv_proposer`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1049df529d5f3265(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v20: R<1>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: u64;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: u64;
	let mut v78: R<1>;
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
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v97: R<2>;
	let mut v101: R<2>;
	let mut v106: R<1>;
	let mut v107: u32;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v115: bool;
	let mut v112: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v128: R<2>;
	let mut v132: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v173: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v176: u32;
	'b3: {
		v0 = k;
		v20 = i5d57c14d49f523a7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, a0, a1);
		sta_u32(a2, v0, v20);
		sta_u32(a3, v0, splat(0u32 as u32));
		v23 = add64(a0, splat64(176u64 as u64));
		v24 = lda_u64(v23, v0);
		v28 = lda_u32(add64(v24, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
		v30 = R(core::array::from_fn(|r| vshlq_u32(and_r(v28, splat(33423360u32 as u32)).0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32)))));
		v31 = lda_u64(v23, v0);
		v34 = lda_u32(add64(v31, cat_w(a1, R([vdupq_n_u32(0); 1]))), v0);
		v35 = cne_r(v34, splat(2u32 as u32));
		v37 = orr_r(v35, ceq_r(v30, splat(0u32 as u32)));
		v38 = v37;
		v39 = bic_r(v0, v38);
		v40 = any(&v39);
		if v40 {
			v42 = i62a91c40029c3bff(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v39, a0, a1);
			v43 = bsl_r(v39, v42, v37);
			v46 = v43;
			break 'b3;
		} else {
			v46 = v37;
			break 'b3;
		}
	}
	'b8: {
		v47 = v46;
		v48 = and_r(v0, v47);
		v49 = bic_r(v0, v48);
		v50 = any(&v49);
		if v50 {
			'b9: {
				v52 = fla((cx.fp as u64).wrapping_add(10752), 288);
				v53 = lda_u64(v23, v49);
				v55 = lda_u64(add64(a0, splat64(184u64 as u64)), v49);
				v57 = lda_u64(add64(a0, splat64(192u64 as u64)), v49);
				v59 = lda_u32(add64(a0, splat64(200u64 as u64)), v49);
				v60 = add64(a0, splat64(208u64 as u64));
				v61 = lda_u64(v23, v49);
				v65 = lda_u32(add64(v61, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v49);
				v66 = fla((cx.fp as u64).wrapping_add(19968), 288);
				v67 = (l64(a0)[first(&v49) & 7] as u64);
				v69 = eq64(a0, splat64(v67 as u64));
				v70 = bic_r(v49, v69);
				v71 = (l64(v53)[first(&v49) & 7] as u64);
				v73 = eq64(v53, splat64(v71 as u64));
				v74 = bic_r(v49, v73);
				v75 = orr_r(v70, v74);
				v76 = (l64(v55)[first(&v49) & 7] as u64);
				v78 = eq64(v55, splat64(v76 as u64));
				v79 = bic_r(v49, v78);
				v80 = orr_r(v75, v79);
				v81 = (l64(v57)[first(&v49) & 7] as u64);
				v83 = eq64(v57, splat64(v81 as u64));
				v84 = bic_r(v49, v83);
				v85 = orr_r(v80, v84);
				v86 = (l64(v60)[first(&v49) & 7] as u64);
				v88 = eq64(v60, splat64(v86 as u64));
				v89 = bic_r(v49, v88);
				v90 = orr_r(v85, v89);
				v91 = any(&v90);
				if v91 {
					i94da69377466ab79(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v49, a0, v53, v55, v57, v59, v60, v65, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
					v97 = fla((cx.fp as u64).wrapping_add(49664), 288);
					cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(49664), &v49, 288);
					break 'b9;
				} else {
					i9de53bf5a374eb70(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v49, v67, v71, v76, v81, v59, v86, v65, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
					v101 = fla((cx.fp as u64).wrapping_add(49664), 288);
					cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(49664), &v49, 288);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(19968), &v49, 288);
			(v106, v107, v108, v109) = (v49, 0u32, a1, splat(4294967295u32 as u32));
			'l10: loop {
				'b15: {
					v110 = any(&v106);
					if v110 {
						'b16: {
							v115 = (v107 < 8u32);
							if v115 {
								v120 = bsl_r(v106, cne_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32(-(((v107 as u32) % 32) as i32))))), splat(0u32 as u32)), splat(if v115 { u32::MAX } else { 0 }));
								v123 = v120;
								break 'b16;
							} else {
								v123 = splat(if v115 { u32::MAX } else { 0 });
								break 'b16;
							}
						}
						v124 = v123;
						v125 = and_r(v106, v124);
						v126 = any(&v125);
						if v126 {
							'b21: {
								v128 = lda_u64(v23, v125);
								v132 = lda_u32(add64(v128, cat_w(add_r(v108, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v125);
								v137 = bsl_r(v125, add_r(v108, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v132)))), v108);
								v140 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32(-(((v107 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v141 = v140;
								v142 = bic_r(v125, v141);
								v143 = any(&v142);
								if v143 {
									v146 = i62a91c40029c3bff(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v142, a0, v137);
									v147 = bsl_r(v142, v146, v140);
									v150 = v147;
									break 'b21;
								} else {
									v150 = v140;
									break 'b21;
								}
							}
							'b26: {
								v151 = v150;
								v152 = and_r(v125, v151);
								v153 = bic_r(v125, v152);
								v154 = bic_r(v153, v48);
								v155 = any(&v154);
								if v155 {
									v157 = lda_u32(a3, v154);
									sta_u32(a3, v154, add_r(v157, splat(1u32 as u32)));
									v160 = i5d57c14d49f523a7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v154, v52, v137);
									v161 = lda_u32(a2, v154);
									v163 = clt_r(v160, v161);
									v164 = and_r(v154, v163);
									v165 = any(&v164);
									if v165 {
										sta_u32(a2, v164, v160);
										v173 = bsl_r(v164, v137, v109);
										v168 = v173;
										break 'b26;
									} else {
										v168 = v109;
										break 'b26;
									}
								} else {
									v168 = v109;
									break 'b26;
								}
							}
							v169 = bic_r(v125, v48);
							v170 = any(&v169);
							if v170 {
								v176 = v107.wrapping_add(1u32);
								(v106, v107, v108, v109) = (v169, v176, v137, v168);
								continue 'l10;
							} else {
								v112 = v168;
								break 'b15;
							}
						} else {
							v112 = v109;
							break 'b15;
						}
					} else {
						v112 = v109;
						break 'b15;
					}
				}
				v113 = bsl_r(v49, v112, splat(4294967295u32 as u32));
				v94 = v113;
				break 'b8;
			}
		} else {
			v94 = splat(4294967295u32 as u32);
			break 'b8;
		}
	}
	return v94;
}

/// `wv_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1080fb2be380aa06(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v91: R<1>;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: i64;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v203: R<1>;
	let mut v212: R<1>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: i64;
	let mut v242: bool;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v255: R<2>;
	let mut v256: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v265: R<2>;
	let mut v270: R<1>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v288: R<2>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v300: R<1>;
	let mut v301: R<2>;
	let mut v306: R<2>;
	let mut v313: R<1>;
	let mut v315: R<2>;
	let mut v316: R<1>;
	let mut v302: R<1>;
	let mut v304: R<2>;
	'b5: {
		v2 = k;
		v32 = (l64(a0)[first(&v2) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v2, v34);
		v36 = (l64(a1)[first(&v2) & 7] as u64);
		v38 = eq64(a1, splat64(v36 as u64));
		v39 = bic_r(v2, v38);
		v40 = orr_r(v35, v39);
		v41 = any(&v40);
		if v41 {
			v44 = ceq_r(a5, splat(0u32 as u32));
			v45 = and_r(v2, v44);
			v46 = bic_r(v2, v45);
			v47 = any(&v46);
			if v47 {
				v54 = ceq_r(a3, splat(6u32 as u32));
				v55 = and_r(v46, v54);
				v56 = add64(a1, splat64(16u64 as u64));
				v57 = lda_u64(v56, v55);
				v58 = ceq_r(a5, splat(1u32 as u32));
				v59 = v58;
				v60 = bic_r(v55, v59);
				v64 = lda_u32(add64(v57, cat_w(bsl_r(v60, splat(324u32 as u32), splat(320u32 as u32)), R([vdupq_n_u32(0); 1]))), v55);
				v66 = bsl_w(v55, cat_w(v64, R([vdupq_n_u32(0); 1])), a2);
				v67 = orr_r(v45, v55);
				v68 = bic_r(v46, v67);
				v69 = any(&v68);
				if v69 {
					'b10: {
						v72 = cle_r(a3, splat(1u32 as u32));
						v73 = ceq_r(a5, splat(2u32 as u32));
						v75 = and_r(v72, v73);
						v76 = and_r(v68, v75);
						v77 = any(&v76);
						if v77 {
							v81 = lda_u64(add64(a1, splat64(24u64 as u64)), v76);
							v82 = add64(a1, splat64(8u64 as u64));
							v83 = lda_u64(v82, v76);
							v84 = add64(a1, splat64(40u64 as u64));
							v85 = lda_u64(v82, v76);
							v86 = i554e395daa357e00(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v76, v83, v84, v85, a4);
							v91 = lda_u32(add64(v81, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v86)), R([vdupq_n_u32(0); 1]))), v76);
							v97 = lda_u32(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v91, splat(65535u32 as u32)))), R([vdupq_n_u32(0); 1]))), v76);
							v99 = bsl_w(v76, cat_w(v97, R([vdupq_n_u32(0); 1])), v66);
							v100 = orr_r(v67, v76);
							(v103, v104) = (v100, v99);
							break 'b10;
						} else {
							(v103, v104) = (v67, v66);
							break 'b10;
						}
					}
					v105 = bic_r(v68, v103);
					v106 = any(&v105);
					if v106 {
						'b15: {
							v108 = ceq_r(a3, splat(0u32 as u32));
							v109 = ceq_r(a5, splat(3u32 as u32));
							v111 = and_r(v108, v109);
							v112 = and_r(v105, v111);
							v113 = any(&v112);
							if v113 {
								v116 = add64(a1, splat64(8u64 as u64));
								v117 = lda_u64(v116, v112);
								v118 = add64(a1, splat64(40u64 as u64));
								v119 = lda_u64(v116, v112);
								v120 = ifdf0b07222d4e31a(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v112, v117, v118, v119, a4);
								v122 = bsl_w(v112, cat_w(v120, R([vdupq_n_u32(0); 1])), v104);
								v123 = orr_r(v103, v112);
								(v126, v127) = (v123, v122);
								break 'b15;
							} else {
								(v126, v127) = (v103, v104);
								break 'b15;
							}
						}
						v128 = bic_r(v105, v126);
						v129 = any(&v128);
						if v129 {
							'b20: {
								v133 = and_r(v108, ceq_r(a5, splat(4u32 as u32)));
								v134 = and_r(v128, v133);
								v135 = any(&v134);
								if v135 {
									v138 = add64(a1, splat64(8u64 as u64));
									v139 = lda_u64(v138, v134);
									v140 = add64(a1, splat64(40u64 as u64));
									v141 = lda_u64(v138, v134);
									v142 = i376c2797be5913fb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v134, v139, v140, v141, a4);
									v144 = bsl_w(v134, cat_w(v142, R([vdupq_n_u32(0); 1])), v127);
									v145 = orr_r(v126, v134);
									(v148, v149) = (v145, v144);
									break 'b20;
								} else {
									(v148, v149) = (v126, v127);
									break 'b20;
								}
							}
							v150 = bic_r(v128, v148);
							v151 = any(&v150);
							if v151 {
								'b25: {
									v153 = ceq_r(a3, splat(2u32 as u32));
									v154 = ceq_r(a3, splat(3u32 as u32));
									v157 = and_r(orr_r(v153, v154), v58);
									v158 = and_r(v150, v157);
									v159 = any(&v158);
									if v159 {
										v162 = add64(a1, splat64(8u64 as u64));
										v163 = lda_u64(v162, v158);
										v164 = add64(a1, splat64(40u64 as u64));
										v165 = lda_u64(v162, v158);
										v166 = iada155d3822f1a93(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v158, v163, v164, v165, a4);
										v168 = ceq_r(v166, splat(4294967295u32 as u32));
										v169 = bic_r(v158, v168);
										v170 = bsl_r(v169, v166, splat(4294967295u32 as u32));
										v172 = ceq_r(v170, splat(4294967295u32 as u32));
										v173 = bic_r(v158, v172);
										v174 = ((-1i64 as i32) as i64);
										v177 = bsl_w(v158, bsl_w(v173, cat_w(v170, R([vdupq_n_u32(0); 1])), splat64(v174 as u64)), v149);
										v178 = orr_r(v148, v158);
										(v181, v182) = (v178, v177);
										break 'b25;
									} else {
										(v181, v182) = (v148, v149);
										break 'b25;
									}
								}
								v183 = bic_r(v150, v181);
								v184 = any(&v183);
								if v184 {
									'b30: {
										v187 = and_r(v153, v73);
										v188 = and_r(v183, v187);
										v189 = any(&v188);
										if v189 {
											v193 = lda_u64(add64(a1, splat64(24u64 as u64)), v188);
											v194 = add64(a1, splat64(8u64 as u64));
											v195 = lda_u64(v194, v188);
											v196 = add64(a1, splat64(40u64 as u64));
											v197 = lda_u64(v194, v188);
											v198 = i554e395daa357e00(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v188, v195, v196, v197, a4);
											v203 = lda_u32(add64(v193, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v198)), R([vdupq_n_u32(0); 1]))), v188);
											v212 = lda_u32(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v203, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))))), R([vdupq_n_u32(0); 1]))), v188);
											v214 = bsl_w(v188, cat_w(v212, R([vdupq_n_u32(0); 1])), v182);
											v215 = orr_r(v181, v188);
											(v218, v219) = (v215, v214);
											break 'b30;
										} else {
											(v218, v219) = (v181, v182);
											break 'b30;
										}
									}
									v220 = bic_r(v183, v218);
									v221 = any(&v220);
									if v221 {
										'b37: {
											v224 = and_r(v154, v109);
											v225 = and_r(v220, v224);
											v226 = any(&v225);
											if v226 {
												'b38: {
													v229 = add64(a1, splat64(8u64 as u64));
													v230 = lda_u64(v229, v225);
													v231 = add64(a1, splat64(40u64 as u64));
													v232 = lda_u64(v229, v225);
													v233 = iada155d3822f1a93(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v225, v230, v231, v232, a4);
													v235 = ceq_r(v233, splat(4294967295u32 as u32));
													v236 = bic_r(v225, v235);
													v237 = bsl_r(v236, v233, splat(4294967295u32 as u32));
													v239 = ceq_r(v237, splat(4294967295u32 as u32));
													v240 = bic_r(v225, v239);
													v241 = ((-1i64 as i32) as i64);
													v242 = any(&v240);
													if v242 {
														v250 = i4b034d7dde47fd12(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v240, a1, v237, a4);
														v251 = bsl_w(v240, v250, splat64(v241 as u64));
														v254 = v251;
														break 'b38;
													} else {
														v254 = splat64(v241 as u64);
														break 'b38;
													}
												}
												v255 = bsl_w(v225, v254, v219);
												v256 = orr_r(v218, v225);
												(v245, v246) = (v256, v255);
												break 'b37;
											} else {
												(v245, v246) = (v218, v219);
												break 'b37;
											}
										}
										v247 = bic_r(v220, v245);
										v248 = any(&v247);
										if v248 {
											'b43: {
												v260 = and_r(ceq_r(a3, splat(4u32 as u32)), v73);
												v261 = and_r(v247, v260);
												v262 = any(&v261);
												if v262 {
													v265 = lda_u64(v56, v261);
													v270 = lda_u32(add64(v265, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v261);
													v272 = bsl_w(v261, cat_w(v270, R([vdupq_n_u32(0); 1])), v246);
													v273 = orr_r(v245, v261);
													(v276, v277) = (v273, v272);
													break 'b43;
												} else {
													(v276, v277) = (v245, v246);
													break 'b43;
												}
											}
											v278 = bic_r(v247, v276);
											v279 = any(&v278);
											if v279 {
												'b50: {
													v283 = and_r(ceq_r(a3, splat(5u32 as u32)), v73);
													v284 = and_r(v278, v283);
													v285 = any(&v284);
													if v285 {
														v288 = fla((cx.fp as u64).wrapping_add(1536), 8);
														{ let i = words1(iota(0)); stj_u64(v284, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v290 = i7adebde0e22ec7a2(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v284, a1, a4, v288);
														v291 = v290;
														v292 = and_r(v284, v291);
														v293 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
														v294 = bsl_w(v292, v293, v277);
														v295 = orr_r(v276, v292);
														v296 = bic_r(v284, v295);
														v297 = any(&v296);
														if v297 {
															v306 = lda_u64(v56, v296);
															v313 = lda_u32(add64(v306, add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v296);
															v315 = bsl_w(v296, cat_w(v313, R([vdupq_n_u32(0); 1])), v294);
															v316 = orr_r(v295, v296);
															(v300, v301) = (v316, v315);
															break 'b50;
														} else {
															(v300, v301) = (v295, v294);
															break 'b50;
														}
													} else {
														(v300, v301) = (v276, v277);
														break 'b50;
													}
												}
												v302 = bic_r(v278, v300);
												v304 = bsl_w(v302, cat_w(a4, R([vdupq_n_u32(0); 1])), v301);
												v51 = v304;
												break 'b5;
											} else {
												v51 = v277;
												break 'b5;
											}
										} else {
											v51 = v246;
											break 'b5;
										}
									} else {
										v51 = v219;
										break 'b5;
									}
								} else {
									v51 = v182;
									break 'b5;
								}
							} else {
								v51 = v149;
								break 'b5;
							}
						} else {
							v51 = v127;
							break 'b5;
						}
					} else {
						v51 = v104;
						break 'b5;
					}
				} else {
					v51 = v66;
					break 'b5;
				}
			} else {
				v51 = a2;
				break 'b5;
			}
		} else {
			v49 = i64379142ac9be0d5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v32, v36, a2, a3, a4, a5);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `plan_order_order`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10bacd1884ef123c(cx: Cx) {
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
	i4a16a157a85196bc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10ff76880ee9c67c(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v15: R<1>;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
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
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v128: R<2>;
	let mut v130: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v185: R<1>;
	'b3: {
		v15 = k;
		v46 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v47 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v15, a0, splat(v46 as u32));
		v48 = (((a2 as u64)) as *const u64).read_unaligned();
		v50 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v15, a0, splat(((v48 as u32)) as u32));
		v52 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v53 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v15, a0, splat(v52 as u32));
		v55 = lda_u64(add64(v50, splat64(328u64 as u64)), v15);
		v56 = lo::<1, 2>(v55);
		v59 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), add_r(v56, splat(1u32 as u32))));
		v63 = add64(v47, cat_w(add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v56)), R([vdupq_n_u32(0); 1])));
		v64 = lda_u32(v63, v15);
		v66 = add_r(v59, mul_r(splat(36u32 as u32), v64));
		v67 = mul_r(splat(2u32 as u32), a3);
		v73 = lda_u32(add64(v47, cat_w(add_r(v66, mul_r(splat(4u32 as u32), add_r(v67, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v15);
		sta_u32(a5, v15, v73);
		v75 = lda_u32(a5, v15);
		v76 = fla((cx.fp as u64).wrapping_add(7936), 176);
		v77 = (l64(a0)[first(&v15) & 7] as u64);
		v79 = eq64(a0, splat64(v77 as u64));
		v80 = bic_r(v15, v79);
		v81 = (l64(v50)[first(&v15) & 7] as u64);
		v83 = eq64(v50, splat64(v81 as u64));
		v84 = bic_r(v15, v83);
		v85 = orr_r(v80, v84);
		v86 = (l64(v53)[first(&v15) & 7] as u64);
		v88 = eq64(v53, splat64(v86 as u64));
		v89 = bic_r(v15, v88);
		v90 = orr_r(v85, v89);
		v91 = any(&v90);
		if v91 {
			ibfdcb60961169017(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v15, a0, v50, v53, v75);
			v94 = fla((cx.fp as u64).wrapping_add(26624), 176);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(26624), &v15, 176);
			break 'b3;
		} else {
			i076b64f833f8f810(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v15, v77, v81, v86, v75);
			v98 = fla((cx.fp as u64).wrapping_add(26624), 176);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(26624), &v15, 176);
			break 'b3;
		}
	}
	cpy(l64(a4), at((cx.fp as u64).wrapping_add(7936), iota(0), 176), &v15, 176);
	v102 = add64(a4, splat64(176u64 as u64));
	v103 = lda_u32(a5, v15);
	v110 = lda_u64(add64(v50, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v103), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v15);
	sta_u64(v102, v15, v110);
	v113 = add64(a4, splat64(184u64 as u64));
	v115 = lda_u32(add64(v47, splat64(388u64 as u64)), v15);
	sta_u64(v113, v15, cat_w(v115, R([vdupq_n_u32(0); 1])));
	v118 = add64(a4, splat64(192u64 as u64));
	v120 = lda_u32(add64(v47, splat64(392u64 as u64)), v15);
	sta_u64(v118, v15, cat_w(v120, R([vdupq_n_u32(0); 1])));
	v123 = add64(a4, splat64(200u64 as u64));
	v125 = lda_u32(add64(v47, splat64(396u64 as u64)), v15);
	sta_u64(v123, v15, cat_w(v125, R([vdupq_n_u32(0); 1])));
	v128 = add64(a4, splat64(208u64 as u64));
	v130 = lda_u32(add64(v47, splat64(412u64 as u64)), v15);
	sta_u64(v128, v15, cat_w(v130, R([vdupq_n_u32(0); 1])));
	v133 = add64(a4, splat64(216u64 as u64));
	v135 = lda_u32(add64(v47, splat64(416u64 as u64)), v15);
	sta_u64(v133, v15, cat_w(v135, R([vdupq_n_u32(0); 1])));
	v138 = add64(a4, splat64(224u64 as u64));
	v140 = lda_u32(add64(v47, splat64(400u64 as u64)), v15);
	sta_u64(v138, v15, cat_w(v140, R([vdupq_n_u32(0); 1])));
	v143 = add64(a4, splat64(232u64 as u64));
	v145 = lda_u32(add64(v47, splat64(404u64 as u64)), v15);
	sta_u64(v143, v15, cat_w(v145, R([vdupq_n_u32(0); 1])));
	v148 = add64(a4, splat64(240u64 as u64));
	v150 = lda_u32(add64(v47, splat64(408u64 as u64)), v15);
	sta_u64(v148, v15, cat_w(v150, R([vdupq_n_u32(0); 1])));
	v153 = add64(a4, splat64(248u64 as u64));
	v155 = lda_u32(add64(v47, splat64(420u64 as u64)), v15);
	sta_u64(v153, v15, cat_w(v155, R([vdupq_n_u32(0); 1])));
	v158 = add64(a4, splat64(256u64 as u64));
	v160 = lda_u32(add64(v47, splat64(424u64 as u64)), v15);
	sta_u64(v158, v15, cat_w(v160, R([vdupq_n_u32(0); 1])));
	v163 = add64(a4, splat64(264u64 as u64));
	v165 = lda_u32(add64(v47, splat64(428u64 as u64)), v15);
	sta_u64(v163, v15, cat_w(v165, R([vdupq_n_u32(0); 1])));
	sta_u64(add64(a4, splat64(272u64 as u64)), v15, v47);
	sta_u32(add64(a4, splat64(280u64 as u64)), v15, v56);
	sta_u32(add64(a4, splat64(284u64 as u64)), v15, a3);
	v174 = add64(a4, splat64(288u64 as u64));
	v175 = lda_u32(a5, v15);
	sta_u32(v174, v15, v175);
	v177 = lda_u32(v63, v15);
	v179 = add_r(v59, mul_r(splat(36u32 as u32), v177));
	v185 = lda_u32(add64(v47, cat_w(add_r(v179, mul_r(splat(4u32 as u32), add_r(v67, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v15);
	return v185;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i110d52e140c9fedb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i30fdebf0a1ebfab1(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i8e06d13d59751453(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = splat(v18 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `cache_commit_commit_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1129e0cdad511f82(cx: Cx) {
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
	ieed6806a18625e2e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11369e09ba5622f4(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v24: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	'b3: {
		v1 = k;
		v12 = ceq_r(a3, splat(a2 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v19 = (((base_on(&v13, (a0.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(a4)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
		v20 = any(&v14);
		if v20 {
			v24 = 436u32.wrapping_add(4u32.wrapping_mul(a1.wrapping_add(1u32)));
			v28 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), a3), splat(a4 as u32))));
			v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v14, v28), 1);
			v32 = bsl_r(v14, v31, splat(v19 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(v19 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `wv_map_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i115a2a125e329cb8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v31: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v52: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v95: u32;
	'b4: {
		v1 = k;
		v17 = lda_u64(add64(a2, splat64(8u64 as u64)), v1);
		v19 = lda_u32(add64(v17, splat64(360u64 as u64)), v1);
		v21 = ceq_r(v19, splat(0u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = sub_r(v19, splat(1u32 as u32));
			v27 = icc68e63d67ff794d(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v23, a3, a4, a5);
			v28 = and_r(v27, v26);
			(v33, v34, v35, v36, v37) = (v23, 0u32, v28, splat(0u32 as u32), v22);
			'l3: loop {
				'b9: {
					v38 = any(&v33);
					if v38 {
						v46 = cle_r(splat(v34 as u32), v26);
						v47 = and_r(v33, v46);
						v48 = any(&v47);
						if v48 {
							'b14: {
								v52 = lda_u64(add64(a2, splat64(16u64 as u64)), v47);
								v57 = lda_u32(add64(v52, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v35)), R([vdupq_n_u32(0); 1]))), v47);
								v59 = ceq_r(v57, splat(0u32 as u32));
								v60 = and_r(v47, v59);
								v61 = bsl_r(v60, splat(0u32 as u32), v36);
								v62 = orr_r(v37, v60);
								v63 = bic_r(v47, v62);
								v64 = any(&v63);
								if v64 {
									'b15: {
										v69 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a3);
										v70 = v69;
										v71 = and_r(v63, v70);
										v72 = any(&v71);
										if v72 {
											v81 = icb0c9f09653b5f7f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v71, a0, a1, a2, a3, v57, a4, a5);
											v82 = bsl_r(v71, v81, v69);
											v85 = v82;
											break 'b15;
										} else {
											v85 = v69;
											break 'b15;
										}
									}
									v86 = v85;
									v87 = and_r(v63, v86);
									v88 = bsl_r(v87, v57, v61);
									v89 = orr_r(v62, v87);
									v90 = bic_r(v63, v89);
									v93 = bsl_r(v90, and_r(add_r(v35, splat(1u32 as u32)), v26), v35);
									(v75, v76, v77) = (v89, v93, v88);
									break 'b14;
								} else {
									(v75, v76, v77) = (v62, v35, v61);
									break 'b14;
								}
							}
							v78 = bic_r(v47, v75);
							v79 = any(&v78);
							if v79 {
								v95 = v34.wrapping_add(1u32);
								(v33, v34, v35, v36, v37) = (v78, v95, v76, v77, v75);
								continue 'l3;
							} else {
								(v40, v41) = (v75, v77);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v23, v40);
				v43 = bsl_r(v42, splat(0u32 as u32), v41);
				v31 = v43;
				break 'b4;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `wv_rfits`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11b9a32a0eaae5eb(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v28: R<1>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	v2 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v17 = false;
	(v20, v21, v22, v23) = (v2, 0u32, splat(if v17 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v31 = add64(a0, splat64(176u64 as u64));
				v32 = lda_u64(v31, v20);
				v36 = lda_u32(add64(v32, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v20);
				v38 = clt_r(splat(v21 as u32), v36);
				v39 = and_r(v20, v38);
				v40 = any(&v39);
				if v40 {
					'b9: {
						v46 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v21))) as u32));
						v47 = lda_u64(v31, v39);
						v48 = cat_w(v46, R([vdupq_n_u32(0); 1]));
						v50 = lda_u32(add64(v47, v48), v39);
						v52 = ceq_r(v50, splat(3u32 as u32));
						v53 = and_r(v39, v52);
						v54 = bic_r(v39, v52);
						v55 = any(&v53);
						if v55 {
							v58 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v53, a2, a3, splat(v21 as u32));
							v59 = lda_u64(v31, v53);
							v63 = lda_u32(add64(v59, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
							v66 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v53, a2, a3, and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v68 = ne64(v58, v66);
							v69 = and_r(v53, v68);
							v70 = bsl_r(v69, splat(if false { u32::MAX } else { 0 }), v22);
							v71 = orr_r(v23, v69);
							(v74, v75) = (v70, v71);
							break 'b9;
						} else {
							(v74, v75) = (v22, v23);
							break 'b9;
						}
					}
					'b14: {
						v76 = any(&v54);
						if v76 {
							'b15: {
								v78 = lda_u64(v31, v54);
								v80 = lda_u32(add64(v78, v48), v54);
								v81 = ceq_r(v80, splat(2u32 as u32));
								v83 = orr_r(v81, ceq_r(v80, splat(4u32 as u32)));
								v85 = orr_r(v83, ceq_r(v80, splat(5u32 as u32)));
								v86 = v85;
								v87 = and_r(v54, v86);
								v88 = any(&v87);
								if v88 {
									v96 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v87, a2, a3, splat(v21 as u32));
									v97 = id8d468ab0b8cf01b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v87, a0, v46);
									v99 = bsl_r(v87, ne64(v96, v97), v85);
									v102 = v99;
									break 'b15;
								} else {
									v102 = v85;
									break 'b15;
								}
							}
							v103 = v102;
							v104 = and_r(v54, v103);
							v105 = bsl_r(v104, splat(if false { u32::MAX } else { 0 }), v74);
							v106 = orr_r(v75, v104);
							(v91, v92) = (v106, v105);
							break 'b14;
						} else {
							(v91, v92) = (v75, v74);
							break 'b14;
						}
					}
					v93 = bic_r(v39, v91);
					v94 = any(&v93);
					if v94 {
						v108 = v21.wrapping_add(1u32);
						(v20, v21, v22, v23) = (v93, v108, v92, v91);
						continue 'l1;
					} else {
						(v26, v27) = (v91, v92);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v2, v26);
		return bsl_r(v28, splat(if true { u32::MAX } else { 0 }), v27);
	}
}

/// `same_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i127e240c4efbc3fd(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: R<1>, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: bool;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v36: R<1>;
	let mut v41: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		if ((0u32 < a5)) {
			(v15, v16, v17, v18) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v19 = i210345fb0079933c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v15, a0, a1, a2);
				v20 = fla((cx.fp as u64).wrapping_add(14080), 80);
				ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v15, a0, v19);
				v22 = fla((cx.fp as u64).wrapping_add(26112), 80);
				cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v15, 80);
				v24 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v15, v20, a2, splat(v16 as u32));
				v25 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v15, a3, a4, v16);
				v27 = ne64(v24, v25);
				v28 = and_r(v15, v27);
				v29 = bsl_r(v28, splat(if false { u32::MAX } else { 0 }), v17);
				v30 = orr_r(v18, v28);
				v31 = bic_r(v15, v30);
				v32 = any(&v31);
				if v32 {
					v41 = v16.wrapping_add(1u32);
					if v32 {
						if ((v41 < a5)) {
							(v15, v16, v17, v18) = (v31, v41, v29, v30);
							continue 'l3;
						} else {
							(v34, v35) = (v30, v29);
							break 'b4;
						}
					} else {
						(v34, v35) = (v30, v29);
						break 'b4;
					}
				} else {
					(v34, v35) = (v30, v29);
					break 'b4;
				}
			}
		} else {
			(v34, v35) = (v10, splat(if v12 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v36 = bic_r(v2, v34);
	return bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v35);
}

/// `k0_pass_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12baa6f682ea7666(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v151: u32;
	let mut v154: u32;
	let mut v158: R<1>;
	let mut v160: R<2>;
	let mut v162: u64;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v174: u32;
	let mut v184: u32;
	let mut v188: R<1>;
	v10 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(54272);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v10, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v10, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v10, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v10, v101);
		v103 = bic_r(v10, v102);
		v104 = any(&v103);
		if v104 {
			'b14: {
				v115 = fla((cx.fp as u64).wrapping_add(29696), 4);
				{ let i = words1(iota(0)); stj_u32(v103, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(29696)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v117 = fla((cx.fp as u64).wrapping_add(19968), 296);
				v118 = fla((cx.fp as u64).wrapping_add(29440), 4);
				v119 = i10ff76880ee9c67c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v103, splat64(v56 as u64), v70, v73, v84, v117, v118);
				v120 = fla((cx.fp as u64).wrapping_add(30208), 152);
				zrob((cx.fp as u64).wrapping_add(30208), &v103, 152);
				zro(at((cx.fp as u64).wrapping_add(30208), iota(0), 152), &v103, 36);
				{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30208)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v124 = fla((cx.fp as u64).wrapping_add(30244), 152);
				zro(at((cx.fp as u64).wrapping_add(30244), iota(0), 152), &v103, 36);
				{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30244)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v127 = fla((cx.fp as u64).wrapping_add(30280), 152);
				zro(at((cx.fp as u64).wrapping_add(30280), iota(0), 152), &v103, 72);
				{ let i = words1(iota(0)); stj_u64(v103, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(30280)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v130 = fla((cx.fp as u64).wrapping_add(30352), 152);
				{ let i = words1(iota(0)); stj_u8(v103, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(30352)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v132 = fla((cx.fp as u64).wrapping_add(30356), 152);
				{ let i = words1(iota(0)); stj_u32(v103, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(30356)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v134 = i57671f3a84e7a192(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v103, v117, v120, v119, v115);
				v136 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v103, v56, v136);
				v138 = (cx.fp as u64).wrapping_add(37376);
				core::ptr::copy((v56 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
				v140 = (((v73 as u64)) as *const u64).read_unaligned();
				v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v103, v138, ((v140 as u32)));
				v144 = (((v70.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v103, v56, v144);
				v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v148 = (v147 as u32);
				if v104 {
					v151 = 0u32;
					'l13: loop {
						v154 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
						v158 = add_r(splat(v154 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v84), splat(v151 as u32))));
						v160 = add64(splat64(v137 as u64), cat_w(v158, R([vdupq_n_u32(0); 1])));
						v162 = ((v151 as u64)).wrapping_mul(4u64);
						v164 = ld_u32(((cx.fp as u64).wrapping_add(30208).wrapping_add((v162 as u64))) as *const u8, iota(0), 152);
						{ let i = words1(v158); stj_u32(v103, v164, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v104 {
							v174 = v151.wrapping_add(1u32);
							if v104 {
								if ((v174 < 9u32)) {
									v151 = v174;
									continue 'l13;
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
				} else {
					break 'b14;
				}
			}
			v168 = cne_r(v134, splat(4294967295u32 as u32));
			v169 = and_r(v103, v168);
			v170 = any(&v169);
			if v170 {
				v184 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
				v188 = add_r(splat(v184 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v84), splat(0u32 as u32))));
				{ let i = words1(v188); stj_u32(v169, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `enc_sampled`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12eebd1f670b9aec(cx: Cx, k: R<1>, a0: u32) -> u32 {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v23: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a0)) {
			(v7, v8) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v9 = v7.wrapping_add(256u32);
					if ((v9 < a0)) {
						v18 = v9;
						break 'b7;
					} else {
						v18 = a0;
						break 'b7;
					}
				}
				v20 = v8.wrapping_add(v18.wrapping_sub(v7));
				v21 = any(&v0);
				if v21 {
					v23 = v7.wrapping_add(2048u32);
					if v21 {
						if ((v23 < a0)) {
							(v7, v8) = (v23, v20);
							continue 'l3;
						} else {
							v12 = v20;
							break 'b4;
						}
					} else {
						v12 = v20;
						break 'b4;
					}
				} else {
					v12 = v20;
					break 'b4;
				}
			}
		} else {
			v12 = 0u32;
			break 'b4;
		}
	}
	return v12;
}

/// `runs_net`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i130b638679a4fe1d(cx: Cx, k: R<1>, a0: u64, a1: u32) -> i32 {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v12: u32;
	let mut v13: i32;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(((v6.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = i00af975da1904932(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v1, a0, v12);
	return v13;
}

