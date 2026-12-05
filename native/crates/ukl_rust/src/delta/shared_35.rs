//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_retract_write`'s chunk of every lane.
pub(super) unsafe fn i8be5c838f68d1731(cx: Cx) {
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
	i894221d7155c8e19(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_decode_in`, called.
pub(super) unsafe fn i8ccfbd4acc0460fc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> bool {
	let mut v12: R<2>;
	let mut v22: u8;
	let mut v24: bool;
	let mut v29: i64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v68: u8;
	let mut v60: u64;
	let mut v61: u32;
	let mut v66: u8;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: u32;
	let mut v77: u32;
	let mut v81: bool;
	let mut v87: u8;
	let mut v88: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v99: u8;
	let mut v102: u32;
	let mut v103: u8;
	let mut v104: u64;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u32;
	let mut v116: u8;
	let mut v119: u8;
	let mut v140: u32;
	let mut v141: i64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: u8;
	let mut v129: u8;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v150: i64;
	let mut v155: i64;
	let mut v159: u64;
	let mut v160: bool;
	let mut v132: u32;
	let mut v165: u32;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v186: bool;
	let mut v193: R<2>;
	let mut v194: u32;
	let mut v195: i64;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v196: bool;
	let mut v248: u64;
	let mut v249: u64;
	let mut v251: u64;
	let mut v253: i64;
	let mut v262: bool;
	let mut v263: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v274: R<2>;
	let mut v275: u32;
	let mut v268: R<2>;
	let mut v264: bool;
	let mut v549: u32;
	let mut v550: bool;
	let mut v553: bool;
	let mut v205: u64;
	let mut v208: u64;
	let mut v209: u64;
	let mut v210: u64;
	let mut v212: u64;
	let mut v214: i64;
	let mut v219: i64;
	let mut v221: u64;
	let mut v222: u64;
	let mut v225: u64;
	let mut v226: u32;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v276: bool;
	let mut v269: u64;
	let mut v270: u64;
	let mut v299: R<2>;
	let mut v300: u64;
	let mut v301: u64;
	let mut v302: bool;
	let mut v303: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v554: bool;
	let mut v233: u32;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v304: bool;
	let mut v367: u64;
	let mut v375: R<2>;
	let mut v376: u64;
	let mut v377: bool;
	let mut v378: bool;
	let mut v379: R<2>;
	let mut v371: bool;
	let mut v372: R<2>;
	let mut v286: u64;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v278: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v380: bool;
	let mut v373: bool;
	let mut v296: u32;
	let mut v317: u64;
	let mut v319: u64;
	let mut v320: bool;
	let mut v322: bool;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: bool;
	let mut v333: u64;
	let mut v334: u64;
	let mut v337: u64;
	let mut v340: u64;
	let mut v343: u64;
	let mut v344: u64;
	let mut v393: u64;
	let mut v394: i64;
	let mut v395: u64;
	let mut v397: i64;
	let mut v398: bool;
	let mut v384: R<2>;
	let mut v385: bool;
	let mut v471: bool;
	let mut v472: R<2>;
	let mut v403: bool;
	let mut v406: bool;
	let mut v420: bool;
	let mut v495: R<2>;
	let mut v496: u64;
	let mut v497: u64;
	let mut v498: bool;
	let mut v499: R<2>;
	let mut v473: bool;
	let mut v474: R<2>;
	let mut v351: u64;
	let mut v407: bool;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v428: bool;
	let mut v424: bool;
	let mut v426: bool;
	let mut v478: u32;
	let mut v500: bool;
	let mut v417: u64;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v479: u64;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: bool;
	let mut v502: R<2>;
	let mut v503: bool;
	let mut v439: R<2>;
	let mut v440: u64;
	let mut v487: u32;
	let mut v513: u64;
	let mut v515: u64;
	let mut v516: bool;
	let mut v518: bool;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: bool;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v441: bool;
	let mut v529: u64;
	let mut v532: u64;
	let mut v533: u64;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: bool;
	let mut v449: u64;
	let mut v450: i64;
	let mut v451: u64;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v540: u64;
	let mut v458: u64;
	'b3: {
		v12 = k;
		v22 = 0u8;
		v24 = false;
		v29 = 0i64;
		v42 = (cx.fp as u64).wrapping_add(1280);
		core::ptr::write_bytes((v42 as u64) as *mut u8, 0, 24);
		(((v42 as u64)) as *mut u64).write_unaligned(a1);
		v45 = (cx.fp as u64).wrapping_add(1288);
		(((v45 as u64)) as *mut u32).write_unaligned(a2);
		v47 = (cx.fp as u64).wrapping_add(1292);
		(((v47 as u64)) as *mut u32).write_unaligned(a3);
		v49 = (cx.fp as u64).wrapping_add(1296);
		(((v49 as u64)) as *mut u8).write_unaligned((true as u8));
		v51 = v42.wrapping_add(8u64);
		v52 = (((v51 as u64)) as *const u32).read_unaligned();
		v53 = v42.wrapping_add(12u64);
		v54 = (((v53 as u64)) as *const u32).read_unaligned();
		if ((v52 >= v54)) {
			(((v42.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
			v68 = 0u8;
			break 'b3;
		} else {
			v60 = (((v42 as u64)) as *const u64).read_unaligned();
			v61 = (((v51 as u64)) as *const u32).read_unaligned();
			(((v51 as u64)) as *mut u32).write_unaligned(v61.wrapping_add(1u32));
			v66 = (((v60.wrapping_add(((v61 as u64))) as u64)) as *const u8).read_unaligned();
			v68 = v66;
			break 'b3;
		}
	}
	'b8: {
		v71 = splat(if ((((v68 as u32)) != 1u32)) { u32::MAX } else { 0 });
		v72 = and_r(v12, v71);
		v73 = bic_r(v12, v72);
		v74 = any(&v73);
		if v74 {
			'b9: {
				v76 = (((v51 as u64)) as *const u32).read_unaligned();
				v77 = (((v53 as u64)) as *const u32).read_unaligned();
				if ((v76 >= v77)) {
					(((v42.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
					v87 = 0u8;
					break 'b9;
				} else {
					if v74 {
						v93 = (((v42 as u64)) as *const u64).read_unaligned();
						v94 = (((v51 as u64)) as *const u32).read_unaligned();
						(((v51 as u64)) as *mut u32).write_unaligned(v94.wrapping_add(1u32));
						v99 = (((v93.wrapping_add(((v94 as u64))) as u64)) as *const u8).read_unaligned();
						v87 = v99;
						break 'b9;
					} else {
						v87 = v22;
						break 'b9;
					}
				}
			}
			'b15: {
				v88 = (v87 as u32);
				i90c0073134bfc289(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v73, a0);
				v90 = ia76e8972f0253c32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v73, v42);
				(((a0 as u64)) as *mut u64).write_unaligned(v90);
				if v74 {
					(v102, v103) = (0u32, v22);
					'l14: loop {
						'b20: {
							v104 = a0.wrapping_add(80u64);
							v106 = v104.wrapping_add(((v102 as u64)));
							v107 = (((v51 as u64)) as *const u32).read_unaligned();
							v108 = (((v53 as u64)) as *const u32).read_unaligned();
							if ((v107 >= v108)) {
								(((v42.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
								v116 = if any(&v73) { 0u8 } else { v103 };
								v119 = v116;
								break 'b20;
							} else {
								if v74 {
									v122 = (((v42 as u64)) as *const u64).read_unaligned();
									v123 = (((v51 as u64)) as *const u32).read_unaligned();
									(((v51 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
									v128 = (((v122.wrapping_add(((v123 as u64))) as u64)) as *const u8).read_unaligned();
									v129 = if any(&v73) { v128 } else { v103 };
									v119 = v129;
									break 'b20;
								} else {
									v119 = v103;
									break 'b20;
								}
							}
						}
						(((v106 as u64)) as *mut u8).write_unaligned(v119);
						if v74 {
							v132 = v102.wrapping_add(1u32);
							if v74 {
								if ((v132 < 256u32)) {
									(v102, v103) = (v132, v119);
									continue 'l14;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					}
				} else {
					break 'b15;
				}
			}
			'b24: {
				if v74 {
					(v140, v141) = (0u32, v29);
					'l23: loop {
						v142 = a0.wrapping_add(336u64);
						v145 = v142.wrapping_add((((v140 as u64)).wrapping_mul(4u64)));
						v146 = ia76e8972f0253c32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v73, v42);
						v148 = (((v146 as u64)) as u64);
						v150 = (v148.wrapping_shr(1u64 as u32) as i64);
						v155 = if any(&v73) { ((v150 ^ (((((v148 & 1u64)) as i64)).wrapping_neg()))) } else { v141 };
						(((v145 as u64)) as *mut i32).write_unaligned(((v155 as i32)));
						if v74 {
							v165 = v140.wrapping_add(1u32);
							if v74 {
								if ((v165 < 256u32)) {
									(v140, v141) = (v165, v155);
									continue 'l23;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
				} else {
					break 'b24;
				}
			}
			v159 = ia76e8972f0253c32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v73, v42);
			v160 = ((((v49 as u64)) as *const u8).read_unaligned() != 0);
			if ((!v160)) {
				v81 = false;
				break 'b8;
			} else {
				if v74 {
					'b45: {
						v176 = splat(if ((v88 == 0u32)) { u32::MAX } else { 0 });
						v177 = and_r(v73, v176);
						v178 = bic_r(v73, v176);
						v179 = any(&v177);
						if v179 {
							if ((v159 > 64u64)) {
								v188 = orr_r(v72, v177);
								v185 = v188;
								break 'b45;
							} else {
								if v179 {
									(v193, v194, v195) = (v177, 0u32, v29);
									'l50: loop {
										v196 = any(&v193);
										if v196 {
											v200 = splat(if ((((v194 as u64)) < v159)) { u32::MAX } else { 0 });
											v201 = and_r(v193, v200);
											v202 = any(&v201);
											if v202 {
												v205 = a0.wrapping_add(1360u64);
												v208 = v205.wrapping_add((((v194 as u64)).wrapping_mul(16u64)));
												v209 = v208.wrapping_add(0u64);
												v210 = ia76e8972f0253c32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v201, v42);
												v212 = (((v210 as u64)) as u64);
												v214 = (v212.wrapping_shr(1u64 as u32) as i64);
												v219 = if any(&v201) { ((v214 ^ (((((v212 & 1u64)) as i64)).wrapping_neg()))) } else { v195 };
												(((v209 as u64)) as *mut i64).write_unaligned(v219);
												v221 = v208.wrapping_add(8u64);
												v222 = ia76e8972f0253c32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v201, v42);
												(((v221 as u64)) as *mut i64).write_unaligned(((v222 as i64)));
												v225 = a0.wrapping_add(16u64);
												v226 = v194.wrapping_add(1u32);
												(((v225 as u64)) as *mut u64).write_unaligned(((v226 as u64)));
												v229 = bic_r(v201, v72);
												v230 = any(&v229);
												if v230 {
													v233 = if any(&v229) { v226 } else { v194 };
													(v193, v194, v195) = (v229, v233, v219);
													continue 'l50;
												} else {
													v185 = v72;
													break 'b45;
												}
											} else {
												v185 = v72;
												break 'b45;
											}
										} else {
											v185 = v72;
											break 'b45;
										}
									}
								} else {
									v185 = v72;
									break 'b45;
								}
							}
						} else {
							v185 = v72;
							break 'b45;
						}
					}
					'b53: {
						v186 = any(&v178);
						if v186 {
							'b58: {
								v237 = splat(if ((v88 == 1u32)) { u32::MAX } else { 0 });
								v238 = and_r(v178, v237);
								v239 = bic_r(v178, v237);
								v240 = any(&v238);
								if v240 {
									'b64: {
										v248 = a0.wrapping_add(24u64);
										v249 = ia76e8972f0253c32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v238, v42);
										v251 = (((v249 as u64)) as u64);
										v253 = (v251.wrapping_shr(1u64 as u32) as i64);
										(((v248 as u64)) as *mut i64).write_unaligned(((v253 ^ (((((v251 & 1u64)) as i64)).wrapping_neg()))));
										if ((!a4)) {
											(v274, v275) = (v238, 0u32);
											'l63: loop {
												'b77: {
													v276 = any(&v274);
													if v276 {
														v281 = splat(if ((v275 < 4096u32)) { u32::MAX } else { 0 });
														v282 = and_r(v274, v281);
														v283 = any(&v282);
														if v283 {
															v286 = a0.wrapping_add(2384u64);
															(((v286.wrapping_add((((v275 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
															v291 = bic_r(v282, v185);
															v292 = any(&v291);
															if v292 {
																v296 = if any(&v291) { v275.wrapping_add(1u32) } else { v275 };
																(v274, v275) = (v291, v296);
																continue 'l63;
															} else {
																break 'b77;
															}
														} else {
															break 'b77;
														}
													} else {
														break 'b77;
													}
												}
												v278 = bic_r(v238, v185);
												v268 = v278;
												break 'b64;
											}
										} else {
											v268 = v238;
											break 'b64;
										}
									}
									v269 = a0.wrapping_add(32u64);
									v270 = a0.wrapping_add(40u64);
									if any(&v268) { (((v270 as u64)) as *mut u64).write_unaligned(0u64); }
									if any(&v268) { (((v269 as u64)) as *mut u64).write_unaligned(0u64); }
									(v299, v300, v301, v302, v303) = (v268, 0u64, 0u64, false, v185);
									'l72: loop {
										'b86: {
											v304 = any(&v299);
											if v304 {
												v312 = splat(if ((v300 < v159)) { u32::MAX } else { 0 });
												v313 = and_r(v299, v312);
												v314 = any(&v313);
												if v314 {
													'b100: {
														v317 = ia76e8972f0253c32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v313, v42);
														v319 = if any(&v313) { v301.wrapping_add(v317) } else { v301 };
														v320 = (v300 > 0u64);
														v322 = (v320 & ((v317 == 0u64)));
														v325 = splat(if ((v322 | ((v319 >= 4096u64)))) { u32::MAX } else { 0 });
														v326 = and_r(v313, v325);
														v327 = if any(&v326) { false } else { v302 };
														v328 = orr_r(v303, v326);
														v329 = bic_r(v313, v328);
														v330 = any(&v329);
														if v330 {
															v333 = ia76e8972f0253c32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v329, v42);
															v334 = a0.wrapping_add(2384u64);
															v337 = v334.wrapping_add((((v319 as u64)).wrapping_mul(4u64)));
															(((v337 as u64)) as *mut u32).write_unaligned(((v333 as u32)));
															v340 = (((v269 as u64)) as *const u64).read_unaligned();
															(((v269 as u64)) as *mut u64).write_unaligned(v340.wrapping_add(1u64));
															v343 = v333.wrapping_mul(v333);
															v344 = (((v270 as u64)) as *const u64).read_unaligned();
															(((v270 as u64)) as *mut u64).write_unaligned(v344.wrapping_add(v343));
															break 'b100;
														} else {
															break 'b100;
														}
													}
													if v330 {
														v351 = if any(&v329) { v300.wrapping_add(1u64) } else { v300 };
														(v299, v300, v301, v302, v303) = (v329, v351, v319, v327, v328);
														continue 'l72;
													} else {
														(v306, v307) = (v328, v327);
														break 'b86;
													}
												} else {
													(v306, v307) = (v303, v302);
													break 'b86;
												}
											} else {
												(v306, v307) = (v303, v302);
												break 'b86;
											}
										}
										v308 = bic_r(v268, v306);
										v309 = any(&v308);
										if v309 {
											(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
											(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
											(v262, v263) = (v307, v306);
											break 'b58;
										} else {
											(v262, v263) = (v307, v306);
											break 'b58;
										}
									}
								} else {
									(v262, v263) = (false, v185);
									break 'b58;
								}
							}
							v264 = any(&v239);
							if v264 {
								'b81: {
									v361 = splat(if ((v88 == 2u32)) { u32::MAX } else { 0 });
									v362 = and_r(v239, v361);
									v363 = bic_r(v239, v361);
									v364 = any(&v362);
									if v364 {
										v367 = (cx.fp as u64).wrapping_add(2560);
										core::ptr::copy((v42 as u64) as *const u8, (v367 as u64) as *mut u8, 24);
										(v375, v376, v377, v378, v379) = (v362, 0u64, v24, v262, v263);
										'l80: loop {
											'b97: {
												v380 = any(&v375);
												if v380 {
													v388 = splat(if ((v376 < v159)) { u32::MAX } else { 0 });
													v389 = and_r(v375, v388);
													v390 = any(&v389);
													if v390 {
														'b110: {
															v393 = ia76e8972f0253c32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v389, v42);
															v394 = (v393 as i64);
															v395 = ia76e8972f0253c32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v389, v42);
															v397 = (((v394 as u64)) as i64);
															v398 = (v397 >= (0i64 as i64));
															if v398 {
																v403 = if any(&v389) { ((((v397 as u64)) < 4294967296u64)) } else { v398 };
																v406 = v403;
																break 'b110;
															} else {
																v406 = v398;
																break 'b110;
															}
														}
														v407 = if any(&v389) { v406 } else { v377 };
														v409 = splat(if ((!v407)) { u32::MAX } else { 0 });
														v410 = and_r(v389, v409);
														v411 = if any(&v410) { false } else { v378 };
														v412 = orr_r(v379, v410);
														v413 = bic_r(v389, v412);
														v414 = any(&v413);
														if v414 {
															v417 = if any(&v413) { v376.wrapping_add(1u64) } else { v376 };
															(v375, v376, v377, v378, v379) = (v413, v417, v407, v411, v412);
															continue 'l80;
														} else {
															(v382, v383) = (v412, v411);
															break 'b97;
														}
													} else {
														(v382, v383) = (v379, v378);
														break 'b97;
													}
												} else {
													(v382, v383) = (v379, v378);
													break 'b97;
												}
											}
											v384 = bic_r(v362, v382);
											v385 = any(&v384);
											if v385 {
												'b118: {
													v420 = (v159 > 1024u64);
													if v420 {
														v428 = v420;
														break 'b118;
													} else {
														v424 = ((((v49 as u64)) as *const u8).read_unaligned() != 0);
														v426 = if any(&v384) { ((!v424)) } else { v420 };
														v428 = v426;
														break 'b118;
													}
												}
												v429 = splat(if v428 { u32::MAX } else { 0 });
												v430 = and_r(v384, v429);
												v431 = if any(&v430) { false } else { v383 };
												v432 = orr_r(v382, v430);
												v433 = bic_r(v384, v432);
												v434 = any(&v433);
												if v434 {
													i963fe1ad0335c370(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v433, a0);
													(v439, v440) = (v433, 0u64);
													'l129: loop {
														v441 = any(&v439);
														if v441 {
															v444 = splat(if ((v440 < v159)) { u32::MAX } else { 0 });
															v445 = and_r(v439, v444);
															v446 = any(&v445);
															if v446 {
																v449 = ia76e8972f0253c32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v445, v367);
																v450 = (v449 as i64);
																v451 = ia76e8972f0253c32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v445, v367);
																ie95776bb3ff20bf2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v445, a0, v450, v451);
																v453 = bic_r(v445, v432);
																v454 = any(&v453);
																if v454 {
																	v458 = if any(&v453) { v440.wrapping_add(1u64) } else { v440 };
																	(v439, v440) = (v453, v458);
																	continue 'l129;
																} else {
																	(v371, v372) = (v431, v432);
																	break 'b81;
																}
															} else {
																(v371, v372) = (v431, v432);
																break 'b81;
															}
														} else {
															(v371, v372) = (v431, v432);
															break 'b81;
														}
													}
												} else {
													(v371, v372) = (v431, v432);
													break 'b81;
												}
											} else {
												(v371, v372) = (v383, v382);
												break 'b81;
											}
										}
									} else {
										(v371, v372) = (v262, v263);
										break 'b81;
									}
								}
								v373 = any(&v363);
								if v373 {
									'b107: {
										v462 = splat(if ((v88 == 3u32)) { u32::MAX } else { 0 });
										v463 = and_r(v363, v462);
										v464 = bic_r(v363, v462);
										v465 = any(&v463);
										if v465 {
											'b115: {
												if ((!a4)) {
													if v465 {
														v478 = 0u32;
														'l119: loop {
															v479 = a0.wrapping_add(51536u64);
															(((v479.wrapping_add((((v478 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
															if v465 {
																v487 = v478.wrapping_add(1u32);
																if v465 {
																	if ((v487 < 8192u32)) {
																		v478 = v487;
																		continue 'l119;
																	} else {
																		(v495, v496, v497, v498, v499) = (v463, 0u64, 0u64, v371, v372);
																		break 'b115;
																	}
																} else {
																	(v495, v496, v497, v498, v499) = (v463, 0u64, 0u64, v371, v372);
																	break 'b115;
																}
															} else {
																(v495, v496, v497, v498, v499) = (v463, 0u64, 0u64, v371, v372);
																break 'b115;
															}
														}
													} else {
														(v495, v496, v497, v498, v499) = (v463, 0u64, 0u64, v371, v372);
														break 'b115;
													}
												} else {
													(v495, v496, v497, v498, v499) = (v463, 0u64, 0u64, v371, v372);
													break 'b115;
												}
											}
											'l115: loop {
												'b128: {
													v500 = any(&v495);
													if v500 {
														v508 = splat(if ((v496 < v159)) { u32::MAX } else { 0 });
														v509 = and_r(v495, v508);
														v510 = any(&v509);
														if v510 {
															'b140: {
																v513 = ia76e8972f0253c32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v509, v42);
																v515 = if any(&v509) { v497.wrapping_add(v513) } else { v497 };
																v516 = (v496 > 0u64);
																v518 = (v516 & ((v513 == 0u64)));
																v521 = splat(if ((v518 | ((v515 >= 8192u64)))) { u32::MAX } else { 0 });
																v522 = and_r(v509, v521);
																v523 = if any(&v522) { false } else { v498 };
																v524 = orr_r(v499, v522);
																v525 = bic_r(v509, v524);
																v526 = any(&v525);
																if v526 {
																	v529 = a0.wrapping_add(51536u64);
																	v532 = v529.wrapping_add((((v515 as u64)).wrapping_mul(4u64)));
																	v533 = ia76e8972f0253c32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v525, v42);
																	(((v532 as u64)) as *mut u32).write_unaligned(((v533 as u32)));
																	break 'b140;
																} else {
																	break 'b140;
																}
															}
															if v526 {
																v540 = if any(&v525) { v496.wrapping_add(1u64) } else { v496 };
																(v495, v496, v497, v498, v499) = (v525, v540, v515, v523, v524);
																continue 'l115;
															} else {
																(v502, v503) = (v524, v523);
																break 'b128;
															}
														} else {
															(v502, v503) = (v499, v498);
															break 'b128;
														}
													} else {
														(v502, v503) = (v499, v498);
														break 'b128;
													}
												}
												v504 = bic_r(v463, v502);
												v505 = any(&v504);
												if v505 {
													(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
													(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
													(v471, v472) = (v503, v502);
													break 'b107;
												} else {
													(v471, v472) = (v503, v502);
													break 'b107;
												}
											}
										} else {
											(v471, v472) = (v371, v372);
											break 'b107;
										}
									}
									v473 = if any(&v464) { false } else { v471 };
									v474 = orr_r(v472, v464);
									(v243, v244) = (v474, v473);
									break 'b53;
								} else {
									(v243, v244) = (v372, v371);
									break 'b53;
								}
							} else {
								(v243, v244) = (v263, v262);
								break 'b53;
							}
						} else {
							(v243, v244) = (v185, false);
							break 'b53;
						}
					}
					'b67: {
						v245 = bic_r(v73, v243);
						v246 = ((((base_on(&v245, (v49 as u64)) as u64)) as *const u8).read_unaligned() != 0);
						if v246 {
							v549 = (((base_on(&v245, (v45 as u64)) as u64)) as *const u32).read_unaligned();
							v550 = (v549 == a3);
							v553 = v550;
							break 'b67;
						} else {
							v553 = v246;
							break 'b67;
						}
					}
					v554 = if any(&v245) { v553 } else { v244 };
					v81 = v554;
					break 'b8;
				} else {
					v81 = false;
					break 'b8;
				}
			}
		} else {
			v81 = false;
			break 'b8;
		}
	}
	return v81;
}

/// `docs_of_docs_of_inner`, called.
pub(super) unsafe fn i8ceaab997ab08e19(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v14: R<2>;
	let mut v46: u32;
	let mut v60: bool;
	let mut v66: i32;
	let mut v67: i64;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v91: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v106: u64;
	let mut v111: u32;
	let mut v112: bool;
	let mut v126: R<2>;
	let mut v123: u32;
	let mut v124: bool;
	let mut v117: u32;
	let mut v118: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: u32;
	let mut v139: R<2>;
	let mut v135: u32;
	let mut v137: R<2>;
	let mut v143: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u32;
	let mut v154: u32;
	let mut v156: u32;
	let mut v140: R<2>;
	let mut v161: u32;
	let mut v163: R<2>;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: u32;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v177: u32;
	let mut v178: R<2>;
	let mut v179: u32;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v201: u64;
	let mut v202: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v433: u64;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v441: u64;
	let mut v442: u32;
	let mut v443: i64;
	let mut v446: i64;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v450: u64;
	let mut v452: R<2>;
	let mut v455: u64;
	let mut v458: u64;
	let mut v257: u32;
	let mut v229: R<4>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v237: R<4>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: u32;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v253: u32;
	let mut v254: u32;
	let mut v255: bool;
	let mut v258: R<4>;
	let mut v260: u64;
	let mut v261: R<4>;
	let mut v263: R<4>;
	let mut v266: R<4>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: u64;
	let mut v270: u32;
	let mut v271: R<4>;
	let mut v334: R<4>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v340: R<2>;
	let mut v276: u32;
	let mut v284: u32;
	let mut v341: R<2>;
	let mut v342: u32;
	let mut v344: u32;
	let mut v286: u64;
	let mut v287: R<4>;
	let mut v289: R<4>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: R<4>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v351: R<2>;
	let mut v353: R<4>;
	let mut v354: u64;
	let mut v355: u32;
	let mut v356: R<4>;
	let mut v361: R<2>;
	let mut v363: R<4>;
	let mut v364: R<4>;
	let mut v365: R<2>;
	let mut v370: R<2>;
	let mut v372: R<4>;
	let mut v373: R<4>;
	let mut v374: R<2>;
	let mut v379: R<2>;
	let mut v381: R<4>;
	let mut v382: R<4>;
	let mut v383: R<2>;
	let mut v388: R<2>;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v392: R<2>;
	let mut v397: R<2>;
	let mut v399: R<4>;
	let mut v400: R<4>;
	let mut v401: R<2>;
	let mut v406: R<2>;
	let mut v408: R<4>;
	let mut v409: R<4>;
	let mut v410: R<2>;
	let mut v415: R<2>;
	let mut v417: R<4>;
	let mut v418: R<4>;
	let mut v419: R<2>;
	let mut v303: u32;
	let mut v311: u32;
	let mut v424: R<4>;
	let mut v425: R<2>;
	let mut v427: R<2>;
	let mut v313: u64;
	let mut v314: R<4>;
	let mut v316: R<4>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v430: u32;
	let mut v326: u32;
	v14 = k;
	v46 = 0u32;
	v60 = false;
	v66 = 0i32;
	v67 = 0i64;
	v70 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3 as u64)) as *const u32).read_unaligned();
	v74 = (cx.fp as u64).wrapping_add(8704);
	v75 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v77 = (cx.fp as u64).wrapping_add(44544);
	core::ptr::copy((v77 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	core::ptr::copy((v75 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	v80 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, a5, a3, a29);
	if ((v80 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v84 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, a5, a3, v80);
			v88 = a1.wrapping_add((((v80.wrapping_mul(v70) as u64)).wrapping_mul(4u64)));
			v91 = a2.wrapping_add(((v80.wrapping_mul(v72) as u64)));
			v97 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v100 = a29.wrapping_sub(v84);
			v102 = ceq_r(a30, splat(0u32 as u32));
			v103 = and_r(v14, v102);
			v104 = any(&v103);
			if v104 {
				'b8: {
					v106 = a27.wrapping_add(0u64);
					v111 = (((v98.wrapping_add((((0u32.wrapping_add(v73) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v112 = (v100 >= v111);
					if v112 {
						v126 = splat(if v112 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v123 = (((v99.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v124 = (v123 != 0u32);
							if v124 {
								v139 = splat(if v124 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v135 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v137 = bsl_r(v103, splat(if ((v135 != 0u32)) { u32::MAX } else { 0 }), splat(if v124 { u32::MAX } else { 0 }));
								v139 = v137;
								break 'b13;
							}
						}
						v140 = bsl_r(v103, v139, splat(if v112 { u32::MAX } else { 0 }));
						v126 = v140;
						break 'b8;
					}
				}
				v127 = v126;
				v128 = bic_r(v103, v127);
				v130 = (words2(bsl_r(v128, splat(0u32 as u32), splat(1u32 as u32)))[first(&v103) & 7] as u32);
				(((v106 as u64)) as *mut u32).write_unaligned(v130);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v117 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v118 = (v117 != 0u32);
		if v118 {
			return ;
		} else {
			'b16: {
				v143 = (cx.fp as u64).wrapping_add(20992);
				core::ptr::copy((v91 as u64) as *const u8, (v143 as u64) as *mut u8, 24);
				v146 = (((v88.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v147 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v74, v146);
				v149 = (((v88.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v150 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v74, v149);
				v151 = (((v143 as u64)) as *const u64).read_unaligned();
				v152 = (v151 as u32);
				v154 = (((v147.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v156 = (((v147.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v154 < v156)) {
					v161 = v154;
					break 'b16;
				} else {
					v161 = v156;
					break 'b16;
				}
			}
			(v163, v164, v165, v166, v167, v168, v169, v170, v171, v172, v173, v174) = (v14, 0u32, splat(v66 as u32), splat(if v60 { u32::MAX } else { 0 }), splat(if v60 { u32::MAX } else { 0 }), splat(v46 as u32), splat(v46 as u32), 4294967295u32, v46, splat(v46 as u32), 0u32, splat(0u32 as u32));
			'l17: loop {
				'b22: {
					v175 = any(&v163);
					if v175 {
						v188 = splat(if ((v164 < v161)) { u32::MAX } else { 0 });
						v189 = and_r(v163, v188);
						v190 = any(&v189);
						if v190 {
							'b27: {
								v193 = add_r(splat(v164 as u32), a30);
								v194 = clt_r(v193, splat(v161 as u32));
								v195 = v194;
								v196 = and_r(v189, v195);
								v197 = any(&v196);
								if v197 {
									v201 = (((v147.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v202 = mul_r(splat(4u32 as u32), v193);
									v207 = ld_u32((0u64.wrapping_add((v201 as u64)).wrapping_add((v147 as u64))) as *const u8, ix_on(v196, v202), 1);
									v208 = bsl_r(v196, v207, v165);
									v210 = bsl_r(v196, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v208.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v194);
									(v213, v214) = (v210, v208);
									break 'b27;
								} else {
									(v213, v214) = (v194, v165);
									break 'b27;
								}
							}
							'b35: {
								v215 = v213;
								v216 = and_r(v189, v215);
								v217 = any(&v216);
								if v217 {
									'b37: {
										v219 = (cx.fp as u64).wrapping_add(21004);
										v220 = (((v219 as u64)) as *const u32).read_unaligned();
										v221 = fla((cx.fp as u64).wrapping_add(24064), 12);
										v222 = fla((cx.fp as u64).wrapping_add(27648), 176);
										cpy(at((cx.fp as u64).wrapping_add(27648), iota(0), 176), [(v74 as u64); 8], &v216, 176);
										if v217 {
											v257 = 0u32;
											'l36: loop {
												v258 = fla((cx.fp as u64).wrapping_add(34560), 32);
												v260 = ((v257 as u64)).wrapping_mul(8u64);
												v261 = add64(v258, splat64(v260 as u64));
												v263 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v216, v147, v193, v220.wrapping_add(v257));
												{ let i = words2(iota(0)); stj_u64(v216, v263, |j| (((cx.fp as u64).wrapping_add(34560).wrapping_add((v260 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
												if v217 {
													v276 = v257.wrapping_add(1u32);
													if v217 {
														if ((v276 < 4u32)) {
															v257 = v276;
															continue 'l36;
														} else {
															break 'b37;
														}
													} else {
														break 'b37;
													}
												} else {
													break 'b37;
												}
											}
										} else {
											break 'b37;
										}
									}
									'b48: {
										v266 = fla((cx.fp as u64).wrapping_add(34560), 32);
										v267 = i3c0d564bffa63a55(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v216, v222, splat(v152 as u32), v266, v221);
										v268 = bsl_r(v216, v267, splat(if false { u32::MAX } else { 0 }));
										v269 = (cx.fp as u64).wrapping_add(21008);
										v270 = (((v269 as u64)) as *const u32).read_unaligned();
										v271 = fla((cx.fp as u64).wrapping_add(24576), 12);
										cpy(at((cx.fp as u64).wrapping_add(27648), iota(0), 176), [(v74 as u64); 8], &v216, 176);
										if v217 {
											v284 = 0u32;
											'l47: loop {
												v286 = ((v284 as u64)).wrapping_mul(8u64);
												v287 = add64(v266, splat64(v286 as u64));
												v289 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v216, v147, v193, v270.wrapping_add(v284));
												{ let i = words2(iota(0)); stj_u64(v216, v289, |j| (((cx.fp as u64).wrapping_add(34560).wrapping_add((v286 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
												if v217 {
													v303 = v284.wrapping_add(1u32);
													if v217 {
														if ((v303 < 4u32)) {
															v284 = v303;
															continue 'l47;
														} else {
															break 'b48;
														}
													} else {
														break 'b48;
													}
												} else {
													break 'b48;
												}
											}
										} else {
											break 'b48;
										}
									}
									'b61: {
										v292 = i3c0d564bffa63a55(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v216, v222, splat(v152 as u32), v266, v271);
										v293 = bsl_r(v216, v292, v166);
										v295 = bsl_r(v216, and_r(v293, v268), splat(if false { u32::MAX } else { 0 }));
										v296 = (cx.fp as u64).wrapping_add(21012);
										v297 = (((v296 as u64)) as *const u32).read_unaligned();
										v298 = fla((cx.fp as u64).wrapping_add(25088), 12);
										cpy(at((cx.fp as u64).wrapping_add(27648), iota(0), 176), [(v74 as u64); 8], &v216, 176);
										if v217 {
											v311 = 0u32;
											'l60: loop {
												v313 = ((v311 as u64)).wrapping_mul(8u64);
												v314 = add64(v266, splat64(v313 as u64));
												v316 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v216, v147, v193, v297.wrapping_add(v311));
												{ let i = words2(iota(0)); stj_u64(v216, v316, |j| (((cx.fp as u64).wrapping_add(34560).wrapping_add((v313 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
												if v217 {
													v326 = v311.wrapping_add(1u32);
													if v217 {
														if ((v326 < 4u32)) {
															v311 = v326;
															continue 'l60;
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
										} else {
											break 'b61;
										}
									}
									v319 = i3c0d564bffa63a55(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v216, v222, splat(v152 as u32), v266, v298);
									v320 = bsl_r(v216, v319, v167);
									v322 = bsl_r(v216, and_r(v320, v295), splat(if false { u32::MAX } else { 0 }));
									(v226, v227, v228) = (v322, v293, v320);
									break 'b35;
								} else {
									(v226, v227, v228) = (splat(if false { u32::MAX } else { 0 }), v166, v167);
									break 'b35;
								}
							}
							'b44: {
								v229 = fla((cx.fp as u64).wrapping_add(26112), 8);
								v230 = v226;
								v231 = and_r(v189, v230);
								v232 = bic_r(v189, v230);
								v234 = bsl_r(v232, splat(0u32 as u32), bsl_r(v231, splat(1u32 as u32), v168));
								v235 = fla((cx.fp as u64).wrapping_add(26368), 8);
								i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v189, v234, a30, a31, a27);
								v237 = fla((cx.fp as u64).wrapping_add(30720), 8);
								cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(30720), &v189, 8);
								cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(26368), &v189, 8);
								v242 = and_r(v213, ceq_r(v226, R([vdupq_n_u32(0); 2])));
								v243 = and_r(v189, v242);
								v244 = bic_r(v189, v242);
								v246 = bsl_r(v244, splat(4294967295u32 as u32), bsl_r(v243, v193, v169));
								v247 = ifeadf9330d32d62f(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v189, v246, a30, a31, a27);
								v249 = splat(if ((v247 < v170)) { u32::MAX } else { 0 });
								v250 = and_r(v189, v249);
								v251 = bic_r(v189, v249);
								v253 = if any(&v251) { v170 } else { (if any(&v250) { v247 } else { v171 }) };
								v254 = if any(&v189) { v253 } else { v170 };
								v255 = any(&v231);
								if v255 {
									v334 = fla((cx.fp as u64).wrapping_add(25096), 12);
									v335 = ld_u32(((cx.fp as u64).wrapping_add(25096)) as *const u8, iota(0), 12);
									v337 = bsl_r(v231, R(core::array::from_fn(|r| vshlq_u32(v335.0[r], vdupq_n_s32(-3)))), v172);
									v340 = v337;
									break 'b44;
								} else {
									v340 = v172;
									break 'b44;
								}
							}
							'b57: {
								v341 = bsl_r(v232, splat(0u32 as u32), v340);
								v342 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v189, v341, a30, a31, a27);
								v344 = if any(&v189) { v173.wrapping_add(v342) } else { v173 };
								if v255 {
									v346 = ld_u32(((cx.fp as u64).wrapping_add(26112)) as *const u8, iota(0), 8);
									v348 = mul_r(splat(8u32 as u32), add_r(v174, v346));
									v351 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v348, splat(0u32 as u32))));
									v353 = add64(splat64(v150 as u64), cat_w(v351, R([vdupq_n_u32(0); 2])));
									v354 = (cx.fp as u64).wrapping_add(21000);
									v355 = (((v354 as u64)) as *const u32).read_unaligned();
									v356 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v231, v147, v193, v355);
									{ let i = words2(v351); stj_u64(v231, v356, |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v361 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v348, splat(1u32 as u32))));
									v363 = add64(splat64(v150 as u64), cat_w(v361, R([vdupq_n_u32(0); 2])));
									v364 = fla((cx.fp as u64).wrapping_add(24064), 12);
									v365 = ld_u32(((cx.fp as u64).wrapping_add(24064)) as *const u8, iota(0), 12);
									{ let i = words2(v361); stj_u64(v231, cat_w(v365, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v370 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v348, splat(2u32 as u32))));
									v372 = add64(splat64(v150 as u64), cat_w(v370, R([vdupq_n_u32(0); 2])));
									v373 = fla((cx.fp as u64).wrapping_add(24576), 12);
									v374 = ld_u32(((cx.fp as u64).wrapping_add(24576)) as *const u8, iota(0), 12);
									{ let i = words2(v370); stj_u64(v231, cat_w(v374, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v379 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v348, splat(3u32 as u32))));
									v381 = add64(splat64(v150 as u64), cat_w(v379, R([vdupq_n_u32(0); 2])));
									v382 = fla((cx.fp as u64).wrapping_add(25088), 12);
									v383 = ld_u32(((cx.fp as u64).wrapping_add(25088)) as *const u8, iota(0), 12);
									{ let i = words2(v379); stj_u64(v231, cat_w(v383, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v388 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v348, splat(4u32 as u32))));
									v390 = add64(splat64(v150 as u64), cat_w(v388, R([vdupq_n_u32(0); 2])));
									v391 = fla((cx.fp as u64).wrapping_add(24068), 12);
									v392 = ld_u32(((cx.fp as u64).wrapping_add(24068)) as *const u8, iota(0), 12);
									{ let i = words2(v388); stj_u64(v231, cat_w(v392, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v397 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v348, splat(5u32 as u32))));
									v399 = add64(splat64(v150 as u64), cat_w(v397, R([vdupq_n_u32(0); 2])));
									v400 = fla((cx.fp as u64).wrapping_add(24072), 12);
									v401 = ld_u32(((cx.fp as u64).wrapping_add(24072)) as *const u8, iota(0), 12);
									{ let i = words2(v397); stj_u64(v231, cat_w(v401, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v406 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v348, splat(6u32 as u32))));
									v408 = add64(splat64(v150 as u64), cat_w(v406, R([vdupq_n_u32(0); 2])));
									v409 = fla((cx.fp as u64).wrapping_add(24580), 12);
									v410 = ld_u32(((cx.fp as u64).wrapping_add(24580)) as *const u8, iota(0), 12);
									{ let i = words2(v406); stj_u64(v231, cat_w(v410, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v415 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v348, splat(7u32 as u32))));
									v417 = add64(splat64(v150 as u64), cat_w(v415, R([vdupq_n_u32(0); 2])));
									v418 = fla((cx.fp as u64).wrapping_add(24584), 12);
									v419 = ld_u32(((cx.fp as u64).wrapping_add(24584)) as *const u8, iota(0), 12);
									{ let i = words2(v415); stj_u64(v231, cat_w(v419, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b57;
								} else {
									break 'b57;
								}
							}
							v424 = fla((cx.fp as u64).wrapping_add(26116), 8);
							v425 = ld_u32(((cx.fp as u64).wrapping_add(26116)) as *const u8, iota(0), 8);
							v427 = bsl_r(v189, add_r(v174, v425), v174);
							if v190 {
								v430 = if any(&v189) { v164.wrapping_add(a31) } else { v164 };
								(v163, v164, v165, v166, v167, v168, v169, v170, v171, v172, v173, v174) = (v189, v430, v214, v227, v228, v234, v246, v254, v253, v341, v344, v427);
								continue 'l17;
							} else {
								(v177, v178, v179) = (v254, v427, v344);
								break 'b22;
							}
						} else {
							(v177, v178, v179) = (v170, v174, v173);
							break 'b22;
						}
					} else {
						(v177, v178, v179) = (v170, v174, v173);
						break 'b22;
					}
				}
				v182 = cne_r(a30, splat(0u32 as u32));
				v183 = and_r(v14, v182);
				v184 = bic_r(v14, v183);
				v185 = any(&v184);
				if v185 {
					'b32: {
						v433 = v150.wrapping_add(336u64);
						v435 = splat(if ((v177 != 4294967295u32)) { u32::MAX } else { 0 });
						v436 = and_r(v184, v435);
						v437 = bic_r(v184, v435);
						v438 = any(&v436);
						if v438 {
							v441 = (cx.fp as u64).wrapping_add(21000);
							v442 = (((v441 as u64)) as *const u32).read_unaligned();
							v443 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v436, v147, v177, v442);
							v446 = v443;
							break 'b32;
						} else {
							v446 = v67;
							break 'b32;
						}
					}
					(((v433 as u64)) as *mut i64).write_unaligned((l64(bsl_w(v437, splat64(((9223372036854775808u64 as i64)) as u64), splat64(v446 as u64)))[last(&v184)] as i64));
					v450 = v150.wrapping_add(320u64);
					v452 = add_r(splat(32u32 as u32), mul_r(splat(64u32 as u32), v178));
					(((v450 as u64)) as *mut u64).write_unaligned((l64(cat_w(v452, R([vdupq_n_u32(0); 2])))[last(&v184)] as u64));
					v455 = v150.wrapping_add(328u64);
					(((v455 as u64)) as *mut u64).write_unaligned((l64(cat_w(v178, R([vdupq_n_u32(0); 2])))[last(&v184)] as u64));
					v458 = v150.wrapping_add(344u64);
					(((v458 as u64)) as *mut u64).write_unaligned(((v179 as u64)));
					(((v99.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned((words2(v452)[last(&v184)] as u32));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `state_has`, called.
pub(super) unsafe fn i8d15d7d8cd68a4df(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v12: R<2>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(13568), 352);
	v7 = fla((cx.fp as u64).wrapping_add(24832), 352);
	iaf3d3258b61a1ebe(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v0, a0, a1, a2, a3);
	v9 = fla((cx.fp as u64).wrapping_add(66048), 352);
	cpyb((cx.fp as u64).wrapping_add(24832), (cx.fp as u64).wrapping_add(66048), &v0, 352);
	cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(24832), &v0, 352);
	v12 = i6ed08076c63edbfe(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v0, v6);
	return cne_r(v12, splat(4294967295u32 as u32));
}

/// `bi_kept`, called.
pub(super) unsafe fn i8d1b3edd2a885f0f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	'b3: {
		v0 = k;
		v5 = (((a1 as u64)) as *const u32).read_unaligned();
		v7 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v8 = ic8ec9a2537188642(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, v5, a2);
		v9 = v8;
		v10 = and_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = ic8ec9a2537188642(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v10, a0, v7, a2);
			v14 = bsl_r(v10, v13, v8);
			v17 = v14;
			break 'b3;
		} else {
			v17 = v8;
			break 'b3;
		}
	}
	return v17;
}

/// `clif_tape_number`, called.
pub(super) unsafe fn i8d56349c448f2c58(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i38b08a62d0677431(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i245928bf0e3beee8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `order_seal`'s chunk of every lane.
pub(super) unsafe fn i8d5ecba09239c4ad(cx: Cx) {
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
	i50ed2de4dbf7cdc3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_head_size_items`'s chunk of every lane.
pub(super) unsafe fn i8d8ce2a76032e2b2(cx: Cx) {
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
	i5a218e0e41060d74(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encsum_items_n`, called.
pub(super) unsafe fn i8dd4c431c52602e8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v15: R<4>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<4>;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	v2 = k;
	v9 = fla((cx.fp as u64).wrapping_add(7424), 208);
	v10 = fla((cx.fp as u64).wrapping_add(14080), 208);
	i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
	v12 = fla((cx.fp as u64).wrapping_add(51712), 208);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(51712), &v2, 208);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v2, 208);
	v15 = fla((cx.fp as u64).wrapping_add(20736), 64);
	v16 = a1.wrapping_add(4u64);
	v17 = (((v16 as u64)) as *const u32).read_unaligned();
	v18 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v17);
	v19 = fla((cx.fp as u64).wrapping_add(7628), 208);
	v20 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
	v21 = fla((cx.fp as u64).wrapping_add(22784), 64);
	if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
	v23 = fla((cx.fp as u64).wrapping_add(35328), 64);
	cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(35328), &v2, 64);
	cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v2, 64);
	v26 = (((v16 as u64)) as *const u32).read_unaligned();
	v27 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v26);
	v28 = fla((cx.fp as u64).wrapping_add(25088), 104);
	v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v31 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v30);
	v32 = fla((cx.fp as u64).wrapping_add(32256), 64);
	cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v2, 64);
	v34 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
	v36 = lda_u32(add64(v34, splat64(4u64 as u64)), v2);
	v37 = fla((cx.fp as u64).wrapping_add(28416), 104);
	i058451c2e0d9d496(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v31, v9, v36);
	v39 = fla((cx.fp as u64).wrapping_add(57856), 104);
	cpyb((cx.fp as u64).wrapping_add(28416), (cx.fp as u64).wrapping_add(57856), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(28416), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v2, 64);
	v43 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
	v45 = lda_u32(add64(v43, splat64(8u64 as u64)), v2);
	v47 = cne_r(v45, splat(0u32 as u32));
	v48 = bic_r(v2, v47);
	v49 = fla((cx.fp as u64).wrapping_add(25188), 104);
	v50 = ld_u32(((cx.fp as u64).wrapping_add(25188)) as *const u8, iota(0), 104);
	v51 = fla((cx.fp as u64).wrapping_add(25184), 104);
	v52 = ld_u32(((cx.fp as u64).wrapping_add(25184)) as *const u8, iota(0), 104);
	return bsl_r(v48, mul_r(mul_r(v50, v52), splat(6u32 as u32)), splat(0u32 as u32));
}

/// `clif_f17_cell`, called.
pub(super) unsafe fn i8e0b99c79f823712(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>, a5: u32, a6: u32, a7: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: u32;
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
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	'b4: {
		v0 = k;
		v12 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(splat(4u32.wrapping_add(a5.wrapping_mul(v19)) as u32), a4), 1u32);
		v24 = lo::<2, 4>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v12 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words2(v39)[first(&v34) & 7] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (words2(a7)[first(&v43) & 7] as u32);
					v45 = i98352dd4217ef328(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v43, a0, a1, a2, a6, v44);
					v46 = bsl_r(v43, v45, v36);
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

/// `wv_xfits`, called.
pub(super) unsafe fn i8ec4e3568cb8bc03(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v21: bool;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v56: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v38: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	v2 = k;
	v9 = 0u32;
	v10 = R([vdupq_n_u32(0); 2]);
	v21 = false;
	v23 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v25 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v27, v28, v29, v30, v31, v32, v33) = (v2, splat(0u32 as u32), splat(v9 as u32), splat(v9 as u32), splat(if v21 { u32::MAX } else { 0 }), v10, splat(if v21 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v34 = any(&v27);
			if v34 {
				v41 = add_r(a1, splat(8u32 as u32));
				v44 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v27, v41), 1);
				v45 = bsl_r(v27, v44, v29);
				v47 = clt_r(v28, v45);
				v48 = and_r(v27, v47);
				v49 = any(&v48);
				if v49 {
					'b9: {
						v56 = bsl_r(v48, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v28)))), v30);
						v58 = add64(splat64(v23 as u64), cat_w(v56, R([vdupq_n_u32(0); 2])));
						v59 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v48, v56), 1);
						v61 = ceq_r(v59, splat(3u32 as u32));
						v62 = and_r(v48, v61);
						v63 = bic_r(v48, v61);
						v64 = any(&v62);
						if v64 {
							v67 = i2df68ebd5b4d992d(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v62, a0, v25, a2, a3, a4, v28);
							v68 = add_r(v56, splat(4u32 as u32));
							v71 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v62, v68), 1);
							v74 = i2df68ebd5b4d992d(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v62, a0, v25, a2, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v71.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v76 = ne64(v67, v74);
							v77 = and_r(v62, v76);
							v78 = bsl_r(v77, splat(if false { u32::MAX } else { 0 }), v31);
							v79 = orr_r(v32, v77);
							(v82, v83) = (v78, v79);
							break 'b9;
						} else {
							(v82, v83) = (v31, v32);
							break 'b9;
						}
					}
					'b14: {
						v84 = any(&v63);
						if v84 {
							'b15: {
								v86 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v63, v56), 1);
								v87 = ceq_r(v86, splat(2u32 as u32));
								v89 = orr_r(v87, ceq_r(v86, splat(4u32 as u32)));
								v92 = bsl_r(v63, orr_r(v89, ceq_r(v86, splat(5u32 as u32))), v33);
								v93 = v92;
								v94 = and_r(v63, v93);
								v95 = any(&v94);
								if v95 {
									v104 = i2df68ebd5b4d992d(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v94, a0, v25, a2, a3, a4, v28);
									v105 = i64c811f7f0517358(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v94, a0, v56);
									v107 = bsl_r(v94, ne64(v104, v105), v92);
									v110 = v107;
									break 'b15;
								} else {
									v110 = v92;
									break 'b15;
								}
							}
							v111 = v110;
							v112 = and_r(v63, v111);
							v113 = bsl_r(v112, splat(if false { u32::MAX } else { 0 }), v82);
							v114 = orr_r(v83, v112);
							(v98, v99, v100) = (v114, v113, v92);
							break 'b14;
						} else {
							(v98, v99, v100) = (v83, v82, v33);
							break 'b14;
						}
					}
					v101 = bic_r(v48, v98);
					v102 = any(&v101);
					if v102 {
						v117 = bsl_r(v101, add_r(v28, splat(1u32 as u32)), v28);
						(v27, v28, v29, v30, v31, v32, v33) = (v101, v117, v45, v56, v99, v98, v100);
						continue 'l1;
					} else {
						(v36, v37) = (v98, v99);
						break 'b6;
					}
				} else {
					(v36, v37) = (v32, v31);
					break 'b6;
				}
			} else {
				(v36, v37) = (v32, v31);
				break 'b6;
			}
		}
		v38 = bic_r(v2, v36);
		return bsl_r(v38, splat(if true { u32::MAX } else { 0 }), v37);
	}
}

/// `same_key`, called.
pub(super) unsafe fn i8ef30a5d0fb82274(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v13: bool;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v29: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v59: R<2>;
	'b4: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = false;
		v14 = (l64(a0)[first(&v3) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			(v25, v26, v27, v28) = (v3, splat(0u32 as u32), splat(if v13 { u32::MAX } else { 0 }), v9);
			'l3: loop {
				'b9: {
					v29 = any(&v25);
					if v29 {
						v37 = clt_r(v26, a2);
						v38 = and_r(v25, v37);
						v39 = any(&v38);
						if v39 {
							v46 = and_r((lo::<2, 4>(shrv64(a1, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v26), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32));
							v47 = icba4bc24b1157438(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v38, a0, a3, v46);
							v48 = icba4bc24b1157438(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v38, a0, a4, v46);
							v50 = ne64(v47, v48);
							v51 = and_r(v38, v50);
							v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v27);
							v53 = orr_r(v28, v51);
							v54 = bic_r(v38, v53);
							v55 = any(&v54);
							if v55 {
								v59 = bsl_r(v54, add_r(v26, splat(1u32 as u32)), v26);
								(v25, v26, v27, v28) = (v54, v59, v52, v53);
								continue 'l3;
							} else {
								(v31, v32) = (v53, v52);
								break 'b9;
							}
						} else {
							(v31, v32) = (v28, v27);
							break 'b9;
						}
					} else {
						(v31, v32) = (v28, v27);
						break 'b9;
					}
				}
				v33 = bic_r(v3, v31);
				v34 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v32);
				v23 = v34;
				break 'b4;
			}
		} else {
			v21 = i7f46810652c43bf9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v14, a1, a2, a3, a4);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `span_set`, called.
pub(super) unsafe fn i8f04f6fd7a8904ad(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32, a4: u32) {
	let mut v0: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: R<2>;
	let mut v20: R<4>;
	let mut v21: i64;
	let mut v23: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 2])), splat64(v13 as u64));
			v21 = (a4 as i64);
			v23 = lo::<2, 4>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words2(v25)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `probe_order`, called.
pub(super) unsafe fn i8f76a4726554d5d9(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v6: R<2>;
	let mut v12: R<2>;
	let mut v29: u64;
	let mut v30: i64;
	let mut v34: u32;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v48: i64;
	let mut v51: i32;
	let mut v61: i64;
	let mut v64: i32;
	let mut v68: u32;
	let mut v69: bool;
	let mut v72: u32;
	let mut v73: u32;
	let mut v93: i64;
	let mut v94: i64;
	let mut v95: bool;
	let mut v98: bool;
	let mut v75: u32;
	let mut v76: u32;
	let mut v80: u32;
	let mut v165: u32;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v83: u32;
	let mut v87: u32;
	let mut v311: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v88: bool;
	let mut v172: u64;
	let mut v173: u32;
	let mut v180: u64;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v102: bool;
	let mut v129: i64;
	let mut v130: i64;
	let mut v131: bool;
	let mut v134: bool;
	let mut v174: i64;
	let mut v177: u64;
	let mut v178: bool;
	let mut v183: i64;
	let mut v186: i32;
	let mut v190: u32;
	let mut v192: u32;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v320: R<2>;
	let mut v322: u32;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v335: bool;
	let mut v109: i64;
	let mut v110: i64;
	let mut v111: bool;
	let mut v114: bool;
	let mut v196: u32;
	let mut v208: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v118: u32;
	let mut v122: u32;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v210: R<2>;
	let mut v349: u32;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v355: R<2>;
	let mut v119: u32;
	let mut v120: bool;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v138: bool;
	let mut v154: u32;
	let mut v157: u32;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v254: R<2>;
	let mut v361: R<2>;
	let mut v145: i64;
	let mut v146: i64;
	let mut v147: bool;
	let mut v150: bool;
	let mut v158: u32;
	let mut v159: u32;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v262: bool;
	let mut v247: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v280: R<2>;
	let mut v285: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v305: R<2>;
	'b5: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (a1 as i64);
		v34 = (v30.wrapping_sub(((v29 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
		v35 = v34.wrapping_add(40u32);
		v39 = (((v29.wrapping_add(((v35.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = v34.wrapping_add(56u32);
		v44 = (((v29.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v45 = a0.wrapping_add(336u64);
		v48 = (((v35 & ((!3u32)))) as i64);
		v51 = (((v29.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(((v48.wrapping_add((((v51 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
		if ((v44 != 0u32)) {
			'b6: {
				v61 = (((v40 & ((!7u32)))) as i64);
				v64 = (((v29.wrapping_add(((v40 as u64))) as u64)) as *const i32).read_unaligned();
				v68 = (v61.wrapping_add((((v64 as i64)).wrapping_mul((8i64 as i64)))) as u32);
				v69 = (0u32 < v44);
				if v69 {
					v93 = (((v29.wrapping_add(((v68.wrapping_add(0u32) as u64))) as u64)) as *const i64).read_unaligned();
					v94 = ib977e51696da9d32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
					v95 = (v93 < v94);
					v98 = v95;
					break 'b6;
				} else {
					v98 = v69;
					break 'b6;
				}
			}
			'b15: {
				if v98 {
					v83 = 0u32;
					'l14: loop {
						v84 = v83.wrapping_add(1u32);
						v85 = any(&v6);
						if v85 {
							'b37: {
								v102 = (v84 < v44);
								if v102 {
									v109 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v84)) as u64))) as u64)) as *const i64).read_unaligned();
									v110 = ib977e51696da9d32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
									v111 = (v109 < v110);
									v114 = v111;
									break 'b37;
								} else {
									v114 = v102;
									break 'b37;
								}
							}
							if v114 {
								v83 = v84;
								continue 'l14;
							} else {
								v87 = v84;
								break 'b15;
							}
						} else {
							v87 = v84;
							break 'b15;
						}
					}
				} else {
					v87 = 0u32;
					break 'b15;
				}
			}
			'b31: {
				v88 = (v87 < v44);
				if v88 {
					v129 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v87)) as u64))) as u64)) as *const i64).read_unaligned();
					v130 = ib977e51696da9d32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
					v131 = (v129 == v130);
					v134 = v131;
					break 'b31;
				} else {
					v134 = v88;
					break 'b31;
				}
			}
			'b50: {
				if v134 {
					v118 = v87;
					'l49: loop {
						v119 = v118.wrapping_add(1u32);
						v120 = any(&v6);
						if v120 {
							'b73: {
								v138 = (v119 < v44);
								if v138 {
									v145 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const i64).read_unaligned();
									v146 = ib977e51696da9d32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
									v147 = (v145 == v146);
									v150 = v147;
									break 'b73;
								} else {
									v150 = v138;
									break 'b73;
								}
							}
							if v150 {
								v118 = v119;
								continue 'l49;
							} else {
								v122 = v119;
								break 'b50;
							}
						} else {
							v122 = v119;
							break 'b50;
						}
					}
				} else {
					v122 = v87;
					break 'b50;
				}
			}
			'b69: {
				if ((v87 > 0u32)) {
					v154 = v87.wrapping_sub(1u32);
					v157 = v154;
					break 'b69;
				} else {
					v157 = 0u32;
					break 'b69;
				}
			}
			v158 = v157.wrapping_mul(64u32);
			v159 = v122.wrapping_mul(64u32);
			if ((v159 < v39)) {
				(v72, v73) = (v159, v158);
				break 'b5;
			} else {
				(v72, v73) = (v39, v158);
				break 'b5;
			}
		} else {
			(v72, v73) = (v39, 0u32);
			break 'b5;
		}
	}
	'b13: {
		v75 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v76 = v34.wrapping_add(72u32);
		v80 = (((v29.wrapping_add(((v76.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v80 != 0u32)) {
			v165 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
			if ((v165 >= v75)) {
				'b25: {
					if ((0u32 < v75)) {
						(v172, v173) = (2685821657736338717u64, 0u32);
						'l24: loop {
							v174 = ib977e51696da9d32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, v173);
							v177 = ((v172 ^ ((v174 as u64)))).wrapping_mul(15485907386658061715u64);
							v178 = any(&v6);
							if v178 {
								v196 = v173.wrapping_add(1u32);
								if v178 {
									if ((v196 < v75)) {
										(v172, v173) = (v177, v196);
										continue 'l24;
									} else {
										v180 = v177;
										break 'b25;
									}
								} else {
									v180 = v177;
									break 'b25;
								}
							} else {
								v180 = v177;
								break 'b25;
							}
						}
					} else {
						v180 = 2685821657736338717u64;
						break 'b25;
					}
				}
				v183 = (((v76 & ((!0u32)))) as i64);
				v186 = (((v29.wrapping_add(((v76 as u64))) as u64)) as *const i32).read_unaligned();
				v190 = (v183.wrapping_add((((v186 as i64)).wrapping_mul((1i64 as i64)))) as u32);
				v192 = (v180.wrapping_shr(56u64 as u32) as u32);
				(v204, v205, v206, v207) = (v6, splat(v73 as u32), splat(v72 as u32), v12);
				'l34: loop {
					'b55: {
						v208 = any(&v204);
						if v208 {
							v217 = clt_r(v205, splat(v72 as u32));
							v218 = and_r(v204, v217);
							v219 = any(&v218);
							if v219 {
								'b70: {
									v222 = add_r(splat(v190 as u32), v205);
									v225 = ld_u8((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v218, v222), 1);
									v227 = ceq_r(v225, splat(v192 as u32));
									v228 = v227;
									v229 = and_r(v218, v228);
									v230 = any(&v229);
									if v230 {
										v233 = id0735d6c8ecf7dd5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v229, a0, v205, v75);
										v235 = bsl_r(v229, ceq_r(v233, splat((0i64 as i32) as u32)), v227);
										v238 = v235;
										break 'b70;
									} else {
										v238 = v227;
										break 'b70;
									}
								}
								v239 = v238;
								v240 = and_r(v218, v239);
								v241 = bsl_r(v240, v205, v206);
								v242 = orr_r(v207, v240);
								v243 = bic_r(v218, v242);
								v244 = any(&v243);
								if v244 {
									v247 = bsl_r(v243, add_r(v205, splat(1u32 as u32)), v205);
									(v204, v205, v206, v207) = (v243, v247, v241, v242);
									continue 'l34;
								} else {
									v210 = v241;
									break 'b55;
								}
							} else {
								v210 = v206;
								break 'b55;
							}
						} else {
							v210 = v206;
							break 'b55;
						}
					}
					'b72: {
						v212 = clt_r(v210, splat(v72 as u32));
						v213 = and_r(v6, v212);
						v214 = any(&v213);
						if v214 {
							v250 = add_r(v210, splat(1u32 as u32));
							v251 = bsl_r(v213, v250, v210);
							(v260, v261) = (v213, v251);
							'l71: loop {
								'b84: {
									v262 = any(&v260);
									if v262 {
										v264 = clt_r(v261, splat(v72 as u32));
										v265 = v264;
										v266 = and_r(v260, v265);
										v267 = add_r(splat(v190 as u32), v261);
										v270 = ld_u8(base_on(&v266, 0u64.wrapping_add((v29 as u64))), ix_on(v266, v267), 1);
										v274 = and_r(v264, ceq_r(v270, splat(v192 as u32)));
										v275 = and_r(v260, v274);
										v276 = any(&v275);
										if v276 {
											v280 = bsl_r(v275, add_r(v261, splat(1u32 as u32)), v261);
											(v260, v261) = (v275, v280);
											continue 'l71;
										} else {
											(v283, v284) = (v213, v261);
											break 'b84;
										}
									} else {
										(v283, v284) = (v213, v261);
										break 'b84;
									}
								}
								'l84: loop {
									v285 = any(&v283);
									if v285 {
										'b89: {
											v287 = cgt_r(v284, v250);
											v288 = v287;
											v289 = and_r(v283, v288);
											v290 = any(&v289);
											if v290 {
												v294 = id0735d6c8ecf7dd5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v289, a0, sub_r(v284, splat(1u32 as u32)), v75);
												v296 = bsl_r(v289, cne_r(v294, splat((0i64 as i32) as u32)), v287);
												v299 = v296;
												break 'b89;
											} else {
												v299 = v287;
												break 'b89;
											}
										}
										v300 = v299;
										v301 = and_r(v283, v300);
										v302 = any(&v301);
										if v302 {
											v305 = bsl_r(v301, sub_r(v284, splat(1u32 as u32)), v284);
											(v283, v284) = (v301, v305);
											continue 'l84;
										} else {
											v254 = v284;
											break 'b72;
										}
									} else {
										v254 = v284;
										break 'b72;
									}
								}
							}
						} else {
							v254 = v210;
							break 'b72;
						}
					}
					(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words2(v210)[last(&v6)] as u32));
					(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words2(v254)[last(&v6)] as u32));
					return ;
				}
			} else {
				(v308, v309, v310) = (v6, splat(v73 as u32), splat(v72 as u32));
				break 'b13;
			}
		} else {
			(v308, v309, v310) = (v6, splat(v73 as u32), splat(v72 as u32));
			break 'b13;
		}
	}
	'l13: loop {
		'b28: {
			v311 = any(&v308);
			if v311 {
				v314 = clt_r(v309, v310);
				v315 = and_r(v308, v314);
				v316 = any(&v315);
				if v316 {
					v320 = R(core::array::from_fn(|r| vshlq_u32(add_r(v309, v310).0[r], vdupq_n_s32(-1))));
					v322 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
					v323 = id0735d6c8ecf7dd5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v315, a0, v320, v322);
					v325 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v323.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v326 = and_r(v315, v325);
					v327 = bic_r(v315, v325);
					v329 = bsl_r(v326, add_r(v320, splat(1u32 as u32)), v309);
					v330 = bsl_r(v327, v320, v310);
					(v308, v309, v310) = (v315, v329, v330);
					continue 'l13;
				} else {
					(v333, v334) = (v6, v309);
					break 'b28;
				}
			} else {
				(v333, v334) = (v6, v309);
				break 'b28;
			}
		}
		'l28: loop {
			'b46: {
				v335 = any(&v333);
				if v335 {
					'b56: {
						v342 = clt_r(v334, splat(v39 as u32));
						v343 = v342;
						v344 = and_r(v333, v343);
						v345 = any(&v344);
						if v345 {
							v349 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
							v350 = id0735d6c8ecf7dd5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v344, a0, v334, v349);
							v352 = bsl_r(v344, ceq_r(v350, splat((0i64 as i32) as u32)), v342);
							v355 = v352;
							break 'b56;
						} else {
							v355 = v342;
							break 'b56;
						}
					}
					v356 = v355;
					v357 = and_r(v333, v356);
					v358 = any(&v357);
					if v358 {
						v361 = bsl_r(v357, add_r(v334, splat(1u32 as u32)), v334);
						(v333, v334) = (v357, v361);
						continue 'l28;
					} else {
						break 'b46;
					}
				} else {
					break 'b46;
				}
			}
			(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words2(v309)[last(&v6)] as u32));
			(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words2(v334)[last(&v6)] as u32));
			return ;
		}
	}
}

/// `merge_encruns_items`'s chunk of every lane.
pub(super) unsafe fn i8fd7da59203c5d0c(cx: Cx) {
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
	ia5a398b3786ef079(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f17_end_stated`, called.
pub(super) unsafe fn i903140498313671d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v25: R<2>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 7] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i7085633ccdd78ff3(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = i9df91eb6c36c8650(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v23 = add_r(v21, v22);
			v27 = v23;
			break 'b3;
		} else {
			v25 = i70bde7ef4533654c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `perm_span`, called.
pub(super) unsafe fn i903bf9093b364dd2(cx: Cx, k: R<2>, a0: u64, a1: i64) {
	let mut v2: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v41: R<4>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = a0.wrapping_add(72u64);
		v9 = i24be804cbb05f159(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = clt_r(v9, splat(v16 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i0e9ed240d766e15b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, splat64(a1 as u64)), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i0e9ed240d766e15b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = i0e9ed240d766e15b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `chains_names_inner`, called.
pub(super) unsafe fn i9089c47dba86fa57(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v24: R<2>;
	let mut v53: u32;
	let mut v68: u32;
	let mut v69: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v76: u32;
	let mut v80: u32;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v95: R<2>;
	let mut v100: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: u32;
	let mut v151: u64;
	let mut v153: u64;
	let mut v158: R<2>;
	let mut v159: u32;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v163: u32;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v169: R<4>;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v177: u64;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v189: u32;
	let mut v197: u32;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v238: R<4>;
	let mut v247: u64;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v257: R<2>;
	let mut v262: R<2>;
	let mut v260: R<2>;
	let mut v271: u32;
	let mut v263: R<4>;
	let mut v265: R<4>;
	let mut v268: R<4>;
	let mut v269: R<2>;
	v24 = k;
	v53 = 0u32;
	v68 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v69 = (((a3 as u64)) as *const u32).read_unaligned();
	v70 = (cx.fp as u64).wrapping_add(7936);
	v71 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v73 = (cx.fp as u64).wrapping_add(40960);
	core::ptr::copy((v73 as u64) as *const u8, (v71 as u64) as *mut u8, 176);
	core::ptr::copy((v71 as u64) as *const u8, (v70 as u64) as *mut u8, 176);
	v76 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a5, a3, a27);
	if ((v76 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v80 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a5, a3, v76);
			v84 = a1.wrapping_add((((v76.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
			v90 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v95 = add_r(splat(a27.wrapping_sub(v80).wrapping_mul(8u32) as u32), a28);
			v100 = (((v91.wrapping_add((((0u32.wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v95, splat(v100 as u32));
			v102 = v101;
			v103 = bic_r(v24, v102);
			v104 = any(&v103);
			if v104 {
				'b8: {
					v107 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v108 = (v107 != 0u32);
					if v108 {
						v123 = splat(if v108 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v121 = bsl_r(v103, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
						v123 = v121;
						break 'b8;
					}
				}
				v124 = bsl_r(v103, v123, v101);
				v111 = v124;
				break 'b7;
			} else {
				v111 = v101;
				break 'b7;
			}
		}
		v112 = v111;
		v113 = and_r(v24, v112);
		v114 = bic_r(v24, v113);
		v115 = any(&v114);
		if v115 {
			v127 = cne_r(v95, splat(0u32 as u32));
			v128 = and_r(v114, v127);
			v129 = orr_r(v113, v128);
			v130 = bic_r(v114, v129);
			v131 = any(&v130);
			if v131 {
				'b16: {
					v135 = (((v84.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v136 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v130, v70, v135);
					v138 = (((v84.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v130, v70, v138);
					v140 = (cx.fp as u64).wrapping_add(20480);
					v142 = (((v84.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v143 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v130, v70, v142);
					v144 = (cx.fp as u64).wrapping_add(24320);
					core::ptr::write_bytes((v144 as u64) as *mut u8, 0, 16);
					(((v144 as u64)) as *mut u64).write_unaligned(v143);
					v147 = (cx.fp as u64).wrapping_add(24328);
					v149 = (((v143.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					(((v147 as u64)) as *mut u32).write_unaligned(v149);
					v151 = (cx.fp as u64).wrapping_add(25088);
					core::ptr::copy((v144 as u64) as *const u8, (v151 as u64) as *mut u8, 16);
					v153 = (cx.fp as u64).wrapping_add(20992);
					core::ptr::copy((v151 as u64) as *const u8, (v153 as u64) as *mut u8, 16);
					core::ptr::copy((v153 as u64) as *const u8, (v140 as u64) as *mut u8, 16);
					if v131 {
						(v158, v159, v160) = (splat(v53 as u32), 0u32, splat(v53 as u32));
						'l15: loop {
							v161 = fla((cx.fp as u64).wrapping_add(21760), 24);
							v163 = (((v139.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
							v164 = bsl_r(v130, splat(v163 as u32), v158);
							v166 = add_r(sub_r(v164, splat(24u32 as u32)), splat(v159 as u32));
							v167 = fla((cx.fp as u64).wrapping_add(22528), 24);
							i9cf0d7b4b7a4e42e(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v130, v139, v166);
							v169 = fla((cx.fp as u64).wrapping_add(26624), 24);
							cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(26624), &v130, 24);
							cpyb((cx.fp as u64).wrapping_add(21760), (cx.fp as u64).wrapping_add(22528), &v130, 24);
							v172 = i66d832fc927040ed(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v130, v161);
							v173 = i18beaed0f1209355(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v130, splat64(v140 as u64), v161, v172);
							v177 = v136.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v159)) as u64)));
							v179 = ceq_r(v173, splat(4294967295u32 as u32));
							v180 = and_r(v130, v179);
							v181 = bic_r(v130, v179);
							v183 = bsl_r(v181, v173, bsl_r(v180, splat(0u32 as u32), v160));
							(((v177 as u64)) as *mut u32).write_unaligned((words2(v183)[last(&v130)] as u32));
							if v131 {
								v189 = v159.wrapping_add(1u32);
								if v131 {
									if ((v189 < 24u32)) {
										(v158, v159, v160) = (v164, v189, v183);
										continue 'l15;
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
				}
				'b24: {
					if v131 {
						(v197, v198, v199) = (0u32, splat(v53 as u32), splat(v53 as u32));
						'l23: loop {
							'b31: {
								if ((v197 != 0u32)) {
									if ((v197 != 111u32)) {
										'b36: {
											v238 = fla((cx.fp as u64).wrapping_add(22016), 24);
											if ((v197 < 111u32)) {
												v257 = bsl_r(v130, splat(v197.wrapping_sub(1u32) as u32), v198);
												v262 = v257;
												break 'b36;
											} else {
												v260 = bsl_r(v130, splat(v197.wrapping_sub(2u32) as u32), v198);
												v262 = v260;
												break 'b36;
											}
										}
										v263 = fla((cx.fp as u64).wrapping_add(22784), 24);
										i9cf0d7b4b7a4e42e(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v130, v139, v262);
										v265 = fla((cx.fp as u64).wrapping_add(26624), 24);
										cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(26624), &v130, 24);
										cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(22784), &v130, 24);
										v268 = i66d832fc927040ed(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v130, v238);
										v269 = i18beaed0f1209355(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v130, splat64(v140 as u64), v238, v268);
										(v242, v243) = (v269, v262);
										break 'b31;
									} else {
										(v242, v243) = (splat(4294967295u32 as u32), v198);
										break 'b31;
									}
								} else {
									(v242, v243) = (splat(4294967295u32 as u32), v198);
									break 'b31;
								}
							}
							v247 = v136.wrapping_add(((576u32.wrapping_add(4u32.wrapping_mul(v197)) as u64)));
							v249 = ceq_r(v242, splat(4294967295u32 as u32));
							v250 = and_r(v130, v249);
							v251 = bic_r(v130, v249);
							v253 = bsl_r(v251, v242, bsl_r(v250, splat(0u32 as u32), v199));
							(((v247 as u64)) as *mut u32).write_unaligned((words2(v253)[last(&v130)] as u32));
							if v131 {
								v271 = v197.wrapping_add(1u32);
								if v131 {
									if ((v271 < 156u32)) {
										(v197, v198, v199) = (v271, v243, v253);
										continue 'l23;
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						}
					} else {
						break 'b24;
					}
				}
				(((v136.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned(0u32);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `probe_of_key`, called.
pub(super) unsafe fn i90a5735ba76d3605(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>) {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<4>;
	let mut v14: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v16: R<4>;
	let mut v30: R<4>;
	let mut v35: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v39: R<2>;
	v1 = k;
	(v11, v12, v13) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v25 = clt_r(v12, a4);
				v26 = and_r(v11, v25);
				v27 = any(&v26);
				if v27 {
					v30 = cat_w(v12, R([vdupq_n_u32(0); 2]));
					v35 = bsl_w(v26, orr_r(v13, shlv64(v30, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v12), R([vdupq_n_u32(0); 2]))), splat(63)))), v13);
					if v27 {
						v39 = bsl_r(v26, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v26, v39, v35);
						continue 'l1;
					} else {
						v16 = v35;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		v17 = fla((cx.fp as u64).wrapping_add(6912), 352);
		ie0404b981a7b6f17(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, a0, a1, a2, a3, v16, a4);
		v19 = fla((cx.fp as u64).wrapping_add(59392), 352);
		cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(59392), &v1, 352);
		v21 = fla((cx.fp as u64).wrapping_add(18432), 352);
		cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(6912), &v1, 352);
		return ;
	}
}

/// `sk_clear`, called.
pub(super) unsafe fn i90c0073134bfc289(cx: Cx, k: R<2>, a0: u64) {
	let mut v2: R<2>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: bool;
	let mut v26: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v41: u32;
	v2 = k;
	(((a0 as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(0u64);
	v19 = 0u32;
	'l1: loop {
		'b6: {
			v20 = a0.wrapping_add(80u64);
			(((v20.wrapping_add(((v19 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
			v24 = any(&v2);
			if v24 {
				v26 = v19.wrapping_add(1u32);
				if v24 {
					if ((v26 < 256u32)) {
						v19 = v26;
						continue 'l1;
					} else {
						v34 = 0u32;
						break 'b6;
					}
				} else {
					v34 = 0u32;
					break 'b6;
				}
			} else {
				v34 = 0u32;
				break 'b6;
			}
		}
		'l6: loop {
			v35 = a0.wrapping_add(336u64);
			(((v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64))) as u64)) as *mut i32).write_unaligned((0i64 as i32));
			if v24 {
				v41 = v34.wrapping_add(1u32);
				if v24 {
					if ((v41 < 256u32)) {
						v34 = v41;
						continue 'l6;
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

/// `scan_gather`, called.
pub(super) unsafe fn i9130c5b1e86d4d06(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: R<2>, a4: u32, a5: u64, a6: R<2>, a7: u32, a8: u64) -> u64 {
	let mut v2: R<2>;
	let mut v13: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v27: u64;
	let mut v28: u32;
	let mut v35: u32;
	let mut v37: bool;
	let mut v58: bool;
	let mut v61: bool;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v50: u32;
	let mut v51: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v54: u64;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v97: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: u32;
	let mut v113: u32;
	let mut v110: u32;
	let mut v121: u32;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v139: u32;
	let mut v141: bool;
	let mut v143: bool;
	let mut v146: bool;
	let mut v149: bool;
	'b3: {
		v2 = k;
		v13 = 0u32;
		v18 = ceq_r(a6, splat(0u32 as u32));
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			(((a8.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a4);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v27 = a8.wrapping_add(0u64);
		v28 = (((v27 as u64)) as *const u32).read_unaligned();
		if v20 {
			(((v27 as u64)) as *mut u32).write_unaligned((words2(a3)[last(&v19)] as u32));
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v35 = (((v27 as u64)) as *const u32).read_unaligned();
		v37 = (0u32 < a7);
		if v37 {
			v58 = (v28 < v35);
			v61 = v58;
			break 'b9;
		} else {
			v61 = v37;
			break 'b9;
		}
	}
	'b13: {
		if v61 {
			(v39, v40, v41, v42, v43) = (v28, splat(v13 as u32), 0u32, splat(v13 as u32), splat(v13 as u32));
			'l12: loop {
				'b16: {
					v44 = add_r(splat(v39 as u32), a6);
					v45 = clt_r(v44, a3);
					v46 = v45;
					v47 = and_r(v2, v46);
					v48 = any(&v47);
					if v48 {
						v65 = i07f794f830b585fc(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v47, a0, a1, a2, v44);
						v66 = bsl_r(v47, v65, v45);
						v69 = v66;
						break 'b16;
					} else {
						v69 = v45;
						break 'b16;
					}
				}
				'b19: {
					v70 = fla((cx.fp as u64).wrapping_add(3584), 8);
					v71 = v69;
					v72 = and_r(v2, v71);
					v73 = bic_r(v2, v71);
					v75 = bsl_r(v73, splat(0u32 as u32), bsl_r(v72, splat(1u32 as u32), v40));
					v76 = fla((cx.fp as u64).wrapping_add(3840), 8);
					i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v75, a6, a7, a8);
					v78 = fla((cx.fp as u64).wrapping_add(8192), 8);
					cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(8192), &v2, 8);
					cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(3840), &v2, 8);
					v81 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v85 = and_r(v69, clt_r(add_r(splat(v41 as u32), v81), splat(a7 as u32)));
					v86 = and_r(v2, v85);
					v87 = any(&v86);
					if v87 {
						v89 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
						v90 = add_r(splat(v41 as u32), v89);
						{ let i = words2(v90); stj_u32(v86, v44, |j| ((0u64.wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b22: {
					v97 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v101 = and_r(v69, cge_r(add_r(splat(v41 as u32), v97), splat(a7 as u32)));
					v102 = and_r(v2, v101);
					v103 = bic_r(v2, v101);
					v105 = bsl_r(v103, splat(4294967295u32 as u32), bsl_r(v102, v44, v42));
					v106 = ifeadf9330d32d62f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v105, a6, a7, a8);
					if ((v106 != 4294967295u32)) {
						v113 = v106;
						break 'b22;
					} else {
						v110 = v39.wrapping_add(a7);
						if ((v110 < v35)) {
							v113 = v110;
							break 'b22;
						} else {
							v113 = v35;
							break 'b22;
						}
					}
				}
				'b27: {
					if v20 {
						(((v27 as u64)) as *mut u32).write_unaligned(v113);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v121 = (((v27 as u64)) as *const u32).read_unaligned();
					v123 = fla((cx.fp as u64).wrapping_add(3588), 8);
					v124 = ld_u32(((cx.fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v127 = clt_r(add_r(splat(v41 as u32), v124), splat(a7 as u32));
					v128 = and_r(v2, v127);
					v129 = bic_r(v2, v127);
					v130 = ld_u32(((cx.fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v133 = bsl_r(v129, splat(a7 as u32), bsl_r(v128, add_r(splat(v41 as u32), v130), v43));
					if v20 {
						(((v27 as u64)) as *mut u32).write_unaligned((words2(v133)[last(&v19)] as u32));
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v139 = (((v27 as u64)) as *const u32).read_unaligned();
				v141 = any(&v2);
				if v141 {
					'b35: {
						v143 = (v139 < a7);
						if v143 {
							v146 = (v121 < v35);
							v149 = v146;
							break 'b35;
						} else {
							v149 = v143;
							break 'b35;
						}
					}
					if v149 {
						(v39, v40, v41, v42, v43) = (v121, v75, v139, v105, v133);
						continue 'l12;
					} else {
						(v50, v51) = (v121, v139);
						break 'b13;
					}
				} else {
					(v50, v51) = (v121, v139);
					break 'b13;
				}
			}
		} else {
			(v50, v51) = (v28, 0u32);
			break 'b13;
		}
	}
	v54 = ((v50 as u64)).wrapping_shl(32u64 as u32);
	return ((v54 | ((v51 as u64))));
}

/// `span_set`, called.
pub(super) unsafe fn i9138ecd1836eb6b6(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v0: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: i32;
	let mut v20: i64;
	let mut v23: i32;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = (0i64 as i32);
			break 'b3;
		} else {
			v20 = ((a2 as i64)).wrapping_sub(v13);
			v23 = (v20.checked_div(((a4 as i64))).unwrap_or(0) as i32);
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned(v25);
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `wv_parent`, called.
pub(super) unsafe fn i91666a92c9481188(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v22: R<2>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v12 = add64(a0, splat64(8u64 as u64));
			v13 = lda_u64(v12, v0);
			v14 = add64(a0, splat64(32u64 as u64));
			v15 = lda_u64(v12, v0);
			v16 = icfa5c42ce890afbb(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v13, v14, v15, a1);
			v18 = ceq_r(v16, splat(4294967295u32 as u32));
			v19 = bic_r(v0, v18);
			v20 = bsl_r(v19, v16, splat(4294967295u32 as u32));
			v24 = v20;
			break 'b3;
		} else {
			v22 = icaea6f41b7db0cc6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v24 = v22;
			break 'b3;
		}
	}
	return v24;
}

