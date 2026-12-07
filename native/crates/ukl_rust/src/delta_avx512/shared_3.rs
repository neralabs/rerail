//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `po_group_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06fcbff178fcbe11(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v34: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v252: u64;
	let mut v40: R<2>;
	let mut v253: u64;
	let mut v42: R<2>;
	let mut v254: u64;
	let mut v44: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v62: R<1>;
	let mut v56: u64;
	let mut v60: R<1>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v250: R<2>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v115: R<1>;
	let mut v116: u32;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v225: u32;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v120: R<1>;
	let mut v135: R<2>;
	let mut v137: u64;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v173: R<1>;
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
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v200: R<2>;
	let mut v255: u64;
	let mut v202: R<2>;
	let mut v257: u64;
	let mut v204: R<2>;
	let mut v256: u64;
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
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v170: u32;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v18 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1 as u64)) as *const u64).read_unaligned();
		v20 = i919c847646d62927(cx, fp.wrapping_add(16896), v4, a0, a1, a2);
		v21 = ib9b9129e82b48c46(cx, fp.wrapping_add(16896), v4, a0, a1, a2);
		v22 = v21;
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			'b8: {
				v29 = orr_r(a3, splat64(1u64.wrapping_shl(((a2 as u64)) as u32) as u64));
				if v25 {
					if ((0u32 < v18)) {
						(v34, v35, v36, v37) = (0u32, a4, splat64(0u64 as u64), splat(0u32 as u32));
						'l9: loop {
							'b16: {
								v38 = fla((fp as u64).wrapping_add(13312), 4);
								v252 = (fp as u64).wrapping_add(13312);
								{ let v = splat(4294967295u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v24, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v40 = fla((fp as u64).wrapping_add(13568), 4);
								v253 = (fp as u64).wrapping_add(13568);
								{ let v = splat(4294967295u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v24, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v42 = fla((fp as u64).wrapping_add(13824), 4);
								v254 = (fp as u64).wrapping_add(13824);
								{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v24, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v44 = (v34 == a2);
								if v44 {
									v62 = splat(if v44 { u32::MAX } else { 0 });
									break 'b16;
								} else {
									v56 = (v34 as u64);
									v60 = bsl_r(v24, ne64(and_r(shr64(a3, (v56 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)), splat(if v44 { u32::MAX } else { 0 }));
									v62 = v60;
									break 'b16;
								}
							}
							'b20: {
								v63 = v62;
								v64 = bic_r(v24, v63);
								v65 = any(&v64);
								if v65 {
									v67 = i210a8ea556a21f98(cx, fp.wrapping_add(16896), v64, a0, a1, v34);
									v69 = bsl_r(v64, ceq_r(v67, R([vdupq_n_u32(0); 1])), v62);
									v72 = v69;
									break 'b20;
								} else {
									v72 = v62;
									break 'b20;
								}
							}
							'b23: {
								v73 = v72;
								v74 = bic_r(v24, v73);
								v75 = any(&v74);
								if v75 {
									v77 = ib9b9129e82b48c46(cx, fp.wrapping_add(16896), v74, a0, a1, v34);
									v78 = bsl_r(v74, v77, v72);
									v81 = v78;
									break 'b23;
								} else {
									v81 = v72;
									break 'b23;
								}
							}
							'b26: {
								v82 = v81;
								v83 = bic_r(v24, v82);
								v84 = any(&v83);
								if v84 {
									v86 = i3f37a08fbf9936a0(cx, fp.wrapping_add(16896), v83, splat64(a0 as u64), splat64(a1 as u64), splat(v34 as u32), v252, v253);
									v88 = bsl_r(v83, ceq_r(v86, splat(4294967295u32 as u32)), v81);
									v91 = v88;
									break 'b26;
								} else {
									v91 = v81;
									break 'b26;
								}
							}
							'b31: {
								v92 = v91;
								v93 = and_r(v24, v92);
								v94 = bic_r(v24, v93);
								v95 = bic_r(v94, v23);
								v96 = any(&v95);
								if v96 {
									v98 = ic154fcf1c32b9e62(cx, fp.wrapping_add(16896), v95, splat64(a0 as u64), splat64(a1 as u64), splat(v34 as u32), v29, v254);
									v99 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v101 = ceq_r(v99, splat(0u32 as u32));
									v102 = and_r(v95, v101);
									v103 = orr_r(v93, v102);
									v104 = bic_r(v95, v103);
									v105 = bic_r(v104, v23);
									v106 = any(&v105);
									if v106 {
										(v115, v116, v117) = (v105, 0u32, splat(0u32 as u32));
										'l32: loop {
											'b41: {
												v118 = any(&v115);
												if v118 {
													v130 = clt_r(splat(v116 as u32), v20);
													v131 = and_r(v115, v130);
													v132 = any(&v131);
													if v132 {
														'b48: {
															v135 = fla((fp as u64).wrapping_add(14592), 8);
															{ let o = ld64n((fp as u64).wrapping_add(14592) as u64); st64n((fp as u64).wrapping_add(14592) as u64, bsl_w(v131, splat64((0i64 as i64) as u64), o)); }
															v137 = a1.wrapping_add(72u64);
															v138 = ia7f7f3ff576571a6(cx, fp.wrapping_add(29184), v131, a0, v19, v137, a2);
															v139 = i8d6bb0f22ee2672e(cx, fp.wrapping_add(29184), v131, splat64(a0 as u64), splat64(v19 as u64), splat64(v137 as u64), v138, splat(v116 as u32), v135);
															v140 = ceq_r(v139, splat(1u32 as u32));
															v141 = v140;
															v142 = and_r(v131, v141);
															v143 = any(&v142);
															if v143 {
																v146 = ld64n((fp as u64).wrapping_add(14592) as u64);
																v147 = i946c486fd7ad600e(cx, fp.wrapping_add(16896), v142, a0, a1, v146, a3);
																v149 = bsl_r(v142, ceq_r(v147, R([vdupq_n_u32(0); 1])), v140);
																v152 = v149;
																break 'b48;
															} else {
																v152 = v140;
																break 'b48;
															}
														}
														'b55: {
															v153 = v152;
															v154 = and_r(v131, v153);
															v155 = any(&v154);
															if v155 {
																v157 = ld64n((fp as u64).wrapping_add(14592) as u64);
																v158 = ifc0461661a8169da(cx, fp.wrapping_add(16896), v154, a0, a1, v34, v157);
																v160 = bsl_r(v154, ceq_r(v158, R([vdupq_n_u32(0); 1])), v152);
																v163 = v160;
																break 'b55;
															} else {
																v163 = v152;
																break 'b55;
															}
														}
														v164 = v163;
														v165 = and_r(v131, v164);
														v166 = bsl_r(v165, splat(1u32 as u32), v117);
														v167 = bic_r(v131, v23);
														v168 = any(&v167);
														if v168 {
															v170 = v116.wrapping_add(1u32);
															(v115, v116, v117) = (v167, v170, v166);
															continue 'l32;
														} else {
															v120 = v166;
															break 'b41;
														}
													} else {
														v120 = v117;
														break 'b41;
													}
												} else {
													v120 = v117;
													break 'b41;
												}
											}
											v122 = cne_r(v120, splat(0u32 as u32));
											v123 = and_r(v105, v122);
											v124 = orr_r(v103, v123);
											v125 = bic_r(v105, v124);
											v126 = bic_r(v125, v23);
											v127 = any(&v126);
											if v127 {
												v173 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(16 * r)) }]);
												v175 = cne_r(v173, splat(4294967295u32 as u32));
												v176 = and_r(v126, v175);
												v177 = bic_r(v126, v175);
												v178 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(16 * r)) }]);
												v179 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(16 * r)) }]);
												v180 = bsl_r(v177, v179, v178);
												v182 = ceq_r(v180, splat(4294967295u32 as u32));
												v183 = and_r(v126, v182);
												v184 = orr_r(v124, v183);
												v185 = bic_r(v126, v184);
												v186 = bic_r(v185, v23);
												v187 = any(&v186);
												if v187 {
													v190 = ic154fcf1c32b9e62(cx, fp.wrapping_add(16896), v186, splat64(a0 as u64), splat64(a1 as u64), splat(v34 as u32), a3, v254);
													v192 = ceq_r(v190, splat(0u32 as u32));
													v193 = and_r(v186, v192);
													v194 = orr_r(v184, v193);
													v195 = bic_r(v186, v194);
													v196 = bic_r(v195, v23);
													v197 = any(&v196);
													if v197 {
														v200 = fla((fp as u64).wrapping_add(14848), 4);
														v255 = (fp as u64).wrapping_add(14848);
														{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v196, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
														v202 = fla((fp as u64).wrapping_add(15104), 4);
														v257 = (fp as u64).wrapping_add(15104);
														{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v196, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
														v204 = fla((fp as u64).wrapping_add(15360), 4);
														v256 = (fp as u64).wrapping_add(15360);
														{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v196, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v196, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
														v206 = i919c847646d62927(cx, fp.wrapping_add(16896), v196, a0, a1, v34);
														v207 = i97cfe6bd96584a40(cx, fp.wrapping_add(16896), v196, v206, v190, v255);
														v208 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(16 * r)) }]);
														v209 = i0c181372a7eac959(cx, fp.wrapping_add(16896), v196, splat64(a0 as u64), v180, v207, v208, v256);
														v210 = ib1b57f38cd41e04a(cx, fp.wrapping_add(16896), v196, a0, v180, 0u64, 0u32);
														v211 = i486bf61a5bdc312f(cx, fp.wrapping_add(16896), v196, splat64(a0 as u64), splat64(a1 as u64), splat(v34 as u32), v180, v190, v210, v257);
														v213 = lt64(v211, v35);
														v214 = and_r(v196, v213);
														v215 = bsl_w(v214, v211, v35);
														v216 = add64(v36, v209);
														v218 = lt64(v216, v36);
														v219 = bic_r(v196, v218);
														v221 = bsl_w(v196, bsl_w(v219, v216, splat64(18446744073709551615u64 as u64)), v36);
														v222 = bsl_r(v196, splat(1u32 as u32), v37);
														(v109, v110, v111) = (v215, v221, v222);
														break 'b31;
													} else {
														(v109, v110, v111) = (v35, v36, v37);
														break 'b31;
													}
												} else {
													(v109, v110, v111) = (v35, v36, v37);
													break 'b31;
												}
											} else {
												(v109, v110, v111) = (v35, v36, v37);
												break 'b31;
											}
										}
									} else {
										(v109, v110, v111) = (v35, v36, v37);
										break 'b31;
									}
								} else {
									(v109, v110, v111) = (v35, v36, v37);
									break 'b31;
								}
							}
							if v25 {
								v225 = v34.wrapping_add(1u32);
								if v25 {
									if ((v225 < v18)) {
										(v34, v35, v36, v37) = (v225, v109, v110, v111);
										continue 'l9;
									} else {
										(v46, v47, v48) = (v111, v109, v110);
										break 'b8;
									}
								} else {
									(v46, v47, v48) = (v111, v109, v110);
									break 'b8;
								}
							} else {
								(v46, v47, v48) = (v111, v109, v110);
								break 'b8;
							}
						}
					} else {
						(v46, v47, v48) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
						break 'b8;
					}
				} else {
					(v46, v47, v48) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
					break 'b8;
				}
			}
			if v25 {
				'b17: {
					v234 = cne_r(v46, splat(0u32 as u32));
					v235 = and_r(v24, v234);
					v236 = bic_r(v24, v234);
					v237 = any(&v235);
					if v237 {
						v240 = i50800e5a39d5359d(cx, fp.wrapping_add(16896), v235, v48, 65536u64);
						v241 = add64(v47, v240);
						v243 = lt64(v241, v47);
						v244 = bic_r(v235, v243);
						v245 = bsl_w(v244, v241, splat64(18446744073709551615u64 as u64));
						v248 = v245;
						break 'b17;
					} else {
						v248 = splat64(v12 as u64);
						break 'b17;
					}
				}
				v250 = bsl_w(v24, bsl_w(v236, splat64(18446744073709551615u64 as u64), v248), splat64(18446744073709551615u64 as u64));
				v32 = v250;
				break 'b5;
			} else {
				v32 = splat64(18446744073709551615u64 as u64);
				break 'b5;
			}
		} else {
			v32 = splat64(18446744073709551615u64 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0793a71a2c128e7e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v41: R<1>;
	let mut v94: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v105: u64;
	let mut v106: u32;
	let mut v110: u32;
	let mut v114: u64;
	let mut v117: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: bool;
	let mut v135: bool;
	let mut v132: u32;
	let mut v133: bool;
	let mut v140: R<1>;
	let mut v145: u32;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v152: u64;
	let mut v153: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v192: u32;
	let mut v193: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v224: u32;
	let mut v225: u64;
	let mut v228: u32;
	let mut v229: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v236: u32;
	let mut v237: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v252: u32;
	let mut v253: u64;
	let mut v256: u32;
	let mut v257: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v272: u32;
	let mut v273: u64;
	let mut v276: u32;
	let mut v277: u64;
	let mut v280: u32;
	let mut v281: u64;
	let mut v284: u32;
	let mut v285: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v293: u64;
	let mut v297: u32;
	let mut v302: u64;
	let mut v303: u32;
	let mut v304: u64;
	let mut v307: u32;
	let mut v308: u64;
	let mut v311: u32;
	let mut v312: u64;
	let mut v315: u32;
	let mut v316: u64;
	let mut v319: u32;
	let mut v320: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v331: u32;
	let mut v332: u64;
	let mut v335: u32;
	let mut v336: u64;
	let mut v339: u32;
	let mut v340: u64;
	let mut v343: u32;
	let mut v344: u64;
	let mut v347: u32;
	let mut v348: u64;
	let mut v351: u32;
	let mut v352: u64;
	let mut v355: u32;
	let mut v356: u64;
	let mut v359: u32;
	let mut v360: u64;
	let mut v363: u32;
	let mut v364: u64;
	let mut v367: u32;
	let mut v368: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v375: u32;
	let mut v376: u64;
	let mut v379: u32;
	let mut v380: u64;
	let mut v383: u32;
	let mut v384: u64;
	let mut v387: u32;
	let mut v388: u64;
	let mut v391: u32;
	let mut v392: u64;
	let mut v395: u32;
	let mut v396: u64;
	let mut v399: u32;
	let mut v400: u64;
	let mut v403: u32;
	let mut v404: u64;
	let mut v407: u32;
	let mut v408: u64;
	let mut v411: u32;
	let mut v412: u64;
	let mut v415: u32;
	let mut v416: u64;
	let mut v419: u32;
	let mut v420: u64;
	let mut v423: u32;
	let mut v424: u64;
	let mut v427: u32;
	let mut v428: u64;
	let mut v431: u32;
	let mut v432: u64;
	let mut v433: u32;
	let mut v434: u64;
	let mut v436: u64;
	let mut v440: u32;
	let mut v445: u64;
	let mut v446: u32;
	let mut v447: u64;
	let mut v450: u32;
	let mut v451: u64;
	let mut v454: u32;
	let mut v455: u64;
	let mut v458: u32;
	let mut v459: u64;
	let mut v462: u32;
	let mut v463: u64;
	let mut v466: u32;
	let mut v467: u64;
	let mut v470: u32;
	let mut v471: u64;
	let mut v474: u32;
	let mut v475: u64;
	let mut v478: u32;
	let mut v479: u64;
	let mut v482: u32;
	let mut v483: u64;
	let mut v486: u32;
	let mut v487: u64;
	let mut v490: u32;
	let mut v491: u64;
	let mut v494: u32;
	let mut v495: u64;
	let mut v498: u32;
	let mut v499: u64;
	let mut v502: u32;
	let mut v503: u64;
	let mut v506: u32;
	let mut v507: u64;
	let mut v510: u32;
	let mut v511: u64;
	let mut v514: u32;
	let mut v515: u64;
	let mut v518: u32;
	let mut v519: u64;
	let mut v522: u32;
	let mut v523: u64;
	let mut v526: u32;
	let mut v527: u64;
	let mut v530: u32;
	let mut v531: u64;
	let mut v534: u32;
	let mut v535: u64;
	let mut v538: u32;
	let mut v539: u64;
	let mut v542: u32;
	let mut v543: u64;
	let mut v546: u32;
	let mut v547: u64;
	let mut v550: u32;
	let mut v551: u64;
	let mut v554: u32;
	let mut v555: u64;
	let mut v558: u32;
	let mut v559: u64;
	let mut v562: u32;
	let mut v563: u64;
	let mut v566: u32;
	let mut v567: u64;
	let mut v570: u32;
	let mut v571: u64;
	let mut v574: u32;
	let mut v575: u64;
	let mut v576: u32;
	let mut v577: u64;
	let mut v579: u64;
	let mut v583: u32;
	let mut v588: u64;
	let mut v589: u32;
	let mut v590: u64;
	let mut v593: u32;
	let mut v594: u64;
	let mut v597: u32;
	let mut v598: u64;
	let mut v601: u32;
	let mut v602: u64;
	let mut v605: u32;
	let mut v606: u64;
	let mut v609: u32;
	let mut v610: u64;
	let mut v613: u32;
	let mut v614: u64;
	let mut v617: u32;
	let mut v618: u64;
	let mut v621: u32;
	let mut v622: u64;
	let mut v625: u32;
	let mut v626: u64;
	let mut v629: u32;
	let mut v630: u64;
	let mut v633: u32;
	let mut v634: u64;
	let mut v637: u32;
	let mut v638: u64;
	let mut v641: u32;
	let mut v642: u64;
	let mut v645: u32;
	let mut v646: u64;
	let mut v649: u32;
	let mut v650: u64;
	let mut v653: u32;
	let mut v654: u64;
	let mut v657: u32;
	let mut v658: u64;
	let mut v661: u32;
	let mut v662: u64;
	let mut v665: u32;
	let mut v666: u64;
	let mut v669: u32;
	let mut v670: u64;
	let mut v673: u32;
	let mut v674: u64;
	let mut v677: u32;
	let mut v678: u64;
	let mut v681: u32;
	let mut v682: u64;
	let mut v685: u32;
	let mut v686: u64;
	let mut v689: u32;
	let mut v690: u64;
	let mut v693: u32;
	let mut v694: u64;
	let mut v697: u32;
	let mut v698: u64;
	let mut v701: u32;
	let mut v702: u64;
	let mut v705: u32;
	let mut v706: u64;
	let mut v709: u32;
	let mut v710: u64;
	let mut v713: u32;
	let mut v714: u64;
	let mut v717: u32;
	let mut v718: u64;
	let mut v719: u32;
	let mut v720: u64;
	let mut v722: u64;
	let mut v726: u32;
	let mut v731: u64;
	let mut v732: u32;
	let mut v733: u64;
	let mut v736: u32;
	let mut v737: u64;
	let mut v740: u32;
	let mut v741: u64;
	let mut v744: u32;
	let mut v745: u64;
	let mut v748: u32;
	let mut v749: u64;
	let mut v752: u32;
	let mut v753: u64;
	let mut v756: u32;
	let mut v757: u64;
	let mut v760: u32;
	let mut v761: u64;
	let mut v764: u32;
	let mut v765: u64;
	let mut v768: u32;
	let mut v769: u64;
	let mut v772: u32;
	let mut v773: u64;
	let mut v776: u32;
	let mut v777: u64;
	let mut v780: u32;
	let mut v781: u64;
	let mut v784: u32;
	let mut v785: u64;
	let mut v788: u32;
	let mut v789: u64;
	let mut v792: u32;
	let mut v793: u64;
	let mut v796: u32;
	let mut v797: u64;
	let mut v800: u32;
	let mut v801: u64;
	let mut v804: u32;
	let mut v805: u64;
	let mut v808: u32;
	let mut v809: u64;
	let mut v812: u32;
	let mut v813: u64;
	let mut v816: u32;
	let mut v817: u64;
	let mut v820: u32;
	let mut v821: u64;
	let mut v824: u32;
	let mut v825: u64;
	let mut v828: u32;
	let mut v829: u64;
	let mut v832: u32;
	let mut v833: u64;
	let mut v836: u32;
	let mut v837: u64;
	let mut v840: u32;
	let mut v841: u64;
	let mut v844: u32;
	let mut v845: u64;
	let mut v848: u32;
	let mut v849: u64;
	let mut v852: u32;
	let mut v853: u64;
	let mut v856: u32;
	let mut v857: u64;
	let mut v860: u32;
	let mut v861: u64;
	let mut v862: u32;
	let mut v863: u64;
	let mut v865: u64;
	let mut v869: u32;
	let mut v874: u64;
	let mut v875: u32;
	let mut v876: u64;
	let mut v879: u32;
	let mut v880: u64;
	let mut v883: u32;
	let mut v884: u64;
	let mut v887: u32;
	let mut v888: u64;
	let mut v891: u32;
	let mut v892: u64;
	let mut v895: u32;
	let mut v896: u64;
	let mut v899: u32;
	let mut v900: u64;
	let mut v903: u32;
	let mut v904: u64;
	let mut v907: u32;
	let mut v908: u64;
	let mut v911: u32;
	let mut v912: u64;
	let mut v915: u32;
	let mut v916: u64;
	let mut v919: u32;
	let mut v920: u64;
	let mut v923: u32;
	let mut v924: u64;
	let mut v927: u32;
	let mut v928: u64;
	let mut v931: u32;
	let mut v932: u64;
	let mut v935: u32;
	let mut v936: u64;
	let mut v939: u32;
	let mut v940: u64;
	let mut v943: u32;
	let mut v944: u64;
	let mut v947: u32;
	let mut v948: u64;
	let mut v951: u32;
	let mut v952: u64;
	let mut v955: u32;
	let mut v956: u64;
	let mut v959: u32;
	let mut v960: u64;
	let mut v963: u32;
	let mut v964: u64;
	let mut v967: u32;
	let mut v968: u64;
	let mut v971: u32;
	let mut v972: u64;
	let mut v975: u32;
	let mut v976: u64;
	let mut v979: u32;
	let mut v980: u64;
	let mut v983: u32;
	let mut v984: u64;
	let mut v987: u32;
	let mut v988: u64;
	let mut v991: u32;
	let mut v992: u64;
	let mut v995: u32;
	let mut v996: u64;
	let mut v999: u32;
	let mut v1000: u64;
	let mut v1003: u32;
	let mut v1004: u64;
	let mut v1005: u32;
	let mut v1006: u64;
	let mut v1008: u64;
	let mut v1012: u32;
	let mut v1017: u64;
	let mut v1018: u32;
	let mut v1019: u64;
	let mut v1022: u32;
	let mut v1023: u64;
	let mut v1026: u32;
	let mut v1027: u64;
	let mut v1030: u32;
	let mut v1031: u64;
	let mut v1034: u32;
	let mut v1035: u64;
	let mut v1038: u32;
	let mut v1039: u64;
	let mut v1042: u32;
	let mut v1043: u64;
	let mut v1046: u32;
	let mut v1047: u64;
	let mut v1050: u32;
	let mut v1051: u64;
	let mut v1054: u32;
	let mut v1055: u64;
	let mut v1058: u32;
	let mut v1059: u64;
	let mut v1062: u32;
	let mut v1063: u64;
	let mut v1066: u32;
	let mut v1067: u64;
	let mut v1070: u32;
	let mut v1071: u64;
	let mut v1074: u32;
	let mut v1075: u64;
	let mut v1078: u32;
	let mut v1079: u64;
	let mut v1082: u32;
	let mut v1083: u64;
	let mut v1086: u32;
	let mut v1087: u64;
	let mut v1090: u32;
	let mut v1091: u64;
	let mut v1094: u32;
	let mut v1095: u64;
	let mut v1098: u32;
	let mut v1099: u64;
	let mut v1102: u32;
	let mut v1103: u64;
	let mut v1106: u32;
	let mut v1107: u64;
	let mut v1110: u32;
	let mut v1111: u64;
	let mut v1114: u32;
	let mut v1115: u64;
	let mut v1118: u32;
	let mut v1119: u64;
	let mut v1122: u32;
	let mut v1123: u64;
	let mut v1126: u32;
	let mut v1127: u64;
	let mut v1130: u32;
	let mut v1131: u64;
	let mut v1134: u32;
	let mut v1135: u64;
	let mut v1138: u32;
	let mut v1139: u64;
	let mut v1142: u32;
	let mut v1143: u64;
	let mut v1146: u32;
	let mut v1147: u64;
	let mut v1148: u32;
	let mut v1149: u64;
	let mut v1151: u64;
	let mut v1155: u32;
	let mut v1160: u64;
	let mut v1161: u32;
	let mut v1162: u64;
	let mut v1165: u32;
	let mut v1166: u64;
	let mut v1169: u32;
	let mut v1170: u64;
	let mut v1173: u32;
	let mut v1174: u64;
	let mut v1177: u32;
	let mut v1178: u64;
	let mut v1181: u32;
	let mut v1182: u64;
	let mut v1185: u32;
	let mut v1186: u64;
	let mut v1189: u32;
	let mut v1190: u64;
	let mut v1193: u32;
	let mut v1194: u64;
	let mut v1197: u32;
	let mut v1198: u64;
	let mut v1201: u32;
	let mut v1202: u64;
	let mut v1205: u32;
	let mut v1206: u64;
	let mut v1209: u32;
	let mut v1210: u64;
	let mut v1213: u32;
	let mut v1214: u64;
	let mut v1217: u32;
	let mut v1218: u64;
	let mut v1221: u32;
	let mut v1222: u64;
	let mut v1225: u32;
	let mut v1226: u64;
	let mut v1229: u32;
	let mut v1230: u64;
	let mut v1233: u32;
	let mut v1234: u64;
	let mut v1237: u32;
	let mut v1238: u64;
	let mut v1241: u32;
	let mut v1242: u64;
	let mut v1245: u32;
	let mut v1246: u64;
	let mut v1249: u32;
	let mut v1250: u64;
	let mut v1253: u32;
	let mut v1254: u64;
	let mut v1257: u32;
	let mut v1258: u64;
	let mut v1261: u32;
	let mut v1262: u64;
	let mut v1265: u32;
	let mut v1266: u64;
	let mut v1269: u32;
	let mut v1270: u64;
	let mut v1273: u32;
	let mut v1274: u64;
	let mut v1277: u32;
	let mut v1278: u64;
	let mut v1281: u32;
	let mut v1282: u64;
	let mut v1285: u32;
	let mut v1286: u64;
	let mut v1289: u32;
	let mut v1290: u64;
	let mut v1291: u32;
	let mut v1292: u64;
	let mut v1294: u64;
	let mut v1298: u32;
	let mut v1303: u64;
	let mut v1304: u32;
	let mut v1305: u64;
	let mut v1308: u32;
	let mut v1309: u64;
	let mut v1312: u32;
	let mut v1313: u64;
	let mut v1316: u32;
	let mut v1317: u64;
	let mut v1320: u32;
	let mut v1321: u64;
	let mut v1324: u32;
	let mut v1325: u64;
	let mut v1328: u32;
	let mut v1329: u64;
	let mut v1332: u32;
	let mut v1333: u64;
	let mut v1336: u32;
	let mut v1337: u64;
	let mut v1340: u32;
	let mut v1341: u64;
	let mut v1344: u32;
	let mut v1345: u64;
	let mut v1348: u32;
	let mut v1349: u64;
	let mut v1352: u32;
	let mut v1353: u64;
	let mut v1356: u32;
	let mut v1357: u64;
	let mut v1360: u32;
	let mut v1361: u64;
	let mut v1364: u32;
	let mut v1365: u64;
	let mut v1368: u32;
	let mut v1369: u64;
	let mut v1372: u32;
	let mut v1373: u64;
	let mut v1376: u32;
	let mut v1377: u64;
	let mut v1380: u32;
	let mut v1381: u64;
	let mut v1384: u32;
	let mut v1385: u64;
	let mut v1388: u32;
	let mut v1389: u64;
	let mut v1392: u32;
	let mut v1393: u64;
	let mut v1396: u32;
	let mut v1397: u64;
	let mut v1400: u32;
	let mut v1401: u64;
	let mut v1404: u32;
	let mut v1405: u64;
	let mut v1408: u32;
	let mut v1409: u64;
	let mut v1412: u32;
	let mut v1413: u64;
	let mut v1416: u32;
	let mut v1417: u64;
	let mut v1420: u32;
	let mut v1421: u64;
	let mut v1424: u32;
	let mut v1425: u64;
	let mut v1428: u32;
	let mut v1429: u64;
	let mut v1432: u32;
	let mut v1433: u64;
	let mut v1434: u32;
	let mut v1435: u64;
	let mut v1437: u64;
	v41 = k;
	v94 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v96 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v97 = (((a3 as u64)) as *const u32).read_unaligned();
	v98 = (fp as u64).wrapping_add(7936);
	v99 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v41);
	v101 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v101 as u64) as *const u8, (v99 as u64) as *mut u8, 176);
	core::ptr::copy((v99 as u64) as *const u8, (v98 as u64) as *mut u8, 176);
	v105 = (((v99.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v106 = if762121b01fc084b(cx, fp.wrapping_add(20480), v41, a27);
	if ((v106 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v110 = id2ad57e00e046617(cx, fp.wrapping_add(20480), v41, v106);
			v114 = a1.wrapping_add((((v106.wrapping_mul(v94) as u64)).wrapping_mul(4u64)));
			v117 = a2.wrapping_add(((v106.wrapping_mul(v96) as u64)));
			v123 = ((v106.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v124 = a4.wrapping_add(v123);
			v125 = a5.wrapping_add(v123);
			v127 = (((v125.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v128 = (v127 != 0u32);
			if v128 {
				v135 = v128;
				break 'b5;
			} else {
				v132 = (((v125.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v133 = (v132 != 0u32);
				v135 = v133;
				break 'b5;
			}
		}
		if v135 {
			return ;
		} else {
			v140 = add_r(splat(a27.wrapping_sub(v110).wrapping_mul(16u32) as u32), a28);
			v145 = (((v124.wrapping_add((((0u32.wrapping_add(v97) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v147 = cge_r(v140, splat(v145 as u32));
			v148 = and_r(v41, v147);
			v149 = bic_r(v41, v148);
			v150 = any(&v149);
			if v150 {
				'b12: {
					v152 = v117.wrapping_add(16u64);
					v153 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v153.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						v159 = v114.wrapping_add(16u64);
						v160 = (((v159 as u64)) as *const u32).read_unaligned();
						v161 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v160);
						(((v161.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v164 = (((v159 as u64)) as *const u32).read_unaligned();
						v165 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v164);
						(((v165.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v168 = (((v159 as u64)) as *const u32).read_unaligned();
						v169 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v168);
						(((v169.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v172 = (((v159 as u64)) as *const u32).read_unaligned();
						v173 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v172);
						(((v173.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v176 = (((v159 as u64)) as *const u32).read_unaligned();
						v177 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v176);
						(((v177.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v180 = (((v159 as u64)) as *const u32).read_unaligned();
						v181 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v180);
						(((v181.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v184 = (((v159 as u64)) as *const u32).read_unaligned();
						v185 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v184);
						(((v185.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v188 = (((v159 as u64)) as *const u32).read_unaligned();
						v189 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v188);
						(((v189.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v192 = (((v159 as u64)) as *const u32).read_unaligned();
						v193 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v192);
						(((v193.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v196 = (((v159 as u64)) as *const u32).read_unaligned();
						v197 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v196);
						(((v197.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v200 = (((v159 as u64)) as *const u32).read_unaligned();
						v201 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v200);
						(((v201.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v204 = (((v159 as u64)) as *const u32).read_unaligned();
						v205 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v204);
						(((v205.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v208 = (((v159 as u64)) as *const u32).read_unaligned();
						v209 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v208);
						(((v209.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v212 = (((v159 as u64)) as *const u32).read_unaligned();
						v213 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v212);
						(((v213.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v216 = (((v159 as u64)) as *const u32).read_unaligned();
						v217 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v216);
						(((v217.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v220 = (((v159 as u64)) as *const u32).read_unaligned();
						v221 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v220);
						(((v221.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v224 = (((v159 as u64)) as *const u32).read_unaligned();
						v225 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v224);
						(((v225.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v228 = (((v159 as u64)) as *const u32).read_unaligned();
						v229 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v228);
						(((v229.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v232 = (((v159 as u64)) as *const u32).read_unaligned();
						v233 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v232);
						(((v233.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v236 = (((v159 as u64)) as *const u32).read_unaligned();
						v237 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v236);
						(((v237.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v240 = (((v159 as u64)) as *const u32).read_unaligned();
						v241 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v240);
						(((v241.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v244 = (((v159 as u64)) as *const u32).read_unaligned();
						v245 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v244);
						(((v245.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v248 = (((v159 as u64)) as *const u32).read_unaligned();
						v249 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v248);
						(((v249.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v252 = (((v159 as u64)) as *const u32).read_unaligned();
						v253 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v252);
						(((v253.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v256 = (((v159 as u64)) as *const u32).read_unaligned();
						v257 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v256);
						(((v257.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v260 = (((v159 as u64)) as *const u32).read_unaligned();
						v261 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v260);
						(((v261.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v264 = (((v159 as u64)) as *const u32).read_unaligned();
						v265 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v264);
						(((v265.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v268 = (((v159 as u64)) as *const u32).read_unaligned();
						v269 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v268);
						(((v269.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v272 = (((v159 as u64)) as *const u32).read_unaligned();
						v273 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v272);
						(((v273.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v276 = (((v159 as u64)) as *const u32).read_unaligned();
						v277 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v276);
						(((v277.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v280 = (((v159 as u64)) as *const u32).read_unaligned();
						v281 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v280);
						(((v281.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v284 = (((v159 as u64)) as *const u32).read_unaligned();
						v285 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v284);
						(((v285.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v288 = (((v159 as u64)) as *const u32).read_unaligned();
						v289 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v288);
						v290 = (((v159 as u64)) as *const u32).read_unaligned();
						v291 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v149, v105, v290);
						v293 = (((v291.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v149, v289, v293);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v297 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v297.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						v302 = v114.wrapping_add(20u64);
						v303 = (((v302 as u64)) as *const u32).read_unaligned();
						v304 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v303);
						(((v304.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v307 = (((v302 as u64)) as *const u32).read_unaligned();
						v308 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v307);
						(((v308.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v311 = (((v302 as u64)) as *const u32).read_unaligned();
						v312 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v311);
						(((v312.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v315 = (((v302 as u64)) as *const u32).read_unaligned();
						v316 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v315);
						(((v316.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v319 = (((v302 as u64)) as *const u32).read_unaligned();
						v320 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v319);
						(((v320.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v323 = (((v302 as u64)) as *const u32).read_unaligned();
						v324 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v323);
						(((v324.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v327 = (((v302 as u64)) as *const u32).read_unaligned();
						v328 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v327);
						(((v328.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v331 = (((v302 as u64)) as *const u32).read_unaligned();
						v332 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v331);
						(((v332.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v335 = (((v302 as u64)) as *const u32).read_unaligned();
						v336 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v335);
						(((v336.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v339 = (((v302 as u64)) as *const u32).read_unaligned();
						v340 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v339);
						(((v340.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v343 = (((v302 as u64)) as *const u32).read_unaligned();
						v344 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v343);
						(((v344.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v347 = (((v302 as u64)) as *const u32).read_unaligned();
						v348 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v347);
						(((v348.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v351 = (((v302 as u64)) as *const u32).read_unaligned();
						v352 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v351);
						(((v352.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v355 = (((v302 as u64)) as *const u32).read_unaligned();
						v356 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v355);
						(((v356.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v359 = (((v302 as u64)) as *const u32).read_unaligned();
						v360 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v359);
						(((v360.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v363 = (((v302 as u64)) as *const u32).read_unaligned();
						v364 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v363);
						(((v364.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v367 = (((v302 as u64)) as *const u32).read_unaligned();
						v368 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v367);
						(((v368.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v371 = (((v302 as u64)) as *const u32).read_unaligned();
						v372 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v371);
						(((v372.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v375 = (((v302 as u64)) as *const u32).read_unaligned();
						v376 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v375);
						(((v376.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v379 = (((v302 as u64)) as *const u32).read_unaligned();
						v380 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v379);
						(((v380.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v383 = (((v302 as u64)) as *const u32).read_unaligned();
						v384 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v383);
						(((v384.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v387 = (((v302 as u64)) as *const u32).read_unaligned();
						v388 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v387);
						(((v388.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v391 = (((v302 as u64)) as *const u32).read_unaligned();
						v392 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v391);
						(((v392.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v395 = (((v302 as u64)) as *const u32).read_unaligned();
						v396 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v395);
						(((v396.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v399 = (((v302 as u64)) as *const u32).read_unaligned();
						v400 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v399);
						(((v400.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v403 = (((v302 as u64)) as *const u32).read_unaligned();
						v404 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v403);
						(((v404.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v407 = (((v302 as u64)) as *const u32).read_unaligned();
						v408 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v407);
						(((v408.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v411 = (((v302 as u64)) as *const u32).read_unaligned();
						v412 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v411);
						(((v412.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v415 = (((v302 as u64)) as *const u32).read_unaligned();
						v416 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v415);
						(((v416.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v419 = (((v302 as u64)) as *const u32).read_unaligned();
						v420 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v419);
						(((v420.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v423 = (((v302 as u64)) as *const u32).read_unaligned();
						v424 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v423);
						(((v424.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v427 = (((v302 as u64)) as *const u32).read_unaligned();
						v428 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v427);
						(((v428.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v431 = (((v302 as u64)) as *const u32).read_unaligned();
						v432 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v431);
						v433 = (((v302 as u64)) as *const u32).read_unaligned();
						v434 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v149, v105, v433);
						v436 = (((v434.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v149, v432, v436);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v440 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v440.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						v445 = v114.wrapping_add(24u64);
						v446 = (((v445 as u64)) as *const u32).read_unaligned();
						v447 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v446);
						(((v447.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v450 = (((v445 as u64)) as *const u32).read_unaligned();
						v451 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v450);
						(((v451.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v454 = (((v445 as u64)) as *const u32).read_unaligned();
						v455 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v454);
						(((v455.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v458 = (((v445 as u64)) as *const u32).read_unaligned();
						v459 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v458);
						(((v459.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v462 = (((v445 as u64)) as *const u32).read_unaligned();
						v463 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v462);
						(((v463.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v466 = (((v445 as u64)) as *const u32).read_unaligned();
						v467 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v466);
						(((v467.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v470 = (((v445 as u64)) as *const u32).read_unaligned();
						v471 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v470);
						(((v471.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v474 = (((v445 as u64)) as *const u32).read_unaligned();
						v475 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v474);
						(((v475.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v478 = (((v445 as u64)) as *const u32).read_unaligned();
						v479 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v478);
						(((v479.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v482 = (((v445 as u64)) as *const u32).read_unaligned();
						v483 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v482);
						(((v483.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v486 = (((v445 as u64)) as *const u32).read_unaligned();
						v487 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v486);
						(((v487.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v490 = (((v445 as u64)) as *const u32).read_unaligned();
						v491 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v490);
						(((v491.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v494 = (((v445 as u64)) as *const u32).read_unaligned();
						v495 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v494);
						(((v495.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v498 = (((v445 as u64)) as *const u32).read_unaligned();
						v499 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v498);
						(((v499.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v502 = (((v445 as u64)) as *const u32).read_unaligned();
						v503 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v502);
						(((v503.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v506 = (((v445 as u64)) as *const u32).read_unaligned();
						v507 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v506);
						(((v507.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v510 = (((v445 as u64)) as *const u32).read_unaligned();
						v511 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v510);
						(((v511.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v514 = (((v445 as u64)) as *const u32).read_unaligned();
						v515 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v514);
						(((v515.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v518 = (((v445 as u64)) as *const u32).read_unaligned();
						v519 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v518);
						(((v519.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v522 = (((v445 as u64)) as *const u32).read_unaligned();
						v523 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v522);
						(((v523.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v526 = (((v445 as u64)) as *const u32).read_unaligned();
						v527 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v526);
						(((v527.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v530 = (((v445 as u64)) as *const u32).read_unaligned();
						v531 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v530);
						(((v531.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v534 = (((v445 as u64)) as *const u32).read_unaligned();
						v535 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v534);
						(((v535.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v538 = (((v445 as u64)) as *const u32).read_unaligned();
						v539 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v538);
						(((v539.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v542 = (((v445 as u64)) as *const u32).read_unaligned();
						v543 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v542);
						(((v543.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v546 = (((v445 as u64)) as *const u32).read_unaligned();
						v547 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v546);
						(((v547.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v550 = (((v445 as u64)) as *const u32).read_unaligned();
						v551 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v550);
						(((v551.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v554 = (((v445 as u64)) as *const u32).read_unaligned();
						v555 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v554);
						(((v555.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v558 = (((v445 as u64)) as *const u32).read_unaligned();
						v559 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v558);
						(((v559.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v562 = (((v445 as u64)) as *const u32).read_unaligned();
						v563 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v562);
						(((v563.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v566 = (((v445 as u64)) as *const u32).read_unaligned();
						v567 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v566);
						(((v567.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v570 = (((v445 as u64)) as *const u32).read_unaligned();
						v571 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v570);
						(((v571.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v574 = (((v445 as u64)) as *const u32).read_unaligned();
						v575 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v574);
						v576 = (((v445 as u64)) as *const u32).read_unaligned();
						v577 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v149, v105, v576);
						v579 = (((v577.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v149, v575, v579);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v583 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v583.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						v588 = v114.wrapping_add(28u64);
						v589 = (((v588 as u64)) as *const u32).read_unaligned();
						v590 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v589);
						(((v590.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v593 = (((v588 as u64)) as *const u32).read_unaligned();
						v594 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v593);
						(((v594.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v597 = (((v588 as u64)) as *const u32).read_unaligned();
						v598 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v597);
						(((v598.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v601 = (((v588 as u64)) as *const u32).read_unaligned();
						v602 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v601);
						(((v602.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v605 = (((v588 as u64)) as *const u32).read_unaligned();
						v606 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v605);
						(((v606.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v609 = (((v588 as u64)) as *const u32).read_unaligned();
						v610 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v609);
						(((v610.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v613 = (((v588 as u64)) as *const u32).read_unaligned();
						v614 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v613);
						(((v614.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v617 = (((v588 as u64)) as *const u32).read_unaligned();
						v618 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v617);
						(((v618.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v621 = (((v588 as u64)) as *const u32).read_unaligned();
						v622 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v621);
						(((v622.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v625 = (((v588 as u64)) as *const u32).read_unaligned();
						v626 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v625);
						(((v626.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v629 = (((v588 as u64)) as *const u32).read_unaligned();
						v630 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v629);
						(((v630.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v633 = (((v588 as u64)) as *const u32).read_unaligned();
						v634 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v633);
						(((v634.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v637 = (((v588 as u64)) as *const u32).read_unaligned();
						v638 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v637);
						(((v638.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v641 = (((v588 as u64)) as *const u32).read_unaligned();
						v642 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v641);
						(((v642.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v645 = (((v588 as u64)) as *const u32).read_unaligned();
						v646 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v645);
						(((v646.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v649 = (((v588 as u64)) as *const u32).read_unaligned();
						v650 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v649);
						(((v650.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v653 = (((v588 as u64)) as *const u32).read_unaligned();
						v654 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v653);
						(((v654.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v657 = (((v588 as u64)) as *const u32).read_unaligned();
						v658 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v657);
						(((v658.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v661 = (((v588 as u64)) as *const u32).read_unaligned();
						v662 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v661);
						(((v662.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v665 = (((v588 as u64)) as *const u32).read_unaligned();
						v666 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v665);
						(((v666.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v669 = (((v588 as u64)) as *const u32).read_unaligned();
						v670 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v669);
						(((v670.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v673 = (((v588 as u64)) as *const u32).read_unaligned();
						v674 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v673);
						(((v674.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v677 = (((v588 as u64)) as *const u32).read_unaligned();
						v678 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v677);
						(((v678.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v681 = (((v588 as u64)) as *const u32).read_unaligned();
						v682 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v681);
						(((v682.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v685 = (((v588 as u64)) as *const u32).read_unaligned();
						v686 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v685);
						(((v686.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v689 = (((v588 as u64)) as *const u32).read_unaligned();
						v690 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v689);
						(((v690.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v693 = (((v588 as u64)) as *const u32).read_unaligned();
						v694 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v693);
						(((v694.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v697 = (((v588 as u64)) as *const u32).read_unaligned();
						v698 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v697);
						(((v698.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v701 = (((v588 as u64)) as *const u32).read_unaligned();
						v702 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v701);
						(((v702.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v705 = (((v588 as u64)) as *const u32).read_unaligned();
						v706 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v705);
						(((v706.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v709 = (((v588 as u64)) as *const u32).read_unaligned();
						v710 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v709);
						(((v710.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v713 = (((v588 as u64)) as *const u32).read_unaligned();
						v714 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v713);
						(((v714.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v717 = (((v588 as u64)) as *const u32).read_unaligned();
						v718 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v717);
						v719 = (((v588 as u64)) as *const u32).read_unaligned();
						v720 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v149, v105, v719);
						v722 = (((v720.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v149, v718, v722);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v726 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v726.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						v731 = v114.wrapping_add(32u64);
						v732 = (((v731 as u64)) as *const u32).read_unaligned();
						v733 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v732);
						(((v733.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v736 = (((v731 as u64)) as *const u32).read_unaligned();
						v737 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v736);
						(((v737.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v740 = (((v731 as u64)) as *const u32).read_unaligned();
						v741 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v740);
						(((v741.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v744 = (((v731 as u64)) as *const u32).read_unaligned();
						v745 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v744);
						(((v745.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v748 = (((v731 as u64)) as *const u32).read_unaligned();
						v749 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v748);
						(((v749.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v752 = (((v731 as u64)) as *const u32).read_unaligned();
						v753 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v752);
						(((v753.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v756 = (((v731 as u64)) as *const u32).read_unaligned();
						v757 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v756);
						(((v757.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v760 = (((v731 as u64)) as *const u32).read_unaligned();
						v761 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v760);
						(((v761.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v764 = (((v731 as u64)) as *const u32).read_unaligned();
						v765 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v764);
						(((v765.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v768 = (((v731 as u64)) as *const u32).read_unaligned();
						v769 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v768);
						(((v769.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v772 = (((v731 as u64)) as *const u32).read_unaligned();
						v773 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v772);
						(((v773.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v776 = (((v731 as u64)) as *const u32).read_unaligned();
						v777 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v776);
						(((v777.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v780 = (((v731 as u64)) as *const u32).read_unaligned();
						v781 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v780);
						(((v781.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v784 = (((v731 as u64)) as *const u32).read_unaligned();
						v785 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v784);
						(((v785.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v788 = (((v731 as u64)) as *const u32).read_unaligned();
						v789 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v788);
						(((v789.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v792 = (((v731 as u64)) as *const u32).read_unaligned();
						v793 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v792);
						(((v793.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v796 = (((v731 as u64)) as *const u32).read_unaligned();
						v797 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v796);
						(((v797.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v800 = (((v731 as u64)) as *const u32).read_unaligned();
						v801 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v800);
						(((v801.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v804 = (((v731 as u64)) as *const u32).read_unaligned();
						v805 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v804);
						(((v805.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v808 = (((v731 as u64)) as *const u32).read_unaligned();
						v809 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v808);
						(((v809.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v812 = (((v731 as u64)) as *const u32).read_unaligned();
						v813 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v812);
						(((v813.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v816 = (((v731 as u64)) as *const u32).read_unaligned();
						v817 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v816);
						(((v817.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v820 = (((v731 as u64)) as *const u32).read_unaligned();
						v821 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v820);
						(((v821.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v824 = (((v731 as u64)) as *const u32).read_unaligned();
						v825 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v824);
						(((v825.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v828 = (((v731 as u64)) as *const u32).read_unaligned();
						v829 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v828);
						(((v829.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v832 = (((v731 as u64)) as *const u32).read_unaligned();
						v833 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v832);
						(((v833.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v836 = (((v731 as u64)) as *const u32).read_unaligned();
						v837 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v836);
						(((v837.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v840 = (((v731 as u64)) as *const u32).read_unaligned();
						v841 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v840);
						(((v841.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v844 = (((v731 as u64)) as *const u32).read_unaligned();
						v845 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v844);
						(((v845.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v848 = (((v731 as u64)) as *const u32).read_unaligned();
						v849 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v848);
						(((v849.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v852 = (((v731 as u64)) as *const u32).read_unaligned();
						v853 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v852);
						(((v853.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v856 = (((v731 as u64)) as *const u32).read_unaligned();
						v857 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v856);
						(((v857.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v860 = (((v731 as u64)) as *const u32).read_unaligned();
						v861 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v860);
						v862 = (((v731 as u64)) as *const u32).read_unaligned();
						v863 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v149, v105, v862);
						v865 = (((v863.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v149, v861, v865);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v869 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v869.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						v874 = v114.wrapping_add(36u64);
						v875 = (((v874 as u64)) as *const u32).read_unaligned();
						v876 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v875);
						(((v876.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v879 = (((v874 as u64)) as *const u32).read_unaligned();
						v880 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v879);
						(((v880.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v883 = (((v874 as u64)) as *const u32).read_unaligned();
						v884 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v883);
						(((v884.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v887 = (((v874 as u64)) as *const u32).read_unaligned();
						v888 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v887);
						(((v888.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v891 = (((v874 as u64)) as *const u32).read_unaligned();
						v892 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v891);
						(((v892.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v895 = (((v874 as u64)) as *const u32).read_unaligned();
						v896 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v895);
						(((v896.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v899 = (((v874 as u64)) as *const u32).read_unaligned();
						v900 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v899);
						(((v900.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v903 = (((v874 as u64)) as *const u32).read_unaligned();
						v904 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v903);
						(((v904.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v907 = (((v874 as u64)) as *const u32).read_unaligned();
						v908 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v907);
						(((v908.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
						v911 = (((v874 as u64)) as *const u32).read_unaligned();
						v912 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v911);
						(((v912.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v915 = (((v874 as u64)) as *const u32).read_unaligned();
						v916 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v915);
						(((v916.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v919 = (((v874 as u64)) as *const u32).read_unaligned();
						v920 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v919);
						(((v920.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v923 = (((v874 as u64)) as *const u32).read_unaligned();
						v924 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v923);
						(((v924.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v927 = (((v874 as u64)) as *const u32).read_unaligned();
						v928 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v927);
						(((v928.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v931 = (((v874 as u64)) as *const u32).read_unaligned();
						v932 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v931);
						(((v932.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v935 = (((v874 as u64)) as *const u32).read_unaligned();
						v936 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v935);
						(((v936.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v939 = (((v874 as u64)) as *const u32).read_unaligned();
						v940 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v939);
						(((v940.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v943 = (((v874 as u64)) as *const u32).read_unaligned();
						v944 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v943);
						(((v944.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v947 = (((v874 as u64)) as *const u32).read_unaligned();
						v948 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v947);
						(((v948.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v951 = (((v874 as u64)) as *const u32).read_unaligned();
						v952 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v951);
						(((v952.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v955 = (((v874 as u64)) as *const u32).read_unaligned();
						v956 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v955);
						(((v956.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v959 = (((v874 as u64)) as *const u32).read_unaligned();
						v960 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v959);
						(((v960.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v963 = (((v874 as u64)) as *const u32).read_unaligned();
						v964 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v963);
						(((v964.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v967 = (((v874 as u64)) as *const u32).read_unaligned();
						v968 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v967);
						(((v968.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v971 = (((v874 as u64)) as *const u32).read_unaligned();
						v972 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v971);
						(((v972.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v975 = (((v874 as u64)) as *const u32).read_unaligned();
						v976 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v975);
						(((v976.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v979 = (((v874 as u64)) as *const u32).read_unaligned();
						v980 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v979);
						(((v980.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v983 = (((v874 as u64)) as *const u32).read_unaligned();
						v984 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v983);
						(((v984.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v987 = (((v874 as u64)) as *const u32).read_unaligned();
						v988 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v987);
						(((v988.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v991 = (((v874 as u64)) as *const u32).read_unaligned();
						v992 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v991);
						(((v992.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v995 = (((v874 as u64)) as *const u32).read_unaligned();
						v996 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v995);
						(((v996.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v999 = (((v874 as u64)) as *const u32).read_unaligned();
						v1000 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v999);
						(((v1000.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1003 = (((v874 as u64)) as *const u32).read_unaligned();
						v1004 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1003);
						v1005 = (((v874 as u64)) as *const u32).read_unaligned();
						v1006 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v149, v105, v1005);
						v1008 = (((v1006.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v149, v1004, v1008);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v1012 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v1012.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						v1017 = v114.wrapping_add(40u64);
						v1018 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1019 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1018);
						(((v1019.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1022 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1023 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1022);
						(((v1023.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1026 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1027 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1026);
						(((v1027.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1030 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1031 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1030);
						(((v1031.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1034 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1035 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1034);
						(((v1035.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1038 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1039 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1038);
						(((v1039.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1042 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1043 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1042);
						(((v1043.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1046 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1047 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1046);
						(((v1047.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1050 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1051 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1050);
						(((v1051.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1054 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1055 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1054);
						(((v1055.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1058 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1059 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1058);
						(((v1059.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1062 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1063 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1062);
						(((v1063.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1066 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1067 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1066);
						(((v1067.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1070 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1071 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1070);
						(((v1071.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1074 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1075 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1074);
						(((v1075.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1078 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1079 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1078);
						(((v1079.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1082 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1083 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1082);
						(((v1083.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1086 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1087 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1086);
						(((v1087.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1090 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1091 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1090);
						(((v1091.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1094 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1095 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1094);
						(((v1095.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1098 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1099 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1098);
						(((v1099.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1102 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1103 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1102);
						(((v1103.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1106 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1107 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1106);
						(((v1107.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1110 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1111 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1110);
						(((v1111.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1114 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1115 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1114);
						(((v1115.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1118 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1119 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1118);
						(((v1119.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1122 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1123 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1122);
						(((v1123.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1126 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1127 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1126);
						(((v1127.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1130 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1131 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1130);
						(((v1131.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1134 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1135 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1134);
						(((v1135.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1138 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1139 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1138);
						(((v1139.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1142 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1143 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1142);
						(((v1143.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1146 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1147 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1146);
						v1148 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1149 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v149, v105, v1148);
						v1151 = (((v1149.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v149, v1147, v1151);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				'b33: {
					v1155 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v1155.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
						v1160 = v114.wrapping_add(44u64);
						v1161 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1162 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1161);
						(((v1162.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1165 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1166 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1165);
						(((v1166.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1169 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1170 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1169);
						(((v1170.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1173 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1174 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1173);
						(((v1174.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1177 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1178 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1177);
						(((v1178.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1181 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1182 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1181);
						(((v1182.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1185 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1186 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1185);
						(((v1186.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1189 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1190 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1189);
						(((v1190.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1193 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1194 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1193);
						(((v1194.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1197 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1198 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1197);
						(((v1198.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1201 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1202 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1201);
						(((v1202.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1205 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1206 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1205);
						(((v1206.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1209 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1210 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1209);
						(((v1210.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1213 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1214 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1213);
						(((v1214.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1217 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1218 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1217);
						(((v1218.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1221 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1222 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1221);
						(((v1222.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1225 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1226 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1225);
						(((v1226.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1229 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1230 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1229);
						(((v1230.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1233 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1234 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1233);
						(((v1234.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1237 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1238 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1237);
						(((v1238.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1241 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1242 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1241);
						(((v1242.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1245 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1246 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1245);
						(((v1246.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1249 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1250 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1249);
						(((v1250.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1253 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1254 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1253);
						(((v1254.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1257 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1258 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1257);
						(((v1258.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1261 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1262 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1261);
						(((v1262.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1265 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1266 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1265);
						(((v1266.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1269 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1270 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1269);
						(((v1270.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1273 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1274 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1273);
						(((v1274.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1277 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1278 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1277);
						(((v1278.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1281 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1282 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1281);
						(((v1282.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1285 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1286 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1285);
						(((v1286.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1289 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1290 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1289);
						v1291 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1292 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v149, v105, v1291);
						v1294 = (((v1292.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v149, v1290, v1294);
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v1298 = (((v152 as u64)) as *const u32).read_unaligned();
				if ((((v1298.wrapping_shr(8u32 as u32) & 1u32)) != 0)) {
					v1303 = v114.wrapping_add(48u64);
					v1304 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1305 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1304);
					(((v1305.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v1308 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1309 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1308);
					(((v1309.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1312 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1313 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1312);
					(((v1313.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1316 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1317 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1316);
					(((v1317.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1320 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1321 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1320);
					(((v1321.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1324 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1325 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1324);
					(((v1325.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1328 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1329 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1328);
					(((v1329.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1332 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1333 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1332);
					(((v1333.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1336 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1337 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1336);
					(((v1337.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1340 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1341 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1340);
					(((v1341.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1344 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1345 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1344);
					(((v1345.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1348 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1349 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1348);
					(((v1349.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1352 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1353 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1352);
					(((v1353.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v1356 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1357 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1356);
					(((v1357.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v1360 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1361 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1360);
					(((v1361.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1364 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1365 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1364);
					(((v1365.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1368 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1369 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1368);
					(((v1369.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1372 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1373 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1372);
					(((v1373.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1376 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1377 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1376);
					(((v1377.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1380 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1381 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1380);
					(((v1381.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1384 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1385 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1384);
					(((v1385.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1388 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1389 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1388);
					(((v1389.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1392 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1393 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1392);
					(((v1393.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1396 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1397 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1396);
					(((v1397.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1400 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1401 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1400);
					(((v1401.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1404 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1405 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1404);
					(((v1405.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1408 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1409 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1408);
					(((v1409.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1412 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1413 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1412);
					(((v1413.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1416 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1417 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1416);
					(((v1417.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1420 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1421 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1420);
					(((v1421.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1424 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1425 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1424);
					(((v1425.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1428 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1429 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1428);
					(((v1429.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1432 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1433 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v149, v98, v1432);
					v1434 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1435 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v149, v105, v1434);
					v1437 = (((v1435.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v149, v1433, v1437);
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

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07c2d1003355a30e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v101: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v103: R<1>;
	let mut v118: R<1>;
	'b5: {
		v8 = k;
		v23 = R([{ let r = 0usize; vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))) }]);
		v24 = ice35fb6a9943787f(cx, fp.wrapping_add(3584), v8, a0, a1, a2, v23);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<1, 2>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = i56002f070a537995(cx, fp.wrapping_add(3584), v31, a0, a1, a2, 1u32);
				v36 = ceq_r(v34, splat(1u32 as u32));
				v37 = and_r(v31, v36);
				v38 = any(&v37);
				if v38 {
					v44 = i0f9d375755eb343e(cx, fp.wrapping_add(3584), v37, a0, a1, a2, 2u32, R([{ let r = 0usize; vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))) }]));
					v46 = iff8aaf5e1644254b(cx, fp.wrapping_add(5632), v37, a0, v44, and_r(v25, splat(1023u32 as u32)), 8u32);
					v47 = (!0u64);
					v51 = shrv64(splat64(v47 as u64), and_r(lo::<1, 2>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
					v53 = and_r(v51, splat64(((!255u64)) as u64));
					v54 = and_r(v46, v53);
					v55 = mvn_r(v54);
					v63 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v55, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v55)), splat64(9259542123273814144u64 as u64)), v53), splat64(0u64 as u64));
					v64 = and_r(v37, v63);
					v65 = any(&v64);
					if v65 {
						v73 = and_r(v54, splat64(71777214294589695u64 as u64));
						v77 = bsl_w(v64, add64(v73, and_r(shr64(v54, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v54);
						v78 = and_r(v77, splat64(281470681808895u64 as u64));
						v82 = bsl_w(v64, add64(v78, and_r(shr64(v77, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v54);
						v83 = and_r(v82, splat64(4294967295u64 as u64));
						v89 = bsl_r(v64, (lo::<1, 2>(add64(v24, bsl_w(v64, add64(v83, shr64(v82, (32u64 as u32) % 64)), v54)))), v30);
						v90 = orr_r(v29, v64);
						(v68, v69) = (v90, v89);
						break 'b8;
					} else {
						(v68, v69) = (v29, v30);
						break 'b8;
					}
				} else {
					(v68, v69) = (v29, v30);
					break 'b8;
				}
			}
			v70 = bic_r(v31, v68);
			v71 = any(&v70);
			if v71 {
				v93 = add_r(v25, splat(1u32 as u32));
				(v96, v97, v98) = (v70, v93, v24);
				'l11: loop {
					'b16: {
						v99 = any(&v96);
						if v99 {
							v106 = cle_r(v97, a3);
							v107 = and_r(v96, v106);
							v108 = any(&v107);
							if v108 {
								v111 = idad5a3ed657a7d97(cx, fp.wrapping_add(3584), v107, a0, a1, a2, 1u32, v97);
								v113 = bsl_w(v107, add64(v98, v111), v98);
								v114 = bic_r(v107, v68);
								v115 = any(&v114);
								if v115 {
									v118 = add_r(v97, splat(1u32 as u32));
									(v96, v97, v98) = (v114, v118, v113);
									continue 'l11;
								} else {
									v101 = v113;
									break 'b16;
								}
							} else {
								v101 = v98;
								break 'b16;
							}
						} else {
							v101 = v98;
							break 'b16;
						}
					}
					v103 = bsl_r(v70, (lo::<1, 2>(v101)), v69);
					v41 = v103;
					break 'b5;
				}
			} else {
				v41 = v69;
				break 'b5;
			}
		} else {
			v41 = v30;
			break 'b5;
		}
	}
	return v41;
}

/// `enc_raw`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0812f356efbea69b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> i64 {
	let mut v0: R<1>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v40: u32;
	let mut v44: i64;
	let mut v48: i64;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: i64;
	let mut v71: u32;
	let mut v73: i64;
	let mut v83: i64;
	let mut v92: u32;
	let mut v93: i64;
	'b3: {
		v0 = k;
		v20 = (((a1 as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		if ((v20 == 0u32)) {
			v44 = i323c4b56635fe16d(cx, fp.wrapping_add(13312), v0, a0, v22.wrapping_add(a2), v24);
			v48 = v44;
			break 'b3;
		} else {
			if ((v20 == 1u32)) {
				v57 = (((v28.wrapping_add(((v30.wrapping_add(4u32.wrapping_mul(v32.wrapping_add(v26).wrapping_mul(v34).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
				v58 = v57.checked_rem(v34).unwrap_or(0);
				v59 = i8958b2f5a63f8577(cx, fp.wrapping_add(13312), v0, v36, v26);
				v60 = i323c4b56635fe16d(cx, fp.wrapping_add(13312), v0, a0, v58, v59);
				v48 = v60;
				break 'b3;
			} else {
				if ((v20 == 2u32)) {
					v71 = (((v28.wrapping_add(((v30.wrapping_add(4u32.wrapping_mul(v32.wrapping_add(v26).wrapping_mul(v34).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
					v73 = (v71.checked_rem(v34).unwrap_or(0) as i64);
					v48 = v73;
					break 'b3;
				} else {
					if ((v20 == 3u32)) {
						v83 = (((v28.wrapping_add(((v38.wrapping_add(8u32.wrapping_mul(v26.wrapping_mul(v34).wrapping_add(a2))) as u64))) as u64)) as *const i64).read_unaligned();
						v48 = v83;
						break 'b3;
					} else {
						v92 = (((v28.wrapping_add(((v40.wrapping_add(4u32.wrapping_mul(v26.wrapping_mul(v34.wrapping_add(1u32)).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
						v93 = (v92 as i64);
						v48 = v93;
						break 'b3;
					}
				}
			}
		}
	}
	return v48;
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08144f2cce41eb9e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v15: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v46: u32;
	v0 = k;
	(v10, v11, v12) = (v0, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v20 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v10);
				v22 = clt_r(splat(v11 as u32), v20);
				v23 = and_r(v10, v22);
				v24 = any(&v23);
				if v24 {
					v33 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v11))) as u32)), R([vdupq_n_u32(0); 1]))), v23);
					v34 = ceq_r(v33, splat(2u32 as u32));
					v36 = orr_r(v34, ceq_r(v33, splat(4u32 as u32)));
					v39 = orr_r(v36, ceq_r(v33, splat(5u32 as u32)));
					v40 = and_r(v23, v39);
					v43 = bsl_r(v40, orr_r(v12, splat(1u32.wrapping_shl(v11 as u32) as u32)), v12);
					if v24 {
						v46 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v23, v46, v43);
						continue 'l1;
					} else {
						v15 = v43;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return v15;
	}
}

/// `runs_net_at`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0823fd895df0d641(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> i32 {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: u32;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = (if true { AtomicU32::from_ptr((v8.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
	return ((v12 as i32));
}

/// `wv_within`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0844a5145ec2eab9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: i64;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v130: u64;
	let mut v77: R<2>;
	let mut v131: u64;
	let mut v78: R<2>;
	let mut v132: u64;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v23 = cne_r(a4, splat(4294967295u32 as u32));
		v24 = v23;
		v25 = and_r(v0, v24);
		v26 = any(&v25);
		if v26 {
			v28 = add64(a0, splat64(208u64 as u64));
			v29 = fla((fp as u64).wrapping_add(12288), 56);
			cpy(at((fp as u64).wrapping_add(12288), iota(0), 56), l64(v28), &v25, 56);
			v31 = fla((fp as u64).wrapping_add(12340), 56);
			v32 = ld_u32(((fp as u64).wrapping_add(12340)) as *const u8, iota(0), 56);
			v33 = ceq_r(v32, splat(4u32 as u32));
			v34 = v33;
			v35 = and_r(v25, v34);
			v36 = fla((fp as u64).wrapping_add(12332), 56);
			v37 = ld_u32(((fp as u64).wrapping_add(12332)) as *const u8, iota(0), 56);
			v40 = bsl_r(v25, and_r(v33, ceq_r(v37, splat(1u32 as u32))), v23);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v23;
			break 'b3;
		}
	}
	'b6: {
		v44 = v43;
		v45 = and_r(v0, v44);
		v46 = any(&v45);
		if v46 {
			v49 = lda_u64(add64(a0, splat64(184u64 as u64)), v45);
			v56 = lda_u32_o(add64(v49, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v45);
			v57 = sub_r(v56, splat(1u32 as u32));
			v58 = (9223372036854775808u64 as i64);
			v60 = lda_u32(add64(a0, splat64(256u64 as u64)), v45);
			v61 = cat_w(v60, R([vdupq_n_u32(0); 1]));
			sta_u32(add64(a1, splat64(360u64 as u64)), v45, v57);
			sta_u64(add64(a1, splat64(368u64 as u64)), v45, splat64(v58 as u64));
			sta_u64(add64(a1, splat64(376u64 as u64)), v45, v61);
			v70 = v45;
			break 'b6;
		} else {
			v70 = v7;
			break 'b6;
		}
	}
	v71 = bic_r(v0, v70);
	v72 = any(&v71);
	if v72 {
		v74 = add64(a0, splat64(176u64 as u64));
		v75 = lda_u64(v74, v71);
		v76 = fla((fp as u64).wrapping_add(10240), 4);
		v130 = (fp as u64).wrapping_add(10240);
		v77 = fla((fp as u64).wrapping_add(10496), 4);
		v131 = (fp as u64).wrapping_add(10496);
		v78 = fla((fp as u64).wrapping_add(10752), 4);
		v132 = (fp as u64).wrapping_add(10752);
		v79 = i362cf35f074bd828(cx, fp.wrapping_add(12288), v71, v75, a2, v130, v131, v132);
		v81 = ceq_r(v79, R([vdupq_n_u32(0); 1]));
		v82 = and_r(v71, v81);
		v83 = orr_r(v70, v82);
		v84 = bic_r(v71, v83);
		v85 = any(&v84);
		if v85 {
			v89 = lda_u64(add64(a0, splat64(184u64 as u64)), v84);
			v90 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]);
			v91 = ifc51fee8fee337db(cx, fp.wrapping_add(12288), v84, v89, a3, v90);
			v93 = ceq_r(v91, splat(4294967295u32 as u32));
			v94 = and_r(v84, v93);
			v95 = orr_r(v83, v94);
			v96 = bic_r(v84, v95);
			v97 = any(&v96);
			if v97 {
				v100 = lda_u64(v74, v96);
				v101 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v105 = lda_u32_o(add64(v100, cat_w(add_r(v101, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v96);
				v106 = and_r(v105, splat(255u32 as u32));
				v107 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v108 = ceq_r(v107, splat(0u32 as u32));
				v109 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v110 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v116 = i260d07d4a0e9ce11(cx, fp.wrapping_add(12288), v96, a0, add_r(v109, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), sub_r(splat(1u32 as u32), v110))))));
				v117 = fla((fp as u64).wrapping_add(11264), 8);
				v118 = fla((fp as u64).wrapping_add(11520), 8);
				i407c0a0216ca7934(cx, fp.wrapping_add(12288), v96, v106, v108, v116, v117, v118);
				v120 = ld64n((fp as u64).wrapping_add(11264) as u64);
				v121 = ld64n((fp as u64).wrapping_add(11520) as u64);
				sta_u32(add64(a1, splat64(360u64 as u64)), v96, v91);
				sta_u64(add64(a1, splat64(368u64 as u64)), v96, v120);
				sta_u64(add64(a1, splat64(376u64 as u64)), v96, v121);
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
}

