//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `semi_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13e89057b872df61(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<1>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<1>;
	let mut v23: u32;
	let mut v29: i32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v65: u64;
	let mut v66: u32;
	let mut v67: bool;
	let mut v69: bool;
	let mut v72: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v73: bool;
	let mut v80: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v85: bool;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v93: u32;
	let mut v95: bool;
	let mut v96: u64;
	let mut v97: u64;
	let mut v102: u32;
	let mut v106: u32;
	let mut v110: bool;
	let mut v114: bool;
	let mut v119: u32;
	let mut v123: bool;
	let mut v125: bool;
	let mut v128: bool;
	let mut v130: i32;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v171: bool;
	let mut v151: R<2>;
	let mut v547: u64;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v189: u32;
	let mut v190: R<2>;
	let mut v548: u64;
	let mut v191: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v175: u32;
	let mut v176: u32;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v164: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v225: u64;
	let mut v208: u32;
	let mut v237: u32;
	let mut v240: u32;
	let mut v230: u32;
	let mut v231: R<2>;
	let mut v233: u32;
	let mut v210: R<1>;
	let mut v222: R<1>;
	let mut v242: u64;
	let mut v250: u32;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v213: u32;
	let mut v215: u32;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v244: u32;
	let mut v247: u32;
	let mut v253: R<1>;
	let mut v254: R<2>;
	let mut v549: u64;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v382: u32;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v407: R<1>;
	let mut v272: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v386: R<2>;
	let mut v550: u64;
	let mut v388: R<2>;
	let mut v390: u32;
	let mut v392: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v397: u32;
	let mut v398: bool;
	let mut v399: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v405: R<1>;
	let mut v409: u32;
	let mut v410: R<1>;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v283: R<1>;
	let mut v284: R<2>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<2>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v425: u32;
	let mut v427: u32;
	let mut v428: R<2>;
	let mut v430: R<1>;
	let mut v433: R<1>;
	let mut v337: u64;
	let mut v338: u32;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v435: R<1>;
	let mut v436: R<2>;
	let mut v316: u32;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v328: u64;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v357: u32;
	let mut v358: R<2>;
	let mut v360: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<2>;
	let mut v366: R<2>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<2>;
	let mut v448: R<2>;
	let mut v451: R<2>;
	let mut v452: R<1>;
	let mut v453: R<2>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<2>;
	let mut v344: u32;
	let mut v374: u32;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v347: u32;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<2>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v495: u64;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v511: u32;
	let mut v513: u32;
	let mut v514: R<2>;
	let mut v531: u64;
	let mut v518: R<2>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<2>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<2>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: bool;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v537: R<1>;
	let mut v539: u32;
	'b5: {
		v3 = k;
		v23 = 0u32;
		v29 = 0i32;
		v35 = (fp as u64).wrapping_add(7936);
		v36 = (fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v36 as u64) as *mut u8, 0, 8);
		v38 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v41 = (fp as u64).wrapping_add(19204);
		v43 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v41 as u64)) as *mut u32).write_unaligned(((v43 as u32)));
		v46 = (fp as u64).wrapping_add(19456);
		core::ptr::copy((v36 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		v48 = (fp as u64).wrapping_add(8192);
		core::ptr::copy((v46 as u64) as *const u8, (v48 as u64) as *mut u8, 8);
		core::ptr::copy((v48 as u64) as *const u8, (v35 as u64) as *mut u8, 8);
		v51 = (fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v36 as u64) as *mut u8, 0, 8);
		v54 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u32).write_unaligned(((v54 as u32)));
		v58 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v41 as u64)) as *mut u32).write_unaligned(((v58 as u32)));
		core::ptr::copy((v36 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		v62 = (fp as u64).wrapping_add(8704);
		core::ptr::copy((v46 as u64) as *const u8, (v62 as u64) as *mut u8, 8);
		core::ptr::copy((v62 as u64) as *const u8, (v51 as u64) as *mut u8, 8);
		v65 = (fp as u64).wrapping_add(7940);
		v66 = (((v65 as u64)) as *const u32).read_unaligned();
		v67 = (v66 != 4294967295u32);
		if v67 {
			v69 = (!a2);
			if v69 {
				v72 = v69;
				break 'b5;
			} else {
				v76 = (fp as u64).wrapping_add(8452);
				v77 = (((v76 as u64)) as *const u32).read_unaligned();
				v78 = (v77 != 4294967295u32);
				v72 = v78;
				break 'b5;
			}
		} else {
			v72 = v67;
			break 'b5;
		}
	}
	'b8: {
		v73 = (a5 != 0u64);
		if v73 {
			v80 = (fp as u64).wrapping_add(8452);
			v81 = (((v80 as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 4294967295u32);
			v85 = v82;
			break 'b8;
		} else {
			v85 = v73;
			break 'b8;
		}
	}
	'b11: {
		v86 = (fp as u64).wrapping_add(9472);
		v87 = (fp as u64).wrapping_add(10240);
		ie5bcbbca0b6caf86(cx, fp.wrapping_add(18944), v3, a0, v35);
		v89 = (fp as u64).wrapping_add(31232);
		core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 24);
		core::ptr::copy((v87 as u64) as *const u8, (v86 as u64) as *mut u8, 24);
		v93 = (((v87.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v95 = ((((v87.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v96 = (fp as u64).wrapping_add(11008);
		v97 = (fp as u64).wrapping_add(11776);
		ie5bcbbca0b6caf86(cx, fp.wrapping_add(18944), v3, a0, v51);
		core::ptr::copy((v89 as u64) as *const u8, (v97 as u64) as *mut u8, 24);
		core::ptr::copy((v97 as u64) as *const u8, (v96 as u64) as *mut u8, 24);
		v102 = (((v97.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v72 {
			v106 = v93;
			break 'b11;
		} else {
			v106 = 0u32;
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v85 {
				v110 = v85;
				break 'b16;
			} else {
				if v72 {
					v114 = (!v95);
					v110 = v114;
					break 'b16;
				} else {
					v110 = v72;
					break 'b16;
				}
			}
		} else {
			v110 = a2;
			break 'b16;
		}
	}
	'b21: {
		if v110 {
			v119 = v102;
			break 'b21;
		} else {
			v119 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if v72 {
			v123 = a2;
			break 'b24;
		} else {
			v123 = v72;
			break 'b24;
		}
	}
	'b27: {
		if v123 {
			v125 = (!v95);
			v128 = v125;
			break 'b27;
		} else {
			v128 = v123;
			break 'b27;
		}
	}
	v130 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v131 = (v130 as u32);
	(v133, v134, v135) = (v3, a6, splat(0u32 as u32));
	'l28: loop {
		'b33: {
			v136 = any(&v133);
			if v136 {
				v139 = clt_r(v134, splat(v106 as u32));
				v140 = and_r(v133, v139);
				v141 = any(&v140);
				if v141 {
					'b38: {
						v144 = i2e53813d048e88a9(cx, fp.wrapping_add(18944), v140, a0, v86, v134);
						v145 = cne_r(v144, splat(4294967295u32 as u32));
						v146 = v145;
						v147 = and_r(v140, v146);
						v148 = any(&v147);
						if v148 {
							v151 = fla((fp as u64).wrapping_add(14336), 4);
							v547 = (fp as u64).wrapping_add(14336);
							v152 = i7d0dff02ff09b7f9(cx, fp.wrapping_add(18944), v147, splat64(a0 as u64), a1, a2, v144, v547);
							v154 = bsl_r(v147, cne_r(v152, splat((0i64 as i32) as u32)), v145);
							v157 = v154;
							break 'b38;
						} else {
							v157 = v145;
							break 'b38;
						}
					}
					v158 = v157;
					v159 = bic_r(v140, v158);
					v162 = bsl_r(v140, add_r(v135, bsl_r(v159, splat(0u32 as u32), splat(1u32 as u32))), v135);
					if v141 {
						v164 = add_r(v134, splat(a7 as u32));
						(v133, v134, v135) = (v140, v164, v162);
						continue 'l28;
					} else {
						(v167, v168, v169, v170) = (v3, a6, splat(0u32 as u32), v162);
						break 'b33;
					}
				} else {
					(v167, v168, v169, v170) = (v3, a6, splat(0u32 as u32), v135);
					break 'b33;
				}
			} else {
				(v167, v168, v169, v170) = (v3, a6, splat(0u32 as u32), v135);
				break 'b33;
			}
		}
		'l33: loop {
			'b41: {
				v171 = any(&v167);
				if v171 {
					v183 = clt_r(v168, splat(v119 as u32));
					v184 = and_r(v167, v183);
					v185 = any(&v184);
					if v185 {
						'b50: {
							v189 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v190 = fla((fp as u64).wrapping_add(14336), 4);
							v548 = (fp as u64).wrapping_add(14336);
							v191 = i95b0091b472f4808(cx, fp.wrapping_add(18944), v184, splat64(a0 as u64), splat64(v96 as u64), splat64(v51 as u64), v189, v168, v548);
							v195 = ceq_r(v191, splat((0i64 as i32) as u32));
							v196 = and_r(v184, v195);
							v197 = bic_r(v184, v196);
							v198 = any(&v197);
							if v198 {
								'b54: {
									if v85 {
										v208 = 1u32;
										break 'b54;
									} else {
										v208 = 0u32;
										break 'b54;
									}
								}
								v210 = bsl_r(v197, add_r(v169, splat(v208 as u32)), v169);
								if v128 {
									v213 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v215 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v216 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v217 = i6d4b43351e6242fc(cx, fp.wrapping_add(18944), v197, a0, v35, v213, v215, v216, splat((0i64 as i32) as u32), 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v131);
									v219 = bsl_r(v197, add_r(v170, v217), v170);
									(v203, v204) = (v210, v219);
									break 'b50;
								} else {
									(v203, v204) = (v210, v170);
									break 'b50;
								}
							} else {
								(v203, v204) = (v169, v170);
								break 'b50;
							}
						}
						if v185 {
							v222 = add_r(v168, splat(a7 as u32));
							(v167, v168, v169, v170) = (v184, v222, v203, v204);
							continue 'l33;
						} else {
							(v173, v174) = (v204, v203);
							break 'b41;
						}
					} else {
						(v173, v174) = (v170, v169);
						break 'b41;
					}
				} else {
					(v173, v174) = (v170, v169);
					break 'b41;
				}
			}
			'b53: {
				v175 = i761eaf2154378788(cx, fp.wrapping_add(18944), v3, v173, a6, a7, a8);
				v176 = i761eaf2154378788(cx, fp.wrapping_add(18944), v3, v174, a6, a7, a8);
				v178 = ceq_r(a6, splat(0u32 as u32));
				v179 = and_r(v3, v178);
				v180 = any(&v179);
				if v180 {
					'b57: {
						v225 = a9.wrapping_add(0u64);
						if v72 {
							v237 = i02bf252d97fbdffa(cx, fp.wrapping_add(18944), v179, a3, v175);
							v240 = v237;
							break 'b57;
						} else {
							v240 = 4294967295u32;
							break 'b57;
						}
					}
					'b66: {
						(((v225 as u64)) as *mut u32).write_unaligned(v240);
						v242 = a9.wrapping_add(4u64);
						if v85 {
							v244 = i02bf252d97fbdffa(cx, fp.wrapping_add(18944), v179, a5, v176);
							v247 = v244;
							break 'b66;
						} else {
							v247 = 4294967295u32;
							break 'b66;
						}
					}
					(((v242 as u64)) as *mut u32).write_unaligned(v247);
					break 'b53;
				} else {
					break 'b53;
				}
			}
			'b65: {
				v230 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v231 = fla((fp as u64).wrapping_add(14336), 4);
				v233 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				{ let v = splat(v233 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				if ((0u32 < v106)) {
					(v250, v251, v252) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
					'l64: loop {
						'b71: {
							v253 = add_r(splat(v250 as u32), a6);
							v254 = fla((fp as u64).wrapping_add(15872), 4);
							v549 = (fp as u64).wrapping_add(15872);
							{ let v = splat(4294967295u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v257 = clt_r(v253, splat(v106 as u32));
							v258 = and_r(v3, v257);
							v259 = bic_r(v3, v257);
							v260 = any(&v258);
							if v260 {
								v268 = i2e53813d048e88a9(cx, fp.wrapping_add(18944), v258, a0, v86, v253);
								v271 = v268;
								break 'b71;
							} else {
								v271 = splat(v23 as u32);
								break 'b71;
							}
						}
						'b78: {
							v272 = bsl_r(v259, splat(4294967295u32 as u32), v271);
							v274 = cne_r(v272, splat(4294967295u32 as u32));
							v275 = and_r(v3, v274);
							v276 = bic_r(v3, v274);
							v277 = any(&v275);
							if v277 {
								v279 = i7d0dff02ff09b7f9(cx, fp.wrapping_add(18944), v275, splat64(a0 as u64), a1, a2, v272, v549);
								v282 = v279;
								break 'b78;
							} else {
								v282 = splat(v29 as u32);
								break 'b78;
							}
						}
						'b86: {
							v283 = bsl_r(v276, splat((0i64 as i32) as u32), v282);
							v284 = fla((fp as u64).wrapping_add(16640), 8);
							v285 = cne_r(v283, splat((0i64 as i32) as u32));
							v286 = v285;
							v287 = bic_r(v3, v286);
							v288 = bsl_r(v287, splat(0u32 as u32), splat(1u32 as u32));
							v289 = fla((fp as u64).wrapping_add(16896), 8);
							i94594d00166cdb52(cx, fp.wrapping_add(18944), v3, v288, a6, a7, a8);
							v291 = fla((fp as u64).wrapping_add(22016), 8);
							cpyb((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(16896), &v3, 8);
							v294 = fla((fp as u64).wrapping_add(17152), 8);
							v298 = and_r(v285, ceq_r(v283, splat(v131 as u32)));
							v299 = bic_r(v3, v298);
							v300 = bsl_r(v299, splat(0u32 as u32), splat(1u32 as u32));
							v301 = fla((fp as u64).wrapping_add(17408), 8);
							i94594d00166cdb52(cx, fp.wrapping_add(18944), v3, v300, a6, a7, a8);
							cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(17408), &v3, 8);
							v307 = and_r(v285, splat(if ((v230 != 4294967295u32)) { u32::MAX } else { 0 }));
							v308 = and_r(v3, v307);
							v309 = any(&v308);
							if v309 {
								'b90: {
									if v309 {
										v337 = a1.wrapping_add(32u64);
										v338 = (((v337 as u64)) as *const u32).read_unaligned();
										if ((0u32 < v338)) {
											v316 = 0u32;
											'l95: loop {
												v317 = add_r(splat(v230 as u32), v251);
												v318 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
												v319 = add_r(v317, v318);
												v320 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]);
												v321 = i1fd8fb6bd1accf76(cx, fp.wrapping_add(18944), v308, a0, v320, v272, splat(v316 as u32));
												id972e81e1e14d985(cx, fp.wrapping_add(18944), v308, a3, v319, splat(v316 as u32), v321);
												if v309 {
													v344 = v316.wrapping_add(1u32);
													if v309 {
														v347 = (((v337 as u64)) as *const u32).read_unaligned();
														if ((v344 < v347)) {
															v316 = v344;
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
								v324 = add_r(splat(v230 as u32), v251);
								v325 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v326 = add_r(v324, v325);
								v328 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								sta_u32(add64(splat64(a3 as u64), add64(splat64(v328 as u64), mul64(splat64(4u64 as u64), cat_w(v326, R([vdupq_n_u32(0); 1]))))), v308, v283);
								i307ee60b98fc79a9(cx, fp.wrapping_add(20480), v308, a3, v326, v283);
								break 'b86;
							} else {
								break 'b86;
							}
						}
						'b96: {
							v313 = and_r(v3, v298);
							v314 = any(&v313);
							if v314 {
								v353 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
								v354 = add_r(v252, v353);
								v355 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								v357 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v358 = i1fd8fb6bd1accf76(cx, fp.wrapping_add(18944), v313, a0, v355, v272, splat(v357 as u32));
								v360 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v354));
								{ let i = words1(v360); stj_u64(v313, v358, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b96;
							} else {
								break 'b96;
							}
						}
						v366 = fla((fp as u64).wrapping_add(16644), 8);
						v367 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
						v368 = add_r(v251, v367);
						v369 = fla((fp as u64).wrapping_add(17156), 8);
						v370 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
						v371 = add_r(v252, v370);
						v372 = any(&v3);
						if v372 {
							v374 = v250.wrapping_add(a7);
							if v372 {
								if ((v374 < v106)) {
									(v250, v251, v252) = (v374, v368, v371);
									continue 'l64;
								} else {
									(v262, v263) = (v368, v371);
									break 'b65;
								}
							} else {
								(v262, v263) = (v368, v371);
								break 'b65;
							}
						} else {
							(v262, v263) = (v368, v371);
							break 'b65;
						}
					}
				} else {
					(v262, v263) = (splat(0u32 as u32), splat(0u32 as u32));
					break 'b65;
				}
			}
			'b73: {
				if ((0u32 < v119)) {
					(v382, v383, v384, v385) = (0u32, splat(0u32 as u32), v262, v263);
					'l72: loop {
						'b79: {
							v386 = fla((fp as u64).wrapping_add(15616), 4);
							v550 = (fp as u64).wrapping_add(15616);
							{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v3, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v3, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
							v388 = fla((fp as u64).wrapping_add(15872), 4);
							v390 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v392 = i95b0091b472f4808(cx, fp.wrapping_add(18944), v3, splat64(a0 as u64), splat64(v96 as u64), splat64(v51 as u64), v390, add_r(splat(v382 as u32), a6), v550);
							{ let v = v392; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v394 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]);
							v395 = ceq_r(v394, splat((1i64 as i32) as u32));
							v397 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v398 = (v397 != 0u32);
							v399 = and_r(v395, splat(1));
							v402 = cne_r(v399, splat(((v398 as i32)) as u32));
							v403 = bic_r(v3, v402);
							v405 = bsl_r(v403, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
							if v128 {
								v414 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								v415 = cne_r(v414, splat((0i64 as i32) as u32));
								v418 = v415;
								break 'b79;
							} else {
								v418 = splat(if v128 { u32::MAX } else { 0 });
								break 'b79;
							}
						}
						'b87: {
							v419 = v418;
							v420 = and_r(v3, v419);
							v421 = bic_r(v3, v419);
							v422 = any(&v420);
							if v422 {
								v425 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v427 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v428 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
								v430 = i6d4b43351e6242fc(cx, fp.wrapping_add(18944), v420, a0, v35, v425, v427, v428, v405, 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v131);
								v433 = v430;
								break 'b87;
							} else {
								v433 = splat(v23 as u32);
								break 'b87;
							}
						}
						'b97: {
							v435 = bsl_r(v421, splat(0u32 as u32), v433);
							v436 = fla((fp as u64).wrapping_add(16640), 8);
							if v85 {
								v438 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								v439 = cne_r(v438, splat((0i64 as i32) as u32));
								v442 = v439;
								break 'b97;
							} else {
								v442 = splat(if v85 { u32::MAX } else { 0 });
								break 'b97;
							}
						}
						'b108: {
							v443 = v442;
							v444 = bic_r(v3, v443);
							v445 = bsl_r(v444, splat(0u32 as u32), splat(1u32 as u32));
							v446 = fla((fp as u64).wrapping_add(16896), 8);
							i94594d00166cdb52(cx, fp.wrapping_add(18944), v3, v445, a6, a7, a8);
							v448 = fla((fp as u64).wrapping_add(22016), 8);
							cpyb((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(16896), &v3, 8);
							v451 = fla((fp as u64).wrapping_add(17152), 8);
							v452 = v435;
							v453 = fla((fp as u64).wrapping_add(17408), 8);
							i94594d00166cdb52(cx, fp.wrapping_add(18944), v3, v452, a6, a7, a8);
							cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(17408), &v3, 8);
							v457 = fla((fp as u64).wrapping_add(17920), 8);
							v458 = v405;
							v461 = ceq_r(v458, splat(v131 as u32));
							v462 = bic_r(v3, v461);
							v463 = bsl_r(v462, splat(0u32 as u32), v452);
							v464 = fla((fp as u64).wrapping_add(18176), 8);
							i94594d00166cdb52(cx, fp.wrapping_add(18944), v3, v463, a6, a7, a8);
							cpyb((fp as u64).wrapping_add(18176), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(18176), &v3, 8);
							if v85 {
								v469 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								v470 = cne_r(v469, splat((0i64 as i32) as u32));
								v473 = v470;
								break 'b108;
							} else {
								v473 = splat(if v85 { u32::MAX } else { 0 });
								break 'b108;
							}
						}
						'b115: {
							v474 = v473;
							v475 = and_r(v3, v474);
							v476 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]);
							v479 = and_r(v473, cne_r(v476, splat(4294967295u32 as u32)));
							v480 = and_r(v3, v479);
							v481 = any(&v480);
							if v481 {
								v483 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								v484 = add_r(v483, v383);
								v485 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v486 = add_r(v484, v485);
								v487 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
								id972e81e1e14d985(cx, fp.wrapping_add(18944), v480, a5, v486, splat(0u32 as u32), v487);
								v489 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								v490 = add_r(v489, v383);
								v491 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v492 = add_r(v490, v491);
								v493 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								v495 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								sta_u32(add64(splat64(a5 as u64), add64(splat64(v495 as u64), mul64(splat64(4u64 as u64), cat_w(v492, R([vdupq_n_u32(0); 1]))))), v480, v493);
								i307ee60b98fc79a9(cx, fp.wrapping_add(20480), v480, a5, v492, v493);
								break 'b115;
							} else {
								break 'b115;
							}
						}
						'b120: {
							v506 = cne_r(v452, splat(0u32 as u32));
							v507 = and_r(v3, v506);
							v508 = any(&v507);
							if v508 {
								'b121: {
									v511 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v513 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v514 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									if ((v230 != 4294967295u32)) {
										v531 = a3;
										break 'b121;
									} else {
										v531 = 0u64;
										break 'b121;
									}
								}
								v532 = add_r(splat(v230 as u32), v384);
								v533 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
								v534 = add_r(v532, v533);
								v535 = ld_u32(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 8);
								v537 = i6d4b43351e6242fc(cx, fp.wrapping_add(18944), v507, a0, v35, v511, v513, v514, v458, v531, v534, a4, add_r(v385, v535), v131);
								break 'b120;
							} else {
								break 'b120;
							}
						}
						v518 = fla((fp as u64).wrapping_add(16644), 8);
						v519 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
						v520 = add_r(v383, v519);
						v521 = fla((fp as u64).wrapping_add(17156), 8);
						v522 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
						v523 = add_r(v384, v522);
						v524 = fla((fp as u64).wrapping_add(17924), 8);
						v525 = ld_u32(((fp as u64).wrapping_add(17924)) as *const u8, iota(0), 8);
						v526 = add_r(v385, v525);
						v527 = any(&v3);
						if v527 {
							v539 = v382.wrapping_add(a7);
							if v527 {
								if ((v539 < v119)) {
									(v382, v383, v384, v385) = (v539, v520, v523, v526);
									continue 'l72;
								} else {
									v407 = v526;
									break 'b73;
								}
							} else {
								v407 = v526;
								break 'b73;
							}
						} else {
							v407 = v526;
							break 'b73;
						}
					}
				} else {
					v407 = v263;
					break 'b73;
				}
			}
			v409 = (words1(v407)[first(&v3) & 15] as u32);
			v410 = idf28b044e0f1105a(cx, fp.wrapping_add(18944), v3, a4, v409, a6, a7, a8);
			return ;
		}
	}
}

