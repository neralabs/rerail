//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `semi_group`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8d6ca843092977d1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<2>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<2>;
	let mut v23: u32;
	let mut v29: i32;
	let mut v35: u64;
	let mut v37: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v57: bool;
	let mut v59: bool;
	let mut v62: bool;
	let mut v66: u32;
	let mut v67: bool;
	let mut v63: bool;
	let mut v69: u32;
	let mut v70: bool;
	let mut v73: bool;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<4>;
	let mut v79: u64;
	let mut v82: u32;
	let mut v84: bool;
	let mut v85: u64;
	let mut v88: R<4>;
	let mut v89: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v100: bool;
	let mut v104: bool;
	let mut v109: u32;
	let mut v113: bool;
	let mut v115: bool;
	let mut v118: bool;
	let mut v120: i32;
	let mut v121: u32;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v161: bool;
	let mut v141: R<4>;
	let mut v533: u64;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v179: u32;
	let mut v180: R<4>;
	let mut v534: u64;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v165: u32;
	let mut v166: u32;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v154: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v215: u64;
	let mut v198: u32;
	let mut v227: u32;
	let mut v230: u32;
	let mut v220: u32;
	let mut v221: R<4>;
	let mut v223: u32;
	let mut v200: R<2>;
	let mut v212: R<2>;
	let mut v232: u64;
	let mut v240: u32;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v203: u32;
	let mut v205: u32;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v234: u32;
	let mut v237: u32;
	let mut v243: R<2>;
	let mut v244: R<4>;
	let mut v535: u64;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v371: u32;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v396: R<2>;
	let mut v262: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v375: R<4>;
	let mut v536: u64;
	let mut v377: R<4>;
	let mut v379: u32;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v386: u32;
	let mut v387: bool;
	let mut v388: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v394: R<2>;
	let mut v398: u32;
	let mut v399: R<2>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v407: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: u64;
	let mut v279: u64;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: u64;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v414: u32;
	let mut v416: u32;
	let mut v417: R<4>;
	let mut v419: R<2>;
	let mut v422: R<2>;
	let mut v325: u64;
	let mut v326: u32;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v424: R<2>;
	let mut v302: u32;
	let mut v311: R<2>;
	let mut v312: R<4>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v316: u64;
	let mut v341: R<4>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v346: u32;
	let mut v347: R<4>;
	let mut v349: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v303: R<2>;
	let mut v304: R<4>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<4>;
	let mut v355: R<4>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<4>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: u64;
	let mut v435: u64;
	let mut v438: R<2>;
	let mut v439: u64;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: u64;
	let mut v332: u32;
	let mut v363: u32;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v456: R<2>;
	let mut v335: u32;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: bool;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<4>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<4>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v479: u64;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v495: u32;
	let mut v497: u32;
	let mut v498: R<4>;
	let mut v515: u64;
	let mut v502: R<4>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<4>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<4>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v516: R<2>;
	let mut v517: R<4>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<4>;
	let mut v521: R<2>;
	let mut v523: R<2>;
	let mut v525: u32;
	'b5: {
		v3 = k;
		v23 = 0u32;
		v29 = 0i32;
		v35 = (fp as u64).wrapping_add(7936);
		core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 8);
		v37 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v35 as u64)) as *mut u32).write_unaligned(((v37 as u32)));
		v40 = (fp as u64).wrapping_add(7940);
		v42 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v40 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		v45 = (fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v45 as u64) as *mut u8, 0, 8);
		v48 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(((v48 as u32)));
		v51 = (fp as u64).wrapping_add(8452);
		v53 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v51 as u64)) as *mut u32).write_unaligned(((v53 as u32)));
		v56 = (((v40 as u64)) as *const u32).read_unaligned();
		v57 = (v56 != 4294967295u32);
		if v57 {
			v59 = (!a2);
			if v59 {
				v62 = v59;
				break 'b5;
			} else {
				v66 = (((v51 as u64)) as *const u32).read_unaligned();
				v67 = (v66 != 4294967295u32);
				v62 = v67;
				break 'b5;
			}
		} else {
			v62 = v57;
			break 'b5;
		}
	}
	'b8: {
		v63 = (a5 != 0u64);
		if v63 {
			v69 = (((v51 as u64)) as *const u32).read_unaligned();
			v70 = (v69 != 4294967295u32);
			v73 = v70;
			break 'b8;
		} else {
			v73 = v63;
			break 'b8;
		}
	}
	'b11: {
		v74 = (fp as u64).wrapping_add(9472);
		v75 = (fp as u64).wrapping_add(31232);
		ie863ec14796da569(cx, fp.wrapping_add(18944), v3, a0, v35, v74.wrapping_sub(v75));
		v78 = fla((fp as u64).wrapping_add(9472), 24);
		v79 = (l64(v78)[first(&v3) & 7] as u64);
		core::ptr::copy((v79 as u64) as *const u8, (v74 as u64) as *mut u8, 24);
		v82 = (((v74.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v84 = ((((v74.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v85 = (fp as u64).wrapping_add(11008);
		ie863ec14796da569(cx, fp.wrapping_add(18944), v3, a0, v45, v85.wrapping_sub(v75));
		v88 = fla((fp as u64).wrapping_add(11008), 24);
		v89 = (l64(v88)[first(&v3) & 7] as u64);
		core::ptr::copy((v89 as u64) as *const u8, (v85 as u64) as *mut u8, 24);
		v92 = (((v85.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v62 {
			v96 = v82;
			break 'b11;
		} else {
			v96 = 0u32;
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v73 {
				v100 = v73;
				break 'b16;
			} else {
				if v62 {
					v104 = (!v84);
					v100 = v104;
					break 'b16;
				} else {
					v100 = v62;
					break 'b16;
				}
			}
		} else {
			v100 = a2;
			break 'b16;
		}
	}
	'b21: {
		if v100 {
			v109 = v92;
			break 'b21;
		} else {
			v109 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if v62 {
			v113 = a2;
			break 'b24;
		} else {
			v113 = v62;
			break 'b24;
		}
	}
	'b27: {
		if v113 {
			v115 = (!v84);
			v118 = v115;
			break 'b27;
		} else {
			v118 = v113;
			break 'b27;
		}
	}
	v120 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v121 = (v120 as u32);
	(v123, v124, v125) = (v3, a6, splat(0u32 as u32));
	'l28: loop {
		'b33: {
			v126 = any(&v123);
			if v126 {
				v129 = clt_r(v124, splat(v96 as u32));
				v130 = and_r(v123, v129);
				v131 = any(&v130);
				if v131 {
					'b38: {
						v134 = i63756693a5d09197(cx, fp.wrapping_add(18944), v130, a0, v74, v124);
						v135 = cne_r(v134, splat(4294967295u32 as u32));
						v136 = v135;
						v137 = and_r(v130, v136);
						v138 = any(&v137);
						if v138 {
							v141 = fla((fp as u64).wrapping_add(14336), 4);
							v533 = (fp as u64).wrapping_add(14336);
							v142 = iad8ef4bfb9cefe34(cx, fp.wrapping_add(18944), v137, splat64(a0 as u64), a1, a2, v134, v533);
							v144 = bsl_r(v137, cne_r(v142, splat((0i64 as i32) as u32)), v135);
							v147 = v144;
							break 'b38;
						} else {
							v147 = v135;
							break 'b38;
						}
					}
					v148 = v147;
					v149 = bic_r(v130, v148);
					v152 = bsl_r(v130, add_r(v125, bsl_r(v149, splat(0u32 as u32), splat(1u32 as u32))), v125);
					if v131 {
						v154 = add_r(v124, splat(a7 as u32));
						(v123, v124, v125) = (v130, v154, v152);
						continue 'l28;
					} else {
						(v157, v158, v159, v160) = (v3, a6, splat(0u32 as u32), v152);
						break 'b33;
					}
				} else {
					(v157, v158, v159, v160) = (v3, a6, splat(0u32 as u32), v125);
					break 'b33;
				}
			} else {
				(v157, v158, v159, v160) = (v3, a6, splat(0u32 as u32), v125);
				break 'b33;
			}
		}
		'l33: loop {
			'b41: {
				v161 = any(&v157);
				if v161 {
					v173 = clt_r(v158, splat(v109 as u32));
					v174 = and_r(v157, v173);
					v175 = any(&v174);
					if v175 {
						'b50: {
							v179 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v180 = fla((fp as u64).wrapping_add(14336), 4);
							v534 = (fp as u64).wrapping_add(14336);
							v181 = i0c4d5071e24250bc(cx, fp.wrapping_add(18944), v174, splat64(a0 as u64), splat64(v85 as u64), splat64(v45 as u64), v179, v158, v534);
							v185 = ceq_r(v181, splat((0i64 as i32) as u32));
							v186 = and_r(v174, v185);
							v187 = bic_r(v174, v186);
							v188 = any(&v187);
							if v188 {
								'b54: {
									if v73 {
										v198 = 1u32;
										break 'b54;
									} else {
										v198 = 0u32;
										break 'b54;
									}
								}
								v200 = bsl_r(v187, add_r(v159, splat(v198 as u32)), v159);
								if v118 {
									v203 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v205 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v206 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									v207 = icc5176e412db9640(cx, fp.wrapping_add(18944), v187, a0, v35, v203, v205, v206, splat((0i64 as i32) as u32), 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v121);
									v209 = bsl_r(v187, add_r(v160, v207), v160);
									(v193, v194) = (v200, v209);
									break 'b50;
								} else {
									(v193, v194) = (v200, v160);
									break 'b50;
								}
							} else {
								(v193, v194) = (v159, v160);
								break 'b50;
							}
						}
						if v175 {
							v212 = add_r(v158, splat(a7 as u32));
							(v157, v158, v159, v160) = (v174, v212, v193, v194);
							continue 'l33;
						} else {
							(v163, v164) = (v194, v193);
							break 'b41;
						}
					} else {
						(v163, v164) = (v160, v159);
						break 'b41;
					}
				} else {
					(v163, v164) = (v160, v159);
					break 'b41;
				}
			}
			'b53: {
				v165 = i61bcfa55701745d2(cx, fp.wrapping_add(18944), v3, v163, a6, a7, a8);
				v166 = i61bcfa55701745d2(cx, fp.wrapping_add(18944), v3, v164, a6, a7, a8);
				v168 = ceq_r(a6, splat(0u32 as u32));
				v169 = and_r(v3, v168);
				v170 = any(&v169);
				if v170 {
					'b57: {
						v215 = a9.wrapping_add(0u64);
						if v62 {
							v227 = iee190e2f0069f82e(cx, fp.wrapping_add(18944), v169, a3, v165);
							v230 = v227;
							break 'b57;
						} else {
							v230 = 4294967295u32;
							break 'b57;
						}
					}
					'b66: {
						(((v215 as u64)) as *mut u32).write_unaligned(v230);
						v232 = a9.wrapping_add(4u64);
						if v73 {
							v234 = iee190e2f0069f82e(cx, fp.wrapping_add(18944), v169, a5, v166);
							v237 = v234;
							break 'b66;
						} else {
							v237 = 4294967295u32;
							break 'b66;
						}
					}
					(((v232 as u64)) as *mut u32).write_unaligned(v237);
					break 'b53;
				} else {
					break 'b53;
				}
			}
			'b65: {
				v220 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v221 = fla((fp as u64).wrapping_add(14336), 4);
				v223 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				{ let v = splat(v223 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				if ((0u32 < v96)) {
					(v240, v241, v242) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
					'l64: loop {
						'b71: {
							v243 = add_r(splat(v240 as u32), a6);
							v244 = fla((fp as u64).wrapping_add(15872), 4);
							v535 = (fp as u64).wrapping_add(15872);
							{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v247 = clt_r(v243, splat(v96 as u32));
							v248 = and_r(v3, v247);
							v249 = bic_r(v3, v247);
							v250 = any(&v248);
							if v250 {
								v258 = i63756693a5d09197(cx, fp.wrapping_add(18944), v248, a0, v74, v243);
								v261 = v258;
								break 'b71;
							} else {
								v261 = splat(v23 as u32);
								break 'b71;
							}
						}
						'b78: {
							v262 = bsl_r(v249, splat(4294967295u32 as u32), v261);
							v264 = cne_r(v262, splat(4294967295u32 as u32));
							v265 = and_r(v3, v264);
							v266 = bic_r(v3, v264);
							v267 = any(&v265);
							if v267 {
								v269 = iad8ef4bfb9cefe34(cx, fp.wrapping_add(18944), v265, splat64(a0 as u64), a1, a2, v262, v535);
								v272 = v269;
								break 'b78;
							} else {
								v272 = splat(v29 as u32);
								break 'b78;
							}
						}
						'b86: {
							v273 = bsl_r(v266, splat((0i64 as i32) as u32), v272);
							v274 = cne_r(v273, splat((0i64 as i32) as u32));
							v275 = v274;
							v276 = bic_r(v3, v275);
							v277 = bsl_r(v276, splat(0u32 as u32), splat(1u32 as u32));
							v278 = (fp as u64).wrapping_add(16640);
							v279 = (fp as u64).wrapping_add(22016);
							ibbc9a0705ec8ed6d(cx, fp.wrapping_add(18944), v3, v277, a6, a7, a8, v278.wrapping_sub(v279));
							v285 = and_r(v274, ceq_r(v273, splat(v121 as u32)));
							v286 = bic_r(v3, v285);
							v287 = bsl_r(v286, splat(0u32 as u32), splat(1u32 as u32));
							v288 = (fp as u64).wrapping_add(17152);
							ibbc9a0705ec8ed6d(cx, fp.wrapping_add(18944), v3, v287, a6, a7, a8, v288.wrapping_sub(v279));
							v293 = and_r(v274, splat(if ((v220 != 4294967295u32)) { u32::MAX } else { 0 }));
							v294 = and_r(v3, v293);
							v295 = any(&v294);
							if v295 {
								'b90: {
									if v295 {
										v325 = a1.wrapping_add(32u64);
										v326 = (((v325 as u64)) as *const u32).read_unaligned();
										if ((0u32 < v326)) {
											v302 = 0u32;
											'l95: loop {
												v303 = add_r(splat(v220 as u32), v241);
												v304 = fla((fp as u64).wrapping_add(16640), 8);
												v305 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
												v306 = add_r(v303, v305);
												v307 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v308 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(18944), v294, a0, v307, v262, splat(v302 as u32));
												ifb362b0c1b57c857(cx, fp.wrapping_add(18944), v294, a3, v306, splat(v302 as u32), v308);
												if v295 {
													v332 = v302.wrapping_add(1u32);
													if v295 {
														v335 = (((v325 as u64)) as *const u32).read_unaligned();
														if ((v332 < v335)) {
															v302 = v332;
															continue 'l95;
														} else {
															break 'b90;
														}
													} else {
														break 'b90;
													}
												} else {
													break 'b90;
												}
											}
										} else {
											break 'b90;
										}
									} else {
										break 'b90;
									}
								}
								v311 = add_r(splat(v220 as u32), v241);
								v312 = fla((fp as u64).wrapping_add(16640), 8);
								v313 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v314 = add_r(v311, v313);
								v316 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								sta_u32(add64(splat64(a3 as u64), add64(splat64(v316 as u64), mul64(splat64(4u64 as u64), cat_w(v314, R([vdupq_n_u32(0); 2]))))), v294, v273);
								iea9f2c44c78d4f98(cx, fp.wrapping_add(20480), v294, a3, v314, v273);
								break 'b86;
							} else {
								break 'b86;
							}
						}
						'b96: {
							v299 = and_r(v3, v285);
							v300 = any(&v299);
							if v300 {
								v341 = fla((fp as u64).wrapping_add(17152), 8);
								v342 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
								v343 = add_r(v242, v342);
								v344 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v346 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v347 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(18944), v299, a0, v344, v262, splat(v346 as u32));
								v349 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v343));
								{ let i = words2(v349); stj_u64(v299, v347, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b96;
							} else {
								break 'b96;
							}
						}
						v355 = fla((fp as u64).wrapping_add(16644), 8);
						v356 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
						v357 = add_r(v241, v356);
						v358 = fla((fp as u64).wrapping_add(17156), 8);
						v359 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
						v360 = add_r(v242, v359);
						v361 = any(&v3);
						if v361 {
							v363 = v240.wrapping_add(a7);
							if v361 {
								if ((v363 < v96)) {
									(v240, v241, v242) = (v363, v357, v360);
									continue 'l64;
								} else {
									(v252, v253) = (v357, v360);
									break 'b65;
								}
							} else {
								(v252, v253) = (v357, v360);
								break 'b65;
							}
						} else {
							(v252, v253) = (v357, v360);
							break 'b65;
						}
					}
				} else {
					(v252, v253) = (splat(0u32 as u32), splat(0u32 as u32));
					break 'b65;
				}
			}
			'b73: {
				if ((0u32 < v109)) {
					(v371, v372, v373, v374) = (0u32, splat(0u32 as u32), v252, v253);
					'l72: loop {
						'b79: {
							v375 = fla((fp as u64).wrapping_add(15616), 4);
							v536 = (fp as u64).wrapping_add(15616);
							{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
							v377 = fla((fp as u64).wrapping_add(15872), 4);
							v379 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v381 = i0c4d5071e24250bc(cx, fp.wrapping_add(18944), v3, splat64(a0 as u64), splat64(v85 as u64), splat64(v45 as u64), v379, add_r(splat(v371 as u32), a6), v536);
							{ let v = v381; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v383 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v384 = ceq_r(v383, splat((1i64 as i32) as u32));
							v386 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v387 = (v386 != 0u32);
							v388 = and_r(v384, splat(1));
							v391 = cne_r(v388, splat(((v387 as i32)) as u32));
							v392 = bic_r(v3, v391);
							v394 = bsl_r(v392, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
							if v118 {
								v403 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v404 = cne_r(v403, splat((0i64 as i32) as u32));
								v407 = v404;
								break 'b79;
							} else {
								v407 = splat(if v118 { u32::MAX } else { 0 });
								break 'b79;
							}
						}
						'b87: {
							v408 = v407;
							v409 = and_r(v3, v408);
							v410 = bic_r(v3, v408);
							v411 = any(&v409);
							if v411 {
								v414 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v416 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v417 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								v419 = icc5176e412db9640(cx, fp.wrapping_add(18944), v409, a0, v35, v414, v416, v417, v394, 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v121);
								v422 = v419;
								break 'b87;
							} else {
								v422 = splat(v23 as u32);
								break 'b87;
							}
						}
						'b97: {
							v424 = bsl_r(v410, splat(0u32 as u32), v422);
							if v73 {
								v426 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v427 = cne_r(v426, splat((0i64 as i32) as u32));
								v430 = v427;
								break 'b97;
							} else {
								v430 = splat(if v73 { u32::MAX } else { 0 });
								break 'b97;
							}
						}
						'b108: {
							v431 = v430;
							v432 = bic_r(v3, v431);
							v433 = bsl_r(v432, splat(0u32 as u32), splat(1u32 as u32));
							v434 = (fp as u64).wrapping_add(16640);
							v435 = (fp as u64).wrapping_add(22016);
							ibbc9a0705ec8ed6d(cx, fp.wrapping_add(18944), v3, v433, a6, a7, a8, v434.wrapping_sub(v435));
							v438 = v424;
							v439 = (fp as u64).wrapping_add(17152);
							ibbc9a0705ec8ed6d(cx, fp.wrapping_add(18944), v3, v438, a6, a7, a8, v439.wrapping_sub(v435));
							v442 = v394;
							v445 = ceq_r(v442, splat(v121 as u32));
							v446 = bic_r(v3, v445);
							v447 = bsl_r(v446, splat(0u32 as u32), v438);
							v448 = (fp as u64).wrapping_add(17920);
							ibbc9a0705ec8ed6d(cx, fp.wrapping_add(18944), v3, v447, a6, a7, a8, v448.wrapping_sub(v435));
							if v73 {
								v452 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v453 = cne_r(v452, splat((0i64 as i32) as u32));
								v456 = v453;
								break 'b108;
							} else {
								v456 = splat(if v73 { u32::MAX } else { 0 });
								break 'b108;
							}
						}
						'b115: {
							v457 = v456;
							v458 = and_r(v3, v457);
							v459 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v462 = and_r(v456, cne_r(v459, splat(4294967295u32 as u32)));
							v463 = and_r(v3, v462);
							v464 = any(&v463);
							if v464 {
								v466 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v467 = add_r(v466, v372);
								v468 = fla((fp as u64).wrapping_add(16640), 8);
								v469 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v470 = add_r(v467, v469);
								v471 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								ifb362b0c1b57c857(cx, fp.wrapping_add(18944), v463, a5, v470, splat(0u32 as u32), v471);
								v473 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v474 = add_r(v473, v372);
								v475 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v476 = add_r(v474, v475);
								v477 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v479 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								sta_u32(add64(splat64(a5 as u64), add64(splat64(v479 as u64), mul64(splat64(4u64 as u64), cat_w(v476, R([vdupq_n_u32(0); 2]))))), v463, v477);
								iea9f2c44c78d4f98(cx, fp.wrapping_add(20480), v463, a5, v476, v477);
								break 'b115;
							} else {
								break 'b115;
							}
						}
						'b120: {
							v490 = cne_r(v438, splat(0u32 as u32));
							v491 = and_r(v3, v490);
							v492 = any(&v491);
							if v492 {
								'b121: {
									v495 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v497 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v498 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									if ((v220 != 4294967295u32)) {
										v515 = a3;
										break 'b121;
									} else {
										v515 = 0u64;
										break 'b121;
									}
								}
								v516 = add_r(splat(v220 as u32), v373);
								v517 = fla((fp as u64).wrapping_add(17152), 8);
								v518 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
								v519 = add_r(v516, v518);
								v520 = fla((fp as u64).wrapping_add(17920), 8);
								v521 = ld_u32(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 8);
								v523 = icc5176e412db9640(cx, fp.wrapping_add(18944), v491, a0, v35, v495, v497, v498, v442, v515, v519, a4, add_r(v374, v521), v121);
								break 'b120;
							} else {
								break 'b120;
							}
						}
						v502 = fla((fp as u64).wrapping_add(16644), 8);
						v503 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
						v504 = add_r(v372, v503);
						v505 = fla((fp as u64).wrapping_add(17156), 8);
						v506 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
						v507 = add_r(v373, v506);
						v508 = fla((fp as u64).wrapping_add(17924), 8);
						v509 = ld_u32(((fp as u64).wrapping_add(17924)) as *const u8, iota(0), 8);
						v510 = add_r(v374, v509);
						v511 = any(&v3);
						if v511 {
							v525 = v371.wrapping_add(a7);
							if v511 {
								if ((v525 < v109)) {
									(v371, v372, v373, v374) = (v525, v504, v507, v510);
									continue 'l72;
								} else {
									v396 = v510;
									break 'b73;
								}
							} else {
								v396 = v510;
								break 'b73;
							}
						} else {
							v396 = v510;
							break 'b73;
						}
					}
				} else {
					v396 = v253;
					break 'b73;
				}
			}
			v398 = (words2(v396)[first(&v3) & 7] as u32);
			v399 = i919ca3d7d65bf772(cx, fp.wrapping_add(18944), v3, a4, v398, a6, a7, a8);
			return ;
		}
	}
}

