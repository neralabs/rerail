//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_outputs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80065d18c6f84c8d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32, a11: u64, a12: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v53: R<1>;
	let mut v54: u32;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v61: u64;
	let mut v62: u32;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: u32;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v126: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v154: R<1>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v155: R<1>;
	let mut v206: bool;
	let mut v172: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v208: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v255: R<1>;
	'b5: {
		v4 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v42 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v4, a9), 1);
		v43 = ceq_r(v42, splat(6u32 as u32));
		v46 = orr_r(v43, ceq_r(v42, splat(8u32 as u32)));
		v47 = and_r(v4, v46);
		v48 = any(&v47);
		if v48 {
			if ((a11 != 0u64)) {
				i4d1d3a4ed957179f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v47, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
				(v53, v54) = (v47, 1u32);
				break 'b5;
			} else {
				(v53, v54) = (v47, 1u32);
				break 'b5;
			}
		} else {
			(v53, v54) = (v18, v19);
			break 'b5;
		}
	}
	'b10: {
		v55 = bic_r(v4, v53);
		v56 = any(&v55);
		if v56 {
			'b11: {
				v61 = a7.wrapping_add(324u64);
				v62 = (((v61 as u64)) as *const u32).read_unaligned();
				v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v62 as u32), a8), splat(0u32 as u32))));
				v69 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v55, v66), 1);
				v70 = i4ce748229fe43cc9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v55, a1, v69);
				v72 = cne_r(v70, splat(0u32 as u32));
				v73 = and_r(v55, v72);
				v74 = any(&v73);
				if v74 {
					v79 = fla((cx.fp as u64).wrapping_add(39936), 256);
					cpy(at((cx.fp as u64).wrapping_add(39936), iota(0), 256), [(a0 as u64); 8], &v73, 176);
					v81 = add64(v79, splat64(208u64 as u64));
					cpy(at((cx.fp as u64).wrapping_add(39936).wrapping_add(208u64), iota(0), 256), [(a6 as u64); 8], &v73, 48);
					v83 = fla((cx.fp as u64).wrapping_add(48128), 256);
					v84 = add64(v83, splat64(0u64 as u64));
					cpy(at((cx.fp as u64).wrapping_add(48128).wrapping_add(0u64), iota(0), 256), at((cx.fp as u64).wrapping_add(39936).wrapping_add(0u64), iota(0), 256), &v73, 176);
					cpy(at((cx.fp as u64).wrapping_add(48128).wrapping_add(208u64), iota(0), 256), at((cx.fp as u64).wrapping_add(39936).wrapping_add(208u64), iota(0), 256), &v73, 48);
					{ let i = words1(iota(0)); stj_u64(v73, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(48128).wrapping_add(176u64)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u64(v73, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(48128).wrapping_add(184u64)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u64(v73, splat64(a7 as u64), |j| (((cx.fp as u64).wrapping_add(48128).wrapping_add(192u64)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u32(v73, a8, |j| (((cx.fp as u64).wrapping_add(48128).wrapping_add(200u64)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v97 = fla((cx.fp as u64).wrapping_add(9984), 256);
					cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(48128), &v73, 256);
					v99 = i71c05a42ffa6ed96(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v73, v97, splat64(a5 as u64), a9, splat64(a11 as u64), a12);
					v100 = bsl_r(v73, v99, splat(v54 as u32));
					v101 = orr_r(v53, v73);
					(v104, v105) = (v101, v100);
					break 'b11;
				} else {
					(v104, v105) = (v53, splat(v54 as u32));
					break 'b11;
				}
			}
			v106 = bic_r(v55, v104);
			v107 = any(&v106);
			if v107 {
				'b16: {
					v109 = (((v61 as u64)) as *const u32).read_unaligned();
					v113 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v109 as u32), a8), splat(1u32 as u32))));
					v116 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v106, v113), 1);
					v117 = fla((cx.fp as u64).wrapping_add(18432), 168);
					v118 = fla((cx.fp as u64).wrapping_add(23808), 168);
					i08bca339298b47d1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v106, a0, a2, v116, a3);
					v120 = fla((cx.fp as u64).wrapping_add(43520), 168);
					cpyb((cx.fp as u64).wrapping_add(23808), (cx.fp as u64).wrapping_add(43520), &v106, 168);
					cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(23808), &v106, 168);
					v126 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v116), splat(0u32 as u32))));
					v129 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v106, v126), 1);
					v130 = v129;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v107 {
								'b30: {
									if ((a10 == 3u32)) {
										v189 = i0745935a9654ebb9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v106, a1, v117, v130, a7, a8, a9);
										v190 = lo::<1, 2>(v189);
										v192 = lo::<1, 2>(shr64(v189, (32u64 as u32) % 64));
										v193 = ica2639bcc5423c5b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v106, v117, v192, v190);
										(v202, v203, v204, v205) = (v106, v193, splat(if false { u32::MAX } else { 0 }), v18);
										'l29: loop {
											'b42: {
												v206 = any(&v202);
												if v206 {
													v211 = cne_r(v203, splat(4294967295u32 as u32));
													v212 = and_r(v202, v211);
													v213 = any(&v212);
													if v213 {
														v216 = iff15f77504b8ef4e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v212, a1, v117, v130, a7, a8, a9, v203);
														v217 = v216;
														v218 = and_r(v212, v217);
														v219 = bsl_r(v218, splat(if true { u32::MAX } else { 0 }), v204);
														v220 = orr_r(v205, v218);
														v221 = bic_r(v212, v220);
														v222 = bic_r(v221, v104);
														v223 = any(&v222);
														if v223 {
															v226 = ib432a3a2a06c30a2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v222, v117, v192, v190, v203);
															(v202, v203, v204, v205) = (v222, v226, v219, v220);
															continue 'l29;
														} else {
															v208 = v219;
															break 'b42;
														}
													} else {
														v208 = v204;
														break 'b42;
													}
												} else {
													v208 = v204;
													break 'b42;
												}
											}
											if v107 {
												v229 = and_r(v208, splat(1));
												v230 = add_r(a9, splat(12u32 as u32));
												v233 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v106, v230), 1);
												v239 = cne_r(v229, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v233.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v240 = bic_r(v106, v239);
												v241 = bsl_r(v240, splat(0u32 as u32), splat(1u32 as u32));
												v200 = v241;
												break 'b30;
											} else {
												v200 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v195 = i3536f3126c426e93(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v106, a1, v117, v130, a7, a8, a9);
										v196 = v195;
										v197 = bic_r(v106, v196);
										v198 = bsl_r(v197, splat(0u32 as u32), splat(1u32 as u32));
										v200 = v198;
										break 'b30;
									}
								}
								if v107 {
									'b52: {
										v244 = ceq_r(v200, splat(1u32 as u32));
										v247 = and_r(v244, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v248 = and_r(v106, v247);
										v249 = any(&v248);
										if v249 {
											i4d1d3a4ed957179f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v248, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v255 = bsl_r(v106, v200, v105);
									v77 = v255;
									break 'b10;
								} else {
									v77 = v105;
									break 'b10;
								}
							} else {
								v77 = v105;
								break 'b10;
							}
						}
					}
				}
				v134 = add_r(a9, splat(24u32 as u32));
				v137 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v106, v134), 1);
				v138 = i0745935a9654ebb9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v106, a1, v117, v130, a7, a8, a9);
				v139 = lo::<1, 2>(v138);
				v141 = lo::<1, 2>(shr64(v138, (32u64 as u32) % 64));
				v142 = ica2639bcc5423c5b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v106, v117, v141, v139);
				(v149, v150, v151) = (v106, v142, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v152 = any(&v149);
						if v152 {
							v158 = cne_r(v150, splat(4294967295u32 as u32));
							v159 = and_r(v149, v158);
							v160 = any(&v159);
							if v160 {
								'b39: {
									v163 = iff15f77504b8ef4e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, a1, v117, v130, a7, a8, a9, v150);
									v164 = v163;
									v165 = and_r(v159, v164);
									v166 = any(&v165);
									if v166 {
										'b45: {
											if ((a11 != 0u64)) {
												ief4f0b6d3379ca5e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v165, a7, a8, a11, add_r(a12, v151), splat((1i64 as i32) as u32), v137, v150);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v181 = bsl_r(v165, add_r(v151, splat(1u32 as u32)), v151);
										v172 = v181;
										break 'b39;
									} else {
										v172 = v151;
										break 'b39;
									}
								}
								v173 = bic_r(v159, v104);
								v174 = any(&v173);
								if v174 {
									v183 = ib432a3a2a06c30a2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v173, v117, v141, v139, v150);
									(v149, v150, v151) = (v173, v183, v172);
									continue 'l19;
								} else {
									v154 = v172;
									break 'b28;
								}
							} else {
								v154 = v151;
								break 'b28;
							}
						} else {
							v154 = v151;
							break 'b28;
						}
					}
					v155 = bsl_r(v106, v154, v105);
					v77 = v155;
					break 'b10;
				}
			} else {
				v77 = v105;
				break 'b10;
			}
		} else {
			v77 = splat(v54 as u32);
			break 'b10;
		}
	}
	return v77;
}

