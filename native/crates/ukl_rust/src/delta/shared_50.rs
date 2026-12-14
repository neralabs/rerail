//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_filter_scan_inner`, called.
pub(super) unsafe extern "C" fn i7f6fc21dca6e2fe4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v12: R<2>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v137: R<2>;
	let mut v138: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v153: u32;
	let mut v160: u32;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v170: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v190: u32;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v201: u32;
	let mut v196: u32;
	let mut v197: u64;
	let mut v199: u32;
	let mut v186: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u32;
	let mut v207: u32;
	let mut v212: u64;
	let mut v213: bool;
	let mut v222: u64;
	let mut v223: bool;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v236: u32;
	let mut v237: u64;
	let mut v239: u32;
	let mut v240: u64;
	let mut v243: R<2>;
	let mut v244: u32;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v258: u64;
	let mut v259: u32;
	let mut v266: u32;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v276: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v284: u32;
	let mut v290: u64;
	let mut v295: R<2>;
	let mut v297: u32;
	let mut v303: u64;
	let mut v308: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v310: u32;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(41984);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(25088), v12[0], v12[1], v62.wrapping_sub(v63));
	v66 = fla((fp as u64).wrapping_add(7936), 176);
	v67 = (l64(v66)[first(&v12) & 7] as u64);
	core::ptr::copy((v67 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v69 = i21caf6f2fed31640(cx, fp.wrapping_add(25088), v12[0], v12[1], a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = i7ae4700ab417ae6a(cx, fp.wrapping_add(25088), v12[0], v12[1], v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v60) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v90 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 != 0u32);
			if v91 {
				v98 = v91;
				break 'b5;
			} else {
				v95 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v96 = (v95 != 0u32);
				v98 = v96;
				break 'b5;
			}
		}
		if v98 {
			return ;
		} else {
			v103 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v108 = (((v87.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v103, splat(v108 as u32));
			v111 = and_r(v12, v110);
			v112 = bic_r(v12, v111);
			v113 = any(&v112);
			if v113 {
				v116 = cne_r(v103, splat(0u32 as u32));
				v117 = and_r(v112, v116);
				v118 = orr_r(v111, v117);
				v119 = bic_r(v112, v118);
				v120 = any(&v119);
				if v120 {
					v124 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v125 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v124);
					v127 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v128 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v127);
					v130 = (((v128.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v132 = (((v125.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
					v133 = 4u32.wrapping_add(v132);
					v134 = (((v80 as u64)) as *const u32).read_unaligned();
					(v137, v138, v139, v140) = (v119, 0u32, splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v141 = any(&v137);
							if v141 {
								v147 = splat(if ((v138 < v130)) { u32::MAX } else { 0 });
								v148 = and_r(v137, v147);
								v149 = any(&v148);
								if v149 {
									'b24: {
										v153 = (((v128.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v160 = (((v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v153.wrapping_mul(v138).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v163 = splat(if ((v160.wrapping_shr(28u32 as u32) != 5u32)) { u32::MAX } else { 0 });
										v164 = and_r(v148, v163);
										v165 = bic_r(v148, v164);
										v166 = bic_r(v165, v118);
										v167 = any(&v166);
										if v167 {
											v170 = ib54aaa70aa288198(cx, fp.wrapping_add(25088), v166[0], v166[1], v125, v128, v138, v134);
											if v170 {
												v180 = bsl_r(v166, add_r(v139, splat(((v160 & 268435455u32)) as u32)), v139);
												(v173, v174) = (v180, v140);
												break 'b24;
											} else {
												v184 = bsl_r(v166, add_r(v140, splat(((v160 & 268435455u32)) as u32)), v140);
												(v173, v174) = (v139, v184);
												break 'b24;
											}
										} else {
											(v173, v174) = (v139, v140);
											break 'b24;
										}
									}
									v175 = bic_r(v148, v118);
									v176 = any(&v175);
									if v176 {
										v186 = v138.wrapping_add(1u32);
										(v137, v138, v139, v140) = (v175, v186, v173, v174);
										continue 'l12;
									} else {
										(v143, v144) = (v174, v173);
										break 'b17;
									}
								} else {
									(v143, v144) = (v140, v139);
									break 'b17;
								}
							} else {
								(v143, v144) = (v140, v139);
								break 'b17;
							}
						}
						if v120 {
							'b29: {
								v190 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v190 != 0u32)) {
									v201 = 0u32;
									break 'b29;
								} else {
									v196 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v197 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v196);
									v199 = (((v197.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v201 = v199;
									break 'b29;
								}
							}
							v202 = v77.wrapping_add(28u64);
							v203 = (((v202 as u64)) as *const u32).read_unaligned();
							v204 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v203);
							v206 = (((v204.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v207 = 4u32.wrapping_mul(v133);
							v212 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v207 as u32), add_r(splat(v201 as u32), v143))), R([vdupq_n_u32(0); 2])))[first(&v119) & 7] as u64);
							v213 = i03eb0679bee478b4(cx, fp.wrapping_add(25088), v119[0], v119[1], v88, 4u32, v212);
							if ((!v213)) {
								return ;
							} else {
								if v120 {
									v222 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v207 as u32), add_r(splat(v206 as u32), v144))), R([vdupq_n_u32(0); 2])))[first(&v119) & 7] as u64);
									v223 = i03eb0679bee478b4(cx, fp.wrapping_add(25088), v119[0], v119[1], v88, 7u32, v222);
									if ((!v223)) {
										return ;
									} else {
										if v120 {
											v230 = (((v77.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v231 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v230);
											id2b0a6f23011b919(cx, fp.wrapping_add(25088), v119[0], v119[1], v125, v128, v231, v130, v134, 5u32);
											v234 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v235 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v234);
											v236 = (((v202 as u64)) as *const u32).read_unaligned();
											v237 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v236);
											v239 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v240 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v239);
											(v243, v244, v245, v246) = (v119, 0u32, splat(v206 as u32), splat(v201 as u32));
											'l38: loop {
												'b43: {
													v247 = any(&v243);
													if v247 {
														v253 = splat(if ((v244 < v130)) { u32::MAX } else { 0 });
														v254 = and_r(v243, v253);
														v255 = any(&v254);
														if v255 {
															'b50: {
																v258 = v128.wrapping_add(324u64);
																v259 = (((v258 as u64)) as *const u32).read_unaligned();
																v266 = (((v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v259.wrapping_mul(v244).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v269 = splat(if ((v266.wrapping_shr(28u32 as u32) != 5u32)) { u32::MAX } else { 0 });
																v270 = and_r(v254, v269);
																v271 = bic_r(v254, v270);
																v272 = bic_r(v271, v118);
																v273 = any(&v272);
																if v273 {
																	v276 = ib54aaa70aa288198(cx, fp.wrapping_add(25088), v272[0], v272[1], v125, v128, v244, v134);
																	if v276 {
																		v284 = (((v258 as u64)) as *const u32).read_unaligned();
																		v290 = v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v284.wrapping_mul(v244).wrapping_add(3u32))) as u64)));
																		(((v290 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1342177280u32 as u32), v245))[last(&v272)] as u32));
																		v295 = bsl_r(v272, add_r(v245, splat(((v266 & 268435455u32)) as u32)), v245);
																		(v279, v280) = (v295, v246);
																		break 'b50;
																	} else {
																		v297 = (((v258 as u64)) as *const u32).read_unaligned();
																		v303 = v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v297.wrapping_mul(v244).wrapping_add(3u32))) as u64)));
																		(((v303 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1342177280u32 as u32), v246))[last(&v272)] as u32));
																		v308 = bsl_r(v272, add_r(v246, splat(((v266 & 268435455u32)) as u32)), v246);
																		(v279, v280) = (v245, v308);
																		break 'b50;
																	}
																} else {
																	(v279, v280) = (v245, v246);
																	break 'b50;
																}
															}
															v281 = bic_r(v254, v118);
															v282 = any(&v281);
															if v282 {
																v310 = v244.wrapping_add(1u32);
																(v243, v244, v245, v246) = (v281, v310, v279, v280);
																continue 'l38;
															} else {
																(v249, v250) = (v280, v279);
																break 'b43;
															}
														} else {
															(v249, v250) = (v246, v245);
															break 'b43;
														}
													} else {
														(v249, v250) = (v246, v245);
														break 'b43;
													}
												}
												if v120 {
													(((v235.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v249)[last(&v119)] as u32));
													(((v235.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
													(((v237.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v250)[last(&v119)] as u32));
													(((v237.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
													return ;
												} else {
													return ;
												}
											}
										} else {
											return ;
										}
									}
								} else {
									return ;
								}
							}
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
		}
	}
}

