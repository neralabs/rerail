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
pub(super) unsafe fn i82cc6d4ed9f4eb93(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<1>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<1>;
	let mut v20: u32;
	let mut v32: i32;
	let mut v33: i64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u64;
	let mut v56: u64;
	let mut v60: u64;
	let mut v64: u64;
	let mut v67: u64;
	let mut v68: u32;
	let mut v69: bool;
	let mut v71: bool;
	let mut v74: bool;
	let mut v78: u64;
	let mut v79: u32;
	let mut v80: bool;
	let mut v75: bool;
	let mut v82: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: bool;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v95: u32;
	let mut v97: bool;
	let mut v98: u64;
	let mut v99: u64;
	let mut v104: u32;
	let mut v108: u32;
	let mut v112: bool;
	let mut v116: bool;
	let mut v121: u32;
	let mut v125: bool;
	let mut v127: bool;
	let mut v130: bool;
	let mut v132: i32;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v177: bool;
	let mut v154: R<2>;
	let mut v599: u64;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v195: u32;
	let mut v196: R<2>;
	let mut v600: u64;
	let mut v197: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v181: u32;
	let mut v182: u32;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v169: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v234: u64;
	let mut v213: R<1>;
	let mut v217: R<1>;
	let mut v215: R<1>;
	let mut v246: u32;
	let mut v249: u32;
	let mut v239: u32;
	let mut v240: R<2>;
	let mut v242: u32;
	let mut v219: R<1>;
	let mut v231: R<1>;
	let mut v251: u64;
	let mut v259: u32;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v267: R<2>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v222: u32;
	let mut v224: u32;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v253: u32;
	let mut v256: u32;
	let mut v268: R<1>;
	let mut v269: R<2>;
	let mut v601: u64;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v418: u32;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<2>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v450: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v427: R<2>;
	let mut v602: u64;
	let mut v429: R<2>;
	let mut v431: u32;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v438: u32;
	let mut v439: bool;
	let mut v440: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v452: u32;
	let mut v453: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v300: R<1>;
	let mut v301: R<2>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<2>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v334: R<2>;
	let mut v468: u32;
	let mut v470: u32;
	let mut v471: R<2>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v477: R<1>;
	let mut v366: u64;
	let mut v367: u32;
	let mut v352: R<2>;
	let mut v335: bool;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<2>;
	let mut v337: u32;
	let mut v338: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v357: u64;
	let mut v358: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v386: u32;
	let mut v387: R<1>;
	let mut v388: R<2>;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v395: R<1>;
	let mut v401: R<2>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<2>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v402: R<2>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<2>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v491: R<1>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v497: R<2>;
	let mut v498: R<1>;
	let mut v499: R<2>;
	let mut v503: R<2>;
	let mut v504: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v512: R<2>;
	let mut v373: u32;
	let mut v410: u32;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v521: R<1>;
	let mut v376: u32;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<2>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v543: u64;
	let mut v544: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v559: u32;
	let mut v561: u32;
	let mut v562: R<2>;
	let mut v566: R<2>;
	let mut v578: R<2>;
	let mut v582: R<2>;
	let mut v580: R<2>;
	let mut v567: R<2>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<2>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<2>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: bool;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: u64;
	let mut v589: R<1>;
	let mut v591: u32;
	'b5: {
		v3 = k;
		v20 = 0u32;
		v32 = 0i32;
		v33 = 0i64;
		v36 = 0u64;
		v37 = (fp as u64).wrapping_add(7936);
		v38 = (fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v38 as u64) as *mut u8, 0, 8);
		v40 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v38 as u64)) as *mut u32).write_unaligned(((v40 as u32)));
		v43 = (fp as u64).wrapping_add(19204);
		v45 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v43 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
		v48 = (fp as u64).wrapping_add(19456);
		core::ptr::copy((v38 as u64) as *const u8, (v48 as u64) as *mut u8, 8);
		v50 = (fp as u64).wrapping_add(8192);
		core::ptr::copy((v48 as u64) as *const u8, (v50 as u64) as *mut u8, 8);
		core::ptr::copy((v50 as u64) as *const u8, (v37 as u64) as *mut u8, 8);
		v53 = (fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v38 as u64) as *mut u8, 0, 8);
		v56 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v38 as u64)) as *mut u32).write_unaligned(((v56 as u32)));
		v60 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v43 as u64)) as *mut u32).write_unaligned(((v60 as u32)));
		core::ptr::copy((v38 as u64) as *const u8, (v48 as u64) as *mut u8, 8);
		v64 = (fp as u64).wrapping_add(8704);
		core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 8);
		core::ptr::copy((v64 as u64) as *const u8, (v53 as u64) as *mut u8, 8);
		v67 = (fp as u64).wrapping_add(7940);
		v68 = (((v67 as u64)) as *const u32).read_unaligned();
		v69 = (v68 != 4294967295u32);
		if v69 {
			v71 = (!a2);
			if v71 {
				v74 = v71;
				break 'b5;
			} else {
				v78 = (fp as u64).wrapping_add(8452);
				v79 = (((v78 as u64)) as *const u32).read_unaligned();
				v80 = (v79 != 4294967295u32);
				v74 = v80;
				break 'b5;
			}
		} else {
			v74 = v69;
			break 'b5;
		}
	}
	'b8: {
		v75 = (a5 != 0u64);
		if v75 {
			v82 = (fp as u64).wrapping_add(8452);
			v83 = (((v82 as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 4294967295u32);
			v87 = v84;
			break 'b8;
		} else {
			v87 = v75;
			break 'b8;
		}
	}
	'b11: {
		v88 = (fp as u64).wrapping_add(9472);
		v89 = (fp as u64).wrapping_add(10240);
		ifb234673a472ae46(cx, fp.wrapping_add(18944), v3, a0, v37);
		v91 = (fp as u64).wrapping_add(31232);
		core::ptr::copy((v91 as u64) as *const u8, (v89 as u64) as *mut u8, 24);
		core::ptr::copy((v89 as u64) as *const u8, (v88 as u64) as *mut u8, 24);
		v95 = (((v89.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v97 = ((((v89.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v98 = (fp as u64).wrapping_add(11008);
		v99 = (fp as u64).wrapping_add(11776);
		ifb234673a472ae46(cx, fp.wrapping_add(18944), v3, a0, v53);
		core::ptr::copy((v91 as u64) as *const u8, (v99 as u64) as *mut u8, 24);
		core::ptr::copy((v99 as u64) as *const u8, (v98 as u64) as *mut u8, 24);
		v104 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v74 {
			v108 = v95;
			break 'b11;
		} else {
			v108 = 0u32;
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v87 {
				v112 = v87;
				break 'b16;
			} else {
				if v74 {
					v116 = (!v97);
					v112 = v116;
					break 'b16;
				} else {
					v112 = v74;
					break 'b16;
				}
			}
		} else {
			v112 = a2;
			break 'b16;
		}
	}
	'b21: {
		if v112 {
			v121 = v104;
			break 'b21;
		} else {
			v121 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if v74 {
			v125 = a2;
			break 'b24;
		} else {
			v125 = v74;
			break 'b24;
		}
	}
	'b27: {
		if v125 {
			v127 = (!v97);
			v130 = v127;
			break 'b27;
		} else {
			v130 = v125;
			break 'b27;
		}
	}
	v132 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v133 = (v132 as u32);
	(v135, v136, v137, v138) = (v3, a6, splat(v20 as u32), splat(0u32 as u32));
	'l28: loop {
		'b33: {
			v139 = any(&v135);
			if v139 {
				v142 = clt_r(v136, splat(v108 as u32));
				v143 = and_r(v135, v142);
				v144 = any(&v143);
				if v144 {
					'b38: {
						v147 = id9ae0fc73a5b7ab4(cx, fp.wrapping_add(18944), v143, a0, v88, v136);
						v148 = cne_r(v147, splat(4294967295u32 as u32));
						v149 = v148;
						v150 = and_r(v143, v149);
						v151 = any(&v150);
						if v151 {
							v154 = fla((fp as u64).wrapping_add(14336), 4);
							v599 = (fp as u64).wrapping_add(14336);
							v155 = i0742b4f0c1683374(cx, fp.wrapping_add(18944), v150, a0, a1, a2, v147, v599);
							v157 = bsl_r(v150, cne_r(v155, splat((0i64 as i32) as u32)), v148);
							v160 = v157;
							break 'b38;
						} else {
							v160 = v148;
							break 'b38;
						}
					}
					v161 = v160;
					v162 = and_r(v143, v161);
					v163 = bic_r(v143, v161);
					v165 = bsl_r(v163, splat(0u32 as u32), bsl_r(v162, splat(1u32 as u32), v137));
					v167 = bsl_r(v143, add_r(v138, v165), v138);
					if v144 {
						v169 = add_r(v136, splat(a7 as u32));
						(v135, v136, v137, v138) = (v143, v169, v165, v167);
						continue 'l28;
					} else {
						(v172, v173, v174, v175, v176) = (v3, a6, splat(v20 as u32), splat(0u32 as u32), v167);
						break 'b33;
					}
				} else {
					(v172, v173, v174, v175, v176) = (v3, a6, splat(v20 as u32), splat(0u32 as u32), v138);
					break 'b33;
				}
			} else {
				(v172, v173, v174, v175, v176) = (v3, a6, splat(v20 as u32), splat(0u32 as u32), v138);
				break 'b33;
			}
		}
		'l33: loop {
			'b41: {
				v177 = any(&v172);
				if v177 {
					v189 = clt_r(v173, splat(v121 as u32));
					v190 = and_r(v172, v189);
					v191 = any(&v190);
					if v191 {
						'b50: {
							v195 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v196 = fla((fp as u64).wrapping_add(14336), 4);
							v600 = (fp as u64).wrapping_add(14336);
							v197 = ifc7afa7f931c8f15(cx, fp.wrapping_add(18944), v190, a0, v98, v53, v195, v173, v600);
							v201 = ceq_r(v197, splat((0i64 as i32) as u32));
							v202 = and_r(v190, v201);
							v203 = bic_r(v190, v202);
							v204 = any(&v203);
							if v204 {
								'b54: {
									if v87 {
										v213 = bsl_r(v203, splat(1u32 as u32), v174);
										v217 = v213;
										break 'b54;
									} else {
										v215 = bsl_r(v203, splat(0u32 as u32), v174);
										v217 = v215;
										break 'b54;
									}
								}
								v219 = bsl_r(v203, add_r(v175, v217), v175);
								if v130 {
									v222 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v224 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v225 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
									v226 = i14015bead24b1cec(cx, fp.wrapping_add(18944), v203, a0, v37, v222, v224, v225, splat((0i64 as i32) as u32), 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v133);
									v228 = bsl_r(v203, add_r(v176, v226), v176);
									(v209, v210, v211) = (v217, v219, v228);
									break 'b50;
								} else {
									(v209, v210, v211) = (v217, v219, v176);
									break 'b50;
								}
							} else {
								(v209, v210, v211) = (v174, v175, v176);
								break 'b50;
							}
						}
						if v191 {
							v231 = add_r(v173, splat(a7 as u32));
							(v172, v173, v174, v175, v176) = (v190, v231, v209, v210, v211);
							continue 'l33;
						} else {
							(v179, v180) = (v211, v210);
							break 'b41;
						}
					} else {
						(v179, v180) = (v176, v175);
						break 'b41;
					}
				} else {
					(v179, v180) = (v176, v175);
					break 'b41;
				}
			}
			'b53: {
				v181 = i2c2c1f422cc5b921(cx, fp.wrapping_add(18944), v3, v179, a6, a7, a8);
				v182 = i2c2c1f422cc5b921(cx, fp.wrapping_add(18944), v3, v180, a6, a7, a8);
				v184 = ceq_r(a6, splat(0u32 as u32));
				v185 = and_r(v3, v184);
				v186 = any(&v185);
				if v186 {
					'b57: {
						v234 = a9.wrapping_add(0u64);
						if v74 {
							v246 = i30699617d0fb6e4e(cx, fp.wrapping_add(18944), v185, a3, v181);
							v249 = v246;
							break 'b57;
						} else {
							v249 = 4294967295u32;
							break 'b57;
						}
					}
					'b66: {
						(((v234 as u64)) as *mut u32).write_unaligned(v249);
						v251 = a9.wrapping_add(4u64);
						if v87 {
							v253 = i30699617d0fb6e4e(cx, fp.wrapping_add(18944), v185, a5, v182);
							v256 = v253;
							break 'b66;
						} else {
							v256 = 4294967295u32;
							break 'b66;
						}
					}
					(((v251 as u64)) as *mut u32).write_unaligned(v256);
					break 'b53;
				} else {
					break 'b53;
				}
			}
			'b65: {
				v239 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v240 = fla((fp as u64).wrapping_add(14336), 4);
				v242 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				{ let v = splat(v242 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				if ((0u32 < v108)) {
					(v259, v260, v261, v262, v263, v264, v265, v266, v267) = (0u32, splat(v20 as u32), splat(v32 as u32), splat(v20 as u32), splat(v20 as u32), splat(0u32 as u32), splat64(v33 as u64), splat(0u32 as u32), splat64(v33 as u64));
					'l64: loop {
						'b71: {
							v268 = add_r(splat(v259 as u32), a6);
							v269 = fla((fp as u64).wrapping_add(15872), 4);
							v601 = (fp as u64).wrapping_add(15872);
							{ let v = splat(4294967295u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v272 = clt_r(v268, splat(v108 as u32));
							v273 = and_r(v3, v272);
							v274 = bic_r(v3, v272);
							v275 = any(&v273);
							if v275 {
								v283 = id9ae0fc73a5b7ab4(cx, fp.wrapping_add(18944), v273, a0, v88, v268);
								v284 = bsl_r(v273, v283, v260);
								v287 = v284;
								break 'b71;
							} else {
								v287 = v260;
								break 'b71;
							}
						}
						'b78: {
							v288 = bsl_r(v274, splat(4294967295u32 as u32), v287);
							v290 = cne_r(v288, splat(4294967295u32 as u32));
							v291 = and_r(v3, v290);
							v292 = bic_r(v3, v290);
							v293 = any(&v291);
							if v293 {
								v295 = i0742b4f0c1683374(cx, fp.wrapping_add(18944), v291, a0, a1, a2, v288, v601);
								v296 = bsl_r(v291, v295, v261);
								v299 = v296;
								break 'b78;
							} else {
								v299 = v261;
								break 'b78;
							}
						}
						'b86: {
							v300 = bsl_r(v292, splat((0i64 as i32) as u32), v299);
							v301 = fla((fp as u64).wrapping_add(16640), 8);
							v302 = cne_r(v300, splat((0i64 as i32) as u32));
							v303 = v302;
							v304 = and_r(v3, v303);
							v305 = bic_r(v3, v303);
							v307 = bsl_r(v305, splat(0u32 as u32), bsl_r(v304, splat(1u32 as u32), v262));
							v308 = fla((fp as u64).wrapping_add(16896), 8);
							ia1f2ca2af0b2ba3f(cx, fp.wrapping_add(18944), v3, v307, a6, a7, a8);
							v310 = fla((fp as u64).wrapping_add(22016), 8);
							cpyb((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(16896), &v3, 8);
							v313 = fla((fp as u64).wrapping_add(17152), 8);
							v317 = and_r(v302, ceq_r(v300, splat(v133 as u32)));
							v318 = and_r(v3, v317);
							v319 = bic_r(v3, v317);
							v321 = bsl_r(v319, splat(0u32 as u32), bsl_r(v318, splat(1u32 as u32), v263));
							v322 = fla((fp as u64).wrapping_add(17408), 8);
							ia1f2ca2af0b2ba3f(cx, fp.wrapping_add(18944), v3, v321, a6, a7, a8);
							cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(17408), &v3, 8);
							v328 = and_r(v302, splat(if ((v239 != 4294967295u32)) { u32::MAX } else { 0 }));
							v329 = and_r(v3, v328);
							v330 = any(&v329);
							if v330 {
								'b90: {
									if v330 {
										v366 = a1.wrapping_add(32u64);
										v367 = (((v366 as u64)) as *const u32).read_unaligned();
										if ((0u32 < v367)) {
											(v337, v338) = (0u32, v265);
											'l95: loop {
												v339 = add_r(splat(v239 as u32), v264);
												v340 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
												v341 = add_r(v339, v340);
												v342 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r))));
												v343 = ic6c878647d143c65(cx, fp.wrapping_add(28672), v329, splat64(a0 as u64), v342, v288);
												v344 = fla((fp as u64).wrapping_add(25344), 80);
												i3291427a7694ae4b(cx, fp.wrapping_add(28672), v329, a0, v343);
												v346 = fla((fp as u64).wrapping_add(37376), 80);
												cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(37376), &v329, 80);
												v348 = i151aedc7069fe6e7(cx, fp.wrapping_add(28672), v329, v344, v288, splat(v337 as u32));
												v349 = bsl_w(v329, v348, v338);
												i5226601468a40f67(cx, fp.wrapping_add(18944), v329, a3, v341, splat(v337 as u32), v349);
												if v330 {
													v373 = v337.wrapping_add(1u32);
													if v330 {
														v376 = (((v366 as u64)) as *const u32).read_unaligned();
														if ((v373 < v376)) {
															(v337, v338) = (v373, v349);
															continue 'l95;
														} else {
															v352 = v349;
															break 'b90;
														}
													} else {
														v352 = v349;
														break 'b90;
													}
												} else {
													v352 = v349;
													break 'b90;
												}
											}
										} else {
											v352 = v265;
											break 'b90;
										}
									} else {
										v352 = v265;
										break 'b90;
									}
								}
								v353 = add_r(splat(v239 as u32), v264);
								v354 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v355 = add_r(v353, v354);
								v357 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v358 = mul_r(splat(4u32 as u32), v355);
								{ let i = words1(v358); stj_u32(v329, v300, |j| ((0u64.wrapping_add((v357 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i93d0d760e90a5f7f(cx, fp.wrapping_add(20480), v329, a3, v355, v300);
								v334 = v352;
								break 'b86;
							} else {
								v334 = v265;
								break 'b86;
							}
						}
						'b96: {
							v335 = any(&v318);
							if v335 {
								v382 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
								v383 = add_r(v266, v382);
								v384 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r))));
								v386 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v387 = ic6c878647d143c65(cx, fp.wrapping_add(28672), v318, splat64(a0 as u64), v384, v288);
								v388 = fla((fp as u64).wrapping_add(25344), 80);
								i3291427a7694ae4b(cx, fp.wrapping_add(28672), v318, a0, v387);
								v390 = fla((fp as u64).wrapping_add(37376), 80);
								cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(37376), &v318, 80);
								v392 = i151aedc7069fe6e7(cx, fp.wrapping_add(28672), v318, v388, v288, splat(v386 as u32));
								v393 = bsl_w(v318, v392, v267);
								v395 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v383));
								{ let i = words1(v395); stj_u64(v318, v393, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v401 = v393;
								break 'b96;
							} else {
								v401 = v267;
								break 'b96;
							}
						}
						v402 = fla((fp as u64).wrapping_add(16644), 8);
						v403 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
						v404 = add_r(v264, v403);
						v405 = fla((fp as u64).wrapping_add(17156), 8);
						v406 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
						v407 = add_r(v266, v406);
						v408 = any(&v3);
						if v408 {
							v410 = v259.wrapping_add(a7);
							if v408 {
								if ((v410 < v108)) {
									(v259, v260, v261, v262, v263, v264, v265, v266, v267) = (v410, v288, v300, v307, v321, v404, v334, v407, v401);
									continue 'l64;
								} else {
									(v277, v278) = (v404, v407);
									break 'b65;
								}
							} else {
								(v277, v278) = (v404, v407);
								break 'b65;
							}
						} else {
							(v277, v278) = (v404, v407);
							break 'b65;
						}
					}
				} else {
					(v277, v278) = (splat(0u32 as u32), splat(0u32 as u32));
					break 'b65;
				}
			}
			'b73: {
				if ((0u32 < v121)) {
					(v418, v419, v420, v421, v422, v423, v424, v425, v426) = (0u32, splat(v32 as u32), splat(v20 as u32), splat(v20 as u32), splat(v20 as u32), splat(0u32 as u32), splat64(v36 as u64), v277, v278);
					'l72: loop {
						'b79: {
							v427 = fla((fp as u64).wrapping_add(15616), 4);
							v602 = (fp as u64).wrapping_add(15616);
							{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v3, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v3, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
							v429 = fla((fp as u64).wrapping_add(15872), 4);
							v431 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v433 = ifc7afa7f931c8f15(cx, fp.wrapping_add(18944), v3, a0, v98, v53, v431, add_r(splat(v418 as u32), a6), v602);
							{ let v = v433; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v435 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r))));
							v436 = ceq_r(v435, splat((1i64 as i32) as u32));
							v438 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v439 = (v438 != 0u32);
							v440 = and_r(v436, splat(1));
							v443 = cne_r(v440, splat(((v439 as i32)) as u32));
							v444 = and_r(v3, v443);
							v445 = bic_r(v3, v443);
							v447 = bsl_r(v445, splat((-1i64 as i32) as u32), bsl_r(v444, splat((1i64 as i32) as u32), v419));
							v448 = v447;
							if v130 {
								v457 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r))));
								v458 = cne_r(v457, splat((0i64 as i32) as u32));
								v461 = v458;
								break 'b79;
							} else {
								v461 = splat(if v130 { u32::MAX } else { 0 });
								break 'b79;
							}
						}
						'b87: {
							v462 = v461;
							v463 = and_r(v3, v462);
							v464 = bic_r(v3, v462);
							v465 = any(&v463);
							if v465 {
								v468 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v470 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v471 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
								v473 = i14015bead24b1cec(cx, fp.wrapping_add(18944), v463, a0, v37, v468, v470, v471, v448, 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v133);
								v474 = bsl_r(v463, v473, v420);
								v477 = v474;
								break 'b87;
							} else {
								v477 = v420;
								break 'b87;
							}
						}
						'b97: {
							v478 = bsl_r(v464, splat(0u32 as u32), v477);
							v479 = v478;
							v480 = fla((fp as u64).wrapping_add(16640), 8);
							if v87 {
								v482 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r))));
								v483 = cne_r(v482, splat((0i64 as i32) as u32));
								v486 = v483;
								break 'b97;
							} else {
								v486 = splat(if v87 { u32::MAX } else { 0 });
								break 'b97;
							}
						}
						'b108: {
							v487 = v486;
							v488 = and_r(v3, v487);
							v489 = bic_r(v3, v487);
							v491 = bsl_r(v489, splat(0u32 as u32), bsl_r(v488, splat(1u32 as u32), v421));
							v492 = fla((fp as u64).wrapping_add(16896), 8);
							ia1f2ca2af0b2ba3f(cx, fp.wrapping_add(18944), v3, v491, a6, a7, a8);
							v494 = fla((fp as u64).wrapping_add(22016), 8);
							cpyb((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(16896), &v3, 8);
							v497 = fla((fp as u64).wrapping_add(17152), 8);
							v498 = v479;
							v499 = fla((fp as u64).wrapping_add(17408), 8);
							ia1f2ca2af0b2ba3f(cx, fp.wrapping_add(18944), v3, v498, a6, a7, a8);
							cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(17408), &v3, 8);
							v503 = fla((fp as u64).wrapping_add(17664), 8);
							v504 = v448;
							v507 = ceq_r(v504, splat(v133 as u32));
							v508 = and_r(v3, v507);
							v509 = bic_r(v3, v507);
							v511 = bsl_r(v509, splat(0u32 as u32), bsl_r(v508, v498, v422));
							v512 = fla((fp as u64).wrapping_add(17920), 8);
							ia1f2ca2af0b2ba3f(cx, fp.wrapping_add(18944), v3, v511, a6, a7, a8);
							cpyb((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(17920), &v3, 8);
							if v87 {
								v517 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r))));
								v518 = cne_r(v517, splat((0i64 as i32) as u32));
								v521 = v518;
								break 'b108;
							} else {
								v521 = splat(if v87 { u32::MAX } else { 0 });
								break 'b108;
							}
						}
						'b115: {
							v522 = v521;
							v523 = and_r(v3, v522);
							v524 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r))));
							v527 = and_r(v521, cne_r(v524, splat(4294967295u32 as u32)));
							v528 = and_r(v3, v527);
							v529 = any(&v528);
							if v529 {
								v531 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r))));
								v532 = add_r(v531, v423);
								v533 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v534 = add_r(v532, v533);
								v535 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
								i5226601468a40f67(cx, fp.wrapping_add(18944), v528, a5, v534, splat(0u32 as u32), v535);
								v537 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r))));
								v538 = add_r(v537, v423);
								v539 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v540 = add_r(v538, v539);
								v541 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r))));
								v543 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v544 = mul_r(splat(4u32 as u32), v540);
								{ let i = words1(v544); stj_u32(v528, v541, |j| ((0u64.wrapping_add((v543 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i93d0d760e90a5f7f(cx, fp.wrapping_add(20480), v528, a5, v540, v541);
								break 'b115;
							} else {
								break 'b115;
							}
						}
						'b120: {
							v554 = cne_r(v498, splat(0u32 as u32));
							v555 = and_r(v3, v554);
							v556 = any(&v555);
							if v556 {
								'b121: {
									v559 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v561 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v562 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
									if ((v239 != 4294967295u32)) {
										v578 = bsl_w(v555, splat64(a3 as u64), v424);
										v582 = v578;
										break 'b121;
									} else {
										v580 = bsl_w(v555, splat64(0u64 as u64), v424);
										v582 = v580;
										break 'b121;
									}
								}
								v583 = add_r(splat(v239 as u32), v425);
								v584 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
								v585 = add_r(v583, v584);
								v586 = ld_u32(((fp as u64).wrapping_add(17664)) as *const u8, iota(0), 8);
								v587 = add_r(v426, v586);
								v588 = (l64(v582)[first(&v555) & 7] as u64);
								v589 = i14015bead24b1cec(cx, fp.wrapping_add(18944), v555, a0, v37, v559, v561, v562, v504, v588, v585, a4, v587, v133);
								v566 = v582;
								break 'b120;
							} else {
								v566 = v424;
								break 'b120;
							}
						}
						v567 = fla((fp as u64).wrapping_add(16644), 8);
						v568 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
						v569 = add_r(v423, v568);
						v570 = fla((fp as u64).wrapping_add(17156), 8);
						v571 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
						v572 = add_r(v425, v571);
						v573 = fla((fp as u64).wrapping_add(17668), 8);
						v574 = ld_u32(((fp as u64).wrapping_add(17668)) as *const u8, iota(0), 8);
						v575 = add_r(v426, v574);
						v576 = any(&v3);
						if v576 {
							v591 = v418.wrapping_add(a7);
							if v576 {
								if ((v591 < v121)) {
									(v418, v419, v420, v421, v422, v423, v424, v425, v426) = (v591, v447, v478, v491, v511, v569, v566, v572, v575);
									continue 'l72;
								} else {
									v450 = v575;
									break 'b73;
								}
							} else {
								v450 = v575;
								break 'b73;
							}
						} else {
							v450 = v575;
							break 'b73;
						}
					}
				} else {
					v450 = v278;
					break 'b73;
				}
			}
			v452 = (words1(v450)[first(&v3) & 7] as u32);
			v453 = i53c152342c30994b(cx, fp.wrapping_add(18944), v3, a4, v452, a6, a7, a8);
			return ;
		}
	}
}

