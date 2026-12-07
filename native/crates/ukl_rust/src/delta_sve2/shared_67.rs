//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `wave_source_scan_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic9bebfae611ecf1d(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v13: R<2>;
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
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v155: u32;
	let mut v162: u32;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v195: u32;
	let mut v183: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v206: u32;
	let mut v201: u32;
	let mut v202: u64;
	let mut v204: u32;
	let mut v191: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v212: u32;
	let mut v217: u64;
	let mut v218: bool;
	let mut v227: u64;
	let mut v228: bool;
	let mut v235: u32;
	let mut v236: u64;
	let mut v239: u32;
	let mut v240: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v248: R<2>;
	let mut v249: u32;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v263: u64;
	let mut v264: u32;
	let mut v271: u32;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v281: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v326: u64;
	let mut v327: R<4>;
	let mut v328: u64;
	let mut v289: u32;
	let mut v295: u64;
	let mut v300: R<2>;
	let mut v302: u32;
	let mut v308: u64;
	let mut v313: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v315: u32;
	v13 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(41984);
	i9c8e94a77e689ade(cx, fp.wrapping_add(25088), v13, v62.wrapping_sub(v63));
	v66 = fla((fp as u64).wrapping_add(7936), 176);
	v67 = (l64(v66)[first(&v13) & 7] as u64);
	core::ptr::copy((v67 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v69 = ia215259217eebe44(cx, fp.wrapping_add(25088), v13, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = i6506bd37c82c5674(cx, fp.wrapping_add(25088), v13, v69);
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
			v111 = and_r(v13, v110);
			v112 = bic_r(v13, v111);
			v113 = any(&v112);
			if v113 {
				v116 = cne_r(v103, splat(0u32 as u32));
				v117 = and_r(v112, v116);
				v118 = orr_r(v111, v117);
				v119 = bic_r(v112, v118);
				v120 = any(&v119);
				if v120 {
					v124 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v125 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v119, v62, v124);
					v127 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v128 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v119, v62, v127);
					v130 = (((v128.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v132 = (((v125.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
					v133 = 4u32.wrapping_add(v132);
					v134 = (((v80 as u64)) as *const u32).read_unaligned();
					(v137, v138, v139, v140, v141) = (v119, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v142 = any(&v137);
							if v142 {
								v149 = splat(if ((v138 < v130)) { u32::MAX } else { 0 });
								v150 = and_r(v137, v149);
								v151 = any(&v150);
								if v151 {
									'b24: {
										v155 = (((v128.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v162 = (((v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v155.wrapping_mul(v138).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v165 = splat(if ((v162.wrapping_shr(28u32 as u32) != 1u32)) { u32::MAX } else { 0 });
										v166 = and_r(v150, v165);
										v167 = bic_r(v150, v166);
										v168 = bic_r(v167, v118);
										v169 = any(&v168);
										if v169 {
											v172 = i9bf039b8ee28b1a1(cx, fp.wrapping_add(25088), v168, v125, v128, v138, v134);
											if v172 {
												v183 = bsl_r(v168, add_r(v139, splat(((v162 & 268435455u32)) as u32)), v139);
												(v175, v176, v177) = (v183, v140, v141);
												break 'b24;
											} else {
												v187 = bsl_r(v168, add_r(v140, splat(((v162 & 268435455u32)) as u32)), v140);
												v189 = bsl_r(v168, add_r(v141, splat(1u32 as u32)), v141);
												(v175, v176, v177) = (v139, v187, v189);
												break 'b24;
											}
										} else {
											(v175, v176, v177) = (v139, v140, v141);
											break 'b24;
										}
									}
									v178 = bic_r(v150, v118);
									v179 = any(&v178);
									if v179 {
										v191 = v138.wrapping_add(1u32);
										(v137, v138, v139, v140, v141) = (v178, v191, v175, v176, v177);
										continue 'l12;
									} else {
										(v144, v145, v146) = (v176, v175, v177);
										break 'b17;
									}
								} else {
									(v144, v145, v146) = (v140, v139, v141);
									break 'b17;
								}
							} else {
								(v144, v145, v146) = (v140, v139, v141);
								break 'b17;
							}
						}
						if v120 {
							'b29: {
								v195 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v195 != 0u32)) {
									v206 = 0u32;
									break 'b29;
								} else {
									v201 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v202 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v119, v62, v201);
									v204 = (((v202.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v206 = v204;
									break 'b29;
								}
							}
							v207 = v77.wrapping_add(28u64);
							v208 = (((v207 as u64)) as *const u32).read_unaligned();
							v209 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v119, v62, v208);
							v211 = (((v209.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v212 = 4u32.wrapping_mul(v133);
							v217 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v212 as u32), add_r(splat(v206 as u32), v144))), R([vdupq_n_u32(0); 2])))[first(&v119) & 7] as u64);
							v218 = i82b155760a7a5560(cx, fp.wrapping_add(25088), v119, v88, 4u32, v217);
							if ((!v218)) {
								return ;
							} else {
								if v120 {
									v227 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v212 as u32), add_r(splat(v211 as u32), v145))), R([vdupq_n_u32(0); 2])))[first(&v119) & 7] as u64);
									v228 = i82b155760a7a5560(cx, fp.wrapping_add(25088), v119, v88, 7u32, v227);
									if ((!v228)) {
										return ;
									} else {
										if v120 {
											v235 = (((v77.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v236 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v119, v62, v235);
											i4562f707c6534e6a(cx, fp.wrapping_add(25088), v119, v125, v128, v236, v130, v134, 1u32);
											v239 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v240 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v119, v62, v239);
											v241 = (((v207 as u64)) as *const u32).read_unaligned();
											v242 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v119, v62, v241);
											v244 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v245 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v119, v62, v244);
											(v248, v249, v250, v251) = (v119, 0u32, splat(v211 as u32), splat(v206 as u32));
											'l38: loop {
												'b43: {
													v252 = any(&v248);
													if v252 {
														v258 = splat(if ((v249 < v130)) { u32::MAX } else { 0 });
														v259 = and_r(v248, v258);
														v260 = any(&v259);
														if v260 {
															'b50: {
																v263 = v128.wrapping_add(324u64);
																v264 = (((v263 as u64)) as *const u32).read_unaligned();
																v271 = (((v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v264.wrapping_mul(v249).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v274 = splat(if ((v271.wrapping_shr(28u32 as u32) != 1u32)) { u32::MAX } else { 0 });
																v275 = and_r(v259, v274);
																v276 = bic_r(v259, v275);
																v277 = bic_r(v276, v118);
																v278 = any(&v277);
																if v278 {
																	v281 = i9bf039b8ee28b1a1(cx, fp.wrapping_add(25088), v277, v125, v128, v249, v134);
																	if v281 {
																		v289 = (((v263 as u64)) as *const u32).read_unaligned();
																		v295 = v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v289.wrapping_mul(v249).wrapping_add(3u32))) as u64)));
																		(((v295 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(268435456u32 as u32), v250))[last(&v277)] as u32));
																		v300 = bsl_r(v277, add_r(v250, splat(((v271 & 268435455u32)) as u32)), v250);
																		(v284, v285) = (v300, v251);
																		break 'b50;
																	} else {
																		v302 = (((v263 as u64)) as *const u32).read_unaligned();
																		v308 = v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v302.wrapping_mul(v249).wrapping_add(3u32))) as u64)));
																		(((v308 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(268435456u32 as u32), v251))[last(&v277)] as u32));
																		v313 = bsl_r(v277, add_r(v251, splat(((v271 & 268435455u32)) as u32)), v251);
																		(v284, v285) = (v250, v313);
																		break 'b50;
																	}
																} else {
																	(v284, v285) = (v250, v251);
																	break 'b50;
																}
															}
															v286 = bic_r(v259, v118);
															v287 = any(&v286);
															if v287 {
																v315 = v249.wrapping_add(1u32);
																(v248, v249, v250, v251) = (v286, v315, v284, v285);
																continue 'l38;
															} else {
																(v254, v255) = (v285, v284);
																break 'b43;
															}
														} else {
															(v254, v255) = (v251, v250);
															break 'b43;
														}
													} else {
														(v254, v255) = (v251, v250);
														break 'b43;
													}
												}
												if v120 {
													(((v240.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v254)[last(&v119)] as u32));
													(((v240.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
													(((v242.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v255)[last(&v119)] as u32));
													(((v242.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
													v326 = v245.wrapping_add(336u64);
													v327 = cat_w(v146, R([vdupq_n_u32(0); 2]));
													v328 = (((v326 as u64)) as *const u64).read_unaligned();
													(((v326 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v328 as u64), v327))[last(&v119)] as u64));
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

/// `enc_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic9d572c7ce1f165f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: u64) {
	let mut v1: R<2>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: u64;
	let mut v27: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	'b3: {
		v1 = k;
		v13 = fla((fp as u64).wrapping_add(12544), 360);
		v14 = fla((fp as u64).wrapping_add(24064), 248);
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a2)[first(&v1) & 7] as u64);
		v21 = eq64(a2, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			v26 = (fp as u64).wrapping_add(24064);
			v27 = (fp as u64).wrapping_add(61440);
			i714707c691121604(cx, fp.wrapping_add(44032), v1, a0, a2, v26.wrapping_sub(v27));
			break 'b3;
		} else {
			v31 = (fp as u64).wrapping_add(24064);
			v32 = (fp as u64).wrapping_add(61440);
			idf4170f86b81bfe2(cx, fp.wrapping_add(44032), v1, v15, v19, v31.wrapping_sub(v32));
			break 'b3;
		}
	}
	cpy(at((fp as u64).wrapping_add(12544), iota(0), 360), at((fp as u64).wrapping_add(24064), iota(0), 248), &v1, 248);
	v37 = add64(v13, splat64(248u64 as u64));
	cpy(at((fp as u64).wrapping_add(12544).wrapping_add(248u64), iota(0), 360), l64(a3), &v1, 104);
	v39 = lda_u64_o(a1, v1);
	v41 = lda_u32(add64(a3, splat64(24u64 as u64)), v1);
	v43 = lda_u32(add64(a3, splat64(28u64 as u64)), v1);
	v45 = lda_u32_o(add64(v39, splat64(36u64 as u64)), v1);
	v47 = cne_r(v45, splat(0u32 as u32));
	v48 = bic_r(v1, v47);
	v49 = bsl_r(v48, v41, v43);
	v50 = fla((fp as u64).wrapping_add(32256), 360);
	v51 = add64(splat64(a4 as u64), v50);
	v52 = add64(v51, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(32256).wrapping_add((a4 as u64)).wrapping_add(0u64), iota(0), 360), at((fp as u64).wrapping_add(12544).wrapping_add(0u64), iota(0), 360), &v1, 248);
	cpy(at((fp as u64).wrapping_add(32256).wrapping_add((a4 as u64)).wrapping_add(248u64), iota(0), 360), at((fp as u64).wrapping_add(12544).wrapping_add(248u64), iota(0), 360), &v1, 104);
	stj_u32(v1, v49, |j| (((fp as u64).wrapping_add(32256).wrapping_add((a4 as u64)).wrapping_add(352u64)).wrapping_add(j as u64 * 360)) as *mut u8);
	return ;
}

