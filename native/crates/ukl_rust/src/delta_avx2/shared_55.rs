//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `semi_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib36f8b2e23a08bf1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<1>, a7: u32, a8: u64, a9: u64) {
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
	let mut v329: R<1>;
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
	let mut v496: R<1>;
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
		core::ptr::copy((v36 as u64) as *const u8, (v35 as u64) as *mut u8, 8);
		v51 = (fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v36 as u64) as *mut u8, 0, 8);
		v54 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u32).write_unaligned(((v54 as u32)));
		v58 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v41 as u64)) as *mut u32).write_unaligned(((v58 as u32)));
		core::ptr::copy((v36 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		v62 = (fp as u64).wrapping_add(8704);
		core::ptr::copy((v36 as u64) as *const u8, (v51 as u64) as *mut u8, 8);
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
		i8c01feeadbebc4bd(cx, fp.wrapping_add(18944), v3, a0, v35);
		v89 = (fp as u64).wrapping_add(31232);
		core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 24);
		core::ptr::copy((v89 as u64) as *const u8, (v86 as u64) as *mut u8, 24);
		v93 = (((v87.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v95 = ((((v87.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v96 = (fp as u64).wrapping_add(11008);
		v97 = (fp as u64).wrapping_add(11776);
		i8c01feeadbebc4bd(cx, fp.wrapping_add(18944), v3, a0, v51);
		core::ptr::copy((v89 as u64) as *const u8, (v97 as u64) as *mut u8, 24);
		core::ptr::copy((v89 as u64) as *const u8, (v96 as u64) as *mut u8, 24);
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
						v144 = id0f0167083def5d2(cx, fp.wrapping_add(18944), v140, a0, v86, v134);
						v145 = cne_r(v144, splat(4294967295u32 as u32));
						v146 = v145;
						v147 = and_r(v140, v146);
						v148 = any(&v147);
						if v148 {
							v151 = fla((fp as u64).wrapping_add(14336), 4);
							v547 = (fp as u64).wrapping_add(14336);
							v152 = ied463762e0687f48(cx, fp.wrapping_add(18944), v147, splat64(a0 as u64), a1, a2, v144, v547);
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
							v191 = i97a7d3345ebc45cb(cx, fp.wrapping_add(18944), v184, splat64(a0 as u64), splat64(v96 as u64), splat64(v51 as u64), v189, v168, v548);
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
									v216 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
									v217 = i3b0b7bb790d43f4c(cx, fp.wrapping_add(18944), v197, a0, v35, v213, v215, v216, splat((0i64 as i32) as u32), 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v131);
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
				v175 = i2e80277ede116d37(cx, fp.wrapping_add(18944), v3, v173, a6, a7, a8);
				v176 = i2e80277ede116d37(cx, fp.wrapping_add(18944), v3, v174, a6, a7, a8);
				v178 = ceq_r(a6, splat(0u32 as u32));
				v179 = and_r(v3, v178);
				v180 = any(&v179);
				if v180 {
					'b57: {
						v225 = a9.wrapping_add(0u64);
						if v72 {
							v237 = i30699617d0fb6e4e(cx, fp.wrapping_add(18944), v179, a3, v175);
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
							v244 = i30699617d0fb6e4e(cx, fp.wrapping_add(18944), v179, a5, v176);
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
				{ let v = splat(v233 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				if ((0u32 < v106)) {
					(v250, v251, v252) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
					'l64: loop {
						'b71: {
							v253 = add_r(splat(v250 as u32), a6);
							v254 = fla((fp as u64).wrapping_add(15872), 4);
							v549 = (fp as u64).wrapping_add(15872);
							{ let v = splat(4294967295u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v257 = clt_r(v253, splat(v106 as u32));
							v258 = and_r(v3, v257);
							v259 = bic_r(v3, v257);
							v260 = any(&v258);
							if v260 {
								v268 = id0f0167083def5d2(cx, fp.wrapping_add(18944), v258, a0, v86, v253);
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
								v279 = ied463762e0687f48(cx, fp.wrapping_add(18944), v275, splat64(a0 as u64), a1, a2, v272, v549);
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
							i2f2b59342c426929(cx, fp.wrapping_add(18944), v3, v288, a6, a7, a8);
							v291 = fla((fp as u64).wrapping_add(22016), 8);
							cpyb((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(22016), &v3, 8);
							v294 = fla((fp as u64).wrapping_add(17152), 8);
							v298 = and_r(v285, ceq_r(v283, splat(v131 as u32)));
							v299 = bic_r(v3, v298);
							v300 = bsl_r(v299, splat(0u32 as u32), splat(1u32 as u32));
							v301 = fla((fp as u64).wrapping_add(17408), 8);
							i2f2b59342c426929(cx, fp.wrapping_add(18944), v3, v300, a6, a7, a8);
							cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(22016), &v3, 8);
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
												v320 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r))));
												v321 = i71f9f898b0451e24(cx, fp.wrapping_add(18944), v308, a0, v320, v272, splat(v316 as u32));
												i5226601468a40f67(cx, fp.wrapping_add(18944), v308, a3, v319, splat(v316 as u32), v321);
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
								v329 = mul_r(splat(4u32 as u32), v326);
								{ let i = words1(v329); stj_u32(v308, v283, |j| ((0u64.wrapping_add((v328 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i236411079aeac155(cx, fp.wrapping_add(20480), v308, a3, v326, v283);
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
								v355 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r))));
								v357 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v358 = i71f9f898b0451e24(cx, fp.wrapping_add(18944), v313, a0, v355, v272, splat(v357 as u32));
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
							{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v3, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v3, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
							v388 = fla((fp as u64).wrapping_add(15872), 4);
							v390 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v392 = i97a7d3345ebc45cb(cx, fp.wrapping_add(18944), v3, splat64(a0 as u64), splat64(v96 as u64), splat64(v51 as u64), v390, add_r(splat(v382 as u32), a6), v550);
							{ let v = v392; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v394 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r))));
							v395 = ceq_r(v394, splat((1i64 as i32) as u32));
							v397 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v398 = (v397 != 0u32);
							v399 = and_r(v395, splat(1));
							v402 = cne_r(v399, splat(((v398 as i32)) as u32));
							v403 = bic_r(v3, v402);
							v405 = bsl_r(v403, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
							if v128 {
								v414 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r))));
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
								v428 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
								v430 = i3b0b7bb790d43f4c(cx, fp.wrapping_add(18944), v420, a0, v35, v425, v427, v428, v405, 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v131);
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
								v438 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r))));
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
							i2f2b59342c426929(cx, fp.wrapping_add(18944), v3, v445, a6, a7, a8);
							v448 = fla((fp as u64).wrapping_add(22016), 8);
							cpyb((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(22016), &v3, 8);
							v451 = fla((fp as u64).wrapping_add(17152), 8);
							v452 = v435;
							v453 = fla((fp as u64).wrapping_add(17408), 8);
							i2f2b59342c426929(cx, fp.wrapping_add(18944), v3, v452, a6, a7, a8);
							cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(22016), &v3, 8);
							v457 = fla((fp as u64).wrapping_add(17664), 8);
							v458 = v405;
							v461 = ceq_r(v458, splat(v131 as u32));
							v462 = bic_r(v3, v461);
							v463 = bsl_r(v462, splat(0u32 as u32), v452);
							v464 = fla((fp as u64).wrapping_add(17920), 4);
							i2f2b59342c426929(cx, fp.wrapping_add(18944), v3, v463, a6, a7, a8);
							cpyb((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(22016), &v3, 8);
							if v85 {
								v469 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r))));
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
							v476 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r))));
							v479 = and_r(v473, cne_r(v476, splat(4294967295u32 as u32)));
							v480 = and_r(v3, v479);
							v481 = any(&v480);
							if v481 {
								v483 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r))));
								v484 = add_r(v483, v383);
								v485 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v486 = add_r(v484, v485);
								v487 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
								i5226601468a40f67(cx, fp.wrapping_add(18944), v480, a5, v486, splat(0u32 as u32), v487);
								v489 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r))));
								v490 = add_r(v489, v383);
								v491 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v492 = add_r(v490, v491);
								v493 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r))));
								v495 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v496 = mul_r(splat(4u32 as u32), v492);
								{ let i = words1(v496); stj_u32(v480, v493, |j| ((0u64.wrapping_add((v495 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i236411079aeac155(cx, fp.wrapping_add(20480), v480, a5, v492, v493);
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
									v514 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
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
								v535 = ld_u32(((fp as u64).wrapping_add(17664)) as *const u8, iota(0), 8);
								v537 = i3b0b7bb790d43f4c(cx, fp.wrapping_add(18944), v507, a0, v35, v511, v513, v514, v458, v531, v534, a4, add_r(v385, v535), v131);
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
						v524 = fla((fp as u64).wrapping_add(17668), 8);
						v525 = ld_u32(((fp as u64).wrapping_add(17668)) as *const u8, iota(0), 8);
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
			v409 = (words1(v407)[first(&v3) & 7] as u32);
			v410 = i7000ea91bfc3a2db(cx, fp.wrapping_add(18944), v3, a4, v409, a6, a7, a8);
			return ;
		}
	}
}

/// `k0_pass_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4150bdc699e8022(cx: Cx) {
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
	ibe0168cd65e1c140(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib464c9f8a2251ee7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	'b3: {
		v2 = k;
		v9 = 0u32;
		v29 = add64(a0, splat64(68u64 as u64));
		v30 = lda_u32(v29, v2);
		v32 = clt_r(a1, v30);
		v33 = bic_r(v2, v32);
		v34 = lda_u32(v29, v33);
		v35 = add64(a0, splat64(80u64 as u64));
		v36 = lda_u32(v35, v33);
		v39 = clt_r(a1, add_r(v34, v36));
		v40 = bic_r(v33, v39);
		v42 = bsl_r(v33, bsl_r(v40, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v43 = lda_u32(v29, v2);
		v45 = clt_r(a1, v43);
		v46 = bic_r(v2, v45);
		v47 = any(&v46);
		if v47 {
			v49 = lda_u32(v29, v46);
			v50 = lda_u32(v35, v46);
			v53 = clt_r(a1, add_r(v49, v50));
			v54 = and_r(v46, v53);
			v55 = bic_r(v46, v53);
			v56 = lda_u32(v29, v54);
			v57 = sub_r(a1, v56);
			v58 = lda_u32(v29, v55);
			v59 = sub_r(a1, v58);
			v60 = lda_u32(v35, v55);
			v63 = bsl_r(v46, bsl_r(v55, sub_r(v59, v60), v57), splat(0u32 as u32));
			v66 = v63;
			break 'b3;
		} else {
			v66 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v67 = add64(a0, splat64(72u64 as u64));
		v68 = lda_u32(v67, v2);
		v70 = ceq_r(v68, splat(2u32 as u32));
		v71 = bic_r(v2, v70);
		v73 = bsl_r(v71, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))))));
		v74 = lda_u32(v67, v2);
		v76 = ceq_r(v74, splat(2u32 as u32));
		v77 = and_r(v2, v76);
		v78 = bic_r(v2, v76);
		v79 = any(&v77);
		if v79 {
			v82 = lda_u32(add64(a0, splat64(64u64 as u64)), v77);
			v83 = sub_r(v82, v73);
			v85 = clt_r(splat(4096u32 as u32), v83);
			v86 = bic_r(v77, v85);
			v87 = bsl_r(v86, v83, splat(4096u32 as u32));
			v90 = v87;
			break 'b6;
		} else {
			v90 = splat(v9 as u32);
			break 'b6;
		}
	}
	v92 = lda_u32(add64(a0, splat64(64u64 as u64)), v78);
	v93 = bsl_r(v78, v92, v90);
	v94 = R(core::array::from_fn(|r| vshlq_u32(v73.0[r], vdupq_n_s32(-7))));
	v96 = lda_u32(add64(a0, splat64(36u64 as u64)), v2);
	v98 = lda_u32(add64(a0, splat64(88u64 as u64)), v2);
	v104 = add_r(v96, mul_r(add_r(mul_r(add_r(mul_r(a1, v98), v94), splat(6u32 as u32)), a2), splat(64u32 as u32)));
	v105 = fla((fp as u64).wrapping_add(5120), 4);
	{ let v = v42; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = a2; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v66; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v73; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v93; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v104; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = splat(384u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	return ;
}

/// `probe_cmp`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4a5e949599d2a96(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v12: i32;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v34: R<2>;
	let mut v36: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v24: R<1>;
	let mut v55: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v12 = 0i32;
	(v16, v17, v18, v19) = (v1, 0u32, splat(v12 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(splat(v17 as u32), a3);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = lda_u64(add64(a0, splat64(280u64 as u64)), v29);
					v36 = (4u32.wrapping_mul(v17) as u64);
					v40 = i1e82e4c9d62ac2e7(cx, fp.wrapping_add(4608), v29, a1, a2, and_r((lo::<1, 2>(shr64(v34, (v36 as u32) % 64))), splat(15u32 as u32)));
					v41 = i0b2e166ac0d3bcb9(cx, fp.wrapping_add(4608), v29, a0, v17);
					v43 = ne64(v40, v41);
					v44 = and_r(v29, v43);
					v46 = lt64s(v40, v41);
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v18);
					v50 = orr_r(v19, v44);
					v51 = bic_r(v29, v50);
					v52 = any(&v51);
					if v52 {
						v55 = v17.wrapping_add(1u32);
						(v16, v17, v18, v19) = (v51, v55, v49, v50);
						continue 'l1;
					} else {
						(v22, v23) = (v50, v49);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v1, v22);
		return bsl_r(v24, splat((0i64 as i32) as u32), v23);
	}
}

/// `drop_parts_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib50ffc669abd8d91(cx: Cx) {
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
	ib850776f57442bc9(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ch_fn_pattern`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5493a8d5acfed91(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v48: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v86: u32;
	let mut v118: R<1>;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v122: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v154: u32;
	'b5: {
		v0 = k;
		v162 = fla((fp as u64).wrapping_add(0), 4);
		v163 = (fp as u64).wrapping_add(0);
		v164 = a5.wrapping_sub(v163);
		v165 = add64(v162, splat64(v164 as u64));
		{ let v = splat(4294967295u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v18 = ceq_r(a2, splat(0u32 as u32));
		v19 = and_r(v0, v18);
		v20 = bic_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			v23 = sub_r(a2, splat(1u32 as u32));
			v24 = i08f033d7b1339225(cx, fp.wrapping_add(4096), v20, a0, a1, v23);
			{ let v = v24; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v20, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v26 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r))));
			v28 = ceq_r(v26, splat(4294967295u32 as u32));
			v29 = and_r(v20, v28);
			v30 = orr_r(v19, v29);
			v31 = bic_r(v20, v30);
			v32 = any(&v31);
			if v32 {
				v37 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r))));
				v38 = id3eff4a69d750568(cx, fp.wrapping_add(4096), v31, a0, v37);
				v40 = sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32));
				(v43, v44, v45) = (v31, 0u32, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v46 = any(&v43);
						if v46 {
							v58 = clt_r(splat(v44 as u32), v23);
							v59 = and_r(v43, v58);
							v60 = any(&v59);
							if v60 {
								'b16: {
									v66 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v44 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
									v67 = and_r(v59, v66);
									v68 = any(&v67);
									if v68 {
										v73 = and_r(v38, splat(if ((v44 < 2u32)) { u32::MAX } else { 0 }));
										v74 = bic_r(v67, v73);
										v79 = bsl_r(v67, orr_r(v45, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(bsl_r(v74, splat(v44 as u32), splat(1u32.wrapping_sub(v44) as u32)).0[r], vdupq_n_u32(31))))))), v45);
										v82 = v79;
										break 'b16;
									} else {
										v82 = v45;
										break 'b16;
									}
								}
								v83 = bic_r(v59, v30);
								v84 = any(&v83);
								if v84 {
									v86 = v44.wrapping_add(1u32);
									(v43, v44, v45) = (v83, v86, v82);
									continue 'l6;
								} else {
									v48 = v82;
									break 'b11;
								}
							} else {
								v48 = v45;
								break 'b11;
							}
						} else {
							v48 = v45;
							break 'b11;
						}
					}
					v51 = cne_r(and_r(a4, v40), splat(0u32 as u32));
					v52 = and_r(v31, v51);
					v53 = orr_r(v30, v52);
					v54 = bic_r(v31, v53);
					v55 = any(&v54);
					if v55 {
						v89 = and_r(v48, v40);
						v91 = ceq_r(v89, v40);
						v92 = and_r(v54, v91);
						v93 = bsl_r(v92, splat(0u32 as u32), splat(4294967295u32 as u32));
						v94 = orr_r(v53, v92);
						v95 = bic_r(v54, v94);
						v96 = any(&v95);
						if v96 {
							v100 = and_r(v40, mvn_r(v48));
							v103 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
							v108 = orr_r(v103, cne_r(and_r(v100, sub_r(v100, splat(1u32 as u32))), splat(0u32 as u32)));
							v109 = and_r(v95, v108);
							v110 = bsl_r(v109, splat(4294967295u32 as u32), v93);
							v111 = orr_r(v94, v109);
							v112 = bic_r(v95, v111);
							v113 = any(&v112);
							if v113 {
								'b26: {
									if v113 {
										(v118, v119, v120, v121) = (v112, 1u32, v110, v111);
										'l25: loop {
											v122 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r))));
											v123 = 1u32.wrapping_add(v119);
											v125 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v122));
											v130 = lda_u32(add64(a0, cat_w(add_r(v125, splat(4u32.wrapping_mul(v123) as u32)), R([vdupq_n_u32(0); 1]))), v118);
											v131 = cne_r(v130, splat(0u32 as u32));
											v134 = and_r(v131, ceq_r(and_r(v130, splat(15u32 as u32)), v89));
											v140 = and_r(v134, ceq_r(v100, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v130.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(15u32 as u32)).0[r], vdupq_n_u32(31))))))));
											v141 = and_r(v118, v140);
											v142 = bsl_r(v141, splat(v119 as u32), v120);
											v143 = orr_r(v121, v141);
											v144 = bic_r(v118, v143);
											v145 = any(&v144);
											if v145 {
												v154 = v119.wrapping_add(1u32);
												if v145 {
													if ((v154 < 3u32)) {
														(v118, v119, v120, v121) = (v144, v154, v142, v143);
														continue 'l25;
													} else {
														(v147, v148) = (v143, v142);
														break 'b26;
													}
												} else {
													(v147, v148) = (v143, v142);
													break 'b26;
												}
											} else {
												(v147, v148) = (v143, v142);
												break 'b26;
											}
										}
									} else {
										(v147, v148) = (v111, v110);
										break 'b26;
									}
								}
								v149 = bic_r(v112, v147);
								v150 = bsl_r(v149, splat(4294967295u32 as u32), v148);
								v35 = v150;
								break 'b5;
							} else {
								v35 = v110;
								break 'b5;
							}
						} else {
							v35 = v93;
							break 'b5;
						}
					} else {
						v35 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v35 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `sk_varint`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib553a954b8d9f8c5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u64 {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v17: u8;
	let mut v18: u32;
	let mut v20: u64;
	let mut v23: u64;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u32;
	let mut v46: u64;
	let mut v49: u64;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v11 = 0u64;
	(v13, v14, v15, v16) = (0u32, 0u64, v5, v11);
	'l1: loop {
		'b4: {
			v17 = ifd717be49adcad80(cx, fp.wrapping_add(1536), v2, a0);
			v18 = (v17 as u32);
			v20 = (((v18 & 127u32)) as u64);
			v23 = (v14 | v20.wrapping_shl(((v13 as u64)) as u32));
			if ((((v18 & 128u32)) == 0u32)) {
				v28 = orr_r(v15, v2);
				(v31, v32) = (v28, v23);
				break 'b4;
			} else {
				(v31, v32) = (v15, v16);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v2, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v13.wrapping_add(7u32);
				if v34 {
					if ((v36 < 64u32)) {
						(v13, v14, v15, v16) = (v36, v23, v31, v32);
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
		'b14: {
			if v34 {
				(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
				v46 = if any(&v33) { 0u64 } else { v32 };
				v49 = v46;
				break 'b14;
			} else {
				v49 = v32;
				break 'b14;
			}
		}
		return v49;
	}
}

/// `k0_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5732592aab64b9e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v24: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	'b3: {
		v1 = k;
		v12 = ceq_r(a3, splat(a2 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v19 = (((base_on(&v13, (a0.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(a4)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
		v20 = any(&v14);
		if v20 {
			v24 = 436u32.wrapping_add(4u32.wrapping_mul(a1.wrapping_add(1u32)));
			v28 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), a3), splat(a4 as u32))));
			v31 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v14, v28), 1);
			v32 = bsl_r(v14, v31, splat(v19 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(v19 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib578f9ef902dea94(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v43: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<1>;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v43 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((fp as u64).wrapping_add(8192), 368);
			v22 = fla((fp as u64).wrapping_add(39680), 368);
			v23 = (fp as u64).wrapping_add(51456);
			i5b811087219a0c20(cx, fp.wrapping_add(75264), v1, a0, v17);
			v25 = (fp as u64).wrapping_add(93184);
			cpy(at((fp as u64).wrapping_add(39680), iota(0), 368), [(v25 as u64); 8], &v1, 368);
			v28 = fla((fp as u64).wrapping_add(39984), 368);
			stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(39984)).wrapping_add(j as u64 * 368)) as *mut u8);
			v30 = fla((fp as u64).wrapping_add(39960), 368);
			stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(39960)).wrapping_add(j as u64 * 368)) as *mut u8);
			v32 = fla((fp as u64).wrapping_add(39944), 368);
			stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(39944)).wrapping_add(j as u64 * 368)) as *mut u8);
			v34 = fla((fp as u64).wrapping_add(39952), 368);
			stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(39952)).wrapping_add(j as u64 * 368)) as *mut u8);
			v36 = fla((fp as u64).wrapping_add(63488), 4);
			v38 = fla((fp as u64).wrapping_add(19968), 4);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(39680), &v1, 368);
			v41 = i7552488495db62d1(cx, fp.wrapping_add(32768), v1, v21);
			(v45, v46, v47, v48) = (v1, v41, splat(v15 as u32), v10);
			'l4: loop {
				'b9: {
					v49 = any(&v45);
					if v49 {
						v57 = cne_r(v46, splat(4294967295u32 as u32));
						v58 = and_r(v45, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v62 = i71f9f898b0451e24(cx, fp.wrapping_add(32768), v58, a0, splat(v17 as u32), v46, splat(2u32 as u32));
								v63 = eq64(v62, a3);
								v64 = v63;
								v65 = and_r(v58, v64);
								v66 = any(&v65);
								if v66 {
									v69 = i71f9f898b0451e24(cx, fp.wrapping_add(32768), v65, a0, splat(v17 as u32), v46, splat(3u32 as u32));
									v71 = bsl_r(v65, eq64(v69, a4), v63);
									v74 = v71;
									break 'b12;
								} else {
									v74 = v63;
									break 'b12;
								}
							}
							'b15: {
								v75 = v74;
								v76 = and_r(v58, v75);
								v77 = any(&v76);
								if v77 {
									v79 = i71f9f898b0451e24(cx, fp.wrapping_add(32768), v76, a0, splat(v17 as u32), v46, splat(4u32 as u32));
									v81 = bsl_r(v76, eq64(v79, a5), v74);
									v84 = v81;
									break 'b15;
								} else {
									v84 = v74;
									break 'b15;
								}
							}
							'b18: {
								v85 = v84;
								v86 = and_r(v58, v85);
								v87 = any(&v86);
								if v87 {
									v89 = i71f9f898b0451e24(cx, fp.wrapping_add(32768), v86, a0, splat(v17 as u32), v46, splat(5u32 as u32));
									v91 = bsl_r(v86, (lo::<1, 2>(v89)), v47);
									v92 = orr_r(v48, v86);
									(v95, v96) = (v92, v91);
									break 'b18;
								} else {
									(v95, v96) = (v48, v47);
									break 'b18;
								}
							}
							v97 = bic_r(v58, v95);
							v98 = any(&v97);
							if v98 {
								v100 = i7552488495db62d1(cx, fp.wrapping_add(32768), v97, v21);
								(v45, v46, v47, v48) = (v97, v100, v96, v95);
								continue 'l4;
							} else {
								(v51, v52) = (v95, v96);
								break 'b9;
							}
						} else {
							(v51, v52) = (v48, v47);
							break 'b9;
						}
					} else {
						(v51, v52) = (v48, v47);
						break 'b9;
					}
				}
				v53 = bic_r(v1, v51);
				v54 = bsl_r(v53, splat(4294967295u32 as u32), v52);
				v43 = v54;
				break 'b3;
			}
		}
	}
	return v43;
}