/// `uglycl_gate_run_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i142ecc39ddb0eaa4(cx: Cx) {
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
	i69c6583226208b94(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `member_kill`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1493dd37632b4de6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: u64;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v129: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v130: bool;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v132: R<1>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v159: u32;
	let mut v162: R<1>;
	'b5: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v18 = (l64(a0)[first(&v3) & 15] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a1)[first(&v3) & 15] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v30 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v3), R([vdupq_n_u32(0); 1]));
				v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
				v33 = and_r(v3, v32);
				v34 = any(&v33);
				if v34 {
					v40 = add64(a1, splat64(16u64 as u64));
					v41 = lda_u64(v40, v33);
					v42 = lda_u64(v40, v33);
					v44 = lda_u32_o(add64(v42, splat64(8u64 as u64)), v33);
					v46 = i7dee85b540141b25(cx, fp.wrapping_add(35840), v33, v41, 0u32, add_r(v44, a2), splat(1u32 as u32), 0u64);
					v48 = lo::<1, 2>(v46);
					(v51, v52) = (v33, v48);
					break 'b6;
				} else {
					(v51, v52) = (v7, splat(v10 as u32));
					break 'b6;
				}
			}
			v53 = bic_r(v3, v51);
			v54 = any(&v53);
			if v54 {
				'b11: {
					v56 = lda_u64(a1, v53);
					v57 = i96e7b9d9d000cec9(cx, fp.wrapping_add(34304), v53, v56, a2);
					v58 = ceq_r(v57, R([vdupq_n_u32(0); 1]));
					v59 = v58;
					v60 = bic_r(v53, v59);
					v61 = any(&v60);
					if v61 {
						v64 = lda_u64(a1, v60);
						v65 = id12fdebe1c122801(cx, fp.wrapping_add(34304), v60, v64, a2);
						v67 = bsl_r(v60, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v65.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v58);
						v70 = v67;
						break 'b11;
					} else {
						v70 = v58;
						break 'b11;
					}
				}
				v71 = v70;
				v72 = and_r(v53, v71);
				v73 = bsl_r(v72, splat(4294967295u32 as u32), v52);
				v74 = orr_r(v51, v72);
				v75 = bic_r(v53, v74);
				v76 = any(&v75);
				if v76 {
					'b16: {
						v78 = fla((fp as u64).wrapping_add(8448), 384);
						v80 = lda_u32(add64(a1, splat64(52u64 as u64)), v75);
						v81 = lda_u64(a1, v75);
						v82 = add64(a1, splat64(56u64 as u64));
						v83 = lda_u32(v82, v75);
						v84 = fla((fp as u64).wrapping_add(20736), 384);
						v85 = (l64(a0)[first(&v75) & 15] as u64);
						v87 = eq64(a0, splat64(v85 as u64));
						v88 = bic_r(v75, v87);
						v89 = (l64(v81)[first(&v75) & 15] as u64);
						v91 = eq64(v81, splat64(v89 as u64));
						v92 = bic_r(v75, v91);
						v93 = orr_r(v88, v92);
						v94 = any(&v93);
						if v94 {
							i0b134c54e8c08fb1(cx, fp.wrapping_add(34304), v75, a0, v80, v81, a2, v83);
							v98 = fla((fp as u64).wrapping_add(53760), 384);
							cpyb((fp as u64).wrapping_add(20736), (fp as u64).wrapping_add(53760), &v75, 384);
							break 'b16;
						} else {
							i5ee7c96eec53e68b(cx, fp.wrapping_add(34304), v75, v85, v80, v89, a2, v83);
							v102 = fla((fp as u64).wrapping_add(53760), 384);
							cpyb((fp as u64).wrapping_add(20736), (fp as u64).wrapping_add(53760), &v75, 384);
							break 'b16;
						}
					}
					cpyb((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(20736), &v75, 384);
					v106 = ie3d6360d3941fab9(cx, fp.wrapping_add(34304), v75, v78);
					(v108, v109, v110, v111) = (v75, v106, v74, v73);
					'l17: loop {
						'b22: {
							v112 = any(&v108);
							if v112 {
								v120 = cne_r(v109, splat(4294967295u32 as u32));
								v121 = and_r(v108, v120);
								v122 = any(&v121);
								if v122 {
									(v127, v128, v129) = (v121, 0u32, splat(if true { u32::MAX } else { 0 }));
									'l23: loop {
										'b28: {
											v130 = any(&v127);
											if v130 {
												v141 = lda_u32(v82, v127);
												v144 = and_r(clt_r(splat(v128 as u32), v141), v129);
												v145 = and_r(v127, v144);
												v146 = any(&v145);
												if v146 {
													v150 = ie6d96a5e0bdeb7db(cx, fp.wrapping_add(34304), v145, add64(v78, splat64(184u64 as u64)), v109, splat(v128 as u32));
													v151 = lda_u64(a1, v145);
													v152 = ifb7e67ff3bb3790c(cx, fp.wrapping_add(34304), v145, v151, a2, splat(v128 as u32));
													v154 = bsl_r(v145, eq64(v150, v152), v129);
													v155 = bic_r(v145, v110);
													v156 = any(&v155);
													if v156 {
														v159 = v128.wrapping_add(1u32);
														(v127, v128, v129) = (v155, v159, v154);
														continue 'l23;
													} else {
														v132 = v154;
														break 'b28;
													}
												} else {
													v132 = v129;
													break 'b28;
												}
											} else {
												v132 = v129;
												break 'b28;
											}
										}
										v133 = bic_r(v121, v110);
										v134 = v132;
										v135 = and_r(v133, v134);
										v136 = bsl_r(v135, v109, v111);
										v137 = orr_r(v110, v135);
										v138 = bic_r(v121, v137);
										v139 = any(&v138);
										if v139 {
											v162 = ie3d6360d3941fab9(cx, fp.wrapping_add(34304), v138, v78);
											(v108, v109, v110, v111) = (v138, v162, v137, v136);
											continue 'l17;
										} else {
											(v114, v115) = (v137, v136);
											break 'b22;
										}
									}
								} else {
									(v114, v115) = (v110, v111);
									break 'b22;
								}
							} else {
								(v114, v115) = (v110, v111);
								break 'b22;
							}
						}
						v116 = bic_r(v75, v114);
						v117 = bsl_r(v116, splat(4294967295u32 as u32), v115);
						v38 = v117;
						break 'b5;
					}
				} else {
					v38 = v73;
					break 'b5;
				}
			} else {
				v38 = v52;
				break 'b5;
			}
		} else {
			v36 = i65f88c68362ad51b(cx, fp.wrapping_add(0), v3, v18, v22, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `wv_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14ef264c289251a0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<1>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v66: R<1>;
	let mut v57: u32;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v80: R<1>;
	let mut v68: bool;
	let mut v70: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 1])));
					if ((v27 == 3u32)) {
						v66 = splat(0u32 as u32);
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a1), splat(v27 as u32))));
						v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v61), 1);
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words1(v29); stj_u32(v2, v66, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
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
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v34, 1, v2, mul_r(v44, a4));
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v80, 1, v51, a6);
		return ;
	} else {
		return ;
	}
}

/// `ch_pv_step`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i150b1e29a6aa6e1e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: R<1>;
	let mut v15: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: i64;
	let mut v27: i64;
	let mut v29: u32;
	let mut v35: u32;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v50: bool;
	let mut v52: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v55: R<1>;
	let mut v62: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	'b5: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v22 = (((a2.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a2 as u64)) as *const i64).read_unaligned();
		v27 = (((a2.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v29 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v22 == 2u32)) {
			v35 = (((a1.wrapping_add(((v24.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v35 != 0u32)) {
				v40 = ceq_r(a3, splat(0u32 as u32));
				v41 = and_r(v3, v40);
				v42 = bic_r(v3, v41);
				v43 = sub_r(a3, splat(1u32 as u32));
				(v46, v47, v48, v49) = (v42, v41, v43, 4294967294u32);
				break 'b5;
			} else {
				(v46, v47, v48, v49) = (v3, v12, a3, v15);
				break 'b5;
			}
		} else {
			(v46, v47, v48, v49) = (v3, v12, a3, v15);
			break 'b5;
		}
	}
	'b9: {
		v50 = any(&v46);
		if v50 {
			v52 = i9fea9d8b6c133d13(cx, fp.wrapping_add(10240), v46, a0, v25, v27, true, (0i64 as i64), (0i64 as i64));
			(v57, v58, v59, v60, v61) = (v46, v52, v47, v48, splat(v49 as u32));
			'l8: loop {
				'b14: {
					v62 = any(&v57);
					if v62 {
						v70 = cne_r(v58, splat(4294967295u32 as u32));
						v71 = and_r(v57, v70);
						v72 = any(&v71);
						if v72 {
							v75 = i85bc1722a5e6dbd2(cx, fp.wrapping_add(10240), v71, a0, a1, v22, v24, v58);
							v77 = ceq_r(v75, R([vdupq_n_u32(0); 1]));
							v78 = and_r(v71, v77);
							v79 = bic_r(v71, v78);
							v80 = bic_r(v79, v59);
							v82 = ceq_r(v60, splat(0u32 as u32));
							v83 = and_r(v80, v82);
							v84 = bsl_r(v83, v58, v61);
							v85 = orr_r(v59, v83);
							v86 = bic_r(v80, v78);
							v87 = bic_r(v86, v85);
							v89 = bsl_r(v87, sub_r(v60, splat(1u32 as u32)), v60);
							v90 = bic_r(v71, v85);
							v91 = any(&v90);
							if v91 {
								v94 = ie68c4c765a5a1558(cx, fp.wrapping_add(17920), v90, a0, v29, v58, 2u32);
								v95 = ie68c4c765a5a1558(cx, fp.wrapping_add(17920), v90, a0, v29, v58, 3u32);
								v96 = i465ded3001cf4b2f(cx, fp.wrapping_add(10240), v90, a0, v25, v27, false, v94, v95);
								(v57, v58, v59, v60, v61) = (v90, v96, v85, v89, v84);
								continue 'l8;
							} else {
								(v64, v65) = (v85, v84);
								break 'b14;
							}
						} else {
							(v64, v65) = (v59, v61);
							break 'b14;
						}
					} else {
						(v64, v65) = (v59, v61);
						break 'b14;
					}
				}
				v66 = bic_r(v46, v64);
				v67 = bsl_r(v66, splat(4294967295u32 as u32), v65);
				v55 = v67;
				break 'b9;
			}
		} else {
			v55 = splat(v49 as u32);
			break 'b9;
		}
	}
	return v55;
}

/// `part_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i151039b2f0ee9b1d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	v0 = k;
	v13 = lda_u64(a0, v0);
	v14 = add64(a0, splat64(56u64 as u64));
	v15 = lda_u32(v14, v0);
	v20 = lda_u32_o(add64(v13, cat_w(add_r(v15, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
	v21 = lda_u64(a0, v0);
	v22 = lda_u32(v14, v0);
	v28 = lda_u32_o(add64(v21, cat_w(add_r(v22, mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v29 = lda_u64(a0, v0);
	v30 = add64(a0, splat64(48u64 as u64));
	v31 = lda_u32(v30, v0);
	v36 = lda_u32_o(add64(v29, cat_w(add_r(v31, mul_r(splat(4u32 as u32), v20)), R([vdupq_n_u32(0); 1]))), v0);
	v37 = lda_u64(a0, v0);
	v38 = lda_u32(v30, v0);
	v43 = lda_u32_o(add64(v37, cat_w(add_r(v38, mul_r(splat(4u32 as u32), v28)), R([vdupq_n_u32(0); 1]))), v0);
	v44 = sub_r(v43, v36);
	v46 = sub_r(sub_r(v28, v20), v44);
	v47 = sub_r(v20, v36);
	v48 = fla((fp as u64).wrapping_add(3072), 4);
	{ let v = v20; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = v28; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = v36; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = v44; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = v46; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = v47; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	return ;
}

/// `sk_decode_in`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1604cf4f3f8abe52(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> bool {
	let mut v11: R<1>;
	let mut v18: R<1>;
	let mut v36: bool;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u8;
	let mut v59: bool;
	let mut v53: u8;
	let mut v54: u32;
	let mut v56: u64;
	let mut v61: u32;
	let mut v62: u64;
	let mut v64: u64;
	let mut v65: u8;
	let mut v67: bool;
	let mut v69: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: i64;
	let mut v96: u32;
	let mut v92: u64;
	let mut v93: bool;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v150: u64;
	let mut v151: u64;
	let mut v153: i64;
	let mut v113: bool;
	let mut v118: u32;
	let mut v171: u32;
	let mut v247: u64;
	let mut v249: bool;
	let mut v399: u32;
	let mut v401: bool;
	let mut v404: bool;
	let mut v119: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: i64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v172: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v253: R<1>;
	let mut v254: u64;
	let mut v255: bool;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v405: bool;
	let mut v178: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v256: u64;
	let mut v257: i64;
	let mut v258: u64;
	let mut v259: bool;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v330: u32;
	let mut v190: u64;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v269: bool;
	let mut v272: bool;
	let mut v331: u64;
	let mut v297: bool;
	let mut v337: u32;
	let mut v345: u64;
	let mut v346: u64;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v294: bool;
	let mut v349: u64;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v200: R<1>;
	let mut v227: R<1>;
	let mut v228: u64;
	let mut v229: bool;
	let mut v211: u64;
	let mut v212: u64;
	let mut v213: u64;
	let mut v216: u64;
	let mut v219: u64;
	let mut v222: u64;
	let mut v223: u64;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v283: u64;
	let mut v233: u64;
	let mut v305: u64;
	let mut v359: R<1>;
	let mut v379: R<1>;
	let mut v380: u64;
	let mut v381: bool;
	let mut v370: u64;
	let mut v371: u64;
	let mut v374: u64;
	let mut v375: u64;
	let mut v306: u64;
	let mut v307: i64;
	let mut v308: u64;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v315: u64;
	let mut v385: u64;
	'b3: {
		v11 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v36 = false;
		v39 = (fp as u64).wrapping_add(1280);
		core::ptr::write_bytes((v39 as u64) as *mut u8, 0, 24);
		(((v39 as u64)) as *mut u64).write_unaligned(a1);
		v42 = (fp as u64).wrapping_add(1288);
		(((v42 as u64)) as *mut u32).write_unaligned(a2);
		v44 = (fp as u64).wrapping_add(1292);
		(((v44 as u64)) as *mut u32).write_unaligned(a3);
		v46 = (fp as u64).wrapping_add(1296);
		(((v46 as u64)) as *mut u8).write_unaligned((true as u8));
		v48 = i0c5c49a0392bc3e0(cx, fp.wrapping_add(4608), v11, v39);
		if ((((v48 as u32)) != 1u32)) {
			v59 = false;
			break 'b3;
		} else {
			v53 = i0c5c49a0392bc3e0(cx, fp.wrapping_add(4608), v11, v39);
			v54 = (v53 as u32);
			if4da59fd5760bac9(cx, fp.wrapping_add(4608), v11, a0);
			v56 = i802ffa320b2699e9(cx, fp.wrapping_add(4608), v11, v39);
			(((a0 as u64)) as *mut u64).write_unaligned(v56);
			v61 = 0u32;
			'l4: loop {
				'b9: {
					v62 = a0.wrapping_add(80u64);
					v64 = v62.wrapping_add(((v61 as u64)));
					v65 = i0c5c49a0392bc3e0(cx, fp.wrapping_add(4608), v11, v39);
					(((v64 as u64)) as *mut u8).write_unaligned(v65);
					v67 = any(&v11);
					if v67 {
						v69 = v61.wrapping_add(1u32);
						if v67 {
							if ((v69 < 256u32)) {
								v61 = v69;
								continue 'l4;
							} else {
								v77 = 0u32;
								break 'b9;
							}
						} else {
							v77 = 0u32;
							break 'b9;
						}
					} else {
						v77 = 0u32;
						break 'b9;
					}
				}
				'l9: loop {
					'b16: {
						v78 = a0.wrapping_add(336u64);
						v81 = v78.wrapping_add((((v77 as u64)).wrapping_mul(4u64)));
						v82 = i802ffa320b2699e9(cx, fp.wrapping_add(4608), v11, v39);
						v84 = (v82.wrapping_shr(1u64 as u32) as i64);
						(((v81 as u64)) as *mut i32).write_unaligned(((((v84 ^ (((((v82 & 1u64)) as i64)).wrapping_neg()))) as i32)));
						if v67 {
							v96 = v77.wrapping_add(1u32);
							if v67 {
								if ((v96 < 256u32)) {
									v77 = v96;
									continue 'l9;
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
					v92 = i802ffa320b2699e9(cx, fp.wrapping_add(4608), v11, v39);
					v93 = ((((v46 as u64)) as *const u8).read_unaligned() != 0);
					if ((!v93)) {
						v59 = false;
						break 'b3;
					} else {
						'b27: {
							if ((v54 == 0u32)) {
								if ((v92 > 64u64)) {
									(v111, v112) = (v18, false);
									break 'b27;
								} else {
									if ((0u64 < v92)) {
										v118 = 0u32;
										'l36: loop {
											v119 = a0.wrapping_add(1360u64);
											v122 = v119.wrapping_add((((v118 as u64)).wrapping_mul(16u64)));
											v123 = v122.wrapping_add(0u64);
											v124 = i802ffa320b2699e9(cx, fp.wrapping_add(4608), v11, v39);
											v126 = (v124.wrapping_shr(1u64 as u32) as i64);
											(((v123 as u64)) as *mut i64).write_unaligned(((v126 ^ (((((v124 & 1u64)) as i64)).wrapping_neg()))));
											v132 = v122.wrapping_add(8u64);
											v133 = i802ffa320b2699e9(cx, fp.wrapping_add(4608), v11, v39);
											(((v132 as u64)) as *mut i64).write_unaligned(((v133 as i64)));
											v136 = a0.wrapping_add(16u64);
											v137 = v118.wrapping_add(1u32);
											v138 = (v137 as u64);
											(((v136 as u64)) as *mut u64).write_unaligned(v138);
											if v67 {
												if v67 {
													if ((v138 < v92)) {
														v118 = v137;
														continue 'l36;
													} else {
														(v111, v112) = (v11, v36);
														break 'b27;
													}
												} else {
													(v111, v112) = (v11, v36);
													break 'b27;
												}
											} else {
												(v111, v112) = (v11, v36);
												break 'b27;
											}
										}
									} else {
										(v111, v112) = (v11, v36);
										break 'b27;
									}
								}
							} else {
								if ((v54 == 1u32)) {
									'b38: {
										v150 = a0.wrapping_add(24u64);
										v151 = i802ffa320b2699e9(cx, fp.wrapping_add(4608), v11, v39);
										v153 = (v151.wrapping_shr(1u64 as u32) as i64);
										(((v150 as u64)) as *mut i64).write_unaligned(((v153 ^ (((((v151 & 1u64)) as i64)).wrapping_neg()))));
										if ((!a4)) {
											v171 = 0u32;
											'l37: loop {
												v172 = a0.wrapping_add(2384u64);
												(((v172.wrapping_add((((v171 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
												if v67 {
													v178 = v171.wrapping_add(1u32);
													if v67 {
														if ((v178 < 4096u32)) {
															v171 = v178;
															continue 'l37;
														} else {
															break 'b38;
														}
													} else {
														break 'b38;
													}
												} else {
													break 'b38;
												}
											}
										} else {
											break 'b38;
										}
									}
									'b59: {
										v165 = a0.wrapping_add(32u64);
										v166 = a0.wrapping_add(40u64);
										(((v166 as u64)) as *mut u64).write_unaligned(0u64);
										(((v165 as u64)) as *mut u64).write_unaligned(0u64);
										if ((0u64 < v92)) {
											(v186, v187, v188, v189) = (0u64, 0u64, v18, v36);
											'l58: loop {
												'b105: {
													'b93: {
														'b83: {
															v190 = i802ffa320b2699e9(cx, fp.wrapping_add(4608), v11, v39);
															if ((v186 > 0u64)) {
																if ((v190 == 0u64)) {
																	break 'b93;
																} else {
																	break 'b83;
																}
															} else {
																break 'b83;
															}
														}
														if ((v190 >= 4096u64.wrapping_sub(v187))) {
															break 'b93;
														} else {
															v211 = v187.wrapping_add(v190);
															v212 = i802ffa320b2699e9(cx, fp.wrapping_add(4608), v11, v39);
															v213 = a0.wrapping_add(2384u64);
															v216 = v213.wrapping_add((((v211 as u64)).wrapping_mul(4u64)));
															(((v216 as u64)) as *mut u32).write_unaligned(((v212 as u32)));
															v219 = (((v165 as u64)) as *const u64).read_unaligned();
															(((v165 as u64)) as *mut u64).write_unaligned(v219.wrapping_add(1u64));
															v222 = v212.wrapping_mul(v212);
															v223 = (((v166 as u64)) as *const u64).read_unaligned();
															(((v166 as u64)) as *mut u64).write_unaligned(v223.wrapping_add(v222));
															(v227, v228, v229) = (v188, v211, v189);
															break 'b105;
														}
													}
													v200 = orr_r(v188, v11);
													(v227, v228, v229) = (v200, v187, false);
													break 'b105;
												}
												v230 = bic_r(v11, v227);
												v231 = any(&v230);
												if v231 {
													v233 = v186.wrapping_add(1u64);
													if v231 {
														if ((v233 < v92)) {
															(v186, v187, v188, v189) = (v233, v228, v227, v229);
															continue 'l58;
														} else {
															(v193, v194) = (v227, v229);
															break 'b59;
														}
													} else {
														(v193, v194) = (v227, v229);
														break 'b59;
													}
												} else {
													(v193, v194) = (v227, v229);
													break 'b59;
												}
											}
										} else {
											(v193, v194) = (v18, v36);
											break 'b59;
										}
									}
									v195 = bic_r(v11, v193);
									v196 = any(&v195);
									if v196 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v111, v112) = (v195, v194);
										break 'b27;
									} else {
										(v111, v112) = (v195, v194);
										break 'b27;
									}
								} else {
									if ((v54 == 2u32)) {
										'b51: {
											v247 = (fp as u64).wrapping_add(2560);
											core::ptr::copy((v39 as u64) as *const u8, (v247 as u64) as *mut u8, 24);
											v249 = (0u64 < v92);
											if v249 {
												(v253, v254, v255) = (v18, 0u64, v36);
												'l50: loop {
													'b74: {
														v256 = i802ffa320b2699e9(cx, fp.wrapping_add(4608), v11, v39);
														v257 = (v256 as i64);
														v258 = i802ffa320b2699e9(cx, fp.wrapping_add(4608), v11, v39);
														v259 = (v257 >= (0i64 as i64));
														if v259 {
															v269 = (((v257 as u64)) < 4294967296u64);
															v272 = v269;
															break 'b74;
														} else {
															v272 = v259;
															break 'b74;
														}
													}
													'b96: {
														if ((!v272)) {
															v275 = orr_r(v253, v11);
															(v278, v279) = (v275, false);
															break 'b96;
														} else {
															(v278, v279) = (v253, v255);
															break 'b96;
														}
													}
													v280 = bic_r(v11, v278);
													v281 = any(&v280);
													if v281 {
														v283 = v254.wrapping_add(1u64);
														if v281 {
															if ((v283 < v92)) {
																(v253, v254, v255) = (v278, v283, v279);
																continue 'l50;
															} else {
																(v261, v262) = (v278, v279);
																break 'b51;
															}
														} else {
															(v261, v262) = (v278, v279);
															break 'b51;
														}
													} else {
														(v261, v262) = (v278, v279);
														break 'b51;
													}
												}
											} else {
												(v261, v262) = (v18, v36);
												break 'b51;
											}
										}
										v263 = bic_r(v11, v261);
										v264 = any(&v263);
										if v264 {
											'b86: {
												if ((v92 > 1024u64)) {
													break 'b86;
												} else {
													v297 = ((((v46 as u64)) as *const u8).read_unaligned() != 0);
													if ((!v297)) {
														break 'b86;
													} else {
														if v264 {
															ia55b6633c41b03d4(cx, fp.wrapping_add(4608), v263, a0);
															if v264 {
																if v249 {
																	v305 = 0u64;
																	'l126: loop {
																		v306 = i802ffa320b2699e9(cx, fp.wrapping_add(4608), v263, v247);
																		v307 = (v306 as i64);
																		v308 = i802ffa320b2699e9(cx, fp.wrapping_add(4608), v263, v247);
																		ie9702f4178e61770(cx, fp.wrapping_add(4608), v263, a0, v307, v308);
																		if v264 {
																			v315 = v305.wrapping_add(1u64);
																			if v264 {
																				if ((v315 < v92)) {
																					v305 = v315;
																					continue 'l126;
																				} else {
																					(v111, v112) = (v263, v262);
																					break 'b27;
																				}
																			} else {
																				(v111, v112) = (v263, v262);
																				break 'b27;
																			}
																		} else {
																			(v111, v112) = (v263, v262);
																			break 'b27;
																		}
																	}
																} else {
																	(v111, v112) = (v263, v262);
																	break 'b27;
																}
															} else {
																(v111, v112) = (v263, v262);
																break 'b27;
															}
														} else {
															(v111, v112) = (v263, v262);
															break 'b27;
														}
													}
												}
											}
											v294 = if any(&v263) { false } else { v262 };
											(v111, v112) = (v18, v294);
											break 'b27;
										} else {
											(v111, v112) = (v263, v262);
											break 'b27;
										}
									} else {
										if ((v54 == 3u32)) {
											'b65: {
												if ((!a4)) {
													v330 = 0u32;
													'l64: loop {
														v331 = a0.wrapping_add(51536u64);
														(((v331.wrapping_add((((v330 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v67 {
															v337 = v330.wrapping_add(1u32);
															if v67 {
																if ((v337 < 8192u32)) {
																	v330 = v337;
																	continue 'l64;
																} else {
																	break 'b65;
																}
															} else {
																break 'b65;
															}
														} else {
															break 'b65;
														}
													}
												} else {
													break 'b65;
												}
											}
											'b92: {
												if ((0u64 < v92)) {
													(v345, v346, v347, v348) = (0u64, 0u64, v18, v36);
													'l91: loop {
														'b127: {
															'b119: {
																'b112: {
																	v349 = i802ffa320b2699e9(cx, fp.wrapping_add(4608), v11, v39);
																	if ((v345 > 0u64)) {
																		if ((v349 == 0u64)) {
																			break 'b119;
																		} else {
																			break 'b112;
																		}
																	} else {
																		break 'b112;
																	}
																}
																if ((v349 >= 8192u64.wrapping_sub(v346))) {
																	break 'b119;
																} else {
																	v370 = v346.wrapping_add(v349);
																	v371 = a0.wrapping_add(51536u64);
																	v374 = v371.wrapping_add((((v370 as u64)).wrapping_mul(4u64)));
																	v375 = i802ffa320b2699e9(cx, fp.wrapping_add(4608), v11, v39);
																	(((v374 as u64)) as *mut u32).write_unaligned(((v375 as u32)));
																	(v379, v380, v381) = (v347, v370, v348);
																	break 'b127;
																}
															}
															v359 = orr_r(v347, v11);
															(v379, v380, v381) = (v359, v346, false);
															break 'b127;
														}
														v382 = bic_r(v11, v379);
														v383 = any(&v382);
														if v383 {
															v385 = v345.wrapping_add(1u64);
															if v383 {
																if ((v385 < v92)) {
																	(v345, v346, v347, v348) = (v385, v380, v379, v381);
																	continue 'l91;
																} else {
																	(v352, v353) = (v379, v381);
																	break 'b92;
																}
															} else {
																(v352, v353) = (v379, v381);
																break 'b92;
															}
														} else {
															(v352, v353) = (v379, v381);
															break 'b92;
														}
													}
												} else {
													(v352, v353) = (v18, v36);
													break 'b92;
												}
											}
											v354 = bic_r(v11, v352);
											v355 = any(&v354);
											if v355 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v111, v112) = (v354, v353);
												break 'b27;
											} else {
												(v111, v112) = (v354, v353);
												break 'b27;
											}
										} else {
											v59 = false;
											break 'b3;
										}
									}
								}
							}
						}
						'b43: {
							v113 = ((((base_on(&v111, (v46 as u64)) as u64)) as *const u8).read_unaligned() != 0);
							if v113 {
								v399 = (((base_on(&v111, (v42 as u64)) as u64)) as *const u32).read_unaligned();
								v401 = if any(&v111) { ((v399 == a3)) } else { v113 };
								v404 = v401;
								break 'b43;
							} else {
								v404 = v113;
								break 'b43;
							}
						}
						v405 = if any(&v111) { v404 } else { v112 };
						v59 = v405;
						break 'b3;
					}
				}
			}
		}
	}
	return v59;
}

