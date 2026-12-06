//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `semi_group`, called.
pub(super) unsafe extern "C" fn iecbe48e27e2d69ff(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6_0: uint32x4_t, a6_1: uint32x4_t, a7: u32, a8: u64, a9: u64) {
	let k = R([k_0, k_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v3: R<2>;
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
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v171: bool;
	let mut v151: R<4>;
	let mut v557: u64;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v189: u32;
	let mut v190: R<4>;
	let mut v558: u64;
	let mut v191: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v175: u32;
	let mut v176: u32;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v164: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v225: u64;
	let mut v208: u32;
	let mut v237: u32;
	let mut v240: u32;
	let mut v230: u32;
	let mut v231: R<4>;
	let mut v233: u32;
	let mut v210: R<2>;
	let mut v222: R<2>;
	let mut v242: u64;
	let mut v250: u32;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v213: u32;
	let mut v215: u32;
	let mut v216: R<4>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v244: u32;
	let mut v247: u32;
	let mut v253: R<2>;
	let mut v254: R<4>;
	let mut v559: u64;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v392: u32;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v417: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v396: R<4>;
	let mut v560: u64;
	let mut v398: R<4>;
	let mut v400: u32;
	let mut v402: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v407: u32;
	let mut v408: bool;
	let mut v409: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v415: R<2>;
	let mut v419: u32;
	let mut v420: R<2>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v428: R<2>;
	let mut v283: R<2>;
	let mut v284: R<4>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<4>;
	let mut v291: R<4>;
	let mut v294: R<4>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<4>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v435: u32;
	let mut v437: u32;
	let mut v438: R<4>;
	let mut v440: R<2>;
	let mut v443: R<2>;
	let mut v342: u64;
	let mut v343: u32;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v445: R<2>;
	let mut v446: R<4>;
	let mut v316: u32;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v333: u64;
	let mut v334: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v362: u32;
	let mut v363: R<2>;
	let mut v364: R<4>;
	let mut v366: R<4>;
	let mut v368: R<4>;
	let mut v370: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<4>;
	let mut v324: R<4>;
	let mut v326: R<4>;
	let mut v376: R<4>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<4>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<4>;
	let mut v458: R<4>;
	let mut v461: R<4>;
	let mut v462: R<2>;
	let mut v463: R<4>;
	let mut v467: R<4>;
	let mut v468: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<4>;
	let mut v349: u32;
	let mut v384: u32;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v483: R<2>;
	let mut v352: u32;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: bool;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<4>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v505: u64;
	let mut v506: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: bool;
	let mut v521: u32;
	let mut v523: u32;
	let mut v524: R<4>;
	let mut v541: u64;
	let mut v528: R<4>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<4>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<4>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: bool;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v547: R<2>;
	let mut v549: u32;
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
		i0e2fb3a0cf97d631(cx, fp.wrapping_add(18944), v3[0], v3[1], a0, v35);
		v89 = (fp as u64).wrapping_add(31232);
		core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 24);
		core::ptr::copy((v87 as u64) as *const u8, (v86 as u64) as *mut u8, 24);
		v93 = (((v87.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v95 = ((((v87.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v96 = (fp as u64).wrapping_add(11008);
		v97 = (fp as u64).wrapping_add(11776);
		i0e2fb3a0cf97d631(cx, fp.wrapping_add(18944), v3[0], v3[1], a0, v51);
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
						v144 = { let c0: R<4> = splat64(a0 as u64); i30ae5af39c1d807a(cx, fp.wrapping_add(18944), v140[0], v140[1], c0[0], c0[1], c0[2], c0[3], v86, v134[0], v134[1]) };
						v145 = cne_r(v144, splat(4294967295u32 as u32));
						v146 = v145;
						v147 = and_r(v140, v146);
						v148 = any(&v147);
						if v148 {
							v151 = fla((fp as u64).wrapping_add(14336), 4);
							v557 = (fp as u64).wrapping_add(14336);
							v152 = { let c0: R<4> = splat64(a0 as u64); if336291663e071df(cx, fp.wrapping_add(18944), v147[0], v147[1], c0[0], c0[1], c0[2], c0[3], a1, a2, v144[0], v144[1], v557) };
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
							v558 = (fp as u64).wrapping_add(14336);
							v191 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(v96 as u64); let c2: R<4> = splat64(v51 as u64); i627579e8892f50fb(cx, fp.wrapping_add(18944), v184[0], v184[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], v189, v168[0], v168[1], v558) };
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
									v216 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
									v217 = { let c0: R<2> = splat((0i64 as i32) as u32); let c1: R<2> = splat(0u32 as u32); let c2: R<2> = splat(0u32 as u32); ic49ea8ee82b08135(cx, fp.wrapping_add(18944), v197[0], v197[1], a0, v35, v213, v215, v216[0], v216[1], v216[2], v216[3], c0[0], c0[1], 0u64, c1[0], c1[1], 0u64, c2[0], c2[1], v131) };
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
				v175 = i9dc5833b91ef5fdc(cx, fp.wrapping_add(18944), v3[0], v3[1], v173[0], v173[1], a6[0], a6[1], a7, a8);
				v176 = i9dc5833b91ef5fdc(cx, fp.wrapping_add(18944), v3[0], v3[1], v174[0], v174[1], a6[0], a6[1], a7, a8);
				v178 = ceq_r(a6, splat(0u32 as u32));
				v179 = and_r(v3, v178);
				v180 = any(&v179);
				if v180 {
					'b57: {
						v225 = a9.wrapping_add(0u64);
						if v72 {
							v237 = i4302870f757a2200(cx, fp.wrapping_add(18944), v179[0], v179[1], a3, v175);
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
							v244 = i4302870f757a2200(cx, fp.wrapping_add(18944), v179[0], v179[1], a5, v176);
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
				{ let v = splat(v233 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				if ((0u32 < v106)) {
					(v250, v251, v252) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
					'l64: loop {
						'b71: {
							v253 = add_r(splat(v250 as u32), a6);
							v254 = fla((fp as u64).wrapping_add(15872), 4);
							v559 = (fp as u64).wrapping_add(15872);
							{ let v = splat(4294967295u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v257 = clt_r(v253, splat(v106 as u32));
							v258 = and_r(v3, v257);
							v259 = bic_r(v3, v257);
							v260 = any(&v258);
							if v260 {
								v268 = { let c0: R<4> = splat64(a0 as u64); i30ae5af39c1d807a(cx, fp.wrapping_add(18944), v258[0], v258[1], c0[0], c0[1], c0[2], c0[3], v86, v253[0], v253[1]) };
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
								v279 = { let c0: R<4> = splat64(a0 as u64); if336291663e071df(cx, fp.wrapping_add(18944), v275[0], v275[1], c0[0], c0[1], c0[2], c0[3], a1, a2, v272[0], v272[1], v559) };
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
							i83cc9ae77743c63d(cx, fp.wrapping_add(18944), v3[0], v3[1], v288[0], v288[1], a6[0], a6[1], a7, a8);
							v291 = fla((fp as u64).wrapping_add(22016), 8);
							cpyb((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(16896), &v3, 8);
							v294 = fla((fp as u64).wrapping_add(17152), 8);
							v298 = and_r(v285, ceq_r(v283, splat(v131 as u32)));
							v299 = bic_r(v3, v298);
							v300 = bsl_r(v299, splat(0u32 as u32), splat(1u32 as u32));
							v301 = fla((fp as u64).wrapping_add(17408), 8);
							i83cc9ae77743c63d(cx, fp.wrapping_add(18944), v3[0], v3[1], v300[0], v300[1], a6[0], a6[1], a7, a8);
							cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(17408), &v3, 8);
							v307 = and_r(v285, splat(if ((v230 != 4294967295u32)) { u32::MAX } else { 0 }));
							v308 = and_r(v3, v307);
							v309 = any(&v308);
							if v309 {
								'b90: {
									if v309 {
										v342 = a1.wrapping_add(32u64);
										v343 = (((v342 as u64)) as *const u32).read_unaligned();
										if ((0u32 < v343)) {
											v316 = 0u32;
											'l95: loop {
												v317 = add_r(splat(v230 as u32), v251);
												v318 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
												v319 = add_r(v317, v318);
												v320 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r))));
												v321 = i9ad449ccec0f51bf(cx, fp.wrapping_add(28672), v308[0], v308[1], a0, v320[0], v320[1], v272[0], v272[1]);
												v322 = fla((fp as u64).wrapping_add(25344), 80);
												icf939e100a32448a(cx, fp.wrapping_add(28672), v308[0], v308[1], a0, v321[0], v321[1]);
												v324 = fla((fp as u64).wrapping_add(37376), 80);
												cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(37376), &v308, 80);
												v326 = { let c0: R<2> = splat(v316 as u32); i8c3c517900a67799(cx, fp.wrapping_add(28672), v308[0], v308[1], v322[0], v322[1], v322[2], v322[3], v272[0], v272[1], c0[0], c0[1]) };
												{ let c0: R<2> = splat(v316 as u32); i9561afe9d339cb2e(cx, fp.wrapping_add(18944), v308[0], v308[1], a3, v319[0], v319[1], c0[0], c0[1], v326[0], v326[1], v326[2], v326[3]) };
												if v309 {
													v349 = v316.wrapping_add(1u32);
													if v309 {
														v352 = (((v342 as u64)) as *const u32).read_unaligned();
														if ((v349 < v352)) {
															v316 = v349;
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
								v329 = add_r(splat(v230 as u32), v251);
								v330 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v331 = add_r(v329, v330);
								v333 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v334 = mul_r(splat(4u32 as u32), v331);
								{ let i = words2(v334); stj_u32(v308, v283, |j| ((0u64.wrapping_add((v333 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i865e7a296969f2ef(cx, fp.wrapping_add(20480), v308[0], v308[1], a3, v331[0], v331[1], v283[0], v283[1]);
								break 'b86;
							} else {
								break 'b86;
							}
						}
						'b96: {
							v313 = and_r(v3, v298);
							v314 = any(&v313);
							if v314 {
								v358 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
								v359 = add_r(v252, v358);
								v360 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r))));
								v362 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v363 = i9ad449ccec0f51bf(cx, fp.wrapping_add(28672), v313[0], v313[1], a0, v360[0], v360[1], v272[0], v272[1]);
								v364 = fla((fp as u64).wrapping_add(25344), 80);
								icf939e100a32448a(cx, fp.wrapping_add(28672), v313[0], v313[1], a0, v363[0], v363[1]);
								v366 = fla((fp as u64).wrapping_add(37376), 80);
								cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(37376), &v313, 80);
								v368 = { let c0: R<2> = splat(v362 as u32); i8c3c517900a67799(cx, fp.wrapping_add(28672), v313[0], v313[1], v364[0], v364[1], v364[2], v364[3], v272[0], v272[1], c0[0], c0[1]) };
								v370 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v359));
								{ let i = words2(v370); stj_u64(v313, v368, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b96;
							} else {
								break 'b96;
							}
						}
						v376 = fla((fp as u64).wrapping_add(16644), 8);
						v377 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
						v378 = add_r(v251, v377);
						v379 = fla((fp as u64).wrapping_add(17156), 8);
						v380 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
						v381 = add_r(v252, v380);
						v382 = any(&v3);
						if v382 {
							v384 = v250.wrapping_add(a7);
							if v382 {
								if ((v384 < v106)) {
									(v250, v251, v252) = (v384, v378, v381);
									continue 'l64;
								} else {
									(v262, v263) = (v378, v381);
									break 'b65;
								}
							} else {
								(v262, v263) = (v378, v381);
								break 'b65;
							}
						} else {
							(v262, v263) = (v378, v381);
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
					(v392, v393, v394, v395) = (0u32, splat(0u32 as u32), v262, v263);
					'l72: loop {
						'b79: {
							v396 = fla((fp as u64).wrapping_add(15616), 4);
							v560 = (fp as u64).wrapping_add(15616);
							{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
							v398 = fla((fp as u64).wrapping_add(15872), 4);
							v400 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v402 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(v96 as u64); let c2: R<4> = splat64(v51 as u64); let c3: R<2> = add_r(splat(v392 as u32), a6); i627579e8892f50fb(cx, fp.wrapping_add(18944), v3[0], v3[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], v400, c3[0], c3[1], v560) };
							{ let v = v402; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v404 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r))));
							v405 = ceq_r(v404, splat((1i64 as i32) as u32));
							v407 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v408 = (v407 != 0u32);
							v409 = and_r(v405, splat(1));
							v412 = cne_r(v409, splat(((v408 as i32)) as u32));
							v413 = bic_r(v3, v412);
							v415 = bsl_r(v413, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
							if v128 {
								v424 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r))));
								v425 = cne_r(v424, splat((0i64 as i32) as u32));
								v428 = v425;
								break 'b79;
							} else {
								v428 = splat(if v128 { u32::MAX } else { 0 });
								break 'b79;
							}
						}
						'b87: {
							v429 = v428;
							v430 = and_r(v3, v429);
							v431 = bic_r(v3, v429);
							v432 = any(&v430);
							if v432 {
								v435 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v437 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v438 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
								v440 = { let c0: R<2> = splat(0u32 as u32); let c1: R<2> = splat(0u32 as u32); ic49ea8ee82b08135(cx, fp.wrapping_add(18944), v430[0], v430[1], a0, v35, v435, v437, v438[0], v438[1], v438[2], v438[3], v415[0], v415[1], 0u64, c0[0], c0[1], 0u64, c1[0], c1[1], v131) };
								v443 = v440;
								break 'b87;
							} else {
								v443 = splat(v23 as u32);
								break 'b87;
							}
						}
						'b97: {
							v445 = bsl_r(v431, splat(0u32 as u32), v443);
							v446 = fla((fp as u64).wrapping_add(16640), 8);
							if v85 {
								v448 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r))));
								v449 = cne_r(v448, splat((0i64 as i32) as u32));
								v452 = v449;
								break 'b97;
							} else {
								v452 = splat(if v85 { u32::MAX } else { 0 });
								break 'b97;
							}
						}
						'b108: {
							v453 = v452;
							v454 = bic_r(v3, v453);
							v455 = bsl_r(v454, splat(0u32 as u32), splat(1u32 as u32));
							v456 = fla((fp as u64).wrapping_add(16896), 8);
							i83cc9ae77743c63d(cx, fp.wrapping_add(18944), v3[0], v3[1], v455[0], v455[1], a6[0], a6[1], a7, a8);
							v458 = fla((fp as u64).wrapping_add(22016), 8);
							cpyb((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(16896), &v3, 8);
							v461 = fla((fp as u64).wrapping_add(17152), 8);
							v462 = v445;
							v463 = fla((fp as u64).wrapping_add(17408), 8);
							i83cc9ae77743c63d(cx, fp.wrapping_add(18944), v3[0], v3[1], v462[0], v462[1], a6[0], a6[1], a7, a8);
							cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(17408), &v3, 8);
							v467 = fla((fp as u64).wrapping_add(17664), 8);
							v468 = v415;
							v471 = ceq_r(v468, splat(v131 as u32));
							v472 = bic_r(v3, v471);
							v473 = bsl_r(v472, splat(0u32 as u32), v462);
							v474 = fla((fp as u64).wrapping_add(17920), 8);
							i83cc9ae77743c63d(cx, fp.wrapping_add(18944), v3[0], v3[1], v473[0], v473[1], a6[0], a6[1], a7, a8);
							cpyb((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(17920), &v3, 8);
							if v85 {
								v479 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r))));
								v480 = cne_r(v479, splat((0i64 as i32) as u32));
								v483 = v480;
								break 'b108;
							} else {
								v483 = splat(if v85 { u32::MAX } else { 0 });
								break 'b108;
							}
						}
						'b115: {
							v484 = v483;
							v485 = and_r(v3, v484);
							v486 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r))));
							v489 = and_r(v483, cne_r(v486, splat(4294967295u32 as u32)));
							v490 = and_r(v3, v489);
							v491 = any(&v490);
							if v491 {
								v493 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r))));
								v494 = add_r(v493, v393);
								v495 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v496 = add_r(v494, v495);
								v497 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
								{ let c0: R<2> = splat(0u32 as u32); i9561afe9d339cb2e(cx, fp.wrapping_add(18944), v490[0], v490[1], a5, v496[0], v496[1], c0[0], c0[1], v497[0], v497[1], v497[2], v497[3]) };
								v499 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r))));
								v500 = add_r(v499, v393);
								v501 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v502 = add_r(v500, v501);
								v503 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r))));
								v505 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v506 = mul_r(splat(4u32 as u32), v502);
								{ let i = words2(v506); stj_u32(v490, v503, |j| ((0u64.wrapping_add((v505 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i865e7a296969f2ef(cx, fp.wrapping_add(20480), v490[0], v490[1], a5, v502[0], v502[1], v503[0], v503[1]);
								break 'b115;
							} else {
								break 'b115;
							}
						}
						'b120: {
							v516 = cne_r(v462, splat(0u32 as u32));
							v517 = and_r(v3, v516);
							v518 = any(&v517);
							if v518 {
								'b121: {
									v521 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v523 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v524 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
									if ((v230 != 4294967295u32)) {
										v541 = a3;
										break 'b121;
									} else {
										v541 = 0u64;
										break 'b121;
									}
								}
								v542 = add_r(splat(v230 as u32), v394);
								v543 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
								v544 = add_r(v542, v543);
								v545 = ld_u32(((fp as u64).wrapping_add(17664)) as *const u8, iota(0), 8);
								v547 = { let c0: R<2> = add_r(v395, v545); ic49ea8ee82b08135(cx, fp.wrapping_add(18944), v517[0], v517[1], a0, v35, v521, v523, v524[0], v524[1], v524[2], v524[3], v468[0], v468[1], v541, v544[0], v544[1], a4, c0[0], c0[1], v131) };
								break 'b120;
							} else {
								break 'b120;
							}
						}
						v528 = fla((fp as u64).wrapping_add(16644), 8);
						v529 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
						v530 = add_r(v393, v529);
						v531 = fla((fp as u64).wrapping_add(17156), 8);
						v532 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
						v533 = add_r(v394, v532);
						v534 = fla((fp as u64).wrapping_add(17668), 8);
						v535 = ld_u32(((fp as u64).wrapping_add(17668)) as *const u8, iota(0), 8);
						v536 = add_r(v395, v535);
						v537 = any(&v3);
						if v537 {
							v549 = v392.wrapping_add(a7);
							if v537 {
								if ((v549 < v119)) {
									(v392, v393, v394, v395) = (v549, v530, v533, v536);
									continue 'l72;
								} else {
									v417 = v536;
									break 'b73;
								}
							} else {
								v417 = v536;
								break 'b73;
							}
						} else {
							v417 = v536;
							break 'b73;
						}
					}
				} else {
					v417 = v263;
					break 'b73;
				}
			}
			v419 = (words2(v417)[first(&v3) & 7] as u32);
			v420 = ibd6eb83aa28d0866(cx, fp.wrapping_add(18944), v3[0], v3[1], a4, v419, a6[0], a6[1], a7, a8);
			return ;
		}
	}
}

