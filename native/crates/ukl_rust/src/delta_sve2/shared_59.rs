//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `wv_cell`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib9bdaad4ff8f5cd5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: R<2>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: i64;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v192: u64;
	let mut v193: u64;
	let mut v194: u64;
	let mut v195: u64;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: i64;
	let mut v205: bool;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v217: R<4>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v228: u64;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v251: R<4>;
	let mut v282: u64;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v263: R<2>;
	let mut v264: R<4>;
	let mut v269: u64;
	let mut v271: R<2>;
	let mut v276: R<2>;
	let mut v278: R<4>;
	let mut v279: R<2>;
	let mut v265: R<2>;
	let mut v267: R<4>;
	'b5: {
		v2 = k;
		v31 = ceq_r(a5, splat(0u32 as u32));
		v32 = and_r(v2, v31);
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			v37 = ceq_r(a3, splat(6u32 as u32));
			v38 = and_r(v33, v37);
			v39 = a1.wrapping_add(16u64);
			v40 = (((base_on(&v38, (v39 as u64)) as u64)) as *const u64).read_unaligned();
			v41 = ceq_r(a5, splat(1u32 as u32));
			v42 = v41;
			v43 = bic_r(v38, v42);
			v44 = bsl_r(v43, splat(324u32 as u32), splat(320u32 as u32));
			v47 = ldg_u32_o(base_on(&v38, 0u64.wrapping_add((v40 as u64))), ix_on(v38, v44), 1);
			v49 = bsl_w(v38, cat_w(v47, R([vdupq_n_u32(0); 2])), a2);
			v50 = orr_r(v32, v38);
			v51 = bic_r(v33, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = cle_r(a3, splat(1u32 as u32));
					v58 = ceq_r(a5, splat(2u32 as u32));
					v60 = and_r(v57, v58);
					v61 = and_r(v51, v60);
					v62 = any(&v61);
					if v62 {
						v65 = i8930489acc839d0d(cx, fp.wrapping_add(3584), v61, a1, a4);
						v68 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v65, splat(65535u32 as u32))));
						v71 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v68), 1);
						v73 = bsl_w(v61, cat_w(v71, R([vdupq_n_u32(0); 2])), v49);
						v74 = orr_r(v50, v61);
						(v77, v78) = (v74, v73);
						break 'b8;
					} else {
						(v77, v78) = (v50, v49);
						break 'b8;
					}
				}
				v79 = bic_r(v51, v77);
				v80 = any(&v79);
				if v80 {
					'b13: {
						v82 = ceq_r(a3, splat(0u32 as u32));
						v83 = ceq_r(a5, splat(3u32 as u32));
						v85 = and_r(v82, v83);
						v86 = and_r(v79, v85);
						v87 = any(&v86);
						if v87 {
							v90 = a1.wrapping_add(8u64);
							v91 = (((v90 as u64)) as *const u64).read_unaligned();
							v92 = a1.wrapping_add(40u64);
							v93 = (((v90 as u64)) as *const u64).read_unaligned();
							v94 = i084f77aa03d1166c(cx, fp.wrapping_add(2560), v86, v91, v92, v93, a4);
							v96 = bsl_w(v86, cat_w(v94, R([vdupq_n_u32(0); 2])), v78);
							v97 = orr_r(v77, v86);
							(v100, v101) = (v97, v96);
							break 'b13;
						} else {
							(v100, v101) = (v77, v78);
							break 'b13;
						}
					}
					v102 = bic_r(v79, v100);
					v103 = any(&v102);
					if v103 {
						'b18: {
							v107 = and_r(v82, ceq_r(a5, splat(4u32 as u32)));
							v108 = and_r(v102, v107);
							v109 = any(&v108);
							if v109 {
								v112 = a1.wrapping_add(8u64);
								v113 = (((v112 as u64)) as *const u64).read_unaligned();
								v114 = a1.wrapping_add(40u64);
								v115 = (((v112 as u64)) as *const u64).read_unaligned();
								v116 = iab84af17ebbd5f2a(cx, fp.wrapping_add(2560), v108, v113, v114, v115, a4);
								v118 = bsl_w(v108, cat_w(v116, R([vdupq_n_u32(0); 2])), v101);
								v119 = orr_r(v100, v108);
								(v122, v123) = (v119, v118);
								break 'b18;
							} else {
								(v122, v123) = (v100, v101);
								break 'b18;
							}
						}
						v124 = bic_r(v102, v122);
						v125 = any(&v124);
						if v125 {
							'b23: {
								v127 = ceq_r(a3, splat(2u32 as u32));
								v128 = ceq_r(a3, splat(3u32 as u32));
								v131 = and_r(orr_r(v127, v128), v41);
								v132 = and_r(v124, v131);
								v133 = any(&v132);
								if v133 {
									v136 = a1.wrapping_add(8u64);
									v137 = (((v136 as u64)) as *const u64).read_unaligned();
									v138 = a1.wrapping_add(40u64);
									v139 = (((v136 as u64)) as *const u64).read_unaligned();
									v140 = ib9ff0c57722df70f(cx, fp.wrapping_add(4096), v132, v137, v138, v139, a4);
									v142 = ceq_r(v140, splat(4294967295u32 as u32));
									v143 = bic_r(v132, v142);
									v144 = bsl_r(v143, v140, splat(4294967295u32 as u32));
									v146 = ceq_r(v144, splat(4294967295u32 as u32));
									v147 = bic_r(v132, v146);
									v148 = ((-1i64 as i32) as i64);
									v151 = bsl_w(v132, bsl_w(v147, cat_w(v144, R([vdupq_n_u32(0); 2])), splat64(v148 as u64)), v123);
									v152 = orr_r(v122, v132);
									(v155, v156) = (v152, v151);
									break 'b23;
								} else {
									(v155, v156) = (v122, v123);
									break 'b23;
								}
							}
							v157 = bic_r(v124, v155);
							v158 = any(&v157);
							if v158 {
								'b28: {
									v161 = and_r(v127, v58);
									v162 = and_r(v157, v161);
									v163 = any(&v162);
									if v163 {
										v166 = i8930489acc839d0d(cx, fp.wrapping_add(3584), v162, a1, a4);
										v172 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v166, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))));
										v175 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v162, v172), 1);
										v177 = bsl_w(v162, cat_w(v175, R([vdupq_n_u32(0); 2])), v156);
										v178 = orr_r(v155, v162);
										(v181, v182) = (v178, v177);
										break 'b28;
									} else {
										(v181, v182) = (v155, v156);
										break 'b28;
									}
								}
								v183 = bic_r(v157, v181);
								v184 = any(&v183);
								if v184 {
									'b35: {
										v187 = and_r(v128, v83);
										v188 = and_r(v183, v187);
										v189 = any(&v188);
										if v189 {
											'b36: {
												v192 = a1.wrapping_add(8u64);
												v193 = (((v192 as u64)) as *const u64).read_unaligned();
												v194 = a1.wrapping_add(40u64);
												v195 = (((v192 as u64)) as *const u64).read_unaligned();
												v196 = ib9ff0c57722df70f(cx, fp.wrapping_add(4096), v188, v193, v194, v195, a4);
												v198 = ceq_r(v196, splat(4294967295u32 as u32));
												v199 = bic_r(v188, v198);
												v200 = bsl_r(v199, v196, splat(4294967295u32 as u32));
												v202 = ceq_r(v200, splat(4294967295u32 as u32));
												v203 = bic_r(v188, v202);
												v204 = ((-1i64 as i32) as i64);
												v205 = any(&v203);
												if v205 {
													v213 = i55dc6765e8ba3d28(cx, fp.wrapping_add(2560), v203, a1, v200, a4);
													v214 = bsl_w(v203, v213, splat64(v204 as u64));
													v217 = v214;
													break 'b36;
												} else {
													v217 = splat64(v204 as u64);
													break 'b36;
												}
											}
											v218 = bsl_w(v188, v217, v182);
											v219 = orr_r(v181, v188);
											(v208, v209) = (v219, v218);
											break 'b35;
										} else {
											(v208, v209) = (v181, v182);
											break 'b35;
										}
									}
									v210 = bic_r(v183, v208);
									v211 = any(&v210);
									if v211 {
										'b41: {
											v223 = and_r(ceq_r(a3, splat(4u32 as u32)), v58);
											v224 = and_r(v210, v223);
											v225 = any(&v224);
											if v225 {
												v228 = (((v39 as u64)) as *const u64).read_unaligned();
												v230 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
												v233 = ldg_u32_o((0u64.wrapping_add((v228 as u64))) as *const u8, ix_on(v224, v230), 1);
												v235 = bsl_w(v224, cat_w(v233, R([vdupq_n_u32(0); 2])), v209);
												v236 = orr_r(v208, v224);
												(v239, v240) = (v236, v235);
												break 'b41;
											} else {
												(v239, v240) = (v208, v209);
												break 'b41;
											}
										}
										v241 = bic_r(v210, v239);
										v242 = any(&v241);
										if v242 {
											'b48: {
												v246 = and_r(ceq_r(a3, splat(5u32 as u32)), v58);
												v247 = and_r(v241, v246);
												v248 = any(&v247);
												if v248 {
													v251 = fla((fp as u64).wrapping_add(1536), 4);
													v282 = (fp as u64).wrapping_add(1536);
													{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v247, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v247, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
													v253 = i0fb0abf92b82b85a(cx, fp.wrapping_add(2560), v247, splat64(a1 as u64), a4, v282);
													v254 = v253;
													v255 = and_r(v247, v254);
													v256 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
													v257 = bsl_w(v255, v256, v240);
													v258 = orr_r(v239, v255);
													v259 = bic_r(v247, v258);
													v260 = any(&v259);
													if v260 {
														v269 = (((v39 as u64)) as *const u64).read_unaligned();
														v271 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
														v276 = ldg_u32_o((0u64.wrapping_add(4u64).wrapping_add((v269 as u64))) as *const u8, ix_on(v259, v271), 1);
														v278 = bsl_w(v259, cat_w(v276, R([vdupq_n_u32(0); 2])), v257);
														v279 = orr_r(v258, v259);
														(v263, v264) = (v279, v278);
														break 'b48;
													} else {
														(v263, v264) = (v258, v257);
														break 'b48;
													}
												} else {
													(v263, v264) = (v239, v240);
													break 'b48;
												}
											}
											v265 = bic_r(v241, v263);
											v267 = bsl_w(v265, cat_w(a4, R([vdupq_n_u32(0); 2])), v264);
											v55 = v267;
											break 'b5;
										} else {
											v55 = v240;
											break 'b5;
										}
									} else {
										v55 = v209;
										break 'b5;
									}
								} else {
									v55 = v182;
									break 'b5;
								}
							} else {
								v55 = v156;
								break 'b5;
							}
						} else {
							v55 = v123;
							break 'b5;
						}
					} else {
						v55 = v101;
						break 'b5;
					}
				} else {
					v55 = v78;
					break 'b5;
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = a2;
			break 'b5;
		}
	}
	return v55;
}