/// `chains_names_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ica160a27f8a89a23(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v53, v59);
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
			if v54 {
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
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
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
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `wv_ends_here`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ica17b239ec895bc1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a2), splat(0u32 as u32))));
	v19 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
	v20 = i15e3c223888abed2(cx, fp.wrapping_add(1536), v1, a0, v19, a3);
	v23 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v20), 1);
	v24 = ceq_r(v23, splat(6u32 as u32));
	return orr_r(v24, ceq_r(v23, splat(8u32 as u32)));
}

/// `rr_entry`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ica2b692c3d245730(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	'b3: {
		v1 = k;
		v9 = 0u32;
		v11 = a0.wrapping_add(8u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = a0.wrapping_add(40u64);
		v14 = (((v11 as u64)) as *const u64).read_unaligned();
		v15 = i267db80a0380b722(cx, fp.wrapping_add(1536), v1, v12, v13, v14, a1);
		v16 = a0.wrapping_add(24u64);
		v17 = (((v16 as u64)) as *const u64).read_unaligned();
		v19 = (((v17.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v21 = clt_r(v15, splat(v19 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v21);
		v24 = any(&v22);
		if v24 {
			v26 = (((v16 as u64)) as *const u64).read_unaligned();
			v28 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v15));
			v31 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v22, v28), 1);
			v34 = v31;
			break 'b3;
		} else {
			v34 = splat(v9 as u32);
			break 'b3;
		}
	}
	return bsl_r(v23, splat(0u32 as u32), v34);
}

