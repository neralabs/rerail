//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_encplan_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i291d1391ff2f15b8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u64;
	let mut v48: u32;
	let mut v54: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(14336);
		i0a97b5dd1487c527(cx, fp.wrapping_add(32768), v3, a0, a1, a2, true);
		v15 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v22);
		v24 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(32768), v3, v23, v19);
		v26 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v29);
		v32 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v32);
		v34 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (fp as u64).wrapping_add(28928);
		i720bb7f1bd7831ab(cx, fp.wrapping_add(32768), v3, v33, v12, v38);
		v41 = (fp as u64).wrapping_add(46592);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v46 = (((v34 as u64)) as *const u64).read_unaligned();
		v48 = (((v46.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v48 != 0u32)) {
			v54 = 0u32;
			break 'b3;
		} else {
			if ((v44 != 0u32)) {
				v54 = 1u32;
				break 'b3;
			} else {
				v54 = 0u32;
				break 'b3;
			}
		}
	}
	return v54;
}

/// `ch_insert_patterns`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2959ce477751cc8b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: bool, a3: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v10: R<1>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v53: R<1>;
	let mut v39: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v46: u32;
	let mut v50: u32;
	let mut v57: R<1>;
	let mut v61: bool;
	let mut v58: bool;
	let mut v63: bool;
	let mut v415: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v78: bool;
	let mut v81: bool;
	let mut v83: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v95: u32;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v104: u32;
	let mut v108: u32;
	let mut v109: u32;
	let mut v118: u32;
	let mut v116: R<1>;
	let mut v407: u32;
	let mut v129: u32;
	let mut v130: R<1>;
	let mut v131: u32;
	let mut v134: u32;
	let mut v138: u32;
	let mut v141: u64;
	let mut v142: u32;
	let mut v146: u32;
	let mut v150: u32;
	let mut v158: u32;
	let mut v179: R<1>;
	let mut v162: R<2>;
	let mut v166: u32;
	let mut v168: R<2>;
	let mut v169: u32;
	let mut v175: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v288: u32;
	let mut v289: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v291: bool;
	let mut v294: bool;
	let mut v193: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v399: u32;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: u32;
	let mut v211: u32;
	let mut v212: u32;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v221: R<1>;
	let mut v296: bool;
	let mut v299: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: u32;
	let mut v246: u32;
	let mut v247: bool;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v222: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v302: bool;
	let mut v305: bool;
	let mut v270: R<1>;
	let mut v307: bool;
	let mut v310: R<1>;
	let mut v316: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v319: R<1>;
	let mut v322: u32;
	let mut v323: bool;
	let mut v324: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v331: R<1>;
	let mut v344: u32;
	let mut v333: u32;
	let mut v334: u32;
	let mut v341: u32;
	let mut v393: R<1>;
	let mut v397: u32;
	let mut v353: u32;
	let mut v363: u32;
	let mut v387: bool;
	let mut v365: u32;
	let mut v390: R<1>;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v29 = (((a0.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < a1)) {
			(v36, v37) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v39 = 2560u32.wrapping_add(24u32.wrapping_mul(v36));
					v41 = a0.wrapping_add(((v39 as u64)));
					v42 = (((v41 as u64)) as *const u32).read_unaligned();
					v46 = (((a0.wrapping_add(((v39.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v50 = (((a0.wrapping_add(((v39.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v50 != 0u32)) {
						v57 = v37;
						break 'b7;
					} else {
						v61 = any(&v4);
						if v61 {
							'b16: {
								v63 = (v46 > 0u32);
								if v63 {
									v66 = (((v41 as u64)) as *const u32).read_unaligned();
									v71 = (((a0.wrapping_add(((v33.wrapping_add(4u32.wrapping_mul(v66)) as u64))) as u64)) as *const u32).read_unaligned();
									v72 = if1a3158b9d88b35e(cx, fp.wrapping_add(10752), v4, a0, v71);
									v76 = (((a0.wrapping_add(((v72.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v78 = (((v76 & 16777216u32)) != 0u32);
									v81 = v78;
									break 'b16;
								} else {
									v81 = v63;
									break 'b16;
								}
							}
							'b21: {
								if v63 {
									v83 = (((v41 as u64)) as *const u32).read_unaligned();
									v88 = (((a0.wrapping_add(((v33.wrapping_add(4u32.wrapping_mul(v83)) as u64))) as u64)) as *const u32).read_unaligned();
									v92 = (((a0.wrapping_add(((v88.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v95 = v92;
									break 'b21;
								} else {
									v95 = 0u32;
									break 'b21;
								}
							}
							if v61 {
								if ((0u32 < v46)) {
									(v97, v98) = (0u32, v37);
									'l26: loop {
										'b32: {
											'b31: {
												v104 = (((a0.wrapping_add(((v33.wrapping_add(4u32.wrapping_mul(v42.wrapping_add(v97))) as u64))) as u64)) as *const u32).read_unaligned();
												v108 = (((a0.wrapping_add(((v104.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
												v109 = v104.wrapping_add(48u32);
												if v81 {
													v118 = ib831c29f126a112d(cx, fp.wrapping_add(9216), v4, a0, v104);
													if ((v118 == 3u32)) {
														v116 = v98;
														break 'b32;
													} else {
														break 'b31;
													}
												} else {
													break 'b31;
												}
											}
											if v61 {
												i77bad5b9ab9e6e4f(cx, fp.wrapping_add(9216), v4, a0, a1, v33, v95, v104, a2, a3);
												i26ebb48e3b1737c3(cx, fp.wrapping_add(9216), v4, a0, v104);
												if v61 {
													if ((0u32 < v108)) {
														(v129, v130, v131) = (v109, v98, 0u32);
														'l45: loop {
															'b50: {
																v134 = (((a0.wrapping_add(((v129 as u64))) as u64)) as *const u32).read_unaligned();
																v138 = (((a0.wrapping_add(((v129.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																v141 = a0.wrapping_add(((v129.wrapping_add(8u32) as u64)));
																v142 = (((v141 as u64)) as *const u32).read_unaligned();
																v146 = (((a0.wrapping_add(((v129.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																v150 = (((a0.wrapping_add(((v129.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																if ((v134 == 2u32)) {
																	v158 = (v146 & 33423360u32);
																	if ((v158 != 0u32)) {
																		v162 = fla((fp as u64).wrapping_add(6656), 4);
																		v166 = (((a0.wrapping_add(((v129.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																		{ let v: R<1> = splat(v166 as u32); for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(6656)) as *mut u32).add(8 * r), v.0[r], v4.0[r]); } }
																		v168 = fla((fp as u64).wrapping_add(6912), 4);
																		v169 = (((v141 as u64)) as *const u32).read_unaligned();
																		{ let v: R<1> = splat(v129.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v169)))) as u32); for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(6912)) as *mut u32).add(8 * r), v.0[r], v4.0[r]); } }
																		v175 = fla((fp as u64).wrapping_add(7168), 4);
																		{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(7168)) as *mut u32).add(8 * r), v.0[r], v4.0[r]); } }
																		(v181, v182, v183) = (v4, v130, v10);
																		'l51: loop {
																			v184 = any(&v181);
																			if v184 {
																				v186 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)) as *const u32).add(8 * r))));
																				v188 = clt_r(v186, splat(8u32 as u32));
																				v189 = and_r(v181, v188);
																				v190 = any(&v189);
																				if v190 {
																					'b72: {
																						v193 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)) as *const u32).add(8 * r))));
																						v198 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(splat(v146 as u32).0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(add_r(splat(17u32 as u32), v193).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																						v199 = and_r(v189, v198);
																						v200 = any(&v199);
																						if v200 {
																							'b76: {
																								v203 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(6912)) as *const u32).add(8 * r))));
																								v204 = add_r(v203, splat(28u32 as u32));
																								v207 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v199, v204), 1);
																								v208 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(6912)) as *const u32).add(8 * r))));
																								v209 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(6656)) as *const u32).add(8 * r))));
																								v210 = (((fp as u64).wrapping_add(6912).wrapping_add(first(&v199) as u64 * 4)) as *const u32).read_unaligned();
																								v211 = (((fp as u64).wrapping_add(6656).wrapping_add(first(&v199) as u64 * 4)) as *const u32).read_unaligned();
																								v212 = i11e95ec8f1589f33(cx, fp.wrapping_add(9216), v199, a0, v210, v211, 1u32);
																								v214 = and_r(v207, splat(((!v212)) as u32));
																								v215 = cne_r(v214, splat(0u32 as u32));
																								v216 = v215;
																								v217 = and_r(v199, v216);
																								v218 = any(&v217);
																								if v218 {
																									v233 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(6912)) as *const u32).add(8 * r))));
																									v234 = add_r(v233, splat(4u32 as u32));
																									v237 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v217, v234), 1);
																									v238 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(6912)) as *const u32).add(8 * r))));
																									v239 = add_r(v238, splat(8u32 as u32));
																									v242 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v217, v239), 1);
																									v244 = orr_r(v242, R(core::array::from_fn(|r| vshlq_u32(v214.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																									v245 = (words1(v237)[first(&v217) & 7] as u32);
																									v246 = (words1(v244)[first(&v217) & 7] as u32);
																									v247 = i49853207d3e41fe8(cx, fp.wrapping_add(9216), v217, a0, v29, v31, v245, v246);
																									v248 = bsl_r(v217, splat(if v247 { u32::MAX } else { 0 }), v215);
																									v251 = v248;
																									break 'b76;
																								} else {
																									v251 = v215;
																									break 'b76;
																								}
																							}
																							v252 = v251;
																							v253 = and_r(v199, v252);
																							v255 = bsl_r(v253, add_r(v182, splat(1u32 as u32)), v182);
																							v221 = v255;
																							break 'b72;
																						} else {
																							v221 = v182;
																							break 'b72;
																						}
																					}
																					'b81: {
																						v222 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)) as *const u32).add(8 * r))));
																						v227 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(splat(v158 as u32).0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(add_r(add_r(splat(17u32 as u32), v222), splat(1u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(0u32 as u32));
																						v228 = and_r(v189, v227);
																						v229 = orr_r(v183, v228);
																						v230 = bic_r(v189, v229);
																						v231 = any(&v230);
																						if v231 {
																							v257 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(6912)) as *const u32).add(8 * r))));
																							v258 = add_r(v257, splat(8u32 as u32));
																							v261 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v230, v258), 1);
																							{ let v: R<1> = add_r(v257, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v261)))); for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(6912)) as *mut u32).add(8 * r), v.0[r], v230.0[r]); } }
																							break 'b81;
																						} else {
																							break 'b81;
																						}
																					}
																					if v231 {
																						v270 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)) as *const u32).add(8 * r))));
																						{ let v: R<1> = add_r(v270, splat(1u32 as u32)); for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(7168)) as *mut u32).add(8 * r), v.0[r], v230.0[r]); } }
																						(v181, v182, v183) = (v230, v221, v229);
																						continue 'l51;
																					} else {
																						v179 = v221;
																						break 'b50;
																					}
																				} else {
																					v179 = v182;
																					break 'b50;
																				}
																			} else {
																				v179 = v182;
																				break 'b50;
																			}
																		}
																	} else {
																		v179 = v130;
																		break 'b50;
																	}
																} else {
																	v179 = v130;
																	break 'b50;
																}
															}
															'b58: {
																if v61 {
																	'b61: {
																		v275 = fla((fp as u64).wrapping_add(6656), 4);
																		v276 = fla((fp as u64).wrapping_add(6912), 4);
																		v277 = fla((fp as u64).wrapping_add(7168), 4);
																		v278 = i2029b73ac1f7e4e5(cx, fp.wrapping_add(9216), v4, splat64(a0 as u64), splat(v129 as u32), v275, v276, v277);
																		v279 = v278;
																		v280 = and_r(v4, v279);
																		v281 = bic_r(v4, v279);
																		v282 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)) as *const u32).add(8 * r))));
																		v284 = bsl_r(v281, splat(0u32 as u32), add_r(v282, splat(1u32 as u32)));
																		v285 = (v134 != 5u32);
																		if v285 {
																			v291 = (v134 != 7u32);
																			v294 = v291;
																			break 'b61;
																		} else {
																			v294 = v285;
																			break 'b61;
																		}
																	}
																	'b73: {
																		if v294 {
																			v296 = (v134 != 9u32);
																			v299 = v296;
																			break 'b73;
																		} else {
																			v299 = v294;
																			break 'b73;
																		}
																	}
																	'b82: {
																		if v299 {
																			v302 = (((v146 & 255u32)) == 255u32);
																			v305 = v302;
																			break 'b82;
																		} else {
																			v305 = v299;
																			break 'b82;
																		}
																	}
																	'b89: {
																		if v305 {
																			v307 = (v150 != 0u32);
																			if v307 {
																				v310 = splat(if v307 { u32::MAX } else { 0 });
																				break 'b89;
																			} else {
																				v316 = cne_r(v284, splat(0u32 as u32));
																				v310 = v316;
																				break 'b89;
																			}
																		} else {
																			v310 = splat(if v305 { u32::MAX } else { 0 });
																			break 'b89;
																		}
																	}
																	'b92: {
																		v311 = v310;
																		v312 = and_r(v4, v311);
																		v313 = any(&v312);
																		if v313 {
																			v319 = orr_r(splat(v142 as u32), R(core::array::from_fn(|r| vshlq_u32(v284.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																			v322 = (words1(orr_r(v319, splat(v150.wrapping_shl(16u32 as u32) as u32)))[first(&v312) & 7] as u32);
																			v323 = i49853207d3e41fe8(cx, fp.wrapping_add(9216), v312, a0, v29, v31, v138, v322);
																			v324 = bsl_r(v312, splat(if v323 { u32::MAX } else { 0 }), v310);
																			v327 = v324;
																			break 'b92;
																		} else {
																			v327 = v310;
																			break 'b92;
																		}
																	}
																	'b97: {
																		v328 = v327;
																		v329 = and_r(v4, v328);
																		v331 = bsl_r(v329, add_r(v179, splat(1u32 as u32)), v179);
																		if v61 {
																			if ((0u32 < v142)) {
																				(v333, v334) = (0u32, 0u32);
																				'l98: loop {
																					'b111: {
																						'b106: {
																							v341 = (((a0.wrapping_add(((v129.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v333)))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v341 == 1u32)) {
																								break 'b106;
																							} else {
																								if ((v341 == 4u32)) {
																									break 'b106;
																								} else {
																									if ((v341 == 5u32)) {
																										break 'b106;
																									} else {
																										v363 = v334;
																										break 'b111;
																									}
																								}
																							}
																						}
																						v353 = (v334 | 1u32.wrapping_shl(v333 as u32));
																						v363 = v353;
																						break 'b111;
																					}
																					if v61 {
																						v365 = v333.wrapping_add(1u32);
																						if v61 {
																							if ((v365 < v142)) {
																								(v333, v334) = (v365, v363);
																								continue 'l98;
																							} else {
																								v344 = v363;
																								break 'b97;
																							}
																						} else {
																							v344 = v363;
																							break 'b97;
																						}
																					} else {
																						v344 = v363;
																						break 'b97;
																					}
																				}
																			} else {
																				v344 = 0u32;
																				break 'b97;
																			}
																		} else {
																			v344 = 0u32;
																			break 'b97;
																		}
																	}
																	'b105: {
																		if ((v134 == 1u32)) {
																			if ((((v146.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
																				if ((((v146 & 255u32)) == 255u32)) {
																					if ((v344 != 0u32)) {
																						v387 = i49853207d3e41fe8(cx, fp.wrapping_add(9216), v4, a0, v29, v31, v138, ((v142 | v344.wrapping_shl(16u32 as u32))));
																						if v387 {
																							v390 = add_r(v331, splat(1u32 as u32));
																							v393 = v390;
																							break 'b105;
																						} else {
																							v393 = v331;
																							break 'b105;
																						}
																					} else {
																						v393 = v331;
																						break 'b105;
																					}
																				} else {
																					v393 = v331;
																					break 'b105;
																				}
																			} else {
																				v393 = v331;
																				break 'b105;
																			}
																		} else {
																			v393 = v331;
																			break 'b105;
																		}
																	}
																	v397 = v129.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v142))));
																	(v288, v289) = (v397, v393);
																	break 'b58;
																} else {
																	(v288, v289) = (v129, v179);
																	break 'b58;
																}
															}
															if v61 {
																v399 = v131.wrapping_add(1u32);
																if v61 {
																	if ((v399 < v108)) {
																		(v129, v130, v131) = (v288, v289, v399);
																		continue 'l45;
																	} else {
																		v116 = v289;
																		break 'b32;
																	}
																} else {
																	v116 = v289;
																	break 'b32;
																}
															} else {
																v116 = v289;
																break 'b32;
															}
														}
													} else {
														v116 = v98;
														break 'b32;
													}
												} else {
													v116 = v98;
													break 'b32;
												}
											} else {
												v116 = v98;
												break 'b32;
											}
										}
										if v61 {
											v407 = v97.wrapping_add(1u32);
											if v61 {
												if ((v407 < v46)) {
													(v97, v98) = (v407, v116);
													continue 'l26;
												} else {
													v57 = v116;
													break 'b7;
												}
											} else {
												v57 = v116;
												break 'b7;
											}
										} else {
											v57 = v116;
											break 'b7;
										}
									}
								} else {
									v57 = v37;
									break 'b7;
								}
							} else {
								v57 = v37;
								break 'b7;
							}
						} else {
							v57 = v37;
							break 'b7;
						}
					}
				}
				v58 = any(&v4);
				if v58 {
					v415 = v36.wrapping_add(1u32);
					if v58 {
						if ((v415 < a1)) {
							(v36, v37) = (v415, v57);
							continue 'l3;
						} else {
							v53 = v57;
							break 'b4;
						}
					} else {
						v53 = v57;
						break 'b4;
					}
				} else {
					v53 = v57;
					break 'b4;
				}
			}
		} else {
			v53 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v53;
}