/// `wv_adder`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8024cb2387ce111b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v7: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: R<1>;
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
		v7 = 0u32;
		v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(((v13.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((v18.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 <= v22)) {
			(v25, v26, v27) = (0u32, v7, v5);
			'l3: loop {
				'b7: {
					v28 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, v25);
					v32 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v32 == a2)) {
						v42 = orr_r(v27, v1);
						(v45, v46) = (v42, v28);
						break 'b7;
					} else {
						(v45, v46) = (v27, v26);
						break 'b7;
					}
				}
				v47 = bic_r(v1, v45);
				v48 = any(&v47);
				if v48 {
					v50 = v25.wrapping_add(1u32);
					if v48 {
						if ((v50 <= v22)) {
							(v25, v26, v27) = (v50, v46, v45);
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
			(v35, v36) = (v5, v7);
			break 'b4;
		}
	}
	v37 = bic_r(v1, v35);
	return (if any(&v37) { 4294967295u32 } else { v36 });
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i802b13e23115af99(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v15 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, v14);
				v17 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, v15);
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v21 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `phase_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8033eea789c51934(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: u32, a4: R<1>, a5: u32, a6: u64) {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v30: i32;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v47: u32;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v105: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v191: bool;
	let mut v227: u32;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: u32;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v215: u64;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v224: u32;
	v3 = k;
	v13 = 0u32;
	v30 = 0i32;
	v31 = lda_u64(a1, v3);
	v33 = lda_u32(add64(a1, splat64(28u64 as u64)), v3);
	v34 = 4u32.wrapping_mul(a3);
	v38 = lda_u32(add64(v31, cat_w(add_r(v33, splat(v34 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v39 = lda_u64(a1, v3);
	v41 = lda_u32(add64(a1, splat64(32u64 as u64)), v3);
	v45 = lda_u32(add64(v39, cat_w(add_r(v41, splat(v34 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (0u32, splat(v30 as u32), splat(v13 as u32), splat(v13 as u32), v38, v45, splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32));
	'l1: loop {
		'b6: {
			v60 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v47) as u32), a4);
			v62 = clt_r(add_r(splat(v47 as u32), a4), splat(64u32 as u32));
			v63 = v62;
			v64 = and_r(v3, v63);
			v66 = lda_u32(add64(a0, splat64(204u64 as u64)), v64);
			v69 = and_r(v62, clt_r(v60, v66));
			v70 = and_r(v3, v69);
			v71 = bic_r(v3, v69);
			v72 = lda_u64(a1, v70);
			v74 = lda_u32(add64(a1, splat64(24u64 as u64)), v70);
			v75 = mul_r(splat(4u32 as u32), v60);
			v79 = lda_u32(add64(v72, cat_w(add_r(v74, v75), R([vdupq_n_u32(0); 1]))), v70);
			v81 = bsl_r(v71, splat((0i64 as i32) as u32), bsl_r(v70, v79, v48));
			v82 = fla((cx.fp as u64).wrapping_add(11264), 8);
			v84 = cne_r(v81, splat((0i64 as i32) as u32));
			v85 = and_r(v3, v84);
			v86 = bic_r(v3, v84);
			v88 = bsl_r(v86, splat(0u32 as u32), bsl_r(v85, splat(1u32 as u32), v49));
			v89 = fla((cx.fp as u64).wrapping_add(11520), 8);
			ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v88, a4, a5, a6);
			v91 = fla((cx.fp as u64).wrapping_add(17408), 8);
			cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(11264), (cx.fp as u64).wrapping_add(11520), &v3, 8);
			v94 = fla((cx.fp as u64).wrapping_add(11776), 8);
			v95 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v81.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
			v96 = v95;
			v97 = and_r(v3, v96);
			v98 = bic_r(v3, v96);
			v100 = bsl_r(v98, splat(0u32 as u32), bsl_r(v97, splat(1u32 as u32), v50));
			v101 = fla((cx.fp as u64).wrapping_add(12032), 8);
			ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v100, a4, a5, a6);
			cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(12032), &v3, 8);
			v105 = any(&v85);
			if v105 {
				'b7: {
					v107 = ld_u32(((cx.fp as u64).wrapping_add(11264)) as *const u8, iota(0), 8);
					v108 = add_r(v51, v107);
					v109 = ld_u32(((cx.fp as u64).wrapping_add(11776)) as *const u8, iota(0), 8);
					v110 = add_r(v52, v109);
					v111 = lda_u64(a1, v85);
					v112 = lda_u64(a1, v85);
					v114 = lda_u32(add64(a1, splat64(16u64 as u64)), v85);
					v116 = lda_u32(add64(a1, splat64(20u64 as u64)), v85);
					v118 = lda_u32(add64(v112, splat64(16u64 as u64)), v85);
					v120 = cne_r(v118, splat(0u32 as u32));
					v121 = and_r(v85, v120);
					v122 = bic_r(v85, v120);
					v124 = bsl_r(v122, v114, bsl_r(v121, v116, v53));
					v125 = bsl_r(v85, v124, v54);
					v129 = lda_u32(add64(v111, cat_w(add_r(v125, v75), R([vdupq_n_u32(0); 1]))), v85);
					v130 = lda_u64(a1, v85);
					v132 = lda_u32(add64(a1, splat64(36u64 as u64)), v85);
					v133 = mul_r(splat(4u32 as u32), v108);
					sta_u32(add64(v130, cat_w(add_r(v132, v133), R([vdupq_n_u32(0); 1]))), v85, v129);
					v138 = lda_u64(a1, v85);
					v140 = lda_u32(add64(a1, splat64(40u64 as u64)), v85);
					v143 = add64(v138, cat_w(add_r(v140, v133), R([vdupq_n_u32(0); 1])));
					v144 = and_r(v85, v96);
					v145 = bic_r(v85, v96);
					v147 = bsl_r(v145, splat(4294967295u32 as u32), bsl_r(v144, splat(1u32 as u32), v55));
					sta_u32(v143, v85, v147);
					v149 = lda_u64(a1, v85);
					v151 = lda_u32(add64(a1, splat64(48u64 as u64)), v85);
					sta_u32(add64(v149, cat_w(add_r(v151, v133), R([vdupq_n_u32(0); 1]))), v85, v110);
					v156 = add64(a0, splat64(184u64 as u64));
					v157 = lda_u64(v156, v144);
					v159 = lda_u32(add64(v157, splat64(12u64 as u64)), v144);
					v162 = and_r(v95, cne_r(v159, splat(0u32 as u32)));
					v163 = and_r(v85, v162);
					v164 = bic_r(v85, v162);
					v165 = any(&v163);
					if v165 {
						v181 = lda_u64(a1, v163);
						v183 = lda_u32(add64(a1, splat64(60u64 as u64)), v163);
						sta_u32(add64(v181, cat_w(add_r(v183, mul_r(splat(4u32 as u32), v110)), R([vdupq_n_u32(0); 1]))), v163, v129);
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v191 = any(&v164);
				if v191 {
					v193 = and_r(v164, v96);
					v194 = any(&v193);
					if v194 {
						v197 = lda_u64(v156, v193);
						v199 = lda_u32(add64(v197, splat64(0u64 as u64)), v193);
						v200 = bsl_r(v193, v199, v56);
						(v203, v204, v205) = (v193, 0u32, v57);
						'l18: loop {
							v206 = any(&v203);
							if v206 {
								v209 = clt_r(splat(v204 as u32), v200);
								v210 = and_r(v203, v209);
								v211 = any(&v210);
								if v211 {
									v215 = (((a2.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
									v217 = bsl_r(v210, splat(((v215 as u32)) as u32), v205);
									v218 = i534a883503425074(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v210, a0, v129, v204);
									v219 = add_r(v217, splat(40u32 as u32));
									v221 = i0ef08973f976084a(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v210, a2, v219, v110, v204, v218);
									if v211 {
										v224 = v204.wrapping_add(1u32);
										(v203, v204, v205) = (v210, v224, v217);
										continue 'l18;
									} else {
										(v168, v169, v170, v171, v172) = (v124, v125, v147, v200, v217);
										break 'b6;
									}
								} else {
									(v168, v169, v170, v171, v172) = (v124, v125, v147, v200, v205);
									break 'b6;
								}
							} else {
								(v168, v169, v170, v171, v172) = (v124, v125, v147, v200, v205);
								break 'b6;
							}
						}
					} else {
						(v168, v169, v170, v171, v172) = (v124, v125, v147, v56, v57);
						break 'b6;
					}
				} else {
					(v168, v169, v170, v171, v172) = (v124, v125, v147, v56, v57);
					break 'b6;
				}
			} else {
				(v168, v169, v170, v171, v172) = (v53, v54, v55, v56, v57);
				break 'b6;
			}
		}
		v173 = fla((cx.fp as u64).wrapping_add(11268), 8);
		v174 = ld_u32(((cx.fp as u64).wrapping_add(11268)) as *const u8, iota(0), 8);
		v175 = add_r(v51, v174);
		v176 = fla((cx.fp as u64).wrapping_add(11780), 8);
		v177 = ld_u32(((cx.fp as u64).wrapping_add(11780)) as *const u8, iota(0), 8);
		v178 = add_r(v52, v177);
		v179 = any(&v3);
		if v179 {
			v227 = v47.wrapping_add(a5);
			if v179 {
				if ((v227 < 64u32)) {
					(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v227, v81, v88, v100, v175, v178, v168, v169, v170, v171, v172);
					continue 'l1;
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

/// `packed_perm`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8042c01ac90228ad(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v11: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v48: R<1>;
	let mut v53: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v5, 0u32, splat64(v11 as u64), v9);
			'l3: loop {
				v35 = v24.wrapping_add(((v30.wrapping_mul(200u32) as u64)));
				v37 = (((base_on(&v29, (v35.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
				v39 = ceq_r(splat(v37 as u32), a1);
				v40 = and_r(v29, v39);
				v41 = bsl_w(v40, splat64(v35 as u64), v31);
				v42 = orr_r(v32, v40);
				v43 = bic_r(v29, v42);
				v44 = any(&v43);
				if v44 {
					v53 = v30.wrapping_add(1u32);
					if v44 {
						if ((v53 < v26)) {
							(v29, v30, v31, v32) = (v43, v53, v41, v42);
							continue 'l3;
						} else {
							(v46, v47) = (v42, v41);
							break 'b4;
						}
					} else {
						(v46, v47) = (v42, v41);
						break 'b4;
					}
				} else {
					(v46, v47) = (v42, v41);
					break 'b4;
				}
			}
		} else {
			(v46, v47) = (v9, splat64(v11 as u64));
			break 'b4;
		}
	}
	v48 = bic_r(v5, v46);
	return bsl_w(v48, splat64(0u64 as u64), v47);
}

/// `clif_f16_start`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80c2dc0c873c25a3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v8 = ibdc0c3fea26ad2ef(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

/// `merge_encsum_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80d9ffd81cde509a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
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
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v57: u32;
	let mut v55: u32;
	'b3: {
		v2 = k;
		v12 = (cx.fp as u64).wrapping_add(7424);
		v13 = (cx.fp as u64).wrapping_add(14080);
		ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v15 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 208);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		v19 = (((v13.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(20736);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v22);
		v24 = (cx.fp as u64).wrapping_add(22784);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v23, v19);
		v26 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v29);
		v32 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v33 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v32);
		v34 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (cx.fp as u64).wrapping_add(28416);
		i7ccc77f304018af5(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v33, v12, v38);
		v41 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			v55 = v46.wrapping_mul(v44).wrapping_mul(6u32);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}