/// `wv_xknown`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ica340621ce7e1d00(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v12: bool;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	'b5: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		v17 = (l64(a0)[first(&v1) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v26 = add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), a3))));
				v27 = add64(a0, splat64(176u64 as u64));
				v28 = lda_u64(v27, v1);
				v29 = cat_w(v26, R([vdupq_n_u32(0); 2]));
				v31 = lda_u32_o(add64(v28, v29), v1);
				v33 = ceq_r(v31, splat(1u32 as u32));
				v34 = and_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i67739ee5282c381c(cx, fp.wrapping_add(11264), v34, a0, a1, a3);
					v42 = cne_r(v41, splat(4294967295u32 as u32));
					(v45, v46) = (v34, v42);
					break 'b6;
				} else {
					(v45, v46) = (v6, splat(if v12 { u32::MAX } else { 0 }));
					break 'b6;
				}
			}
			v47 = bic_r(v1, v45);
			v48 = any(&v47);
			if v48 {
				v50 = ceq_r(v31, splat(2u32 as u32));
				v51 = v50;
				v52 = and_r(v47, v51);
				v53 = lda_u64(v27, v52);
				v57 = lda_u32_o(add64(v53, cat_w(add_r(v26, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v52);
				v58 = and_r(v57, splat(255u32 as u32));
				v60 = lda_u32(add64(a0, splat64(256u64 as u64)), v52);
				v63 = and_r(v50, ceq_r(v58, v60));
				v64 = and_r(v47, v63);
				v65 = bsl_r(v64, splat(if false { u32::MAX } else { 0 }), v46);
				v66 = orr_r(v45, v64);
				v67 = bic_r(v47, v66);
				v68 = any(&v67);
				if v68 {
					v71 = lda_u64(v27, v67);
					v73 = lda_u32_o(add64(v71, v29), v67);
					v74 = ceq_r(v73, splat(2u32 as u32));
					v76 = orr_r(v74, ceq_r(v73, splat(4u32 as u32)));
					v79 = bsl_r(v67, orr_r(v76, ceq_r(v73, splat(5u32 as u32))), v65);
					v39 = v79;
					break 'b5;
				} else {
					v39 = v65;
					break 'b5;
				}
			} else {
				v39 = v46;
				break 'b5;
			}
		} else {
			v37 = i33c11fdb3bf4a9a3(cx, fp.wrapping_add(0), v1, v17, a1, a2, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `rl_cell`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ica37937276c61c21(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v10: i64;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v51: u32;
	let mut v52: R<4>;
	let mut v54: u64;
	let mut v101: u64;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v102: u64;
	let mut v68: R<4>;
	let mut v103: u64;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v97: R<4>;
	'b5: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = (l64(a0)[first(&v1) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = i4affa985f4d68392(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
				v33 = cne_r(v31, splat(4294967295u32 as u32));
				v34 = and_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					v41 = ieb52b72c7efd60e1(cx, fp.wrapping_add(9216), v34, a0, a3, a4, v31);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v8, splat64(v10 as u64));
					break 'b6;
				}
			}
			v46 = bic_r(v1, v44);
			v47 = any(&v46);
			if v47 {
				'b12: {
					if v47 {
						v51 = 0u32;
						'l11: loop {
							v52 = fla((fp as u64).wrapping_add(7168), 4);
							v54 = ((v51 as u64)).wrapping_mul(8u64);
							v101 = v54.wrapping_shl(5u64 as u32);
							v55 = add64(v52, splat64(v101 as u64));
							v57 = ieb52b72c7efd60e1(cx, fp.wrapping_add(9216), v46, a0, a3, a4, splat(11u32.wrapping_add(v51) as u32));
							{ let v: R<4> = v57; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v101 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v46, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v101 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v101 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v46, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v101 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
							if v47 {
								v80 = v51.wrapping_add(1u32);
								if v47 {
									if ((v80 < 4u32)) {
										v51 = v80;
										continue 'l11;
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
				}
				v66 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v46);
				v67 = fla((fp as u64).wrapping_add(7168), 4);
				v102 = (fp as u64).wrapping_add(7168);
				v68 = fla((fp as u64).wrapping_add(8192), 4);
				v103 = (fp as u64).wrapping_add(8192);
				v69 = i418183ffeb9171e6(cx, fp.wrapping_add(9216), v46, a0, v66, v102, v103);
				v71 = ceq_r(v69, R([vdupq_n_u32(0); 2]));
				v72 = and_r(v46, v71);
				v73 = bsl_w(v72, splat64((0i64 as i64) as u64), v45);
				v74 = orr_r(v44, v72);
				v75 = bic_r(v46, v74);
				v76 = any(&v75);
				if v76 {
					v88 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v89 = if7c502eb9662b5bd(cx, fp.wrapping_add(9216), v75, a0, v88);
					v90 = fla((fp as u64).wrapping_add(8320), 4);
					v91 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v95 = lda_u32_o(add64(v89, cat_w(add_r(v91, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v75);
					v97 = bsl_w(v75, cat_w(v95, R([vdupq_n_u32(0); 2])), v73);
					v39 = v97;
					break 'b5;
				} else {
					v39 = v73;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = ie0ba4d27e637fb0c(cx, fp.wrapping_add(0), v1, v20, v24, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `rr_lang_name`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ica6a55c51f03c195(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v22: u64;
	let mut v30: u32;
	let mut v33: u32;
	let mut v36: u64;
	let mut v41: u32;
	let mut v44: u64;
	let mut v46: R<4>;
	'b3: {
		v3 = k;
		v12 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v16 = 336u32.wrapping_add(4u32.wrapping_mul(v12));
		v18 = v16.wrapping_add(4u32.wrapping_mul(v14));
		v19 = (fp as u64).wrapping_add(1536);
		core::ptr::write_bytes((v19 as u64) as *mut u8, 0, 24);
		(((v19 as u64)) as *mut u64).write_unaligned(a0);
		v22 = (fp as u64).wrapping_add(1544);
		if ((a1 > 0u32)) {
			v30 = (((a0.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v33 = v30;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	(((v22 as u64)) as *mut u32).write_unaligned(v18.wrapping_add(v33));
	v36 = (fp as u64).wrapping_add(1548);
	v41 = (((a0.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	(((v36 as u64)) as *mut u32).write_unaligned(v18.wrapping_add(v41));
	v44 = (fp as u64).wrapping_add(1552);
	(((v44 as u64)) as *mut u8).write_unaligned((false as u8));
	v46 = fla((fp as u64).wrapping_add(2560), 24);
	cpy(at((fp as u64).wrapping_add(2560).wrapping_add((a2 as u64)), iota(0), 24), [(v19 as u64); 8], &v3, 24);
	return ;
}

/// `clif_f16_columns`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ica858ac3c5e66a55(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v32: u32;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v30 = lda_u32_o(add64(a1, splat64((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v34 = v30;
			break 'b3;
		} else {
			v32 = if0de564133859031(cx, fp.wrapping_add(0), v0, v8, v12, v17, a3);
			v34 = splat(v32 as u32);
			break 'b3;
		}
	}
	return v34;
}

/// `clif_t_hop`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ica9a412076a97a71(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v12: u32;
	let mut v15: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v31: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	'b3: {
		v0 = k;
		if ((a3 == 4294967295u32)) {
			v14 = 4294967295u32;
			break 'b3;
		} else {
			v12 = a3.wrapping_add(1u32);
			v14 = v12;
			break 'b3;
		}
	}
	v15 = (a3 as u64);
	v19 = lt64(splat64(4294967295u64 as u64), add64(splat64(v15 as u64), cat_w(a4, R([vdupq_n_u32(0); 2]))));
	v20 = bic_r(v0, v19);
	v22 = bsl_r(v20, add_r(splat(a3 as u32), a4), splat(4294967295u32 as u32));
	v24 = clt_r(v22, splat(v14 as u32));
	v25 = bic_r(v0, v24);
	v26 = bsl_r(v25, v22, splat(v14 as u32));
	v31 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v33 = clt_r(v26, splat(v31 as u32));
	v34 = bic_r(v0, v33);
	v35 = bsl_r(v34, splat(v31 as u32), v26);
	v37 = clt_r(v35, splat(v14 as u32));
	v38 = bic_r(v0, v37);
	return bsl_r(v38, v35, splat(v14 as u32));
}

/// `po_walk`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn icaa5b7b96b87018f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u64, a5: u64, a6: R<4>, a7: bool, a8: u64) -> R<2> {
	let mut v7: R<2>;
	let mut v742: R<4>;
	let mut v743: u64;
	let mut v744: u64;
	let mut v745: R<4>;
	let mut v746: R<4>;
	let mut v747: u64;
	let mut v748: u64;
	let mut v749: R<4>;
	let mut v750: R<4>;
	let mut v751: u64;
	let mut v752: u64;
	let mut v753: R<4>;
	let mut v21: R<2>;
	let mut v23: u64;
	let mut v35: u32;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<4>;
	let mut v59: u32;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v65: R<2>;
	let mut v71: bool;
	let mut v104: bool;
	let mut v73: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v117: R<2>;
	let mut v118: u32;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v129: bool;
	let mut v695: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v151: u64;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v704: u32;
	let mut v705: R<2>;
	let mut v702: R<2>;
	let mut v162: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: R<2>;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v285: R<4>;
	let mut v286: R<2>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v290: R<4>;
	let mut v291: R<2>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v296: R<4>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<4>;
	let mut v706: u64;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: bool;
	let mut v716: R<4>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v304: R<4>;
	let mut v306: R<4>;
	let mut v308: R<4>;
	let mut v309: R<4>;
	let mut v311: R<4>;
	let mut v312: R<4>;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v317: R<4>;
	let mut v318: R<4>;
	let mut v320: R<2>;
	let mut v321: R<4>;
	let mut v325: R<2>;
	let mut v326: u32;
	let mut v327: R<2>;
	let mut v302: R<2>;
	let mut v725: R<4>;
	let mut v729: R<2>;
	let mut v732: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v272: u32;
	let mut v328: bool;
	let mut v197: R<4>;
	let mut v200: R<4>;
	let mut v202: R<4>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v330: R<2>;
	let mut v734: u32;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v229: R<4>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v341: u64;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v245: R<4>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v354: R<2>;
	let mut v373: R<2>;
	let mut v374: u32;
	let mut v375: R<2>;
	let mut v376: R<4>;
	let mut v377: R<4>;
	let mut v378: R<4>;
	let mut v379: R<4>;
	let mut v380: R<4>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<4>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v389: R<4>;
	let mut v390: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<4>;
	let mut v402: R<2>;
	let mut v403: R<4>;
	let mut v404: R<4>;
	let mut v405: R<4>;
	let mut v406: R<4>;
	let mut v407: R<4>;
	let mut v408: R<4>;
	let mut v409: R<4>;
	let mut v410: R<4>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v246: R<4>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: bool;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v251: R<4>;
	let mut v254: R<2>;
	let mut v258: R<4>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v419: R<4>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v428: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: bool;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v632: R<4>;
	let mut v633: R<4>;
	let mut v634: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v640: R<4>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: bool;
	let mut v370: u32;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<4>;
	let mut v650: R<4>;
	let mut v652: R<4>;
	let mut v653: R<4>;
	let mut v656: R<4>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v657: R<4>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v458: R<2>;
	let mut v459: R<4>;
	let mut v460: R<4>;
	let mut v461: R<4>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<4>;
	let mut v470: R<4>;
	let mut v471: R<4>;
	let mut v472: R<4>;
	let mut v473: R<2>;
	let mut v662: R<4>;
	let mut v665: R<2>;
	let mut v669: R<4>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v679: R<4>;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v482: R<2>;
	let mut v474: R<2>;
	let mut v475: bool;
	let mut v685: R<4>;
	let mut v687: R<4>;
	let mut v689: R<4>;
	let mut v691: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: bool;
	let mut v609: u32;
	let mut v490: R<4>;
	let mut v493: R<4>;
	let mut v495: R<4>;
	let mut v497: R<4>;
	let mut v499: R<4>;
	let mut v501: R<4>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v506: R<4>;
	let mut v507: R<4>;
	let mut v508: R<4>;
	let mut v509: R<4>;
	let mut v510: R<4>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: bool;
	let mut v523: R<4>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: bool;
	let mut v539: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v552: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: bool;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: bool;
	let mut v562: R<2>;
	let mut v553: R<2>;
	let mut v593: R<2>;
	let mut v596: R<4>;
	let mut v598: R<4>;
	let mut v600: R<4>;
	let mut v602: R<4>;
	let mut v604: R<2>;
	let mut v606: R<2>;
	let mut v566: R<4>;
	let mut v568: R<4>;
	let mut v569: R<4>;
	let mut v570: R<4>;
	let mut v571: R<4>;
	let mut v572: R<4>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<4>;
	let mut v578: R<4>;
	let mut v579: R<4>;
	let mut v580: R<4>;
	let mut v581: R<4>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v587: R<2>;
	let mut v590: R<2>;
	let mut v564: R<2>;
	let mut v591: R<2>;
	'b4: {
		v7 = k;
		v742 = fla((fp as u64).wrapping_add(0), 4);
		v743 = (fp as u64).wrapping_add(0);
		v744 = a4.wrapping_sub(v743);
		v745 = add64(v742, splat64(v744 as u64));
		v746 = fla((fp as u64).wrapping_add(0), 4);
		v747 = (fp as u64).wrapping_add(0);
		v748 = a5.wrapping_sub(v747);
		v749 = add64(v746, splat64(v748 as u64));
		v750 = fla((fp as u64).wrapping_add(0), 4);
		v751 = (fp as u64).wrapping_add(0);
		v752 = a8.wrapping_sub(v751);
		v753 = add64(v750, splat64(v752 as u64));
		v21 = R([vdupq_n_u32(0); 2]);
		v23 = 0u64;
		v35 = 0u32;
		v42 = false;
		v45 = lda_u32(add64(a1, splat64(56u64 as u64)), v7);
		v46 = add64(a1, splat64(52u64 as u64));
		v47 = lda_u32(v46, v7);
		v49 = ceq_r(v47, splat(64u32 as u32));
		v50 = bic_r(v7, v49);
		v51 = lda_u32(v46, v50);
		v55 = bsl_w(v50, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v51, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(18446744073709551615u64 as u64));
		if a7 {
			v59 = 0u32;
			'l3: loop {
				sta_u8(add64(a6, cat_w(add_r(add_r(v45, splat(88u32 as u32)), splat(v59 as u32)), R([vdupq_n_u32(0); 2]))), v7, splat(0u8 as u32));
				v65 = add_r(v45, splat(152u32 as u32));
				sta_u32(add64(a6, cat_w(add_r(v65, splat(4u32.wrapping_mul(v59) as u32)), R([vdupq_n_u32(0); 2]))), v7, splat(0u32 as u32));
				v71 = any(&v7);
				if v71 {
					v73 = v59.wrapping_add(1u32);
					if v71 {
						if ((v73 < 64u32)) {
							v59 = v73;
							continue 'l3;
						} else {
							(v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b4;
						}
					} else {
						(v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
						break 'b4;
					}
				} else {
					(v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b4;
				}
			}
		} else {
			(v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v104 = any(&v81);
			if v104 {
				v110 = ne64(v82, v55);
				v111 = and_r(v81, v110);
				v112 = any(&v111);
				if v112 {
					(v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128) = (v111, 0u32, v82, v83, v84, v85, v86, v87, v88, v89, v90, splat(if false { u32::MAX } else { 0 }));
					'l16: loop {
						'b26: {
							v129 = any(&v117);
							if v129 {
								v144 = lda_u32(v46, v117);
								v146 = clt_r(splat(v118 as u32), v144);
								v147 = and_r(v117, v146);
								v148 = any(&v147);
								if v148 {
									'b38: {
										v151 = (v118 as u64);
										v155 = ne64(and_r(shr64(v119, (v151 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
										v156 = and_r(v147, v155);
										v157 = bic_r(v147, v156);
										v158 = bic_r(v157, v120);
										v159 = any(&v158);
										if v159 {
											'b44: {
												v162 = fla((fp as u64).wrapping_add(15104), 4);
												v163 = i3509d84c4d4903e0(cx, fp.wrapping_add(22016), v158, a0, a1, splat(v118 as u32), v119, v162);
												v164 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v165 = ceq_r(v164, splat(0u32 as u32));
												v166 = v165;
												v167 = bic_r(v158, v166);
												v168 = any(&v167);
												if v168 {
													v184 = iac8da550c5fec10a(cx, fp.wrapping_add(22016), v167, a0, a1, splat(v118 as u32), v119);
													v186 = bsl_r(v167, ceq_r(v184, R([vdupq_n_u32(0); 2])), v165);
													v189 = v186;
													break 'b44;
												} else {
													v189 = v165;
													break 'b44;
												}
											}
											v190 = v189;
											v191 = and_r(v158, v190);
											v192 = orr_r(v156, v191);
											v193 = bic_r(v158, v192);
											v194 = bic_r(v193, v120);
											v195 = any(&v194);
											if v195 {
												v197 = fla((fp as u64).wrapping_add(15360), 48);
												ibd112422ee263ad4(cx, fp.wrapping_add(36864), v194, a0, a1, splat(v118 as u32), v119, v197);
												v200 = ld_u64(((fp as u64).wrapping_add(15360).wrapping_add(8u64)) as *const u8, iota(0), 48);
												v202 = ld_u64(((fp as u64).wrapping_add(15360).wrapping_add(24u64)) as *const u8, iota(0), 48);
												v204 = ld_u32(((fp as u64).wrapping_add(15360).wrapping_add(40u64)) as *const u8, iota(0), 48);
												v206 = ld_u32(((fp as u64).wrapping_add(15360).wrapping_add(44u64)) as *const u8, iota(0), 48);
												v207 = bsl_w(v194, v200, v121);
												v208 = bsl_w(v194, v202, v122);
												v209 = bsl_r(v194, v204, v123);
												v210 = bsl_r(v194, v206, v124);
												v212 = ceq_r(v210, splat(0u32 as u32));
												v213 = and_r(v194, v212);
												v214 = bsl_r(v213, splat(if false { u32::MAX } else { 0 }), v125);
												v215 = orr_r(v120, v213);
												v216 = bic_r(v194, v192);
												v217 = bic_r(v216, v215);
												v218 = any(&v217);
												if v218 {
													'b70: {
														v221 = i062108947cc6b028(cx, fp.wrapping_add(22016), v217, v197, v126, v127);
														v222 = bsl_w(v217, v221, v126);
														v223 = ge64(splat64(4294967295u64 as u64), v127);
														v226 = and_r(v223, ge64(splat64(4294967295u64 as u64), v207));
														v227 = and_r(v217, v226);
														v229 = shr64(mul64(v127, v207), (16u64 as u32) % 64);
														v230 = bic_r(v217, v192);
														v231 = bic_r(v230, v227);
														v232 = any(&v231);
														if v232 {
															v236 = ge64(v127, v207);
															v237 = bic_r(v231, v236);
															v238 = bsl_w(v237, v207, v127);
															v239 = bsl_w(v237, v127, v207);
															v241 = i8f91b9a45f00b2c2(cx, fp.wrapping_add(23552), v231, shr64(v238, (16u64 as u32) % 64), v239);
															v242 = bsl_w(v231, v241, v229);
															v245 = v242;
															break 'b70;
														} else {
															v245 = v229;
															break 'b70;
														}
													}
													'b82: {
														v246 = bsl_w(v217, v245, v127);
														if a7 {
															v251 = add64(a6, cat_w(add_r(add_r(v45, splat(88u32 as u32)), splat(v118 as u32)), R([vdupq_n_u32(0); 2])));
															sta_u8(v251, v217, and_r(v209, splat(0xff)));
															v254 = add_r(v45, splat(152u32 as u32));
															v258 = add64(a6, cat_w(add_r(v254, splat(4u32.wrapping_mul(v118) as u32)), R([vdupq_n_u32(0); 2])));
															v260 = lt64(splat64(4294967295u64 as u64), v208);
															v261 = bic_r(v217, v260);
															sta_u32(v258, v217, bsl_r(v261, (lo::<2, 4>(v208)), splat(4294967295u32 as u32)));
															break 'b82;
														} else {
															break 'b82;
														}
													}
													v269 = bsl_w(v217, orr_r(v119, splat64(1u64.wrapping_shl(v151 as u32) as u64)), v119);
													v270 = bsl_r(v217, splat(if true { u32::MAX } else { 0 }), v128);
													(v171, v172, v173, v174, v175, v176, v177, v178, v179, v180) = (v215, v269, v207, v208, v209, v210, v214, v222, v246, v270);
													break 'b38;
												} else {
													(v171, v172, v173, v174, v175, v176, v177, v178, v179, v180) = (v215, v119, v207, v208, v209, v210, v214, v126, v127, v128);
													break 'b38;
												}
											} else {
												(v171, v172, v173, v174, v175, v176, v177, v178, v179, v180) = (v120, v119, v121, v122, v123, v124, v125, v126, v127, v128);
												break 'b38;
											}
										} else {
											(v171, v172, v173, v174, v175, v176, v177, v178, v179, v180) = (v120, v119, v121, v122, v123, v124, v125, v126, v127, v128);
											break 'b38;
										}
									}
									v181 = bic_r(v147, v171);
									v182 = any(&v181);
									if v182 {
										v272 = v118.wrapping_add(1u32);
										(v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128) = (v181, v272, v172, v171, v173, v174, v175, v176, v177, v178, v179, v180);
										continue 'l16;
									} else {
										(v131, v132, v133, v134, v135, v136, v137, v138, v139, v140) = (v171, v180, v173, v174, v172, v177, v178, v179, v175, v176);
										break 'b26;
									}
								} else {
									(v131, v132, v133, v134, v135, v136, v137, v138, v139, v140) = (v120, v128, v121, v122, v119, v125, v126, v127, v123, v124);
									break 'b26;
								}
							} else {
								(v131, v132, v133, v134, v135, v136, v137, v138, v139, v140) = (v120, v128, v121, v122, v119, v125, v126, v127, v123, v124);
								break 'b26;
							}
						}
						'b41: {
							v141 = bic_r(v111, v131);
							v142 = any(&v141);
							if v142 {
								v275 = v132;
								v276 = and_r(v141, v275);
								v277 = bic_r(v141, v276);
								v278 = bic_r(v277, v131);
								v279 = any(&v278);
								if v279 {
									v304 = fla((fp as u64).wrapping_add(15104), 48);
									stj_u64(v278, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(15104)).wrapping_add(j as u64 * 48)) as *mut u8);
									v306 = fla((fp as u64).wrapping_add(15112), 48);
									stj_u64(v278, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(15112)).wrapping_add(j as u64 * 48)) as *mut u8);
									v308 = bsl_w(v278, splat64(0u64 as u64), v91);
									v309 = fla((fp as u64).wrapping_add(15120), 48);
									stj_u64(v278, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(15120)).wrapping_add(j as u64 * 48)) as *mut u8);
									v311 = bsl_w(v278, splat64(0u64 as u64), v133);
									v312 = fla((fp as u64).wrapping_add(15128), 48);
									stj_u64(v278, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(15128)).wrapping_add(j as u64 * 48)) as *mut u8);
									v314 = bsl_w(v278, splat64(0u64 as u64), v92);
									v315 = fla((fp as u64).wrapping_add(15136), 48);
									stj_u64(v278, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(15136)).wrapping_add(j as u64 * 48)) as *mut u8);
									v317 = bsl_w(v278, splat64(0u64 as u64), v134);
									v318 = fla((fp as u64).wrapping_add(15144), 48);
									stj_u32(v278, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(15144)).wrapping_add(j as u64 * 48)) as *mut u8);
									v320 = bsl_r(v278, splat(0u32 as u32), v93);
									v321 = fla((fp as u64).wrapping_add(15148), 48);
									stj_u32(v278, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(15148)).wrapping_add(j as u64 * 48)) as *mut u8);
									(v325, v326, v327) = (v278, 0u32, splat(if false { u32::MAX } else { 0 }));
									'l47: loop {
										'b59: {
											v328 = any(&v325);
											if v328 {
												v332 = lda_u32(v46, v325);
												v333 = clt_r(splat(v326 as u32), v332);
												v336 = and_r(v333, ceq_r(v327, R([vdupq_n_u32(0); 2])));
												v337 = and_r(v325, v336);
												v338 = any(&v337);
												if v338 {
													'b71: {
														v341 = (v326 as u64);
														v344 = eq64(and_r(shr64(v135, (v341 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
														v345 = v344;
														v346 = and_r(v337, v345);
														v347 = any(&v346);
														if v347 {
															v350 = i0f43457ab5e46d45(cx, fp.wrapping_add(22016), v346, a0, a1, splat(v326 as u32));
															v351 = bsl_r(v346, v350, v344);
															v354 = v351;
															break 'b71;
														} else {
															v354 = v344;
															break 'b71;
														}
													}
													'b83: {
														v355 = v354;
														v356 = and_r(v337, v355);
														v357 = any(&v356);
														if v357 {
															v359 = iac8da550c5fec10a(cx, fp.wrapping_add(22016), v356, a0, a1, splat(v326 as u32), v135);
															v360 = bsl_r(v356, v359, v354);
															v363 = v360;
															break 'b83;
														} else {
															v363 = v354;
															break 'b83;
														}
													}
													v364 = v363;
													v365 = and_r(v337, v364);
													v366 = bsl_r(v365, splat(if true { u32::MAX } else { 0 }), v327);
													v367 = bic_r(v337, v131);
													v368 = any(&v367);
													if v368 {
														v370 = v326.wrapping_add(1u32);
														(v325, v326, v327) = (v367, v370, v366);
														continue 'l47;
													} else {
														v330 = v366;
														break 'b59;
													}
												} else {
													v330 = v327;
													break 'b59;
												}
											} else {
												v330 = v327;
												break 'b59;
											}
										}
										'b73: {
											if v279 {
												(v373, v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390) = (v278, 0u32, v131, v94, v95, v96, v97, v98, v99, v100, v136, splat(4294967295u32 as u32), splat(if false { u32::MAX } else { 0 }), v308, v311, v314, v317, v320);
												'l72: loop {
													'b84: {
														v392 = ceq_r(a3, splat(2u32 as u32));
														v393 = and_r(v373, v392);
														v394 = bic_r(v373, v392);
														v395 = any(&v393);
														if v395 {
															v419 = lda_u64(add64(a1, splat64(16u64 as u64)), v393);
															v424 = lda_u8(add64(v419, cat_w(add_r(add_r(v45, splat(24u32 as u32)), splat(v374 as u32)), R([vdupq_n_u32(0); 2]))), v393);
															v425 = v424;
															v428 = v425;
															break 'b84;
														} else {
															v428 = splat(v35 as u32);
															break 'b84;
														}
													}
													'b93: {
														v429 = bsl_r(v394, splat(v374 as u32), v428);
														v430 = lda_u32(v46, v373);
														v431 = cge_r(v429, v430);
														v436 = orr_r(v431, ne64(and_r(shrv64(v135, and_r(lo::<2, 4>(cat_w(v429, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
														v437 = v436;
														v438 = bic_r(v373, v437);
														v439 = any(&v438);
														if v439 {
															v441 = i0f43457ab5e46d45(cx, fp.wrapping_add(22016), v438, a0, a1, v429);
															v443 = bsl_r(v438, ceq_r(v441, R([vdupq_n_u32(0); 2])), v436);
															v446 = v443;
															break 'b93;
														} else {
															v446 = v436;
															break 'b93;
														}
													}
													'b101: {
														v447 = v446;
														v448 = and_r(v373, v447);
														v449 = bic_r(v373, v448);
														v450 = bic_r(v449, v375);
														v451 = any(&v450);
														if v451 {
															'b103: {
																v453 = v330;
																v454 = and_r(v450, v453);
																v455 = any(&v454);
																if v455 {
																	v477 = iac8da550c5fec10a(cx, fp.wrapping_add(22016), v454, a0, a1, v429, v135);
																	v479 = bsl_r(v454, ceq_r(v477, R([vdupq_n_u32(0); 2])), v330);
																	v482 = v479;
																	break 'b103;
																} else {
																	v482 = v330;
																	break 'b103;
																}
															}
															v483 = v482;
															v484 = and_r(v450, v483);
															v485 = orr_r(v448, v484);
															v486 = bic_r(v450, v485);
															v487 = bic_r(v486, v375);
															v488 = any(&v487);
															if v488 {
																v490 = fla((fp as u64).wrapping_add(17664), 48);
																ibd112422ee263ad4(cx, fp.wrapping_add(36864), v487, a0, a1, v429, v135, v490);
																v493 = ld_u64(((fp as u64).wrapping_add(17664).wrapping_add(0u64)) as *const u8, iota(0), 48);
																v495 = ld_u64(((fp as u64).wrapping_add(17664).wrapping_add(8u64)) as *const u8, iota(0), 48);
																v497 = ld_u64(((fp as u64).wrapping_add(17664).wrapping_add(16u64)) as *const u8, iota(0), 48);
																v499 = ld_u64(((fp as u64).wrapping_add(17664).wrapping_add(24u64)) as *const u8, iota(0), 48);
																v501 = ld_u64(((fp as u64).wrapping_add(17664).wrapping_add(32u64)) as *const u8, iota(0), 48);
																v503 = ld_u32(((fp as u64).wrapping_add(17664).wrapping_add(40u64)) as *const u8, iota(0), 48);
																v505 = ld_u32(((fp as u64).wrapping_add(17664).wrapping_add(44u64)) as *const u8, iota(0), 48);
																v506 = bsl_w(v487, v493, v376);
																v507 = bsl_w(v487, v495, v377);
																v508 = bsl_w(v487, v497, v378);
																v509 = bsl_w(v487, v499, v379);
																v510 = bsl_w(v487, v501, v380);
																v511 = bsl_r(v487, v503, v381);
																v512 = bsl_r(v487, v505, v382);
																v514 = ceq_r(v512, splat(0u32 as u32));
																v515 = and_r(v487, v514);
																v516 = bsl_r(v515, splat(if false { u32::MAX } else { 0 }), v383);
																v517 = orr_r(v375, v515);
																v518 = bic_r(v487, v485);
																v519 = bic_r(v518, v517);
																v520 = any(&v519);
																if v520 {
																	'b118: {
																		v523 = fla((fp as u64).wrapping_add(20736), 4);
																		v524 = i3509d84c4d4903e0(cx, fp.wrapping_add(22016), v519, a0, a1, v429, v135, v523);
																		v525 = cne_r(v524, splat(0u32 as u32));
																		v526 = and_r(v525, splat(1));
																		v528 = ceq_r(v384, splat(4294967295u32 as u32));
																		v529 = bic_r(v519, v528);
																		v530 = any(&v529);
																		if v530 {
																			'b121: {
																				v534 = cne_r(a3, splat(1u32 as u32));
																				v535 = bic_r(v529, v534);
																				v536 = any(&v535);
																				if v536 {
																					'b126: {
																						v546 = and_r(v525, ceq_r(v385, R([vdupq_n_u32(0); 2])));
																						v547 = v546;
																						v548 = bic_r(v535, v547);
																						v549 = any(&v548);
																						if v549 {
																							'b127: {
																								v556 = ceq_r(v526, and_r(v385, splat(1)));
																								v557 = v556;
																								v558 = and_r(v548, v557);
																								v559 = any(&v558);
																								if v559 {
																									v566 = fla((fp as u64).wrapping_add(22016), 48);
																									cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(17664), &v558, 48);
																									v568 = ld_u64(((fp as u64).wrapping_add(22016)) as *const u8, iota(0), 48);
																									v569 = i8f91b9a45f00b2c2(cx, fp.wrapping_add(24064), v558, v568, splat64(65536u64 as u64));
																									v570 = fla((fp as u64).wrapping_add(22024), 48);
																									v571 = ld_u64(((fp as u64).wrapping_add(22024)) as *const u8, iota(0), 48);
																									v572 = add64(v569, v571);
																									v574 = lt64(v572, v569);
																									v575 = bic_r(v558, v574);
																									v576 = bsl_w(v575, v572, splat64(18446744073709551615u64 as u64));
																									cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(15104), &v558, 48);
																									v578 = ld_u64(((fp as u64).wrapping_add(22016)) as *const u8, iota(0), 48);
																									v579 = i8f91b9a45f00b2c2(cx, fp.wrapping_add(24064), v558, v578, splat64(65536u64 as u64));
																									v580 = ld_u64(((fp as u64).wrapping_add(22024)) as *const u8, iota(0), 48);
																									v581 = add64(v579, v580);
																									v583 = lt64(v581, v579);
																									v584 = bic_r(v558, v583);
																									v587 = bsl_r(v558, lt64(v576, bsl_w(v584, v581, splat64(18446744073709551615u64 as u64))), v556);
																									v590 = v587;
																									break 'b127;
																								} else {
																									v590 = v556;
																									break 'b127;
																								}
																							}
																							v591 = bsl_r(v548, v590, v546);
																							v562 = v591;
																							break 'b126;
																						} else {
																							v562 = v546;
																							break 'b126;
																						}
																					}
																					v564 = bsl_r(v535, and_r(v562, splat(1)), splat((0i64 as i32) as u32));
																					v552 = v564;
																					break 'b121;
																				} else {
																					v552 = splat((0i64 as i32) as u32);
																					break 'b121;
																				}
																			}
																			v553 = bsl_r(v529, v552, splat((1i64 as i32) as u32));
																			v539 = v553;
																			break 'b118;
																		} else {
																			v539 = splat((1i64 as i32) as u32);
																			break 'b118;
																		}
																	}
																	v541 = cne_r(v539, R([vdupq_n_u32(0); 2]));
																	v542 = and_r(v519, v541);
																	v543 = any(&v542);
																	if v543 {
																		v593 = bsl_r(v542, v429, v384);
																		stj_u64(v542, v506, |j| (((fp as u64).wrapping_add(15104)).wrapping_add(j as u64 * 48)) as *mut u8);
																		stj_u64(v542, v507, |j| (((fp as u64).wrapping_add(15112)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v596 = bsl_w(v542, v507, v386);
																		stj_u64(v542, v508, |j| (((fp as u64).wrapping_add(15120)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v598 = bsl_w(v542, v508, v387);
																		stj_u64(v542, v509, |j| (((fp as u64).wrapping_add(15128)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v600 = bsl_w(v542, v509, v388);
																		stj_u64(v542, v510, |j| (((fp as u64).wrapping_add(15136)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v602 = bsl_w(v542, v510, v389);
																		stj_u32(v542, v511, |j| (((fp as u64).wrapping_add(15144)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v604 = bsl_r(v542, v511, v390);
																		stj_u32(v542, v512, |j| (((fp as u64).wrapping_add(15148)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v606 = bsl_r(v542, v525, v385);
																		(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v517, v506, v507, v508, v509, v510, v511, v512, v516, v593, v606, v596, v598, v600, v602, v604);
																		break 'b101;
																	} else {
																		(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v517, v506, v507, v508, v509, v510, v511, v512, v516, v384, v385, v386, v387, v388, v389, v390);
																		break 'b101;
																	}
																} else {
																	(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v517, v506, v507, v508, v509, v510, v511, v512, v516, v384, v385, v386, v387, v388, v389, v390);
																	break 'b101;
																}
															} else {
																(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390);
																break 'b101;
															}
														} else {
															(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390);
															break 'b101;
														}
													}
													v474 = bic_r(v373, v458);
													v475 = any(&v474);
													if v475 {
														v609 = v374.wrapping_add(1u32);
														if v475 {
															if ((v609 < 64u32)) {
																(v373, v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390) = (v474, v609, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473);
																continue 'l72;
															} else {
																(v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
																break 'b73;
															}
														} else {
															(v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
															break 'b73;
														}
													} else {
														(v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
														break 'b73;
													}
												}
											} else {
												(v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v131, splat(4294967295u32 as u32), v136, splat(if false { u32::MAX } else { 0 }), v308, v320, v314, v311, v317, v94, v95, v96, v97, v98, v99, v100);
												break 'b73;
											}
										}
										v413 = bic_r(v278, v397);
										v414 = any(&v413);
										if v414 {
											v618 = ceq_r(v398, splat(4294967295u32 as u32));
											v619 = and_r(v413, v618);
											v620 = bsl_r(v619, splat(if false { u32::MAX } else { 0 }), v399);
											v621 = orr_r(v397, v619);
											v622 = bic_r(v413, v276);
											v623 = bic_r(v622, v621);
											v624 = any(&v623);
											if v624 {
												'b94: {
													v628 = ceq_r(v400, R([vdupq_n_u32(0); 2]));
													v629 = and_r(v623, v628);
													v631 = bsl_r(v629, add_r(v101, splat(1u32 as u32)), v101);
													v632 = i062108947cc6b028(cx, fp.wrapping_add(22016), v623, v304, v137, v138);
													v633 = bsl_w(v623, v632, v137);
													v634 = ge64(splat64(4294967295u64 as u64), v138);
													v637 = and_r(v634, ge64(splat64(4294967295u64 as u64), v401));
													v638 = and_r(v623, v637);
													v640 = shr64(mul64(v138, v401), (16u64 as u32) % 64);
													v641 = bic_r(v623, v276);
													v642 = bic_r(v641, v638);
													v643 = any(&v642);
													if v643 {
														v647 = ge64(v138, v401);
														v648 = bic_r(v642, v647);
														v649 = bsl_w(v648, v401, v138);
														v650 = bsl_w(v648, v138, v401);
														v652 = i8f91b9a45f00b2c2(cx, fp.wrapping_add(23552), v642, shr64(v649, (16u64 as u32) % 64), v650);
														v653 = bsl_w(v642, v652, v640);
														v656 = v653;
														break 'b94;
													} else {
														v656 = v640;
														break 'b94;
													}
												}
												'b102: {
													v657 = bsl_w(v623, v656, v138);
													if a7 {
														v662 = add64(a6, cat_w(add_r(add_r(v45, splat(88u32 as u32)), v398), R([vdupq_n_u32(0); 2])));
														sta_u8(v662, v623, and_r(v402, splat(0xff)));
														v665 = add_r(v45, splat(152u32 as u32));
														v669 = add64(a6, cat_w(add_r(v665, mul_r(splat(4u32 as u32), v398)), R([vdupq_n_u32(0); 2])));
														v671 = lt64(splat64(4294967295u64 as u64), v403);
														v672 = bic_r(v623, v671);
														sta_u32(v669, v623, bsl_r(v672, (lo::<2, 4>(v403)), splat(4294967295u32 as u32)));
														v679 = add64(a6, cat_w(add_r(add_r(v45, splat(24u32 as u32)), v102), R([vdupq_n_u32(0); 2])));
														sta_u8(v679, v623, and_r(v398, splat(0xff)));
														break 'b102;
													} else {
														break 'b102;
													}
												}
												v685 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v398, R([vdupq_n_u32(0); 2]))), splat(63)));
												v687 = bsl_w(v623, orr_r(v103, v685), v103);
												v689 = bsl_w(v623, orr_r(v135, v685), v135);
												v691 = bsl_r(v623, add_r(v102, splat(1u32 as u32)), v102);
												(v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301) = (v621, v689, v404, v405, v620, v633, v657, v401, v403, v402, v406, v407, v408, v409, v410, v411, v412, v631, v691, v687);
												break 'b41;
											} else {
												(v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301) = (v621, v135, v404, v405, v620, v137, v138, v401, v403, v402, v406, v407, v408, v409, v410, v411, v412, v101, v102, v103);
												break 'b41;
											}
										} else {
											(v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301) = (v397, v135, v404, v405, v399, v137, v138, v401, v403, v402, v406, v407, v408, v409, v410, v411, v412, v101, v102, v103);
											break 'b41;
										}
									}
								} else {
									(v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301) = (v131, v135, v133, v134, v136, v137, v138, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103);
									break 'b41;
								}
							} else {
								(v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301) = (v131, v135, v133, v134, v136, v137, v138, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103);
								break 'b41;
							}
						}
						v302 = bic_r(v111, v282);
						(v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v302, v283, v282, v284, v285, v139, v140, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301);
						continue 'l4;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		'b23: {
			v106 = bic_r(v7, v83);
			v107 = any(&v106);
			if v107 {
				'b29: {
					if a7 {
						'b35: {
							if v107 {
								(v704, v705) = (0u32, v102);
								'l34: loop {
									'b48: {
										v706 = (v704 as u64);
										v710 = eq64(and_r(shr64(v103, (v706 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
										v711 = and_r(v106, v710);
										v712 = any(&v711);
										if v712 {
											v725 = add64(a6, cat_w(add_r(add_r(v45, splat(24u32 as u32)), v705), R([vdupq_n_u32(0); 2])));
											sta_u8(v725, v711, splat(((v704 as u8)) as u32));
											v729 = bsl_r(v711, add_r(v705, splat(1u32 as u32)), v705);
											v732 = v729;
											break 'b48;
										} else {
											v732 = v705;
											break 'b48;
										}
									}
									if v107 {
										v734 = v704.wrapping_add(1u32);
										if v107 {
											if ((v734 < 64u32)) {
												(v704, v705) = (v734, v732);
												continue 'l34;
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
							} else {
								break 'b35;
							}
						}
						v716 = add64(a6, cat_w(add_r(v45, splat(1704u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u64_o(v716, v106, shr64(v90, (16u64 as u32) % 64));
						break 'b29;
					} else {
						break 'b29;
					}
				}
				{ let v: R<4> = v89; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v106, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v106, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				{ let v = v101; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v748 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v106, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v748 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				{ let v = v102; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v752 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v106, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v752 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v702 = bsl_r(v106, splat(if true { u32::MAX } else { 0 }), v88);
				v695 = v702;
				break 'b23;
			} else {
				v695 = v88;
				break 'b23;
			}
		}
		return v695;
	}
}

/// `enc_cost`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn icaee0a00f115a97c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: bool) -> u64 {
	let mut v3: R<2>;
	let mut v10: u32;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	let mut v40: u64;
	'b3: {
		v3 = k;
		v10 = (((a0 as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1 as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		if ((v10 == 0u32)) {
			v26 = 0u64;
			break 'b3;
		} else {
			v24 = 8u64.wrapping_mul(v12.wrapping_add(v14));
			v26 = v24;
			break 'b3;
		}
	}
	'b8: {
		v27 = v26.wrapping_add(128u64);
		if a2 {
			'b9: {
				if ((v15 == 0u32)) {
					v39 = 0u64;
					break 'b9;
				} else {
					v37 = 8u64.wrapping_mul(v17.wrapping_add(v19));
					v39 = v37;
					break 'b9;
				}
			}
			v40 = v39.wrapping_add(128u64);
			v32 = v40;
			break 'b8;
		} else {
			v32 = 0u64;
			break 'b8;
		}
	}
	return v27.wrapping_add(v32);
}

/// `consolidate_xpasses_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn icb00cdf62b0f111d(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = icf18bada4e3ae8e7(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `probe_of_words`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn icb1e7bfb774bfc36(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>, a5: u64) {
	let mut v0: R<2>;
	let mut v11: R<4>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v28: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v41: u64;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v30: R<4>;
	let mut v50: u32;
	v0 = k;
	v11 = fla((fp as u64).wrapping_add(6656), 384);
	v12 = (fp as u64).wrapping_add(6656);
	v13 = (fp as u64).wrapping_add(62464);
	i0fe57e9ecf0dca34(cx, fp.wrapping_add(44032), v0, a0, a1, v12.wrapping_sub(v13));
	v17 = ld_u64(((fp as u64).wrapping_add(6656).wrapping_add(280u64)) as *const u8, iota(0), 384);
	v18 = fla((fp as u64).wrapping_add(6960), 384);
	stj_u32(v0, a4, |j| (((fp as u64).wrapping_add(6960)).wrapping_add(j as u64 * 384)) as *mut u8);
	v20 = fla((fp as u64).wrapping_add(6832), 384);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(6832)).wrapping_add(j as u64 * 384)) as *mut u8);
	v22 = fla((fp as u64).wrapping_add(6956), 384);
	stj_u32(v0, a3, |j| (((fp as u64).wrapping_add(6956)).wrapping_add(j as u64 * 384)) as *mut u8);
	(v25, v26, v27) = (v0, 0u32, v17);
	'l1: loop {
		'b6: {
			v28 = any(&v25);
			if v28 {
				v35 = clt_r(splat(v26 as u32), a4);
				v36 = and_r(v25, v35);
				v37 = any(&v36);
				if v37 {
					v40 = fla((fp as u64).wrapping_add(6936), 384);
					v41 = (v26 as u64);
					v45 = orr_r(v27, splat64(v41.wrapping_shl(((4u32.wrapping_mul(v26) as u64)) as u32) as u64));
					stj_u64(v36, v45, |j| (((fp as u64).wrapping_add(6936)).wrapping_add(j as u64 * 384)) as *mut u8);
					v47 = bsl_w(v36, v45, v27);
					if v37 {
						v50 = v26.wrapping_add(1u32);
						(v25, v26, v27) = (v36, v50, v47);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v30 = fla((fp as u64).wrapping_add(31744), 384);
		cpyb((fp as u64).wrapping_add(31744).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(6656), &v0, 384);
		return ;
	}
}

/// `wv_flips`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn icb23d6c77ae1b35b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: i32) -> R<2> {
	let mut v1: R<2>;
	let mut v22: u64;
	let mut v24: u64;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v56: u32;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	'b5: {
		v1 = k;
		v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = add_r(a2, splat(12u32 as u32));
		v28 = ldg_u32_o((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v1, v25), 1);
		v33 = ceq_r(cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v28.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v34 = and_r(v1, v33);
		v35 = bic_r(v1, v34);
		v36 = any(&v35);
		if v36 {
			'b6: {
				v38 = (a5 > (0i64 as i32));
				if v38 {
					v45 = 3u32;
					break 'b6;
				} else {
					v45 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v46 = mul_r(splat(8u32 as u32), a3);
				v49 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v46, splat(v45 as u32))));
				v52 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v35, v49), 1);
				if v38 {
					v56 = 2u32;
					break 'b9;
				} else {
					v56 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v59 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v46, splat(v56 as u32))));
				v62 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v35, v59), 1);
				v63 = i7b3263fdc03f2e6e(cx, fp.wrapping_add(11776), v35, a0, a1, a2, a3, v52, a4, v62);
				v64 = ceq_r(v63, splat(4294967295u32 as u32));
				v65 = v64;
				v66 = and_r(v35, v65);
				v67 = any(&v66);
				if v67 {
					v69 = i7b3263fdc03f2e6e(cx, fp.wrapping_add(11776), v66, a0, a1, a2, a3, v52, a4, v52);
					v71 = bsl_r(v66, ceq_r(v69, a4), v64);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v64;
					break 'b12;
				}
			}
			v75 = bsl_r(v35, v74, splat(if true { u32::MAX } else { 0 }));
			v41 = v75;
			break 'b5;
		} else {
			v41 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v41;
}

/// `merge_enckeys_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn icb313c58460da5c0(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<4>;
	let mut v54: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<4>;
	let mut v103: u64;
	let mut v104: u64;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u64;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v134: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(73728);
	i9c8e94a77e689ade(cx, fp.wrapping_add(56832), v6, v49.wrapping_sub(v50));
	v53 = fla((fp as u64).wrapping_add(7936), 176);
	v54 = (l64(v53)[first(&v6) & 7] as u64);
	core::ptr::copy((v54 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = ia215259217eebe44(cx, fp.wrapping_add(56832), v6, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = i6506bd37c82c5674(cx, fp.wrapping_add(56832), v6, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v47) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v6, v97);
			v99 = bic_r(v6, v98);
			v100 = any(&v99);
			if v100 {
				v102 = fla((fp as u64).wrapping_add(19968), 216);
				v103 = (fp as u64).wrapping_add(19968);
				v104 = (fp as u64).wrapping_add(76800);
				i1823c025cb38e480(cx, fp.wrapping_add(56832), v99, v49, v64, v67, false, v103.wrapping_sub(v104));
				v108 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v109 = v64.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v99, v49, v110);
				v112 = (fp as u64).wrapping_add(33792);
				v113 = (fp as u64).wrapping_add(59904);
				id1eaa9e3d22215b1(cx, fp.wrapping_add(56832), v99, v111, v108, v112.wrapping_sub(v113));
				v116 = (((v109 as u64)) as *const u32).read_unaligned();
				v117 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v99, v49, v116);
				v119 = (((v64.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v120 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v99, v49, v119);
				v121 = fla((fp as u64).wrapping_add(33792), 64);
				v122 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v99, 64);
				v124 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v126 = lda_u32_o(add64(v124, splat64(4u64 as u64)), v99);
				v127 = (fp as u64).wrapping_add(38144);
				v128 = (fp as u64).wrapping_add(70656);
				i5034a73bdd5b3a4e(cx, fp.wrapping_add(56832), v99, splat64(v120 as u64), v102, v126, v127.wrapping_sub(v128));
				v131 = fla((fp as u64).wrapping_add(38144), 104);
				v132 = fla((fp as u64).wrapping_add(44800), 360);
				v133 = (fp as u64).wrapping_add(44800);
				v134 = (fp as u64).wrapping_add(89088);
				ic9d572c7ce1f165f(cx, fp.wrapping_add(56832), v99, v102, v121, splat64(v117 as u64), v131, v133.wrapping_sub(v134));
				i58cee4c67c4fe077(cx, fp.wrapping_add(56832), v99, v132, v90);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `k0_pass_clear_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn icb323fa26274d77b(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = ieff32122d14f320e(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `anti_rows_clear`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn icb6db061b81e5f35(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i6662623a6d97e26b(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn icb712607ec6cc54d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: u64) -> R<4> {
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	v8 = eor_r(a2, splat64(a3 as u64));
	v9 = lo::<2, 4>(v8);
	v11 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) };
	v14 = orr_r(v12, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v15 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) };
	v17 = orr_r(v15, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v27 = eor_r(v23, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v29 = eor_r(v25, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v31 = eor_r(v27, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v32);
}

/// `clif_t_ld`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn icb81523e1dbb6364(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<4>;
	let mut v18: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: u32;
	let mut v29: u64;
	let mut v35: u64;
	let mut v33: u64;
	let mut v36: R<4>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = cat_w(a1, R([vdupq_n_u32(0); 2]));
			v18 = i8130fc1bba1b19b6(cx, fp.wrapping_add(2048), v2, a0, add64(v15, cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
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
			v21 = i01f52b41d832f55b(cx, fp.wrapping_add(0), v2, v9, a1, a2, a3);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `merge_sort_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn icb939c762850b1a2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: u64;
	let mut v34: u32;
	let mut v36: bool;
	v3 = k;
	v12 = (fp as u64).wrapping_add(7424);
	v13 = (fp as u64).wrapping_add(46592);
	i3e5a1de908f58da4(cx, fp.wrapping_add(26624), v3, a0, a1, a2, false, v12.wrapping_sub(v13));
	v17 = (((v12.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v19 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v20 = a1.wrapping_add(4u64);
	v21 = (((v20 as u64)) as *const u32).read_unaligned();
	v22 = if4d177b29973b08b(cx, fp.wrapping_add(26624), v3, a0, v21);
	v23 = (fp as u64).wrapping_add(21248);
	v24 = (fp as u64).wrapping_add(29696);
	i8b1c1eabb9d53f55(cx, fp.wrapping_add(26624), v3, v22, v19, v23.wrapping_sub(v24));
	v27 = (((v20 as u64)) as *const u32).read_unaligned();
	v28 = if4d177b29973b08b(cx, fp.wrapping_add(26624), v3, a0, v27);
	v29 = i4b5ab4a6667dd87f(cx, fp.wrapping_add(26624), v3, v12, v23, a5);
	v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v32 = if4d177b29973b08b(cx, fp.wrapping_add(26624), v3, a0, v31);
	v34 = (((a2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v36 = i6a7097468d8d41d7(cx, fp.wrapping_add(26624), v3, v17, v32, v34, v28.wrapping_add(432u64));
	return v29;
}

