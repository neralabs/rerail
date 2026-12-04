//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_pass_stmts_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b64082a9ba37ccc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v35: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v44: u32;
	'b4: {
		v4 = k;
		v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, v12);
		v14 = (((a2 as u64)) as *const u64).read_unaligned();
		v16 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v4, a0, ((v14 as u32)));
		v18 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, v18);
		v21 = (((v16.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v22 = (v21 as u32);
		if ((0u32 < v22)) {
			(v25, v26) = (0u32, 0u32);
			'l3: loop {
				v31 = (((v13.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v25)) as u64))) as u64)) as *const u32).read_unaligned();
				v32 = v26.wrapping_add(v31);
				v33 = any(&v4);
				if v33 {
					v44 = v25.wrapping_add(1u32);
					if v33 {
						if ((v44 < v22)) {
							(v25, v26) = (v44, v32);
							continue 'l3;
						} else {
							v35 = v32;
							break 'b4;
						}
					} else {
						v35 = v32;
						break 'b4;
					}
				} else {
					v35 = v32;
					break 'b4;
				}
			}
		} else {
			v35 = 0u32;
			break 'b4;
		}
	}
	(((v13.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v22)) as u64))) as u64)) as *mut u32).write_unaligned(v35);
	return v22;
}

/// `consolidate_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b6dacfe59a5ffb3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i89008fd38e49e9d2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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

