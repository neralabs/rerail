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
pub(super) unsafe fn ibef1d13fe8597b92(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<1>, a7: u32, a8: u64, a9: u64) {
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
		i9f0b98d6f8325530(cx, fp.wrapping_add(18944), v3, a0, v37);
		v91 = (fp as u64).wrapping_add(31232);
		core::ptr::copy((v91 as u64) as *const u8, (v89 as u64) as *mut u8, 24);
		core::ptr::copy((v89 as u64) as *const u8, (v88 as u64) as *mut u8, 24);
		v95 = (((v89.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v97 = ((((v89.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v98 = (fp as u64).wrapping_add(11008);
		v99 = (fp as u64).wrapping_add(11776);
		i9f0b98d6f8325530(cx, fp.wrapping_add(18944), v3, a0, v53);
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
						v147 = i956ff3860e28273c(cx, fp.wrapping_add(18944), v143, a0, v88, v136);
						v148 = cne_r(v147, splat(4294967295u32 as u32));
						v149 = v148;
						v150 = and_r(v143, v149);
						v151 = any(&v150);
						if v151 {
							v154 = fla((fp as u64).wrapping_add(14336), 4);
							v599 = (fp as u64).wrapping_add(14336);
							v155 = i55545f9aa7dc1318(cx, fp.wrapping_add(18944), v150, a0, a1, a2, v147, v599);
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
							v197 = id8653256097b0921(cx, fp.wrapping_add(18944), v190, a0, v98, v53, v195, v173, v600);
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
									v225 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
									v226 = iad8a8da26f80b842(cx, fp.wrapping_add(18944), v203, a0, v37, v222, v224, v225, splat((0i64 as i32) as u32), 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v133);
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
				v181 = i7bfe87804f6dac94(cx, fp.wrapping_add(18944), v3, v179, a6, a7, a8);
				v182 = i7bfe87804f6dac94(cx, fp.wrapping_add(18944), v3, v180, a6, a7, a8);
				v184 = ceq_r(a6, splat(0u32 as u32));
				v185 = and_r(v3, v184);
				v186 = any(&v185);
				if v186 {
					'b57: {
						v234 = a9.wrapping_add(0u64);
						if v74 {
							v246 = ib575f023f39a1ef9(cx, fp.wrapping_add(18944), v185, a3, v181);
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
							v253 = ib575f023f39a1ef9(cx, fp.wrapping_add(18944), v185, a5, v182);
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
				{ let v = splat(v242 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				if ((0u32 < v108)) {
					(v259, v260, v261, v262, v263, v264, v265, v266, v267) = (0u32, splat(v20 as u32), splat(v32 as u32), splat(v20 as u32), splat(v20 as u32), splat(0u32 as u32), splat64(v33 as u64), splat(0u32 as u32), splat64(v33 as u64));
					'l64: loop {
						'b71: {
							v268 = add_r(splat(v259 as u32), a6);
							v269 = fla((fp as u64).wrapping_add(15872), 4);
							v601 = (fp as u64).wrapping_add(15872);
							{ let v = splat(4294967295u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v272 = clt_r(v268, splat(v108 as u32));
							v273 = and_r(v3, v272);
							v274 = bic_r(v3, v272);
							v275 = any(&v273);
							if v275 {
								v283 = i956ff3860e28273c(cx, fp.wrapping_add(18944), v273, a0, v88, v268);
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
								v295 = i55545f9aa7dc1318(cx, fp.wrapping_add(18944), v291, a0, a1, a2, v288, v601);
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
							ib5fd447b4e1423c6(cx, fp.wrapping_add(18944), v3, v307, a6, a7, a8);
							v310 = fla((fp as u64).wrapping_add(22016), 8);
							cpyb((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(16896), &v3, 8);
							v313 = fla((fp as u64).wrapping_add(17152), 8);
							v317 = and_r(v302, ceq_r(v300, splat(v133 as u32)));
							v318 = and_r(v3, v317);
							v319 = bic_r(v3, v317);
							v321 = bsl_r(v319, splat(0u32 as u32), bsl_r(v318, splat(1u32 as u32), v263));
							v322 = fla((fp as u64).wrapping_add(17408), 8);
							ib5fd447b4e1423c6(cx, fp.wrapping_add(18944), v3, v321, a6, a7, a8);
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
												v342 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r))));
												v343 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(28672), v329, splat64(a0 as u64), v342, v288);
												v344 = fla((fp as u64).wrapping_add(25344), 80);
												i0fb6a01d49108bcc(cx, fp.wrapping_add(28672), v329, a0, v343);
												v346 = fla((fp as u64).wrapping_add(37376), 80);
												cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(37376), &v329, 80);
												v348 = i2d34457fe18b1ecb(cx, fp.wrapping_add(28672), v329, v344, v288, splat(v337 as u32));
												v349 = bsl_w(v329, v348, v338);
												i8dbfb2cdd40cd667(cx, fp.wrapping_add(18944), v329, a3, v341, splat(v337 as u32), v349);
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
								i7a4df2ae34a4239a(cx, fp.wrapping_add(20480), v329, a3, v355, v300);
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
								v384 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r))));
								v386 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v387 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(28672), v318, splat64(a0 as u64), v384, v288);
								v388 = fla((fp as u64).wrapping_add(25344), 80);
								i0fb6a01d49108bcc(cx, fp.wrapping_add(28672), v318, a0, v387);
								v390 = fla((fp as u64).wrapping_add(37376), 80);
								cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(37376), &v318, 80);
								v392 = i2d34457fe18b1ecb(cx, fp.wrapping_add(28672), v318, v388, v288, splat(v386 as u32));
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
							{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v3, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v3, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
							v429 = fla((fp as u64).wrapping_add(15872), 4);
							v431 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v433 = id8653256097b0921(cx, fp.wrapping_add(18944), v3, a0, v98, v53, v431, add_r(splat(v418 as u32), a6), v602);
							{ let v = v433; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v435 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r))));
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
								v457 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r))));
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
								v471 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
								v473 = iad8a8da26f80b842(cx, fp.wrapping_add(18944), v463, a0, v37, v468, v470, v471, v448, 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v133);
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
								v482 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r))));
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
							ib5fd447b4e1423c6(cx, fp.wrapping_add(18944), v3, v491, a6, a7, a8);
							v494 = fla((fp as u64).wrapping_add(22016), 8);
							cpyb((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(16896), &v3, 8);
							v497 = fla((fp as u64).wrapping_add(17152), 8);
							v498 = v479;
							v499 = fla((fp as u64).wrapping_add(17408), 8);
							ib5fd447b4e1423c6(cx, fp.wrapping_add(18944), v3, v498, a6, a7, a8);
							cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(17408), &v3, 8);
							v503 = fla((fp as u64).wrapping_add(17664), 8);
							v504 = v448;
							v507 = ceq_r(v504, splat(v133 as u32));
							v508 = and_r(v3, v507);
							v509 = bic_r(v3, v507);
							v511 = bsl_r(v509, splat(0u32 as u32), bsl_r(v508, v498, v422));
							v512 = fla((fp as u64).wrapping_add(17920), 8);
							ib5fd447b4e1423c6(cx, fp.wrapping_add(18944), v3, v511, a6, a7, a8);
							cpyb((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(17920), &v3, 8);
							if v87 {
								v517 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r))));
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
							v524 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r))));
							v527 = and_r(v521, cne_r(v524, splat(4294967295u32 as u32)));
							v528 = and_r(v3, v527);
							v529 = any(&v528);
							if v529 {
								v531 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r))));
								v532 = add_r(v531, v423);
								v533 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v534 = add_r(v532, v533);
								v535 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
								i8dbfb2cdd40cd667(cx, fp.wrapping_add(18944), v528, a5, v534, splat(0u32 as u32), v535);
								v537 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r))));
								v538 = add_r(v537, v423);
								v539 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v540 = add_r(v538, v539);
								v541 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r))));
								v543 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v544 = mul_r(splat(4u32 as u32), v540);
								{ let i = words1(v544); stj_u32(v528, v541, |j| ((0u64.wrapping_add((v543 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i7a4df2ae34a4239a(cx, fp.wrapping_add(20480), v528, a5, v540, v541);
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
									v562 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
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
								v588 = (l64(v582)[first(&v555) & 15] as u64);
								v589 = iad8a8da26f80b842(cx, fp.wrapping_add(18944), v555, a0, v37, v559, v561, v562, v504, v588, v585, a4, v587, v133);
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
			v452 = (words1(v450)[first(&v3) & 15] as u32);
			v453 = i64f85aa500fc864e(cx, fp.wrapping_add(18944), v3, a4, v452, a6, a7, a8);
			return ;
		}
	}
}

/// `intern_hash_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf010357111e14b1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v9: u32;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v16: u32;
	v1 = k;
	v6 = (fp as u64).wrapping_add(7424);
	core::ptr::copy((a2 as u64) as *const u8, (v6 as u64) as *mut u8, 32);
	v9 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v10 = ifb8ac3a607b61b54(cx, fp.wrapping_add(9216), v1, a0, v9);
	v11 = (fp as u64).wrapping_add(7440);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v16 = (((v10.wrapping_add(((v12 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v16;
}

/// `consolidate_stats_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf2efbdd3ff6607e(cx: Cx) {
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
	id90b2979902069e2(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `text_utf8`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf335eb283f556b8(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v12: u32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v52: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v105: R<1>;
	let mut v111: R<1>;
	'b5: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v22 = (l64(a1)[first(&v6) & 15] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v6, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = clt_r(a0, splat(128u32 as u32));
				v30 = and_r(v6, v29);
				v31 = any(&v30);
				if v31 {
					sta_u32(a1, v30, a0);
					(v40, v41) = (v30, 1u32);
					break 'b6;
				} else {
					(v40, v41) = (v9, v12);
					break 'b6;
				}
			}
			v42 = bic_r(v6, v40);
			v43 = any(&v42);
			if v43 {
				'b11: {
					v46 = clt_r(a0, splat(2048u32 as u32));
					v47 = and_r(v42, v46);
					v48 = any(&v47);
					if v48 {
						v52 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
						sta_u32(a1, v47, orr_r(v52, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
						v58 = bsl_r(v47, splat(2u32 as u32), splat(v41 as u32));
						v59 = orr_r(v40, v47);
						(v62, v63) = (v59, v58);
						break 'b11;
					} else {
						(v62, v63) = (v40, splat(v41 as u32));
						break 'b11;
					}
				}
				v64 = bic_r(v42, v62);
				v65 = any(&v64);
				if v65 {
					'b16: {
						v68 = clt_r(a0, splat(65536u32 as u32));
						v69 = and_r(v64, v68);
						v70 = any(&v69);
						if v70 {
							v74 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
							v79 = orr_r(v74, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
							sta_u32(a1, v69, orr_r(v79, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
							v85 = bsl_r(v69, splat(3u32 as u32), v63);
							v86 = orr_r(v62, v69);
							(v89, v90) = (v86, v85);
							break 'b16;
						} else {
							(v89, v90) = (v62, v63);
							break 'b16;
						}
					}
					v91 = bic_r(v64, v89);
					v92 = any(&v91);
					if v92 {
						v95 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
						v100 = orr_r(v95, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v105 = orr_r(v100, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						sta_u32(a1, v91, orr_r(v105, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))));
						v111 = bsl_r(v91, splat(4u32 as u32), v90);
						v35 = v111;
						break 'b5;
					} else {
						v35 = v90;
						break 'b5;
					}
				} else {
					v35 = v63;
					break 'b5;
				}
			} else {
				v35 = splat(v41 as u32);
				break 'b5;
			}
		} else {
			v33 = i4f5fc518e2d60514(cx, fp.wrapping_add(0), v6, a0, v22);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `merge_seal_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf7932789e2bac1e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v79: u64;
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
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v154: u64;
	let mut v156: u64;
	let mut v162: u64;
	let mut v164: u32;
	let mut v168: u32;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	if2ba272eb9ff867c(cx, fp.wrapping_add(38400), v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (fp as u64).wrapping_add(55296);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ibe6d247a837ab50d(cx, fp.wrapping_add(38400), v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = iac6657bd4d719089(cx, fp.wrapping_add(38400), v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = v78.wrapping_add(360u64);
			v80 = (((v79 as u64)) as *const u32).read_unaligned();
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
				v106 = cne_r(v93, splat(0u32 as u32));
				v107 = and_r(v102, v106);
				v108 = orr_r(v101, v107);
				v109 = bic_r(v102, v108);
				v110 = any(&v109);
				if v110 {
					'b14: {
						v113 = (fp as u64).wrapping_add(19968);
						v114 = (fp as u64).wrapping_add(26624);
						iebc0905816ff92cb(cx, fp.wrapping_add(38400), v109, v53, v67, v70, false);
						v116 = (fp as u64).wrapping_add(57856);
						core::ptr::copy((v116 as u64) as *const u8, (v114 as u64) as *mut u8, 208);
						core::ptr::copy((v114 as u64) as *const u8, (v113 as u64) as *mut u8, 208);
						v120 = (((v114.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
						v121 = (fp as u64).wrapping_add(33280);
						v122 = v67.wrapping_add(4u64);
						v123 = (((v122 as u64)) as *const u32).read_unaligned();
						v124 = ifb8ac3a607b61b54(cx, fp.wrapping_add(38400), v109, v53, v123);
						v125 = (fp as u64).wrapping_add(35328);
						ib6f89b729b1e0310(cx, fp.wrapping_add(38400), v109, v124, v120);
						v127 = (fp as u64).wrapping_add(41472);
						core::ptr::copy((v127 as u64) as *const u8, (v125 as u64) as *mut u8, 64);
						core::ptr::copy((v125 as u64) as *const u8, (v121 as u64) as *mut u8, 64);
						v131 = (((v125.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
						v132 = (((v122 as u64)) as *const u32).read_unaligned();
						v133 = ifb8ac3a607b61b54(cx, fp.wrapping_add(38400), v109, v53, v132);
						v134 = (fp as u64).wrapping_add(38400);
						core::ptr::copy((v121 as u64) as *const u8, (v134 as u64) as *mut u8, 64);
						v136 = (((v134 as u64)) as *const u64).read_unaligned();
						v138 = (((v136.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v138 != 0u32)))) {
							i7f489d09cbe8086a(cx, fp.wrapping_add(38400), v109, v113, v133);
							break 'b14;
						} else {
							break 'b14;
						}
					}
					'b17: {
						ia9f0b0158623d5fd(cx, fp.wrapping_add(38400), v109, v113, v121, v133, 0u64);
						core::ptr::copy((v121 as u64) as *const u8, (v134 as u64) as *mut u8, 64);
						v148 = (((v134 as u64)) as *const u64).read_unaligned();
						v150 = (((v148.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v150 != 0u32)))) {
							v154 = v78.wrapping_add(372u64);
							v156 = (((v133.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
							(((v154 as u64)) as *mut u32).write_unaligned(((v156 as u32)));
							break 'b17;
						} else {
							break 'b17;
						}
					}
					core::ptr::copy((v121 as u64) as *const u8, (v134 as u64) as *mut u8, 64);
					v162 = (((v134 as u64)) as *const u64).read_unaligned();
					v164 = (((v162.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((v164 != 0u32)) {
						v168 = (((v131.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						(((v79 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v168)));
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

/// `clif_rel_group_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf807c0611de5ad9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v46: R<1>;
	'b3: {
		v3 = k;
		v12 = (l64(a0)[first(&v3) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = a1.wrapping_add(112u32);
			v21 = lda_u32_o(add64(a0, splat64(((v18 as u64)) as u64)), v3);
			v23 = v21;
			v25 = (v18 & ((18446744073709551608u64 as u32)));
			v27 = add_r(splat(v25 as u32), mul_r(v23, splat(8u32 as u32)));
			v30 = add_r(add_r(v27, mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
			v33 = lda_u32_o(add64(a0, cat_w(v30, R([vdupq_n_u32(0); 1]))), v3);
			v35 = v33;
			v37 = and_r(v30, splat(((18446744073709551612u64 as u32)) as u32));
			v39 = add_r(v37, mul_r(v35, splat(4u32 as u32)));
			v44 = lda_u32_o(add64(a0, cat_w(add_r(v39, mul_r(a3, splat(4u32 as u32))), R([vdupq_n_u32(0); 1]))), v3);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i8d2905529ff2ec88(cx, fp.wrapping_add(0), v3, v12, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `runs_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf86343aaae0c354(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v34: R<2>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v44: R<2>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v19 = lda_u64_o(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v0);
			v23 = lda_u8_o(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 1]))), v0);
			v26 = cne_r(v23, splat(0u32 as u32));
			v27 = and_r(v0, v26);
			v28 = bic_r(v0, v26);
			v34 = lda_u64_o(add64(a0, add64(v19, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v27);
			v40 = lda_u32_o(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v28);
			v42 = bsl_w(v28, sx64(v40), v34);
			v46 = v42;
			break 'b3;
		} else {
			v44 = i76f3d0051a73f807(cx, fp.wrapping_add(0), v0, v9, a1, a2);
			v46 = v44;
			break 'b3;
		}
	}
	return v46;
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf8df15c78b477b5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> u64 {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v31: u16;
	let mut v32: u64;
	let mut v38: u8;
	let mut v39: u64;
	let mut v42: u64;
	let mut v46: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v52: u64;
	let mut v53: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v63: u64;
	let mut v67: u64;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u64).read_unaligned();
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v25 = (v24 as u64);
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u16).read_unaligned();
					v32 = (v31 as u64);
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
						v39 = (v38 as u64);
						v20 = v39;
						break 'b3;
					} else {
						'b12: {
							v42 = a0.wrapping_add(((a1 as u64)));
							v46 = ((((((a0 as u64)).wrapping_add(a1)) & 7u64)) as u32);
							v48 = v42.wrapping_sub(((v46 as u64)));
							v49 = v46.wrapping_mul(8u32);
							v50 = (((v48 as u64)) as *const u64).read_unaligned();
							v52 = v50.wrapping_shr(((v49 as u64)) as u32);
							v53 = (v49 != 0u32);
							if v53 {
								v57 = (v49.wrapping_add(a2.wrapping_mul(8u32)) > 64u32);
								v60 = v57;
								break 'b12;
							} else {
								v60 = v53;
								break 'b12;
							}
						}
						if v60 {
							v63 = (((v48.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
							v67 = (v52 | v63.wrapping_shl(((64u32.wrapping_sub(v49) as u64)) as u32));
							v20 = v67;
							break 'b3;
						} else {
							v20 = v52;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v20;
}

/// `semi_change_semi_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfb53ba721e0565d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	if2ba272eb9ff867c(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i328004bd387bf448(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 15] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 15] as u32);
						idcc776b588feb149(cx, fp.wrapping_add(20480), v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		idc26627746cdbfcc(cx, fp.wrapping_add(20480), v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_head_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic00cd7824df4a858(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v51: u64;
	let mut v57: R<2>;
	let mut v87: R<2>;
	let mut v59: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v79: u64;
	let mut v80: i64;
	let mut v85: R<2>;
	'b3: {
		v1 = k;
		v23 = a6.wrapping_add(324u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		v31 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v24.wrapping_mul(a7).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = i3f2bf21c8ae0d2d0(cx, fp.wrapping_add(28672), v1, a1, v31);
		if ((v32 != 0u32)) {
			v35 = (fp as u64).wrapping_add(36608);
			core::ptr::copy((a0 as u64) as *const u8, (v35 as u64) as *mut u8, 176);
			v37 = v35.wrapping_add(200u64);
			core::ptr::copy((a5 as u64) as *const u8, (v37 as u64) as *mut u8, 48);
			v39 = (fp as u64).wrapping_add(44544);
			v40 = v39.wrapping_add(0u64);
			v41 = v35.wrapping_add(0u64);
			core::ptr::copy((v41 as u64) as *const u8, (v40 as u64) as *mut u8, 176);
			v43 = v39.wrapping_add(200u64);
			core::ptr::copy((v37 as u64) as *const u8, (v43 as u64) as *mut u8, 48);
			(((v39.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(a1);
			(((v39.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(a4);
			(((v39.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(a6);
			v51 = (fp as u64).wrapping_add(9216);
			core::ptr::copy((v39 as u64) as *const u8, (v51 as u64) as *mut u8, 248);
			v57 = id80729e5601fc43f(cx, fp.wrapping_add(28672), v1, v51, a7, a8.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9)))));
			v87 = v57;
			break 'b3;
		} else {
			v59 = (((v23 as u64)) as *const u32).read_unaligned();
			v66 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v59.wrapping_mul(a7).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v67 = fla((fp as u64).wrapping_add(17408), 168);
			v68 = fla((fp as u64).wrapping_add(22784), 168);
			i7a109f89018352b4(cx, fp.wrapping_add(28672), v1, a0, a2, v66, a3);
			v70 = fla((fp as u64).wrapping_add(40448), 168);
			cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(40448), &v1, 168);
			cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(22784), &v1, 168);
			v79 = (((a2.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v66).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
			v80 = (v79 as i64);
			v85 = id55910c52149bed5(cx, fp.wrapping_add(28672), v1, a1, v67, v80, a6, a7, a8.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9)))));
			v87 = v85;
			break 'b3;
		}
	}
	return v87;
}

/// `k0_pass_place_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic06702d66cc0bc25(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if2ba272eb9ff867c(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i328004bd387bf448(cx, fp.wrapping_add(27136), v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 15] != 0);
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
								v143 = i42db837b7b92de97(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						idcc776b588feb149(cx, fp.wrapping_add(20480), v61, v86, a3, v149);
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
		idc26627746cdbfcc(cx, fp.wrapping_add(20480), v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0adbe82c7fa181d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 15] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 15] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i98db157c47d2c7ef(cx, fp.wrapping_add(1536), v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = id4f00f69da8e78ce(cx, fp.wrapping_add(1536), v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = id070417d513796d3(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `ch_item_reads`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0d59c93bff4021d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<1>;
	let mut v14: R<1>;
	let mut v18: bool;
	let mut v23: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v36: u32;
	let mut v37: bool;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v43: u32;
	let mut v48: R<1>;
	let mut v56: u32;
	let mut v61: R<1>;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: bool;
	let mut v67: u32;
	let mut v71: u32;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: u32;
	'b4: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v18 = false;
		v23 = (((a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(a2)) as u64))) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v28.wrapping_add(48u32);
		v33 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v33)) {
			(v36, v37, v38, v39) = (v29, v18, v14, 0u32);
			'l3: loop {
				'b10: {
					'b9: {
						v43 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v43 == a3)) {
							v56 = (((a0.wrapping_add(((v36.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v56 & 255u32)) == 255u32)) {
								v61 = orr_r(v38, v3);
								(v73, v74, v75) = (v61, v36, true);
								break 'b10;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v67 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v71 = v36.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v67))));
					(v73, v74, v75) = (v38, v71, v37);
					break 'b10;
				}
				v76 = bic_r(v3, v73);
				v77 = any(&v76);
				if v77 {
					v79 = v39.wrapping_add(1u32);
					if v77 {
						if ((v79 < v33)) {
							(v36, v37, v38, v39) = (v74, v75, v73, v79);
							continue 'l3;
						} else {
							(v46, v47) = (v73, v75);
							break 'b4;
						}
					} else {
						(v46, v47) = (v73, v75);
						break 'b4;
					}
				} else {
					(v46, v47) = (v73, v75);
					break 'b4;
				}
			}
		} else {
			(v46, v47) = (v14, v18);
			break 'b4;
		}
	}
	v48 = bic_r(v3, v46);
	return (if any(&v48) { false } else { v47 });
}

/// `layer_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0fff61a38add5c4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v8: R<1>;
	let mut v9: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	'b5: {
		v6 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v11 = (l64(a0)[first(&v6) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v6, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = lda_u64(add64(a0, splat64(336u64 as u64)), v6);
				v20 = add64(a0, v18);
				v22 = lda_u32(add64(a0, splat64(444u64 as u64)), v6);
				v23 = ceq_r(v22, splat(0u32 as u32));
				v24 = v23;
				v25 = bic_r(v6, v24);
				v26 = add64(a0, splat64(392u64 as u64));
				v27 = lda_u64(v26, v25);
				v30 = orr_r(v23, eq64(v27, splat64(0u64 as u64)));
				v31 = and_r(v6, v30);
				v32 = any(&v31);
				if v32 {
					v38 = i9e5fb8471b081e7d(cx, fp.wrapping_add(1536), v31, v20);
					(v41, v42) = (v31, v38);
					break 'b6;
				} else {
					(v41, v42) = (v8, splat(v9 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v6, v41);
			v44 = any(&v43);
			if v44 {
				v47 = lda_u32_o(add64(v20, splat64(8u64 as u64)), v43);
				v48 = lda_u64(v26, v43);
				v52 = lda_u32_o(add64(add64(a0, v48), splat64(4u64 as u64)), v43);
				v54 = bsl_r(v43, add_r(v47, v52), v42);
				v36 = v54;
				break 'b5;
			} else {
				v36 = v42;
				break 'b5;
			}
		} else {
			v34 = iebf145cb4b7e0191(cx, fp.wrapping_add(0), v6, v11);
			v36 = splat(v34 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `enc_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic10d08f324333c57(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: bool) -> i64 {
	let mut v1: R<1>;
	let mut v8: u32;
	let mut v10: u32;
	let mut v12: bool;
	let mut v15: bool;
	let mut v18: i64;
	let mut v21: i64;
	'b3: {
		v1 = k;
		v8 = (((a1 as u64)) as *const u32).read_unaligned();
		v10 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if a3 {
			v12 = (v8 == 0u32);
			v15 = v12;
			break 'b3;
		} else {
			v15 = a3;
			break 'b3;
		}
	}
	'b6: {
		if v15 {
			v18 = i06eca49b54f809aa(cx, fp.wrapping_add(13312), v1, a0, v10.wrapping_add(a2), 0u32);
			v21 = v18;
			break 'b6;
		} else {
			v21 = (0i64 as i64);
			break 'b6;
		}
	}
	return v21;
}

/// `own_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic16b68132cbc8626(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	'b5: {
		v3 = k;
		v11 = 0u32;
		v13 = ib5c02c2c8d1f1ee9(cx, fp.wrapping_add(15360), v3, a3, a4);
		v15 = ceq_r(v13, R([vdupq_n_u32(0); 1]));
		v16 = and_r(v3, v15);
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = add64(a3, splat64(60u64 as u64));
				v21 = lda_u32(v20, v17);
				v23 = ceq_r(v21, splat(4294967295u32 as u32));
				v24 = bic_r(v17, v23);
				v25 = any(&v24);
				if v25 {
					v30 = lda_u32(v20, v24);
					v31 = i2d34457fe18b1ecb(cx, fp.wrapping_add(18944), v24, a3, a4, v30);
					v32 = bsl_w(v24, v31, splat64((0i64 as i64) as u64));
					v35 = v32;
					break 'b6;
				} else {
					v35 = splat64((0i64 as i64) as u64);
					break 'b6;
				}
			}
			(v37, v38, v39, v40, v41) = (v17, a1, splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v16);
			'l7: loop {
				'b12: {
					v42 = any(&v37);
					if v42 {
						v48 = cne_r(v38, a2);
						v49 = and_r(v37, v48);
						v50 = any(&v49);
						if v50 {
							v53 = fla((fp as u64).wrapping_add(9472), 80);
							v54 = fla((fp as u64).wrapping_add(12032), 80);
							i13449615d9048c8f(cx, fp.wrapping_add(15360), v49, a0, v38);
							v56 = fla((fp as u64).wrapping_add(24064), 80);
							cpyb((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(24064), &v49, 80);
							cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(12032), &v49, 80);
							v60 = ld_u32(((fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v61 = bsl_r(v49, v60, v39);
							v62 = ib4d95be5881acef3(cx, fp.wrapping_add(15360), v49, v53, a3, v35, a4);
							v63 = v62;
							v64 = and_r(v49, v63);
							v65 = bsl_r(v64, splat(if false { u32::MAX } else { 0 }), v40);
							v66 = orr_r(v41, v64);
							v67 = bic_r(v49, v66);
							v68 = bsl_r(v67, v61, v38);
							(v37, v38, v39, v40, v41) = (v67, v68, v61, v65, v66);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v44 = bic_r(v17, v41);
				v45 = bsl_r(v44, splat(if true { u32::MAX } else { 0 }), v40);
				v28 = v45;
				break 'b5;
			}
		} else {
			v28 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v28;
}

/// `wv_outputs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic170cdae5e905b3a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32, a11: u64, a12: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v18: R<1>;
	let mut v24: u32;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v56: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v72: R<1>;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v80: u64;
	let mut v81: u32;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u32;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v125: R<1>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v153: R<1>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v154: R<1>;
	let mut v205: bool;
	let mut v171: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v207: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v254: R<1>;
	'b5: {
		v4 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v24 = 0u32;
		v39 = (fp as u64).wrapping_add(9984);
		v40 = (fp as u64).wrapping_add(47360);
		core::ptr::copy((a0 as u64) as *const u8, (v40 as u64) as *mut u8, 176);
		v42 = v40.wrapping_add(200u64);
		core::ptr::copy((a6 as u64) as *const u8, (v42 as u64) as *mut u8, 48);
		v44 = (fp as u64).wrapping_add(55296);
		v45 = v44.wrapping_add(0u64);
		v46 = v40.wrapping_add(0u64);
		core::ptr::copy((v46 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
		v48 = v44.wrapping_add(200u64);
		core::ptr::copy((v42 as u64) as *const u8, (v48 as u64) as *mut u8, 48);
		(((v44.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(a1);
		(((v44.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(a4);
		(((v44.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(a7);
		v56 = (fp as u64).wrapping_add(17920);
		core::ptr::copy((v44 as u64) as *const u8, (v56 as u64) as *mut u8, 248);
		core::ptr::copy((v56 as u64) as *const u8, (v39 as u64) as *mut u8, 248);
		v61 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v4, a9), 1);
		v62 = ceq_r(v61, splat(6u32 as u32));
		v65 = orr_r(v62, ceq_r(v61, splat(8u32 as u32)));
		v66 = and_r(v4, v65);
		v67 = any(&v66);
		if v67 {
			if ((a11 != 0u64)) {
				i75bdba5102bebcf1(cx, fp.wrapping_add(39424), v66, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
				(v72, v73) = (v66, 1u32);
				break 'b5;
			} else {
				(v72, v73) = (v66, 1u32);
				break 'b5;
			}
		} else {
			(v72, v73) = (v18, v24);
			break 'b5;
		}
	}
	'b10: {
		v74 = bic_r(v4, v72);
		v75 = any(&v74);
		if v75 {
			'b11: {
				v80 = a7.wrapping_add(324u64);
				v81 = (((v80 as u64)) as *const u32).read_unaligned();
				v85 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v81 as u32), a8), splat(0u32 as u32))));
				v88 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v74, v85), 1);
				v89 = i7d6d0e426e965720(cx, fp.wrapping_add(39424), v74, a1, v88);
				v91 = cne_r(v89, splat(0u32 as u32));
				v92 = and_r(v74, v91);
				v93 = any(&v92);
				if v93 {
					v98 = ib683618f039f8eee(cx, fp.wrapping_add(39424), v92, v39, a8, a5, a9, a11, a12);
					v99 = bsl_r(v92, v98, splat(v73 as u32));
					v100 = orr_r(v72, v92);
					(v103, v104) = (v100, v99);
					break 'b11;
				} else {
					(v103, v104) = (v72, splat(v73 as u32));
					break 'b11;
				}
			}
			v105 = bic_r(v74, v103);
			v106 = any(&v105);
			if v106 {
				'b16: {
					v108 = (((v80 as u64)) as *const u32).read_unaligned();
					v112 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v108 as u32), a8), splat(1u32 as u32))));
					v115 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v105, v112), 1);
					v116 = fla((fp as u64).wrapping_add(26112), 168);
					v117 = fla((fp as u64).wrapping_add(31488), 168);
					ic6c4d4a8f35b3660(cx, fp.wrapping_add(39424), v105, a0, a2, v115, a3);
					v119 = fla((fp as u64).wrapping_add(51200), 168);
					cpyb((fp as u64).wrapping_add(31488), (fp as u64).wrapping_add(51200), &v105, 168);
					cpyb((fp as u64).wrapping_add(26112), (fp as u64).wrapping_add(31488), &v105, 168);
					v125 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v115), splat(0u32 as u32))));
					v128 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v105, v125), 1);
					v129 = v128;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v106 {
								'b30: {
									if ((a10 == 3u32)) {
										v188 = i203a2cd5fcb86e75(cx, fp.wrapping_add(39424), v105, a1, v116, v129, a7, a8, a9);
										v189 = lo::<1, 2>(v188);
										v191 = lo::<1, 2>(shr64(v188, (32u64 as u32) % 64));
										v192 = ide6a27d26154eaaf(cx, fp.wrapping_add(39424), v105, v116, v191, v189);
										(v201, v202, v203, v204) = (v105, v192, splat(if false { u32::MAX } else { 0 }), v18);
										'l29: loop {
											'b42: {
												v205 = any(&v201);
												if v205 {
													v210 = cne_r(v202, splat(4294967295u32 as u32));
													v211 = and_r(v201, v210);
													v212 = any(&v211);
													if v212 {
														v215 = ide2370cae414ead6(cx, fp.wrapping_add(39424), v211, a1, v116, v129, a7, a8, a9, v202);
														v216 = v215;
														v217 = and_r(v211, v216);
														v218 = bsl_r(v217, splat(if true { u32::MAX } else { 0 }), v203);
														v219 = orr_r(v204, v217);
														v220 = bic_r(v211, v219);
														v221 = bic_r(v220, v103);
														v222 = any(&v221);
														if v222 {
															v225 = i7e0576cfec1a9611(cx, fp.wrapping_add(39424), v221, v116, v191, v189, v202);
															(v201, v202, v203, v204) = (v221, v225, v218, v219);
															continue 'l29;
														} else {
															v207 = v218;
															break 'b42;
														}
													} else {
														v207 = v203;
														break 'b42;
													}
												} else {
													v207 = v203;
													break 'b42;
												}
											}
											if v106 {
												v228 = and_r(v207, splat(1));
												v229 = add_r(a9, splat(12u32 as u32));
												v232 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v105, v229), 1);
												v238 = cne_r(v228, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v232.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v239 = bic_r(v105, v238);
												v240 = bsl_r(v239, splat(0u32 as u32), splat(1u32 as u32));
												v199 = v240;
												break 'b30;
											} else {
												v199 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v194 = i6af3800db1be0613(cx, fp.wrapping_add(39424), v105, a1, v116, v129, a7, a8, a9);
										v195 = v194;
										v196 = bic_r(v105, v195);
										v197 = bsl_r(v196, splat(0u32 as u32), splat(1u32 as u32));
										v199 = v197;
										break 'b30;
									}
								}
								if v106 {
									'b52: {
										v243 = ceq_r(v199, splat(1u32 as u32));
										v246 = and_r(v243, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v247 = and_r(v105, v246);
										v248 = any(&v247);
										if v248 {
											i75bdba5102bebcf1(cx, fp.wrapping_add(39424), v247, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v254 = bsl_r(v105, v199, v104);
									v96 = v254;
									break 'b10;
								} else {
									v96 = v104;
									break 'b10;
								}
							} else {
								v96 = v104;
								break 'b10;
							}
						}
					}
				}
				v133 = add_r(a9, splat(24u32 as u32));
				v136 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v105, v133), 1);
				v137 = i203a2cd5fcb86e75(cx, fp.wrapping_add(39424), v105, a1, v116, v129, a7, a8, a9);
				v138 = lo::<1, 2>(v137);
				v140 = lo::<1, 2>(shr64(v137, (32u64 as u32) % 64));
				v141 = ide6a27d26154eaaf(cx, fp.wrapping_add(39424), v105, v116, v140, v138);
				(v148, v149, v150) = (v105, v141, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v151 = any(&v148);
						if v151 {
							v157 = cne_r(v149, splat(4294967295u32 as u32));
							v158 = and_r(v148, v157);
							v159 = any(&v158);
							if v159 {
								'b39: {
									v162 = ide2370cae414ead6(cx, fp.wrapping_add(39424), v158, a1, v116, v129, a7, a8, a9, v149);
									v163 = v162;
									v164 = and_r(v158, v163);
									v165 = any(&v164);
									if v165 {
										'b45: {
											if ((a11 != 0u64)) {
												i14ef264c289251a0(cx, fp.wrapping_add(39424), v164, a7, a8, a11, add_r(a12, v150), splat((1i64 as i32) as u32), v136, v149);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v180 = bsl_r(v164, add_r(v150, splat(1u32 as u32)), v150);
										v171 = v180;
										break 'b39;
									} else {
										v171 = v150;
										break 'b39;
									}
								}
								v172 = bic_r(v158, v103);
								v173 = any(&v172);
								if v173 {
									v182 = i7e0576cfec1a9611(cx, fp.wrapping_add(39424), v172, v116, v140, v138, v149);
									(v148, v149, v150) = (v172, v182, v171);
									continue 'l19;
								} else {
									v153 = v171;
									break 'b28;
								}
							} else {
								v153 = v150;
								break 'b28;
							}
						} else {
							v153 = v150;
							break 'b28;
						}
					}
					v154 = bsl_r(v105, v153, v104);
					v96 = v154;
					break 'b10;
				}
			} else {
				v96 = v104;
				break 'b10;
			}
		} else {
			v96 = splat(v73 as u32);
			break 'b10;
		}
	}
	return v96;
}

/// `merge_encsum_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic17f28ac0b192b1b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v136: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	if2ba272eb9ff867c(cx, fp.wrapping_add(56320), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (fp as u64).wrapping_add(73216);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = ibe6d247a837ab50d(cx, fp.wrapping_add(56320), v6, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = iac6657bd4d719089(cx, fp.wrapping_add(56320), v6, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(16u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v101 = (fp as u64).wrapping_add(19968);
				v102 = (fp as u64).wrapping_add(26624);
				iebc0905816ff92cb(cx, fp.wrapping_add(56320), v98, v49, v63, v66, false);
				v104 = (fp as u64).wrapping_add(75776);
				core::ptr::copy((v104 as u64) as *const u8, (v102 as u64) as *mut u8, 208);
				core::ptr::copy((v102 as u64) as *const u8, (v101 as u64) as *mut u8, 208);
				v108 = (((v102.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v109 = (fp as u64).wrapping_add(33280);
				v110 = v63.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = ifb8ac3a607b61b54(cx, fp.wrapping_add(56320), v98, v49, v111);
				v113 = (fp as u64).wrapping_add(35328);
				ib6f89b729b1e0310(cx, fp.wrapping_add(56320), v98, v112, v108);
				v115 = (fp as u64).wrapping_add(59392);
				core::ptr::copy((v115 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
				core::ptr::copy((v113 as u64) as *const u8, (v109 as u64) as *mut u8, 64);
				v118 = (((v110 as u64)) as *const u32).read_unaligned();
				v119 = ifb8ac3a607b61b54(cx, fp.wrapping_add(56320), v98, v49, v118);
				v120 = (fp as u64).wrapping_add(37632);
				v122 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = ifb8ac3a607b61b54(cx, fp.wrapping_add(56320), v98, v49, v122);
				v124 = (fp as u64).wrapping_add(56320);
				core::ptr::copy((v109 as u64) as *const u8, (v124 as u64) as *mut u8, 64);
				v126 = (((v124 as u64)) as *const u64).read_unaligned();
				v128 = (((v126.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v129 = (fp as u64).wrapping_add(40960);
				i1d79a193ccc6d78c(cx, fp.wrapping_add(56320), v98, v123, v101, v128);
				v131 = (fp as u64).wrapping_add(81920);
				core::ptr::copy((v131 as u64) as *const u8, (v129 as u64) as *mut u8, 104);
				core::ptr::copy((v129 as u64) as *const u8, (v120 as u64) as *mut u8, 104);
				v134 = (fp as u64).wrapping_add(44288);
				i4eb4fe002a109f30(cx, fp.wrapping_add(56320), v98, v101, v109, v119, v120);
				v136 = (fp as u64).wrapping_add(87552);
				core::ptr::copy((v136 as u64) as *const u8, (v134 as u64) as *mut u8, 352);
				ia07da52d0362d3c0(cx, fp.wrapping_add(56320), v98, v134, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `k0_pass_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1b89d9d4d600700(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	if2ba272eb9ff867c(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i328004bd387bf448(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 15] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 15] as u32);
						idcc776b588feb149(cx, fp.wrapping_add(20480), v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		idc26627746cdbfcc(cx, fp.wrapping_add(20480), v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `live_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1e1e58bf0ee9dfa(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v16: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 1]);
	(v9, v10, v11, v12, v13) = (v0, splat(a1 as u32), splat(v4 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v14 = any(&v9);
			if v14 {
				v20 = cne_r(v10, splat(4294967295u32 as u32));
				v21 = and_r(v9, v20);
				v22 = any(&v21);
				if v22 {
					'b9: {
						v25 = fla((fp as u64).wrapping_add(7424), 80);
						v26 = fla((fp as u64).wrapping_add(9984), 80);
						i13449615d9048c8f(cx, fp.wrapping_add(13312), v21, splat64(a0 as u64), v10);
						v28 = fla((fp as u64).wrapping_add(22016), 80);
						cpyb((fp as u64).wrapping_add(9984), (fp as u64).wrapping_add(22016), &v21, 80);
						cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(9984), &v21, 80);
						v32 = ld_u32(((fp as u64).wrapping_add(9984).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v33 = bsl_r(v21, v32, v11);
						v34 = i69cbd7a85c69a89f(cx, fp.wrapping_add(13312), v21, splat64(a0 as u64), v25, a2);
						v35 = cne_r(v34, splat(4294967295u32 as u32));
						v36 = v35;
						v37 = and_r(v21, v36);
						v38 = any(&v37);
						if v38 {
							v41 = i7a7c396c9432ba2d(cx, fp.wrapping_add(13312), v37, a0, a1, v34);
							v42 = bsl_r(v37, v41, v35);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v35;
							break 'b9;
						}
					}
					v46 = v45;
					v47 = and_r(v21, v46);
					v48 = bsl_r(v47, v34, v12);
					v49 = orr_r(v13, v47);
					v50 = bic_r(v21, v49);
					v51 = bsl_r(v50, v33, v10);
					(v9, v10, v11, v12, v13) = (v50, v51, v33, v48, v49);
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

/// `merge_segments_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic205b7a67e74f1a9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if2ba272eb9ff867c(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i328004bd387bf448(cx, fp.wrapping_add(27136), v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 15] != 0);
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
								v143 = i3d4aa5b0ffba8aa0(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						idcc776b588feb149(cx, fp.wrapping_add(20480), v61, v86, a3, v149);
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
		idc26627746cdbfcc(cx, fp.wrapping_add(20480), v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