/// `replaced_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80fa1d1d7c26a576(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v17: i64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v76: R<1>;
	let mut v160: R<1>;
	let mut v202: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v162: u32;
	let mut v167: u64;
	let mut v168: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v163: R<2>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v181: u32;
	let mut v224: R<1>;
	let mut v123: R<2>;
	let mut v106: R<1>;
	let mut v149: R<1>;
	let mut v230: R<2>;
	let mut v234: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<2>;
	let mut v236: u32;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v128: R<1>;
	let mut v245: bool;
	let mut v238: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v318: u32;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v141: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v262: R<1>;
	let mut v263: R<2>;
	let mut v334: R<1>;
	let mut v335: R<2>;
	let mut v396: R<1>;
	let mut v269: R<1>;
	let mut v270: R<2>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v339: R<1>;
	let mut v340: R<2>;
	let mut v398: u32;
	let mut v403: R<1>;
	let mut v405: u64;
	let mut v406: R<1>;
	let mut v289: R<2>;
	let mut v272: R<1>;
	let mut v315: R<1>;
	let mut v359: R<2>;
	let mut v342: R<1>;
	let mut v385: u32;
	let mut v399: R<1>;
	let mut v400: R<2>;
	let mut v274: R<1>;
	let mut v275: u32;
	let mut v276: R<2>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v293: u64;
	let mut v294: R<1>;
	let mut v344: R<1>;
	let mut v345: u32;
	let mut v346: R<2>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v363: u64;
	let mut v364: R<1>;
	let mut v419: u32;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v307: u32;
	let mut v377: u32;
	'b5: {
		v2 = k;
		v17 = 0i64;
		v19 = a2.wrapping_add(600u64);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v21 = mul_r(splat(4u32 as u32), a3);
		v22 = cat_w(v21, R([vdupq_n_u32(0); 1]));
		v26 = ld_u32((0u64.wrapping_add((v20 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v21), 1);
		v28 = ceq_r(v26, splat((0i64 as i32) as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (((v19 as u64)) as *const u64).read_unaligned();
				v37 = ld_u32((0u64.wrapping_add((v33 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v30, v21), 1);
				v39 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v37.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v40 = and_r(v30, v39);
				v41 = any(&v40);
				if v41 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v41 {
									v61 = fla((cx.fp as u64).wrapping_add(7680), 352);
									v62 = fla((cx.fp as u64).wrapping_add(18944), 352);
									i533dd6da0993f763(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v40, a0, splat(a1 as u32), a2, a3, a5);
									v64 = fla((cx.fp as u64).wrapping_add(60928), 352);
									cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(60928), &v40, 352);
									cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(18944), &v40, 352);
									v67 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v40, v61);
									(v70, v71, v72, v73) = (v40, v67, splat(0u32 as u32), splat64(v17 as u64));
									'l18: loop {
										'b31: {
											v74 = any(&v70);
											if v74 {
												v82 = cne_r(v71, splat(4294967295u32 as u32));
												v83 = and_r(v70, v82);
												v84 = any(&v83);
												if v84 {
													'b45: {
														v87 = i81f3440a8624d04a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v83, a0, a1, v71, a2, a3, a5);
														v88 = v87;
														v89 = and_r(v83, v88);
														v90 = any(&v89);
														if v90 {
															'b54: {
																if ((a6 != 0u64)) {
																	'b63: {
																		if v90 {
																			if ((0u32 < a4)) {
																				(v108, v109, v110) = (v89, 0u32, v73);
																				'l69: loop {
																					v111 = add_r(a7, v72);
																					v112 = ifd74ffb30fe17fb6(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v108, splat64(a0 as u64), splat(a1 as u32), v71);
																					v113 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i440a965f15109a5e(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v108, splat64(a0 as u64), v112);
																					v115 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v108, 80);
																					v117 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v108, v113, v71, splat(v109 as u32));
																					v118 = bsl_w(v108, v117, v110);
																					i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v108, a6, v111, v109, v118);
																					v120 = bic_r(v108, v29);
																					v121 = any(&v120);
																					if v121 {
																						v141 = v109.wrapping_add(1u32);
																						if v121 {
																							if ((v141 < a4)) {
																								(v108, v109, v110) = (v120, v141, v118);
																								continue 'l69;
																							} else {
																								v123 = v118;
																								break 'b63;
																							}
																						} else {
																							v123 = v118;
																							break 'b63;
																						}
																					} else {
																						v123 = v118;
																						break 'b63;
																					}
																				}
																			} else {
																				v123 = v73;
																				break 'b63;
																			}
																		} else {
																			v123 = v73;
																			break 'b63;
																		}
																	}
																	v124 = bic_r(v89, v29);
																	v125 = add_r(a7, v72);
																	v127 = (((base_on(&v124, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v128 = mul_r(splat(4u32 as u32), v125);
																	{ let i = words1(v128); stj_u32(v124, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v127 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i281c055aa4d9e46a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v124, a6, v125, (-1i64 as i32));
																	(v103, v104) = (v124, v123);
																	break 'b54;
																} else {
																	(v103, v104) = (v89, v73);
																	break 'b54;
																}
															}
															v106 = bsl_r(v103, add_r(v72, splat(1u32 as u32)), v72);
															(v96, v97) = (v106, v104);
															break 'b45;
														} else {
															(v96, v97) = (v72, v73);
															break 'b45;
														}
													}
													v98 = bic_r(v83, v29);
													v99 = any(&v98);
													if v99 {
														v149 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v98, v61);
														(v70, v71, v72, v73) = (v98, v149, v96, v97);
														continue 'l18;
													} else {
														v76 = v96;
														break 'b31;
													}
												} else {
													v76 = v72;
													break 'b31;
												}
											} else {
												v76 = v72;
												break 'b31;
											}
										}
										v77 = bic_r(v40, v29);
										v78 = bsl_r(v77, v76, splat(0u32 as u32));
										v79 = orr_r(v29, v77);
										(v49, v50) = (v79, v78);
										break 'b8;
									}
								} else {
									(v49, v50) = (v29, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v54 = orr_r(v29, v40);
					(v49, v50) = (v54, splat(0u32 as u32));
					break 'b8;
				} else {
					(v49, v50) = (v29, splat(0u32 as u32));
					break 'b8;
				}
			}
			v51 = bic_r(v30, v49);
			v52 = any(&v51);
			if v52 {
				if ((a1 == 4294967295u32)) {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v52 {
									if ((0u32 < a4)) {
										v162 = 0u32;
										'l39: loop {
											v163 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a2, a3, v162);
											i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a6, a7, v162, v163);
											if v52 {
												v181 = v162.wrapping_add(1u32);
												if v52 {
													if ((v181 < a4)) {
														v162 = v181;
														continue 'l39;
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
								} else {
									break 'b34;
								}
							}
							v167 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v168 = mul_r(splat(4u32 as u32), a7);
							{ let i = words1(v168); stj_u32(v51, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v167 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i281c055aa4d9e46a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v51, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v160 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v160;
					break 'b5;
				} else {
					if v52 {
						v189 = fla((cx.fp as u64).wrapping_add(7424), 352);
						v190 = fla((cx.fp as u64).wrapping_add(18688), 352);
						i533dd6da0993f763(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a0, splat(a1 as u32), a2, a3, a5);
						v192 = fla((cx.fp as u64).wrapping_add(60928), 352);
						cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(60928), &v51, 352);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(18688), &v51, 352);
						v195 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, v189);
						(v198, v199, v200, v201) = (v51, v195, v50, v49);
						'l28: loop {
							'b42: {
								v202 = any(&v198);
								if v202 {
									v210 = cne_r(v199, splat(4294967295u32 as u32));
									v211 = and_r(v198, v210);
									v212 = any(&v211);
									if v212 {
										v215 = i81f3440a8624d04a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v211, a0, a1, v199, a2, a3, a4);
										v216 = v215;
										v217 = and_r(v211, v216);
										v218 = bsl_r(v217, splat(0u32 as u32), v200);
										v219 = orr_r(v201, v217);
										v220 = bic_r(v211, v219);
										v221 = any(&v220);
										if v221 {
											v224 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v220, v189);
											(v198, v199, v200, v201) = (v220, v224, v218, v219);
											continue 'l28;
										} else {
											(v204, v205) = (v219, v218);
											break 'b42;
										}
									} else {
										(v204, v205) = (v201, v200);
										break 'b42;
									}
								} else {
									(v204, v205) = (v201, v200);
									break 'b42;
								}
							}
							v206 = bic_r(v51, v204);
							v207 = any(&v206);
							if v207 {
								'b74: {
									if ((a5 > 0u32)) {
										v230 = fla((cx.fp as u64).wrapping_add(30208), 352);
										i533dd6da0993f763(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v206, a0, splat(a1 as u32), a2, a3, a5);
										cpyb((cx.fp as u64).wrapping_add(30208), (cx.fp as u64).wrapping_add(60928), &v206, 352);
										cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(30208), &v206, 352);
										v234 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v206, v189);
										(v241, v242, v243, v244) = (v206, v234, splat(0u32 as u32), splat64(v17 as u64));
										'l66: loop {
											v245 = any(&v241);
											if v245 {
												v248 = cne_r(v242, splat(4294967295u32 as u32));
												v249 = and_r(v241, v248);
												v250 = any(&v249);
												if v250 {
													'b95: {
														v253 = i81f3440a8624d04a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v249, a0, a1, v242, a2, a3, a5);
														v254 = v253;
														v255 = and_r(v249, v254);
														v256 = any(&v255);
														if v256 {
															'b104: {
																if ((a6 != 0u64)) {
																	'b115: {
																		if v256 {
																			if ((0u32 < a4)) {
																				(v274, v275, v276) = (v255, 0u32, v244);
																				'l123: loop {
																					v277 = add_r(a7, v243);
																					v278 = ifd74ffb30fe17fb6(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v274, splat64(a0 as u64), splat(a1 as u32), v242);
																					v279 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i440a965f15109a5e(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v274, splat64(a0 as u64), v278);
																					v281 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v274, 80);
																					v283 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v274, v279, v242, splat(v275 as u32));
																					v284 = bsl_w(v274, v283, v276);
																					i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v274, a6, v277, v275, v284);
																					v286 = bic_r(v274, v204);
																					v287 = any(&v286);
																					if v287 {
																						v307 = v275.wrapping_add(1u32);
																						if v287 {
																							if ((v307 < a4)) {
																								(v274, v275, v276) = (v286, v307, v284);
																								continue 'l123;
																							} else {
																								v289 = v284;
																								break 'b115;
																							}
																						} else {
																							v289 = v284;
																							break 'b115;
																						}
																					} else {
																						v289 = v284;
																						break 'b115;
																					}
																				}
																			} else {
																				v289 = v244;
																				break 'b115;
																			}
																		} else {
																			v289 = v244;
																			break 'b115;
																		}
																	}
																	v290 = bic_r(v255, v204);
																	v291 = add_r(a7, v243);
																	v293 = (((base_on(&v290, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v294 = mul_r(splat(4u32 as u32), v291);
																	{ let i = words1(v294); stj_u32(v290, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v293 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i281c055aa4d9e46a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v290, a6, v291, (-1i64 as i32));
																	(v269, v270) = (v290, v289);
																	break 'b104;
																} else {
																	(v269, v270) = (v255, v244);
																	break 'b104;
																}
															}
															v272 = bsl_r(v269, add_r(v243, splat(1u32 as u32)), v243);
															(v262, v263) = (v272, v270);
															break 'b95;
														} else {
															(v262, v263) = (v243, v244);
															break 'b95;
														}
													}
													v264 = bic_r(v249, v204);
													v265 = any(&v264);
													if v265 {
														v315 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v264, v189);
														(v241, v242, v243, v244) = (v264, v315, v262, v263);
														continue 'l66;
													} else {
														v238 = v262;
														break 'b74;
													}
												} else {
													v238 = v243;
													break 'b74;
												}
											} else {
												v238 = v243;
												break 'b74;
											}
										}
									} else {
										v236 = id110e1a5906b0abf(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v206, a0, a1);
										if v207 {
											if ((0u32 < v236)) {
												(v318, v319, v320) = (0u32, splat(0u32 as u32), splat64(v17 as u64));
												'l79: loop {
													'b98: {
														v321 = i4f8884363a305f9d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v206, a0, a1, v318);
														v322 = v321;
														v323 = and_r(v206, v322);
														v324 = any(&v323);
														if v324 {
															'b109: {
																if ((a6 != 0u64)) {
																	'b118: {
																		if v324 {
																			if ((0u32 < a4)) {
																				(v344, v345, v346) = (v323, 0u32, v320);
																				'l124: loop {
																					v347 = add_r(a7, v319);
																					v348 = ifd74ffb30fe17fb6(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v344, splat64(a0 as u64), splat(a1 as u32), splat(v318 as u32));
																					v349 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i440a965f15109a5e(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v344, splat64(a0 as u64), v348);
																					v351 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v344, 80);
																					v353 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v344, v349, splat(v318 as u32), splat(v345 as u32));
																					v354 = bsl_w(v344, v353, v346);
																					i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v344, a6, v347, v345, v354);
																					v356 = bic_r(v344, v204);
																					v357 = any(&v356);
																					if v357 {
																						v377 = v345.wrapping_add(1u32);
																						if v357 {
																							if ((v377 < a4)) {
																								(v344, v345, v346) = (v356, v377, v354);
																								continue 'l124;
																							} else {
																								v359 = v354;
																								break 'b118;
																							}
																						} else {
																							v359 = v354;
																							break 'b118;
																						}
																					} else {
																						v359 = v354;
																						break 'b118;
																					}
																				}
																			} else {
																				v359 = v320;
																				break 'b118;
																			}
																		} else {
																			v359 = v320;
																			break 'b118;
																		}
																	}
																	v360 = bic_r(v323, v204);
																	v361 = add_r(a7, v319);
																	v363 = (((base_on(&v360, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v364 = mul_r(splat(4u32 as u32), v361);
																	{ let i = words1(v364); stj_u32(v360, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v363 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i281c055aa4d9e46a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v360, a6, v361, (-1i64 as i32));
																	(v339, v340) = (v360, v359);
																	break 'b109;
																} else {
																	(v339, v340) = (v323, v320);
																	break 'b109;
																}
															}
															v342 = bsl_r(v339, add_r(v319, splat(1u32 as u32)), v319);
															(v334, v335) = (v342, v340);
															break 'b98;
														} else {
															(v334, v335) = (v319, v320);
															break 'b98;
														}
													}
													if v207 {
														v385 = v318.wrapping_add(1u32);
														if v207 {
															if ((v385 < v236)) {
																(v318, v319, v320) = (v385, v334, v335);
																continue 'l79;
															} else {
																v238 = v334;
																break 'b74;
															}
														} else {
															v238 = v334;
															break 'b74;
														}
													} else {
														v238 = v334;
														break 'b74;
													}
												}
											} else {
												v238 = splat(0u32 as u32);
												break 'b74;
											}
										} else {
											v238 = splat(0u32 as u32);
											break 'b74;
										}
									}
								}
								'b90: {
									if ((a6 != 0u64)) {
										'b101: {
											if v207 {
												if ((0u32 < a4)) {
													v398 = 0u32;
													'l112: loop {
														v399 = add_r(a7, v238);
														v400 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v206, a2, a3, v398);
														i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v206, a6, v399, v398, v400);
														if v207 {
															v419 = v398.wrapping_add(1u32);
															if v207 {
																if ((v419 < a4)) {
																	v398 = v419;
																	continue 'l112;
																} else {
																	break 'b101;
																}
															} else {
																break 'b101;
															}
														} else {
															break 'b101;
														}
													}
												} else {
													break 'b101;
												}
											} else {
												break 'b101;
											}
										}
										v403 = add_r(a7, v238);
										v405 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v406 = mul_r(splat(4u32 as u32), v403);
										{ let i = words1(v406); stj_u32(v206, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v405 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i281c055aa4d9e46a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v206, a6, v403, (1i64 as i32));
										break 'b90;
									} else {
										break 'b90;
									}
								}
								v396 = bsl_r(v206, add_r(v238, splat(1u32 as u32)), v205);
								v44 = v396;
								break 'b5;
							} else {
								v44 = v205;
								break 'b5;
							}
						}
					} else {
						v44 = v50;
						break 'b5;
					}
				}
			} else {
				v44 = v50;
				break 'b5;
			}
		} else {
			v44 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v44;
}