/// `consolidate_encwords_inner`, called.
pub(super) unsafe extern "C" fn iecc924bef761a89e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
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
	let mut v5: R<2>;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	let mut v65: R<2>;
	let mut v68: R<4>;
	let mut v72: R<2>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: R<4>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v125: u64;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v133: R<4>;
	let mut v137: R<4>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v154: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	v5 = k;
	v43 = (fp as u64).wrapping_add(7936);
	v44 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(56832), v5[0], v5[1]);
	v46 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v49 = i0521637286ba8265(cx, fp.wrapping_add(56832), v5[0], v5[1], a3[0], a3[1], a3[2], a3[3], a27);
	v51 = ceq_r(v49, splat(4294967295u32 as u32));
	v52 = and_r(v5, v51);
	v53 = bic_r(v5, v52);
	v54 = any(&v53);
	if v54 {
		v56 = (words2(v49)[first(&v53) & 7] as u32);
		v57 = ib2c8daa93f6f3f3d(cx, fp.wrapping_add(56832), v53[0], v53[1], a3[0], a3[1], a3[2], a3[3], v56);
		v59 = lda_u32(add64(a3, splat64(12u64 as u64)), v53);
		v60 = mul_r(v49, v59);
		v63 = add64(splat64(a1 as u64), mul64(cat_w(v60, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
		v65 = lda_u32(add64(a3, splat64(16u64 as u64)), v53);
		v68 = add64(splat64(a2 as u64), cat_w(mul_r(v49, v65), R([vdupq_n_u32(0); 2])));
		v72 = mul_r(v49, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
		v74 = mul64(cat_w(v72, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
		v75 = add64(splat64(a4 as u64), v74);
		v76 = add64(splat64(a5 as u64), v74);
		v78 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v53, v72), 4);
		v79 = cne_r(v78, splat(0u32 as u32));
		v80 = v79;
		v81 = bic_r(v53, v80);
		v83 = ld_u32(base_on(&v81, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v81, v72), 4);
		v86 = orr_r(v79, cne_r(v83, splat(0u32 as u32)));
		v87 = and_r(v53, v86);
		v88 = orr_r(v52, v87);
		v89 = bic_r(v53, v88);
		v90 = any(&v89);
		if v90 {
			v95 = add_r(mul_r(sub_r(splat(a27 as u32), v57), splat(8u32 as u32)), a28);
			v96 = lda_u32(a3, v89);
			v101 = lda_u32_o(add64(v75, mul64(cat_w(add_r(splat(0u32 as u32), v96), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v89);
			v103 = cge_r(v95, v101);
			v104 = and_r(v89, v103);
			v105 = orr_r(v88, v104);
			v106 = bic_r(v89, v105);
			v107 = any(&v106);
			if v107 {
				'b9: {
					v110 = fla((fp as u64).wrapping_add(19968), 216);
					v111 = fla((fp as u64).wrapping_add(26880), 216);
					v112 = (l64(v63)[first(&v106) & 7] as u64);
					v113 = (l64(v68)[first(&v106) & 7] as u64);
					i1feb2da086cea5a7(cx, fp.wrapping_add(56832), v106[0], v106[1], v43, v112, v113, true);
					v115 = fla((fp as u64).wrapping_add(76800), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v106, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v106, 216);
					v119 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v120 = fla((fp as u64).wrapping_add(33792), 64);
					v121 = add64(v63, splat64(4u64 as u64));
					v122 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v106, v60), 4);
					v123 = i5a732ed55de22a90(cx, fp.wrapping_add(56832), v106[0], v106[1], v43, v122[0], v122[1]);
					v124 = fla((fp as u64).wrapping_add(35840), 64);
					v125 = (l64(v123)[first(&v106) & 7] as u64);
					v127 = eq64(v123, splat64(v125 as u64));
					v128 = bic_r(v106, v127);
					v129 = any(&v128);
					if v129 {
						i1b479001b0025f69(cx, fp.wrapping_add(56832), v106[0], v106[1], v123[0], v123[1], v123[2], v123[3], v119[0], v119[1]);
						v133 = fla((fp as u64).wrapping_add(59904), 64);
						cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59904), &v106, 64);
						break 'b9;
					} else {
						i2ce91dbc5485a937(cx, fp.wrapping_add(56832), v106[0], v106[1], v125, v119[0], v119[1]);
						v137 = fla((fp as u64).wrapping_add(59904), 64);
						cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59904), &v106, 64);
						break 'b9;
					}
				}
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v106, 64);
				v141 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v106, v60), 4);
				v142 = i5a732ed55de22a90(cx, fp.wrapping_add(56832), v106[0], v106[1], v43, v141[0], v141[1]);
				v143 = fla((fp as u64).wrapping_add(38144), 104);
				v145 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(12u64)) as *const u8, ix_on(v106, v60), 4);
				v146 = i5a732ed55de22a90(cx, fp.wrapping_add(56832), v106[0], v106[1], v43, v145[0], v145[1]);
				v147 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v106, 64);
				v149 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v151 = lda_u32_o(add64(v149, splat64(4u64 as u64)), v106);
				v152 = fla((fp as u64).wrapping_add(41472), 104);
				i3eb6b9a96c79df94(cx, fp.wrapping_add(56832), v106[0], v106[1], v146[0], v146[1], v146[2], v146[3], v110[0], v110[1], v110[2], v110[3], v151[0], v151[1]);
				v154 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(82944), &v106, 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v106, 104);
				v157 = fla((fp as u64).wrapping_add(44800), 360);
				iafe7bff90f2cb267(cx, fp.wrapping_add(56832), v106[0], v106[1], v110[0], v110[1], v110[2], v110[3], v120[0], v120[1], v120[2], v120[3], v142[0], v142[1], v142[2], v142[3], v143[0], v143[1], v143[2], v143[3]);
				v159 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v106, 360);
				id5a88196b8b2c093(cx, fp.wrapping_add(56832), v106[0], v106[1], v157[0], v157[1], v157[2], v157[3], v142[0], v142[1], v142[2], v142[3], v95[0], v95[1]);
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