/// `consolidate_ixplaces_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i295e3b9da37a8eab(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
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
	let mut v67: u32;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u32;
	let mut v55: u64;
	let mut v59: u32;
	let mut v60: u32;
	let mut v62: u64;
	let mut v64: u32;
	let mut v65: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(7424);
		v11 = (fp as u64).wrapping_add(14336);
		i0a97b5dd1487c527(cx, fp.wrapping_add(34304), v2, a0, a1, a2, true);
		v13 = (fp as u64).wrapping_add(54272);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		core::ptr::copy((v11 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v17 = (((v11.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = (fp as u64).wrapping_add(21248);
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = i3da52405010071fc(cx, fp.wrapping_add(34304), v2, a0, v20);
		v22 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(34304), v2, v21, v17);
		v24 = (fp as u64).wrapping_add(37376);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
		v27 = (((v19 as u64)) as *const u32).read_unaligned();
		v28 = i3da52405010071fc(cx, fp.wrapping_add(34304), v2, a0, v27);
		v29 = (fp as u64).wrapping_add(25600);
		v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v32 = i3da52405010071fc(cx, fp.wrapping_add(34304), v2, a0, v31);
		v33 = (fp as u64).wrapping_add(34304);
		core::ptr::copy((v18 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v38 = (fp as u64).wrapping_add(28928);
		i720bb7f1bd7831ab(cx, fp.wrapping_add(34304), v2, v32, v10, v37);
		v40 = (fp as u64).wrapping_add(48128);
		core::ptr::copy((v40 as u64) as *const u8, (v38 as u64) as *mut u8, 104);
		core::ptr::copy((v38 as u64) as *const u8, (v29 as u64) as *mut u8, 104);
		core::ptr::copy((v18 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v44 = (((v33 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v67 = 0u32;
			break 'b3;
		} else {
			v50 = (fp as u64).wrapping_add(32256);
			ib8c89704dc27da0b(cx, fp.wrapping_add(34304), v2, v10);
			v52 = (fp as u64).wrapping_add(44032);
			core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 20);
			v54 = (((v50 as u64)) as *const u32).read_unaligned();
			v55 = (fp as u64).wrapping_add(33024);
			ib8c89704dc27da0b(cx, fp.wrapping_add(34304), v2, v10);
			core::ptr::copy((v52 as u64) as *const u8, (v55 as u64) as *mut u8, 20);
			v59 = (((v55.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v60 = v54.wrapping_add(v59);
			core::ptr::copy((v18 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
			v62 = (((v33 as u64)) as *const u64).read_unaligned();
			v64 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v65 = v60.wrapping_mul(v64);
			v67 = v65;
			break 'b3;
		}
	}
	return v67;
}

/// `k0_pass_place_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i296d711e15c9052b(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i3ce497778a6c5ea2(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `merge_places_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i298f41b91a9e7e7e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v7: R<1>;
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
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v128: R<2>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	v7 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(64000), v7);
	v59 = (fp as u64).wrapping_add(80896);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i1589d6829c219f01(cx, fp.wrapping_add(64000), v7, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i31c96e1c255d59d3(cx, fp.wrapping_add(64000), v7, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v7, v103);
			v105 = bic_r(v7, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = fla((fp as u64).wrapping_add(19968), 216);
					v109 = fla((fp as u64).wrapping_add(26880), 216);
					i6a5ae260fc68c8cd(cx, fp.wrapping_add(64000), v105, v56, v70, v73, false);
					v111 = fla((fp as u64).wrapping_add(83968), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(83968), &v105, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v105, 216);
					v115 = ld_u64(((fp as u64).wrapping_add(26880).wrapping_add(184u64)) as *const u8, iota(0), 216);
					v117 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v118 = fla((fp as u64).wrapping_add(33792), 64);
					v119 = v70.wrapping_add(4u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = i3da52405010071fc(cx, fp.wrapping_add(64000), v105, v56, v120);
					v122 = fla((fp as u64).wrapping_add(35840), 64);
					i111923976bd307b7(cx, fp.wrapping_add(64000), v105, v121, v117);
					v124 = fla((fp as u64).wrapping_add(67072), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(67072), &v105, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v105, 64);
					v128 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v129 = (((v119 as u64)) as *const u32).read_unaligned();
					v130 = i3da52405010071fc(cx, fp.wrapping_add(64000), v105, v56, v129);
					v131 = fla((fp as u64).wrapping_add(38144), 104);
					v133 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v134 = i3da52405010071fc(cx, fp.wrapping_add(64000), v105, v56, v133);
					v135 = fla((fp as u64).wrapping_add(64000), 64);
					cpyb((fp as u64).wrapping_add(64000), (fp as u64).wrapping_add(33792), &v105, 64);
					v137 = ld_u64(((fp as u64).wrapping_add(64000)) as *const u8, iota(0), 64);
					v139 = lda_u32_o(add64(v137, splat64(4u64 as u64)), v105);
					v140 = fla((fp as u64).wrapping_add(41472), 104);
					i0205f81ee3628ea9(cx, fp.wrapping_add(64000), v105, splat64(v134 as u64), v108, v139);
					v142 = fla((fp as u64).wrapping_add(77824), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(77824), &v105, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v105, 104);
					v146 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v148 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v150 = lda_u32_o(add64(v128, splat64(36u64 as u64)), v105);
					v152 = cne_r(v150, splat(0u32 as u32));
					v153 = bic_r(v105, v152);
					v154 = bsl_r(v153, v146, v148);
					v155 = fla((fp as u64).wrapping_add(45056), 288);
					v156 = fla((fp as u64).wrapping_add(54272), 288);
					i933f40d76fd0a17c(cx, fp.wrapping_add(64000), v105, v108, splat64(v130 as u64));
					v158 = fla((fp as u64).wrapping_add(89088), 288);
					cpyb((fp as u64).wrapping_add(54272), (fp as u64).wrapping_add(89088), &v105, 288);
					cpyb((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(54272), &v105, 288);
					v162 = ld_u32(((fp as u64).wrapping_add(54272).wrapping_add(0u64)) as *const u8, iota(0), 288);
					v164 = ld_u32(((fp as u64).wrapping_add(54272).wrapping_add(32u64)) as *const u8, iota(0), 288);
					v165 = ia19822c13d985bf6(cx, fp.wrapping_add(64000), v105, v115);
					cpyb((fp as u64).wrapping_add(64000), (fp as u64).wrapping_add(33792), &v105, 64);
					v167 = ld_u64(((fp as u64).wrapping_add(64000)) as *const u8, iota(0), 64);
					v169 = lda_u32_o(add64(v167, splat64(4u64 as u64)), v105);
					v172 = clt_r(v96, mul_r(v165, v169));
					v173 = and_r(v105, v172);
					v174 = any(&v173);
					if v174 {
						i4ee536123f00bcd1(cx, fp.wrapping_add(64000), v173, v108, splat64(v130 as u64), v155, v96);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					cpyb((fp as u64).wrapping_add(64000), (fp as u64).wrapping_add(33792), &v105, 64);
					v181 = ld_u64(((fp as u64).wrapping_add(64000)) as *const u8, iota(0), 64);
					v183 = lda_u32_o(add64(v181, splat64(0u64 as u64)), v105);
					v185 = clt_r(v96, v183);
					v186 = and_r(v105, v185);
					v187 = any(&v186);
					if v187 {
						ie01e1bd9f87aeac8(cx, fp.wrapping_add(64000), v186, v108, v118, splat64(v130 as u64), v96);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v195 = clt_r(v96, mul_r(v162, add_r(v164, splat(1u32 as u32))));
				v196 = and_r(v105, v195);
				v197 = any(&v196);
				if v197 {
					i8017c045307cbef7(cx, fp.wrapping_add(64000), v196, splat64(v130 as u64), v131, v155, v154, v96);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29dc4b77cafe65ea(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: i64;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), splat64(v13 as u64));
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<1, 2>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words1(v29)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(a3)[last(&v0)] as u32));
	return ;
}

/// `consolidate_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29f3a9e67e5e28e4(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ibfb39ec05858de39(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `replace_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a05db7d20d7c22c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i11d1864a4a0ab841(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_source_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a4e1ea3cdf9b333(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i080cb04fe89725a0(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `delta_batch_out`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a50cb5cf3b9012d(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<1>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i62e6ec39c651dc13(cx, fp.wrapping_add(1536), v1, v40);
	return;
}

/// `work_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2aad52c6f8475174(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) {
	let mut v1: R<1>;
	let mut v23: u32;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u32;
	let mut v33: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v44: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v53: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v67: u32;
	let mut v68: u64;
	v1 = k;
	v23 = (!63u32);
	v26 = a0.wrapping_add(((((623u32 & v23)) as u64)));
	v29 = a1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	v30 = 4u32.wrapping_mul(a1);
	v33 = (64u32.wrapping_add(v30).wrapping_add(63u32) & v23);
	v36 = (v33.wrapping_add(v30).wrapping_add(63u32) & v23);
	v39 = (v36.wrapping_add(v30).wrapping_add(63u32) & v23);
	v41 = 4u32.wrapping_mul(v29.wrapping_add(1u32));
	v44 = (v39.wrapping_add(v41).wrapping_add(63u32) & v23);
	v47 = (v44.wrapping_add(v41).wrapping_add(63u32) & v23);
	v50 = (v47.wrapping_add(v30).wrapping_add(63u32) & v23);
	v53 = (v50.wrapping_add(v30).wrapping_add(63u32) & v23);
	v56 = (v53.wrapping_add(v30).wrapping_add(63u32) & v23);
	v58 = 4u32.wrapping_mul(a1.wrapping_add(1u32));
	v61 = (v56.wrapping_add(v58).wrapping_add(63u32) & v23);
	v64 = (v61.wrapping_add(v30).wrapping_add(63u32) & v23);
	v67 = (v64.wrapping_add(v58).wrapping_add(63u32) & v23);
	v68 = (fp as u64).wrapping_add(3072);
	(((v68.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v26);
	(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v68.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(v29);
	(((v68.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(64u32);
	(((v68.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v33);
	(((v68.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v36);
	(((v68.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(v39);
	(((v68.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v44);
	(((v68.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(v47);
	(((v68.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v50);
	(((v68.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v53);
	(((v68.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v56);
	(((v68.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v61);
	(((v68.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v64);
	(((v68.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v67);
	return ;
}