/// `state_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82cf10e646b1d7a9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: bool;
	let mut v8: u64;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v15: R<1>;
	'b3: {
		v0 = k;
		v5 = i83f5696f5512985e(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = (v5 != 4294967295u32);
		if v6 {
			v8 = (fp as u64).wrapping_add(6400);
			i54b53900a77b4d42(cx, fp.wrapping_add(9728), v0, a0, v5);
			v10 = (fp as u64).wrapping_add(18432);
			core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 80);
			v12 = ib11fcd6875953670(cx, fp.wrapping_add(9728), v0, a0, a1, v5, v8, a2);
			v15 = v12;
			break 'b3;
		} else {
			v15 = splat(if v6 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v15;
}

/// `merge_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83009dfd6f01eda6(cx: Cx) {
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
	idcf878199d78337e(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_refer`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83043dc7b5b1af72(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v30: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v41: u32;
	let mut v44: u64;
	let mut v45: u32;
	let mut v49: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	'b4: {
		v4 = k;
		(((a0.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(809911634u32);
		if ((0u32 < a2)) {
			(v20, v21) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v22 = 2u32.wrapping_mul(v20);
					v25 = a1.wrapping_add((((v22 as u64)).wrapping_mul(4u64)));
					v26 = (((v25 as u64)) as *const u32).read_unaligned();
					if ((v26 == 4294967295u32)) {
						v34 = v21;
						break 'b9;
					} else {
						if ((v21 >= 30u32)) {
							v34 = v21;
							break 'b9;
						} else {
							v41 = 8u32.wrapping_mul(v21);
							v44 = a0.wrapping_add(((72u32.wrapping_add(v41) as u64)));
							v45 = (((v25 as u64)) as *const u32).read_unaligned();
							(((v44 as u64)) as *mut u32).write_unaligned(v45);
							v49 = a0.wrapping_add(((76u32.wrapping_add(v41) as u64)));
							v54 = (((a1.wrapping_add((((v22.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							(((v49 as u64)) as *mut u32).write_unaligned(v54);
							v56 = v21.wrapping_add(1u32);
							v34 = v56;
							break 'b9;
						}
					}
				}
				v35 = any(&v4);
				if v35 {
					v58 = v20.wrapping_add(1u32);
					if v35 {
						if ((v58 < a2)) {
							(v20, v21) = (v58, v34);
							continue 'l3;
						} else {
							v29 = v34;
							break 'b4;
						}
					} else {
						v29 = v34;
						break 'b4;
					}
				} else {
					v29 = v34;
					break 'b4;
				}
			}
		} else {
			v29 = 0u32;
			break 'b4;
		}
	}
	v30 = any(&v4);
	if v30 {
		(((a0.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v29);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i830b5e56a8b373bd(cx: Cx) {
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
	i0c6b152d459d9497(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83684cea681b04b9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v5: R<1>;
	let mut v23: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v66: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v79: u32;
	let mut v74: u64;
	let mut v75: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u32;
	let mut v86: u64;
	let mut v89: u32;
	let mut v90: u32;
	let mut v94: u32;
	let mut v91: u32;
	let mut v99: u32;
	let mut v103: u32;
	let mut v106: u32;
	let mut v113: u32;
	let mut v155: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v160: u32;
	let mut v137: u64;
	let mut v135: u64;
	let mut v165: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: bool;
	let mut v166: u64;
	let mut v145: u32;
	let mut v169: u64;
	let mut v176: u64;
	let mut v174: u64;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = (((a1.wrapping_add((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = a4.wrapping_shr(10u32 as u32).wrapping_mul(4u32);
		v38 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(9216), v5, a0, v35, v37, 4u32);
		v39 = (v38 as u32);
		v41 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(9216), v5, a0, v35, v37.wrapping_add(4u32), 4u32);
		v42 = (v41 as u32);
		v47 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v50 = v47.wrapping_add(255u32).wrapping_shr(8u32 as u32).wrapping_sub(v37);
		if ((4u32 < v50)) {
			v55 = 4u32;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		v57 = (a4.wrapping_shr(8u32 as u32) & 3u32);
		if ((v57 == 0u32)) {
			v66 = 0u32;
			break 'b6;
		} else {
			'b11: {
				v63 = v39.wrapping_add(2u32.wrapping_mul(v57.wrapping_sub(1u32)));
				if ((v63 < v42)) {
					v73 = v63;
					break 'b11;
				} else {
					v73 = v42;
					break 'b11;
				}
			}
			v74 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(9216), v5, a0, v29, v73, 2u32);
			v75 = (v74 as u32);
			v66 = v75;
			break 'b6;
		}
	}
	'b12: {
		v68 = v39.wrapping_add(2u32.wrapping_mul(v57));
		if ((v68 < v42)) {
			v79 = v68;
			break 'b12;
		} else {
			v79 = v42;
			break 'b12;
		}
	}
	'b16: {
		v80 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(9216), v5, a0, v29, v79, 2u32);
		v81 = (v80 as u32);
		v83 = v39.wrapping_add(2u32.wrapping_mul(v55));
		v86 = ((((a4 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
		if ((v66 < v81)) {
			(v89, v90) = (v66, v66);
			'l15: loop {
				'b21: {
					v91 = v83.wrapping_add(v89);
					if ((v91 < v42)) {
						v113 = v91;
						break 'b21;
					} else {
						v113 = v42;
						break 'b21;
					}
				}
				'b27: {
					v114 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(9216), v5, a0, v29, v113, 8u32);
					v115 = (v114 | 9259542123273814144u64);
					v118 = v115.wrapping_sub(((v86 & ((!9259542123273814144u64)))));
					v120 = (((!v114)) & v86);
					v122 = (!((v114 ^ v86)));
					v126 = (9259542123273814144u64 & ((v120 | ((v122 & ((!v118)))))));
					v127 = v81.wrapping_sub(v89);
					if ((v127 >= 8u32)) {
						v137 = v126;
						break 'b27;
					} else {
						v135 = (v126 & 1u64.wrapping_shl(((8u32.wrapping_mul(v127) as u64)) as u32).wrapping_sub(1u64));
						v137 = v135;
						break 'b27;
					}
				}
				v140 = (((((v137 as u64)) as u64)).count_ones() as u64);
				v142 = v90.wrapping_add(((v140 as u32)));
				v143 = any(&v5);
				if v143 {
					v145 = v89.wrapping_add(8u32);
					if v143 {
						if ((v145 < v81)) {
							(v89, v90) = (v145, v142);
							continue 'l15;
						} else {
							v94 = v142;
							break 'b16;
						}
					} else {
						v94 = v142;
						break 'b16;
					}
				} else {
					v94 = v142;
					break 'b16;
				}
			}
		} else {
			v94 = v66;
			break 'b16;
		}
	}
	'b22: {
		v99 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v103 = (v99.wrapping_shr(((v23.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
		v106 = v39.wrapping_add(2u32.wrapping_mul(v55.wrapping_sub(1u32)));
		if ((v106 < v42)) {
			v155 = v106;
			break 'b22;
		} else {
			v155 = v42;
			break 'b22;
		}
	}
	'b28: {
		v156 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(9216), v5, a0, v29, v155, 2u32);
		v158 = v83.wrapping_add(((v156 as u32)));
		v160 = v158.wrapping_add(v94.wrapping_mul(v103));
		if ((v160 < v42)) {
			v165 = v160;
			break 'b28;
		} else {
			v165 = v42;
			break 'b28;
		}
	}
	'b35: {
		v166 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(9216), v5, a0, v29, v165, 8u32);
		if ((v103 >= 8u32)) {
			v169 = (!0u64);
			v176 = v169;
			break 'b35;
		} else {
			v174 = 1u64.wrapping_shl(((v103.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v176 = v174;
			break 'b35;
		}
	}
	return ((v166 & v176));
}

/// `rel_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83ba54c10a8bcece(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: bool) -> R<1> {
	let mut v4: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v48: R<1>;
	let mut v52: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: u32;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: u32;
	let mut v78: u32;
	let mut v79: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v94: u32;
	let mut v117: R<1>;
	let mut v118: u32;
	let mut v113: R<1>;
	let mut v119: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v121: R<1>;
	let mut v140: u32;
	'b3: {
		v4 = k;
		v21 = add_r(a3, splat(0u32 as u32));
		v24 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v21), 1);
		v26 = cgt_r(v24, splat(1u32 as u32));
		v27 = bic_r(v4, v26);
		v28 = bsl_r(v27, splat(1u32 as u32), v24);
		if ((a4 > 16u32)) {
			v33 = a4;
			break 'b3;
		} else {
			v33 = 16u32;
			break 'b3;
		}
	}
	'b7: {
		v35 = iedbbbcdae5914a9b(cx, fp.wrapping_add(4096), v4, a1, a2, mul_r(splat(16u32 as u32), v28), 8u32);
		v36 = 120u32.wrapping_mul(v33);
		v37 = idf37df7d85134a29(cx, fp.wrapping_add(4096), v4, a1, a2, v36, 8u32);
		v38 = ceq_r(v35, splat(4294967295u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(4294967295u32 as u32)));
		v42 = and_r(v4, v41);
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			(v50, v51) = (v43, 0u32);
			'l6: loop {
				'b12: {
					v52 = any(&v50);
					if v52 {
						v56 = clt_r(splat(v51 as u32), v24);
						v57 = and_r(v50, v56);
						v58 = any(&v57);
						if v58 {
							v61 = 16u32.wrapping_mul(v51);
							v62 = add_r(v35, splat(v61 as u32));
							{ let i = words1(v62); stj_u64(v57, splat64((9223372036854775807i64 as i64) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v66 = add_r(v62, splat(8u32 as u32));
							v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v66); stj_u64(v57, splat64(((-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64))) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v71 = bic_r(v57, v42);
							v72 = any(&v71);
							if v72 {
								v75 = v51.wrapping_add(1u32);
								(v50, v51) = (v71, v75);
								continue 'l6;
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
				'b19: {
					if v44 {
						if ((0u32 < v36)) {
							v78 = 0u32;
							'l20: loop {
								v79 = add_r(v37, splat(v78 as u32));
								{ let i = words1(v79); stj_u64(v43, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v44 {
									v94 = v78.wrapping_add(8u32);
									if v44 {
										if ((v94 < v36)) {
											v78 = v94;
											continue 'l20;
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
					} else {
						break 'b19;
					}
				}
				'b27: {
					i587c1a634d454864(cx, fp.wrapping_add(4096), v43, a0, add_r(a3, splat(120u32 as u32)), v35, v24, 8u32);
					i09e7c3aaf348ac70(cx, fp.wrapping_add(4096), v43, a0, add_r(a3, splat(112u32 as u32)), v37, v33, 8u32);
					if a5 {
						v103 = iedbbbcdae5914a9b(cx, fp.wrapping_add(4096), v43, a1, a2, mul_r(splat(8u32 as u32), v28), 8u32);
						v105 = ceq_r(v103, splat(4294967295u32 as u32));
						v106 = and_r(v43, v105);
						v107 = orr_r(v42, v106);
						v108 = bic_r(v43, v107);
						v109 = any(&v108);
						if v109 {
							(v117, v118) = (v108, 0u32);
							'l30: loop {
								'b37: {
									v119 = any(&v117);
									if v119 {
										v126 = clt_r(splat(v118 as u32), v28);
										v127 = and_r(v117, v126);
										v128 = any(&v127);
										if v128 {
											v131 = 8u32.wrapping_mul(v118);
											v132 = add_r(v103, splat(v131 as u32));
											{ let i = words1(v132); stj_u64(v127, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v136 = bic_r(v127, v107);
											v137 = any(&v136);
											if v137 {
												v140 = v118.wrapping_add(1u32);
												(v117, v118) = (v136, v140);
												continue 'l30;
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
								v121 = add_r(a3, splat(216u32 as u32));
								i587c1a634d454864(cx, fp.wrapping_add(4096), v108, a0, v121, v103, mul_r(splat(8u32 as u32), v24), 1u32);
								v112 = v108;
								break 'b27;
							}
						} else {
							v112 = v108;
							break 'b27;
						}
					} else {
						v112 = v43;
						break 'b27;
					}
				}
				v113 = bsl_r(v112, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v48 = v113;
				break 'b7;
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v48;
}

/// `drop_parts_drop`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83df3d729f04154f(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i0fcff88ebbe3b303(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wave_head_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83ed2f99d5832f03(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	i8cd92ce5bd49c52a(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = id8df326d953993b2(cx, fp.wrapping_add(27136), v61, v67);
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
								v143 = i17d005ed582a5ad9(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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
						i6434407df4d9895d(cx, fp.wrapping_add(20480), v61, v86, a3, v149);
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
		ie48661a1f485612c(cx, fp.wrapping_add(20480), v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `state_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83f5696f5512985e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: R<1>;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v29: R<1>;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v39: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v40: R<1>;
	'b4: {
		v0 = k;
		v4 = 0u32;
		v5 = R([vdupq_n_u32(0); 1]);
		if ((a1 != 4294967295u32)) {
			(v12, v13, v14) = (a1, v4, v5);
			'l3: loop {
				'b9: {
					v15 = (fp as u64).wrapping_add(8960);
					i54b53900a77b4d42(cx, fp.wrapping_add(12288), v0, a0, v12);
					v17 = (fp as u64).wrapping_add(20992);
					core::ptr::copy((v17 as u64) as *const u8, (v15 as u64) as *mut u8, 80);
					v20 = (((v15.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v22 = (((v15.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v24 = (((v15.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					if ((a2 >= v20)) {
						'b10: {
							if ((a2 < v22)) {
								v39 = v12;
								break 'b10;
							} else {
								v39 = 4294967295u32;
								break 'b10;
							}
						}
						v40 = orr_r(v14, v0);
						(v42, v43, v44) = (v40, v12, v39);
						break 'b9;
					} else {
						(v42, v43, v44) = (v14, v24, v13);
						break 'b9;
					}
				}
				v45 = bic_r(v0, v42);
				v46 = any(&v45);
				if v46 {
					if ((v43 != 4294967295u32)) {
						(v12, v13, v14) = (v43, v44, v42);
						continue 'l3;
					} else {
						(v27, v28) = (v42, v44);
						break 'b4;
					}
				} else {
					(v27, v28) = (v42, v44);
					break 'b4;
				}
			}
		} else {
			(v27, v28) = (v5, v4);
			break 'b4;
		}
	}
	v29 = bic_r(v0, v27);
	return (if any(&v29) { 4294967295u32 } else { v28 });
}

/// `k0_pass_stmts_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8432b54f4f163b69(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	i8cd92ce5bd49c52a(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = id8df326d953993b2(cx, fp.wrapping_add(27136), v61, v67);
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
								v143 = iac2ba766dc253ca7(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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
						i6434407df4d9895d(cx, fp.wrapping_add(20480), v61, v86, a3, v149);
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
		ie48661a1f485612c(cx, fp.wrapping_add(20480), v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_retract_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8464be97c21a25c5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v40: u32;
	let mut v42: R<1>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v100: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v105: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v136: u32;
	let mut v141: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v153: u32;
	let mut v147: bool;
	let mut v149: R<1>;
	let mut v159: u32;
	let mut v161: u32;
	let mut v230: R<1>;
	let mut v231: u32;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v234: bool;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v164: u32;
	let mut v165: R<1>;
	let mut v248: R<1>;
	let mut v350: u64;
	let mut v351: u64;
	let mut v166: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v178: u32;
	let mut v179: bool;
	let mut v242: R<1>;
	let mut v243: u32;
	let mut v244: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v245: u32;
	let mut v282: u32;
	let mut v283: u64;
	let mut v284: u32;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<2>;
	let mut v197: u32;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v296: bool;
	let mut v203: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v298: R<1>;
	let mut v299: u32;
	let mut v300: R<1>;
	let mut v301: R<2>;
	let mut v342: u32;
	let mut v205: R<1>;
	let mut v209: R<1>;
	let mut v207: R<1>;
	let mut v270: u32;
	let mut v302: u32;
	let mut v220: u32;
	let mut v310: R<1>;
	let mut v311: R<2>;
	let mut v316: bool;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v331: R<2>;
	let mut v334: u32;
	v10 = k;
	v40 = 0u32;
	v42 = R([vdupq_n_u32(0); 1]);
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (fp as u64).wrapping_add(7936);
	v66 = (fp as u64).wrapping_add(13568);
	i8cd92ce5bd49c52a(cx, fp.wrapping_add(23552), v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (fp as u64).wrapping_add(40448);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = i9fe067fbecc18c0b(cx, fp.wrapping_add(23552), v10, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v75 = i3e2f36f8174a147d(cx, fp.wrapping_add(23552), v10, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v92 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v93 = (v92 != 0u32);
			if v93 {
				v100 = v93;
				break 'b5;
			} else {
				v97 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v98 = (v97 != 0u32);
				v100 = v98;
				break 'b5;
			}
		}
		if v100 {
			return ;
		} else {
			v105 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v110 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v112 = cge_r(v105, splat(v110 as u32));
			v113 = and_r(v10, v112);
			v114 = bic_r(v10, v113);
			v115 = any(&v114);
			if v115 {
				v118 = cne_r(v105, splat(0u32 as u32));
				v119 = and_r(v114, v118);
				v120 = orr_r(v113, v119);
				v121 = bic_r(v114, v120);
				v122 = any(&v121);
				if v122 {
					'b16: {
						v126 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v127 = i66e97e4abdc83e73(cx, fp.wrapping_add(23552), v121, v65, v126);
						v129 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v130 = i66e97e4abdc83e73(cx, fp.wrapping_add(23552), v121, v65, v129);
						v132 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v134 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v136 = (((v130.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						if ((v134 == 4u32)) {
							'b17: {
								v141 = (((v130.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v141 == 0u32)) {
									break 'b17;
								} else {
									v153 = (((v130.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
									if ((v153 != 0u32)) {
										break 'b17;
									} else {
										if v122 {
											v159 = (((v130.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
											v161 = (((v130.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
											if v122 {
												if ((0u32 < v136)) {
													(v164, v165) = (0u32, splat(v40 as u32));
													'l36: loop {
														'b66: {
															'b47: {
																v166 = 8u32.wrapping_mul(v164);
																v171 = v130.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_add(5u32))) as u64)));
																v172 = (((v171 as u64)) as *const u32).read_unaligned();
																v178 = (((v130.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v179 = (v178 != 0u32);
																if ((v159 == 1u32)) {
																	if ((v172 == 1u32)) {
																		v197 = (((v130.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v197 == v161)) {
																			'b72: {
																				if v179 {
																					v205 = bsl_r(v121, splat(2u32 as u32), v165);
																					v209 = v205;
																					break 'b72;
																				} else {
																					v207 = bsl_r(v121, splat(5u32 as u32), v165);
																					v209 = v207;
																					break 'b72;
																				}
																			}
																			(((v171 as u64)) as *mut u32).write_unaligned((words1(v209)[last(&v121)] as u32));
																			v203 = v209;
																			break 'b66;
																		} else {
																			break 'b47;
																		}
																	} else {
																		break 'b47;
																	}
																} else {
																	break 'b47;
																}
															}
															if ((v159 == 2u32)) {
																if ((v172 == 3u32)) {
																	if v179 {
																		(((v171 as u64)) as *mut u32).write_unaligned(6u32);
																		v203 = v165;
																		break 'b66;
																	} else {
																		v203 = v165;
																		break 'b66;
																	}
																} else {
																	v203 = v165;
																	break 'b66;
																}
															} else {
																v203 = v165;
																break 'b66;
															}
														}
														if v122 {
															v220 = v164.wrapping_add(1u32);
															if v122 {
																if ((v220 < v136)) {
																	(v164, v165) = (v220, v203);
																	continue 'l36;
																} else {
																	(v145, v146) = (v121, v120);
																	break 'b16;
																}
															} else {
																(v145, v146) = (v121, v120);
																break 'b16;
															}
														} else {
															(v145, v146) = (v121, v120);
															break 'b16;
														}
													}
												} else {
													(v145, v146) = (v121, v120);
													break 'b16;
												}
											} else {
												(v145, v146) = (v121, v120);
												break 'b16;
											}
										} else {
											(v145, v146) = (v121, v120);
											break 'b16;
										}
									}
								}
							}
							v149 = orr_r(v120, v121);
							(v145, v146) = (v42, v149);
							break 'b16;
						} else {
							(v145, v146) = (v121, v120);
							break 'b16;
						}
					}
					v147 = any(&v145);
					if v147 {
						'b29: {
							if v147 {
								(v230, v231, v232, v233) = (v145, 0u32, splat(v40 as u32), splat64(0u64 as u64));
								'l28: loop {
									'b39: {
										v234 = any(&v230);
										if v234 {
											if ((0u32 < v136)) {
												(v242, v243, v244) = (v230, 0u32, splat(0u32 as u32));
												'l42: loop {
													'b57: {
														v245 = ib5ae992ea7457ecb(cx, fp.wrapping_add(23552), v242, v127, v130, v243, v132, v134);
														if ((v245 == v231)) {
															v263 = bsl_r(v242, add_r(v244, splat(1u32 as u32)), v244);
															v266 = v263;
															break 'b57;
														} else {
															v266 = v244;
															break 'b57;
														}
													}
													v267 = bic_r(v242, v146);
													v268 = any(&v267);
													if v268 {
														v270 = v243.wrapping_add(1u32);
														if v268 {
															if ((v270 < v136)) {
																(v242, v243, v244) = (v267, v270, v266);
																continue 'l42;
															} else {
																v248 = v266;
																break 'b39;
															}
														} else {
															v248 = v266;
															break 'b39;
														}
													} else {
														v248 = v266;
														break 'b39;
													}
												}
											} else {
												v248 = splat(0u32 as u32);
												break 'b39;
											}
										} else {
											v248 = splat(0u32 as u32);
											break 'b39;
										}
									}
									'b52: {
										v249 = bic_r(v230, v146);
										v251 = ceq_r(v248, splat(0u32 as u32));
										v252 = and_r(v249, v251);
										v253 = bic_r(v249, v252);
										v254 = bic_r(v253, v146);
										v255 = any(&v254);
										if v255 {
											v282 = (((v79.wrapping_add((((2u32.wrapping_add(v231) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v283 = i66e97e4abdc83e73(cx, fp.wrapping_add(23552), v254, v65, v282);
											v284 = (words1(v248)[first(&v254) & 7] as u32);
											v285 = i1b37e416bbdf1a08(cx, fp.wrapping_add(23552), v254, v283, v284);
											v287 = ceq_r(v285, splat(4294967295u32 as u32));
											v288 = and_r(v254, v287);
											v289 = bic_r(v254, v287);
											v291 = bsl_r(v289, v285, bsl_r(v288, splat(268435455u32 as u32), v232));
											if v255 {
												if ((0u32 < v136)) {
													(v298, v299, v300, v301) = (v254, 0u32, v291, v233);
													'l69: loop {
														'b87: {
															v302 = ib5ae992ea7457ecb(cx, fp.wrapping_add(23552), v298, v127, v130, v299, v132, v134);
															if ((v302 != v231)) {
																(v310, v311) = (v300, v301);
																break 'b87;
															} else {
																v316 = any(&v298);
																if v316 {
																	(((v130.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v299).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v300)[last(&v298)] as u32));
																	v326 = cne_r(v300, splat(268435455u32 as u32));
																	v327 = and_r(v298, v326);
																	v329 = bsl_r(v327, add_r(v300, splat(1u32 as u32)), v300);
																	v331 = bsl_w(v327, add64(v301, splat64(1u64 as u64)), v301);
																	(v310, v311) = (v329, v331);
																	break 'b87;
																} else {
																	(v310, v311) = (v300, v301);
																	break 'b87;
																}
															}
														}
														v312 = bic_r(v298, v146);
														v313 = any(&v312);
														if v313 {
															v334 = v299.wrapping_add(1u32);
															if v313 {
																if ((v334 < v136)) {
																	(v298, v299, v300, v301) = (v312, v334, v310, v311);
																	continue 'l69;
																} else {
																	(v294, v295) = (v291, v311);
																	break 'b52;
																}
															} else {
																(v294, v295) = (v291, v311);
																break 'b52;
															}
														} else {
															(v294, v295) = (v291, v311);
															break 'b52;
														}
													}
												} else {
													(v294, v295) = (v291, v233);
													break 'b52;
												}
											} else {
												(v294, v295) = (v291, v233);
												break 'b52;
											}
										} else {
											(v294, v295) = (v232, v233);
											break 'b52;
										}
									}
									v296 = any(&v249);
									if v296 {
										v342 = v231.wrapping_add(1u32);
										if v296 {
											if ((v342 < 8u32)) {
												(v230, v231, v232, v233) = (v249, v342, v294, v295);
												continue 'l28;
											} else {
												v236 = v295;
												break 'b29;
											}
										} else {
											v236 = v295;
											break 'b29;
										}
									} else {
										v236 = v295;
										break 'b29;
									}
								}
							} else {
								v236 = splat64(0u64 as u64);
								break 'b29;
							}
						}
						v237 = bic_r(v145, v146);
						v238 = any(&v237);
						if v238 {
							v350 = v130.wrapping_add(344u64);
							v351 = (((v350 as u64)) as *const u64).read_unaligned();
							(((v350 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v351 as u64), v236))[last(&v237)] as u64));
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
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i849fc0b9a780043d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20, v21) = (v1, splat(v15 as u32), splat(v7 as u32), v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v23 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v26 = and_r(v23, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v27 = cat_w(v26, R([vdupq_n_u32(0); 1]));
			v30 = i5a1bc18d2fd91260(cx, fp.wrapping_add(2560), v17, a0, a1, add64(v27, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
			v33 = and_r(v17, v32);
			v34 = bsl_r(v33, splat(4294967295u32 as u32), v19);
			v35 = orr_r(v20, v33);
			v36 = bic_r(v17, v35);
			v37 = any(&v36);
			if v37 {
				v40 = { let a = [(v14 as u64); 8]; let xs = words1(v18); let ys = words1(add_r(v26, a2)); let b = bits(&v36); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = bsl_r(v36, v40, v21);
				v43 = ceq_r(v41, v18);
				v44 = and_r(v36, v43);
				v45 = bsl_r(v44, v26, v34);
				v46 = orr_r(v35, v44);
				v47 = bic_r(v36, v46);
				v48 = bsl_r(v47, v41, v18);
				(v51, v52, v53, v54) = (v46, v48, v45, v41);
				break 'b4;
			} else {
				(v51, v52, v53, v54) = (v35, v18, v34, v21);
				break 'b4;
			}
		}
		v55 = bic_r(v17, v51);
		v56 = any(&v55);
		if v56 {
			(v17, v18, v19, v20, v21) = (v55, v52, v53, v51, v54);
			continue 'l1;
		} else {
			return v53;
		}
	}
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84ce45d27ce7b44d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i6e51a95fd1617f9d(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i8aa80a518e8acdac(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `wv_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84e1110b10d9b9a3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	v0 = k;
	v6 = add64(a0, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = add64(a0, splat64(32u64 as u64));
	v9 = lda_u64(v6, v0);
	v10 = i622dcd5b1d1941e8(cx, fp.wrapping_add(1536), v0, v7, v8, v9, splat(a1 as u32));
	v12 = ceq_r(v10, splat(4294967295u32 as u32));
	v13 = bic_r(v0, v12);
	return bsl_r(v13, v10, splat(4294967295u32 as u32));
}

/// `wave_source_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8534edbbb304d39b(cx: Cx) {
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
	i599f5f5c5be63aa9(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `desc_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i853cc9dac833ccab(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v25: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = lda_u32_o(a0, v2);
			v16 = add64(a0, splat64(8u64 as u64));
			(v22, v23, v24) = (v2, splat(0u32 as u32), v15);
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v41 = clt_r(v23, v24);
						v42 = and_r(v22, v41);
						v43 = any(&v42);
						if v43 {
							v47 = R(core::array::from_fn(|r| vshlq_u32(add_r(v23, v24).0[r], vdupq_n_s32(-1))));
							v51 = lda_u32(add64(v16, mul64(cat_w(v47, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))), v42);
							v53 = clt_r(v51, a1);
							v54 = and_r(v42, v53);
							v55 = bic_r(v42, v53);
							v57 = bsl_r(v54, add_r(v47, splat(1u32 as u32)), v23);
							v58 = bsl_r(v55, v47, v24);
							(v22, v23, v24) = (v42, v57, v58);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v27 = clt_r(v23, v15);
				v28 = v27;
				v29 = and_r(v2, v28);
				v32 = add64(v16, mul64(cat_w(v23, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
				v33 = lda_u32_o(v32, v29);
				v36 = and_r(v27, ceq_r(v33, a1));
				v37 = bic_r(v2, v36);
				v38 = bsl_w(v37, splat64(0u64 as u64), v32);
				v20 = v38;
				break 'b4;
			}
		} else {
			v18 = i3945b0ccaee5352a(cx, fp.wrapping_add(0), v2, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `merge_ranges_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i854eb2ac89cda11b(cx: Cx) {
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
	id565cd17a3bdbadb(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `cache_commit_commit_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8551072f22595779(cx: Cx) {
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
	ib3b18d43c832f0b8(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85863e8d580394d4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v20: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v42: bool;
	let mut v48: R<2>;
	v0 = k;
	v10 = (l64(a0)[first(&v0) & 7] as u64);
	v12 = eq64(a0, splat64(v10 as u64));
	v13 = bic_r(v0, v12);
	v14 = any(&v13);
	if v14 {
		'b5: {
			v20 = lda_u64_o(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v0);
			v24 = lda_u8_o(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 1]))), v0);
			v27 = cne_r(v24, splat(0u32 as u32));
			v28 = and_r(v0, v27);
			v29 = bic_r(v0, v27);
			v30 = any(&v28);
			if v30 {
				sta_u64_o(add64(a0, add64(v20, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v28, a3);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v42 = any(&v29);
		if v42 {
			v48 = add64(a0, add64(v20, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]))));
			sta_u32_o(v48, v29, (lo::<1, 2>(a3)));
			return ;
		} else {
			return ;
		}
	} else {
		i5226601468a40f67(cx, fp.wrapping_add(0), v0, v10, a1, a2, a3);
		return ;
	}
}

/// `ukl_tg_min`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8589ffc52dec2cf8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: R<1>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v24: u32;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v40: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v41: u32;
	let mut v64: R<1>;
	'b3: {
		v0 = k;
		v6 = 0u32;
		v11 = and_r(a1, splat(7));
		v12 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
		v13 = a2.checked_div(8u32).unwrap_or(0);
		if ((v13 <= 1u32)) {
			v16 = { let v = words1(splat(a0 as u32)); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
			v24 = v16;
			break 'b3;
		} else {
			'b6: {
				v18 = { let v = words1(splat(a0 as u32)); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v20 = ceq_r(v11, splat(0u32 as u32));
				v21 = and_r(v0, v20);
				v22 = any(&v21);
				if v22 {
					stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v12, 4, v21, splat(v18 as u32));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v34, v35, v36, v37) = (v0, v11, splat(4294967295u32 as u32), splat(v6 as u32));
			'l7: loop {
				'b12: {
					v38 = any(&v34);
					if v38 {
						v45 = clt_r(v35, splat(v13 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							v52 = add64(splat64(a3 as u64), mul64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v53 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v46, v35), 4);
							v55 = clt_r(v53, v36);
							v56 = and_r(v46, v55);
							v57 = bic_r(v46, v55);
							v58 = ld_u32(base_on(&v56, 0u64.wrapping_add((a3 as u64))), ix_on(v56, v35), 4);
							v60 = bsl_r(v57, v36, bsl_r(v56, v58, v37));
							v61 = bsl_r(v46, v60, v36);
							if v47 {
								v64 = add_r(v35, splat(8u32 as u32));
								(v34, v35, v36, v37) = (v46, v64, v61, v60);
								continue 'l7;
							} else {
								v40 = v61;
								break 'b12;
							}
						} else {
							v40 = v36;
							break 'b12;
						}
					} else {
						v40 = v36;
						break 'b12;
					}
				}
				v41 = { let v = words1(v40); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v24 = v41;
				break 'b3;
			}
		}
	}
	return v24;
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8590d13da85af205(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32, a4: i32) -> u32 {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v22: u32;
	let mut v30: u32;
	let mut v39: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v46: bool;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: bool;
	let mut v54: u32;
	let mut v56: u32;
	'b3: {
		v0 = k;
		v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v16 = 8u32.wrapping_mul(a2);
		v22 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v22 != 4294967295u32)) {
			v30 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v30;
			break 'b3;
		} else {
			'b6: {
				v32 = a0.wrapping_add(200u64);
				v33 = (fp as u64).wrapping_add(9728);
				core::ptr::copy((v32 as u64) as *const u8, (v33 as u64) as *mut u8, 48);
				v35 = (fp as u64).wrapping_add(9760);
				v36 = (((v35 as u64)) as *const u32).read_unaligned();
				v37 = (v36 <= 1u32);
				if v37 {
					v46 = v37;
					break 'b6;
				} else {
					v42 = (fp as u64).wrapping_add(9764);
					v43 = (((v42 as u64)) as *const u32).read_unaligned();
					v44 = (v43 == 2u32);
					v46 = v44;
					break 'b6;
				}
			}
			if ((!v46)) {
				v54 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v39 = v54;
				break 'b3;
			} else {
				v56 = ia8df127440206fec(cx, fp.wrapping_add(9728), v0, v15, a2, a3, a4);
				v39 = v56;
				break 'b3;
			}
		}
	}
	return v39;
}

/// `clif_f16_column`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85e82117db43ae79(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v38: R<1>;
	let mut v27: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v36: R<1>;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = mul_r(a4, splat(v16 as u32));
		v18 = i9414fed5bfea8d98(cx, fp.wrapping_add(2560), v1, a0, a1, a2, 0u32);
		v19 = add_r(v17, splat(v18 as u32));
		if ((a3 == 0u32)) {
			v38 = v19;
			break 'b3;
		} else {
			v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v29 = sub_r(splat(v27 as u32), R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
			v31 = clt_r(v29, splat(1024u32 as u32));
			v32 = bic_r(v1, v31);
			v33 = bsl_r(v32, splat(1024u32 as u32), v29);
			v34 = i9414fed5bfea8d98(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3);
			v36 = add_r(v19, mul_r(v33, splat(v34 as u32)));
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85e978ab46096aa9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v30: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0) & 7] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = (l64(a2)[first(&v0) & 7] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = ic7d235b25af17138(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v25 = cgt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v0, v25);
			v28 = bsl_r(v26, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
			v32 = v28;
			break 'b3;
		} else {
			v30 = i9ce7e7bec1960934(cx, fp.wrapping_add(0), v0, v7, v11, v16, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `phase_ixoffs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86065b4b1b073c30(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) {
	let mut v2: R<1>;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v46: R<1>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	v2 = k;
	v18 = (((a2.wrapping_add(228u64) as u64)) as *const u32).read_unaligned();
	v20 = (((a2.wrapping_add(220u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a1 as u64)) as *const u64).read_unaligned();
	v23 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v24 = v18.wrapping_add(1u32);
	v25 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(splat(v24 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v26 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(splat(v24 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v27 = i984fcb2e831f0a36(cx, fp.wrapping_add(21504), v2, a0, a2, v25);
	v28 = i984fcb2e831f0a36(cx, fp.wrapping_add(37888), v2, a0, a2, v25);
	v29 = add_r(v28, splat(4u32 as u32));
	v32 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v29), 1);
	v34 = cne_r(v32, splat(0u32 as u32));
	v35 = and_r(v2, v34);
	v36 = bic_r(v2, v35);
	v37 = any(&v36);
	if v37 {
		(v41, v42, v43) = (v36, splat(0u32 as u32), splat(v20 as u32));
		'l3: loop {
			'b8: {
				v44 = any(&v41);
				if v44 {
					v64 = clt_r(v42, v43);
					v65 = and_r(v41, v64);
					v66 = any(&v65);
					if v66 {
						v70 = R(core::array::from_fn(|r| vshlq_u32(add_r(v42, v43).0[r], vdupq_n_s32(-1))));
						v74 = add_r(splat(a3 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v25, splat(v20 as u32)), v70)));
						v77 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v65, v74), 1);
						v79 = add_r(splat(v23 as u32), mul_r(splat(8u32 as u32), v77));
						v82 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v65, v79), 1);
						v83 = lo::<1, 2>(v82);
						v87 = clt_r(and_r(v83, splat(v18.wrapping_sub(1u32) as u32)), v26);
						v88 = and_r(v65, v87);
						v89 = bic_r(v65, v87);
						v91 = bsl_r(v88, add_r(v70, splat(1u32 as u32)), v42);
						v92 = bsl_r(v89, v70, v43);
						v93 = bic_r(v65, v35);
						(v41, v42, v43) = (v93, v91, v92);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v46 = add_r(v27, splat(32u32 as u32));
			v49 = cat_w(and_r(v46, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v52 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v36, v46), 1);
			v56 = lo::<1, 2>(add64(v49, mul64(sx64(v52), splat64((4i64 as i64) as u64))));
			v58 = add_r(v56, mul_r(splat(4u32 as u32), v26));
			stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v58, 1, v36, v42);
			return ;
		}
	} else {
		return ;
	}
}