/// `delta_work`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bab11eab762fdb7(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v24: R<1>;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v98: u64;
	let mut v114: u64;
	let mut v102: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v124: u64;
	let mut v121: u32;
	let mut v125: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v140: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v156: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v172: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v188: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v204: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v220: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v236: u32;
	let mut v238: u64;
	let mut v240: u32;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v252: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v268: u32;
	let mut v270: u64;
	let mut v272: u32;
	let mut v276: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v284: u32;
	let mut v286: u64;
	let mut v288: u32;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v316: u32;
	let mut v318: u64;
	let mut v320: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v332: u32;
	let mut v334: u64;
	let mut v336: u32;
	let mut v340: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v348: u32;
	let mut v350: u64;
	let mut v352: u32;
	let mut v356: u64;
	let mut v357: u32;
	let mut v358: u64;
	let mut v364: u32;
	let mut v366: u64;
	let mut v368: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v380: u32;
	let mut v382: u64;
	let mut v384: u32;
	let mut v388: u64;
	let mut v389: u32;
	let mut v390: u64;
	let mut v396: u32;
	let mut v398: u64;
	let mut v400: u32;
	let mut v404: u64;
	let mut v405: u32;
	let mut v406: u64;
	let mut v412: u32;
	let mut v414: u64;
	let mut v416: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v428: u32;
	let mut v430: u64;
	'b3: {
		v24 = k;
		v50 = (((a0 as u64)) as *const u64).read_unaligned();
		v52 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v58 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v60 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v62 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v64 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v66 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v68 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v70 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v72 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v74 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v76 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v78 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v80 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v82 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v84 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v86 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v88 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v90 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v92 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v93 = (((v50 as u64)) as *const u64).read_unaligned();
		v94 = v50.wrapping_add(8u64);
		v98 = v94.wrapping_add((((v93.wrapping_sub(1u64) as u64)).wrapping_mul(32u64)));
		if ((v93 == 0u64)) {
			v114 = 0u64;
			break 'b3;
		} else {
			v102 = (((v98 as u64)) as *const u32).read_unaligned();
			if ((v102 != 4294967295u32)) {
				v114 = 0u64;
				break 'b3;
			} else {
				'b8: {
					v106 = v52.wrapping_add(0u64);
					v107 = (((v106 as u64)) as *const u32).read_unaligned();
					v108 = v98.wrapping_add(16u64);
					v109 = (((v108 as u64)) as *const u64).read_unaligned();
					if ((v107 == ((v109.wrapping_shr(32u64 as u32) as u32)))) {
						v117 = (((v52.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v119 = v54.wrapping_sub(((v117 as u64)));
						v124 = v119;
						break 'b8;
					} else {
						v121 = (((v106 as u64)) as *const u32).read_unaligned();
						if ((v121 == 0u32)) {
							v124 = 0u64;
							break 'b8;
						} else {
							v132 = v52.wrapping_add(8u64);
							v133 = (((v132 as u64)) as *const u32).read_unaligned();
							v134 = (((v108 as u64)) as *const u64).read_unaligned();
							if ((v133 == ((v134.wrapping_shr(32u64 as u32) as u32)))) {
								v140 = (((v52.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v142 = v56.wrapping_sub(((v140 as u64)));
								v124 = v142;
								break 'b8;
							} else {
								v144 = (((v132 as u64)) as *const u32).read_unaligned();
								if ((v144 == 0u32)) {
									v124 = 0u64;
									break 'b8;
								} else {
									v148 = v52.wrapping_add(16u64);
									v149 = (((v148 as u64)) as *const u32).read_unaligned();
									v150 = (((v108 as u64)) as *const u64).read_unaligned();
									if ((v149 == ((v150.wrapping_shr(32u64 as u32) as u32)))) {
										v156 = (((v52.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v158 = v58.wrapping_sub(((v156 as u64)));
										v124 = v158;
										break 'b8;
									} else {
										v160 = (((v148 as u64)) as *const u32).read_unaligned();
										if ((v160 == 0u32)) {
											v124 = 0u64;
											break 'b8;
										} else {
											v164 = v52.wrapping_add(24u64);
											v165 = (((v164 as u64)) as *const u32).read_unaligned();
											v166 = (((v108 as u64)) as *const u64).read_unaligned();
											if ((v165 == ((v166.wrapping_shr(32u64 as u32) as u32)))) {
												v172 = (((v52.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v174 = v60.wrapping_sub(((v172 as u64)));
												v124 = v174;
												break 'b8;
											} else {
												v176 = (((v164 as u64)) as *const u32).read_unaligned();
												if ((v176 == 0u32)) {
													v124 = 0u64;
													break 'b8;
												} else {
													v180 = v52.wrapping_add(32u64);
													v181 = (((v180 as u64)) as *const u32).read_unaligned();
													v182 = (((v108 as u64)) as *const u64).read_unaligned();
													if ((v181 == ((v182.wrapping_shr(32u64 as u32) as u32)))) {
														v188 = (((v52.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v190 = v62.wrapping_sub(((v188 as u64)));
														v124 = v190;
														break 'b8;
													} else {
														v192 = (((v180 as u64)) as *const u32).read_unaligned();
														if ((v192 == 0u32)) {
															v124 = 0u64;
															break 'b8;
														} else {
															v196 = v52.wrapping_add(40u64);
															v197 = (((v196 as u64)) as *const u32).read_unaligned();
															v198 = (((v108 as u64)) as *const u64).read_unaligned();
															if ((v197 == ((v198.wrapping_shr(32u64 as u32) as u32)))) {
																v204 = (((v52.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v206 = v64.wrapping_sub(((v204 as u64)));
																v124 = v206;
																break 'b8;
															} else {
																v208 = (((v196 as u64)) as *const u32).read_unaligned();
																if ((v208 == 0u32)) {
																	v124 = 0u64;
																	break 'b8;
																} else {
																	v212 = v52.wrapping_add(48u64);
																	v213 = (((v212 as u64)) as *const u32).read_unaligned();
																	v214 = (((v108 as u64)) as *const u64).read_unaligned();
																	if ((v213 == ((v214.wrapping_shr(32u64 as u32) as u32)))) {
																		v220 = (((v52.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v222 = v66.wrapping_sub(((v220 as u64)));
																		v124 = v222;
																		break 'b8;
																	} else {
																		v224 = (((v212 as u64)) as *const u32).read_unaligned();
																		if ((v224 == 0u32)) {
																			v124 = 0u64;
																			break 'b8;
																		} else {
																			v228 = v52.wrapping_add(56u64);
																			v229 = (((v228 as u64)) as *const u32).read_unaligned();
																			v230 = (((v108 as u64)) as *const u64).read_unaligned();
																			if ((v229 == ((v230.wrapping_shr(32u64 as u32) as u32)))) {
																				v236 = (((v52.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v238 = v68.wrapping_sub(((v236 as u64)));
																				v124 = v238;
																				break 'b8;
																			} else {
																				v240 = (((v228 as u64)) as *const u32).read_unaligned();
																				if ((v240 == 0u32)) {
																					v124 = 0u64;
																					break 'b8;
																				} else {
																					v244 = v52.wrapping_add(64u64);
																					v245 = (((v244 as u64)) as *const u32).read_unaligned();
																					v246 = (((v108 as u64)) as *const u64).read_unaligned();
																					if ((v245 == ((v246.wrapping_shr(32u64 as u32) as u32)))) {
																						v252 = (((v52.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																						v254 = v70.wrapping_sub(((v252 as u64)));
																						v124 = v254;
																						break 'b8;
																					} else {
																						v256 = (((v244 as u64)) as *const u32).read_unaligned();
																						if ((v256 == 0u32)) {
																							v124 = 0u64;
																							break 'b8;
																						} else {
																							v260 = v52.wrapping_add(72u64);
																							v261 = (((v260 as u64)) as *const u32).read_unaligned();
																							v262 = (((v108 as u64)) as *const u64).read_unaligned();
																							if ((v261 == ((v262.wrapping_shr(32u64 as u32) as u32)))) {
																								v268 = (((v52.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																								v270 = v72.wrapping_sub(((v268 as u64)));
																								v124 = v270;
																								break 'b8;
																							} else {
																								v272 = (((v260 as u64)) as *const u32).read_unaligned();
																								if ((v272 == 0u32)) {
																									v124 = 0u64;
																									break 'b8;
																								} else {
																									v276 = v52.wrapping_add(80u64);
																									v277 = (((v276 as u64)) as *const u32).read_unaligned();
																									v278 = (((v108 as u64)) as *const u64).read_unaligned();
																									if ((v277 == ((v278.wrapping_shr(32u64 as u32) as u32)))) {
																										v284 = (((v52.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																										v286 = v74.wrapping_sub(((v284 as u64)));
																										v124 = v286;
																										break 'b8;
																									} else {
																										v288 = (((v276 as u64)) as *const u32).read_unaligned();
																										if ((v288 == 0u32)) {
																											v124 = 0u64;
																											break 'b8;
																										} else {
																											v292 = v52.wrapping_add(88u64);
																											v293 = (((v292 as u64)) as *const u32).read_unaligned();
																											v294 = (((v108 as u64)) as *const u64).read_unaligned();
																											if ((v293 == ((v294.wrapping_shr(32u64 as u32) as u32)))) {
																												v300 = (((v52.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																												v302 = v76.wrapping_sub(((v300 as u64)));
																												v124 = v302;
																												break 'b8;
																											} else {
																												v304 = (((v292 as u64)) as *const u32).read_unaligned();
																												if ((v304 == 0u32)) {
																													v124 = 0u64;
																													break 'b8;
																												} else {
																													v308 = v52.wrapping_add(96u64);
																													v309 = (((v308 as u64)) as *const u32).read_unaligned();
																													v310 = (((v108 as u64)) as *const u64).read_unaligned();
																													if ((v309 == ((v310.wrapping_shr(32u64 as u32) as u32)))) {
																														v316 = (((v52.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																														v318 = v78.wrapping_sub(((v316 as u64)));
																														v124 = v318;
																														break 'b8;
																													} else {
																														v320 = (((v308 as u64)) as *const u32).read_unaligned();
																														if ((v320 == 0u32)) {
																															v124 = 0u64;
																															break 'b8;
																														} else {
																															v324 = v52.wrapping_add(104u64);
																															v325 = (((v324 as u64)) as *const u32).read_unaligned();
																															v326 = (((v108 as u64)) as *const u64).read_unaligned();
																															if ((v325 == ((v326.wrapping_shr(32u64 as u32) as u32)))) {
																																v332 = (((v52.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																																v334 = v80.wrapping_sub(((v332 as u64)));
																																v124 = v334;
																																break 'b8;
																															} else {
																																v336 = (((v324 as u64)) as *const u32).read_unaligned();
																																if ((v336 == 0u32)) {
																																	v124 = 0u64;
																																	break 'b8;
																																} else {
																																	v340 = v52.wrapping_add(112u64);
																																	v341 = (((v340 as u64)) as *const u32).read_unaligned();
																																	v342 = (((v108 as u64)) as *const u64).read_unaligned();
																																	if ((v341 == ((v342.wrapping_shr(32u64 as u32) as u32)))) {
																																		v348 = (((v52.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																																		v350 = v82.wrapping_sub(((v348 as u64)));
																																		v124 = v350;
																																		break 'b8;
																																	} else {
																																		v352 = (((v340 as u64)) as *const u32).read_unaligned();
																																		if ((v352 == 0u32)) {
																																			v124 = 0u64;
																																			break 'b8;
																																		} else {
																																			v356 = v52.wrapping_add(120u64);
																																			v357 = (((v356 as u64)) as *const u32).read_unaligned();
																																			v358 = (((v108 as u64)) as *const u64).read_unaligned();
																																			if ((v357 == ((v358.wrapping_shr(32u64 as u32) as u32)))) {
																																				v364 = (((v52.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																				v366 = v84.wrapping_sub(((v364 as u64)));
																																				v124 = v366;
																																				break 'b8;
																																			} else {
																																				v368 = (((v356 as u64)) as *const u32).read_unaligned();
																																				if ((v368 == 0u32)) {
																																					v124 = 0u64;
																																					break 'b8;
																																				} else {
																																					v372 = v52.wrapping_add(128u64);
																																					v373 = (((v372 as u64)) as *const u32).read_unaligned();
																																					v374 = (((v108 as u64)) as *const u64).read_unaligned();
																																					if ((v373 == ((v374.wrapping_shr(32u64 as u32) as u32)))) {
																																						v380 = (((v52.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																						v382 = v86.wrapping_sub(((v380 as u64)));
																																						v124 = v382;
																																						break 'b8;
																																					} else {
																																						v384 = (((v372 as u64)) as *const u32).read_unaligned();
																																						if ((v384 == 0u32)) {
																																							v124 = 0u64;
																																							break 'b8;
																																						} else {
																																							v388 = v52.wrapping_add(136u64);
																																							v389 = (((v388 as u64)) as *const u32).read_unaligned();
																																							v390 = (((v108 as u64)) as *const u64).read_unaligned();
																																							if ((v389 == ((v390.wrapping_shr(32u64 as u32) as u32)))) {
																																								v396 = (((v52.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																								v398 = v88.wrapping_sub(((v396 as u64)));
																																								v124 = v398;
																																								break 'b8;
																																							} else {
																																								v400 = (((v388 as u64)) as *const u32).read_unaligned();
																																								if ((v400 == 0u32)) {
																																									v124 = 0u64;
																																									break 'b8;
																																								} else {
																																									v404 = v52.wrapping_add(144u64);
																																									v405 = (((v404 as u64)) as *const u32).read_unaligned();
																																									v406 = (((v108 as u64)) as *const u64).read_unaligned();
																																									if ((v405 == ((v406.wrapping_shr(32u64 as u32) as u32)))) {
																																										v412 = (((v52.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																										v414 = v90.wrapping_sub(((v412 as u64)));
																																										v124 = v414;
																																										break 'b8;
																																									} else {
																																										v416 = (((v404 as u64)) as *const u32).read_unaligned();
																																										if ((v416 == 0u32)) {
																																											v124 = 0u64;
																																											break 'b8;
																																										} else {
																																											v421 = (((v52.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																											v422 = (((v108 as u64)) as *const u64).read_unaligned();
																																											if ((v421 == ((v422.wrapping_shr(32u64 as u32) as u32)))) {
																																												v428 = (((v52.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																												v430 = v92.wrapping_sub(((v428 as u64)));
																																												v124 = v430;
																																												break 'b8;
																																											} else {
																																												v124 = 0u64;
																																												break 'b8;
																																											}
																																										}
																																									}
																																								}
																																							}
																																						}
																																					}
																																				}
																																			}
																																		}
																																	}
																																}
																															}
																														}
																													}
																												}
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
				v125 = (((v108 as u64)) as *const u64).read_unaligned();
				v129 = v124.wrapping_add(((((v125 as u32)) as u64))).wrapping_add(320u64);
				v114 = v129;
				break 'b3;
			}
		}
	}
	return v114;
}

/// `k0_pass_docs_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bb07f6b19c73db8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = ibcb073ce1a2dcddd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i370665c1a32843ac(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_own_set_chain`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7beb776b6c69f7b6(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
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
		v21 = (l64(a0)[first(&v3)] as u64);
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
				v56 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v3, v42, v40, v55);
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
					v93 = iff679e1f709ab253(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v83, v87, v92);
					v95 = ceq_r(v93, splat(4294967295u32 as u32));
					v96 = bic_r(v83, v95);
					v97 = any(&v96);
					if v97 {
						v100 = lda_u64(v86, v96);
						v102 = id453c3419d3622a6(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v96, v100, add64(a0, splat64(208u64 as u64)), v93);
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
			v66 = i2b76643f49129d2e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v21);
			v68 = splat(if v66 { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v68;
}

/// `wave_source_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c0a46f66ae83b00(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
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
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v191: u32;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v212: R<1>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v241: R<2>;
	let mut v242: u64;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v254: R<2>;
	let mut v255: u64;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v266: R<1>;
	let mut v267: R<2>;
	let mut v268: R<1>;
	let mut v269: R<2>;
	let mut v271: R<1>;
	let mut v272: R<2>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v296: R<2>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v316: u32;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v339: R<1>;
	let mut v341: R<2>;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v352: bool;
	let mut v371: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v360: R<1>;
	let mut v362: R<2>;
	let mut v367: R<1>;
	v13 = k;
	v43 = 0u32;
	v58 = (l64(a3)[first(&v13)] as u64);
	v60 = eq64(a3, splat64(v58 as u64));
	v61 = bic_r(v13, v60);
	v62 = any(&v61);
	if v62 {
		v64 = (cx.fp as u64 + 7936);
		v65 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v67 = (cx.fp as u64 + 41984);
		{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v65 as u64) as *mut u8, 176); }
		{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v64 as u64) as *mut u8, 176); }
		v70 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
		v72 = ceq_r(v70, splat(4294967295u32 as u32));
		v73 = and_r(v13, v72);
		v74 = bic_r(v13, v73);
		v75 = any(&v74);
		if v75 {
			'b7: {
				v79 = (words1(v70)[first(&v74)] as u32);
				v80 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v74, a5, a3, v79);
				v82 = lda_u32(add64(a3, splat64(12u64 as u64)), v74);
				v87 = bsl_w(v74, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v70, v82), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v89 = lda_u32(add64(a3, splat64(16u64 as u64)), v74);
				v93 = bsl_w(v74, add64(splat64(a2 as u64), cat_w(mul_r(v70, v89), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v99 = mul64(cat_w(mul_r(v70, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v101 = bsl_w(v74, add64(splat64(a4 as u64), v99), splat64(a4 as u64));
				v103 = bsl_w(v74, add64(splat64(a5 as u64), v99), splat64(a5 as u64));
				v106 = add_r(mul_r(sub_r(splat(a27 as u32), v80), splat(8u32 as u32)), a28);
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
				v139 = lda_u32(add64(v87, splat64(0u64 as u64)), v135);
				v140 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v135, v64, v139);
				v142 = lda_u32(add64(v87, splat64(4u64 as u64)), v135);
				v143 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v135, v64, v142);
				v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v135);
				v147 = lda_u32(add64(v140, splat64(496u64 as u64)), v135);
				v148 = add_r(splat(4u32 as u32), v147);
				v149 = lda_u32(v93, v135);
				(v152, v153, v154, v155, v156, v157, v158) = (v135, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v159 = any(&v152);
						if v159 {
							v166 = clt_r(v153, v145);
							v167 = and_r(v152, v166);
							v168 = any(&v167);
							if v168 {
								'b20: {
									v172 = lda_u32(add64(v143, splat64(324u64 as u64)), v167);
									v173 = bsl_r(v167, v172, v154);
									v178 = bsl_r(v167, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v173, v153), splat(3u32 as u32)))), v155);
									v181 = lda_u32(add64(v143, cat_w(v178, R([vdupq_n_u32(0); 1]))), v167);
									v184 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v181.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
									v185 = and_r(v167, v184);
									v186 = bic_r(v167, v185);
									v187 = bic_r(v186, v134);
									v188 = any(&v187);
									if v188 {
										v191 = (words1(v149)[first(&v187)] as u32);
										v192 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v187, v140, v143, v153, v191);
										v193 = v192;
										v194 = and_r(v187, v193);
										v195 = bic_r(v187, v193);
										v196 = and_r(v181, splat(268435455u32 as u32));
										v198 = bsl_r(v194, add_r(v156, v196), v156);
										v200 = bsl_r(v195, add_r(v157, v196), v157);
										v202 = bsl_r(v195, add_r(v158, splat(1u32 as u32)), v158);
										(v205, v206, v207) = (v198, v200, v202);
										break 'b20;
									} else {
										(v205, v206, v207) = (v156, v157, v158);
										break 'b20;
									}
								}
								v208 = bic_r(v167, v134);
								v209 = any(&v208);
								if v209 {
									v212 = bsl_r(v208, add_r(v153, splat(1u32 as u32)), v153);
									(v152, v153, v154, v155, v156, v157, v158) = (v208, v212, v173, v178, v205, v206, v207);
									continue 'l10;
								} else {
									(v161, v162, v163) = (v206, v205, v207);
									break 'b15;
								}
							} else {
								(v161, v162, v163) = (v157, v156, v158);
								break 'b15;
							}
						} else {
							(v161, v162, v163) = (v157, v156, v158);
							break 'b15;
						}
					}
					if v136 {
						'b25: {
							v216 = lda_u32(add64(v93, splat64(4u64 as u64)), v135);
							v218 = cne_r(v216, splat(0u32 as u32));
							v219 = bic_r(v135, v218);
							v220 = any(&v219);
							if v220 {
								v224 = lda_u32(add64(v87, splat64(16u64 as u64)), v219);
								v225 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v219, v64, v224);
								v227 = lda_u32(add64(v225, splat64(320u64 as u64)), v219);
								v228 = bsl_r(v219, v227, splat(0u32 as u32));
								v231 = v228;
								break 'b25;
							} else {
								v231 = splat(0u32 as u32);
								break 'b25;
							}
						}
						v232 = add64(v87, splat64(28u64 as u64));
						v233 = lda_u32(v232, v135);
						v234 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v135, v64, v233);
						v236 = lda_u32(add64(v234, splat64(320u64 as u64)), v135);
						v237 = mul_r(splat(4u32 as u32), v148);
						v241 = cat_w(add_r(splat(384u32 as u32), mul_r(v237, add_r(v231, v161))), R([vdupq_n_u32(0); 1]));
						v242 = (l64(v103)[first(&v135)] as u64);
						v243 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v135, v242, 4u32, v241);
						v245 = ceq_r(v243, R([vdupq_n_u32(0); 1]));
						v246 = and_r(v135, v245);
						v247 = orr_r(v134, v246);
						v248 = bic_r(v135, v247);
						v249 = any(&v248);
						if v249 {
							v254 = cat_w(add_r(splat(384u32 as u32), mul_r(v237, add_r(v236, v162))), R([vdupq_n_u32(0); 1]));
							v255 = (l64(v103)[first(&v248)] as u64);
							v256 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v248, v255, 7u32, v254);
							v258 = ceq_r(v256, R([vdupq_n_u32(0); 1]));
							v259 = and_r(v248, v258);
							v260 = orr_r(v247, v259);
							v261 = bic_r(v248, v260);
							v262 = any(&v261);
							if v262 {
								v266 = lda_u32(add64(v87, splat64(16u64 as u64)), v261);
								v267 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v261, v64, v266);
								v268 = lda_u32(v232, v261);
								v269 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v261, v64, v268);
								v271 = lda_u32(add64(v87, splat64(24u64 as u64)), v261);
								v272 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v261, v64, v271);
								(v275, v276, v277, v278, v279, v280, v281, v282, v283, v284) = (v261, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), v236, splat(v43 as u32), splat(v43 as u32), v231);
								'l30: loop {
									'b35: {
										v285 = any(&v275);
										if v285 {
											v291 = clt_r(v276, v145);
											v292 = and_r(v275, v291);
											v293 = any(&v292);
											if v293 {
												'b42: {
													v296 = add64(v143, splat64(324u64 as u64));
													v297 = lda_u32(v296, v292);
													v298 = bsl_r(v292, v297, v277);
													v303 = bsl_r(v292, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v298, v276), splat(3u32 as u32)))), v278);
													v306 = lda_u32(add64(v143, cat_w(v303, R([vdupq_n_u32(0); 1]))), v292);
													v309 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v306.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
													v310 = and_r(v292, v309);
													v311 = bic_r(v292, v310);
													v312 = bic_r(v311, v260);
													v313 = any(&v312);
													if v313 {
														'b43: {
															v316 = (words1(v149)[first(&v312)] as u32);
															v317 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v312, v140, v143, v276, v316);
															v318 = v317;
															v319 = and_r(v312, v318);
															v320 = bic_r(v312, v318);
															v321 = any(&v319);
															if v321 {
																v333 = lda_u32(v296, v319);
																v334 = bsl_r(v319, v333, v279);
																v339 = bsl_r(v319, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v334, v276), splat(3u32 as u32)))), v280);
																v341 = add64(v143, cat_w(v339, R([vdupq_n_u32(0); 1])));
																sta_u32(v341, v319, orr_r(splat(268435456u32 as u32), v281));
																v346 = bsl_r(v319, add_r(v281, and_r(v306, splat(268435455u32 as u32))), v281);
																(v349, v350, v351) = (v334, v339, v346);
																break 'b43;
															} else {
																(v349, v350, v351) = (v279, v280, v281);
																break 'b43;
															}
														}
														v352 = any(&v320);
														if v352 {
															v354 = lda_u32(v296, v320);
															v355 = bsl_r(v320, v354, v282);
															v360 = bsl_r(v320, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v355, v276), splat(3u32 as u32)))), v283);
															v362 = add64(v143, cat_w(v360, R([vdupq_n_u32(0); 1])));
															sta_u32(v362, v320, orr_r(splat(268435456u32 as u32), v284));
															v367 = bsl_r(v320, add_r(v284, and_r(v306, splat(268435455u32 as u32))), v284);
															(v324, v325, v326, v327, v328, v329) = (v349, v350, v351, v355, v360, v367);
															break 'b42;
														} else {
															(v324, v325, v326, v327, v328, v329) = (v349, v350, v351, v282, v283, v284);
															break 'b42;
														}
													} else {
														(v324, v325, v326, v327, v328, v329) = (v279, v280, v281, v282, v283, v284);
														break 'b42;
													}
												}
												v330 = bic_r(v292, v260);
												v331 = any(&v330);
												if v331 {
													v371 = bsl_r(v330, add_r(v276, splat(1u32 as u32)), v276);
													(v275, v276, v277, v278, v279, v280, v281, v282, v283, v284) = (v330, v371, v298, v303, v324, v325, v326, v327, v328, v329);
													continue 'l30;
												} else {
													(v287, v288) = (v329, v326);
													break 'b35;
												}
											} else {
												(v287, v288) = (v284, v281);
												break 'b35;
											}
										} else {
											(v287, v288) = (v284, v281);
											break 'b35;
										}
									}
									if v262 {
										sta_u32(add64(v267, splat64(320u64 as u64)), v261, v287);
										sta_u32(add64(v267, splat64(324u64 as u64)), v261, v148);
										sta_u32(add64(v269, splat64(320u64 as u64)), v261, v288);
										sta_u32(add64(v269, splat64(324u64 as u64)), v261, v148);
										v382 = add64(v272, splat64(336u64 as u64));
										v383 = cat_w(v163, R([vdupq_n_u32(0); 1]));
										v384 = lda_u64(v382, v261);
										sta_u64(v382, v261, add64(v384, v383));
										v387 = add64(v272, splat64(328u64 as u64));
										v388 = cat_w(v161, R([vdupq_n_u32(0); 1]));
										v389 = lda_u64(v387, v261);
										sta_u64(v387, v261, add64(v389, v388));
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
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		ibf16893f2ff5baef(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v58, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c238fa1fab11436(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v94: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: u32;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v225: R<1>;
	let mut v226: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v213: R<1>;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v242: R<2>;
	let mut v243: u64;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v255: R<2>;
	let mut v256: u64;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v267: R<1>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v270: R<2>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v297: R<2>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v317: u32;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v340: R<1>;
	let mut v342: R<2>;
	let mut v347: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v353: bool;
	let mut v372: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v361: R<1>;
	let mut v363: R<2>;
	let mut v368: R<1>;
	v13 = k;
	v43 = 0u32;
	v59 = (l64(a3)[first(&v13)] as u64);
	v61 = eq64(a3, splat64(v59 as u64));
	v62 = bic_r(v13, v61);
	v63 = any(&v62);
	if v63 {
		v65 = (cx.fp as u64 + 7936);
		v66 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v68 = (cx.fp as u64 + 41984);
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v66 as u64) as *mut u8, 176); }
		{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v65 as u64) as *mut u8, 176); }
		v71 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
		v73 = ceq_r(v71, splat(4294967295u32 as u32));
		v74 = and_r(v13, v73);
		v75 = bic_r(v13, v74);
		v76 = any(&v75);
		if v76 {
			'b7: {
				v80 = (words1(v71)[first(&v75)] as u32);
				v81 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v75, a5, a3, v80);
				v83 = lda_u32(add64(a3, splat64(12u64 as u64)), v75);
				v88 = bsl_w(v75, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v71, v83), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v90 = lda_u32(add64(a3, splat64(16u64 as u64)), v75);
				v94 = bsl_w(v75, add64(splat64(a2 as u64), cat_w(mul_r(v71, v90), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v100 = mul64(cat_w(mul_r(v71, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v102 = bsl_w(v75, add64(splat64(a4 as u64), v100), splat64(a4 as u64));
				v104 = bsl_w(v75, add64(splat64(a5 as u64), v100), splat64(a5 as u64));
				v107 = add_r(mul_r(sub_r(splat(a27 as u32), v81), splat(8u32 as u32)), a28);
				v108 = lda_u32(a3, v75);
				v113 = lda_u32(add64(v102, mul64(cat_w(add_r(splat(0u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v75);
				v114 = cge_r(v107, v113);
				v115 = v114;
				v116 = bic_r(v75, v115);
				v117 = any(&v116);
				if v117 {
					v121 = lda_u32(add64(v104, splat64(360u64 as u64)), v116);
					v122 = cne_r(v121, splat(0u32 as u32));
					v123 = v122;
					v124 = bic_r(v116, v123);
					v126 = lda_u32(add64(v104, splat64(364u64 as u64)), v124);
					v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v114);
					v132 = v129;
					break 'b7;
				} else {
					v132 = v114;
					break 'b7;
				}
			}
			v133 = v132;
			v134 = and_r(v75, v133);
			v135 = orr_r(v74, v134);
			v136 = bic_r(v75, v135);
			v137 = any(&v136);
			if v137 {
				v140 = lda_u32(add64(v88, splat64(0u64 as u64)), v136);
				v141 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v136, v65, v140);
				v143 = lda_u32(add64(v88, splat64(4u64 as u64)), v136);
				v144 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v136, v65, v143);
				v146 = lda_u32(add64(v144, splat64(320u64 as u64)), v136);
				v148 = lda_u32(add64(v141, splat64(496u64 as u64)), v136);
				v149 = add_r(splat(4u32 as u32), v148);
				v150 = lda_u32(v94, v136);
				(v153, v154, v155, v156, v157, v158, v159) = (v136, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v160 = any(&v153);
						if v160 {
							v167 = clt_r(v154, v146);
							v168 = and_r(v153, v167);
							v169 = any(&v168);
							if v169 {
								'b20: {
									v173 = lda_u32(add64(v144, splat64(324u64 as u64)), v168);
									v174 = bsl_r(v168, v173, v155);
									v179 = bsl_r(v168, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v174, v154), splat(3u32 as u32)))), v156);
									v182 = lda_u32(add64(v144, cat_w(v179, R([vdupq_n_u32(0); 1]))), v168);
									v185 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v182.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
									v186 = and_r(v168, v185);
									v187 = bic_r(v168, v186);
									v188 = bic_r(v187, v135);
									v189 = any(&v188);
									if v189 {
										v192 = (words1(v150)[first(&v188)] as u32);
										v193 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v188, v141, v144, v154, v192);
										v194 = v193;
										v195 = and_r(v188, v194);
										v196 = bic_r(v188, v194);
										v197 = and_r(v182, splat(268435455u32 as u32));
										v199 = bsl_r(v195, add_r(v157, v197), v157);
										v201 = bsl_r(v196, add_r(v158, v197), v158);
										v203 = bsl_r(v196, add_r(v159, splat(1u32 as u32)), v159);
										(v206, v207, v208) = (v199, v201, v203);
										break 'b20;
									} else {
										(v206, v207, v208) = (v157, v158, v159);
										break 'b20;
									}
								}
								v209 = bic_r(v168, v135);
								v210 = any(&v209);
								if v210 {
									v213 = bsl_r(v209, add_r(v154, splat(1u32 as u32)), v154);
									(v153, v154, v155, v156, v157, v158, v159) = (v209, v213, v174, v179, v206, v207, v208);
									continue 'l10;
								} else {
									(v162, v163, v164) = (v207, v206, v208);
									break 'b15;
								}
							} else {
								(v162, v163, v164) = (v158, v157, v159);
								break 'b15;
							}
						} else {
							(v162, v163, v164) = (v158, v157, v159);
							break 'b15;
						}
					}
					if v137 {
						'b25: {
							v217 = lda_u32(add64(v94, splat64(4u64 as u64)), v136);
							v219 = cne_r(v217, splat(0u32 as u32));
							v220 = bic_r(v136, v219);
							v221 = any(&v220);
							if v221 {
								v225 = lda_u32(add64(v88, splat64(16u64 as u64)), v220);
								v226 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v220, v65, v225);
								v228 = lda_u32(add64(v226, splat64(320u64 as u64)), v220);
								v229 = bsl_r(v220, v228, splat(0u32 as u32));
								v232 = v229;
								break 'b25;
							} else {
								v232 = splat(0u32 as u32);
								break 'b25;
							}
						}
						v233 = add64(v88, splat64(28u64 as u64));
						v234 = lda_u32(v233, v136);
						v235 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v136, v65, v234);
						v237 = lda_u32(add64(v235, splat64(320u64 as u64)), v136);
						v238 = mul_r(splat(4u32 as u32), v149);
						v242 = cat_w(add_r(splat(384u32 as u32), mul_r(v238, add_r(v232, v162))), R([vdupq_n_u32(0); 1]));
						v243 = (l64(v104)[first(&v136)] as u64);
						v244 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v136, v243, 4u32, v242);
						v246 = ceq_r(v244, R([vdupq_n_u32(0); 1]));
						v247 = and_r(v136, v246);
						v248 = orr_r(v135, v247);
						v249 = bic_r(v136, v248);
						v250 = any(&v249);
						if v250 {
							v255 = cat_w(add_r(splat(384u32 as u32), mul_r(v238, add_r(v237, v163))), R([vdupq_n_u32(0); 1]));
							v256 = (l64(v104)[first(&v249)] as u64);
							v257 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v249, v256, 7u32, v255);
							v259 = ceq_r(v257, R([vdupq_n_u32(0); 1]));
							v260 = and_r(v249, v259);
							v261 = orr_r(v248, v260);
							v262 = bic_r(v249, v261);
							v263 = any(&v262);
							if v263 {
								v267 = lda_u32(add64(v88, splat64(16u64 as u64)), v262);
								v268 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v262, v65, v267);
								v269 = lda_u32(v233, v262);
								v270 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v262, v65, v269);
								v272 = lda_u32(add64(v88, splat64(24u64 as u64)), v262);
								v273 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v262, v65, v272);
								(v276, v277, v278, v279, v280, v281, v282, v283, v284, v285) = (v262, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), v237, splat(v43 as u32), splat(v43 as u32), v232);
								'l30: loop {
									'b35: {
										v286 = any(&v276);
										if v286 {
											v292 = clt_r(v277, v146);
											v293 = and_r(v276, v292);
											v294 = any(&v293);
											if v294 {
												'b42: {
													v297 = add64(v144, splat64(324u64 as u64));
													v298 = lda_u32(v297, v293);
													v299 = bsl_r(v293, v298, v278);
													v304 = bsl_r(v293, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v299, v277), splat(3u32 as u32)))), v279);
													v307 = lda_u32(add64(v144, cat_w(v304, R([vdupq_n_u32(0); 1]))), v293);
													v310 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v307.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
													v311 = and_r(v293, v310);
													v312 = bic_r(v293, v311);
													v313 = bic_r(v312, v261);
													v314 = any(&v313);
													if v314 {
														'b43: {
															v317 = (words1(v150)[first(&v313)] as u32);
															v318 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v313, v141, v144, v277, v317);
															v319 = v318;
															v320 = and_r(v313, v319);
															v321 = bic_r(v313, v319);
															v322 = any(&v320);
															if v322 {
																v334 = lda_u32(v297, v320);
																v335 = bsl_r(v320, v334, v280);
																v340 = bsl_r(v320, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v335, v277), splat(3u32 as u32)))), v281);
																v342 = add64(v144, cat_w(v340, R([vdupq_n_u32(0); 1])));
																sta_u32(v342, v320, orr_r(splat(536870912u32 as u32), v282));
																v347 = bsl_r(v320, add_r(v282, and_r(v307, splat(268435455u32 as u32))), v282);
																(v350, v351, v352) = (v335, v340, v347);
																break 'b43;
															} else {
																(v350, v351, v352) = (v280, v281, v282);
																break 'b43;
															}
														}
														v353 = any(&v321);
														if v353 {
															v355 = lda_u32(v297, v321);
															v356 = bsl_r(v321, v355, v283);
															v361 = bsl_r(v321, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v356, v277), splat(3u32 as u32)))), v284);
															v363 = add64(v144, cat_w(v361, R([vdupq_n_u32(0); 1])));
															sta_u32(v363, v321, orr_r(splat(536870912u32 as u32), v285));
															v368 = bsl_r(v321, add_r(v285, and_r(v307, splat(268435455u32 as u32))), v285);
															(v325, v326, v327, v328, v329, v330) = (v350, v351, v352, v356, v361, v368);
															break 'b42;
														} else {
															(v325, v326, v327, v328, v329, v330) = (v350, v351, v352, v283, v284, v285);
															break 'b42;
														}
													} else {
														(v325, v326, v327, v328, v329, v330) = (v280, v281, v282, v283, v284, v285);
														break 'b42;
													}
												}
												v331 = bic_r(v293, v261);
												v332 = any(&v331);
												if v332 {
													v372 = bsl_r(v331, add_r(v277, splat(1u32 as u32)), v277);
													(v276, v277, v278, v279, v280, v281, v282, v283, v284, v285) = (v331, v372, v299, v304, v325, v326, v327, v328, v329, v330);
													continue 'l30;
												} else {
													(v288, v289) = (v330, v327);
													break 'b35;
												}
											} else {
												(v288, v289) = (v285, v282);
												break 'b35;
											}
										} else {
											(v288, v289) = (v285, v282);
											break 'b35;
										}
									}
									if v263 {
										sta_u32(add64(v268, splat64(320u64 as u64)), v262, v288);
										sta_u32(add64(v268, splat64(324u64 as u64)), v262, v149);
										sta_u32(add64(v270, splat64(320u64 as u64)), v262, v289);
										sta_u32(add64(v270, splat64(324u64 as u64)), v262, v149);
										v383 = add64(v273, splat64(336u64 as u64));
										v384 = cat_w(v164, R([vdupq_n_u32(0); 1]));
										v385 = lda_u64(v383, v262);
										sta_u64(v383, v262, add64(v385, v384));
										v388 = add64(v273, splat64(328u64 as u64));
										v389 = cat_w(v162, R([vdupq_n_u32(0); 1]));
										v390 = lda_u64(v388, v262);
										sta_u64(v388, v262, add64(v390, v389));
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
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		ib6256f05783614a6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v59, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_encwords_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c823f805b997cd1(cx: Cx) {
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
	i6a58a61bb0152916(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `blooms_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c85f44953c445eb(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v8: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v20: u32;
	let mut v17: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v33: u32;
	'b4: {
		v1 = k;
		v7 = a0.wrapping_add(24u64);
		v8 = (((v7 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v8)) {
			(v11, v12) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v17 = (((a0.wrapping_add(((64u32.wrapping_add(v11.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v17 == 16u32)) {
						v26 = 1u32;
						break 'b7;
					} else {
						v26 = 0u32;
						break 'b7;
					}
				}
				v27 = v12.wrapping_add(v26);
				v28 = any(&v1);
				if v28 {
					v30 = v11.wrapping_add(1u32);
					if v28 {
						v33 = (((v7 as u64)) as *const u32).read_unaligned();
						if ((v30 < v33)) {
							(v11, v12) = (v30, v27);
							continue 'l3;
						} else {
							v20 = v27;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v20 = 0u32;
			break 'b4;
		}
	}
	return v20;
}

/// `member_kills_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c8e1d5105a55b3e(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v12: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v23: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v8 {
			v16 = v10.wrapping_sub(v12);
			v23 = v16;
			break 'b3;
		} else {
			v18 = i7cd30643281a2aba(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v14);
			v20 = (((v14.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = v18.wrapping_sub(v20);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `wave_retract_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7caae31a8c93bcf8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v94: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v159: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v162: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v225: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: u64;
	let mut v184: u64;
	let mut v238: bool;
	let mut v228: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v212: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v281: R<2>;
	let mut v282: R<1>;
	let mut v283: R<2>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v291: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v267: R<2>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v244: u64;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v249: u64;
	let mut v250: u64;
	let mut v304: bool;
	let mut v294: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v278: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v347: R<2>;
	let mut v348: R<1>;
	let mut v349: R<2>;
	let mut v351: R<1>;
	let mut v353: R<1>;
	let mut v357: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v326: R<1>;
	let mut v327: R<2>;
	let mut v328: R<1>;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v333: R<2>;
	let mut v337: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v306: R<1>;
	let mut v307: R<2>;
	let mut v308: R<1>;
	let mut v309: R<2>;
	let mut v310: u64;
	let mut v311: R<1>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v315: u64;
	let mut v316: u64;
	let mut v370: bool;
	let mut v360: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v344: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v413: R<2>;
	let mut v414: R<1>;
	let mut v415: R<2>;
	let mut v417: R<1>;
	let mut v419: R<1>;
	let mut v423: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v392: R<1>;
	let mut v393: R<2>;
	let mut v394: R<1>;
	let mut v397: R<2>;
	let mut v398: R<1>;
	let mut v399: R<2>;
	let mut v403: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v372: R<1>;
	let mut v373: R<2>;
	let mut v374: R<1>;
	let mut v375: R<2>;
	let mut v376: u64;
	let mut v377: R<1>;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v381: u64;
	let mut v382: u64;
	let mut v436: bool;
	let mut v426: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v410: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v479: R<2>;
	let mut v480: R<1>;
	let mut v481: R<2>;
	let mut v483: R<1>;
	let mut v485: R<1>;
	let mut v489: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v458: R<1>;
	let mut v459: R<2>;
	let mut v460: R<1>;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v465: R<2>;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v438: R<1>;
	let mut v439: R<2>;
	let mut v440: R<1>;
	let mut v441: R<2>;
	let mut v442: u64;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v447: u64;
	let mut v448: u64;
	let mut v502: bool;
	let mut v492: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v476: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v545: R<2>;
	let mut v546: R<1>;
	let mut v547: R<2>;
	let mut v549: R<1>;
	let mut v551: R<1>;
	let mut v555: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v524: R<1>;
	let mut v525: R<2>;
	let mut v526: R<1>;
	let mut v529: R<2>;
	let mut v530: R<1>;
	let mut v531: R<2>;
	let mut v535: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v504: R<1>;
	let mut v505: R<2>;
	let mut v506: R<1>;
	let mut v507: R<2>;
	let mut v508: u64;
	let mut v509: R<1>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v513: u64;
	let mut v514: u64;
	let mut v568: bool;
	let mut v558: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v542: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: bool;
	let mut v611: R<2>;
	let mut v612: R<1>;
	let mut v613: R<2>;
	let mut v615: R<1>;
	let mut v617: R<1>;
	let mut v621: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v590: R<1>;
	let mut v591: R<2>;
	let mut v592: R<1>;
	let mut v595: R<2>;
	let mut v596: R<1>;
	let mut v597: R<2>;
	let mut v601: R<1>;
	let mut v603: R<1>;
	let mut v604: bool;
	let mut v570: R<1>;
	let mut v571: R<2>;
	let mut v572: R<1>;
	let mut v573: R<2>;
	let mut v574: u64;
	let mut v575: R<1>;
	let mut v576: R<2>;
	let mut v578: R<2>;
	let mut v579: u64;
	let mut v580: u64;
	let mut v626: bool;
	let mut v608: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v648: R<1>;
	let mut v649: R<2>;
	let mut v650: R<1>;
	let mut v653: R<2>;
	let mut v654: R<1>;
	let mut v655: R<2>;
	let mut v659: R<1>;
	let mut v661: R<1>;
	let mut v662: bool;
	let mut v628: R<1>;
	let mut v629: R<2>;
	let mut v630: R<1>;
	let mut v631: R<2>;
	let mut v632: u64;
	let mut v633: R<1>;
	let mut v634: R<2>;
	let mut v636: R<2>;
	let mut v637: u64;
	let mut v638: u64;
	let mut v666: R<1>;
	v11 = k;
	v59 = (l64(a3)[first(&v11)] as u64);
	v61 = eq64(a3, splat64(v59 as u64));
	v62 = bic_r(v11, v61);
	v63 = any(&v62);
	if v63 {
		v65 = (cx.fp as u64 + 7936);
		v66 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v68 = (cx.fp as u64 + 37888);
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v66 as u64) as *mut u8, 176); }
		{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v65 as u64) as *mut u8, 176); }
		v71 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a5, a3, a27);
		v73 = ceq_r(v71, splat(4294967295u32 as u32));
		v74 = and_r(v11, v73);
		v75 = bic_r(v11, v74);
		v76 = any(&v75);
		if v76 {
			'b7: {
				v80 = (words1(v71)[first(&v75)] as u32);
				v81 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v75, a5, a3, v80);
				v83 = lda_u32(add64(a3, splat64(12u64 as u64)), v75);
				v88 = bsl_w(v75, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v71, v83), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v90 = lda_u32(add64(a3, splat64(16u64 as u64)), v75);
				v94 = bsl_w(v75, add64(splat64(a2 as u64), cat_w(mul_r(v71, v90), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v100 = mul64(cat_w(mul_r(v71, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v102 = bsl_w(v75, add64(splat64(a4 as u64), v100), splat64(a4 as u64));
				v104 = bsl_w(v75, add64(splat64(a5 as u64), v100), splat64(a5 as u64));
				v107 = add_r(mul_r(sub_r(splat(a27 as u32), v81), splat(8u32 as u32)), a28);
				v108 = lda_u32(a3, v75);
				v113 = lda_u32(add64(v102, mul64(cat_w(add_r(splat(0u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v75);
				v114 = cge_r(v107, v113);
				v115 = v114;
				v116 = bic_r(v75, v115);
				v117 = any(&v116);
				if v117 {
					v121 = lda_u32(add64(v104, splat64(360u64 as u64)), v116);
					v122 = cne_r(v121, splat(0u32 as u32));
					v123 = v122;
					v124 = bic_r(v116, v123);
					v126 = lda_u32(add64(v104, splat64(364u64 as u64)), v124);
					v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v114);
					v132 = v129;
					break 'b7;
				} else {
					v132 = v114;
					break 'b7;
				}
			}
			v133 = v132;
			v134 = and_r(v75, v133);
			v135 = orr_r(v74, v134);
			v136 = bic_r(v75, v135);
			v137 = any(&v136);
			if v137 {
				'b13: {
					v139 = add64(v94, splat64(16u64 as u64));
					v140 = lda_u32(v139, v136);
					v144 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v140.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v145 = and_r(v136, v144);
					v146 = any(&v145);
					if v146 {
						v149 = add64(v88, splat64(0u64 as u64));
						v150 = lda_u32(v149, v145);
						v151 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v145, v65, v150);
						v153 = lda_u32(add64(v151, splat64(324u64 as u64)), v145);
						v155 = lda_u32(add64(v94, splat64(12u64 as u64)), v145);
						v159 = add_r(v153, mul_r(splat(128u32 as u32), add_r(mul_r(v155, splat(8u32 as u32)), splat(0u32 as u32))));
						(v170, v171) = (v145, splat(0u32 as u32));
						'l12: loop {
							'b20: {
								v172 = any(&v170);
								if v172 {
									v188 = clt_r(v171, splat(32u32 as u32));
									v189 = and_r(v170, v188);
									v190 = any(&v189);
									if v190 {
										v194 = lda_u32(add64(v88, splat64(8u64 as u64)), v189);
										v195 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v189, v65, v194);
										v196 = mul_r(splat(4u32 as u32), v171);
										v199 = add64(v195, cat_w(add_r(splat(344u32 as u32), v196), R([vdupq_n_u32(0); 1])));
										v200 = lda_u32(v149, v189);
										v201 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v189, v65, v200);
										v205 = lda_u32(add64(v201, cat_w(add_r(v159, v196), R([vdupq_n_u32(0); 1]))), v189);
										sta_u32(v199, v189, v205);
										v207 = bic_r(v189, v135);
										v208 = any(&v207);
										if v208 {
											v212 = bsl_r(v207, add_r(v171, splat(1u32 as u32)), v171);
											(v170, v171) = (v207, v212);
											continue 'l12;
										} else {
											break 'b20;
										}
									} else {
										break 'b20;
									}
								} else {
									break 'b20;
								}
							}
							v174 = bic_r(v145, v135);
							v175 = add64(v88, splat64(8u64 as u64));
							v176 = lda_u32(v175, v174);
							v177 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v174, v65, v176);
							v178 = (((base_on(&v174, (v65 as u64)) as u64)) as *const u64).read_unaligned();
							v179 = lda_u32(v175, v174);
							v180 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v174, v178, v179);
							v182 = lda_u64(add64(v180, splat64(24u64 as u64)), v174);
							v183 = (l64(v177)[first(&v174)] as u64);
							v184 = (l64(v182)[first(&v174)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v174, v183, v184);
							break 'b13;
						}
					} else {
						break 'b13;
					}
				}
				'b22: {
					v162 = lda_u32(v139, v136);
					v166 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v162.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v167 = and_r(v136, v166);
					v168 = any(&v167);
					if v168 {
						v215 = add64(v88, splat64(0u64 as u64));
						v216 = lda_u32(v215, v167);
						v217 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v167, v65, v216);
						v219 = lda_u32(add64(v217, splat64(324u64 as u64)), v167);
						v221 = lda_u32(add64(v94, splat64(12u64 as u64)), v167);
						v225 = add_r(v219, mul_r(splat(128u32 as u32), add_r(mul_r(v221, splat(8u32 as u32)), splat(1u32 as u32))));
						(v236, v237) = (v167, splat(0u32 as u32));
						'l21: loop {
							'b31: {
								v238 = any(&v236);
								if v238 {
									v254 = clt_r(v237, splat(32u32 as u32));
									v255 = and_r(v236, v254);
									v256 = any(&v255);
									if v256 {
										v260 = lda_u32(add64(v88, splat64(12u64 as u64)), v255);
										v261 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v255, v65, v260);
										v262 = mul_r(splat(4u32 as u32), v237);
										v265 = add64(v261, cat_w(add_r(splat(344u32 as u32), v262), R([vdupq_n_u32(0); 1])));
										v266 = lda_u32(v215, v255);
										v267 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v255, v65, v266);
										v271 = lda_u32(add64(v267, cat_w(add_r(v225, v262), R([vdupq_n_u32(0); 1]))), v255);
										sta_u32(v265, v255, v271);
										v273 = bic_r(v255, v135);
										v274 = any(&v273);
										if v274 {
											v278 = bsl_r(v273, add_r(v237, splat(1u32 as u32)), v237);
											(v236, v237) = (v273, v278);
											continue 'l21;
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							v240 = bic_r(v167, v135);
							v241 = add64(v88, splat64(12u64 as u64));
							v242 = lda_u32(v241, v240);
							v243 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v240, v65, v242);
							v244 = (((base_on(&v240, (v65 as u64)) as u64)) as *const u64).read_unaligned();
							v245 = lda_u32(v241, v240);
							v246 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v240, v244, v245);
							v248 = lda_u64(add64(v246, splat64(24u64 as u64)), v240);
							v249 = (l64(v243)[first(&v240)] as u64);
							v250 = (l64(v248)[first(&v240)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v240, v249, v250);
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b33: {
					v228 = lda_u32(v139, v136);
					v232 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v228.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v233 = and_r(v136, v232);
					v234 = any(&v233);
					if v234 {
						v281 = add64(v88, splat64(0u64 as u64));
						v282 = lda_u32(v281, v233);
						v283 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v233, v65, v282);
						v285 = lda_u32(add64(v283, splat64(324u64 as u64)), v233);
						v287 = lda_u32(add64(v94, splat64(12u64 as u64)), v233);
						v291 = add_r(v285, mul_r(splat(128u32 as u32), add_r(mul_r(v287, splat(8u32 as u32)), splat(2u32 as u32))));
						(v302, v303) = (v233, splat(0u32 as u32));
						'l32: loop {
							'b42: {
								v304 = any(&v302);
								if v304 {
									v320 = clt_r(v303, splat(32u32 as u32));
									v321 = and_r(v302, v320);
									v322 = any(&v321);
									if v322 {
										v326 = lda_u32(add64(v88, splat64(16u64 as u64)), v321);
										v327 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v321, v65, v326);
										v328 = mul_r(splat(4u32 as u32), v303);
										v331 = add64(v327, cat_w(add_r(splat(344u32 as u32), v328), R([vdupq_n_u32(0); 1])));
										v332 = lda_u32(v281, v321);
										v333 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v321, v65, v332);
										v337 = lda_u32(add64(v333, cat_w(add_r(v291, v328), R([vdupq_n_u32(0); 1]))), v321);
										sta_u32(v331, v321, v337);
										v339 = bic_r(v321, v135);
										v340 = any(&v339);
										if v340 {
											v344 = bsl_r(v339, add_r(v303, splat(1u32 as u32)), v303);
											(v302, v303) = (v339, v344);
											continue 'l32;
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
							v306 = bic_r(v233, v135);
							v307 = add64(v88, splat64(16u64 as u64));
							v308 = lda_u32(v307, v306);
							v309 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v306, v65, v308);
							v310 = (((base_on(&v306, (v65 as u64)) as u64)) as *const u64).read_unaligned();
							v311 = lda_u32(v307, v306);
							v312 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v306, v310, v311);
							v314 = lda_u64(add64(v312, splat64(24u64 as u64)), v306);
							v315 = (l64(v309)[first(&v306)] as u64);
							v316 = (l64(v314)[first(&v306)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v306, v315, v316);
							break 'b33;
						}
					} else {
						break 'b33;
					}
				}
				'b44: {
					v294 = lda_u32(v139, v136);
					v298 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v294.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v299 = and_r(v136, v298);
					v300 = any(&v299);
					if v300 {
						v347 = add64(v88, splat64(0u64 as u64));
						v348 = lda_u32(v347, v299);
						v349 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v299, v65, v348);
						v351 = lda_u32(add64(v349, splat64(324u64 as u64)), v299);
						v353 = lda_u32(add64(v94, splat64(12u64 as u64)), v299);
						v357 = add_r(v351, mul_r(splat(128u32 as u32), add_r(mul_r(v353, splat(8u32 as u32)), splat(3u32 as u32))));
						(v368, v369) = (v299, splat(0u32 as u32));
						'l43: loop {
							'b53: {
								v370 = any(&v368);
								if v370 {
									v386 = clt_r(v369, splat(32u32 as u32));
									v387 = and_r(v368, v386);
									v388 = any(&v387);
									if v388 {
										v392 = lda_u32(add64(v88, splat64(20u64 as u64)), v387);
										v393 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v387, v65, v392);
										v394 = mul_r(splat(4u32 as u32), v369);
										v397 = add64(v393, cat_w(add_r(splat(344u32 as u32), v394), R([vdupq_n_u32(0); 1])));
										v398 = lda_u32(v347, v387);
										v399 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v387, v65, v398);
										v403 = lda_u32(add64(v399, cat_w(add_r(v357, v394), R([vdupq_n_u32(0); 1]))), v387);
										sta_u32(v397, v387, v403);
										v405 = bic_r(v387, v135);
										v406 = any(&v405);
										if v406 {
											v410 = bsl_r(v405, add_r(v369, splat(1u32 as u32)), v369);
											(v368, v369) = (v405, v410);
											continue 'l43;
										} else {
											break 'b53;
										}
									} else {
										break 'b53;
									}
								} else {
									break 'b53;
								}
							}
							v372 = bic_r(v299, v135);
							v373 = add64(v88, splat64(20u64 as u64));
							v374 = lda_u32(v373, v372);
							v375 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v372, v65, v374);
							v376 = (((base_on(&v372, (v65 as u64)) as u64)) as *const u64).read_unaligned();
							v377 = lda_u32(v373, v372);
							v378 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v372, v376, v377);
							v380 = lda_u64(add64(v378, splat64(24u64 as u64)), v372);
							v381 = (l64(v375)[first(&v372)] as u64);
							v382 = (l64(v380)[first(&v372)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v372, v381, v382);
							break 'b44;
						}
					} else {
						break 'b44;
					}
				}
				'b55: {
					v360 = lda_u32(v139, v136);
					v364 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v360.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v365 = and_r(v136, v364);
					v366 = any(&v365);
					if v366 {
						v413 = add64(v88, splat64(0u64 as u64));
						v414 = lda_u32(v413, v365);
						v415 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v365, v65, v414);
						v417 = lda_u32(add64(v415, splat64(324u64 as u64)), v365);
						v419 = lda_u32(add64(v94, splat64(12u64 as u64)), v365);
						v423 = add_r(v417, mul_r(splat(128u32 as u32), add_r(mul_r(v419, splat(8u32 as u32)), splat(4u32 as u32))));
						(v434, v435) = (v365, splat(0u32 as u32));
						'l54: loop {
							'b64: {
								v436 = any(&v434);
								if v436 {
									v452 = clt_r(v435, splat(32u32 as u32));
									v453 = and_r(v434, v452);
									v454 = any(&v453);
									if v454 {
										v458 = lda_u32(add64(v88, splat64(24u64 as u64)), v453);
										v459 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v453, v65, v458);
										v460 = mul_r(splat(4u32 as u32), v435);
										v463 = add64(v459, cat_w(add_r(splat(344u32 as u32), v460), R([vdupq_n_u32(0); 1])));
										v464 = lda_u32(v413, v453);
										v465 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v453, v65, v464);
										v469 = lda_u32(add64(v465, cat_w(add_r(v423, v460), R([vdupq_n_u32(0); 1]))), v453);
										sta_u32(v463, v453, v469);
										v471 = bic_r(v453, v135);
										v472 = any(&v471);
										if v472 {
											v476 = bsl_r(v471, add_r(v435, splat(1u32 as u32)), v435);
											(v434, v435) = (v471, v476);
											continue 'l54;
										} else {
											break 'b64;
										}
									} else {
										break 'b64;
									}
								} else {
									break 'b64;
								}
							}
							v438 = bic_r(v365, v135);
							v439 = add64(v88, splat64(24u64 as u64));
							v440 = lda_u32(v439, v438);
							v441 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v438, v65, v440);
							v442 = (((base_on(&v438, (v65 as u64)) as u64)) as *const u64).read_unaligned();
							v443 = lda_u32(v439, v438);
							v444 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v438, v442, v443);
							v446 = lda_u64(add64(v444, splat64(24u64 as u64)), v438);
							v447 = (l64(v441)[first(&v438)] as u64);
							v448 = (l64(v446)[first(&v438)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v438, v447, v448);
							break 'b55;
						}
					} else {
						break 'b55;
					}
				}
				'b66: {
					v426 = lda_u32(v139, v136);
					v430 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v426.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v431 = and_r(v136, v430);
					v432 = any(&v431);
					if v432 {
						v479 = add64(v88, splat64(0u64 as u64));
						v480 = lda_u32(v479, v431);
						v481 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v431, v65, v480);
						v483 = lda_u32(add64(v481, splat64(324u64 as u64)), v431);
						v485 = lda_u32(add64(v94, splat64(12u64 as u64)), v431);
						v489 = add_r(v483, mul_r(splat(128u32 as u32), add_r(mul_r(v485, splat(8u32 as u32)), splat(5u32 as u32))));
						(v500, v501) = (v431, splat(0u32 as u32));
						'l65: loop {
							'b75: {
								v502 = any(&v500);
								if v502 {
									v518 = clt_r(v501, splat(32u32 as u32));
									v519 = and_r(v500, v518);
									v520 = any(&v519);
									if v520 {
										v524 = lda_u32(add64(v88, splat64(28u64 as u64)), v519);
										v525 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v519, v65, v524);
										v526 = mul_r(splat(4u32 as u32), v501);
										v529 = add64(v525, cat_w(add_r(splat(344u32 as u32), v526), R([vdupq_n_u32(0); 1])));
										v530 = lda_u32(v479, v519);
										v531 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v519, v65, v530);
										v535 = lda_u32(add64(v531, cat_w(add_r(v489, v526), R([vdupq_n_u32(0); 1]))), v519);
										sta_u32(v529, v519, v535);
										v537 = bic_r(v519, v135);
										v538 = any(&v537);
										if v538 {
											v542 = bsl_r(v537, add_r(v501, splat(1u32 as u32)), v501);
											(v500, v501) = (v537, v542);
											continue 'l65;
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
							v504 = bic_r(v431, v135);
							v505 = add64(v88, splat64(28u64 as u64));
							v506 = lda_u32(v505, v504);
							v507 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v504, v65, v506);
							v508 = (((base_on(&v504, (v65 as u64)) as u64)) as *const u64).read_unaligned();
							v509 = lda_u32(v505, v504);
							v510 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v504, v508, v509);
							v512 = lda_u64(add64(v510, splat64(24u64 as u64)), v504);
							v513 = (l64(v507)[first(&v504)] as u64);
							v514 = (l64(v512)[first(&v504)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v504, v513, v514);
							break 'b66;
						}
					} else {
						break 'b66;
					}
				}
				'b77: {
					v492 = lda_u32(v139, v136);
					v496 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v492.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v497 = and_r(v136, v496);
					v498 = any(&v497);
					if v498 {
						v545 = add64(v88, splat64(0u64 as u64));
						v546 = lda_u32(v545, v497);
						v547 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v497, v65, v546);
						v549 = lda_u32(add64(v547, splat64(324u64 as u64)), v497);
						v551 = lda_u32(add64(v94, splat64(12u64 as u64)), v497);
						v555 = add_r(v549, mul_r(splat(128u32 as u32), add_r(mul_r(v551, splat(8u32 as u32)), splat(6u32 as u32))));
						(v566, v567) = (v497, splat(0u32 as u32));
						'l76: loop {
							'b86: {
								v568 = any(&v566);
								if v568 {
									v584 = clt_r(v567, splat(32u32 as u32));
									v585 = and_r(v566, v584);
									v586 = any(&v585);
									if v586 {
										v590 = lda_u32(add64(v88, splat64(32u64 as u64)), v585);
										v591 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v585, v65, v590);
										v592 = mul_r(splat(4u32 as u32), v567);
										v595 = add64(v591, cat_w(add_r(splat(344u32 as u32), v592), R([vdupq_n_u32(0); 1])));
										v596 = lda_u32(v545, v585);
										v597 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v585, v65, v596);
										v601 = lda_u32(add64(v597, cat_w(add_r(v555, v592), R([vdupq_n_u32(0); 1]))), v585);
										sta_u32(v595, v585, v601);
										v603 = bic_r(v585, v135);
										v604 = any(&v603);
										if v604 {
											v608 = bsl_r(v603, add_r(v567, splat(1u32 as u32)), v567);
											(v566, v567) = (v603, v608);
											continue 'l76;
										} else {
											break 'b86;
										}
									} else {
										break 'b86;
									}
								} else {
									break 'b86;
								}
							}
							v570 = bic_r(v497, v135);
							v571 = add64(v88, splat64(32u64 as u64));
							v572 = lda_u32(v571, v570);
							v573 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v570, v65, v572);
							v574 = (((base_on(&v570, (v65 as u64)) as u64)) as *const u64).read_unaligned();
							v575 = lda_u32(v571, v570);
							v576 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v570, v574, v575);
							v578 = lda_u64(add64(v576, splat64(24u64 as u64)), v570);
							v579 = (l64(v573)[first(&v570)] as u64);
							v580 = (l64(v578)[first(&v570)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v570, v579, v580);
							break 'b77;
						}
					} else {
						break 'b77;
					}
				}
				v558 = lda_u32(v139, v136);
				v562 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v558.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
				v563 = and_r(v136, v562);
				v564 = any(&v563);
				if v564 {
					v611 = add64(v88, splat64(0u64 as u64));
					v612 = lda_u32(v611, v563);
					v613 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v563, v65, v612);
					v615 = lda_u32(add64(v613, splat64(324u64 as u64)), v563);
					v617 = lda_u32(add64(v94, splat64(12u64 as u64)), v563);
					v621 = add_r(v615, mul_r(splat(128u32 as u32), add_r(mul_r(v617, splat(8u32 as u32)), splat(7u32 as u32))));
					(v624, v625) = (v563, splat(0u32 as u32));
					'l87: loop {
						'b94: {
							v626 = any(&v624);
							if v626 {
								v642 = clt_r(v625, splat(32u32 as u32));
								v643 = and_r(v624, v642);
								v644 = any(&v643);
								if v644 {
									v648 = lda_u32(add64(v88, splat64(36u64 as u64)), v643);
									v649 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v643, v65, v648);
									v650 = mul_r(splat(4u32 as u32), v625);
									v653 = add64(v649, cat_w(add_r(splat(344u32 as u32), v650), R([vdupq_n_u32(0); 1])));
									v654 = lda_u32(v611, v643);
									v655 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v643, v65, v654);
									v659 = lda_u32(add64(v655, cat_w(add_r(v621, v650), R([vdupq_n_u32(0); 1]))), v643);
									sta_u32(v653, v643, v659);
									v661 = bic_r(v643, v135);
									v662 = any(&v661);
									if v662 {
										v666 = bsl_r(v661, add_r(v625, splat(1u32 as u32)), v625);
										(v624, v625) = (v661, v666);
										continue 'l87;
									} else {
										break 'b94;
									}
								} else {
									break 'b94;
								}
							} else {
								break 'b94;
							}
						}
						v628 = bic_r(v563, v135);
						v629 = add64(v88, splat64(36u64 as u64));
						v630 = lda_u32(v629, v628);
						v631 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v628, v65, v630);
						v632 = (((base_on(&v628, (v65 as u64)) as u64)) as *const u64).read_unaligned();
						v633 = lda_u32(v629, v628);
						v634 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v628, v632, v633);
						v636 = lda_u64(add64(v634, splat64(24u64 as u64)), v628);
						v637 = (l64(v631)[first(&v628)] as u64);
						v638 = (l64(v636)[first(&v628)] as u64);
						id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v628, v637, v638);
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
		ia23630eaf9035730(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v11, a0, a1, a2, v59, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `rel_end`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7cd30643281a2aba(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