/// `wv_row_hash`, called.
pub(super) unsafe extern "C" fn ieccd02e6d2b3ea38(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v19: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v39: u32;
	let mut v28: i64;
	let mut v29: u64;
	let mut v32: u32;
	let mut v36: u32;
	let mut v37: bool;
	let mut v45: u32;
	let mut v48: u32;
	'b4: {
		v1 = k;
		v19 = (2654435769u32 ^ a9);
		v22 = a1.wrapping_add(((a8.wrapping_add(8u32) as u64)));
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v23)) {
			(v26, v27) = (0u32, v19);
			'l3: loop {
				v28 = i744938445b3508a2(cx, fp.wrapping_add(10752), v1[0], v1[1], a0, a1, a2, a3, a4, a5, a6, a7, a8, v26);
				v29 = (v28 as u64);
				v32 = ((v27 ^ ((v29 as u32)))).wrapping_mul(2246822519u32);
				v36 = ((v32 ^ ((v29.wrapping_shr(32u64 as u32) as u32)))).wrapping_mul(3266489917u32);
				v37 = any(&v1);
				if v37 {
					v45 = v26.wrapping_add(1u32);
					if v37 {
						v48 = (((v22 as u64)) as *const u32).read_unaligned();
						if ((v45 < v48)) {
							(v26, v27) = (v45, v36);
							continue 'l3;
						} else {
							v39 = v36;
							break 'b4;
						}
					} else {
						v39 = v36;
						break 'b4;
					}
				} else {
					v39 = v36;
					break 'b4;
				}
			}
		} else {
			v39 = v19;
			break 'b4;
		}
	}
	return ((v39 ^ v39.wrapping_shr(15u32 as u32)));
}