/// `change_rows_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8dd200692c6b9ce3(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: u64;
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
	let mut v107: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7936), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = (((v51.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v60 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20480), v6, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20480), v6, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v49) as u64)));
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
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v6, v101);
			v103 = bic_r(v6, v102);
			v104 = any(&v103);
			if v104 {
				v107 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				if ((((v107.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v113 = v68.wrapping_add(4u64);
					v114 = (((v113 as u64)) as *const u32).read_unaligned();
					v115 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v103, v51, v114);
					v117 = (((v71.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v119 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v103, v51, ((v117 as u32)));
					i98a7ebda611b083b(cx, fp.wrapping_add(20480), v103, v115, v119);
					v121 = (((v113 as u64)) as *const u32).read_unaligned();
					v122 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v103, v51, v121);
					v123 = (((v113 as u64)) as *const u32).read_unaligned();
					v124 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v103, v59, v123);
					v126 = (((v124.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i1a693f2f466c4341(cx, fp.wrapping_add(20480), v103, v122, v126);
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

/// `sk_register`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8e1358a9c0d3aa36(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u8;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v14: u8;
	let mut v15: u64;
	let mut v22: u32;
	let mut v27: u8;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: u8;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = 0u8;
	(v12, v13, v14) = (32u32, v5, v10);
	'l1: loop {
		'b4: {
			v15 = a0.wrapping_add(51536u64);
			v22 = (((v15.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v12).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 > 0u32)) {
				v27 = (v12 as u8);
				v28 = orr_r(v13, v1);
				(v31, v32) = (v28, v27);
				break 'b4;
			} else {
				(v31, v32) = (v13, v14);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v1, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v12.wrapping_sub(1u32);
				if v34 {
					if ((v36 > 0u32)) {
						(v12, v13, v14) = (v36, v31, v32);
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		return (if any(&v33) { 0u8 } else { v32 });
	}
}

/// `wv_gfind`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8e18b99aeab2bdae(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32, a13: u32) -> u32 {
	let mut v1: R<2>;
	let mut v18: R<2>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: u32;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v32: u32;
	let mut v35: u32;
	let mut v40: R<2>;
	let mut v45: R<2>;
	let mut v50: R<2>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v48: bool;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v59: u32;
	let mut v61: u32;
	'b4: {
		v1 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v20 = 0u32;
		v22 = (((a7.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v23 = v22.wrapping_sub(1u32);
		v24 = ie8c00cfed01113a5(cx, fp.wrapping_add(12288), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, a11);
		v25 = (v24 & v23);
		if ((0u32 <= v23)) {
			(v28, v29, v30, v31) = (v25, v18, 0u32, v20);
			'l3: loop {
				'b7: {
					v32 = ic3522993c4e67268(cx, fp.wrapping_add(12288), v1, a7, v28, 0u32);
					v35 = (((a7.wrapping_add(((v32 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 == 0u32)) {
						v45 = orr_r(v29, v1);
						(v50, v51, v52) = (v45, v28, 4294967295u32);
						break 'b7;
					} else {
						v48 = ib47dfb72c127927c(cx, fp.wrapping_add(12288), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, a11, v35.wrapping_sub(1u32), a12, a13);
						if v48 {
							v56 = orr_r(v29, v1);
							(v50, v51, v52) = (v56, v28, v28);
							break 'b7;
						} else {
							v59 = (v28.wrapping_add(1u32) & v23);
							(v50, v51, v52) = (v29, v59, v31);
							break 'b7;
						}
					}
				}
				v53 = bic_r(v1, v50);
				v54 = any(&v53);
				if v54 {
					v61 = v30.wrapping_add(1u32);
					if v54 {
						if ((v61 <= v23)) {
							(v28, v29, v30, v31) = (v51, v50, v61, v52);
							continue 'l3;
						} else {
							(v38, v39) = (v50, v52);
							break 'b4;
						}
					} else {
						(v38, v39) = (v50, v52);
						break 'b4;
					}
				} else {
					(v38, v39) = (v50, v52);
					break 'b4;
				}
			}
		} else {
			(v38, v39) = (v18, v20);
			break 'b4;
		}
	}
	v40 = bic_r(v1, v38);
	return (if any(&v40) { 4294967295u32 } else { v39 });
}

/// `wn_gremove`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8e5b6255cba173c7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	v3 = k;
	v11 = add_r(a1, splat(8u32 as u32));
	v12 = a0.wrapping_add(384u64);
	v13 = (((v12 as u64)) as *const u32).read_unaligned();
	v14 = 8u32.wrapping_mul(v13);
	v16 = add_r(add_r(v11, splat(v14 as u32)), splat(16u32 as u32));
	v19 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v16), 1);
	v20 = v12.wrapping_add(48u64);
	{ let mut b = bits(&v3); if b != 0 { let a = [(v20 as u64); 8]; let xs = words2(sub_r(splat(0u32 as u32), mul_r(splat(8u32 as u32), v19)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
	{ let mut b = bits(&v3); if b != 0 { let _ix = words2(a1); let _ab: u64 = 0u64.wrapping_add((a0 as u64)); let xs = words2(splat(2u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).swap((xs[j] as u32), Relaxed); } } }
	{ let b = bits(&v3); if b != 0 { let x = (4294967295u32 as u32); let _ = AtomicU32::from_ptr((v12.wrapping_add(12u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
	return ;
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8e80ad641e399efc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = ic49dbd0a20eaf0c4(cx, fp.wrapping_add(4096), v16, a0, a1, a2, 0u32, v19);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 2])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<2, 4>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 2]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `atom_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8e8dfc2b9544e1c2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> R<4> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: bool;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v44: R<2>;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v49: bool;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v91: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v93: R<4>;
	let mut v57: R<2>;
	let mut v58: u32;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v82: u32;
	let mut v84: R<2>;
	v2 = k;
	v12 = 0u32;
	v14 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v15 = fla((fp as u64).wrapping_add(1280), 4);
	{ let p = ((fp as u64).wrapping_add(1280)) as *mut u32; let v: R<2> = splat(v14 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v2.0[r], v.0[r], o)); } }
	(v18, v19, v20, v21, v22) = (v2, splat(v12 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v18);
			if v23 {
				v31 = fla((fp as u64).wrapping_add(1536), 4);
				v32 = i52a2407da6bd9326(cx, fp.wrapping_add(3072), v18, splat64(a0 as u64), v15, v31);
				v33 = bsl_r(v18, v32, v19);
				v34 = cne_r(v32, splat(0u32 as u32));
				v37 = and_r(v34, cne_r(v33, splat(4294967295u32 as u32)));
				v38 = and_r(v18, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, 0u32, v20, v21, v22);
					'l7: loop {
						v49 = any(&v44);
						if v49 {
							v52 = clt_r(splat(v45 as u32), v33);
							v53 = and_r(v44, v52);
							v54 = any(&v53);
							if v54 {
								'b17: {
									v57 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v58 = 8u32.wrapping_mul(v45);
									v61 = cat_w(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v57.0[r], vdupq_n_s32(-(((v58 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), R([vdupq_n_u32(0); 2]));
									v62 = and_r(v46, splat(7));
									v67 = bsl_w(v53, orr_r(v47, shlv64(v61, and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v62), R([vdupq_n_u32(0); 2]))), splat(63)))), v47);
									v69 = ceq_r(v62, splat(7u32 as u32));
									v70 = and_r(v53, v69);
									v71 = any(&v70);
									if v71 {
										v74 = i2cbefc6f0da446a4(cx, fp.wrapping_add(4096), v70, 0u64, 0u32, v48, v67);
										v75 = bsl_w(v70, v74, v48);
										v76 = bsl_w(v70, splat64(0u64 as u64), v67);
										(v79, v80) = (v76, v75);
										break 'b17;
									} else {
										(v79, v80) = (v67, v48);
										break 'b17;
									}
								}
								if v54 {
									v82 = v45.wrapping_add(1u32);
									v84 = bsl_r(v53, add_r(v46, splat(1u32 as u32)), v46);
									(v44, v45, v46, v47, v48) = (v53, v82, v84, v79, v80);
									continue 'l7;
								} else {
									(v18, v19, v20, v21, v22) = (v38, v33, v46, v79, v80);
									continue 'l1;
								}
							} else {
								(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
								continue 'l1;
							}
						} else {
							(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
							continue 'l1;
						}
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v27 = cne_r(and_r(v20, splat(7)), splat(0u32 as u32));
			v28 = and_r(v2, v27);
			v29 = any(&v28);
			if v29 {
				v87 = i2cbefc6f0da446a4(cx, fp.wrapping_add(4096), v28, 0u64, 0u32, v22, v21);
				v88 = bsl_w(v28, v87, v22);
				v91 = v88;
				break 'b12;
			} else {
				v91 = v22;
				break 'b12;
			}
		}
		v93 = i2cbefc6f0da446a4(cx, fp.wrapping_add(4096), v2, 0u64, 0u32, v91, cat_w(v20, R([vdupq_n_u32(0); 2])));
		return v93;
	}
}

/// `wave_head_groups_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8ea3db01eb8003de(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v15: R<2>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v71: R<4>;
	let mut v72: u64;
	let mut v74: u32;
	let mut v78: u32;
	let mut v82: u64;
	let mut v85: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v108: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u32;
	let mut v143: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: u64;
	let mut v156: u64;
	let mut v159: R<4>;
	let mut v160: u64;
	let mut v162: R<4>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v172: bool;
	let mut v178: bool;
	let mut v176: bool;
	let mut v183: bool;
	let mut v181: bool;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v194: R<4>;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v202: R<2>;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u32;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v217: R<4>;
	let mut v218: u32;
	let mut v219: u32;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v226: R<4>;
	let mut v227: u32;
	let mut v228: u32;
	let mut v230: R<2>;
	let mut v233: R<4>;
	let mut v234: R<4>;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v294: R<4>;
	let mut v296: u32;
	let mut v297: u32;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: R<4>;
	let mut v304: u32;
	let mut v305: u32;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v315: R<4>;
	let mut v316: u32;
	let mut v317: u32;
	let mut v319: R<2>;
	let mut v322: R<4>;
	let mut v323: R<4>;
	let mut v243: R<2>;
	let mut v244: R<4>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	v15 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (fp as u64).wrapping_add(7936);
	v68 = (fp as u64).wrapping_add(46080);
	ifda0216f638d56dc(cx, fp.wrapping_add(29184), v15, v67.wrapping_sub(v68));
	v71 = fla((fp as u64).wrapping_add(7936), 176);
	v72 = (l64(v71)[first(&v15) & 7] as u64);
	core::ptr::copy((v72 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v74 = ic2c17aa8155b9af3(cx, fp.wrapping_add(29184), v15, a27);
	if ((v74 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v78 = ib9bd12cf59c960a7(cx, fp.wrapping_add(29184), v15, v74);
			v82 = a1.wrapping_add((((v74.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v85 = a2.wrapping_add(((v74.wrapping_mul(v65) as u64)));
			v91 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v92 = a4.wrapping_add(v91);
			v93 = a5.wrapping_add(v91);
			v95 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v96 = (v95 != 0u32);
			if v96 {
				v103 = v96;
				break 'b5;
			} else {
				v100 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v101 = (v100 != 0u32);
				v103 = v101;
				break 'b5;
			}
		}
		if v103 {
			return ;
		} else {
			v108 = add_r(splat(a27.wrapping_sub(v78).wrapping_mul(8u32) as u32), a28);
			v113 = (((v92.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v115 = cge_r(v108, splat(v113 as u32));
			v116 = and_r(v15, v115);
			v117 = bic_r(v15, v116);
			v118 = any(&v117);
			if v118 {
				v121 = (((v82.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v122 = if4efe24dd03617c6(cx, fp.wrapping_add(29184), v117, v67, v121);
				v124 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v125 = if4efe24dd03617c6(cx, fp.wrapping_add(29184), v117, v67, v124);
				v127 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v128 = if4efe24dd03617c6(cx, fp.wrapping_add(29184), v117, v67, v127);
				v130 = (((v82.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v131 = if4efe24dd03617c6(cx, fp.wrapping_add(29184), v117, v67, v130);
				v133 = (((v82.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = if4efe24dd03617c6(cx, fp.wrapping_add(29184), v117, v67, v133);
				v136 = (((v82.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v137 = if4efe24dd03617c6(cx, fp.wrapping_add(29184), v117, v67, v136);
				v139 = (((v82.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v140 = if4efe24dd03617c6(cx, fp.wrapping_add(29184), v117, v67, v139);
				v141 = (((v85 as u64)) as *const u32).read_unaligned();
				v143 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v145 = (((v85.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v147 = (((v82.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v148 = if4efe24dd03617c6(cx, fp.wrapping_add(29184), v117, v67, v147);
				v150 = (((v82.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				v151 = if4efe24dd03617c6(cx, fp.wrapping_add(29184), v117, v67, v150);
				v153 = (((v82.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v154 = if4efe24dd03617c6(cx, fp.wrapping_add(29184), v117, v67, v153);
				v155 = (fp as u64).wrapping_add(22528);
				v156 = (fp as u64).wrapping_add(32768);
				id5cf771a2a6cc491(cx, fp.wrapping_add(29184), v117, v82, v148, v151, 5u32, v143, 2u32, v154, v155.wrapping_sub(v156));
				v159 = fla((fp as u64).wrapping_add(22528), 56);
				v160 = (l64(v159)[first(&v117) & 7] as u64);
				core::ptr::copy((v160 as u64) as *const u8, (v155 as u64) as *mut u8, 56);
				v162 = fla((fp as u64).wrapping_add(26112), 24);
				v163 = i7834966ad940f95c(cx, fp.wrapping_add(29184), v117, splat64(v67 as u64), splat64(v122 as u64), splat64(v125 as u64), splat64(v128 as u64), splat64(v131 as u64), splat64(v155 as u64), splat64(v134 as u64), splat64(v137 as u64), v108, v141, v143, v162);
				v165 = ceq_r(v163, splat(4294967295u32 as u32));
				v166 = and_r(v117, v165);
				v167 = orr_r(v116, v166);
				v168 = bic_r(v117, v167);
				v169 = any(&v168);
				if v169 {
					'b14: {
						v172 = (v145 == 2u32);
						if v172 {
							v178 = v172;
							break 'b14;
						} else {
							v176 = (v145 == 5u32);
							v178 = v176;
							break 'b14;
						}
					}
					'b17: {
						if v178 {
							v183 = v178;
							break 'b17;
						} else {
							v181 = (v145 == 6u32);
							v183 = v181;
							break 'b17;
						}
					}
					'b20: {
						if v183 {
							v185 = i0994c30b28b2882f(cx, fp.wrapping_add(29184), v168, v137, v163);
							v186 = fla((fp as u64).wrapping_add(26120), 24);
							v187 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
							v188 = fla((fp as u64).wrapping_add(26116), 24);
							v189 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 24);
							v190 = ibf5a5d9f204fa6af(cx, fp.wrapping_add(29184), v168, v140, v137, v185, v187, v189);
							v193 = v190;
							break 'b20;
						} else {
							v193 = splat(4294967295u32 as u32);
							break 'b20;
						}
					}
					'b25: {
						v194 = fla((fp as u64).wrapping_add(26132), 24);
						v195 = ld_u32(((fp as u64).wrapping_add(26132)) as *const u8, iota(0), 24);
						v196 = cat_w(v195, R([vdupq_n_u32(0); 2]));
						v198 = cne_r(v193, splat(4294967295u32 as u32));
						v199 = and_r(v168, v198);
						v200 = any(&v199);
						if v200 {
							v202 = add_r(v193, splat(8u32 as u32));
							v203 = v140.wrapping_add(384u64);
							v204 = (((v203 as u64)) as *const u32).read_unaligned();
							v205 = 8u32.wrapping_mul(v204);
							v207 = add_r(add_r(v202, splat(v205 as u32)), splat(24u32 as u32));
							v210 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v199, v207), 1);
							v213 = cne_r(and_r(v210, splat(1u32 as u32)), splat(0u32 as u32));
							v214 = bic_r(v199, v213);
							v217 = bsl_w(v199, orr_r(splat64((1i64 as i64) as u64), bsl_w(v214, splat64((0i64 as i64) as u64), splat64((2i64 as i64) as u64))), splat64((0i64 as i64) as u64));
							v218 = (((v203 as u64)) as *const u32).read_unaligned();
							v219 = 8u32.wrapping_mul(v218);
							v221 = add_r(add_r(v202, splat(v219 as u32)), splat(8u32 as u32));
							v224 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v199, v221), 1);
							v226 = bsl_w(v199, cat_w(v224, R([vdupq_n_u32(0); 2])), v196);
							v227 = (((v203 as u64)) as *const u32).read_unaligned();
							v228 = 8u32.wrapping_mul(v227);
							v230 = add_r(add_r(v202, splat(v228 as u32)), splat(32u32 as u32));
							v233 = ldg_u64_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v199, v230), 1);
							v234 = bsl_w(v199, v233, splat64((0i64 as i64) as u64));
							if ((v145 == 5u32)) {
								v294 = bsl_w(v199, mul64(v226, splat64((2i64 as i64) as u64)), v196);
								(v238, v239, v240, v241, v242) = (v217, splat64((0i64 as i64) as u64), v294, splat64((0i64 as i64) as u64), v234);
								break 'b25;
							} else {
								v296 = (((v203 as u64)) as *const u32).read_unaligned();
								v297 = 8u32.wrapping_mul(v296);
								v299 = add_r(add_r(v202, splat(v297 as u32)), splat(0u32 as u32));
								v302 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v199, v299), 1);
								v303 = cat_w(v302, R([vdupq_n_u32(0); 2]));
								v304 = (((v203 as u64)) as *const u32).read_unaligned();
								v305 = 8u32.wrapping_mul(v304);
								v307 = add_r(add_r(v202, splat(v305 as u32)), splat(4u32 as u32));
								v310 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v199, v307), 1);
								v315 = bsl_w(v199, orr_r(v303, shl64(cat_w(v310, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), splat64((0i64 as i64) as u64));
								v316 = (((v203 as u64)) as *const u32).read_unaligned();
								v317 = 8u32.wrapping_mul(v316);
								v319 = add_r(add_r(v202, splat(v317 as u32)), splat(40u32 as u32));
								v322 = ldg_u64_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v199, v319), 1);
								v323 = bsl_w(v199, v322, splat64((0i64 as i64) as u64));
								(v238, v239, v240, v241, v242) = (v217, v315, v226, v323, v234);
								break 'b25;
							}
						} else {
							(v238, v239, v240, v241, v242) = (splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), v196, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
							break 'b25;
						}
					}
					v243 = i0994c30b28b2882f(cx, fp.wrapping_add(29184), v168, v137, v163);
					v244 = fla((fp as u64).wrapping_add(26116), 24);
					v245 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 24);
					v248 = add_r(v243, mul_r(splat(8u32 as u32), add_r(v245, splat(0u32 as u32))));
					stg_u64_o((0u64.wrapping_add((v137 as u64))) as *mut u8, v248, 1, v168, v238);
					v252 = i0994c30b28b2882f(cx, fp.wrapping_add(29184), v168, v137, v163);
					v253 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 24);
					v256 = add_r(v252, mul_r(splat(8u32 as u32), add_r(v253, splat(1u32 as u32))));
					stg_u64_o((0u64.wrapping_add((v137 as u64))) as *mut u8, v256, 1, v168, v239);
					v260 = i0994c30b28b2882f(cx, fp.wrapping_add(29184), v168, v137, v163);
					v261 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 24);
					v264 = add_r(v260, mul_r(splat(8u32 as u32), add_r(v261, splat(2u32 as u32))));
					stg_u64_o((0u64.wrapping_add((v137 as u64))) as *mut u8, v264, 1, v168, v240);
					v268 = i0994c30b28b2882f(cx, fp.wrapping_add(29184), v168, v137, v163);
					v269 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 24);
					v272 = add_r(v268, mul_r(splat(8u32 as u32), add_r(v269, splat(3u32 as u32))));
					stg_u64_o((0u64.wrapping_add((v137 as u64))) as *mut u8, v272, 1, v168, v241);
					v276 = i0994c30b28b2882f(cx, fp.wrapping_add(29184), v168, v137, v163);
					v277 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 24);
					v280 = add_r(v276, mul_r(splat(8u32 as u32), add_r(v277, splat(4u32 as u32))));
					stg_u64_o((0u64.wrapping_add((v137 as u64))) as *mut u8, v280, 1, v168, v242);
					v284 = i0994c30b28b2882f(cx, fp.wrapping_add(29184), v168, v137, v163);
					v285 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 24);
					v288 = add_r(v284, mul_r(splat(8u32 as u32), add_r(v285, splat(5u32 as u32))));
					stg_u64_o((0u64.wrapping_add((v137 as u64))) as *mut u8, v288, 1, v168, splat64((0i64 as i64) as u64));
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

/// `order_seal_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8eb225ef186e554b(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	if2bfb16381cf90ae(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_rules`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8ec2556b475f8c26(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) -> u32 {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: bool;
	let mut v13: u32;
	let mut v11: u32;
	let mut v18: u32;
	let mut v23: u32;
	let mut v21: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v35: u32;
	'b3: {
		v0 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = (v7 == 18446744073709551615u64);
		if v8 {
			v13 = 4294967295u32;
			break 'b3;
		} else {
			v11 = (v7 as u32);
			v13 = v11;
			break 'b3;
		}
	}
	'b6: {
		if ((v13 == 4294967295u32)) {
			v18 = 0u32;
			break 'b6;
		} else {
			'b9: {
				if v8 {
					v23 = 4294967295u32;
					break 'b9;
				} else {
					v21 = (v7 as u32);
					v23 = v21;
					break 'b9;
				}
			}
			if ((v23 == 4294967295u32)) {
				v18 = 0u32;
				break 'b6;
			} else {
				v27 = (fp as u64).wrapping_add(14592);
				v28 = (fp as u64).wrapping_add(26624);
				i9fb269cff1ab29a1(cx, fp.wrapping_add(17920), v0, a0, v23, v27.wrapping_sub(v28));
				v31 = fla((fp as u64).wrapping_add(14592), 80);
				v32 = (l64(v31)[first(&v0) & 7] as u64);
				core::ptr::copy((v32 as u64) as *const u8, (v27 as u64) as *mut u8, 80);
				v35 = (((v27.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v18 = v35;
				break 'b6;
			}
		}
	}
	return v18;
}

/// `wn_probe`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8ef6ac8753292057(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: u64, a4: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v140: R<4>;
	let mut v141: u64;
	let mut v142: u64;
	let mut v143: R<4>;
	let mut v6: R<2>;
	let mut v14: u32;
	let mut v18: bool;
	let mut v22: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v50: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v99: R<2>;
	let mut v100: u32;
	let mut v101: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v102: bool;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v137: u32;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v104: R<2>;
	let mut v118: R<2>;
	let mut v123: R<4>;
	let mut v125: u64;
	let mut v145: u64;
	let mut v127: R<4>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v134: u32;
	'b3: {
		v0 = k;
		v140 = fla((fp as u64).wrapping_add(0), 4);
		v141 = (fp as u64).wrapping_add(0);
		v142 = a3.wrapping_sub(v141);
		v143 = add64(v140, splat64(v142 as u64));
		v6 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		v18 = (a1 == 0u32);
		if v18 {
			v22 = 4u32;
			break 'b3;
		} else {
			v22 = 16u32;
			break 'b3;
		}
	}
	'b6: {
		v26 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(v22) as u64)) as u64)), v0);
		v27 = sub_r(v26, splat(1u32 as u32));
		if v18 {
			v31 = 28u32;
			break 'b6;
		} else {
			v31 = 32u32;
			break 'b6;
		}
	}
	v35 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(v31) as u64)) as u64)), v0);
	v36 = add_r(splat(384u32 as u32), v35);
	v37 = i4552741885392ea9(cx, fp.wrapping_add(4096), v0, a0, a1);
	v38 = i5e96a6dad890bc9d(cx, fp.wrapping_add(4096), v0, a2, a3, a4);
	v39 = and_r(v38, v27);
	(v41, v42, v43, v44, v45) = (v0, 0u32, v39, splat(v14 as u32), v6);
	'l7: loop {
		'b12: {
			v46 = any(&v41);
			if v46 {
				v54 = cle_r(splat(v42 as u32), v27);
				v55 = and_r(v41, v54);
				v56 = any(&v55);
				if v56 {
					'b17: {
						v60 = add_r(v36, mul_r(v43, v37));
						v63 = { let mut b = bits(&v55); let mut o = [0; 8]; if b != 0 { let a = l64(add64(a0, cat_w(v60, R([vdupq_n_u32(0); 2]))));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
						v65 = ceq_r(v63, splat(0u32 as u32));
						v66 = and_r(v55, v65);
						v67 = bsl_r(v66, splat(4294967295u32 as u32), v44);
						v68 = orr_r(v45, v66);
						v69 = bic_r(v55, v68);
						v70 = any(&v69);
						if v70 {
							'b19: {
								v74 = ceq_r(v63, splat(1u32 as u32));
								v75 = and_r(v69, v74);
								v76 = any(&v75);
								if v76 {
									v88 = lda_u32(add64(a0, cat_w(add_r(v60, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v75);
									v89 = ceq_r(v88, a2);
									(v99, v100, v101) = (v75, 0u32, v89);
									'l18: loop {
										'b26: {
											v102 = any(&v99);
											if v102 {
												v113 = and_r(clt_r(splat(v100 as u32), a4), v101);
												v114 = and_r(v99, v113);
												v115 = any(&v114);
												if v115 {
													v118 = add_r(v60, splat(8u32 as u32));
													v123 = lda_u64(add64(a0, cat_w(add_r(v118, splat(8u32.wrapping_mul(v100) as u32)), R([vdupq_n_u32(0); 2]))), v114);
													v125 = ((v100 as u64)).wrapping_mul(8u64);
													v145 = v125.wrapping_shl(5u64 as u32);
													v127 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v142 as u64)).wrapping_add((v145 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v142 as u64)).wrapping_add((v145 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
													v129 = bsl_r(v114, eq64(v123, v127), v101);
													v130 = bic_r(v114, v68);
													v131 = any(&v130);
													if v131 {
														v134 = v100.wrapping_add(1u32);
														(v99, v100, v101) = (v130, v134, v129);
														continue 'l18;
													} else {
														v104 = v129;
														break 'b26;
													}
												} else {
													v104 = v101;
													break 'b26;
												}
											} else {
												v104 = v101;
												break 'b26;
											}
										}
										v105 = bic_r(v75, v68);
										v106 = v104;
										v107 = and_r(v105, v106);
										v108 = bsl_r(v107, v60, v67);
										v109 = orr_r(v68, v107);
										(v92, v93) = (v109, v108);
										break 'b19;
									}
								} else {
									(v92, v93) = (v68, v67);
									break 'b19;
								}
							}
							v94 = bic_r(v69, v92);
							v97 = bsl_r(v94, and_r(add_r(v43, splat(1u32 as u32)), v27), v43);
							(v79, v80, v81) = (v92, v97, v93);
							break 'b17;
						} else {
							(v79, v80, v81) = (v68, v43, v67);
							break 'b17;
						}
					}
					v82 = bic_r(v55, v79);
					v83 = any(&v82);
					if v83 {
						v137 = v42.wrapping_add(1u32);
						(v41, v42, v43, v44, v45) = (v82, v137, v80, v81, v79);
						continue 'l7;
					} else {
						(v48, v49) = (v79, v81);
						break 'b12;
					}
				} else {
					(v48, v49) = (v45, v44);
					break 'b12;
				}
			} else {
				(v48, v49) = (v45, v44);
				break 'b12;
			}
		}
		v50 = bic_r(v0, v48);
		return bsl_r(v50, splat(4294967295u32 as u32), v49);
	}
}

/// `wv_xfits_but`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8f002250178e1036(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: u32, a6: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v20: bool;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v34: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v112: u32;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	v2 = k;
	v11 = R([vdupq_n_u32(0); 2]);
	v20 = false;
	v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v26, v27, v28, v29) = (v2, 0u32, splat(if v20 { u32::MAX } else { 0 }), v11);
	'l1: loop {
		'b6: {
			v30 = any(&v26);
			if v30 {
				v37 = add_r(a2, splat(8u32 as u32));
				v40 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v26, v37), 1);
				v42 = clt_r(splat(v27 as u32), v40);
				v43 = and_r(v26, v42);
				v44 = any(&v43);
				if v44 {
					'b9: {
						v49 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27)));
						v50 = add_r(a2, splat(v49 as u32));
						v53 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v43, v50), 1);
						v55 = ceq_r(v53, splat(3u32 as u32));
						v56 = and_r(v43, v55);
						v57 = bic_r(v43, v55);
						v58 = any(&v56);
						if v58 {
							v61 = i2f9bb0017b83e4a5(cx, fp.wrapping_add(12288), v56, a0, v24, a3, a4, a5, v27);
							v62 = add_r(v50, splat(4u32 as u32));
							v65 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v56, v62), 1);
							v68 = i8cb1dd0d90bcc634(cx, fp.wrapping_add(12288), v56, a0, v24, a3, a4, a5, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v65.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)));
							v70 = ne64(v61, v68);
							v71 = and_r(v56, v70);
							v72 = bsl_r(v71, splat(if false { u32::MAX } else { 0 }), v28);
							v73 = orr_r(v29, v71);
							(v76, v77) = (v72, v73);
							break 'b9;
						} else {
							(v76, v77) = (v28, v29);
							break 'b9;
						}
					}
					'b14: {
						v78 = any(&v57);
						if v78 {
							'b15: {
								v80 = cne_r(splat(v27 as u32), a6);
								v81 = v80;
								v82 = and_r(v57, v81);
								v83 = any(&v82);
								if v83 {
									v91 = idb500bad9c26858d(cx, fp.wrapping_add(12288), v82, a0, a1, a2, v27);
									v92 = bsl_r(v82, v91, v80);
									v95 = v92;
									break 'b15;
								} else {
									v95 = v80;
									break 'b15;
								}
							}
							'b20: {
								v96 = v95;
								v97 = and_r(v57, v96);
								v98 = any(&v97);
								if v98 {
									v100 = i2f9bb0017b83e4a5(cx, fp.wrapping_add(12288), v97, a0, v24, a3, a4, a5, v27);
									v101 = i5f4d74d0de70b01a(cx, fp.wrapping_add(12288), v97, a0, a1, a2, v27);
									v103 = bsl_r(v97, ne64(v100, v101), v95);
									v106 = v103;
									break 'b20;
								} else {
									v106 = v95;
									break 'b20;
								}
							}
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = bsl_r(v108, splat(if false { u32::MAX } else { 0 }), v76);
							v110 = orr_r(v77, v108);
							(v86, v87) = (v110, v109);
							break 'b14;
						} else {
							(v86, v87) = (v77, v76);
							break 'b14;
						}
					}
					v88 = bic_r(v43, v86);
					v89 = any(&v88);
					if v89 {
						v112 = v27.wrapping_add(1u32);
						(v26, v27, v28, v29) = (v88, v112, v87, v86);
						continue 'l1;
					} else {
						(v32, v33) = (v86, v87);
						break 'b6;
					}
				} else {
					(v32, v33) = (v29, v28);
					break 'b6;
				}
			} else {
				(v32, v33) = (v29, v28);
				break 'b6;
			}
		}
		v34 = bic_r(v2, v32);
		return bsl_r(v34, splat(if true { u32::MAX } else { 0 }), v33);
	}
}

/// `atom_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8f23353c5223a147(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u64 {
	let mut v2: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: bool;
	let mut v32: bool;
	let mut v35: bool;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v89: u64;
	let mut v92: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u64;
	let mut v58: bool;
	let mut v94: u64;
	let mut v62: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v67: bool;
	let mut v82: bool;
	let mut v85: bool;
	let mut v69: u32;
	let mut v70: u32;
	'b3: {
		v2 = k;
		v13 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = (fp as u64).wrapping_add(1280);
		(((v14 as u64)) as *mut u32).write_unaligned(v13);
		v16 = (fp as u64).wrapping_add(1536);
		v17 = i757d62e76e246ac0(cx, fp.wrapping_add(3072), v2, a0, v14, v16);
		v18 = (v17 != 0u32);
		if v18 {
			v32 = (v17 != 4294967295u32);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v18;
			break 'b3;
		}
	}
	'b7: {
		if v35 {
			(v20, v21, v22, v23) = (v17, 0u32, 0u64, 2611923443488327891u64);
			'l6: loop {
				'b13: {
					if ((0u32 < v20)) {
						(v39, v40, v41, v42) = (0u32, v21, v22, v23);
						'l12: loop {
							'b19: {
								v43 = (((v16 as u64)) as *const u32).read_unaligned();
								v47 = (((v43.wrapping_shr(8u32.wrapping_mul(v39) as u32) & 255u32)) as u64);
								v48 = v40.checked_rem(8u32).unwrap_or(0);
								v52 = (v41 | v47.wrapping_shl(((8u32.wrapping_mul(v48) as u64)) as u32));
								if ((v48 == 7u32)) {
									v62 = ibc8766e30ea2a0ed(cx, fp.wrapping_add(4096), v2, 0u64, 0u32, v42, v52);
									(v65, v66) = (0u64, v62);
									break 'b19;
								} else {
									(v65, v66) = (v52, v42);
									break 'b19;
								}
							}
							v67 = any(&v2);
							if v67 {
								v69 = v39.wrapping_add(1u32);
								v70 = v40.wrapping_add(1u32);
								if v67 {
									if ((v69 < v20)) {
										(v39, v40, v41, v42) = (v69, v70, v65, v66);
										continue 'l12;
									} else {
										(v55, v56, v57) = (v70, v65, v66);
										break 'b13;
									}
								} else {
									(v55, v56, v57) = (v70, v65, v66);
									break 'b13;
								}
							} else {
								(v55, v56, v57) = (v40, v65, v66);
								break 'b13;
							}
						}
					} else {
						(v55, v56, v57) = (v21, v22, v23);
						break 'b13;
					}
				}
				v58 = any(&v2);
				if v58 {
					'b24: {
						v78 = i757d62e76e246ac0(cx, fp.wrapping_add(3072), v2, a0, v14, v16);
						v79 = (v78 != 0u32);
						if v79 {
							v82 = (v78 != 4294967295u32);
							v85 = v82;
							break 'b24;
						} else {
							v85 = v79;
							break 'b24;
						}
					}
					if v85 {
						(v20, v21, v22, v23) = (v78, v55, v56, v57);
						continue 'l6;
					} else {
						(v26, v27, v28) = (v55, v57, v56);
						break 'b7;
					}
				} else {
					(v26, v27, v28) = (v55, v57, v56);
					break 'b7;
				}
			}
		} else {
			(v26, v27, v28) = (0u32, 2611923443488327891u64, 0u64);
			break 'b7;
		}
	}
	'b14: {
		if ((v26.checked_rem(8u32).unwrap_or(0) != 0u32)) {
			v89 = ibc8766e30ea2a0ed(cx, fp.wrapping_add(4096), v2, 0u64, 0u32, v27, v28);
			v92 = v89;
			break 'b14;
		} else {
			v92 = v27;
			break 'b14;
		}
	}
	v94 = ibc8766e30ea2a0ed(cx, fp.wrapping_add(4096), v2, 0u64, 0u32, v92, ((v26 as u64)));
	return v94;
}