/// `wave_head_clear_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib9e0d5e843e94ee0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v10: R<2>;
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
			v31 = ic615d51c72033cfa(cx, fp.wrapping_add(10240), v10, a0, v30);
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
			v54 = ic615d51c72033cfa(cx, fp.wrapping_add(10240), v10, a0, v53);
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
			v77 = ic615d51c72033cfa(cx, fp.wrapping_add(10240), v10, a0, v76);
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
			v100 = ic615d51c72033cfa(cx, fp.wrapping_add(10240), v10, a0, v99);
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
			v123 = ic615d51c72033cfa(cx, fp.wrapping_add(10240), v10, a0, v122);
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
			v146 = ic615d51c72033cfa(cx, fp.wrapping_add(10240), v10, a0, v145);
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
			v169 = ic615d51c72033cfa(cx, fp.wrapping_add(10240), v10, a0, v168);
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
			v192 = ic615d51c72033cfa(cx, fp.wrapping_add(10240), v10, a0, v191);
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

/// `runs_same`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib9f2d21b0b6afccf(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v10: bool;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v52: u32;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v10 = false;
		v11 = (l64(a0)[first(&v3) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32_o(add64(a0, splat64(344u64 as u64)), v3);
			(v24, v25, v26, v27) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v7);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(splat(v25 as u32), v18);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v41 = i76a67fe81132699f(cx, fp.wrapping_add(2048), v37, a0, a1, splat(v25 as u32));
							v42 = i76a67fe81132699f(cx, fp.wrapping_add(2048), v37, a0, a2, splat(v25 as u32));
							v44 = ne64(v41, v42);
							v45 = and_r(v37, v44);
							v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v26);
							v47 = orr_r(v27, v45);
							v48 = bic_r(v37, v47);
							v49 = any(&v48);
							if v49 {
								v52 = v25.wrapping_add(1u32);
								(v24, v25, v26, v27) = (v48, v52, v46, v47);
								continue 'l3;
							} else {
								(v30, v31) = (v47, v46);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v3, v30);
				v33 = bsl_r(v32, splat(if true { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v20 = i78594cf99bfd11ad(cx, fp.wrapping_add(0), v3, v11, a1, a2);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `clif_tape_parent`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib9ff0c57722df70f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v16: u32;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v21: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v29: R<2>;
	'b3: {
		v3 = k;
		v16 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v16 == 17u32)) {
			v19 = i455718843ee0047b(cx, fp.wrapping_add(1536), v3, a0, a1, a2, a3);
			v23 = v19;
			break 'b3;
		} else {
			v21 = i277f367b4ecd3524(cx, fp.wrapping_add(3584), v3, a0, a1, a2, a3);
			(v25, v26) = (v3, v21);
			'l4: loop {
				'b9: {
					v27 = any(&v25);
					if v27 {
						v34 = ne64(and_r(v26, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
						v35 = and_r(v25, v34);
						v36 = any(&v35);
						if v36 {
							v40 = i277f367b4ecd3524(cx, fp.wrapping_add(3584), v35, a0, a1, a2, (lo::<2, 4>(v26)));
							v41 = bsl_w(v35, v40, v26);
							(v25, v26) = (v35, v41);
							continue 'l4;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v29 = lo::<2, 4>(v26);
				v23 = v29;
				break 'b3;
			}
		}
	}
	return v23;
}

/// `phase_bloom_clear`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iba03de249f9fb955(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v27: R<2>;
	'b4: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a2.wrapping_add(220u64) as u64)) as *const u32).read_unaligned();
		v19 = v16.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
		if ((1u32 < v19)) {
			v22 = 1u32;
			'l3: loop {
				v23 = v22.wrapping_mul(2u32);
				v24 = any(&v1);
				if v24 {
					if ((v23 < v19)) {
						v22 = v23;
						continue 'l3;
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
			v26 = 1u32;
			break 'b4;
		}
	}
	v27 = i2630bd8ac5f29498(cx, fp.wrapping_add(23552), v1, a1, v14, v26, a3);
	stg_u64_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v27, 1, v1, splat64(0u64 as u64));
	return ;
}

/// `clif_f17_side`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iba2b1c8c39c051e5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v41: u32;
	let mut v35: u32;
	let mut v37: u64;
	let mut v46: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v69: u32;
	let mut v51: bool;
	let mut v65: u64;
	let mut v66: u32;
	'b4: {
		v1 = k;
		v16 = (((a1.wrapping_add((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = v16.wrapping_add(8u32.wrapping_mul(a3));
		v19 = i9c5f41e028bc8e44(cx, fp.wrapping_add(4096), v1, a0, v18, 0u32, 4u32);
		v20 = (v19 as u32);
		v21 = i9c5f41e028bc8e44(cx, fp.wrapping_add(4096), v1, a0, v18, 4u32, 4u32);
		v22 = (v21 as u32);
		v24 = 4u32.wrapping_mul(a4.checked_div(1024u32).unwrap_or(0));
		v25 = i9c5f41e028bc8e44(cx, fp.wrapping_add(4096), v1, a0, v20, v24, 4u32);
		v26 = (v25 as u32);
		v28 = i9c5f41e028bc8e44(cx, fp.wrapping_add(4096), v1, a0, v20, v24.wrapping_add(4u32), 4u32);
		v29 = (v28 as u32);
		if ((v26 < v29)) {
			(v32, v33) = (v26, v29);
			'l3: loop {
				'b9: {
					v35 = v32.wrapping_add(v33).wrapping_shr(1u32 as u32);
					v37 = i9c5f41e028bc8e44(cx, fp.wrapping_add(4096), v1, a0, v22, 8u32.wrapping_mul(v35), 4u32);
					if ((((v37 as u32)) < a4)) {
						v46 = v35.wrapping_add(1u32);
						(v49, v50) = (v46, v33);
						break 'b9;
					} else {
						(v49, v50) = (v32, v35);
						break 'b9;
					}
				}
				v51 = any(&v1);
				if v51 {
					if ((v49 < v50)) {
						(v32, v33) = (v49, v50);
						continue 'l3;
					} else {
						v41 = v49;
						break 'b4;
					}
				} else {
					v41 = v49;
					break 'b4;
				}
			}
		} else {
			v41 = v26;
			break 'b4;
		}
	}
	'b12: {
		if ((v41 < v29)) {
			v58 = 8u32.wrapping_mul(v41);
			v59 = i9c5f41e028bc8e44(cx, fp.wrapping_add(4096), v1, a0, v22, v58, 4u32);
			if ((((v59 as u32)) == a4)) {
				v65 = i9c5f41e028bc8e44(cx, fp.wrapping_add(4096), v1, a0, v22, v58.wrapping_add(4u32), 4u32);
				v66 = (v65 as u32);
				v69 = v66;
				break 'b12;
			} else {
				v69 = 0u32;
				break 'b12;
			}
		} else {
			v69 = 0u32;
			break 'b12;
		}
	}
	return v69;
}

/// `merge_encplan_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iba58a937fd3b3066(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v43: u32;
	let mut v45: u64;
	let mut v47: u32;
	let mut v53: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(14336);
		idaf36acec298b4e3(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false);
		v14 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		v18 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = (fp as u64).wrapping_add(21248);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = ic615d51c72033cfa(cx, fp.wrapping_add(32768), v2, a0, v21);
		v23 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(32768), v2, v22, v18);
		v25 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v28 = (((v20 as u64)) as *const u32).read_unaligned();
		v29 = ic615d51c72033cfa(cx, fp.wrapping_add(32768), v2, a0, v28);
		v31 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = ic615d51c72033cfa(cx, fp.wrapping_add(32768), v2, a0, v31);
		v33 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v19 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v38 = (fp as u64).wrapping_add(28928);
		i056812388f808bfe(cx, fp.wrapping_add(32768), v2, v32, v11, v37);
		v40 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v40 as u64) as *const u8, (v38 as u64) as *mut u8, 104);
		v43 = (((v38.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v19 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v45 = (((v33 as u64)) as *const u64).read_unaligned();
		v47 = (((v45.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 != 0u32)) {
			v53 = 0u32;
			break 'b3;
		} else {
			if ((v43 != 0u32)) {
				v53 = 1u32;
				break 'b3;
			} else {
				v53 = 0u32;
				break 'b3;
			}
		}
	}
	return v53;
}

/// `atoms_append`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iba812d440cc0a123(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v3: R<2>;
	let mut v23: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v48: u32;
	let mut v88: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v74: i32;
	let mut v77: i32;
	let mut v81: u32;
	let mut v82: u64;
	let mut v84: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v132: bool;
	let mut v135: bool;
	let mut v90: u32;
	let mut v91: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v97: i32;
	let mut v100: i32;
	let mut v103: u32;
	let mut v104: u32;
	let mut v107: u64;
	let mut v108: u64;
	let mut v110: u32;
	let mut v112: i32;
	let mut v115: i32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v151: u32;
	let mut v141: u32;
	let mut v143: u64;
	let mut v144: u32;
	let mut v149: bool;
	let mut v152: bool;
	let mut v156: u32;
	let mut v164: u32;
	let mut v165: bool;
	let mut v168: bool;
	let mut v171: bool;
	'b3: {
		v3 = k;
		v23 = (((a0 as u64)) as *const u64).read_unaligned();
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v30 = v23.wrapping_add(((v25.wrapping_add(32u32) as u64)));
		v31 = (((v30 as u64)) as *const u32).read_unaligned();
		v34 = v23.wrapping_add(((v25.wrapping_add(40u32) as u64)));
		v35 = (((v34 as u64)) as *const u32).read_unaligned();
		v39 = (((v23.wrapping_add(((v25.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = if8f5522cbcf4d8fd(cx, fp.wrapping_add(5120), v3, a1);
		v43 = v23.wrapping_add(((v25.wrapping_add(56u32) as u64)));
		v44 = (((v43 as u64)) as *const u32).read_unaligned();
		v48 = (((v23.wrapping_add(((v25.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v31 >= v48)) {
			v88 = 4294967295u32;
			break 'b3;
		} else {
			v52 = v35.wrapping_add(v40);
			v56 = (((v23.wrapping_add(((v25.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v52 > v56)) {
				v88 = 4294967295u32;
				break 'b3;
			} else {
				if ((v44 >= v39.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32))) {
					v88 = 4294967295u32;
					break 'b3;
				} else {
					'b10: {
						v69 = (((v23.wrapping_add(((v25.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
						v70 = v69.wrapping_add(v31);
						v71 = v25.wrapping_add(88u32);
						v74 = (((v71 & ((!0u32)))) as i32);
						v77 = (((v23.wrapping_add(((v71 as u64))) as u64)) as *const i32).read_unaligned();
						v81 = ((v74.wrapping_add(v77.wrapping_mul((1i64 as i32))) as u32)).wrapping_add(v35);
						v82 = (fp as u64).wrapping_add(3328);
						(((v82 as u64)) as *mut u32).write_unaligned(v27);
						v84 = (fp as u64).wrapping_add(3584);
						v85 = i0f88ce094599383f(cx, fp.wrapping_add(5120), v3, a1, v82, v84);
						v86 = (v85 != 0u32);
						if v86 {
							v132 = (v85 != 4294967295u32);
							v135 = v132;
							break 'b10;
						} else {
							v135 = v86;
							break 'b10;
						}
					}
					'b14: {
						if v135 {
							(v90, v91) = (v85, v81);
							'l13: loop {
								'b18: {
									if ((0u32 < v90)) {
										(v139, v140) = (v91, 0u32);
										'l17: loop {
											v141 = v139.wrapping_add(1u32);
											v143 = v23.wrapping_add(((v139 as u64)));
											v144 = (((v84 as u64)) as *const u32).read_unaligned();
											(((v143 as u64)) as *mut u8).write_unaligned(((v144.wrapping_shr(8u32.wrapping_mul(v140) as u32) as u8)));
											v149 = any(&v3);
											if v149 {
												v156 = v140.wrapping_add(1u32);
												if v149 {
													if ((v156 < v90)) {
														(v139, v140) = (v141, v156);
														continue 'l17;
													} else {
														v151 = v141;
														break 'b18;
													}
												} else {
													v151 = v141;
													break 'b18;
												}
											} else {
												v151 = v141;
												break 'b18;
											}
										}
									} else {
										v151 = v91;
										break 'b18;
									}
								}
								v152 = any(&v3);
								if v152 {
									'b29: {
										v164 = i0f88ce094599383f(cx, fp.wrapping_add(5120), v3, a1, v82, v84);
										v165 = (v164 != 0u32);
										if v165 {
											v168 = (v164 != 4294967295u32);
											v171 = v168;
											break 'b29;
										} else {
											v171 = v165;
											break 'b29;
										}
									}
									if v171 {
										(v90, v91) = (v164, v151);
										continue 'l13;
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
					v94 = v25.wrapping_add(64u32);
					v95 = (!7u32);
					v97 = (((v94 & v95)) as i32);
					v100 = (((v23.wrapping_add(((v94 as u64))) as u64)) as *const i32).read_unaligned();
					v103 = (v97.wrapping_add(v100.wrapping_mul((8i64 as i32))) as u32);
					v104 = 8u32.wrapping_mul(v31);
					v107 = v23.wrapping_add(((v103.wrapping_add(v104) as u64)));
					v108 = (v52 as u64);
					(((v107 as u64)) as *mut u64).write_unaligned(v108);
					v110 = v25.wrapping_add(72u32);
					v112 = (((v110 & v95)) as i32);
					v115 = (((v23.wrapping_add(((v110 as u64))) as u64)) as *const i32).read_unaligned();
					(((v23.wrapping_add((((((v112.wrapping_add(v115.wrapping_mul((8i64 as i32))) as u32)).wrapping_add(v104)) as u64))) as u64)) as *mut u64).write_unaligned(a2);
					(((v43 as u64)) as *mut u64).write_unaligned(((v44.wrapping_add(1u32) as u64)));
					i5257dedfb0a7e219(cx, fp.wrapping_add(5120), v3, a0, v70, a2);
					(((v34 as u64)) as *mut u64).write_unaligned(v108);
					(((v30 as u64)) as *mut u64).write_unaligned(((v31.wrapping_add(1u32) as u64)));
					v88 = v70;
					break 'b3;
				}
			}
		}
	}
	return v88;
}

/// `text_ascii`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iba8dc41ac4f54f5e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v30: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v56: R<2>;
	'b4: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v6 = 0u32;
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add_r(a1, splat(a3 as u32));
			v18 = clt_r(v16, a2);
			v19 = bic_r(v0, v18);
			v20 = bsl_r(v19, a2, v16);
			(v26, v27, v28, v29) = (v0, a1, splat(v6 as u32), v5);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v38 = clt_r(v27, v20);
						v39 = and_r(v26, v38);
						v40 = any(&v39);
						if v40 {
							v45 = lda_u8(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 2]))), v39);
							v48 = cge_r(v45, splat(128u32 as u32));
							v49 = and_r(v39, v48);
							v50 = bsl_r(v49, splat(4294967295u32 as u32), v28);
							v51 = orr_r(v29, v49);
							v52 = bic_r(v39, v51);
							v53 = any(&v52);
							if v53 {
								v56 = add_r(v27, splat(1u32 as u32));
								(v26, v27, v28, v29) = (v52, v56, v50, v51);
								continue 'l3;
							} else {
								(v32, v33) = (v51, v50);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v0, v32);
				v35 = bsl_r(v34, v20, v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v22 = i7ecb5cf5fc1872bc(cx, fp.wrapping_add(0), v0, v10, a1, a2, a3);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iba95938fcd816b30(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>, a5: u32, a6: u32, a7: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	'b4: {
		v0 = k;
		v14 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = i01f52b41d832f55b(cx, fp.wrapping_add(5120), v0, a0, a3, add_r(splat(4u32.wrapping_add(a5.wrapping_mul(v19)) as u32), a4), 1u32);
		v24 = lo::<2, 4>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v14 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words2(v39)[first(&v34) & 7] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (words2(a7)[first(&v43) & 7] as u32);
					v45 = iba2b1c8c39c051e5(cx, fp.wrapping_add(3072), v43, a0, a1, a2, a6, v44);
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

/// `wave_filter_write_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ibaa189ed6cf11b79(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v64: R<2>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	if2a3ba35d4beb0f2(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `phase_parts`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ibaafcef82a8de5c6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>) {
	let mut v1: R<2>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v29: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v54: R<4>;
	let mut v57: R<4>;
	let mut v60: R<4>;
	let mut v63: R<4>;
	let mut v67: u32;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v72: u64;
	let mut v95: u64;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: u32;
	'b3: {
		v1 = k;
		v17 = fla((fp as u64).wrapping_add(13568), 4);
		v18 = (l64(a1)[first(&v1) & 7] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = any(&v21);
		if v22 {
			i601f1cd0d4b14656(cx, fp.wrapping_add(16896), v1, a1, a4);
			v25 = fla((fp as u64).wrapping_add(19968), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(19968), &v1, 24);
			break 'b3;
		} else {
			i4a37b97af73b37d8(cx, fp.wrapping_add(16896), v1, v18, a4);
			v29 = fla((fp as u64).wrapping_add(19968), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(19968), &v1, 24);
			break 'b3;
		}
	}
	v33 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v35 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v37 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v39 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v41 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v43 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v44 = fla((fp as u64).wrapping_add(14336), 4);
	zrow((fp as u64).wrapping_add(14336), &v1, 48);
	v46 = ib48832b0da607a77(cx, fp.wrapping_add(16896), v1, a0, a1, v33);
	{ let v: R<4> = v46; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v48 = fla((fp as u64).wrapping_add(14592), 4);
	v49 = iea11e3283c13219e(cx, fp.wrapping_add(16896), v1, a1, a2, v35);
	v50 = iea11e3283c13219e(cx, fp.wrapping_add(16896), v1, a1, a2, v33);
	{ let v: R<4> = sub64(v49, v50); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v54 = fla((fp as u64).wrapping_add(14848), 4);
	{ let v: R<4> = cat_w(v39, R([vdupq_n_u32(0); 2])); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v57 = fla((fp as u64).wrapping_add(15104), 4);
	{ let v: R<4> = cat_w(v41, R([vdupq_n_u32(0); 2])); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v60 = fla((fp as u64).wrapping_add(15360), 4);
	{ let v: R<4> = cat_w(v37, R([vdupq_n_u32(0); 2])); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v63 = fla((fp as u64).wrapping_add(15616), 4);
	{ let v: R<4> = cat_w(v43, R([vdupq_n_u32(0); 2])); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v67 = 0u32;
	'l4: loop {
		v69 = lda_u64(add64(a3, splat64(344u64 as u64)), v1);
		v70 = lo::<2, 4>(v69);
		v72 = ((v67 as u64)).wrapping_mul(8u64);
		v95 = v72.wrapping_shl(5u64 as u32);
		v74 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336).wrapping_add((v95 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336).wrapping_add((v95 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
		v75 = add_r(v70, splat(40u32 as u32));
		v77 = if4a1dceba1def8bf(cx, fp.wrapping_add(18944), v1, a3, v75, a4, v67, v74);
		v78 = any(&v1);
		if v78 {
			v80 = v67.wrapping_add(1u32);
			if v78 {
				if ((v80 < 6u32)) {
					v67 = v80;
					continue 'l4;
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

/// `phase_kill`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ibac7693c1552f88c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) {
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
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
		v35 = ldg_u32_o((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v2, v32), 1);
		v36 = i181ebb2208a188fb(cx, fp.wrapping_add(10752), v2, a0, v22, v35);
		v37 = add_r(splat(v24 as u32), v31);
		v40 = ldg_u32_o((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v2, v37), 1);
		v41 = cne_r(v40, splat(1u32 as u32));
		v44 = and_r(v41, ceq_r(v36, splat(4294967295u32 as u32)));
		v45 = and_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(2u32 as u32)); let b = bits(&v45); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v52 = ceq_r(v41, R([vdupq_n_u32(0); 2]));
		v55 = and_r(v52, cne_r(v36, splat(4294967295u32 as u32)));
		v56 = and_r(v2, v55);
		v57 = any(&v56);
		if v57 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(3u32 as u32)); let b = bits(&v56); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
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
			v75 = ia014eede7c9792c9(cx, fp.wrapping_add(10752), v72, a0, a1, a2);
			v77 = bsl_r(v72, ceq_r(v75, R([vdupq_n_u32(0); 2])), v70);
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
			{ let a = [(v18.wrapping_add(8u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(4u32 as u32)); let b = bits(&v82); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
			break 'b12;
		} else {
			break 'b12;
		}
	}
	v89 = add_r(splat(v30 as u32), v31);
	v91 = add64(splat64(v18 as u64), cat_w(v89, R([vdupq_n_u32(0); 2])));
	v92 = v41;
	v93 = bic_r(v2, v92);
	stg_u32_o((0u64.wrapping_add((v18 as u64))) as *mut u8, v89, 1, v2, bsl_r(v93, splat(4294967295u32 as u32), v36));
	return ;
}

/// `wv_find`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ibaeaba4371fd30c9(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<4>, a8: R<2>, a9: R<2>, a10: R<2>, a11: u32, a12: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v17: R<2>;
	let mut v21: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v37: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: u32;
	v1 = k;
	v17 = R([vdupq_n_u32(0); 2]);
	v21 = 0u32;
	v23 = lda_u32_o(add64(a7, splat64(320u64 as u64)), v1);
	v24 = sub_r(v23, splat(1u32 as u32));
	v25 = id80e606d4d4cd49c(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
	v26 = and_r(v25, v24);
	(v28, v29, v30, v31, v32) = (v1, 0u32, v26, splat(v21 as u32), v17);
	'l1: loop {
		'b6: {
			v33 = any(&v28);
			if v33 {
				v41 = cle_r(splat(v29 as u32), v24);
				v42 = and_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					'b9: {
						v52 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v42);
						v54 = ceq_r(v52, splat(0u32 as u32));
						v55 = and_r(v42, v54);
						v56 = bsl_r(v55, splat(4294967295u32 as u32), v31);
						v57 = orr_r(v32, v55);
						v58 = bic_r(v42, v57);
						v59 = any(&v58);
						if v59 {
							v63 = i695eba41925a3102(cx, fp.wrapping_add(11776), v58, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v52, splat(1u32 as u32)), a11, a12);
							v64 = v63;
							v65 = and_r(v58, v64);
							v66 = bsl_r(v65, v30, v56);
							v67 = orr_r(v57, v65);
							v68 = bic_r(v58, v67);
							v71 = bsl_r(v68, and_r(add_r(v30, splat(1u32 as u32)), v24), v30);
							(v74, v75, v76) = (v67, v71, v66);
							break 'b9;
						} else {
							(v74, v75, v76) = (v57, v30, v56);
							break 'b9;
						}
					}
					v77 = bic_r(v42, v74);
					v78 = any(&v77);
					if v78 {
						v80 = v29.wrapping_add(1u32);
						(v28, v29, v30, v31, v32) = (v77, v80, v75, v76, v74);
						continue 'l1;
					} else {
						(v35, v36) = (v74, v76);
						break 'b6;
					}
				} else {
					(v35, v36) = (v32, v31);
					break 'b6;
				}
			} else {
				(v35, v36) = (v32, v31);
				break 'b6;
			}
		}
		v37 = bic_r(v1, v35);
		return bsl_r(v37, splat(4294967295u32 as u32), v36);
	}
}

/// `wave_head_count_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ibb0ad5cf7ae66e39(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v64: R<2>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	idaa59c1c7bc4dd2a(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_put`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ibb138566dcd314a7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u32, a4: R<2>, a5: u32, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v31: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v63: R<2>;
	let mut v54: u32;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v65: bool;
	let mut v67: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = 384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a3).wrapping_add(0u32)));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v31 = a2.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v27)) as u64)));
					if ((v27 == 3u32)) {
						v63 = splat(0u32 as u32);
						break 'b9;
					} else {
						v54 = (((v17 as u64)) as *const u32).read_unaligned();
						v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v54 as u32), a1), splat(v27 as u32))));
						v61 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v58), 1);
						v63 = v61;
						break 'b9;
					}
				}
				(((v31 as u64)) as *mut u32).write_unaligned((words2(v63)[last(&v2)] as u32));
				v65 = any(&v2);
				if v65 {
					v67 = v27.wrapping_add(1u32);
					if v65 {
						if ((v67 < v18)) {
							v27 = v67;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v36 = a2.wrapping_add(((v24.wrapping_add(8u32) as u64)));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	(((v36 as u64)) as *mut u32).write_unaligned((words2(mul_r(v44, a4))[last(&v2)] as u32));
	if ((a5 != 4294967295u32)) {
		(((a2.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(4u32.wrapping_add(a5))) as u64))) as u64)) as *mut u32).write_unaligned((words2(a6)[last(&v2)] as u32));
		return ;
	} else {
		return ;
	}
}

/// `house_adds`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ibb1c73ed4bf2bdd5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v12: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v48: R<2>;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v96: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v102: bool;
	let mut v60: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v66: i64;
	let mut v69: R<2>;
	let mut v72: R<4>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v91: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v116: u64;
	let mut v122: i32;
	let mut v123: bool;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v83: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v176: R<2>;
	let mut v144: i64;
	let mut v146: R<2>;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v151: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v170: u32;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v188: u64;
	let mut v190: u64;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v211: bool;
	let mut v162: u32;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v233: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v247: R<4>;
	let mut v249: R<4>;
	let mut v250: u32;
	let mut v251: R<2>;
	let mut v254: R<4>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v273: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v265: u32;
	v4 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v19 = false;
	(v22, v23, v24, v25) = (v4, 0u32, v12, splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v34 = clt_r(splat(v23 as u32), a5);
				v35 = and_r(v22, v34);
				v36 = any(&v35);
				if v36 {
					'b12: {
						if v36 {
							(v41, v42, v43) = (v35, splat(if true { u32::MAX } else { 0 }), 0u32);
							'l11: loop {
								'b21: {
									v44 = v42;
									v45 = and_r(v41, v44);
									v46 = any(&v45);
									if v46 {
										v60 = 320u32.wrapping_add(40u32.wrapping_mul(v23));
										v61 = 8u32.wrapping_mul(v43);
										v65 = (((a1.wrapping_add(((v60.wrapping_add(v61) as u64))) as u64)) as *const u64).read_unaligned();
										v66 = (v65 as i64);
										v69 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v61 as u32));
										v72 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v45, v69), 1);
										v75 = bsl_r(v45, eq64(splat64(v66 as u64), v72), v42);
										v78 = v75;
										break 'b21;
									} else {
										v78 = v42;
										break 'b21;
									}
								}
								v79 = bsl_r(v41, v78, v42);
								v80 = bic_r(v41, v24);
								v81 = any(&v80);
								if v81 {
									v83 = v43.wrapping_add(1u32);
									if v81 {
										if ((v83 < 4u32)) {
											(v41, v42, v43) = (v80, v79, v83);
											continue 'l11;
										} else {
											v48 = v79;
											break 'b12;
										}
									} else {
										v48 = v79;
										break 'b12;
									}
								} else {
									v48 = v79;
									break 'b12;
								}
							}
						} else {
							v48 = splat(if true { u32::MAX } else { 0 });
							break 'b12;
						}
					}
					v49 = bic_r(v35, v24);
					v50 = v48;
					v51 = and_r(v49, v50);
					v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v25);
					v53 = orr_r(v24, v51);
					v54 = bic_r(v35, v53);
					v55 = any(&v54);
					if v55 {
						v91 = v23.wrapping_add(1u32);
						(v22, v23, v24, v25) = (v54, v91, v53, v52);
						continue 'l1;
					} else {
						(v28, v29) = (v53, v52);
						break 'b6;
					}
				} else {
					(v28, v29) = (v24, v25);
					break 'b6;
				}
			} else {
				(v28, v29) = (v24, v25);
				break 'b6;
			}
		}
		'b14: {
			v30 = bic_r(v4, v28);
			v31 = any(&v30);
			if v31 {
				(v98, v99, v100, v101) = (v30, 0u32, v28, v29);
				'l13: loop {
					'b24: {
						v102 = any(&v98);
						if v102 {
							v110 = clt_r(splat(v99 as u32), a3);
							v111 = and_r(v98, v110);
							v112 = any(&v111);
							if v112 {
								'b34: {
									v116 = (((a2.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v122 = (((a2.wrapping_add(((v116.wrapping_add(((4u32.wrapping_mul(v99) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
									v123 = (v122 > (0i64 as i32));
									if v112 {
										(v126, v127, v128) = (v111, splat(if v123 { u32::MAX } else { 0 }), 0u32);
										'l33: loop {
											'b45: {
												v129 = v127;
												v130 = and_r(v126, v129);
												v131 = any(&v130);
												if v131 {
													v144 = i2b0e86c58884f0fd(cx, fp.wrapping_add(31744), v130, a2, v99, v128);
													v146 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v147 = 8u32.wrapping_mul(v128);
													v148 = add_r(v146, splat(v147 as u32));
													v151 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v130, v148), 1);
													v154 = bsl_r(v130, eq64(splat64(v144 as u64), v151), v127);
													v157 = v154;
													break 'b45;
												} else {
													v157 = v127;
													break 'b45;
												}
											}
											v158 = bsl_r(v126, v157, v127);
											v159 = bic_r(v126, v100);
											v160 = any(&v159);
											if v160 {
												v162 = v128.wrapping_add(1u32);
												if v160 {
													if ((v162 < 4u32)) {
														(v126, v127, v128) = (v159, v158, v162);
														continue 'l33;
													} else {
														v133 = v158;
														break 'b34;
													}
												} else {
													v133 = v158;
													break 'b34;
												}
											} else {
												v133 = v158;
												break 'b34;
											}
										}
									} else {
										v133 = splat(if v123 { u32::MAX } else { 0 });
										break 'b34;
									}
								}
								v134 = bic_r(v111, v100);
								v135 = v133;
								v136 = and_r(v134, v135);
								v137 = bsl_r(v136, splat(if false { u32::MAX } else { 0 }), v101);
								v138 = orr_r(v100, v136);
								v139 = bic_r(v111, v138);
								v140 = any(&v139);
								if v140 {
									v170 = v99.wrapping_add(1u32);
									(v98, v99, v100, v101) = (v139, v170, v138, v137);
									continue 'l13;
								} else {
									(v104, v105) = (v138, v137);
									break 'b24;
								}
							} else {
								(v104, v105) = (v100, v101);
								break 'b24;
							}
						} else {
							(v104, v105) = (v100, v101);
							break 'b24;
						}
					}
					v106 = bic_r(v30, v104);
					v107 = any(&v106);
					if v107 {
						if ((a4 == 4294967295u32)) {
							v176 = bsl_r(v106, splat(if true { u32::MAX } else { 0 }), v105);
							v96 = v176;
							break 'b14;
						} else {
							if v107 {
								v179 = fla((fp as u64).wrapping_add(6912), 368);
								v181 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
								v182 = add_r(v181, splat(0u32 as u32));
								v185 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v106, v182), 1);
								v186 = v185;
								v187 = fla((fp as u64).wrapping_add(38144), 368);
								v188 = (fp as u64).wrapping_add(49920);
								i1d50410f4f32d4e1(cx, fp.wrapping_add(73728), v106, a0, a4);
								v190 = (fp as u64).wrapping_add(91648);
								core::ptr::copy((v190 as u64) as *const u8, (v188 as u64) as *mut u8, 368);
								cpy(at((fp as u64).wrapping_add(38144), iota(0), 368), [(v188 as u64); 8], &v106, 368);
								v193 = fla((fp as u64).wrapping_add(38448), 368);
								stj_u32(v106, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(38448)).wrapping_add(j as u64 * 368)) as *mut u8);
								v195 = fla((fp as u64).wrapping_add(38424), 368);
								stj_u64(v106, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(38424)).wrapping_add(j as u64 * 368)) as *mut u8);
								v197 = fla((fp as u64).wrapping_add(38408), 368);
								stj_u64(v106, v186, |j| (((fp as u64).wrapping_add(38408)).wrapping_add(j as u64 * 368)) as *mut u8);
								v199 = fla((fp as u64).wrapping_add(61952), 368);
								cpyb((fp as u64).wrapping_add(61952), (fp as u64).wrapping_add(38144), &v106, 368);
								v201 = fla((fp as u64).wrapping_add(18688), 368);
								cpyb((fp as u64).wrapping_add(18688), (fp as u64).wrapping_add(61952), &v106, 368);
								cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(18688), &v106, 368);
								v204 = i73415103991219ca(cx, fp.wrapping_add(31744), v106, v179);
								(v207, v208, v209, v210) = (v106, v204, v104, v105);
								'l46: loop {
									'b55: {
										v211 = any(&v207);
										if v211 {
											v219 = cne_r(v208, splat(4294967295u32 as u32));
											v220 = and_r(v207, v219);
											v221 = any(&v220);
											if v221 {
												'b61: {
													if v221 {
														(v226, v227, v228) = (v220, splat(if true { u32::MAX } else { 0 }), 1u32);
														'l60: loop {
															'b66: {
																v229 = v227;
																v230 = and_r(v226, v229);
																v231 = any(&v230);
																if v231 {
																	v244 = i37b92d64e73cbd3f(cx, fp.wrapping_add(41472), v230, a0, a4, v208);
																	v245 = fla((fp as u64).wrapping_add(38144), 80);
																	i58705c9b4b9f16b9(cx, fp.wrapping_add(41472), v230, a0, v244);
																	v247 = fla((fp as u64).wrapping_add(50176), 80);
																	cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(50176), &v230, 80);
																	v249 = i0317259ba8ad839f(cx, fp.wrapping_add(41472), v230, v245, v208, splat(v228 as u32));
																	v250 = 8u32.wrapping_mul(v228);
																	v251 = add_r(v181, splat(v250 as u32));
																	v254 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v230, v251), 1);
																	v257 = bsl_r(v230, eq64(v249, v254), v227);
																	v260 = v257;
																	break 'b66;
																} else {
																	v260 = v227;
																	break 'b66;
																}
															}
															v261 = bsl_r(v226, v260, v227);
															v262 = bic_r(v226, v209);
															v263 = any(&v262);
															if v263 {
																v265 = v228.wrapping_add(1u32);
																if v263 {
																	if ((v265 < 4u32)) {
																		(v226, v227, v228) = (v262, v261, v265);
																		continue 'l60;
																	} else {
																		v233 = v261;
																		break 'b61;
																	}
																} else {
																	v233 = v261;
																	break 'b61;
																}
															} else {
																v233 = v261;
																break 'b61;
															}
														}
													} else {
														v233 = splat(if true { u32::MAX } else { 0 });
														break 'b61;
													}
												}
												v234 = bic_r(v220, v209);
												v235 = v233;
												v236 = and_r(v234, v235);
												v237 = bsl_r(v236, splat(if false { u32::MAX } else { 0 }), v210);
												v238 = orr_r(v209, v236);
												v239 = bic_r(v220, v238);
												v240 = any(&v239);
												if v240 {
													v273 = i73415103991219ca(cx, fp.wrapping_add(31744), v239, v179);
													(v207, v208, v209, v210) = (v239, v273, v238, v237);
													continue 'l46;
												} else {
													(v213, v214) = (v238, v237);
													break 'b55;
												}
											} else {
												(v213, v214) = (v209, v210);
												break 'b55;
											}
										} else {
											(v213, v214) = (v209, v210);
											break 'b55;
										}
									}
									v215 = bic_r(v106, v213);
									v216 = bsl_r(v215, splat(if true { u32::MAX } else { 0 }), v214);
									v96 = v216;
									break 'b14;
								}
							} else {
								v96 = v105;
								break 'b14;
							}
						}
					} else {
						v96 = v105;
						break 'b14;
					}
				}
			} else {
				v96 = v29;
				break 'b14;
			}
		}
		return v96;
	}
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ibb1fde2d0f31ddfb(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v14: R<2>;
	let mut v57: u32;
	let mut v74: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: u32;
	let mut v88: u32;
	let mut v92: u64;
	let mut v95: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u32;
	let mut v106: bool;
	let mut v113: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v118: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u64;
	let mut v149: u32;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: u32;
	let mut v168: u32;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v186: u32;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u64;
	let mut v212: u64;
	let mut v216: u32;
	let mut v218: R<2>;
	let mut v220: u32;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v244: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v273: R<2>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v296: R<2>;
	let mut v297: u32;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: bool;
	let mut v298: bool;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v447: u32;
	let mut v451: R<2>;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v340: R<2>;
	let mut v344: R<2>;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v353: R<2>;
	let mut v354: R<4>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v466: R<4>;
	let mut v467: R<2>;
	let mut v311: R<4>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v369: R<2>;
	let mut v370: u32;
	let mut v363: R<2>;
	let mut v470: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v317: u32;
	let mut v320: R<4>;
	let mut v371: bool;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v476: u32;
	let mut v477: u64;
	let mut v478: u64;
	let mut v480: R<2>;
	let mut v483: R<2>;
	let mut v485: R<4>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v491: R<2>;
	let mut v497: R<2>;
	let mut v503: R<2>;
	let mut v509: R<2>;
	let mut v515: R<2>;
	let mut v517: R<4>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: bool;
	let mut v523: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v330: R<4>;
	let mut v335: R<4>;
	let mut v336: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: bool;
	let mut v408: R<2>;
	let mut v409: u32;
	let mut v527: R<2>;
	let mut v530: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v537: R<4>;
	let mut v539: R<4>;
	let mut v541: R<4>;
	let mut v542: R<2>;
	let mut v545: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v395: R<4>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v373: R<2>;
	let mut v375: u32;
	let mut v377: R<4>;
	let mut v382: R<4>;
	let mut v383: i32;
	let mut v387: R<2>;
	let mut v410: bool;
	let mut v406: R<2>;
	let mut v550: R<2>;
	let mut v552: R<4>;
	let mut v557: R<2>;
	let mut v563: R<2>;
	let mut v580: R<2>;
	let mut v584: R<2>;
	let mut v585: R<4>;
	let mut v588: R<2>;
	let mut v589: u32;
	let mut v401: u32;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v568: u32;
	let mut v569: u64;
	let mut v570: R<4>;
	let mut v572: R<2>;
	let mut v590: bool;
	let mut v430: R<4>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v412: R<2>;
	let mut v415: R<4>;
	let mut v578: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: bool;
	let mut v436: u32;
	let mut v602: R<4>;
	let mut v604: R<2>;
	let mut v605: bool;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: bool;
	let mut v608: u32;
	let mut v614: R<2>;
	let mut v617: R<2>;
	let mut v623: R<2>;
	let mut v625: R<4>;
	let mut v630: R<4>;
	let mut v631: R<2>;
	let mut v634: R<2>;
	let mut v635: bool;
	let mut v637: u32;
	let mut v638: u64;
	let mut v639: R<4>;
	let mut v640: u64;
	let mut v645: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: bool;
	let mut v663: u32;
	let mut v664: u64;
	let mut v665: u32;
	let mut v666: u64;
	let mut v668: u32;
	v14 = k;
	v57 = 0u32;
	v74 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v77 = (((a3 as u64)) as *const u32).read_unaligned();
	v78 = (fp as u64).wrapping_add(7936);
	v79 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(33280), v14);
	v81 = (fp as u64).wrapping_add(50176);
	core::ptr::copy((v81 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	core::ptr::copy((v79 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	v84 = ia215259217eebe44(cx, fp.wrapping_add(33280), v14, a27);
	if ((v84 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v88 = i6506bd37c82c5674(cx, fp.wrapping_add(33280), v14, v84);
			v92 = a1.wrapping_add((((v84.wrapping_mul(v74) as u64)).wrapping_mul(4u64)));
			v95 = a2.wrapping_add(((v84.wrapping_mul(v76) as u64)));
			v101 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v102 = a4.wrapping_add(v101);
			v103 = a5.wrapping_add(v101);
			v105 = (((v103.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v106 = (v105 != 0u32);
			if v106 {
				v113 = v106;
				break 'b5;
			} else {
				v110 = (((v103.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v111 = (v110 != 0u32);
				v113 = v111;
				break 'b5;
			}
		}
		if v113 {
			return ;
		} else {
			v118 = add_r(splat(a27.wrapping_sub(v88).wrapping_mul(8u32) as u32), a28);
			v123 = (((v102.wrapping_add((((0u32.wrapping_add(v77) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v125 = cge_r(v118, splat(v123 as u32));
			v126 = and_r(v14, v125);
			v127 = bic_r(v14, v126);
			v128 = any(&v127);
			if v128 {
				v131 = (((v92.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = ic615d51c72033cfa(cx, fp.wrapping_add(33280), v127, v78, v131);
				v134 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v135 = ic615d51c72033cfa(cx, fp.wrapping_add(33280), v127, v78, v134);
				v137 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v138 = ic615d51c72033cfa(cx, fp.wrapping_add(33280), v127, v78, v137);
				v140 = (((v92.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v141 = ic615d51c72033cfa(cx, fp.wrapping_add(33280), v127, v78, v140);
				v143 = (((v92.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v144 = ic615d51c72033cfa(cx, fp.wrapping_add(33280), v127, v78, v143);
				v146 = (((v92.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v147 = ic615d51c72033cfa(cx, fp.wrapping_add(33280), v127, v78, v146);
				v148 = v144.wrapping_add(324u64);
				v149 = (((v148 as u64)) as *const u32).read_unaligned();
				v153 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v149 as u32), v118), splat(3u32 as u32))));
				v156 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v127, v153), 1);
				v159 = cne_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v156.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v160 = and_r(v127, v159);
				v161 = orr_r(v126, v160);
				v162 = bic_r(v127, v161);
				v163 = any(&v162);
				if v163 {
					v166 = (((v95 as u64)) as *const u32).read_unaligned();
					v168 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v169 = i077aac97d3d8967b(cx, fp.wrapping_add(33280), v162, v132, v141, v144, v118, v166);
					v170 = i98c5067f1d24dc65(cx, fp.wrapping_add(33280), v162, v132, v141, v144, v118, v166, v168);
					v171 = cne_r(v170, splat(4294967295u32 as u32));
					v173 = and_r(v171, cne_r(v170, splat(4294967294u32 as u32)));
					v175 = and_r(v173, cne_r(v170, splat(4294967293u32 as u32)));
					v179 = ceq_r(and_r(v175, cne_r(v170, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
					v180 = and_r(v162, v179);
					v181 = orr_r(v161, v180);
					v182 = bic_r(v162, v181);
					v183 = any(&v182);
					if v183 {
						'b18: {
							v186 = (((v148 as u64)) as *const u32).read_unaligned();
							v190 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v186 as u32), v118), splat(0u32 as u32))));
							v193 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v182, v190), 1);
							v194 = id9c2061abe392fe3(cx, fp.wrapping_add(33280), v182, v132, v193, v166);
							v195 = and_r(v156, splat(268435455u32 as u32));
							v196 = add_r(v194, splat(8u32 as u32));
							v199 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v182, v196), 1);
							v200 = (fp as u64).wrapping_add(23552);
							v201 = v92.wrapping_add(56u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v203 = ic615d51c72033cfa(cx, fp.wrapping_add(33280), v182, v78, v202);
							v204 = v92.wrapping_add(60u64);
							v205 = (((v204 as u64)) as *const u32).read_unaligned();
							v206 = ic615d51c72033cfa(cx, fp.wrapping_add(33280), v182, v78, v205);
							v208 = (((v92.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v209 = ic615d51c72033cfa(cx, fp.wrapping_add(33280), v182, v78, v208);
							v210 = (fp as u64).wrapping_add(25344);
							i2eaf1d84988a9335(cx, fp.wrapping_add(33280), v182, v92, v203, v206, 5u32, v168, 2u32, v209);
							v212 = (fp as u64).wrapping_add(36864);
							core::ptr::copy((v212 as u64) as *const u8, (v210 as u64) as *mut u8, 56);
							core::ptr::copy((v210 as u64) as *const u8, (v200 as u64) as *mut u8, 56);
							v216 = (((v210.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v218 = add_r(splat(v168.wrapping_mul(8u32) as u32), v170);
							v220 = (((v141.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v223 = add_r(add_r(splat(v220 as u32), mul_r(splat(128u32 as u32), v218)), splat(8u32 as u32));
							v226 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v182, v223), 1);
							v227 = cne_r(v226, splat(0u32 as u32));
							v228 = i8a34eaca595ba1ce(cx, fp.wrapping_add(33280), v182, v132, v141, v144, v118, v166);
							v230 = cne_r(v228, splat(4294967295u32 as u32));
							v231 = and_r(v182, v230);
							v232 = any(&v231);
							if v232 {
								v235 = i307dc484074e8c08(cx, fp.wrapping_add(33280), v231, splat64(v78 as u64), v132, v135, v138, v141, v200, v144, v147, v118, v166, v168);
								v237 = ceq_r(v235, splat(4294967295u32 as u32));
								v238 = and_r(v231, v237);
								v239 = orr_r(v181, v238);
								v240 = bic_r(v231, v239);
								v241 = any(&v240);
								if v241 {
									'b24: {
										v248 = mul_r(splat(4u32 as u32), v235);
										v251 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(2u32 as u32))));
										v254 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v240, v251), 1);
										v255 = cat_w(v254, R([vdupq_n_u32(0); 2]));
										v258 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(1u32 as u32))));
										v261 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v240, v258), 1);
										v264 = add64(v255, sx64(v261));
										v265 = cne_r(v195, splat(268435455u32 as u32));
										v268 = and_r(v265, cne_r(v195, splat(268435454u32 as u32)));
										v269 = and_r(v240, v268);
										v270 = any(&v269);
										if v270 {
											v273 = add_r(splat(5u32 as u32), v170);
											v277 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v92 as u64))) as *const u32, v273.0[r], v269.0[r])));
											v278 = i04d889b8c73699f7(cx, fp.wrapping_add(33280), v269, v78, v277);
											(v296, v297) = (v269, 0u32);
											'l23: loop {
												'b35: {
													v298 = any(&v296);
													if v298 {
														v306 = clt_r(splat(v297 as u32), v199);
														v307 = and_r(v296, v306);
														v308 = any(&v307);
														if v308 {
															v311 = ie264a3f461697243(cx, fp.wrapping_add(33280), v307, v78, v132, v135, v138, v141, v200, v144, v118, v194, v297);
															ia79a9d610da05e71(cx, fp.wrapping_add(33280), v307, v278, v195, splat(v297 as u32), v311);
															v313 = bic_r(v307, v239);
															v314 = any(&v313);
															if v314 {
																v317 = v297.wrapping_add(1u32);
																(v296, v297) = (v313, v317);
																continue 'l23;
															} else {
																break 'b35;
															}
														} else {
															break 'b35;
														}
													} else {
														break 'b35;
													}
												}
												'b47: {
													v300 = bic_r(v269, v239);
													v301 = v227;
													v302 = and_r(v300, v301);
													v303 = any(&v302);
													if v303 {
														v320 = i512b54270ec658d2(cx, fp.wrapping_add(33280), v302, v78, v132, v141, v200, v144, v118);
														ia79a9d610da05e71(cx, fp.wrapping_add(33280), v302, v278, v195, v199, v320);
														break 'b47;
													} else {
														break 'b47;
													}
												}
												v325 = eq64(v255, splat64((0i64 as i64) as u64));
												v326 = bic_r(v300, v325);
												v328 = bsl_r(v326, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v330 = lda_u64_o(add64(v278, splat64(600u64 as u64)), v300);
												v335 = add64(v278, add64(v330, cat_w(mul_r(splat(4u32 as u32), v195), R([vdupq_n_u32(0); 2]))));
												v336 = v328;
												sta_u32_o(v335, v300, v336);
												i75a35d86f3212051(cx, fp.wrapping_add(34816), v300, v278, v195, v336);
												break 'b24;
											}
										} else {
											break 'b24;
										}
									}
									v283 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(3u32 as u32))));
									v286 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v240, v283), 1);
									v287 = eq64(v255, v264);
									v290 = orr_r(v287, ceq_r(v286, splat(268435455u32 as u32)));
									v291 = and_r(v240, v290);
									v292 = orr_r(v239, v291);
									v293 = bic_r(v240, v292);
									v294 = any(&v293);
									if v294 {
										'b44: {
											v340 = i8a34eaca595ba1ce(cx, fp.wrapping_add(35328), v293, v132, v141, v144, v118, v166);
											v344 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v340), splat(4u32 as u32))));
											v347 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v293, v344), 1);
											v349 = add_r(splat(5u32 as u32), and_r(v347, splat(7)));
											v353 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v92 as u64))) as *const u32, v349.0[r], v293.0[r])));
											v354 = i04d889b8c73699f7(cx, fp.wrapping_add(33280), v293, v78, v353);
											v356 = lt64s(splat64((0i64 as i64) as u64), v255);
											v357 = and_r(v293, v356);
											v358 = any(&v357);
											if v358 {
												(v369, v370) = (v357, 0u32);
												'l43: loop {
													'b57: {
														v371 = any(&v369);
														if v371 {
															v390 = clt_r(splat(v370 as u32), v199);
															v391 = and_r(v369, v390);
															v392 = any(&v391);
															if v392 {
																v395 = ie264a3f461697243(cx, fp.wrapping_add(33280), v391, v78, v132, v135, v138, v141, v200, v144, v118, v194, v370);
																ia79a9d610da05e71(cx, fp.wrapping_add(33280), v391, v354, v286, splat(v370 as u32), v395);
																v397 = bic_r(v391, v292);
																v398 = any(&v397);
																if v398 {
																	v401 = v370.wrapping_add(1u32);
																	(v369, v370) = (v397, v401);
																	continue 'l43;
																} else {
																	break 'b57;
																}
															} else {
																break 'b57;
															}
														} else {
															break 'b57;
														}
													}
													v373 = bic_r(v357, v292);
													ia79a9d610da05e71(cx, fp.wrapping_add(33280), v373, v354, v286, v199, v255);
													v375 = ((-1i64 as i32) as u32);
													v377 = lda_u64(add64(v354, splat64(600u64 as u64)), v373);
													v382 = add64(v354, add64(v377, cat_w(mul_r(splat(4u32 as u32), v286), R([vdupq_n_u32(0); 2]))));
													v383 = (v375 as i32);
													sta_u32_o(v382, v373, splat(v383 as u32));
													i75a35d86f3212051(cx, fp.wrapping_add(34816), v373, v354, v286, splat(v383 as u32));
													v387 = bsl_r(v373, add_r(v286, splat(1u32 as u32)), v286);
													v363 = v387;
													break 'b44;
												}
											} else {
												v363 = v286;
												break 'b44;
											}
										}
										'b59: {
											v365 = lt64s(splat64((0i64 as i64) as u64), v264);
											v366 = and_r(v293, v365);
											v367 = any(&v366);
											if v367 {
												(v408, v409) = (v366, 0u32);
												'l58: loop {
													'b72: {
														v410 = any(&v408);
														if v410 {
															v425 = clt_r(splat(v409 as u32), v199);
															v426 = and_r(v408, v425);
															v427 = any(&v426);
															if v427 {
																v430 = ie264a3f461697243(cx, fp.wrapping_add(33280), v426, v78, v132, v135, v138, v141, v200, v144, v118, v194, v409);
																ia79a9d610da05e71(cx, fp.wrapping_add(33280), v426, v354, v363, splat(v409 as u32), v430);
																v432 = bic_r(v426, v292);
																v433 = any(&v432);
																if v433 {
																	v436 = v409.wrapping_add(1u32);
																	(v408, v409) = (v432, v436);
																	continue 'l58;
																} else {
																	break 'b72;
																}
															} else {
																break 'b72;
															}
														} else {
															break 'b72;
														}
													}
													v412 = bic_r(v366, v292);
													ia79a9d610da05e71(cx, fp.wrapping_add(33280), v412, v354, v363, v199, v264);
													v415 = lda_u64(add64(v354, splat64(600u64 as u64)), v412);
													sta_u32_o(add64(v354, add64(v415, cat_w(mul_r(splat(4u32 as u32), v363), R([vdupq_n_u32(0); 2])))), v412, splat((1i64 as i32) as u32));
													i75a35d86f3212051(cx, fp.wrapping_add(34816), v412, v354, v363, splat((1i64 as i32) as u32));
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
										v406 = orr_r(v292, v293);
										v244 = v406;
										break 'b18;
									} else {
										v244 = v292;
										break 'b18;
									}
								} else {
									v244 = v239;
									break 'b18;
								}
							} else {
								v244 = v181;
								break 'b18;
							}
						}
						v245 = bic_r(v182, v244);
						v246 = any(&v245);
						if v246 {
							v440 = ceq_r(v195, splat(268435455u32 as u32));
							v441 = and_r(v245, v440);
							v442 = orr_r(v244, v441);
							v443 = bic_r(v245, v442);
							v444 = any(&v443);
							if v444 {
								'b38: {
									v447 = (((v148 as u64)) as *const u32).read_unaligned();
									v451 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v447 as u32), v118), splat(2u32 as u32))));
									v454 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v443, v451), 1);
									v456 = v454;
									v457 = i17049b95e4e9bb43(cx, fp.wrapping_add(33280), v443, v132, v141, v144, v118, v166, v168);
									v458 = i88ebd6a87e501313(cx, fp.wrapping_add(33280), v443, v78, v132, v135, v138, v141, v200, v144, v147, v118, v194, v457, v166, v168);
									v460 = and_r(v227, splat(if ((v216 != 0u32)) { u32::MAX } else { 0 }));
									v461 = v460;
									v462 = and_r(v443, v461);
									v463 = any(&v462);
									if v463 {
										v466 = fla((fp as u64).wrapping_add(28160), 128);
										v467 = i9d40745b37eb70f9(cx, fp.wrapping_add(33280), v462, splat64(v78 as u64), splat64(v132 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v200 as u64), splat64(v144 as u64), v118, v194, v466);
										break 'b38;
									} else {
										break 'b38;
									}
								}
								'b54: {
									v470 = v456;
									v472 = R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v470.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v473 = and_r(v443, v472);
									v474 = any(&v473);
									if v474 {
										'b60: {
											v476 = (((v201 as u64)) as *const u32).read_unaligned();
											v477 = ic615d51c72033cfa(cx, fp.wrapping_add(33280), v473, v78, v476);
											v478 = (fp as u64).wrapping_add(33280);
											core::ptr::copy((v78 as u64) as *const u8, (v478 as u64) as *mut u8, 176);
											v480 = mul_r(splat(8u32 as u32), v169);
											v483 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(2u32 as u32))));
											v485 = add64(splat64(v141 as u64), cat_w(v483, R([vdupq_n_u32(0); 2])));
											v486 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v473, v483), 1);
											v487 = i536c5232134c8483(cx, fp.wrapping_add(40960), v473, v478, v147, v458, v199, v486);
											v488 = mul_r(splat(8u32 as u32), v195);
											v491 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(0u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v491, 1, v473, v169);
											v497 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(1u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v497, 1, v473, v487);
											v503 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(2u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v503, 1, v473, splat(0u32 as u32));
											v509 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(3u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v509, 1, v473, splat(268435455u32 as u32));
											v515 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(4u32 as u32))));
											v517 = add64(splat64(v477 as u64), cat_w(v515, R([vdupq_n_u32(0); 2])));
											v518 = and_r(v473, v461);
											v519 = bic_r(v473, v461);
											v520 = any(&v518);
											if v520 {
												v527 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v518, v483), 1);
												v530 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(1u32 as u32))));
												v533 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v518, v530), 1);
												v534 = sub_r(v533, splat(1u32 as u32));
												core::ptr::copy((v78 as u64) as *const u8, (v478 as u64) as *mut u8, 176);
												v536 = i1dc608691e3ce588(cx, fp.wrapping_add(43008), v518, v478, v527, v487);
												v537 = fla((fp as u64).wrapping_add(39680), 80);
												i58705c9b4b9f16b9(cx, fp.wrapping_add(43008), v518, v478, v536);
												v539 = fla((fp as u64).wrapping_add(51712), 80);
												cpyb((fp as u64).wrapping_add(39680), (fp as u64).wrapping_add(51712), &v518, 80);
												v541 = i0317259ba8ad839f(cx, fp.wrapping_add(43008), v518, v537, v487, v534);
												v542 = lo::<2, 4>(v541);
												v545 = v542;
												break 'b60;
											} else {
												v545 = splat(v57 as u32);
												break 'b60;
											}
										}
										'b73: {
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v515, 1, v473, bsl_r(v519, splat(0u32 as u32), v545));
											v550 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(5u32 as u32))));
											v552 = add64(splat64(v477 as u64), cat_w(v550, R([vdupq_n_u32(0); 2])));
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v550, 1, v473, bsl_r(v519, splat(0u32 as u32), splat(1u32 as u32)));
											v557 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(6u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v557, 1, v473, splat(0u32 as u32));
											v563 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(7u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v563, 1, v473, splat(0u32 as u32));
											if v520 {
												v568 = (((v204 as u64)) as *const u32).read_unaligned();
												v569 = ic615d51c72033cfa(cx, fp.wrapping_add(33280), v518, v78, v568);
												v570 = fla((fp as u64).wrapping_add(28160), 128);
												v572 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v170.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
												i89d77396d6ede807(cx, fp.wrapping_add(33280), v518, splat64(v78 as u64), splat64(v141 as u64), splat64(v200 as u64), splat64(v569 as u64), v170, v570, v199, splat(if false { u32::MAX } else { 0 }), orr_r(v572, add_r(v195, splat(1u32 as u32))));
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v578 = orr_r(v442, v473);
										v523 = v578;
										break 'b54;
									} else {
										v523 = v442;
										break 'b54;
									}
								}
								v524 = bic_r(v443, v523);
								v525 = any(&v524);
								if v525 {
									v580 = add_r(splat(5u32 as u32), v170);
									v584 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v92 as u64))) as *const u32, v580.0[r], v524.0[r])));
									v585 = i04d889b8c73699f7(cx, fp.wrapping_add(33280), v524, v78, v584);
									(v588, v589) = (v524, 0u32);
									'l69: loop {
										'b80: {
											v590 = any(&v588);
											if v590 {
												v597 = clt_r(splat(v589 as u32), v199);
												v598 = and_r(v588, v597);
												v599 = any(&v598);
												if v599 {
													v602 = ie264a3f461697243(cx, fp.wrapping_add(33280), v598, v78, v132, v135, v138, v141, v200, v144, v118, v194, v589);
													ia79a9d610da05e71(cx, fp.wrapping_add(33280), v598, v585, v195, splat(v589 as u32), v602);
													v604 = bic_r(v598, v523);
													v605 = any(&v604);
													if v605 {
														v608 = v589.wrapping_add(1u32);
														(v588, v589) = (v604, v608);
														continue 'l69;
													} else {
														break 'b80;
													}
												} else {
													break 'b80;
												}
											} else {
												break 'b80;
											}
										}
										'b85: {
											v592 = v227;
											v593 = and_r(v524, v592);
											v594 = any(&v593);
											if v594 {
												v614 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v458), splat(2u32 as u32))));
												v617 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v593, v614), 1);
												ia79a9d610da05e71(cx, fp.wrapping_add(33280), v593, v585, v195, v199, cat_w(sub_r(splat(4294967295u32 as u32), v617), R([vdupq_n_u32(0); 2])));
												break 'b85;
											} else {
												break 'b85;
											}
										}
										'b88: {
											v623 = v470;
											v625 = lda_u64_o(add64(v585, splat64(600u64 as u64)), v524);
											v630 = add64(v585, add64(v625, cat_w(mul_r(splat(4u32 as u32), v195), R([vdupq_n_u32(0); 2]))));
											v631 = v623;
											sta_u32_o(v630, v524, v631);
											i75a35d86f3212051(cx, fp.wrapping_add(34816), v524, v585, v195, v631);
											v634 = and_r(v524, v461);
											v635 = any(&v634);
											if v635 {
												v637 = (((v204 as u64)) as *const u32).read_unaligned();
												v638 = ic615d51c72033cfa(cx, fp.wrapping_add(33280), v634, v78, v637);
												v639 = fla((fp as u64).wrapping_add(28160), 128);
												v640 = (fp as u64).wrapping_add(33280);
												core::ptr::copy((v78 as u64) as *const u8, (v640 as u64) as *mut u8, 176);
												v645 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(2u32 as u32))));
												v648 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v634, v645), 1);
												v649 = i536c5232134c8483(cx, fp.wrapping_add(40960), v634, v640, v147, v458, v199, v648);
												v650 = cne_r(v649, splat(4294967295u32 as u32));
												v651 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v170.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
												i89d77396d6ede807(cx, fp.wrapping_add(33280), v634, splat64(v78 as u64), splat64(v141 as u64), splat64(v200 as u64), splat64(v638 as u64), v170, v639, v199, v650, orr_r(v651, add_r(v195, splat(1u32 as u32))));
												break 'b88;
											} else {
												break 'b88;
											}
										}
										v659 = and_r(v460, R(core::array::from_fn::<_, 2, _>(|r| vcgtq_s32(vreinterpretq_s32_u32(v470.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
										v660 = and_r(v524, v659);
										v661 = any(&v660);
										if v661 {
											v663 = (((v204 as u64)) as *const u32).read_unaligned();
											v664 = ic615d51c72033cfa(cx, fp.wrapping_add(33280), v660, v78, v663);
											v665 = (((v201 as u64)) as *const u32).read_unaligned();
											v666 = ic615d51c72033cfa(cx, fp.wrapping_add(33280), v660, v78, v665);
											v668 = (((v666.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
											i21b0412aef7db469(cx, fp.wrapping_add(33280), v660, splat64(v664 as u64), splat(v668 as u32), v170, v585, v195);
											return ;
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

/// `clif_f17_start`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ibb713840efbdcce7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	v0 = k;
	v8 = i26590a09f0aae2f2(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