/// `sk_end_few`, called.
pub(super) unsafe extern "C" fn iecd490004c174643(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v8: R<2>;
	let mut v29: R<4>;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v48: u64;
	let mut v49: i64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: i64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: i64;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v76: bool;
	let mut v98: u32;
	let mut v96: bool;
	let mut v84: R<2>;
	let mut v86: u32;
	let mut v99: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v114: u32;
	let mut v122: u32;
	let mut v131: R<2>;
	let mut v184: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: i64;
	let mut v186: u32;
	let mut v198: R<2>;
	let mut v212: i64;
	let mut v142: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v192: i64;
	let mut v194: i64;
	let mut v215: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: i64;
	let mut v151: R<2>;
	let mut v154: R<4>;
	let mut v155: i64;
	let mut v158: i64;
	let mut v159: u64;
	let mut v160: i64;
	let mut v162: u64;
	let mut v163: u64;
	let mut v204: u32;
	let mut v217: u64;
	let mut v167: u32;
	let mut v226: u32;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u64;
	let mut v240: i64;
	let mut v242: i64;
	let mut v260: u32;
	let mut v252: u32;
	let mut v261: u64;
	let mut v262: u64;
	let mut v264: u64;
	let mut v265: u8;
	let mut v268: u64;
	let mut v276: u32;
	'b4: {
		v8 = k;
		v29 = and_r(a1, splat64(((!(4095i64 as i64))) as u64));
		v30 = a0.wrapping_add(16u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v32 = (v31 as u32);
		v33 = ge64s(a1, splat64((0i64 as i64) as u64));
		v36 = and_r(v33, lt64(a1, splat64(4294967296u64 as u64)));
		v37 = (0u32 < v32);
		if v37 {
			(v39, v40, v41) = (v36, 0u32, v36);
			'l3: loop {
				'b11: {
					v42 = v39;
					v43 = and_r(v8, v42);
					v44 = a0.wrapping_add(1360u64);
					v48 = v44.wrapping_add((((v40 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
					v49 = (((base_on(&v43, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v51 = and_r(v39, ge64s(splat64(v49 as u64), v29));
					v52 = v51;
					v53 = and_r(v8, v52);
					v54 = (((base_on(&v53, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v57 = and_r(v51, lt64s(sub64(splat64(v54 as u64), v29), splat64((4096i64 as i64) as u64)));
					v58 = v41;
					v59 = and_r(v8, v58);
					v60 = any(&v59);
					if v60 {
						'b15: {
							v71 = (((v48 as u64)) as *const i64).read_unaligned();
							v72 = (v71 >= (0i64 as i64));
							if v72 {
								v80 = bsl_r(v59, splat(if ((((v71 as u64)) < 4294967296u64)) { u32::MAX } else { 0 }), splat(if v72 { u32::MAX } else { 0 }));
								v83 = v80;
								break 'b15;
							} else {
								v83 = splat(if v72 { u32::MAX } else { 0 });
								break 'b15;
							}
						}
						v84 = bsl_r(v59, v83, v41);
						v75 = v84;
						break 'b11;
					} else {
						v75 = v41;
						break 'b11;
					}
				}
				v76 = any(&v8);
				if v76 {
					v86 = v40.wrapping_add(1u32);
					if v76 {
						if ((v86 < v32)) {
							(v39, v40, v41) = (v57, v86, v75);
							continue 'l3;
						} else {
							(v62, v63) = (v57, v75);
							break 'b4;
						}
					} else {
						(v62, v63) = (v57, v75);
						break 'b4;
					}
				} else {
					(v62, v63) = (v57, v75);
					break 'b4;
				}
			}
		} else {
			(v62, v63) = (v36, v36);
			break 'b4;
		}
	}
	'b14: {
		v64 = v62;
		v65 = and_r(v8, v64);
		v66 = bic_r(v8, v64);
		v67 = any(&v65);
		if v67 {
			'b19: {
				if v67 {
					v98 = 0u32;
					'l18: loop {
						v99 = a0.wrapping_add(2384u64);
						(((v99.wrapping_add((((v98 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v67 {
							v114 = v98.wrapping_add(1u32);
							if v67 {
								if ((v114 < 4096u32)) {
									v98 = v114;
									continue 'l18;
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					}
				} else {
					break 'b19;
				}
			}
			'b36: {
				(((a0.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned((l64(v29)[last(&v65)] as i64));
				v107 = a0.wrapping_add(32u64);
				(((v107 as u64)) as *mut u64).write_unaligned(0u64);
				v109 = a0.wrapping_add(40u64);
				(((v109 as u64)) as *mut u64).write_unaligned(0u64);
				if v67 {
					if v37 {
						v122 = 0u32;
						'l42: loop {
							'b53: {
								v123 = a0.wrapping_add(1360u64);
								v126 = v123.wrapping_add((((v122 as u64)).wrapping_mul(16u64)));
								v127 = v126.wrapping_add(8u64);
								v128 = (((v127 as u64)) as *const i64).read_unaligned();
								if ((v128 > (0i64 as i64))) {
									v142 = 1u32;
									break 'b53;
								} else {
									v142 = 0u32;
									break 'b53;
								}
							}
							v143 = (v142 as u64);
							v144 = (((v107 as u64)) as *const u64).read_unaligned();
							(((v107 as u64)) as *mut u64).write_unaligned(v144.wrapping_add(v143));
							v147 = a0.wrapping_add(2384u64);
							v149 = (((v126.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v151 = lo::<2, 4>(sub64(splat64(v149 as u64), v29));
							v154 = add64(splat64(v147 as u64), mul64(cat_w(v151, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v155 = (((v127 as u64)) as *const i64).read_unaligned();
							{ let i = words2(v151); stj_u32(v65, splat(((v155 as u32)) as u32), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v158 = (((v127 as u64)) as *const i64).read_unaligned();
							v159 = (v158 as u64);
							v160 = (((v127 as u64)) as *const i64).read_unaligned();
							v162 = v159.wrapping_mul(((v160 as u64)));
							v163 = (((v109 as u64)) as *const u64).read_unaligned();
							(((v109 as u64)) as *mut u64).write_unaligned(v163.wrapping_add(v162));
							if v67 {
								v167 = v122.wrapping_add(1u32);
								if v67 {
									if ((v167 < v32)) {
										v122 = v167;
										continue 'l42;
									} else {
										break 'b36;
									}
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v131 = i44a4bba6207acdb5(cx, fp.wrapping_add(2560), v65[0], v65[1], a0, a1[0], a1[1], a1[2], a1[3], a2);
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
			(((v30 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			break 'b14;
		} else {
			break 'b14;
		}
	}
	v96 = any(&v66);
	if v96 {
		'b39: {
			v175 = v63;
			v176 = and_r(v66, v175);
			v177 = bic_r(v66, v175);
			v178 = any(&v176);
			if v178 {
				'b45: {
					i87aa60ef1b81029b(cx, fp.wrapping_add(2560), v176[0], v176[1], a0);
					if v178 {
						if v37 {
							v186 = 0u32;
							'l50: loop {
								v187 = a0.wrapping_add(1360u64);
								v190 = v187.wrapping_add((((v186 as u64)).wrapping_mul(16u64)));
								v192 = (((v190.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v194 = (((v190.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								if8f66ef7334bead1(cx, fp.wrapping_add(2560), v176[0], v176[1], a0, v192, ((v194 as u64)));
								if v178 {
									v204 = v186.wrapping_add(1u32);
									if v178 {
										if ((v204 < v32)) {
											v186 = v204;
											continue 'l50;
										} else {
											break 'b45;
										}
									} else {
										break 'b45;
									}
								} else {
									break 'b45;
								}
							}
						} else {
							break 'b45;
						}
					} else {
						break 'b45;
					}
				}
				v198 = i297f2311c9fba0d2(cx, fp.wrapping_add(2560), v176[0], v176[1], a0, a1[0], a1[1], a1[2], a1[3], a2);
				break 'b39;
			} else {
				break 'b39;
			}
		}
		v184 = any(&v177);
		if v184 {
			'b57: {
				v212 = (a0 as i64);
				if v184 {
					v215 = 0u32;
					'l56: loop {
						v217 = ((v212 as u64)).wrapping_add(51536u64);
						(((v217.wrapping_add((((v215 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v184 {
							v226 = v215.wrapping_add(1u32);
							if v184 {
								if ((v226 < 8192u32)) {
									v215 = v226;
									continue 'l56;
								} else {
									break 'b57;
								}
							} else {
								break 'b57;
							}
						} else {
							break 'b57;
						}
					}
				} else {
					break 'b57;
				}
			}
			'b74: {
				if v184 {
					if v37 {
						v234 = 0u32;
						'l79: loop {
							v235 = a0.wrapping_add(1360u64);
							v238 = v235.wrapping_add((((v234 as u64)).wrapping_mul(16u64)));
							v240 = (((v238.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v242 = (((v238.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
							i3688bb905b0d290d(cx, fp.wrapping_add(2560), v177[0], v177[1], a0, v240, ((v242 as u64)));
							if v184 {
								v252 = v234.wrapping_add(1u32);
								if v184 {
									if ((v252 < v32)) {
										v234 = v252;
										continue 'l79;
									} else {
										break 'b74;
									}
								} else {
									break 'b74;
								}
							} else {
								break 'b74;
							}
						}
					} else {
						break 'b74;
					}
				} else {
					break 'b74;
				}
			}
			'b85: {
				i4058e67e26a46fa0(cx, fp.wrapping_add(2560), v177[0], v177[1], a0, a1[0], a1[1], a1[2], a1[3], a2);
				if v184 {
					v260 = 0u32;
					'l84: loop {
						v261 = (v212 as u64);
						v262 = v261.wrapping_add(80u64);
						v264 = v262.wrapping_add(((v260 as u64)));
						v265 = i5f81e13174595c68(cx, fp.wrapping_add(3584), v177[0], v177[1], v261, v260);
						(((v264 as u64)) as *mut u8).write_unaligned(v265);
						if v184 {
							v276 = v260.wrapping_add(1u32);
							if v184 {
								if ((v276 < 256u32)) {
									v260 = v276;
									continue 'l84;
								} else {
									break 'b85;
								}
							} else {
								break 'b85;
							}
						} else {
							break 'b85;
						}
					}
				} else {
					break 'b85;
				}
			}
			v268 = (v212 as u64);
			(((v268.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
			(((v268.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `choice_const`, called.
pub(super) unsafe extern "C" fn ieceaa7421b606322(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u32, a1: i64) {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v17: u64;
	v3 = k;
	v17 = (fp as u64).wrapping_add(2560);
	(((v17.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(a0);
	(((v17.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned(a1);
	(((v17.wrapping_add(32u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v17.wrapping_add(40u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v17.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(1u64);
	(((v17.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(0u64);
	return ;
}

/// `merge_count_inner`, called.
pub(super) unsafe extern "C" fn ied08bf65a9e7b94b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v5: R<2>;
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
	let mut v83: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v109: R<2>;
	let mut v106: u32;
	let mut v107: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: u32;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v123: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: u32;
	let mut v180: u32;
	let mut v181: bool;
	let mut v184: u32;
	let mut v192: u64;
	let mut v193: u32;
	let mut v194: u32;
	let mut v199: u32;
	v5 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(8704);
	v58 = (fp as u64).wrapping_add(14336);
	id61a63ee2e419770(cx, fp.wrapping_add(40960), v5[0], v5[1]);
	v60 = (fp as u64).wrapping_add(57856);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i21caf6f2fed31640(cx, fp.wrapping_add(40960), v5[0], v5[1], a29);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i7ae4700ab417ae6a(cx, fp.wrapping_add(40960), v5[0], v5[1], v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v83 = a29.wrapping_sub(v67);
			v85 = ceq_r(a30, splat(0u32 as u32));
			v86 = and_r(v5, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v89 = a27.wrapping_add(0u64);
					v94 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v95 = (v83 >= v94);
					if v95 {
						v109 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v106 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v107 = (v106 != 0u32);
							if v107 {
								v122 = splat(if v107 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v118 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v120 = bsl_r(v86, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
								v122 = v120;
								break 'b13;
							}
						}
						v123 = bsl_r(v86, v122, splat(if v95 { u32::MAX } else { 0 }));
						v109 = v123;
						break 'b8;
					}
				}
				v110 = v109;
				v111 = bic_r(v86, v110);
				v113 = (words2(bsl_r(v111, splat(0u32 as u32), splat(1u32 as u32)))[first(&v86) & 7] as u32);
				(((v89 as u64)) as *mut u32).write_unaligned(v113);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v100 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v101 = (v100 != 0u32);
		if v101 {
			return ;
		} else {
			v126 = fla((fp as u64).wrapping_add(27904), 216);
			i1feb2da086cea5a7(cx, fp.wrapping_add(40960), v5[0], v5[1], v57, v71, v74, false);
			v128 = fla((fp as u64).wrapping_add(60928), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(60928), &v5, 216);
			v131 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v132 = v71.wrapping_add(4u64);
			v133 = (((v132 as u64)) as *const u32).read_unaligned();
			v134 = ie1a04c412fb097b9(cx, fp.wrapping_add(40960), v5[0], v5[1], v57, v133);
			v135 = fla((fp as u64).wrapping_add(36864), 64);
			i2ce91dbc5485a937(cx, fp.wrapping_add(40960), v5[0], v5[1], v134, v131[0], v131[1]);
			v137 = fla((fp as u64).wrapping_add(44032), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(44032), &v5, 64);
			v140 = ld_u64(((fp as u64).wrapping_add(36864).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v142 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(24u64)) as *const u8, iota(0), 64);
			v144 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(28u64)) as *const u8, iota(0), 64);
			v146 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(32u64)) as *const u8, iota(0), 64);
			v147 = (((v132 as u64)) as *const u32).read_unaligned();
			v148 = ie1a04c412fb097b9(cx, fp.wrapping_add(40960), v5[0], v5[1], v57, v147);
			(v150, v151, v152) = (0u32, 0u32, 0u32);
			'l14: loop {
				'b19: {
					v155 = add_r(splat(v83.wrapping_mul(64u32).wrapping_add(v150) as u32), a30);
					v157 = clt_r(add_r(splat(v150 as u32), a30), splat(64u32 as u32));
					v160 = and_r(v157, clt_r(v155, v131));
					v161 = and_r(v5, v160);
					v162 = bic_r(v5, v160);
					v167 = lda_u32(add64(v140, cat_w(add_r(v142, mul_r(splat(4u32 as u32), v155)), R([vdupq_n_u32(0); 2]))), v161);
					v168 = bsl_r(v162, splat((0i64 as i32) as u32), v167);
					v170 = cne_r(v168, splat((0i64 as i32) as u32));
					v171 = bic_r(v5, v170);
					v173 = { let c0: R<2> = bsl_r(v171, splat(0u32 as u32), splat(1u32 as u32)); i9dc5833b91ef5fdc(cx, fp.wrapping_add(40960), v5[0], v5[1], c0[0], c0[1], a30[0], a30[1], a31, a27) };
					v174 = v151.wrapping_add(v173);
					v176 = R(core::array::from_fn::<_, 2, _>(|r| vcgtq_s32(vreinterpretq_s32_u32(v168.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v177 = bic_r(v5, v176);
					v179 = { let c0: R<2> = bsl_r(v177, splat(0u32 as u32), splat(1u32 as u32)); i9dc5833b91ef5fdc(cx, fp.wrapping_add(40960), v5[0], v5[1], c0[0], c0[1], a30[0], a30[1], a31, a27) };
					v180 = v152.wrapping_add(v179);
					v181 = any(&v5);
					if v181 {
						v184 = v150.wrapping_add(a31);
						if v181 {
							if ((v184 < 64u32)) {
								(v150, v151, v152) = (v184, v174, v180);
								continue 'l14;
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v87 {
					v192 = (((fp as u64).wrapping_add(36864).wrapping_add(0u64).wrapping_add(first(&v86) as u64 * 64)) as *const u64).read_unaligned();
					v193 = (((fp as u64).wrapping_add(36864).wrapping_add(28u64).wrapping_add(first(&v86) as u64 * 64)) as *const u32).read_unaligned();
					v194 = 4u32.wrapping_mul(v83);
					(((v192.wrapping_add(((v193.wrapping_add(v194) as u64))) as u64)) as *mut u32).write_unaligned(v174);
					v199 = (((fp as u64).wrapping_add(36864).wrapping_add(32u64).wrapping_add(first(&v86) as u64 * 64)) as *const u32).read_unaligned();
					(((v192.wrapping_add(((v199.wrapping_add(v194) as u64))) as u64)) as *mut u32).write_unaligned(v180);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `wv_known_mask`, called.
pub(super) unsafe extern "C" fn ied535ed4be035a85(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v33: bool;
	let mut v31: bool;
	let mut v38: bool;
	let mut v36: bool;
	let mut v41: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u32;
	'b4: {
		v0 = k;
		v11 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v23 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v15)))) as u64))) as u64)) as *const u32).read_unaligned();
					v24 = (v23 == 2u32);
					if v24 {
						v33 = v24;
						break 'b7;
					} else {
						v31 = (v23 == 4u32);
						v33 = v31;
						break 'b7;
					}
				}
				'b10: {
					if v33 {
						v38 = v33;
						break 'b10;
					} else {
						v36 = (v23 == 5u32);
						v38 = v36;
						break 'b10;
					}
				}
				'b13: {
					if v38 {
						v41 = (v16 | 1u32.wrapping_shl(v15 as u32));
						v44 = v41;
						break 'b13;
					} else {
						v44 = v16;
						break 'b13;
					}
				}
				v45 = any(&v0);
				if v45 {
					v47 = v15.wrapping_add(1u32);
					if v45 {
						v50 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v47 < v50)) {
							(v15, v16) = (v47, v44);
							continue 'l3;
						} else {
							v26 = v44;
							break 'b4;
						}
					} else {
						v26 = v44;
						break 'b4;
					}
				} else {
					v26 = v44;
					break 'b4;
				}
			}
		} else {
			v26 = 0u32;
			break 'b4;
		}
	}
	return v26;
}

/// `wv_end`, called.
pub(super) unsafe extern "C" fn ied76e7fcb0b59a9d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v20: u32;
	let mut v26: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: bool;
	let mut v43: bool;
	let mut v41: bool;
	let mut v50: u32;
	let mut v47: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u32;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v87: bool;
	let mut v95: u64;
	let mut v96: u32;
	let mut v100: u32;
	let mut v105: u32;
	let mut v119: u32;
	let mut v130: u32;
	let mut v144: u32;
	let mut v142: u32;
	let mut v156: u32;
	let mut v147: u32;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v20 = 0u32;
		v26 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v26.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = i5a7dd0a10ca1badc(cx, fp.wrapping_add(3584), v2[0], v2[1], a0, v33, a4);
		v36 = a0.wrapping_add(((v34 as u64)));
		v37 = (((v36 as u64)) as *const u32).read_unaligned();
		v38 = (v37 == 6u32);
		if v38 {
			v43 = v38;
			break 'b3;
		} else {
			v41 = (v37 == 8u32);
			v43 = v41;
			break 'b3;
		}
	}
	'b6: {
		if ((!v43)) {
			v50 = 4294967295u32;
			break 'b6;
		} else {
			v47 = (((v36 as u64)) as *const u32).read_unaligned();
			if ((v47 == 8u32)) {
				v50 = 4294967294u32;
				break 'b6;
			} else {
				'b11: {
					v53 = a0.wrapping_add(488u64);
					v54 = (((v53 as u64)) as *const u32).read_unaligned();
					v55 = 4u32.wrapping_mul(v33);
					v59 = (((a0.wrapping_add(((v54.wrapping_add(v55) as u64))) as u64)) as *const u32).read_unaligned();
					v63 = (((a0.wrapping_add(((v59.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v63 == 0u32)) {
						v66 = (((v53 as u64)) as *const u32).read_unaligned();
						v70 = (((a0.wrapping_add(((v66.wrapping_add(v55) as u64))) as u64)) as *const u32).read_unaligned();
						v74 = (((a0.wrapping_add(((v70.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
						(v83, v84, v85, v86) = (v2, v74, v20, 4294967295u32);
						break 'b11;
					} else {
						v79 = (((a0.wrapping_add(((v34.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v80 = i493c5b8bad199850(cx, fp.wrapping_add(3584), v2[0], v2[1], a1, v79);
						if ((v80 == 4294967295u32)) {
							(v83, v84, v85, v86) = (v10, v20, 4294967293u32, v80);
							break 'b11;
						} else {
							v95 = a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v80).wrapping_add(4u32))) as u64)));
							v96 = (((v95 as u64)) as *const u32).read_unaligned();
							if ((v96 == 4294967295u32)) {
								(v83, v84, v85, v86) = (v10, v20, 4294967293u32, v80);
								break 'b11;
							} else {
								v100 = (((v95 as u64)) as *const u32).read_unaligned();
								(v83, v84, v85, v86) = (v2, v100, v20, v80);
								break 'b11;
							}
						}
					}
				}
				v87 = any(&v83);
				if v87 {
					'b20: {
						if ((v84 == 4294967295u32)) {
							break 'b20;
						} else {
							if ((v84.checked_div(8u32).unwrap_or(0) != a5)) {
								break 'b20;
							} else {
								if v87 {
									'b29: {
										if ((v86 != 4294967295u32)) {
											v119 = (((a0.wrapping_add(((v34.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											if ((((v119 & 16777216u32)) != 0u32)) {
												'b34: {
													v130 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v86).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v130 == 4294967295u32)) {
														v144 = 4294967295u32;
														break 'b34;
													} else {
														v142 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v130).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v144 = v142;
														break 'b34;
													}
												}
												'b37: {
													if ((v144 == 4294967295u32)) {
														break 'b37;
													} else {
														if ((v144.checked_div(8u32).unwrap_or(0) != a5)) {
															break 'b37;
														} else {
															break 'b29;
														}
													}
												}
												v147 = if any(&v83) { 4294967292u32 } else { v85 };
												v50 = v147;
												break 'b6;
											} else {
												break 'b29;
											}
										} else {
											break 'b29;
										}
									}
									if v87 {
										v156 = if any(&v83) { v84.checked_rem(8u32).unwrap_or(0) } else { v85 };
										v50 = v156;
										break 'b6;
									} else {
										v50 = v85;
										break 'b6;
									}
								} else {
									v50 = v85;
									break 'b6;
								}
							}
						}
					}
					v105 = if any(&v83) { 4294967295u32 } else { v85 };
					v50 = v105;
					break 'b6;
				} else {
					v50 = v85;
					break 'b6;
				}
			}
		}
	}
	return v50;
}

/// `semi_change_semi_items`'s chunk of every lane.
pub(super) unsafe fn ied80dbdfdfe84923(cx: Cx) {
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
	ifbec47f5d2e40b2f(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `live_row`, called.
pub(super) unsafe extern "C" fn iedbbf9e92ff1f868(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v7: u32;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v16: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v65: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v7 = 0u32;
	(v9, v10, v11, v12, v13) = (v0, splat(a1 as u32), splat(v7 as u32), splat(v7 as u32), v4);
	'l1: loop {
		'b6: {
			v14 = any(&v9);
			if v14 {
				v20 = cne_r(v10, splat(4294967295u32 as u32));
				v21 = and_r(v9, v20);
				v22 = any(&v21);
				if v22 {
					'b11: {
						v25 = fla((fp as u64).wrapping_add(7680), 80);
						v26 = fla((fp as u64).wrapping_add(10240), 80);
						icf939e100a32448a(cx, fp.wrapping_add(13824), v21[0], v21[1], a0, v10[0], v10[1]);
						v28 = fla((fp as u64).wrapping_add(22528), 80);
						cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(22528), &v21, 80);
						cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(10240), &v21, 80);
						v32 = ld_u32(((fp as u64).wrapping_add(10240).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v33 = bsl_r(v21, v32, v11);
						v34 = { let c0: R<4> = splat64(a0 as u64); iba8ec6214fc1ccd3(cx, fp.wrapping_add(13824), v21[0], v21[1], c0[0], c0[1], c0[2], c0[3], v25[0], v25[1], v25[2], v25[3], a2[0], a2[1]) };
						v35 = cne_r(v34, splat(4294967295u32 as u32));
						v36 = v35;
						v37 = and_r(v21, v36);
						v38 = any(&v37);
						if v38 {
							'b12: {
								v41 = i51b96a358c13a205(cx, fp.wrapping_add(23552), v37[0], v37[1], a0, a1, v34[0], v34[1]);
								v42 = cne_r(v41, splat(4294967295u32 as u32));
								v43 = v42;
								v44 = and_r(v37, v43);
								v45 = any(&v44);
								if v45 {
									v56 = fla((fp as u64).wrapping_add(20224), 80);
									icf939e100a32448a(cx, fp.wrapping_add(23552), v44[0], v44[1], a0, v41[0], v41[1]);
									v58 = fla((fp as u64).wrapping_add(32256), 80);
									cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(32256), &v44, 80);
									v60 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(a1 as u32); ia1f2a63c09be53da(cx, fp.wrapping_add(23552), v44[0], v44[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v41[0], v41[1], v56[0], v56[1], v56[2], v56[3], v34[0], v34[1]) };
									v61 = bsl_r(v44, v60, v42);
									v64 = v61;
									break 'b12;
								} else {
									v64 = v42;
									break 'b12;
								}
							}
							v65 = bsl_r(v37, v64, v35);
							v48 = v65;
							break 'b11;
						} else {
							v48 = v35;
							break 'b11;
						}
					}
					v49 = v48;
					v50 = and_r(v21, v49);
					v51 = bsl_r(v50, v34, v12);
					v52 = orr_r(v13, v50);
					v53 = bic_r(v21, v52);
					v54 = bsl_r(v53, v33, v10);
					(v9, v10, v11, v12, v13) = (v53, v54, v33, v51, v52);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v16 = bic_r(v0, v13);
		return bsl_r(v16, splat(4294967295u32 as u32), v12);
	}
}

/// `delta_guard_inner`, called.
pub(super) unsafe extern "C" fn iedc7272c1f18f8da(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a24_0: uint32x4_t, a24_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a24 = R([a24_0, a24_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as u64);
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as *const u64).read_unaligned();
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
	let mut v5: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v103: R<2>;
	let mut v104: u32;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: bool;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: u64;
	let mut v131: u32;
	let mut v135: u32;
	let mut v137: i32;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v157: u32;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v152: u32;
	let mut v165: u32;
	let mut v179: u32;
	let mut v187: u32;
	v5 = k;
	v48 = (((a1 as u64)) as *const u32).read_unaligned();
	v50 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = cne_r(a24, splat(0u32 as u32));
	v73 = and_r(v5, v72);
	v74 = bic_r(v5, v73);
	v75 = any(&v74);
	if v75 {
		v77 = (fp as u64).wrapping_add(7680);
		v78 = (fp as u64).wrapping_add(13312);
		i1a9cf72be1115e0e(cx, fp.wrapping_add(21504), v74[0], v74[1]);
		v80 = (fp as u64).wrapping_add(38400);
		core::ptr::copy((v80 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
		core::ptr::copy((v78 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
		v83 = ie1a04c412fb097b9(cx, fp.wrapping_add(21504), v74[0], v74[1], v77, v48);
		v84 = (fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v84 as u64) as *mut u8, 0, 32);
		(((v84 as u64)) as *mut u32).write_unaligned(v50);
		v87 = (fp as u64).wrapping_add(19204);
		(((v87 as u64)) as *mut u32).write_unaligned(v52);
		v89 = (fp as u64).wrapping_add(19208);
		(((v89 as u64)) as *mut u32).write_unaligned(v54);
		v91 = (fp as u64).wrapping_add(19212);
		(((v91 as u64)) as *mut u32).write_unaligned(v56);
		v93 = (fp as u64).wrapping_add(19216);
		(((v93 as u64)) as *mut u32).write_unaligned(v58);
		v95 = (fp as u64).wrapping_add(19220);
		(((v95 as u64)) as *mut u32).write_unaligned(v60);
		v97 = (fp as u64).wrapping_add(19224);
		(((v97 as u64)) as *mut u32).write_unaligned(v62);
		v99 = (fp as u64).wrapping_add(19228);
		(((v99 as u64)) as *mut u32).write_unaligned(v64);
		(v103, v104, v105) = (v74, 0u32, splat(if true { u32::MAX } else { 0 }));
		'l3: loop {
			'b8: {
				v106 = any(&v103);
				if v106 {
					'b9: {
						v115 = (v104 < v66);
						if v115 {
							v119 = bsl_r(v103, splat(if ((v104 < 8u32)) { u32::MAX } else { 0 }), splat(if v115 { u32::MAX } else { 0 }));
							v122 = v119;
							break 'b9;
						} else {
							v122 = splat(if v115 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					v123 = v122;
					v124 = and_r(v103, v123);
					v125 = any(&v124);
					if v125 {
						'b20: {
							v127 = v83.wrapping_add(320u64);
							v131 = (((v84.wrapping_add((((v104 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v135 = (((v127.wrapping_add(((4u32.wrapping_mul(v131) as u64))) as u64)) as *const u32).read_unaligned();
							v137 = (((v135 != 0u32)) as i32);
							if ((v137 == ((((((v68.wrapping_shr(v104 as u32) & 1u32)) != 0u32)) as i32)))) {
								v145 = bsl_r(v124, splat(if false { u32::MAX } else { 0 }), v105);
								v148 = v145;
								break 'b20;
							} else {
								v148 = v105;
								break 'b20;
							}
						}
						v149 = bic_r(v124, v73);
						v150 = any(&v149);
						if v150 {
							v152 = v104.wrapping_add(1u32);
							(v103, v104, v105) = (v149, v152, v148);
							continue 'l3;
						} else {
							v108 = v148;
							break 'b8;
						}
					} else {
						v108 = v105;
						break 'b8;
					}
				} else {
					v108 = v105;
					break 'b8;
				}
			}
			v109 = v108;
			v110 = and_r(v74, v109);
			v111 = orr_r(v73, v110);
			v112 = bic_r(v74, v111);
			v113 = any(&v112);
			if v113 {
				if v113 {
					if ((0u32 < v70)) {
						v157 = 0u32;
						'l21: loop {
							'b27: {
								if v113 {
									v165 = 0u32;
									'l26: loop {
										(((a2.wrapping_add((((v157.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))).wrapping_add(32u32).wrapping_add(v165) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v113 {
											v179 = v165.wrapping_add(1u32);
											if v113 {
												if ((v179 < 32u32)) {
													v165 = v179;
													continue 'l26;
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
								} else {
									break 'b27;
								}
							}
							if v113 {
								v187 = v157.wrapping_add(1u32);
								if v113 {
									if ((v187 < v70)) {
										v157 = v187;
										continue 'l21;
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
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `merge_xpasses_items_n`, called.
pub(super) unsafe extern "C" fn iee04e28f852edac9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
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
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v49: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v66: u64;
	let mut v68: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v77: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(14336);
		i74b7b1a1f67c88e7(cx, fp.wrapping_add(39936), v3[0], v3[1], a0, a1, a2, false);
		v15 = (fp as u64).wrapping_add(59904);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = ie1a04c412fb097b9(cx, fp.wrapping_add(39936), v3[0], v3[1], a0, v22);
		v24 = (fp as u64).wrapping_add(23296);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(39936), v3[0], v3[1], v23, v19);
		v26 = (fp as u64).wrapping_add(43008);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v30 = (((v24.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v21 as u64)) as *const u32).read_unaligned();
		v32 = ie1a04c412fb097b9(cx, fp.wrapping_add(39936), v3[0], v3[1], a0, v31);
		v33 = (fp as u64).wrapping_add(39936);
		core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v49 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = (((v30.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v46 < v44)) {
					v53 = v44;
					break 'b6;
				} else {
					v53 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				v54 = (fp as u64).wrapping_add(25600);
				i5d5a4d28e9d42f8a(cx, fp.wrapping_add(39936), v3[0], v3[1], v12);
				v56 = (fp as u64).wrapping_add(55808);
				core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54 as u64)) as *const u32).read_unaligned();
				v59 = (fp as u64).wrapping_add(32512);
				i5d5a4d28e9d42f8a(cx, fp.wrapping_add(39936), v3[0], v3[1], v12);
				core::ptr::copy((v56 as u64) as *const u8, (v59 as u64) as *mut u8, 216);
				v63 = (((v59.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v64 = v58.wrapping_add(v63);
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v66 = (((v33 as u64)) as *const u64).read_unaligned();
				v68 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v69 = v64.wrapping_mul(v68);
				v71 = (((v30.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((v71 < v69)) {
					v76 = v69;
					break 'b9;
				} else {
					v76 = 0u32;
					break 'b9;
				}
			}
			v77 = v53.wrapping_add(v76);
			v49 = v77;
			break 'b3;
		}
	}
	return v49;
}

/// `fx_hi`, called.
pub(super) unsafe extern "C" fn iee0cb381d1ce18d7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v45: R<2>;
	v0 = k;
	v14 = add64(a0, splat64(8u64 as u64));
	v15 = lda_u64(v14, v0);
	v21 = lda_u32_o(add64(v15, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
	v23 = lda_u32(add64(a0, splat64(52u64 as u64)), v0);
	v24 = ceq_r(v23, splat(2u32 as u32));
	v25 = v24;
	v26 = and_r(v0, v25);
	v28 = lda_u32(add64(a0, splat64(44u64 as u64)), v26);
	v30 = and_r(v24, ceq_r(v28, splat(1u32 as u32)));
	v31 = v30;
	v32 = and_r(v0, v31);
	v34 = lda_u32(add64(a0, splat64(40u64 as u64)), v32);
	v37 = and_r(v30, cne_r(v34, splat(0u32 as u32)));
	v38 = and_r(v0, v37);
	v39 = bic_r(v0, v37);
	v40 = lda_u64(v14, v38);
	v45 = lda_u32_o(add64(v40, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v38);
	return sub_r(v21, bsl_r(v39, splat(0u32 as u32), v45));
}

/// `wave_gate_pick_items_inner`, called.
pub(super) unsafe extern "C" fn iee52ae8fec5e4c3e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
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
				v68 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v60[0], v60[1], v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i35190fcf5d9a7fd1(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v60[0], v60[1], v88, v147);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
		return ;
	} else {
		return ;
	}
}

/// `rel_create`, called.
pub(super) unsafe extern "C" fn iee7a2221653cef0a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v58: u32;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v55: R<4>;
	let mut v56: bool;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v77: u32;
	let mut v64: u32;
	let mut v80: R<2>;
	let mut v82: R<4>;
	let mut v69: u32;
	let mut v86: u32;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: u32;
	let mut v94: R<2>;
	let mut v98: R<2>;
	'b5: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = ib470aa57809f3971(cx, fp.wrapping_add(3072), v2[0], v2[1], a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (fp as u64).wrapping_add(2304);
				(((v33 as u64)) as *mut u32).write_unaligned(0u32);
				if v31 {
					v58 = (((v33 as u64)) as *const u32).read_unaligned();
					if ((v58 < v25)) {
						'l9: loop {
							v39 = (((v33 as u64)) as *const u32).read_unaligned();
							v40 = add_r(v26, splat(v39 as u32));
							{ let i = words2(v40); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v64 = (((v33 as u64)) as *const u32).read_unaligned();
								(((v33 as u64)) as *mut u32).write_unaligned(v64.wrapping_add(8u32));
								if v31 {
									v69 = (((v33 as u64)) as *const u32).read_unaligned();
									if ((v69 < v25)) {
										continue 'l9;
									} else {
										break 'b8;
									}
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b14: {
				v45 = add_r(v26, splat(0u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v45, 1, v30, splat(a4 as u32));
				v49 = add_r(v26, splat(208u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v49, 1, v30, splat(4294967295u32 as u32));
				v55 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
				v56 = (a5 == 4294967295u32);
				if v56 {
					v77 = 0u32;
					break 'b14;
				} else {
					v77 = a5;
					break 'b14;
				}
			}
			'b21: {
				stg_u16_o((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)) as *mut u8, v26, 1, v30, splat(((v77 as u16)) as u32));
				v80 = add_r(v26, splat(32u32 as u32));
				v82 = add64(splat64(a0 as u64), cat_w(v80, R([vdupq_n_u32(0); 2])));
				if v56 {
					v86 = 0u32;
					break 'b21;
				} else {
					v86 = 1u32;
					break 'b21;
				}
			}
			stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v80, 1, v30, splat(v86 as u32));
			v88 = add_r(v26, splat(40u32 as u32));
			v89 = add_r(v26, splat(256u32 as u32));
			v90 = i127c16aae8aed8f2(cx, fp.wrapping_add(3072), v30[0], v30[1], a6);
			i0f2acf12f02c88cc(cx, fp.wrapping_add(3072), v30[0], v30[1], a0, v88[0], v88[1], v89[0], v89[1], a3, a4, v90);
			core::ptr::write_bytes((v33 as u64) as *mut u8, 0, 4);
			(((v33 as u64)) as *mut u32).write_unaligned(4u32);
			v94 = add_r(v26, splat(72u32 as u32));
			{ let c0: R<2> = add_r(v89, splat(a4.wrapping_mul(776u32) as u32)); i0f2acf12f02c88cc(cx, fp.wrapping_add(3072), v30[0], v30[1], a0, v94[0], v94[1], c0[0], c0[1], v33, 1u32, 6u32) };
			v98 = bsl_r(v30, v26, splat(4294967295u32 as u32));
			v37 = v98;
			break 'b5;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v37;
}