/// `own_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8f26251ff5afb659(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v3: R<2>;
	let mut v20: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v38: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v49: R<4>;
	let mut v50: R<4>;
	'b3: {
		v3 = k;
		v20 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v26 = a1.wrapping_add(((((623u32 & ((!63u32)))) as u64)));
		v28 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v29 = (v28 as u32);
		v30 = (fp as u64).wrapping_add(15104);
		v31 = (fp as u64).wrapping_add(28672);
		i0497697853fb7fc7(cx, fp.wrapping_add(25600), v3, a1, v20, v30.wrapping_sub(v31));
		v34 = fla((fp as u64).wrapping_add(15104), 64);
		v35 = (l64(v34)[first(&v3) & 7] as u64);
		core::ptr::copy((v35 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v38 = (((v30.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v40 = (((v22.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v40 != 0u32)) {
			v45 = 1u32;
			break 'b3;
		} else {
			v45 = 0u32;
			break 'b3;
		}
	}
	v46 = (fp as u64).wrapping_add(7168);
	v47 = v46.wrapping_add(32u64);
	core::ptr::copy((a0 as u64) as *const u8, (v47 as u64) as *mut u8, 216);
	v49 = fla((fp as u64).wrapping_add(17408), 248);
	v50 = add64(splat64(a2 as u64), v49);
	cpy(at((fp as u64).wrapping_add(17408).wrapping_add((a2 as u64)).wrapping_add(32u64), iota(0), 248), [(a0 as u64); 8], &v3, 216);
	stj_u64(v3, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(17408).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u64(v3, splat64(v26 as u64), |j| (((fp as u64).wrapping_add(17408).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u32(v3, splat(v29 as u32), |j| (((fp as u64).wrapping_add(17408).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u32(v3, splat(v38 as u32), |j| (((fp as u64).wrapping_add(17408).wrapping_add((a2 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u32(v3, splat(v45 as u32), |j| (((fp as u64).wrapping_add(17408).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	return ;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8f312f46f531aa25(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v21: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	'b4: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v17 = (a4 as u32);
		v21 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v21 != 0u64)) as i32)) != (0i64 as i32))) {
			(v37, v38, v39, v40, v41, v42) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v12);
			'l3: loop {
				'b7: {
					v43 = add_r(v38, splat(8u32 as u32));
					v46 = ld_u32(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v43), 1);
					v47 = add_r(v38, splat(144u32 as u32));
					v50 = ld_u64(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v47), 1);
					v51 = bsl_w(v37, v50, v39);
					v53 = and_r(clt_r(a2, v46), splat(1));
					v60 = cne_r(and_r(and_r(v53, and_r(ne64(v51, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v61 = and_r(v37, v60);
					v62 = bic_r(v37, v60);
					v63 = any(&v61);
					if v63 {
						v65 = add_r(v38, splat(4u32 as u32));
						v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
						v71 = cne_r(and_r(v68, splat(64u32 as u32)), splat(0u32 as u32));
						v72 = bic_r(v61, v71);
						v73 = bsl_r(v72, v38, splat(v17 as u32));
						v75 = add_r(v73, (lo::<2, 4>(v51)));
						v76 = add_r(v38, splat(152u32 as u32));
						v79 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v76), 1);
						v80 = add_r(v38, splat(160u32 as u32));
						v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v80), 1);
						v85 = and_r(ne64(v79, splat64(0u64 as u64)), splat(1));
						v89 = and_r(and_r(v85, and_r(clt_r(a2, v83), splat(1))), splat(0xff));
						v91 = add_r(v38, (lo::<2, 4>(v79)));
						v94 = cne_r(v89, splat((0i64 as i32) as u32));
						v95 = bic_r(v61, v94);
						v97 = bsl_r(v61, bsl_r(v95, v75, v91), v38);
						v100 = v97;
						break 'b7;
					} else {
						v100 = v38;
						break 'b7;
					}
				}
				v101 = bsl_r(v62, v100, v40);
				v102 = bsl_r(v62, v46, v41);
				v103 = orr_r(v42, v62);
				v104 = bic_r(v37, v103);
				v105 = any(&v104);
				if v105 {
					(v37, v38, v39, v40, v41, v42) = (v104, v100, v51, v101, v102, v103);
					continue 'l3;
				} else {
					v108 = sub_r(a2, v102);
					v110 = i7aa747f1767abe73(cx, fp.wrapping_add(8704), v3, a0, add_r(v101, splat(40u32 as u32)), v108, a3);
					v35 = v110;
					break 'b4;
				}
			}
		} else {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = sub_r(a2, splat(v30 as u32));
			v33 = i207d10ade60158e1(cx, fp.wrapping_add(8704), v3, a0, a1.wrapping_add(40u32), v31, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `merge_sort_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8f61d4e088dc3da5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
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
	i05a0a2b81072f040(cx, fp.wrapping_add(26624), v3, a0, a1, a2, false, v12.wrapping_sub(v13));
	v17 = (((v12.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v19 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v20 = a1.wrapping_add(4u64);
	v21 = (((v20 as u64)) as *const u32).read_unaligned();
	v22 = if4efe24dd03617c6(cx, fp.wrapping_add(26624), v3, a0, v21);
	v23 = (fp as u64).wrapping_add(21248);
	v24 = (fp as u64).wrapping_add(29696);
	i19f34fa7df511e7d(cx, fp.wrapping_add(26624), v3, v22, v19, v23.wrapping_sub(v24));
	v27 = (((v20 as u64)) as *const u32).read_unaligned();
	v28 = if4efe24dd03617c6(cx, fp.wrapping_add(26624), v3, a0, v27);
	v29 = i70e55bc50d85ca02(cx, fp.wrapping_add(26624), v3, v12, v23, a5);
	v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v32 = if4efe24dd03617c6(cx, fp.wrapping_add(26624), v3, a0, v31);
	v34 = (((a2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v36 = i052b0b332283ed56(cx, fp.wrapping_add(26624), v3, v17, v32, v34, v28.wrapping_add(432u64));
	return v29;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8f6ad84fbb4fbdf8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u64;
	let mut v7: u64;
	let mut v10: R<4>;
	let mut v11: u64;
	let mut v13: R<4>;
	v0 = k;
	v5 = i93fbeb6f2a8d4d80(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
	v6 = (fp as u64).wrapping_add(6400);
	v7 = (fp as u64).wrapping_add(18432);
	i9fb269cff1ab29a1(cx, fp.wrapping_add(9728), v0, a0, v5, v6.wrapping_sub(v7));
	v10 = fla((fp as u64).wrapping_add(6400), 80);
	v11 = (l64(v10)[first(&v0) & 7] as u64);
	core::ptr::copy((v11 as u64) as *const u8, (v6 as u64) as *mut u8, 80);
	v13 = i96a251b4ad0a5c0b(cx, fp.wrapping_add(9728), v0, v6, a2, a3);
	return v13;
}

/// `ch_insert_patterns`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8fba9dbeeecdfbf6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: bool, a3: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v10: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v54: R<2>;
	let mut v40: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v47: u32;
	let mut v51: u32;
	let mut v58: R<2>;
	let mut v62: bool;
	let mut v59: bool;
	let mut v64: bool;
	let mut v421: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v79: bool;
	let mut v82: bool;
	let mut v84: u32;
	let mut v89: u32;
	let mut v93: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v99: R<2>;
	let mut v105: u32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v119: u32;
	let mut v117: R<2>;
	let mut v413: u32;
	let mut v130: u32;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v135: u32;
	let mut v139: u32;
	let mut v142: u64;
	let mut v143: u32;
	let mut v147: u32;
	let mut v151: u32;
	let mut v159: u32;
	let mut v180: R<2>;
	let mut v163: R<4>;
	let mut v167: u32;
	let mut v169: R<4>;
	let mut v170: u32;
	let mut v176: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v276: R<4>;
	let mut v429: u64;
	let mut v277: R<4>;
	let mut v430: u64;
	let mut v278: R<4>;
	let mut v431: u64;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v289: u32;
	let mut v290: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v292: bool;
	let mut v295: bool;
	let mut v194: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v405: u32;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: u32;
	let mut v212: u32;
	let mut v213: u32;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v222: R<2>;
	let mut v297: bool;
	let mut v300: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: u32;
	let mut v247: u32;
	let mut v248: bool;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v223: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v302: bool;
	let mut v305: bool;
	let mut v271: R<2>;
	let mut v308: bool;
	let mut v311: bool;
	let mut v313: bool;
	let mut v316: R<2>;
	let mut v322: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v325: R<2>;
	let mut v328: u32;
	let mut v329: bool;
	let mut v330: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v350: u32;
	let mut v339: u32;
	let mut v340: u32;
	let mut v347: u32;
	let mut v399: R<2>;
	let mut v403: u32;
	let mut v359: u32;
	let mut v369: u32;
	let mut v393: bool;
	let mut v371: u32;
	let mut v396: R<2>;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v30 = (((a0.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < a1)) {
			(v37, v38) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v40 = 2560u32.wrapping_add(24u32.wrapping_mul(v37));
					v42 = a0.wrapping_add(((v40 as u64)));
					v43 = (((v42 as u64)) as *const u32).read_unaligned();
					v47 = (((a0.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v51 = (((a0.wrapping_add(((v40.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v51 != 0u32)) {
						v58 = v38;
						break 'b7;
					} else {
						v62 = any(&v4);
						if v62 {
							'b16: {
								v64 = (v47 > 0u32);
								if v64 {
									v67 = (((v42 as u64)) as *const u32).read_unaligned();
									v72 = (((a0.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v67)) as u64))) as u64)) as *const u32).read_unaligned();
									v73 = i3372a4012750dbad(cx, fp.wrapping_add(10752), v4, a0, v72);
									v77 = (((a0.wrapping_add(((v73.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v79 = (((v77 & 16777216u32)) != 0u32);
									v82 = v79;
									break 'b16;
								} else {
									v82 = v64;
									break 'b16;
								}
							}
							'b21: {
								if v64 {
									v84 = (((v42 as u64)) as *const u32).read_unaligned();
									v89 = (((a0.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v84)) as u64))) as u64)) as *const u32).read_unaligned();
									v93 = (((a0.wrapping_add(((v89.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v96 = v93;
									break 'b21;
								} else {
									v96 = 0u32;
									break 'b21;
								}
							}
							if v62 {
								if ((0u32 < v47)) {
									(v98, v99) = (0u32, v38);
									'l26: loop {
										'b32: {
											'b31: {
												v105 = (((a0.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v43.wrapping_add(v98))) as u64))) as u64)) as *const u32).read_unaligned();
												v109 = (((a0.wrapping_add(((v105.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
												v110 = v105.wrapping_add(48u32);
												if v82 {
													v119 = i8bfac2c051e2e0a8(cx, fp.wrapping_add(9216), v4, a0, v105);
													if ((v119 == 3u32)) {
														v117 = v99;
														break 'b32;
													} else {
														break 'b31;
													}
												} else {
													break 'b31;
												}
											}
											if v62 {
												ibd7880913175719f(cx, fp.wrapping_add(9216), v4, a0, a1, v34, v96, v105, a2, a3);
												i711801cc307c2c86(cx, fp.wrapping_add(9216), v4, a0, v105);
												if v62 {
													if ((0u32 < v109)) {
														(v130, v131, v132) = (v110, v99, 0u32);
														'l45: loop {
															'b50: {
																v135 = (((a0.wrapping_add(((v130 as u64))) as u64)) as *const u32).read_unaligned();
																v139 = (((a0.wrapping_add(((v130.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																v142 = a0.wrapping_add(((v130.wrapping_add(8u32) as u64)));
																v143 = (((v142 as u64)) as *const u32).read_unaligned();
																v147 = (((a0.wrapping_add(((v130.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																v151 = (((a0.wrapping_add(((v130.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																if ((v135 == 2u32)) {
																	v159 = (v147 & 33423360u32);
																	if ((v159 != 0u32)) {
																		v163 = fla((fp as u64).wrapping_add(6656), 4);
																		v167 = (((a0.wrapping_add(((v130.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																		{ let v = splat(v167 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6656)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(6656)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																		v169 = fla((fp as u64).wrapping_add(6912), 4);
																		v170 = (((v142 as u64)) as *const u32).read_unaligned();
																		{ let v = splat(v130.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v170)))) as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																		v176 = fla((fp as u64).wrapping_add(7168), 4);
																		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																		(v182, v183, v184) = (v4, v131, v10);
																		'l51: loop {
																			v185 = any(&v182);
																			if v185 {
																				v187 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																				v189 = clt_r(v187, splat(8u32 as u32));
																				v190 = and_r(v182, v189);
																				v191 = any(&v190);
																				if v191 {
																					'b72: {
																						v194 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																						v199 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(v147 as u32).0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(add_r(splat(17u32 as u32), v194).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
																						v200 = and_r(v190, v199);
																						v201 = any(&v200);
																						if v201 {
																							'b76: {
																								v204 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v205 = add_r(v204, splat(28u32 as u32));
																								v208 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v200, v205), 1);
																								v209 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v210 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6656)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v211 = (((fp as u64).wrapping_add(6912).wrapping_add(first(&v200) as u64 * 4)) as *const u32).read_unaligned();
																								v212 = (((fp as u64).wrapping_add(6656).wrapping_add(first(&v200) as u64 * 4)) as *const u32).read_unaligned();
																								v213 = i332924cd6a50a470(cx, fp.wrapping_add(9216), v200, a0, v211, v212, 1u32);
																								v215 = and_r(v208, splat(((!v213)) as u32));
																								v216 = cne_r(v215, splat(0u32 as u32));
																								v217 = v216;
																								v218 = and_r(v200, v217);
																								v219 = any(&v218);
																								if v219 {
																									v234 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																									v235 = add_r(v234, splat(4u32 as u32));
																									v238 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v218, v235), 1);
																									v239 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																									v240 = add_r(v239, splat(8u32 as u32));
																									v243 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v218, v240), 1);
																									v245 = orr_r(v243, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v215.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																									v246 = (words2(v238)[first(&v218) & 7] as u32);
																									v247 = (words2(v245)[first(&v218) & 7] as u32);
																									v248 = ie1e0ece3b41e864e(cx, fp.wrapping_add(9216), v218, a0, v30, v32, v246, v247);
																									v249 = bsl_r(v218, splat(if v248 { u32::MAX } else { 0 }), v216);
																									v252 = v249;
																									break 'b76;
																								} else {
																									v252 = v216;
																									break 'b76;
																								}
																							}
																							v253 = v252;
																							v254 = and_r(v200, v253);
																							v256 = bsl_r(v254, add_r(v183, splat(1u32 as u32)), v183);
																							v222 = v256;
																							break 'b72;
																						} else {
																							v222 = v183;
																							break 'b72;
																						}
																					}
																					'b81: {
																						v223 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																						v228 = ceq_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(v159 as u32).0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(add_r(add_r(splat(17u32 as u32), v223), splat(1u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(0u32 as u32));
																						v229 = and_r(v190, v228);
																						v230 = orr_r(v184, v229);
																						v231 = bic_r(v190, v230);
																						v232 = any(&v231);
																						if v232 {
																							v258 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v259 = add_r(v258, splat(8u32 as u32));
																							v262 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v231, v259), 1);
																							{ let v = add_r(v258, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v262)))); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v231, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							break 'b81;
																						} else {
																							break 'b81;
																						}
																					}
																					if v232 {
																						v271 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																						{ let v = add_r(v271, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v231, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																						(v182, v183, v184) = (v231, v222, v230);
																						continue 'l51;
																					} else {
																						v180 = v222;
																						break 'b50;
																					}
																				} else {
																					v180 = v183;
																					break 'b50;
																				}
																			} else {
																				v180 = v183;
																				break 'b50;
																			}
																		}
																	} else {
																		v180 = v131;
																		break 'b50;
																	}
																} else {
																	v180 = v131;
																	break 'b50;
																}
															}
															'b58: {
																if v62 {
																	'b61: {
																		v276 = fla((fp as u64).wrapping_add(6656), 4);
																		v429 = (fp as u64).wrapping_add(6656);
																		v277 = fla((fp as u64).wrapping_add(6912), 4);
																		v430 = (fp as u64).wrapping_add(6912);
																		v278 = fla((fp as u64).wrapping_add(7168), 4);
																		v431 = (fp as u64).wrapping_add(7168);
																		v279 = i2841f1550b8b4697(cx, fp.wrapping_add(9216), v4, splat64(a0 as u64), splat(v130 as u32), v429, v430, v431);
																		v280 = v279;
																		v281 = and_r(v4, v280);
																		v282 = bic_r(v4, v280);
																		v283 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																		v285 = bsl_r(v282, splat(0u32 as u32), add_r(v283, splat(1u32 as u32)));
																		v286 = (v135 != 5u32);
																		if v286 {
																			v292 = (v135 != 7u32);
																			v295 = v292;
																			break 'b61;
																		} else {
																			v295 = v286;
																			break 'b61;
																		}
																	}
																	'b73: {
																		if v295 {
																			v297 = (v135 != 9u32);
																			v300 = v297;
																			break 'b73;
																		} else {
																			v300 = v295;
																			break 'b73;
																		}
																	}
																	'b82: {
																		if v300 {
																			v302 = (v135 != 10u32);
																			v305 = v302;
																			break 'b82;
																		} else {
																			v305 = v300;
																			break 'b82;
																		}
																	}
																	'b87: {
																		if v305 {
																			v308 = (((v147 & 255u32)) == 255u32);
																			v311 = v308;
																			break 'b87;
																		} else {
																			v311 = v305;
																			break 'b87;
																		}
																	}
																	'b92: {
																		if v311 {
																			v313 = (v151 != 0u32);
																			if v313 {
																				v316 = splat(if v313 { u32::MAX } else { 0 });
																				break 'b92;
																			} else {
																				v322 = cne_r(v285, splat(0u32 as u32));
																				v316 = v322;
																				break 'b92;
																			}
																		} else {
																			v316 = splat(if v311 { u32::MAX } else { 0 });
																			break 'b92;
																		}
																	}
																	'b95: {
																		v317 = v316;
																		v318 = and_r(v4, v317);
																		v319 = any(&v318);
																		if v319 {
																			v325 = orr_r(splat(v143 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v285.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																			v328 = (words2(orr_r(v325, splat(v151.wrapping_shl(16u32 as u32) as u32)))[first(&v318) & 7] as u32);
																			v329 = ie1e0ece3b41e864e(cx, fp.wrapping_add(9216), v318, a0, v30, v32, v139, v328);
																			v330 = bsl_r(v318, splat(if v329 { u32::MAX } else { 0 }), v316);
																			v333 = v330;
																			break 'b95;
																		} else {
																			v333 = v316;
																			break 'b95;
																		}
																	}
																	'b100: {
																		v334 = v333;
																		v335 = and_r(v4, v334);
																		v337 = bsl_r(v335, add_r(v180, splat(1u32 as u32)), v180);
																		if v62 {
																			if ((0u32 < v143)) {
																				(v339, v340) = (0u32, 0u32);
																				'l101: loop {
																					'b114: {
																						'b109: {
																							v347 = (((a0.wrapping_add(((v130.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v339)))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v347 == 1u32)) {
																								break 'b109;
																							} else {
																								if ((v347 == 4u32)) {
																									break 'b109;
																								} else {
																									if ((v347 == 5u32)) {
																										break 'b109;
																									} else {
																										v369 = v340;
																										break 'b114;
																									}
																								}
																							}
																						}
																						v359 = (v340 | 1u32.wrapping_shl(v339 as u32));
																						v369 = v359;
																						break 'b114;
																					}
																					if v62 {
																						v371 = v339.wrapping_add(1u32);
																						if v62 {
																							if ((v371 < v143)) {
																								(v339, v340) = (v371, v369);
																								continue 'l101;
																							} else {
																								v350 = v369;
																								break 'b100;
																							}
																						} else {
																							v350 = v369;
																							break 'b100;
																						}
																					} else {
																						v350 = v369;
																						break 'b100;
																					}
																				}
																			} else {
																				v350 = 0u32;
																				break 'b100;
																			}
																		} else {
																			v350 = 0u32;
																			break 'b100;
																		}
																	}
																	'b108: {
																		if ((v135 == 1u32)) {
																			if ((((v147.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
																				if ((((v147 & 255u32)) == 255u32)) {
																					if ((v350 != 0u32)) {
																						v393 = ie1e0ece3b41e864e(cx, fp.wrapping_add(9216), v4, a0, v30, v32, v139, ((v143 | v350.wrapping_shl(16u32 as u32))));
																						if v393 {
																							v396 = add_r(v337, splat(1u32 as u32));
																							v399 = v396;
																							break 'b108;
																						} else {
																							v399 = v337;
																							break 'b108;
																						}
																					} else {
																						v399 = v337;
																						break 'b108;
																					}
																				} else {
																					v399 = v337;
																					break 'b108;
																				}
																			} else {
																				v399 = v337;
																				break 'b108;
																			}
																		} else {
																			v399 = v337;
																			break 'b108;
																		}
																	}
																	v403 = v130.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v143))));
																	(v289, v290) = (v403, v399);
																	break 'b58;
																} else {
																	(v289, v290) = (v130, v180);
																	break 'b58;
																}
															}
															if v62 {
																v405 = v132.wrapping_add(1u32);
																if v62 {
																	if ((v405 < v109)) {
																		(v130, v131, v132) = (v289, v290, v405);
																		continue 'l45;
																	} else {
																		v117 = v290;
																		break 'b32;
																	}
																} else {
																	v117 = v290;
																	break 'b32;
																}
															} else {
																v117 = v290;
																break 'b32;
															}
														}
													} else {
														v117 = v99;
														break 'b32;
													}
												} else {
													v117 = v99;
													break 'b32;
												}
											} else {
												v117 = v99;
												break 'b32;
											}
										}
										if v62 {
											v413 = v98.wrapping_add(1u32);
											if v62 {
												if ((v413 < v47)) {
													(v98, v99) = (v413, v117);
													continue 'l26;
												} else {
													v58 = v117;
													break 'b7;
												}
											} else {
												v58 = v117;
												break 'b7;
											}
										} else {
											v58 = v117;
											break 'b7;
										}
									}
								} else {
									v58 = v38;
									break 'b7;
								}
							} else {
								v58 = v38;
								break 'b7;
							}
						} else {
							v58 = v38;
							break 'b7;
						}
					}
				}
				v59 = any(&v4);
				if v59 {
					v421 = v37.wrapping_add(1u32);
					if v59 {
						if ((v421 < a1)) {
							(v37, v38) = (v421, v58);
							continue 'l3;
						} else {
							v54 = v58;
							break 'b4;
						}
					} else {
						v54 = v58;
						break 'b4;
					}
				} else {
					v54 = v58;
					break 'b4;
				}
			}
		} else {
			v54 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v54;
}