/// `order_rank`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i161b6e7488380784(cx: Cx) {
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
	i7a54de62a74a13d0(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `enc_slope`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i162a812318baebea(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v6: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v122: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	'b3: {
		v6 = k;
		v17 = clt_r(a2, splat(2u32 as u32));
		v18 = and_r(v6, v17);
		v19 = bic_r(v6, v18);
		v20 = any(&v19);
		if v20 {
			v22 = fla((fp as u64).wrapping_add(768), 4);
			v23 = fla((fp as u64).wrapping_add(7424), 4);
			{ let v: R<2> = a1; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
			v26 = fla((fp as u64).wrapping_add(7680), 4);
			{ let v: R<2> = sar64(a1, ((63i64 as i64) as u32) % 64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
			v29 = fla((fp as u64).wrapping_add(8192), 4);
			cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v19, 16);
			v31 = fla((fp as u64).wrapping_add(1792), 4);
			cpyw((fp as u64).wrapping_add(1792), (fp as u64).wrapping_add(8192), &v19, 16);
			{ let v: R<2> = a0; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
			{ let v: R<2> = sar64(a0, ((63i64 as i64) as u32) % 64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
			cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v19, 16);
			v38 = fla((fp as u64).wrapping_add(2304), 4);
			cpyw((fp as u64).wrapping_add(2304), (fp as u64).wrapping_add(8192), &v19, 16);
			v40 = fla((fp as u64).wrapping_add(7168), 4);
			cpyw((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(1792), &v19, 16);
			v42 = fla((fp as u64).wrapping_add(7680), 4);
			cpyw((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(2304), &v19, 16);
			v44 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			v45 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			v46 = sub64(v44, v45);
			v47 = fla((fp as u64).wrapping_add(7424), 4);
			v48 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			v49 = v48;
			v50 = fla((fp as u64).wrapping_add(7936), 4);
			v51 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			v53 = sub64(v49, v51);
			v54 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			v55 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			v57 = lt64(v54, v55);
			v58 = bic_r(v19, v57);
			v62 = sub64(v53, cat_w(bsl_r(v58, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1])));
			v63 = fla((fp as u64).wrapping_add(8704), 4);
			v64 = add64(v63, splat64(0u64 as u64));
			{ let v: R<2> = v46; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
			v66 = add64(v63, splat64(256u64 as u64));
			{ let v: R<2> = v62; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
			v68 = fla((fp as u64).wrapping_add(1280), 4);
			cpyw((fp as u64).wrapping_add(1280), (fp as u64).wrapping_add(8704), &v19, 16);
			cpyw((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(1280), &v19, 16);
			v72 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1280).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1280).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			v73 = lt64s(v72, splat64((0i64 as i64) as u64));
			{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
			{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
			cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v19, 16);
			v77 = fla((fp as u64).wrapping_add(4096), 4);
			cpyw((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(8192), &v19, 16);
			cpyw((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(4096), &v19, 16);
			cpyw((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(768), &v19, 16);
			v81 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			v82 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			v83 = sub64(v81, v82);
			v84 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			v85 = v84;
			v86 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			v88 = sub64(v85, v86);
			v89 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			v90 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			v92 = lt64(v89, v90);
			v93 = bic_r(v19, v92);
			v97 = sub64(v88, cat_w(bsl_r(v93, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1])));
			{ let v: R<2> = v83; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
			{ let v: R<2> = v97; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
			v100 = fla((fp as u64).wrapping_add(3584), 4);
			cpyw((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(8704), &v19, 16);
			cpyw((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(3584), &v19, 16);
			v103 = fla((fp as u64).wrapping_add(7936), 4);
			cpyw((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(768), &v19, 16);
			v105 = v73;
			v106 = and_r(v19, v105);
			v107 = bic_r(v19, v105);
			v108 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			v109 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			v111 = bsl_w(v107, v109, v108);
			v112 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			v113 = fla((fp as u64).wrapping_add(8192), 4);
			v114 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			v115 = bsl_w(v107, v114, v112);
			v116 = fla((fp as u64).wrapping_add(9216), 4);
			v117 = v111;
			{ let v: R<2> = v117; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
			{ let v: R<2> = v115; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v19, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
			v122 = fla((fp as u64).wrapping_add(3072), 4);
			cpyw((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(9216), &v19, 16);
			cpyw((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(3072), &v19, 16);
			v126 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			v128 = cat_w(sub_r(a2, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
			v129 = shl64(v126, (16u64 as u32) % 64);
			v130 = shr64(v126, (48u64 as u32) % 64);
			v132 = shl64(bsl_w(v19, { let w0 = l64(v130); let w1 = l64(v128); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v134 = orr_r(v132, shr64(v129, (32u64 as u32) % 64));
			v135 = bsl_w(v19, { let w0 = l64(v134); let w1 = l64(v128); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
			v137 = shl64(bsl_w(v19, { let w0 = l64(v134); let w1 = l64(v128); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v140 = orr_r(v137, and_r(v129, splat64(((4294967295u32 as u64)) as u64)));
			v141 = shl64(v135, (32u64 as u32) % 64);
			v143 = orr_r(v141, bsl_w(v19, { let w0 = l64(v140); let w1 = l64(v128); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])));
			v145 = sub64(splat64(0u64 as u64), v143);
			v148 = bsl_w(v19, bsl_w(v107, v143, v145), splat64((0i64 as i64) as u64));
			v151 = v148;
			break 'b3;
		} else {
			v151 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v151;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1693462925f426ae(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> u64 {
	let mut v3: R<1>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: u64;
	let mut v34: u64;
	let mut v40: u32;
	let mut v44: u64;
	let mut v46: i32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v68: u32;
	let mut v56: bool;
	let mut v70: u32;
	let mut v74: u64;
	let mut v78: u32;
	let mut v80: i32;
	let mut v84: u8;
	let mut v86: u32;
	let mut v97: u32;
	let mut v99: u64;
	let mut v92: u32;
	let mut v93: bool;
	'b4: {
		v3 = k;
		v16 = (a4 as u32);
		v20 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v20 != 0u64)) as i32)) != (0i64 as i32))) {
			v36 = a1;
			'l3: loop {
				'b9: {
					v40 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v36.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
					v46 = (((a2 < v40)) as i32);
					if ((((((((v46 & ((((v44 != 0u64)) as i32)))) as u8)) as i32)) != (0i64 as i32))) {
						'b10: {
							v61 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v61 & 64u32)) != 0u32)) {
								v68 = v16;
								break 'b10;
							} else {
								v68 = v36;
								break 'b10;
							}
						}
						'b15: {
							v70 = v68.wrapping_add(((v44 as u32)));
							v74 = (((a0.wrapping_add(((v36.wrapping_add(152u32) as u64))) as u64)) as *const u64).read_unaligned();
							v78 = (((a0.wrapping_add(((v36.wrapping_add(160u32) as u64))) as u64)) as *const u32).read_unaligned();
							v80 = (((v74 != 0u64)) as i32);
							v84 = (((v80 & ((((a2 < v78)) as i32)))) as u8);
							v86 = v36.wrapping_add(((v74 as u32)));
							if ((((v84 as i32)) != (0i64 as i32))) {
								v92 = v86;
								break 'b15;
							} else {
								v92 = v70;
								break 'b15;
							}
						}
						v93 = any(&v3);
						if v93 {
							v36 = v92;
							continue 'l3;
						} else {
							(v54, v55) = (0u32, 0u32);
							break 'b9;
						}
					} else {
						(v54, v55) = (v40, v36);
						break 'b9;
					}
				}
				v56 = any(&v3);
				if v56 {
					v97 = a2.wrapping_sub(v54);
					v99 = i51da04c1034f8ae8(cx, fp.wrapping_add(8704), v3, a0, v55.wrapping_add(40u32), v97, a3);
					v34 = v99;
					break 'b4;
				} else {
					v34 = 0u64;
					break 'b4;
				}
			}
		} else {
			v29 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = a2.wrapping_sub(v29);
			v32 = i51da04c1034f8ae8(cx, fp.wrapping_add(8704), v3, a0, a1.wrapping_add(40u32), v30, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `consolidate_passes_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16a21ceb868d4538(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v33: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		ic588da430754e9c2(cx, fp.wrapping_add(26112), v2, a0, a1, a2, true);
		v12 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(23296);
		ib6f89b729b1e0310(cx, fp.wrapping_add(26112), v2, v18, v15);
		v21 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v24 = (((v19.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v2, a0, v25);
		v28 = (((v24.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v28 < v15)) {
			v33 = v15;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	return v33;
}

/// `anti_rows_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16ac60e3c5307d12(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v8: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v121: u32;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v8);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = if762121b01fc084b(cx, fp.wrapping_add(20480), v8, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = id2ad57e00e046617(cx, fp.wrapping_add(20480), v8, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v8, v100);
			v102 = bic_r(v8, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v106 = (((v70.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v113 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v114 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v102, v53, v113);
						v116 = (((v114.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v117 = 320u32.wrapping_add(v116);
						v119 = (((v114.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v121 = v117.wrapping_sub(v119).checked_div(4u32).unwrap_or(0);
						v124 = v121;
						break 'b12;
					} else {
						v124 = 0u32;
						break 'b12;
					}
				}
				v126 = clt_r(v93, splat(v124 as u32));
				v127 = and_r(v102, v126);
				v128 = any(&v127);
				if v128 {
					v130 = v67.wrapping_add(8u64);
					v131 = (((v130 as u64)) as *const u32).read_unaligned();
					v132 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v127, v53, v131);
					v133 = (((v130 as u64)) as *const u32).read_unaligned();
					v134 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v127, v53, v133);
					v136 = (((v134.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v138 = add_r(splat(v136 as u32), mul_r(splat(4u32 as u32), v93));
					stg_u32_o((0u64.wrapping_add((v132 as u64))) as *mut u8, v138, 1, v127, splat(0u32 as u32));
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