/// `clif_f16_get`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i7f96f4713019d493(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v25: u64;
	let mut v23: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: R<4>;
	let mut v36: R<4>;
	'b3: {
		v4 = k;
		v12 = i714a28c407b99ab6(cx, fp.wrapping_add(3072), v4[0], v4[1], a0, a1, a2, a3);
		v13 = 1u32.wrapping_add(a3);
		v15 = i9a43700f62befa2c(cx, fp.wrapping_add(3072), v4[0], v4[1], a0, a1, a2, v13, a4.wrapping_shr(10u32 as u32));
		if ((v12 >= 8u32)) {
			v18 = (!0u64);
			v25 = v18;
			break 'b3;
		} else {
			v23 = 1u64.wrapping_shl(((v12.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		v28 = ia8e0026196548ce1(cx, fp.wrapping_add(5120), v4[0], v4[1], a0, v15, (((a4 & 1023u32)).wrapping_mul(v12)), 8u32);
		v29 = (v28 & v25);
		if ((v29 == v25)) {
			v33 = ib030be64b7cfb721(cx, fp.wrapping_add(3072), v4[0], v4[1], a0, a1, a2, a3.wrapping_add(1u32), a4);
			v36 = v33;
			break 'b6;
		} else {
			v36 = splat64(v29 as u64);
			break 'b6;
		}
	}
	return v36;
}

/// `k0_pass_place_items_n`, called.
pub(super) unsafe extern "C" fn i7fd5feaf480fe0e5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v25: u64;
	let mut v35: u32;
	let mut v33: u32;
	'b3: {
		v5 = k;
		v13 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = ifb64803d849ff25c(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v13);
		v15 = (((a2 as u64)) as *const u64).read_unaligned();
		v17 = ifb64803d849ff25c(cx, fp.wrapping_add(15872), v5[0], v5[1], a0, ((v15 as u32)));
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v20 = ifb64803d849ff25c(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v19);
		v22 = (((v17.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		v25 = (((v14.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
		if ((v25 != 18446744073709551615u64)) {
			v35 = 0u32;
			break 'b3;
		} else {
			v33 = (((v14.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `probe_open`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i7febee3b41485ce2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v11: R<2>;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: u32;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v122: u64;
	let mut v123: u64;
	let mut v180: u32;
	let mut v181: bool;
	let mut v130: u64;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v150: R<2>;
	let mut v152: u64;
	let mut v161: i64;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v193: u32;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v210: u32;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v222: u32;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v256: R<2>;
	let mut v257: u32;
	let mut v258: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v236: u64;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v259: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v265: bool;
	let mut v261: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v268: u32;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: bool;
	let mut v278: bool;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v281: u32;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v515: bool;
	let mut v288: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v296: u64;
	let mut v300: R<4>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v307: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v311: i64;
	let mut v312: u64;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v319: u64;
	let mut v320: u64;
	let mut v324: u64;
	let mut v325: u64;
	let mut v346: R<4>;
	let mut v348: R<4>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<4>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v362: R<2>;
	let mut v363: u32;
	let mut v364: R<2>;
	let mut v358: R<2>;
	let mut v330: u64;
	let mut v332: R<4>;
	let mut v334: R<4>;
	let mut v338: R<4>;
	let mut v339: R<2>;
	let mut v341: R<4>;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v365: bool;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v499: u32;
	let mut v373: R<4>;
	let mut v375: R<2>;
	let mut v377: R<2>;
	let mut v378: bool;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: u32;
	let mut v387: R<2>;
	let mut v397: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: u32;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v400: R<2>;
	let mut v401: u32;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v414: u32;
	let mut v415: bool;
	let mut v405: R<2>;
	let mut v418: R<2>;
	let mut v421: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: bool;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: bool;
	let mut v450: R<2>;
	let mut v426: R<4>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v433: u64;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v456: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v445: u32;
	let mut v496: u32;
	let mut v481: u32;
	let mut v467: R<4>;
	let mut v461: R<4>;
	let mut v462: u32;
	let mut v468: R<4>;
	let mut v475: u32;
	let mut v479: R<2>;
	let mut v463: i64;
	let mut v465: R<4>;
	let mut v487: u32;
	let mut v490: u32;
	'b3: {
		v11 = k;
		v51 = fla((fp as u64).wrapping_add(512), 80);
		v52 = (fp as u64).wrapping_add(512);
		v53 = (fp as u64).wrapping_add(17920);
		ifb83bfaadca1cf06(cx, fp.wrapping_add(9216), v11[0], v11[1], a0, a1[0], a1[1], v52.wrapping_sub(v53));
		v57 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(0u64)) as *const u8, iota(0), 80);
		v59 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(24u64)) as *const u8, iota(0), 80);
		v61 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(32u64)) as *const u8, iota(0), 80);
		v63 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(40u64)) as *const u8, iota(0), 80);
		v65 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(44u64)) as *const u8, iota(0), 80);
		v67 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(48u64)) as *const u8, iota(0), 80);
		v69 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(52u64)) as *const u8, iota(0), 80);
		v71 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(56u64)) as *const u8, iota(0), 80);
		v73 = cne_r(ld_u8(((fp as u64).wrapping_add(512).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
		v74 = a0.wrapping_add(184u64);
		{ let f = at((fp as u64).wrapping_add(512), iota(0), 80); core::ptr::copy(f[first(&v11) & 7] as *const u8, (v74 as u64) as *mut u8, 80); }
		(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned((words2(a1)[last(&v11)] as u32));
		(((a0.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned((words2(v69)[last(&v11)] as u32));
		v80 = a0.wrapping_add(328u64);
		(((v80 as u64)) as *mut u32).write_unaligned((words2(v65)[last(&v11)] as u32));
		v82 = a0.wrapping_add(332u64);
		(((v82 as u64)) as *mut u32).write_unaligned((words2(v67)[last(&v11)] as u32));
		v84 = a0.wrapping_add(320u64);
		(((v84 as u64)) as *mut u32).write_unaligned(2u32);
		v86 = ceq_r(v67, v65);
		v87 = v86;
		v88 = bic_r(v11, v87);
		v89 = a0.wrapping_add(304u64);
		v90 = (((base_on(&v88, (v89 as u64)) as u64)) as *const u32).read_unaligned();
		v91 = (v90 == 0u32);
		if v91 {
			v94 = (((base_on(&v88, (a0.wrapping_add(360u64) as u64)) as u64)) as *const u32).read_unaligned();
			v96 = bsl_r(v88, splat(if ((v94 == 4294967295u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
			v99 = v96;
			break 'b3;
		} else {
			v99 = splat(if v91 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v101 = orr_r(v86, v99);
	v102 = and_r(v11, v101);
	v103 = bic_r(v11, v102);
	v104 = any(&v103);
	if v104 {
		'b10: {
			v106 = v73;
			v107 = and_r(v103, v106);
			v108 = any(&v107);
			if v108 {
				v111 = (((v89 as u64)) as *const u32).read_unaligned();
				if ((v111 == 0u32)) {
					v119 = orr_r(v102, v107);
					v115 = v119;
					break 'b10;
				} else {
					if v108 {
						'b19: {
							v122 = a0.wrapping_add(280u64);
							v123 = (((v122 as u64)) as *const u64).read_unaligned();
							if ((((((v123.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
								v130 = (((v122 as u64)) as *const u64).read_unaligned();
								v138 = lda_u64(add64(v57, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v130.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v107);
								v141 = v138;
								break 'b19;
							} else {
								v141 = splat64(0u64 as u64);
								break 'b19;
							}
						}
						v143 = eq64(v141, splat64(0u64 as u64));
						v144 = and_r(v107, v143);
						v145 = orr_r(v102, v144);
						v146 = bic_r(v107, v145);
						v147 = any(&v146);
						if v147 {
							v150 = lda_u32(add64(v57, splat64(632u64 as u64)), v146);
							(((v84 as u64)) as *mut u32).write_unaligned(3u32);
							v152 = a0.wrapping_add(352u64);
							(((v152 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v141, mul64(splat64(4u64 as u64), add64(cat_w(v150, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v146)] as u64));
							v161 = i6362cfe443918932(cx, fp.wrapping_add(9216), v146[0], v146[1], a0, 0u32);
							v172 = lda_u32_o(add64(v57, add64(v141, mul64(splat64(4u64 as u64), cat_w(and_r(splat(((((((v161 as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v150), R([vdupq_n_u32(0); 2]))))), v146);
							(((v80 as u64)) as *mut u32).write_unaligned((words2(v172)[last(&v146)] as u32));
							v175 = lda_u32(add64(v57, splat64(332u64 as u64)), v146);
							(((v82 as u64)) as *mut u32).write_unaligned((words2(v175)[last(&v146)] as u32));
							v177 = orr_r(v145, v146);
							v115 = v177;
							break 'b10;
						} else {
							v115 = v145;
							break 'b10;
						}
					} else {
						v115 = v102;
						break 'b10;
					}
				}
			} else {
				v115 = v102;
				break 'b10;
			}
		}
		v116 = bic_r(v103, v115);
		v117 = any(&v116);
		if v117 {
			'b20: {
				v180 = (((v89 as u64)) as *const u32).read_unaligned();
				v181 = (v180 != 0u32);
				if v181 {
					v184 = i345aa664fde7ccfb(cx, fp.wrapping_add(9216), v116[0], v116[1], a0, a1[0], a1[1]);
					v185 = ceq_r(v184, R([vdupq_n_u32(0); 2]));
					v188 = v185;
					break 'b20;
				} else {
					v188 = splat(if v181 { u32::MAX } else { 0 });
					break 'b20;
				}
			}
			'b25: {
				v189 = v188;
				v190 = and_r(v116, v189);
				v191 = any(&v190);
				if v191 {
					v193 = (((v80 as u64)) as *const u32).read_unaligned();
					(((v82 as u64)) as *mut u32).write_unaligned(v193);
					v195 = orr_r(v115, v190);
					v198 = v195;
					break 'b25;
				} else {
					v198 = v115;
					break 'b25;
				}
			}
			v199 = bic_r(v116, v198);
			v200 = any(&v199);
			if v200 {
				v202 = { let c0: R<4> = splat64(a0 as u64); i076b4608ccdaedff(cx, fp.wrapping_add(9216), v199[0], v199[1], c0[0], c0[1], c0[2], c0[3], v51[0], v51[1], v51[2], v51[3]) };
				v203 = v202;
				v204 = and_r(v199, v203);
				v205 = orr_r(v198, v204);
				v206 = bic_r(v199, v205);
				v207 = any(&v206);
				if v207 {
					v210 = (((v89 as u64)) as *const u32).read_unaligned();
					if ((v210 == 0u32)) {
						return ;
					} else {
						if v207 {
							(v218, v219) = (v206, splat(0u32 as u32));
							'l34: loop {
								'b39: {
									v220 = any(&v218);
									if v220 {
										'b40: {
											v222 = (((v89 as u64)) as *const u32).read_unaligned();
											v223 = clt_r(v219, splat(v222 as u32));
											v225 = and_r(v223, clt_r(v219, v71));
											v226 = v225;
											v227 = and_r(v218, v226);
											v228 = any(&v227);
											if v228 {
												v233 = lda_u8(add64(v59, cat_w(v219, R([vdupq_n_u32(0); 2]))), v227);
												v234 = v233;
												v236 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
												v243 = bsl_r(v227, ceq_r(v234, and_r((lo::<2, 4>(shrv64(splat64(v236 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v219), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v225);
												v246 = v243;
												break 'b40;
											} else {
												v246 = v225;
												break 'b40;
											}
										}
										v247 = v246;
										v248 = and_r(v218, v247);
										v249 = any(&v248);
										if v249 {
											v252 = bsl_r(v248, add_r(v219, splat(1u32 as u32)), v219);
											v253 = bic_r(v248, v205);
											(v218, v219) = (v253, v252);
											continue 'l34;
										} else {
											(v256, v257, v258) = (v206, 0u32, v205);
											break 'b39;
										}
									} else {
										(v256, v257, v258) = (v206, 0u32, v205);
										break 'b39;
									}
								}
								'l39: loop {
									'b47: {
										v259 = any(&v256);
										if v259 {
											'b48: {
												v265 = (v257 < 2u32);
												if v265 {
													v268 = (((v89 as u64)) as *const u32).read_unaligned();
													v270 = bsl_r(v256, clt_r(v219, splat(v268 as u32)), splat(if v265 { u32::MAX } else { 0 }));
													v273 = v270;
													break 'b48;
												} else {
													v273 = splat(if v265 { u32::MAX } else { 0 });
													break 'b48;
												}
											}
											v274 = v273;
											v275 = and_r(v256, v274);
											v276 = any(&v275);
											if v276 {
												'b58: {
													v278 = (v257 == 1u32);
													if v278 {
														v281 = (((v89 as u64)) as *const u32).read_unaligned();
														v283 = bsl_r(v275, splat(if ((v281 == 1u32)) { u32::MAX } else { 0 }), splat(if v278 { u32::MAX } else { 0 }));
														v286 = v283;
														break 'b58;
													} else {
														v286 = splat(if v278 { u32::MAX } else { 0 });
														break 'b58;
													}
												}
												'b68: {
													v288 = and_r(v286, ne64(v61, splat64(0u64 as u64)));
													v291 = and_r(v288, cne_r(v63, splat(2u32 as u32)));
													v292 = and_r(v275, v291);
													v293 = any(&v292);
													if v293 {
														v296 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v300 = { let c0: R<2> = splat(((((v296.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32); i8aa7dd17d04c52a7(cx, fp.wrapping_add(9216), v292[0], v292[1], v61[0], v61[1], v61[2], v61[3], c0[0], c0[1]) };
														v302 = ne64(v300, splat64(0u64 as u64));
														v303 = and_r(v292, v302);
														v304 = any(&v303);
														if v304 {
															'b73: {
																v311 = i6362cfe443918932(cx, fp.wrapping_add(9216), v303[0], v303[1], a0, 0u32);
																v312 = (l64(v300)[first(&v303) & 7] as u64);
																v314 = eq64(v300, splat64(v312 as u64));
																v315 = bic_r(v303, v314);
																v316 = any(&v315);
																if v316 {
																	v319 = (fp as u64).wrapping_add(6400);
																	v320 = (fp as u64).wrapping_add(10752);
																	{ let c0: R<4> = splat64(v311 as u64); i0be6f4408001c732(cx, fp.wrapping_add(9216), v303[0], v303[1], v300[0], v300[1], v300[2], v300[3], c0[0], c0[1], c0[2], c0[3], v319.wrapping_sub(v320)) };
																	break 'b73;
																} else {
																	v324 = (fp as u64).wrapping_add(6400);
																	v325 = (fp as u64).wrapping_add(10752);
																	idaf7e791a8657261(cx, fp.wrapping_add(9216), v303[0], v303[1], v312, v311, v324.wrapping_sub(v325));
																	break 'b73;
																}
															}
															(((v84 as u64)) as *mut u32).write_unaligned(5u32);
															v330 = a0.wrapping_add(340u64);
															v332 = add64(v300, splat64(136u64 as u64));
															v334 = sub64(v332, v61);
															(((v330 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(({ let w0 = l64(v334); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }))))[last(&v303)] as u32));
															v338 = fla((fp as u64).wrapping_add(6400), 8);
															v339 = ld_u32(((fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
															(((v80 as u64)) as *mut u32).write_unaligned((words2(v339)[last(&v303)] as u32));
															v341 = fla((fp as u64).wrapping_add(6404), 8);
															v342 = ld_u32(((fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
															(((v82 as u64)) as *mut u32).write_unaligned((words2(v342)[last(&v303)] as u32));
															v344 = orr_r(v258, v303);
															v307 = v344;
															break 'b68;
														} else {
															v307 = v258;
															break 'b68;
														}
													} else {
														v307 = v258;
														break 'b68;
													}
												}
												'b75: {
													v308 = bic_r(v275, v307);
													v309 = any(&v308);
													if v309 {
														v346 = fla((fp as u64).wrapping_add(9216), 80);
														cpyb((fp as u64).wrapping_add(9216), (fp as u64).wrapping_add(512), &v308, 80);
														v348 = fla((fp as u64).wrapping_add(9280), 80);
														v349 = cne_r(ld_u8(((fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
														v350 = v349;
														v351 = bic_r(v308, v350);
														v352 = ld_u64(((fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
														v354 = lda_u32(add64(v352, splat64(36u64 as u64)), v351);
														v355 = bsl_r(v351, v354, splat(0u32 as u32));
														(v362, v363, v364) = (v308, 0u32, v307);
														'l74: loop {
															v365 = any(&v362);
															if v365 {
																v368 = clt_r(splat(v363 as u32), v355);
																v369 = and_r(v362, v368);
																v370 = any(&v369);
																if v370 {
																	'b84: {
																		v373 = i00d608c2da3e21ef(cx, fp.wrapping_add(9216), v369[0], v369[1], v51[0], v51[1], v51[2], v51[3], v363);
																		v375 = lda_u32(add64(v373, splat64(0u64 as u64)), v369);
																		v377 = lda_u32(add64(v373, splat64(4u64 as u64)), v369);
																		v378 = (v257 == 0u32);
																		if v378 {
																			v381 = ceq_r(v377, splat(2u32 as u32));
																			v382 = v381;
																			v383 = and_r(v369, v382);
																			v384 = (((base_on(&v383, (v89 as u64)) as u64)) as *const u32).read_unaligned();
																			v387 = and_r(and_r(v381, cge_r(v375, splat(v384 as u32))), splat(1));
																			v397 = v387;
																			break 'b84;
																		} else {
																			v389 = ceq_r(v377, splat(0u32 as u32));
																			v390 = v389;
																			v391 = and_r(v369, v390);
																			v392 = (((base_on(&v391, (v89 as u64)) as u64)) as *const u32).read_unaligned();
																			v395 = and_r(and_r(v389, ceq_r(v375, splat(v392 as u32))), splat(1));
																			v397 = v395;
																			break 'b84;
																		}
																	}
																	v398 = cne_r(v397, R([vdupq_n_u32(0); 2]));
																	(v400, v401, v402) = (v369, 0u32, v398);
																	'l85: loop {
																		'b90: {
																			v403 = any(&v400);
																			if v403 {
																				'b91: {
																					v414 = (((v89 as u64)) as *const u32).read_unaligned();
																					v415 = (v401 < v414);
																					if v415 {
																						v418 = bsl_r(v400, v402, splat(if v415 { u32::MAX } else { 0 }));
																						v421 = v418;
																						break 'b91;
																					} else {
																						v421 = splat(if v415 { u32::MAX } else { 0 });
																						break 'b91;
																					}
																				}
																				v422 = v421;
																				v423 = and_r(v400, v422);
																				v424 = any(&v423);
																				if v424 {
																					v426 = add64(v373, splat64(8u64 as u64));
																					v430 = lda_u16(add64(v426, splat64(((2u32.wrapping_mul(v401) as u64)) as u64)), v423);
																					v431 = v430;
																					v433 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																					v440 = bsl_r(v423, ceq_r(v431, splat(((((v433.wrapping_shr(((4u32.wrapping_mul(v401) as u64)) as u32) as u32)) & 15u32)) as u32)), v402);
																					v441 = bic_r(v423, v364);
																					v442 = any(&v441);
																					if v442 {
																						v445 = v401.wrapping_add(1u32);
																						(v400, v401, v402) = (v441, v445, v440);
																						continue 'l85;
																					} else {
																						v405 = v440;
																						break 'b90;
																					}
																				} else {
																					v405 = v402;
																					break 'b90;
																				}
																			} else {
																				v405 = v402;
																				break 'b90;
																			}
																		}
																		'b98: {
																			v406 = bic_r(v369, v364);
																			v408 = ceq_r(v405, R([vdupq_n_u32(0); 2]));
																			v409 = and_r(v406, v408);
																			v410 = bic_r(v406, v409);
																			v411 = bic_r(v410, v364);
																			v412 = any(&v411);
																			if v412 {
																				if v378 {
																					(((v84 as u64)) as *mut u32).write_unaligned(4u32);
																					{ let c0: R<4> = splat64(a0 as u64); ieefaba0c25e07ca2(cx, fp.wrapping_add(9216), v411[0], v411[1], c0[0], c0[1], c0[2], c0[3], v373[0], v373[1], v373[2], v373[3]) };
																					v456 = orr_r(v364, v411);
																					v450 = v456;
																					break 'b98;
																				} else {
																					if v412 {
																						'b109: {
																							if v412 {
																								v481 = (((v89 as u64)) as *const u32).read_unaligned();
																								if ((0u32 < v481)) {
																									(v461, v462) = (splat64(2611923443488327891u64 as u64), 0u32);
																									'l110: loop {
																										v463 = i6362cfe443918932(cx, fp.wrapping_add(9216), v411[0], v411[1], a0, v462);
																										v465 = { let c0: R<4> = splat64(((v463 as u64)) as u64); i6a4c51a5461a99c6(cx, fp.wrapping_add(9216), v411[0], v411[1], v57[0], v57[1], v57[2], v57[3], 0u32, v461[0], v461[1], v461[2], v461[3], c0[0], c0[1], c0[2], c0[3]) };
																										if v412 {
																											v487 = v462.wrapping_add(1u32);
																											if v412 {
																												v490 = (((v89 as u64)) as *const u32).read_unaligned();
																												if ((v487 < v490)) {
																													(v461, v462) = (v465, v487);
																													continue 'l110;
																												} else {
																													v467 = v465;
																													break 'b109;
																												}
																											} else {
																												v467 = v465;
																												break 'b109;
																											}
																										} else {
																											v467 = v465;
																											break 'b109;
																										}
																									}
																								} else {
																									v467 = splat64(2611923443488327891u64 as u64);
																									break 'b109;
																								}
																							} else {
																								v467 = splat64(2611923443488327891u64 as u64);
																								break 'b109;
																							}
																						}
																						v468 = i4e12d612fdb87274(cx, fp.wrapping_add(9216), v411[0], v411[1], v57[0], v57[1], v57[2], v57[3], 0u32, v363, v467[0], v467[1], v467[2], v467[3]);
																						(((v84 as u64)) as *mut u32).write_unaligned(1u32);
																						(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v363);
																						(((v80 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(shr64(v468, (32u64 as u32) % 64))))[last(&v411)] as u32));
																						v475 = (((v80 as u64)) as *const u32).read_unaligned();
																						(((v82 as u64)) as *mut u32).write_unaligned((words2(add_r(splat(v475 as u32), (lo::<2, 4>(v468))))[last(&v411)] as u32));
																						v479 = orr_r(v364, v411);
																						v450 = v479;
																						break 'b98;
																					} else {
																						v450 = v364;
																						break 'b98;
																					}
																				}
																			} else {
																				v450 = v364;
																				break 'b98;
																			}
																		}
																		v451 = bic_r(v369, v450);
																		v452 = any(&v451);
																		if v452 {
																			v496 = v363.wrapping_add(1u32);
																			(v362, v363, v364) = (v451, v496, v450);
																			continue 'l74;
																		} else {
																			v358 = v450;
																			break 'b75;
																		}
																	}
																} else {
																	v358 = v364;
																	break 'b75;
																}
															} else {
																v358 = v364;
																break 'b75;
															}
														}
													} else {
														v358 = v307;
														break 'b75;
													}
												}
												v359 = bic_r(v275, v358);
												v360 = any(&v359);
												if v360 {
													v499 = v257.wrapping_add(1u32);
													(v256, v257, v258) = (v359, v499, v358);
													continue 'l39;
												} else {
													v261 = v358;
													break 'b47;
												}
											} else {
												v261 = v258;
												break 'b47;
											}
										} else {
											v261 = v258;
											break 'b47;
										}
									}
									v262 = bic_r(v206, v261);
									v263 = any(&v262);
									if v263 {
										v503 = ceq_r(v219, splat(0u32 as u32));
										v504 = and_r(v262, v503);
										v505 = orr_r(v261, v504);
										v506 = bic_r(v262, v505);
										v507 = any(&v506);
										if v507 {
											(v512, v513, v514) = (v506, v65, v67);
											'l57: loop {
												'b65: {
													v515 = any(&v512);
													if v515 {
														v523 = clt_r(v513, v514);
														v524 = and_r(v512, v523);
														v525 = any(&v524);
														if v525 {
															v530 = add_r(v513, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v514, v513).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
															v531 = { let c0: R<4> = splat64(a0 as u64); ib340574ab32ddcd3(cx, fp.wrapping_add(9216), v524[0], v524[1], c0[0], c0[1], c0[2], c0[3], v51[0], v51[1], v51[2], v51[3], v530[0], v530[1], v219[0], v219[1]) };
															v533 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v531.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
															v534 = and_r(v524, v533);
															v535 = bic_r(v524, v533);
															v537 = bsl_r(v534, add_r(v530, splat(1u32 as u32)), v513);
															v538 = bsl_r(v535, v530, v514);
															v539 = bic_r(v524, v505);
															(v512, v513, v514) = (v539, v537, v538);
															continue 'l57;
														} else {
															break 'b65;
														}
													} else {
														break 'b65;
													}
												}
												(((v84 as u64)) as *mut u32).write_unaligned(0u32);
												(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words2(v219)[last(&v506)] as u32));
												(((v80 as u64)) as *mut u32).write_unaligned((words2(v513)[last(&v506)] as u32));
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
}

/// `merge_ranges_inner`, called.
pub(super) unsafe extern "C" fn i7ff13ce3ebc77921(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v6: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v106: R<4>;
	let mut v107: u64;
	let mut v108: u64;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: u64;
	let mut v122: R<4>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: u64;
	let mut v135: u64;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v155: R<4>;
	let mut v156: u64;
	let mut v157: u64;
	let mut v163: R<4>;
	let mut v164: u64;
	let mut v165: u64;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v170: u64;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<4>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v186: R<4>;
	let mut v187: u64;
	let mut v188: u64;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(82432);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(65536), v6[0], v6[1], v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v6) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i21caf6f2fed31640(cx, fp.wrapping_add(65536), v6[0], v6[1], a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i7ae4700ab417ae6a(cx, fp.wrapping_add(65536), v6[0], v6[1], v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v6, v101);
			v103 = bic_r(v6, v102);
			v104 = any(&v103);
			if v104 {
				'b12: {
					v106 = fla((fp as u64).wrapping_add(19968), 216);
					v107 = (fp as u64).wrapping_add(19968);
					v108 = (fp as u64).wrapping_add(85504);
					i767a4e028e321af8(cx, fp.wrapping_add(65536), v103[0], v103[1], v53, v68, v71, false, v107.wrapping_sub(v108));
					v112 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v113 = v68.wrapping_add(4u64);
					v114 = (((v113 as u64)) as *const u32).read_unaligned();
					v115 = ifb64803d849ff25c(cx, fp.wrapping_add(65536), v103[0], v103[1], v53, v114);
					v116 = fla((fp as u64).wrapping_add(33792), 64);
					v117 = (fp as u64).wrapping_add(33792);
					v118 = (fp as u64).wrapping_add(68608);
					i7489e3539928ab5c(cx, fp.wrapping_add(65536), v103[0], v103[1], v115, v112[0], v112[1], v117.wrapping_sub(v118));
					v122 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v123 = (((v113 as u64)) as *const u32).read_unaligned();
					v124 = ifb64803d849ff25c(cx, fp.wrapping_add(65536), v103[0], v103[1], v53, v123);
					v126 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v127 = ifb64803d849ff25c(cx, fp.wrapping_add(65536), v103[0], v103[1], v53, v126);
					v128 = fla((fp as u64).wrapping_add(65536), 64);
					cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(33792), &v103, 64);
					v130 = ld_u64(((fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
					v132 = lda_u32_o(add64(v130, splat64(4u64 as u64)), v103);
					v133 = fla((fp as u64).wrapping_add(38144), 104);
					v134 = (fp as u64).wrapping_add(38144);
					v135 = (fp as u64).wrapping_add(79360);
					{ let c0: R<4> = splat64(v127 as u64); if90de104be2fec94(cx, fp.wrapping_add(65536), v103[0], v103[1], c0[0], c0[1], c0[2], c0[3], v106[0], v106[1], v106[2], v106[3], v132[0], v132[1], v134.wrapping_sub(v135)) };
					v139 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v141 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v142 = fla((fp as u64).wrapping_add(65536), 216);
					cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(19968), &v103, 216);
					v144 = fla((fp as u64).wrapping_add(65720), 216);
					v145 = ld_u64(((fp as u64).wrapping_add(65720)) as *const u8, iota(0), 216);
					v147 = lda_u32_o(add64(v145, splat64(0u64 as u64)), v103);
					v150 = clt_r(v94, add_r(v147, splat(8u32 as u32)));
					v151 = and_r(v103, v150);
					v152 = any(&v151);
					if v152 {
						v155 = fla((fp as u64).wrapping_add(44800), 288);
						v156 = (fp as u64).wrapping_add(44800);
						v157 = (fp as u64).wrapping_add(90624);
						{ let c0: R<4> = splat64(v124 as u64); i40aec12d050855a5(cx, fp.wrapping_add(65536), v151[0], v151[1], v106[0], v106[1], v106[2], v106[3], c0[0], c0[1], c0[2], c0[3], v156.wrapping_sub(v157)) };
						{ let c0: R<4> = splat64(v124 as u64); i03f6a07e8b7e96c8(cx, fp.wrapping_add(65536), v151[0], v151[1], c0[0], c0[1], c0[2], c0[3], v133[0], v133[1], v133[2], v133[3], v155[0], v155[1], v155[2], v155[3], v94[0], v94[1]) };
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v163 = fla((fp as u64).wrapping_add(54016), 20);
				v164 = (fp as u64).wrapping_add(54016);
				v165 = (fp as u64).wrapping_add(75264);
				i7d9e44ef9245ee9c(cx, fp.wrapping_add(65536), v103[0], v103[1], v106[0], v106[1], v106[2], v106[3], v164.wrapping_sub(v165));
				v168 = ld_u32(((fp as u64).wrapping_add(54016)) as *const u8, iota(0), 20);
				v169 = fla((fp as u64).wrapping_add(54784), 20);
				v170 = (fp as u64).wrapping_add(54784);
				i7d9e44ef9245ee9c(cx, fp.wrapping_add(65536), v103[0], v103[1], v106[0], v106[1], v106[2], v106[3], v170.wrapping_sub(v165));
				v174 = ld_u32(((fp as u64).wrapping_add(54784).wrapping_add(8u64)) as *const u8, iota(0), 20);
				v175 = add_r(v168, v174);
				cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(33792), &v103, 64);
				v177 = ld_u64(((fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
				v179 = lda_u32_o(add64(v177, splat64(4u64 as u64)), v103);
				v182 = clt_r(v94, mul_r(v175, v179));
				v183 = and_r(v103, v182);
				v184 = any(&v183);
				if v184 {
					v186 = fla((fp as u64).wrapping_add(55552), 288);
					v187 = (fp as u64).wrapping_add(55552);
					v188 = (fp as u64).wrapping_add(90624);
					{ let c0: R<4> = splat64(v124 as u64); ib624155ff5af1793(cx, fp.wrapping_add(65536), v183[0], v183[1], v106[0], v106[1], v106[2], v106[3], c0[0], c0[1], c0[2], c0[3], v187.wrapping_sub(v188)) };
					v192 = lda_u32_o(add64(v122, splat64(36u64 as u64)), v183);
					v194 = cne_r(v192, splat(0u32 as u32));
					v195 = bic_r(v183, v194);
					{ let c0: R<4> = splat64(v124 as u64); let c1: R<2> = bsl_r(v195, v139, v141); i20867a7d3e902acd(cx, fp.wrapping_add(65536), v183[0], v183[1], c0[0], c0[1], c0[2], c0[3], v133[0], v133[1], v133[2], v133[3], v186[0], v186[1], v186[2], v186[3], c1[0], c1[1], v94[0], v94[1]) };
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

/// `ch_pv_head_arity`, called.
pub(super) unsafe extern "C" fn i800e61aa53171917(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v9: u32;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v27: i64;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v70: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v17 = add64(a2, splat64(28u64 as u64));
		v18 = lda_u32(v17, v0);
		v20 = ceq_r(v18, splat(0u32 as u32));
		v21 = and_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lda_u64(a2, v21);
			v26 = lda_u64(add64(a2, splat64(8u64 as u64)), v21);
			v27 = ((-1i64 as i32) as i64);
			v28 = { let c0: R<4> = splat64(v27 as u64); let c1: R<4> = splat64(v27 as u64); i17feb19dd151e172(cx, fp.wrapping_add(9728), v21[0], v21[1], a0[0], a0[1], a0[2], a0[3], v24[0], v24[1], v24[2], v24[3], v26[0], v26[1], v26[2], v26[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3]) };
			(v31, v32) = (v21, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v9 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v36 = lda_u32(v17, v33);
				v38 = ceq_r(v36, splat(1u32 as u32));
				v39 = and_r(v33, v38);
				v40 = any(&v39);
				if v40 {
					v46 = lda_u32(add64(a2, splat64(32u64 as u64)), v39);
					v50 = lda_u32_o(add64(a1, cat_w(add_r(v46, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v39);
					v51 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vpopcntq_u32(v50.0[r]); r += 1; } R(_o) };
					v52 = bsl_r(v39, v51, v32);
					v53 = orr_r(v31, v39);
					(v56, v57) = (v53, v52);
					break 'b9;
				} else {
					(v56, v57) = (v31, v32);
					break 'b9;
				}
			}
			v58 = bic_r(v33, v56);
			v59 = any(&v58);
			if v59 {
				'b14: {
					v62 = lda_u32(add64(a2, splat64(52u64 as u64)), v58);
					v64 = ceq_r(v62, splat(1u32 as u32));
					v65 = and_r(v58, v64);
					v66 = any(&v65);
					if v66 {
						v70 = lda_u32(add64(a2, splat64(32u64 as u64)), v65);
						v74 = lda_u32_o(add64(a1, cat_w(add_r(v70, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v65);
						v77 = bsl_r(v65, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v74, splat(16711680u32 as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), v57);
						v78 = orr_r(v56, v65);
						(v81, v82) = (v78, v77);
						break 'b14;
					} else {
						(v81, v82) = (v56, v57);
						break 'b14;
					}
				}
				v83 = bic_r(v58, v81);
				v84 = any(&v83);
				if v84 {
					v87 = lda_u32(add64(a2, splat64(32u64 as u64)), v83);
					v91 = lda_u32_o(add64(a1, cat_w(add_r(v87, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					v93 = bsl_r(v83, add_r(v91, splat(1u32 as u32)), v82);
					v43 = v93;
					break 'b8;
				} else {
					v43 = v82;
					break 'b8;
				}
			} else {
				v43 = v57;
				break 'b8;
			}
		} else {
			v43 = v32;
			break 'b8;
		}
	}
	return v43;
}

/// `wave_filter_count_items`'s chunk of every lane.
pub(super) unsafe fn i803c2f5ac64a5a08(cx: Cx) {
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
	i60f8486833344a93(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `runs_net`, called.
pub(super) unsafe extern "C" fn i805209457d1f2ab2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v12: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v21: R<2>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64_o(add64(a0, splat64(608u64 as u64)), v1);
			v18 = lda_u32_o(add64(a0, add64(v12, mul64(splat64(4u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2]))))), v1);
			v19 = i819f3b589b06913c(cx, fp.wrapping_add(1024), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v18[0], v18[1]);
			v23 = v19;
			break 'b3;
		} else {
			v21 = ia6a31aa21cc5d1d0(cx, fp.wrapping_add(0), v1[0], v1[1], v5, a1[0], a1[1]);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `po_key`, called.
pub(super) unsafe extern "C" fn i8083503db94b86a9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v12 = clt_r(a2, splat(64u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v12);
		v15 = any(&v13);
		if v15 {
			v18 = lda_u64(add64(a1, splat64(16u64 as u64)), v13);
			v20 = lda_u32(add64(a1, splat64(56u64 as u64)), v13);
			v21 = add_r(v20, splat(1712u32 as u32));
			v26 = lda_u32_o(add64(v18, cat_w(add_r(v21, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v13);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat(v9 as u32);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v14);
		if v30 {
			v32 = lda_u64(a1, v14);
			v34 = { let c0: R<4> = add64(a1, splat64(72u64 as u64)); ief3f63e2ae19fd7e(cx, fp.wrapping_add(11776), v14[0], v14[1], a0[0], a0[1], a0[2], a0[3], v32[0], v32[1], v32[2], v32[3], c0[0], c0[1], c0[2], c0[3], a2[0], a2[1]) };
			v35 = bsl_r(v14, v34, v29);
			v38 = v35;
			break 'b6;
		} else {
			v38 = v29;
			break 'b6;
		}
	}
	return v38;
}

/// `wv_known_mask`, called.
pub(super) unsafe extern "C" fn i80e66c3e7a7d6c36(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v15: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v46: u32;
	v0 = k;
	(v10, v11, v12) = (v0, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v17 = add_r(a1, splat(8u32 as u32));
				v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v10, v17), 1);
				v22 = clt_r(splat(v11 as u32), v20);
				v23 = and_r(v10, v22);
				v24 = any(&v23);
				if v24 {
					v29 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v11)));
					v30 = add_r(a1, splat(v29 as u32));
					v33 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v23, v30), 1);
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

/// `wv_key_hash`, called.
pub(super) unsafe extern "C" fn i80e85392a2f2b15c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v27: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v29: R<2>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v47: R<2>;
	let mut v52: R<2>;
	let mut v31: R<2>;
	let mut v55: u32;
	'b4: {
		v1 = k;
		v12 = (l64(a1)[first(&v1) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v18 = eor_r(splat(2654435769u32 as u32), a0);
			(v24, v25, v26) = (v1, 0u32, v18);
			'l3: loop {
				'b9: {
					v27 = any(&v24);
					if v27 {
						v34 = clt_r(splat(v25 as u32), a2);
						v35 = and_r(v24, v34);
						v36 = any(&v35);
						if v36 {
							v42 = lda_u64(add64(a1, splat64((((v25 as u64)).wrapping_mul(8u64)) as u64)), v35);
							v43 = v42;
							v47 = bsl_r(v35, mul_r(eor_r(v26, (lo::<2, 4>(v43))), splat(2246822519u32 as u32)), v26);
							v52 = bsl_r(v35, mul_r(eor_r(v47, (lo::<2, 4>(shr64(v43, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v26);
							if v36 {
								v55 = v25.wrapping_add(1u32);
								(v24, v25, v26) = (v35, v55, v52);
								continue 'l3;
							} else {
								v29 = v52;
								break 'b9;
							}
						} else {
							v29 = v26;
							break 'b9;
						}
					} else {
						v29 = v26;
						break 'b9;
					}
				}
				v31 = eor_r(v29, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v22 = v31;
				break 'b4;
			}
		} else {
			v20 = i3febe13575ecf7ca(cx, fp.wrapping_add(0), v1[0], v1[1], a0[0], a0[1], v12, a2[0], a2[1]);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `wv_xknown`, called.
pub(super) unsafe extern "C" fn i80f20ca77a1f885f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v12: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		v18 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(256u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), a3))));
		v26 = add64(splat64(v18 as u64), cat_w(v24, R([vdupq_n_u32(0); 2])));
		v27 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v1, v24), 1);
		v29 = ceq_r(v27, splat(1u32 as u32));
		v30 = and_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = i9a6ab989dbbe4154(cx, fp.wrapping_add(11264), v30[0], v30[1], a0, a1[0], a1[1], a3[0], a3[1]);
			v34 = cne_r(v33, splat(4294967295u32 as u32));
			(v37, v38) = (v30, v34);
			break 'b3;
		} else {
			(v37, v38) = (v6, splat(if v12 { u32::MAX } else { 0 }));
			break 'b3;
		}
	}
	'b8: {
		v39 = bic_r(v1, v37);
		v40 = any(&v39);
		if v40 {
			v42 = ceq_r(v27, splat(2u32 as u32));
			v43 = v42;
			v44 = and_r(v39, v43);
			v45 = add_r(v24, splat(4u32 as u32));
			v48 = ldg_u32_o(base_on(&v44, 0u64.wrapping_add((v18 as u64))), ix_on(v44, v45), 1);
			v52 = and_r(v42, ceq_r(and_r(v48, splat(255u32 as u32)), splat(v20 as u32)));
			v53 = and_r(v39, v52);
			v54 = bsl_r(v53, splat(if false { u32::MAX } else { 0 }), v38);
			v55 = orr_r(v37, v53);
			v56 = bic_r(v39, v55);
			v57 = any(&v56);
			if v57 {
				v62 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v56, v24), 1);
				v63 = ceq_r(v62, splat(2u32 as u32));
				v65 = orr_r(v63, ceq_r(v62, splat(4u32 as u32)));
				v68 = bsl_r(v56, orr_r(v65, ceq_r(v62, splat(5u32 as u32))), v54);
				v60 = v68;
				break 'b8;
			} else {
				v60 = v54;
				break 'b8;
			}
		} else {
			v60 = v38;
			break 'b8;
		}
	}
	return v60;
}

/// `wave_semi_scan_items`'s chunk of every lane.
pub(super) unsafe fn i8106fb1e732898a3(cx: Cx) {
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
	i95a04fffa1e878f8(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `clif_f17_number`, called.
pub(super) unsafe extern "C" fn i8153962b46e8418c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: bool;
	let mut v29: u64;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v48: u32;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v65: u32;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v76: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	'b3: {
		v1 = k;
		v12 = 0u32;
		v20 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v25 = (((a1.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v26 = (v25 as u64);
		v27 = (v26 != 0u64);
		if v27 {
			v29 = (v20 as u64);
			v33 = lt64(splat64(v26 as u64), add64(add64(splat64(v29 as u64), cat_w(a3, R([vdupq_n_u32(0); 2]))), splat64(1u64 as u64)));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(if v27 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	'b8: {
		v37 = v36;
		v38 = and_r(v1, v37);
		v39 = bic_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			v42 = i8c21009365bc61f4(cx, fp.wrapping_add(2560), v39[0], v39[1], a0, v20, a3[0], a3[1], 1u32);
			v43 = lo::<2, 4>(v42);
			v48 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v50 = clt_r(v43, splat(v48 as u32));
			v51 = and_r(v39, v50);
			v52 = bsl_r(v51, v43, splat(0u32 as u32));
			v53 = orr_r(v38, v51);
			v54 = bic_r(v39, v53);
			v55 = any(&v54);
			if v55 {
				v60 = sub_r(v43, splat(v48 as u32));
				v65 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v67 = add_r(splat(v48 as u32), mul_r(v60, splat(v65 as u32)));
				(v70, v71, v72) = (v54, v54, splat(v12 as u32));
				'l9: loop {
					v73 = any(&v70);
					if v73 {
						v75 = iota(cx.lid0 % 32);
						v76 = (words2(v75)[first(&v70) & 7] as u32);
						v78 = ceq_r(v75, splat(v76 as u32));
						v79 = and_r(v70, v78);
						v80 = (words2(a3)[first(&v79) & 7] as u32);
						v81 = i340dd3e6559016d7(cx, fp.wrapping_add(2560), v79[0], v79[1], a0, a1, a2, 0u32, v80);
						v82 = bsl_r(v79, splat(v81 as u32), v72);
						v83 = bic_r(v70, v79);
						(v70, v71, v72) = (v83, v79, v82);
						continue 'l9;
					} else {
						v86 = bsl_r(v54, add_r(v67, v72), v52);
						v58 = v86;
						break 'b8;
					}
				}
			} else {
				v58 = v52;
				break 'b8;
			}
		} else {
			v58 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v58;
}

/// `merge_ixplaces_items_n`, called.
pub(super) unsafe extern "C" fn i818667eee0f20185(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v60: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: u32;
	let mut v48: u64;
	let mut v52: u32;
	let mut v53: u32;
	let mut v55: u64;
	let mut v57: u32;
	let mut v58: u32;
	'b3: {
		v1 = k;
		v9 = (fp as u64).wrapping_add(7424);
		v10 = (fp as u64).wrapping_add(54272);
		i5e64a34832f4e649(cx, fp.wrapping_add(34304), v1[0], v1[1], a0, a1, a2, false, v9.wrapping_sub(v10));
		v14 = (((v9.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = ifb64803d849ff25c(cx, fp.wrapping_add(34304), v1[0], v1[1], a0, v16);
		v18 = (fp as u64).wrapping_add(21248);
		v19 = (fp as u64).wrapping_add(37376);
		i155a4e818b410361(cx, fp.wrapping_add(34304), v1[0], v1[1], v17, v14, v18.wrapping_sub(v19));
		v22 = (((v15 as u64)) as *const u32).read_unaligned();
		v23 = ifb64803d849ff25c(cx, fp.wrapping_add(34304), v1[0], v1[1], a0, v22);
		v25 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v26 = ifb64803d849ff25c(cx, fp.wrapping_add(34304), v1[0], v1[1], a0, v25);
		v27 = (fp as u64).wrapping_add(34304);
		core::ptr::copy((v18 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v32 = (fp as u64).wrapping_add(25600);
		v33 = (fp as u64).wrapping_add(48128);
		if2c714872097bb09(cx, fp.wrapping_add(34304), v1[0], v1[1], v26, v9, v31, v32.wrapping_sub(v33));
		core::ptr::copy((v18 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v37 = (((v27 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v39 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			v43 = (fp as u64).wrapping_add(32256);
			v44 = (fp as u64).wrapping_add(44032);
			ib68f0ded0148774c(cx, fp.wrapping_add(34304), v1[0], v1[1], v9, v43.wrapping_sub(v44));
			v47 = (((v43 as u64)) as *const u32).read_unaligned();
			v48 = (fp as u64).wrapping_add(33024);
			ib68f0ded0148774c(cx, fp.wrapping_add(34304), v1[0], v1[1], v9, v48.wrapping_sub(v44));
			v52 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v53 = v47.wrapping_add(v52);
			core::ptr::copy((v18 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
			v55 = (((v27 as u64)) as *const u64).read_unaligned();
			v57 = (((v55.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v58 = v53.wrapping_mul(v57);
			v60 = v58;
			break 'b3;
		}
	}
	return v60;
}

/// `intern_made_hash_inner`, called.
pub(super) unsafe extern "C" fn i81905d11e148dde7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v9: R<2>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v74: bool;
	let mut v81: bool;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: R<2>;
	let mut v91: u32;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v104: u64;
	let mut v107: u64;
	let mut v109: u32;
	let mut v112: u32;
	let mut v113: R<2>;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v136: R<2>;
	let mut v138: R<4>;
	v9 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(39936);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(23040), v9[0], v9[1], v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v9) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i21caf6f2fed31640(cx, fp.wrapping_add(23040), v9[0], v9[1], a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i7ae4700ab417ae6a(cx, fp.wrapping_add(23040), v9[0], v9[1], v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v74 = (v73 != 0u32);
			if v74 {
				v81 = v74;
				break 'b5;
			} else {
				v78 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v79 = (v78 != 0u32);
				v81 = v79;
				break 'b5;
			}
		}
		if v81 {
			return ;
		} else {
			v86 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v91 = (((v70.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v93 = cge_r(v86, splat(v91 as u32));
			v94 = and_r(v9, v93);
			v95 = bic_r(v9, v94);
			v96 = any(&v95);
			if v96 {
				v99 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v100 = ifb64803d849ff25c(cx, fp.wrapping_add(23040), v95[0], v95[1], v48, v99);
				v102 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v103 = ifb64803d849ff25c(cx, fp.wrapping_add(23040), v95[0], v95[1], v48, v102);
				v104 = (fp as u64).wrapping_add(20224);
				core::ptr::write_bytes((v104 as u64) as *mut u8, 0, 16);
				(((v104 as u64)) as *mut u64).write_unaligned(v103);
				v107 = (fp as u64).wrapping_add(20232);
				v109 = (((v103.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v107 as u64)) as *mut u32).write_unaligned(v109);
				v112 = (((v100.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v113 = add_r(splat(v112 as u32), v86);
				v115 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v116 = ifb64803d849ff25c(cx, fp.wrapping_add(23040), v95[0], v95[1], v48, v115);
				v117 = fla((fp as u64).wrapping_add(21504), 24);
				v118 = i60083eb5f497cf50(cx, fp.wrapping_add(23040), v95[0], v95[1], v100, v116, v113[0], v113[1], v117[0], v117[1], v117[2], v117[3]);
				v120 = ceq_r(v118, R([vdupq_n_u32(0); 2]));
				v121 = and_r(v95, v120);
				v122 = orr_r(v94, v121);
				v123 = bic_r(v95, v122);
				v124 = any(&v123);
				if v124 {
					v127 = if25ced9e22381f2a(cx, fp.wrapping_add(23040), v123[0], v123[1], v117[0], v117[1], v117[2], v117[3]);
					v128 = { let c0: R<4> = splat64(v104 as u64); iab63aa5106118ed5(cx, fp.wrapping_add(23040), v123[0], v123[1], c0[0], c0[1], c0[2], c0[3], v117[0], v117[1], v117[2], v117[3], v127[0], v127[1], v127[2], v127[3]) };
					v130 = cne_r(v128, splat(4294967295u32 as u32));
					v131 = and_r(v123, v130);
					v132 = any(&v131);
					if v132 {
						v136 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v113));
						v138 = add64(splat64(v100 as u64), cat_w(v136, R([vdupq_n_u32(0); 2])));
						stg_u64_o((0u64.wrapping_add((v100 as u64))) as *mut u8, v136, 1, v131, cat_w(v128, R([vdupq_n_u32(0); 2])));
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
	}
}

/// `runs_net_at`, called.
pub(super) unsafe extern "C" fn i819f3b589b06913c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v21: R<2>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64_o(add64(a0, splat64(624u64 as u64)), v1);
			v14 = add64(a0, v12);
			v18 = { let mut b = bits(&v1); let mut o = [0; 8]; if b != 0 { let a = l64(add64(v14, mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v19 = v18;
			v23 = v19;
			break 'b3;
		} else {
			v21 = i296004aae099bc73(cx, fp.wrapping_add(0), v1[0], v1[1], v5, a1[0], a1[1]);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `merge_stats_items`'s chunk of every lane.
pub(super) unsafe fn i82516a7859fca609(cx: Cx) {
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
	ib20f01820646039b(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `clif_f16_end`, called.
pub(super) unsafe extern "C" fn i827337bdaedebf39(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<4>;
	let mut v25: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v37: u32;
	'b3: {
		v0 = k;
		v9 = i53f3dc65bdd05768(cx, fp.wrapping_add(3584), v0[0], v0[1], a0, a1, a2, a3);
		v10 = (words2(v9)[first(&v0) & 7] as u32);
		v14 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v10 < v15)) {
			v20 = v10;
			break 'b3;
		} else {
			v20 = v15;
			break 'b3;
		}
	}
	'b6: {
		v21 = i53f3dc65bdd05768(cx, fp.wrapping_add(3584), v0[0], v0[1], a0, a1, a2, a3);
		v22 = (words2(v21)[first(&v0) & 7] as u32);
		v23 = i7f96f4713019d493(cx, fp.wrapping_add(5120), v0[0], v0[1], a0, a1, a2, 2u32, a3);
		v25 = (words2((lo::<2, 4>(v23)))[first(&v0) & 7] as u32);
		v26 = v22.wrapping_add(v25);
		if ((v26 < v20)) {
			v31 = v20;
			break 'b6;
		} else {
			v31 = v26;
			break 'b6;
		}
	}
	'b9: {
		v32 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v31 < v32)) {
			v37 = v31;
			break 'b9;
		} else {
			v37 = v32;
			break 'b9;
		}
	}
	return v37;
}

/// `probe_cmp_at`, called.
pub(super) unsafe extern "C" fn i8284a7dd5ef7f1d8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(184u64 as u64));
			v14 = lda_u64(v13, v0);
			v16 = lda_u32(add64(a0, splat64(340u64 as u64)), v0);
			v21 = lda_u32_o(add64(v14, cat_w(add_r(v16, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v0);
			v22 = ib340574ab32ddcd3(cx, fp.wrapping_add(1536), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], v13[0], v13[1], v13[2], v13[3], v21[0], v21[1], a2[0], a2[1]);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i9f1eb8593089541a(cx, fp.wrapping_add(0), v0[0], v0[1], v7, a1[0], a1[1], a2[0], a2[1]);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `replace_rows_header_inner`, called.
pub(super) unsafe extern "C" fn i828804e47880b05b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v6: R<2>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v58: R<4>;
	let mut v59: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: u32;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u64;
	let mut v126: u64;
	let mut v146: u32;
	let mut v129: u32;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v152: u32;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7936);
	v55 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v54.wrapping_sub(v55));
	v58 = fla((fp as u64).wrapping_add(7936), 176);
	v59 = (l64(v58)[first(&v6) & 7] as u64);
	core::ptr::copy((v59 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v62 = (((v54.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v63 = i21caf6f2fed31640(cx, fp.wrapping_add(20480), v6[0], v6[1], a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20480), v6[0], v6[1], v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v52) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v6, v104);
			v106 = bic_r(v6, v105);
			v107 = any(&v106);
			if v107 {
				v110 = (((v74.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((((v110.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b16: {
						v116 = v71.wrapping_add(8u64);
						v117 = (((v116 as u64)) as *const u32).read_unaligned();
						v118 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v106[0], v106[1], v54, v117);
						v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v121 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v106[0], v106[1], v54, v120);
						v123 = (((v74.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
						v126 = v121.wrapping_add(((((v123 as u32)) as u64)));
						if v107 {
							v146 = 128u32.checked_div(4u32).unwrap_or(0);
							if ((0u32 < v146)) {
								v129 = 0u32;
								'l17: loop {
									v132 = (344u32.wrapping_add(4u32.wrapping_mul(v129)) as u64);
									v133 = v118.wrapping_add(v132);
									v135 = (((v126.wrapping_add(v132) as u64)) as *const u32).read_unaligned();
									(((v133 as u64)) as *mut u32).write_unaligned(v135);
									if v107 {
										v152 = v129.wrapping_add(1u32);
										if v107 {
											if ((v152 < v146)) {
												v129 = v152;
												continue 'l17;
											} else {
												break 'b16;
											}
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v138 = (((v116 as u64)) as *const u32).read_unaligned();
					v139 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v106[0], v106[1], v54, v138);
					v140 = (((v116 as u64)) as *const u32).read_unaligned();
					v141 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v106[0], v106[1], v62, v140);
					v143 = (((v141.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i07487b95872cd450(cx, fp.wrapping_add(20480), v106[0], v106[1], v139, v143);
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