/// `merge_stats_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib586ad6fa5a5e8f2(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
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
								v142 = idfa2ed8f839aebd2(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5d70ef5e9664bf2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	'b3: {
		v2 = k;
		v29 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v41 = clt_r(a1, splat(v29 as u32));
		v42 = bic_r(v2, v41);
		v45 = clt_r(a1, splat(v29.wrapping_add(v31) as u32));
		v46 = bic_r(v42, v45);
		v48 = bsl_r(v42, bsl_r(v46, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v49 = any(&v42);
		if v49 {
			v51 = sub_r(a1, splat(v29 as u32));
			v54 = bsl_r(v42, bsl_r(v46, sub_r(v51, splat(v31 as u32)), v51), splat(0u32 as u32));
			v57 = v54;
			break 'b3;
		} else {
			v57 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v58 = (v33 == 2u32);
		if v58 {
			v60 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))));
			v63 = v60;
			break 'b6;
		} else {
			v63 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		if v58 {
			v65 = sub_r(splat(v35 as u32), v63);
			v67 = clt_r(splat(4096u32 as u32), v65);
			v68 = bic_r(v2, v67);
			v69 = bsl_r(v68, v65, splat(4096u32 as u32));
			v72 = v69;
			break 'b9;
		} else {
			v72 = splat(v35 as u32);
			break 'b9;
		}
	}
	v73 = R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-7))));
	v79 = add_r(splat(v37 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v39 as u32)), v73), splat(6u32 as u32)), a2), splat(64u32 as u32)));
	v80 = fla((fp as u64).wrapping_add(5120), 4);
	{ let v = v48; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = a2; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v57; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v63; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v72; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v79; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = splat(384u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	return ;
}

/// `merge_seal`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5d798bd2ccad6f4(cx: Cx) {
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
	ifc1a662baf49b786(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_ranks_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5d867619ddcfef4(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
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
								v142 = ic175dd73b700beb0(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

/// `intern_hash_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5f16a5ec7968606(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v44: u32;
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
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v142: u64;
	let mut v143: u64;
	let mut v145: R<2>;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: u64;
	let mut v156: u32;
	let mut v159: u32;
	let mut v161: u32;
	let mut v164: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v7);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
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
				if ((0u32 < v47)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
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
								v128 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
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
								v139 = a1.wrapping_add((((v82.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = a2.wrapping_add(((v82.wrapping_mul(v51) as u64)));
								v143 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v52 as u64) as *const u8, (v143 as u64) as *mut u8, 176);
								v145 = fla((fp as u64).wrapping_add(27904), 32);
								cpy(at((fp as u64).wrapping_add(27904), iota(0), 32), [(v142 as u64); 8], &v112, 32);
								v148 = (((v139.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v149 = i3da52405010071fc(cx, fp.wrapping_add(29696), v112, v143, v148);
								v150 = fla((fp as u64).wrapping_add(27920), 32);
								v151 = ld_u64(((fp as u64).wrapping_add(27920)) as *const u8, iota(0), 32);
								v152 = (((fp as u64).wrapping_add(27920).wrapping_add(first(&v112) as u64 * 32)) as *const u64).read_unaligned();
								v156 = (((v149.wrapping_add(((v152 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v159 = v156;
								break 'b25;
							} else {
								v159 = v44;
								break 'b25;
							}
						}
						v161 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v159 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v161);
						if v62 {
							v164 = v82.wrapping_add(1u32);
							if v62 {
								if ((v164 < v47)) {
									v82 = v164;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `probe_cmp`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib644fdc277173b63(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32) -> i32 {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v14: i32;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: i32;
	let mut v31: R<1>;
	let mut v32: i32;
	let mut v21: u64;
	let mut v27: i64;
	let mut v28: i64;
	let mut v33: R<1>;
	let mut v41: R<1>;
	let mut v42: i32;
	let mut v48: i32;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v49: R<1>;
	let mut v51: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v14 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19) = (0u32, v7, v14);
			'l3: loop {
				'b9: {
					v21 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v27 = ieef64436e3e6dace(cx, fp.wrapping_add(4608), v1, a1, a2, ((((v21.wrapping_shr(((4u32.wrapping_mul(v17) as u64)) as u32) as u32)) & 15u32)));
					v28 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(4608), v1, a0, v17);
					if ((v27 != v28)) {
						'b10: {
							if ((v27 < v28)) {
								v48 = (-1i64 as i32);
								break 'b10;
							} else {
								v48 = (1i64 as i32);
								break 'b10;
							}
						}
						v49 = orr_r(v18, v1);
						(v41, v42) = (v49, v48);
						break 'b9;
					} else {
						(v41, v42) = (v18, v19);
						break 'b9;
					}
				}
				v43 = bic_r(v1, v41);
				v44 = any(&v43);
				if v44 {
					v51 = v17.wrapping_add(1u32);
					if v44 {
						if ((v51 < a3)) {
							(v17, v18, v19) = (v51, v41, v42);
							continue 'l3;
						} else {
							(v31, v32) = (v41, v42);
							break 'b4;
						}
					} else {
						(v31, v32) = (v41, v42);
						break 'b4;
					}
				} else {
					(v31, v32) = (v41, v42);
					break 'b4;
				}
			}
		} else {
			(v31, v32) = (v7, v14);
			break 'b4;
		}
	}
	v33 = bic_r(v1, v31);
	return (if any(&v33) { (0i64 as i32) } else { v32 });
}

/// `wave_retract_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib64caa8719c8d1c3(cx: Cx) {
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
	icba35018836c7875(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ch_maps_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib66b28ff471ff25e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v25: u32;
	let mut v22: u32;
	let mut v29: u32;
	let mut v32: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v41: bool;
	let mut v43: u32;
	'b4: {
		v1 = k;
		v10 = a1.wrapping_add(48u32);
		v14 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v14)) {
			(v17, v18, v19) = (v10, 0u32, 0u32);
			'l3: loop {
				'b7: {
					v22 = (((a0.wrapping_add(((v17 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v22 == 9u32)) {
						v29 = v18.wrapping_add(1u32);
						v32 = v29;
						break 'b7;
					} else {
						v32 = v18;
						break 'b7;
					}
				}
				v36 = (((a0.wrapping_add(((v17.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v40 = v17.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v36))));
				v41 = any(&v1);
				if v41 {
					v43 = v19.wrapping_add(1u32);
					if v41 {
						if ((v43 < v14)) {
							(v17, v18, v19) = (v40, v32, v43);
							continue 'l3;
						} else {
							v25 = v32;
							break 'b4;
						}
					} else {
						v25 = v32;
						break 'b4;
					}
				} else {
					v25 = v32;
					break 'b4;
				}
			}
		} else {
			v25 = 0u32;
			break 'b4;
		}
	}
	return v25;
}