/// `text_hex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i810047f1ee295a69(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v22: u8;
	let mut v30: u32;
	let mut v27: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v51: u32;
	let mut v44: u8;
	let mut v45: u32;
	let mut v46: u32;
	let mut v52: R<1>;
	let mut v54: u32;
	let mut v63: u32;
	let mut v60: u32;
	let mut v66: u32;
	let mut v69: R<1>;
	let mut v76: R<1>;
	let mut v77: u32;
	let mut v78: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v86: u32;
	'b5: {
		v4 = k;
		v11 = 0u32;
		v12 = R([vdupq_n_u32(0); 1]);
		if ((a1 < a2)) {
			v22 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
			if ((((v22 as i32)) == (43i64 as i32))) {
				v27 = a1.wrapping_add(1u32);
				v30 = v27;
				break 'b5;
			} else {
				v30 = a1;
				break 'b5;
			}
		} else {
			v30 = a1;
			break 'b5;
		}
	}
	'b8: {
		if ((v30 == a2)) {
			v36 = 4294967295u32;
			break 'b8;
		} else {
			'b12: {
				if ((v30 < a2)) {
					(v38, v39, v40, v41) = (v30, v11, v12, 0u64);
					'l11: loop {
						'b15: {
							v44 = (((a0.wrapping_add(((v38 as u64))) as u64)) as *const u8).read_unaligned();
							v45 = (v44 as u32);
							v46 = v45.wrapping_sub(48u32);
							if ((v46 < 10u32)) {
								v63 = v46;
								break 'b15;
							} else {
								v60 = ((v45 | 32u32)).wrapping_sub(97u32);
								if ((v60 < 6u32)) {
									v66 = v60.wrapping_add(10u32);
									v63 = v66;
									break 'b15;
								} else {
									v63 = 16u32;
									break 'b15;
								}
							}
						}
						'b20: {
							if ((v63 == 16u32)) {
								v69 = orr_r(v40, v4);
								(v76, v77, v78) = (v69, 4294967295u32, v41);
								break 'b20;
							} else {
								v71 = v41.wrapping_mul(16u64);
								v73 = v71.wrapping_add(((v63 as u64)));
								if ((v73 > 4294967295u64)) {
									v82 = orr_r(v40, v4);
									(v76, v77, v78) = (v82, 4294967295u32, v73);
									break 'b20;
								} else {
									(v76, v77, v78) = (v40, v39, v73);
									break 'b20;
								}
							}
						}
						v79 = bic_r(v4, v76);
						v80 = any(&v79);
						if v80 {
							v86 = if any(&v79) { v38.wrapping_add(1u32) } else { v38 };
							if v80 {
								if ((v86 < a2)) {
									(v38, v39, v40, v41) = (v86, v77, v76, v78);
									continue 'l11;
								} else {
									(v49, v50, v51) = (v76, v78, v77);
									break 'b12;
								}
							} else {
								(v49, v50, v51) = (v76, v78, v77);
								break 'b12;
							}
						} else {
							(v49, v50, v51) = (v76, v78, v77);
							break 'b12;
						}
					}
				} else {
					(v49, v50, v51) = (v12, 0u64, v11);
					break 'b12;
				}
			}
			v52 = bic_r(v4, v49);
			v54 = if any(&v52) { ((v50 as u32)) } else { v51 };
			v36 = v54;
			break 'b8;
		}
	}
	return v36;
}

/// `wv_head_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i810a92749d9ea4ef(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	v0 = k;
	v15 = add_r(a8, splat(8u32 as u32));
	v18 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v15), 1);
	(v20, v21) = (v0, 0u32);
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(splat(v21 as u32), v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				v32 = add64(a9, splat64((((v21 as u64)).wrapping_mul(8u64)) as u64));
				v33 = i6f9f7413faa4da04(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v26, a0, a1, a2, a3, a4, a5, a6, a7, a8, v21);
				sta_u64(v32, v26, v33);
				if v27 {
					v37 = v21.wrapping_add(1u32);
					(v20, v21) = (v26, v37);
					continue 'l1;
				} else {
					return v18;
				}
			} else {
				return v18;
			}
		} else {
			return v18;
		}
	}
}

/// `order_passes`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i811ae545cbbd91de(cx: Cx) {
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
	ic641952e7cfa51a1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_enckeys_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8159e9b7025b0634(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: u64;
	let mut v108: u64;
	let mut v110: u64;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = (cx.fp as u64).wrapping_add(19968);
			v108 = (cx.fp as u64).wrapping_add(26624);
			ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, true);
			v110 = (cx.fp as u64).wrapping_add(75776);
			core::ptr::copy((v110 as u64) as *const u8, (v108 as u64) as *mut u8, 208);
			core::ptr::copy((v108 as u64) as *const u8, (v107 as u64) as *mut u8, 208);
			v114 = (((v108.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v115 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v116 = v62.wrapping_add(4u64);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v118 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v117);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			icf65332207aff7f6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v118, splat(v114 as u32));
			v121 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v116 as u64)) as *const u32).read_unaligned();
			v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v128 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(40960), 104);
			idb6ae9ee3f4ae7ce(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v129, v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44288), 352);
			id6941c1043a4e336(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v107 as u64), v115, v125, v126);
			v142 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v95, 352);
			ifeb8b8259b216c03(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `wave_semi_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i817f1e14e56c7ca6(cx: Cx) {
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
	i161ba4b0620fff62(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_size_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81b7473138b20290(cx: Cx) {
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
	ibed803ad23c673f4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_source_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81ce4cfcd49d9f08(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: R<1>;
	let mut v163: u32;
	let mut v167: R<1>;
	let mut v169: R<2>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v10, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v10, v102);
		v104 = bic_r(v10, v103);
		v105 = any(&v104);
		if v105 {
			v117 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v118 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v117);
			v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v120);
			v122 = v71.wrapping_add(20u64);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v123);
			v125 = (((v74 as u64)) as *const u32).read_unaligned();
			v126 = ieefdbdf2e071fce6(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v118, v124, v121, v85, v125, 1u32);
			v128 = ceq_r(v126, splat(4294967295u32 as u32));
			v129 = and_r(v104, v128);
			v130 = orr_r(v103, v129);
			v131 = bic_r(v104, v130);
			v132 = any(&v131);
			if v132 {
				v135 = (cx.fp as u64).wrapping_add(20736);
				v136 = v71.wrapping_add(24u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v137);
				v140 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v140);
				v143 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v145 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v146 = (cx.fp as u64).wrapping_add(22272);
				i16afd95ad9d3b1fa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, v138, v141, 8u32, v143, v145);
				v148 = (cx.fp as u64).wrapping_add(27648);
				core::ptr::copy((v148 as u64) as *const u8, (v146 as u64) as *mut u8, 48);
				core::ptr::copy((v146 as u64) as *const u8, (v135 as u64) as *mut u8, 48);
				v152 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v153 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v152);
				v155 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v156 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v155);
				v157 = (((v122 as u64)) as *const u32).read_unaligned();
				v158 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v157);
				v159 = (((v136 as u64)) as *const u32).read_unaligned();
				v160 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v159);
				v161 = i5dd73140062790da(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v118, v153, v156, v158, v160, v135, v121, v85, v126, 1u32, 0u64, 0u32);
				v163 = (((v121.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v167 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v163 as u32), v85), splat(3u32 as u32))));
				v169 = add64(splat64(v121 as u64), cat_w(v167, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v167); stj_u32(v131, orr_r(splat(268435456u32 as u32), v161), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `same_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81f3440a8624d04a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: R<1>, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: i64;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: R<1>;
	let mut v44: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = 0i64;
		v13 = false;
		if ((0u32 < a5)) {
			(v16, v17, v18, v19, v20) = (v2, 0u32, splat64(v12 as u64), splat(if v13 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v21 = i212108cf5a708271(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, a0, a1, a2);
				v22 = fla((cx.fp as u64).wrapping_add(14080), 80);
				if1bdfcb72010a4c0(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, a0, v21);
				v24 = fla((cx.fp as u64).wrapping_add(26112), 80);
				cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v16, 80);
				v26 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, v22, a2, splat(v17 as u32));
				v27 = bsl_w(v16, v26, v18);
				v28 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v16, a3, a4, v17);
				v30 = ne64(v27, v28);
				v31 = and_r(v16, v30);
				v32 = bsl_r(v31, splat(if false { u32::MAX } else { 0 }), v19);
				v33 = orr_r(v20, v31);
				v34 = bic_r(v16, v33);
				v35 = any(&v34);
				if v35 {
					v44 = v17.wrapping_add(1u32);
					if v35 {
						if ((v44 < a5)) {
							(v16, v17, v18, v19, v20) = (v34, v44, v27, v32, v33);
							continue 'l3;
						} else {
							(v37, v38) = (v33, v32);
							break 'b4;
						}
					} else {
						(v37, v38) = (v33, v32);
						break 'b4;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (v10, splat(if v13 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v39 = bic_r(v2, v37);
	return bsl_r(v39, splat(if true { u32::MAX } else { 0 }), v38);
}

/// `wave_head_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i820bd227d412e113(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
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
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u32;
	let mut v137: R<1>;
	let mut v138: u64;
	let mut v139: u32;
	let mut v143: R<1>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: R<2>;
	let mut v170: u64;
	let mut v173: u64;
	let mut v174: u32;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<1>;
	let mut v193: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v203: R<1>;
	let mut v204: u64;
	let mut v209: bool;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v218: R<1>;
	let mut v219: u64;
	v11 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(42496);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v11, v98);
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
		v109 = and_r(v11, v108);
		v110 = bic_r(v11, v109);
		v111 = any(&v110);
		if v111 {
			'b13: {
				v123 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, v123);
				v126 = (((v77.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v127 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, v126);
				v129 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v130 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, v129);
				v132 = (((v77.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v133 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, v132);
				v135 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v136 = (((v80 as u64)) as *const u32).read_unaligned();
				v137 = i49762a983e4dd470(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v130, v133, v124, v91, v136, v135);
				v138 = v124.wrapping_add(324u64);
				v139 = (((v138 as u64)) as *const u32).read_unaligned();
				v143 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v139 as u32), v91), splat(3u32 as u32))));
				v145 = add64(splat64(v124 as u64), cat_w(v143, R([vdupq_n_u32(0); 1])));
				v146 = cne_r(v137, splat(4294967295u32 as u32));
				v148 = and_r(v146, cne_r(v137, splat(4294967294u32 as u32)));
				v150 = and_r(v148, cne_r(v137, splat(4294967293u32 as u32)));
				v153 = and_r(v150, cne_r(v137, splat(4294967292u32 as u32)));
				v154 = bic_r(v110, v153);
				{ let i = words1(v143); stj_u32(v110, bsl_r(v154, splat(0u32 as u32), splat(1610612737u32 as u32)), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v158 = ceq_r(v137, splat(4294967294u32 as u32));
				v159 = and_r(v110, v158);
				v160 = bic_r(v110, v158);
				v161 = any(&v159);
				if v161 {
					v164 = fla((cx.fp as u64).wrapping_add(21504), 48);
					v166 = (((v77.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v167 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v159, v63, v166);
					v168 = fla((cx.fp as u64).wrapping_add(23040), 48);
					i16afd95ad9d3b1fa(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v159, v77, v127, v167, 5u32, v135, 2u32);
					v170 = (cx.fp as u64).wrapping_add(28672);
					cpy(at((cx.fp as u64).wrapping_add(23040), iota(0), 48), [(v170 as u64); 8], &v159, 48);
					cpyb((cx.fp as u64).wrapping_add(21504), (cx.fp as u64).wrapping_add(23040), &v159, 48);
					v173 = v127.wrapping_add(448u64);
					v174 = (((v138 as u64)) as *const u32).read_unaligned();
					v178 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v174 as u32), v91), splat(1u32 as u32))));
					v181 = ld_u32((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v159, v178), 1);
					v184 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v181), splat(2u32 as u32)));
					v186 = add64(splat64(v173 as u64), cat_w(v184, R([vdupq_n_u32(0); 1])));
					v187 = ibd4d95ed2594f1b2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v159, v63, v130, v133, v164, v124, v91);
					{ let a = at(0u64.wrapping_add((v173 as u64)), v184, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v187)))); let ys = [0; 8]; let b = bits(&v159); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v193 = any(&v160);
			if v193 {
				'b18: {
					v196 = ceq_r(v137, splat(4294967293u32 as u32));
					v197 = and_r(v160, v196);
					v198 = bic_r(v160, v196);
					v199 = any(&v197);
					if v199 {
						{ let a = [(v127.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(1u32 as u32)); let b = bits(&v197); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						v204 = v88.wrapping_add(360u64);
						(((v204 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 1u32)));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v209 = any(&v198);
				if v209 {
					v212 = ceq_r(v137, splat(4294967292u32 as u32));
					v213 = and_r(v198, v212);
					v214 = any(&v213);
					if v214 {
						{ let a = [(v127.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v213); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						v219 = v88.wrapping_add(360u64);
						(((v219 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 4u32)));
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
}

/// `replace_rows_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82141349528a2365(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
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
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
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

/// `ic_run_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8238a1fbb0f6a8ce(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v66: R<1>;
	let mut v68: u64;
	let mut v71: u64;
	'b3: {
		v7 = k;
		v10 = 0u32;
		v16 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = cge_r(a1, splat(v18 as u32));
		v21 = and_r(v7, v20);
		v22 = bic_r(v7, v20);
		v23 = any(&v21);
		if v23 {
			v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = v10;
			break 'b3;
		}
	}
	'b8: {
		v30 = any(&v22);
		if v30 {
			'b9: {
				v32 = i4d81e59d69a1dbb6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v22, a0);
				v33 = cat_w(a1, R([vdupq_n_u32(0); 1]));
				v34 = (v16 as u64);
				v35 = mul64(v33, splat64(v34 as u64));
				if ((v16 == 0u32)) {
					v44 = 0u64;
					break 'b9;
				} else {
					if ((v16 >= 64u32)) {
						v68 = (!0u64);
						v44 = v68;
						break 'b9;
					} else {
						v71 = 1u64.wrapping_shl(v34 as u32).wrapping_sub(1u64);
						v44 = v71;
						break 'b9;
					}
				}
			}
			v46 = lo::<1, 2>(shr64(v35, (6u64 as u32) % 64));
			v48 = lo::<1, 2>(and_r(v35, splat64(63u64 as u64)));
			v49 = mul_r(splat(8u32 as u32), v46);
			v52 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v49), 1);
			v53 = add_r(v49, splat(8u32 as u32));
			v56 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v53), 1);
			v58 = shrv64(v52, and_r(lo::<1, 2>(cat_w(v48, R([vdupq_n_u32(0); 1]))), splat(63)));
			v59 = shl64(v56, (1u64 as u32) % 64);
			v66 = bsl_r(v22, (lo::<1, 2>(and_r(orr_r(v58, shlv64(v59, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v48), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v44 as u64)))), splat(v29 as u32));
			v39 = v66;
			break 'b8;
		} else {
			v39 = splat(v29 as u32);
			break 'b8;
		}
	}
	return v39;
}

/// `merge_segments_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i825e0aa7900ced6f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 7] != 0);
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
								v143 = iba0fcaebb2aa414f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82774ce1c3f9473c(cx: Cx) {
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
	id185f53580556353(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `chains_finish_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8277dc96cc1aaa00(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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

/// `consolidate_ranges_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82b34f0087f34e84(cx: Cx) {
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
	i87b4a7d9e7214073(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

