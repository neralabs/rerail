//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `semi_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec286ca852ecc9db(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<1>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<1>;
	let mut v19: u32;
	let mut v31: i32;
	let mut v32: i64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v52: u64;
	let mut v55: u64;
	let mut v59: u64;
	let mut v63: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v68: bool;
	let mut v70: bool;
	let mut v73: bool;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v74: bool;
	let mut v81: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v86: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v124: bool;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v133: i32;
	let mut v134: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v179: bool;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v197: u32;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v183: u32;
	let mut v184: u32;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v171: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v240: u64;
	let mut v215: R<1>;
	let mut v219: R<1>;
	let mut v217: R<1>;
	let mut v251: u32;
	let mut v254: u32;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v248: u32;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<2>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v237: R<1>;
	let mut v256: u64;
	let mut v274: bool;
	let mut v227: u32;
	let mut v229: u32;
	let mut v230: R<2>;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v258: u32;
	let mut v261: u32;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<2>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v282: R<1>;
	let mut v283: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v434: bool;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v436: R<1>;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v447: R<2>;
	let mut v449: R<2>;
	let mut v451: u32;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v458: u32;
	let mut v459: bool;
	let mut v460: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v438: u32;
	let mut v439: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v308: R<1>;
	let mut v481: u32;
	let mut v483: u32;
	let mut v484: R<2>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v490: R<1>;
	let mut v309: R<1>;
	let mut v310: R<2>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: R<2>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<2>;
	let mut v343: R<2>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v500: R<1>;
	let mut v375: u64;
	let mut v376: u32;
	let mut v361: R<2>;
	let mut v344: bool;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v505: R<1>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v511: R<2>;
	let mut v512: R<1>;
	let mut v513: R<2>;
	let mut v517: R<2>;
	let mut v518: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v525: R<1>;
	let mut v526: R<2>;
	let mut v346: u32;
	let mut v347: R<2>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v366: u64;
	let mut v367: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v395: u32;
	let mut v396: R<1>;
	let mut v397: R<2>;
	let mut v399: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v404: R<1>;
	let mut v410: R<2>;
	let mut v531: R<1>;
	let mut v533: R<1>;
	let mut v536: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v411: R<2>;
	let mut v412: R<1>;
	let mut v414: R<1>;
	let mut v415: R<2>;
	let mut v416: R<1>;
	let mut v418: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: bool;
	let mut v382: u32;
	let mut v421: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<2>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v558: u64;
	let mut v559: R<1>;
	let mut v385: u32;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: bool;
	let mut v574: u32;
	let mut v576: u32;
	let mut v577: R<2>;
	let mut v581: R<2>;
	let mut v595: R<2>;
	let mut v599: R<2>;
	let mut v597: R<2>;
	let mut v582: R<2>;
	let mut v583: R<1>;
	let mut v585: R<1>;
	let mut v586: R<2>;
	let mut v587: R<1>;
	let mut v589: R<1>;
	let mut v590: R<2>;
	let mut v591: R<1>;
	let mut v593: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: u64;
	let mut v606: R<1>;
	let mut v609: R<1>;
	'b5: {
		v3 = k;
		v19 = 0u32;
		v31 = 0i32;
		v32 = 0i64;
		v35 = 0u64;
		v36 = (cx.fp as u64).wrapping_add(7936);
		v37 = (cx.fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v37 as u64) as *mut u8, 0, 8);
		v39 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v37 as u64)) as *mut u32).write_unaligned(((v39 as u32)));
		v42 = (cx.fp as u64).wrapping_add(19204);
		v44 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v42 as u64)) as *mut u32).write_unaligned(((v44 as u32)));
		v47 = (cx.fp as u64).wrapping_add(19456);
		core::ptr::copy((v37 as u64) as *const u8, (v47 as u64) as *mut u8, 8);
		v49 = (cx.fp as u64).wrapping_add(8192);
		core::ptr::copy((v47 as u64) as *const u8, (v49 as u64) as *mut u8, 8);
		core::ptr::copy((v49 as u64) as *const u8, (v36 as u64) as *mut u8, 8);
		v52 = (cx.fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v37 as u64) as *mut u8, 0, 8);
		v55 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v37 as u64)) as *mut u32).write_unaligned(((v55 as u32)));
		v59 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v42 as u64)) as *mut u32).write_unaligned(((v59 as u32)));
		core::ptr::copy((v37 as u64) as *const u8, (v47 as u64) as *mut u8, 8);
		v63 = (cx.fp as u64).wrapping_add(8704);
		core::ptr::copy((v47 as u64) as *const u8, (v63 as u64) as *mut u8, 8);
		core::ptr::copy((v63 as u64) as *const u8, (v52 as u64) as *mut u8, 8);
		v66 = (cx.fp as u64).wrapping_add(7940);
		v67 = (((v66 as u64)) as *const u32).read_unaligned();
		v68 = (v67 != 4294967295u32);
		if v68 {
			v70 = (!a2);
			if v70 {
				v73 = v70;
				break 'b5;
			} else {
				v77 = (cx.fp as u64).wrapping_add(8452);
				v78 = (((v77 as u64)) as *const u32).read_unaligned();
				v79 = (v78 != 4294967295u32);
				v73 = v79;
				break 'b5;
			}
		} else {
			v73 = v68;
			break 'b5;
		}
	}
	'b8: {
		v74 = (a5 != 0u64);
		if v74 {
			v81 = (cx.fp as u64).wrapping_add(8452);
			v82 = (((v81 as u64)) as *const u32).read_unaligned();
			v83 = (v82 != 4294967295u32);
			v86 = v83;
			break 'b8;
		} else {
			v86 = v74;
			break 'b8;
		}
	}
	'b11: {
		v87 = fla((cx.fp as u64).wrapping_add(9472), 24);
		v88 = fla((cx.fp as u64).wrapping_add(10240), 24);
		iff1344f2f83a34aa(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v36);
		v90 = fla((cx.fp as u64).wrapping_add(31232), 24);
		cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(10240), &v3, 24);
		v93 = fla((cx.fp as u64).wrapping_add(11008), 24);
		v94 = fla((cx.fp as u64).wrapping_add(11776), 24);
		iff1344f2f83a34aa(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v52);
		cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(11008), (cx.fp as u64).wrapping_add(11776), &v3, 24);
		if v73 {
			v99 = fla((cx.fp as u64).wrapping_add(9488), 24);
			v100 = ld_u32(((cx.fp as u64).wrapping_add(9488)) as *const u8, iota(0), 24);
			v103 = v100;
			break 'b11;
		} else {
			v103 = splat(0u32 as u32);
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v86 {
				v107 = splat(if v86 { u32::MAX } else { 0 });
				break 'b16;
			} else {
				if v73 {
					v117 = fla((cx.fp as u64).wrapping_add(9492), 24);
					v118 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v119 = ceq_r(v118, R([vdupq_n_u32(0); 1]));
					v107 = v119;
					break 'b16;
				} else {
					v107 = splat(if v73 { u32::MAX } else { 0 });
					break 'b16;
				}
			}
		} else {
			v107 = splat(if a2 { u32::MAX } else { 0 });
			break 'b16;
		}
	}
	'b21: {
		v108 = v107;
		v109 = and_r(v3, v108);
		v110 = bic_r(v3, v108);
		v111 = fla((cx.fp as u64).wrapping_add(11024), 24);
		v112 = ld_u32(((cx.fp as u64).wrapping_add(11024)) as *const u8, iota(0), 24);
		v113 = bsl_r(v110, splat(0u32 as u32), v112);
		if v73 {
			v124 = a2;
			break 'b21;
		} else {
			v124 = v73;
			break 'b21;
		}
	}
	'b24: {
		if v124 {
			v126 = fla((cx.fp as u64).wrapping_add(9492), 24);
			v127 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v128 = ceq_r(v127, R([vdupq_n_u32(0); 1]));
			v131 = v128;
			break 'b24;
		} else {
			v131 = splat(if v124 { u32::MAX } else { 0 });
			break 'b24;
		}
	}
	v133 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v134 = (v133 as u32);
	(v136, v137, v138, v139) = (v3, a6, splat(v19 as u32), splat(0u32 as u32));
	'l25: loop {
		'b30: {
			v140 = any(&v136);
			if v140 {
				v143 = clt_r(v137, v103);
				v144 = and_r(v136, v143);
				v145 = any(&v144);
				if v145 {
					'b35: {
						v148 = ib15cfaffce41f515(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v144, splat64(a0 as u64), v87, v137);
						v149 = cne_r(v148, splat(4294967295u32 as u32));
						v150 = v149;
						v151 = and_r(v144, v150);
						v152 = any(&v151);
						if v152 {
							v155 = fla((cx.fp as u64).wrapping_add(14336), 4);
							v156 = i33a27ff6d60b12c5(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v151, a0, a1, a2, v148, v155);
							v158 = bsl_r(v151, cne_r(v156, splat((0i64 as i32) as u32)), v149);
							v161 = v158;
							break 'b35;
						} else {
							v161 = v149;
							break 'b35;
						}
					}
					v162 = v161;
					v163 = and_r(v144, v162);
					v164 = bic_r(v144, v162);
					v166 = bsl_r(v164, splat(0u32 as u32), bsl_r(v163, splat(1u32 as u32), v138));
					v168 = bsl_r(v144, add_r(v139, v166), v139);
					if v145 {
						v171 = bsl_r(v144, add_r(v137, splat(a7 as u32)), v137);
						(v136, v137, v138, v139) = (v144, v171, v166, v168);
						continue 'l25;
					} else {
						(v174, v175, v176, v177, v178) = (v3, a6, splat(v19 as u32), splat(0u32 as u32), v168);
						break 'b30;
					}
				} else {
					(v174, v175, v176, v177, v178) = (v3, a6, splat(v19 as u32), splat(0u32 as u32), v139);
					break 'b30;
				}
			} else {
				(v174, v175, v176, v177, v178) = (v3, a6, splat(v19 as u32), splat(0u32 as u32), v139);
				break 'b30;
			}
		}
		'l30: loop {
			'b38: {
				v179 = any(&v174);
				if v179 {
					v191 = clt_r(v175, v113);
					v192 = and_r(v174, v191);
					v193 = any(&v192);
					if v193 {
						'b47: {
							v197 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v198 = fla((cx.fp as u64).wrapping_add(14336), 8);
							v199 = i5c1c96297d4a2df7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v192, splat64(a0 as u64), v93, splat64(v52 as u64), v197, v175, v198);
							v203 = ceq_r(v199, splat((0i64 as i32) as u32));
							v204 = and_r(v192, v203);
							v205 = bic_r(v192, v204);
							v206 = any(&v205);
							if v206 {
								'b51: {
									if v86 {
										v215 = bsl_r(v205, splat(1u32 as u32), v176);
										v219 = v215;
										break 'b51;
									} else {
										v217 = bsl_r(v205, splat(0u32 as u32), v176);
										v219 = v217;
										break 'b51;
									}
								}
								v221 = bsl_r(v205, add_r(v177, v219), v177);
								v222 = v131;
								v223 = and_r(v205, v222);
								v224 = any(&v223);
								if v224 {
									v227 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v229 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v230 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									v231 = idc5dd658ac611301(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v223, a0, v36, v227, v229, v230, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v134);
									v233 = bsl_r(v223, add_r(v178, v231), v178);
									(v211, v212, v213) = (v219, v221, v233);
									break 'b47;
								} else {
									(v211, v212, v213) = (v219, v221, v178);
									break 'b47;
								}
							} else {
								(v211, v212, v213) = (v176, v177, v178);
								break 'b47;
							}
						}
						if v193 {
							v237 = bsl_r(v192, add_r(v175, splat(a7 as u32)), v175);
							(v174, v175, v176, v177, v178) = (v192, v237, v211, v212, v213);
							continue 'l30;
						} else {
							(v181, v182) = (v213, v212);
							break 'b38;
						}
					} else {
						(v181, v182) = (v178, v177);
						break 'b38;
					}
				} else {
					(v181, v182) = (v178, v177);
					break 'b38;
				}
			}
			'b50: {
				v183 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v181, a6, a7, a8);
				v184 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v182, a6, a7, a8);
				v186 = ceq_r(a6, splat(0u32 as u32));
				v187 = and_r(v3, v186);
				v188 = any(&v187);
				if v188 {
					'b54: {
						v240 = a9.wrapping_add(0u64);
						if v73 {
							v251 = i0409a5a0feefe2a0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v187, a3, v183);
							v254 = v251;
							break 'b54;
						} else {
							v254 = 4294967295u32;
							break 'b54;
						}
					}
					'b62: {
						(((v240 as u64)) as *mut u32).write_unaligned(v254);
						v256 = a9.wrapping_add(4u64);
						if v86 {
							v258 = i0409a5a0feefe2a0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v187, a5, v184);
							v261 = v258;
							break 'b62;
						} else {
							v261 = 4294967295u32;
							break 'b62;
						}
					}
					(((v256 as u64)) as *mut u32).write_unaligned(v261);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			v245 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v246 = fla((cx.fp as u64).wrapping_add(14336), 4);
			v248 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			{ let i = words1(iota(0)); stj_u32(v3, splat(v248 as u32), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v264, v265, v266, v267, v268, v269, v270, v271, v272, v273) = (v3, splat(0u32 as u32), splat(v19 as u32), splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v32 as u64), splat(0u32 as u32), splat64(v32 as u64));
			'l55: loop {
				'b65: {
					v274 = any(&v264);
					if v274 {
						v277 = clt_r(v265, v103);
						v278 = and_r(v264, v277);
						v279 = any(&v278);
						if v279 {
							'b70: {
								v282 = add_r(v265, a6);
								v283 = fla((cx.fp as u64).wrapping_add(15872), 4);
								{ let i = words1(iota(0)); stj_u32(v278, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v286 = clt_r(v282, v103);
								v287 = and_r(v278, v286);
								v288 = bic_r(v278, v286);
								v289 = any(&v287);
								if v289 {
									v292 = ib15cfaffce41f515(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v287, splat64(a0 as u64), v87, v282);
									v293 = bsl_r(v287, v292, v266);
									v296 = v293;
									break 'b70;
								} else {
									v296 = v266;
									break 'b70;
								}
							}
							'b78: {
								v297 = bsl_r(v288, splat(4294967295u32 as u32), v296);
								v299 = cne_r(v297, splat(4294967295u32 as u32));
								v300 = and_r(v278, v299);
								v301 = bic_r(v278, v299);
								v302 = any(&v300);
								if v302 {
									v304 = i33a27ff6d60b12c5(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v300, a0, a1, a2, v297, v283);
									v305 = bsl_r(v300, v304, v267);
									v308 = v305;
									break 'b78;
								} else {
									v308 = v267;
									break 'b78;
								}
							}
							'b86: {
								v309 = bsl_r(v301, splat((0i64 as i32) as u32), v308);
								v310 = fla((cx.fp as u64).wrapping_add(16640), 8);
								v311 = cne_r(v309, splat((0i64 as i32) as u32));
								v312 = v311;
								v313 = and_r(v278, v312);
								v314 = bic_r(v278, v312);
								v316 = bsl_r(v314, splat(0u32 as u32), bsl_r(v313, splat(1u32 as u32), v268));
								v317 = fla((cx.fp as u64).wrapping_add(16896), 8);
								iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v278, v316, a6, a7, a8);
								v319 = fla((cx.fp as u64).wrapping_add(22016), 8);
								cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v278, 8);
								cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v278, 8);
								v322 = fla((cx.fp as u64).wrapping_add(17152), 8);
								v326 = and_r(v311, ceq_r(v309, splat(v134 as u32)));
								v327 = and_r(v278, v326);
								v328 = bic_r(v278, v326);
								v330 = bsl_r(v328, splat(0u32 as u32), bsl_r(v327, splat(1u32 as u32), v269));
								v331 = fla((cx.fp as u64).wrapping_add(17408), 8);
								iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v278, v330, a6, a7, a8);
								cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v278, 8);
								cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v278, 8);
								v337 = and_r(v311, splat(if ((v245 != 4294967295u32)) { u32::MAX } else { 0 }));
								v338 = and_r(v278, v337);
								v339 = any(&v338);
								if v339 {
									'b90: {
										if v339 {
											v375 = a1.wrapping_add(32u64);
											v376 = (((v375 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v376)) {
												(v346, v347) = (0u32, v271);
												'l95: loop {
													v348 = add_r(splat(v245 as u32), v270);
													v349 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
													v350 = add_r(v348, v349);
													v351 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
													v352 = ia3fbd6ecaffa9b28(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v338, a0, v351, v297);
													v353 = fla((cx.fp as u64).wrapping_add(25344), 80);
													idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v338, a0, v352);
													v355 = fla((cx.fp as u64).wrapping_add(37376), 80);
													cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v338, 80);
													v357 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v338, v353, v297, splat(v346 as u32));
													v358 = bsl_w(v338, v357, v347);
													ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v338, a3, v350, v346, v358);
													if v339 {
														v382 = v346.wrapping_add(1u32);
														if v339 {
															v385 = (((v375 as u64)) as *const u32).read_unaligned();
															if ((v382 < v385)) {
																(v346, v347) = (v382, v358);
																continue 'l95;
															} else {
																v361 = v358;
																break 'b90;
															}
														} else {
															v361 = v358;
															break 'b90;
														}
													} else {
														v361 = v358;
														break 'b90;
													}
												}
											} else {
												v361 = v271;
												break 'b90;
											}
										} else {
											v361 = v271;
											break 'b90;
										}
									}
									v362 = add_r(splat(v245 as u32), v270);
									v363 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
									v364 = add_r(v362, v363);
									v366 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v367 = mul_r(splat(4u32 as u32), v364);
									{ let i = words1(v367); stj_u32(v338, v309, |j| ((0u64.wrapping_add((v366 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i16fabf052fae028b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v338, a3, v364, v309);
									v343 = v361;
									break 'b86;
								} else {
									v343 = v271;
									break 'b86;
								}
							}
							'b96: {
								v344 = any(&v327);
								if v344 {
									v391 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
									v392 = add_r(v272, v391);
									v393 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
									v395 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v396 = ia3fbd6ecaffa9b28(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v327, a0, v393, v297);
									v397 = fla((cx.fp as u64).wrapping_add(25344), 80);
									idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v327, a0, v396);
									v399 = fla((cx.fp as u64).wrapping_add(37376), 80);
									cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v327, 80);
									v401 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v327, v397, v297, splat(v395 as u32));
									v402 = bsl_w(v327, v401, v273);
									v404 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v392));
									{ let i = words1(v404); stj_u64(v327, v402, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v410 = v402;
									break 'b96;
								} else {
									v410 = v273;
									break 'b96;
								}
							}
							v411 = fla((cx.fp as u64).wrapping_add(16644), 8);
							v412 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
							v414 = bsl_r(v278, add_r(v270, v412), v270);
							v415 = fla((cx.fp as u64).wrapping_add(17156), 8);
							v416 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
							v418 = bsl_r(v278, add_r(v272, v416), v272);
							if v279 {
								v421 = bsl_r(v278, add_r(v265, splat(a7 as u32)), v265);
								(v264, v265, v266, v267, v268, v269, v270, v271, v272, v273) = (v278, v421, v297, v309, v316, v330, v414, v343, v418, v410);
								continue 'l55;
							} else {
								(v424, v425, v426, v427, v428, v429, v430, v431, v432, v433) = (v3, splat(0u32 as u32), splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v35 as u64), v414, v418);
								break 'b65;
							}
						} else {
							(v424, v425, v426, v427, v428, v429, v430, v431, v432, v433) = (v3, splat(0u32 as u32), splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v35 as u64), v270, v272);
							break 'b65;
						}
					} else {
						(v424, v425, v426, v427, v428, v429, v430, v431, v432, v433) = (v3, splat(0u32 as u32), splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v35 as u64), v270, v272);
						break 'b65;
					}
				}
				'l65: loop {
					'b73: {
						v434 = any(&v424);
						if v434 {
							v442 = clt_r(v425, v113);
							v443 = and_r(v424, v442);
							v444 = any(&v443);
							if v444 {
								'b79: {
									v447 = fla((cx.fp as u64).wrapping_add(15616), 8);
									{ let i = words1(iota(0)); stj_u64(v443, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v449 = fla((cx.fp as u64).wrapping_add(15872), 4);
									v451 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v453 = i5c1c96297d4a2df7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v443, splat64(a0 as u64), v93, splat64(v52 as u64), v451, add_r(v425, a6), v447);
									{ let i = words1(iota(0)); stj_u32(v443, v453, |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v455 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
									v456 = ceq_r(v455, splat((1i64 as i32) as u32));
									v458 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v459 = (v458 != 0u32);
									v460 = and_r(v456, splat(1));
									v463 = cne_r(v460, splat(((v459 as i32)) as u32));
									v464 = and_r(v443, v463);
									v465 = bic_r(v443, v463);
									v467 = bsl_r(v465, splat((-1i64 as i32) as u32), bsl_r(v464, splat((1i64 as i32) as u32), v426));
									v468 = v467;
									v469 = v131;
									v470 = and_r(v443, v469);
									v471 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
									v474 = and_r(v131, cne_r(v471, splat((0i64 as i32) as u32)));
									v475 = and_r(v443, v474);
									v476 = bic_r(v443, v474);
									v477 = any(&v475);
									if v477 {
										v481 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v483 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v484 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										v486 = id435ef9f14c1daa5(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v475, a0, v36, v481, v483, v484, v468, 0u64, 0u32, 0u64, 0u32, v134);
										v487 = bsl_r(v475, v486, v427);
										v490 = v487;
										break 'b79;
									} else {
										v490 = v427;
										break 'b79;
									}
								}
								'b87: {
									v491 = bsl_r(v476, splat(0u32 as u32), v490);
									v492 = v491;
									v493 = fla((cx.fp as u64).wrapping_add(16640), 8);
									if v86 {
										v495 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
										v497 = bsl_r(v443, cne_r(v495, splat((0i64 as i32) as u32)), splat(if v86 { u32::MAX } else { 0 }));
										v500 = v497;
										break 'b87;
									} else {
										v500 = splat(if v86 { u32::MAX } else { 0 });
										break 'b87;
									}
								}
								'b97: {
									v501 = v500;
									v502 = and_r(v443, v501);
									v503 = bic_r(v443, v501);
									v505 = bsl_r(v503, splat(0u32 as u32), bsl_r(v502, splat(1u32 as u32), v428));
									v506 = fla((cx.fp as u64).wrapping_add(16896), 8);
									iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v443, v505, a6, a7, a8);
									v508 = fla((cx.fp as u64).wrapping_add(22016), 8);
									cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v443, 8);
									cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v443, 8);
									v511 = fla((cx.fp as u64).wrapping_add(17152), 8);
									v512 = v492;
									v513 = fla((cx.fp as u64).wrapping_add(17408), 8);
									iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v443, v512, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v443, 8);
									cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v443, 8);
									v517 = fla((cx.fp as u64).wrapping_add(17664), 8);
									v518 = v468;
									v521 = ceq_r(v518, splat(v134 as u32));
									v522 = and_r(v443, v521);
									v523 = bic_r(v443, v521);
									v525 = bsl_r(v523, splat(0u32 as u32), bsl_r(v522, v512, v429));
									v526 = fla((cx.fp as u64).wrapping_add(17920), 8);
									iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v443, v525, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(22016), &v443, 8);
									cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(17920), &v443, 8);
									if v86 {
										v531 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
										v533 = bsl_r(v443, cne_r(v531, splat((0i64 as i32) as u32)), splat(if v86 { u32::MAX } else { 0 }));
										v536 = v533;
										break 'b97;
									} else {
										v536 = splat(if v86 { u32::MAX } else { 0 });
										break 'b97;
									}
								}
								'b106: {
									v537 = v536;
									v538 = and_r(v443, v537);
									v539 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(16 * r))));
									v542 = and_r(v536, cne_r(v539, splat(4294967295u32 as u32)));
									v543 = and_r(v443, v542);
									v544 = any(&v543);
									if v544 {
										v546 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(16 * r))));
										v547 = add_r(v546, v430);
										v548 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v549 = add_r(v547, v548);
										v550 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v543, a5, v549, 0u32, v550);
										v552 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(16 * r))));
										v553 = add_r(v552, v430);
										v554 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v555 = add_r(v553, v554);
										v556 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
										v558 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v559 = mul_r(splat(4u32 as u32), v555);
										{ let i = words1(v559); stj_u32(v543, v556, |j| ((0u64.wrapping_add((v558 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i16fabf052fae028b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v543, a5, v555, v556);
										break 'b106;
									} else {
										break 'b106;
									}
								}
								'b113: {
									v569 = cne_r(v512, splat(0u32 as u32));
									v570 = and_r(v443, v569);
									v571 = any(&v570);
									if v571 {
										'b114: {
											v574 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v576 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v577 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
											if ((v245 != 4294967295u32)) {
												v595 = bsl_w(v570, splat64(a3 as u64), v431);
												v599 = v595;
												break 'b114;
											} else {
												v597 = bsl_w(v570, splat64(0u64 as u64), v431);
												v599 = v597;
												break 'b114;
											}
										}
										v600 = add_r(splat(v245 as u32), v432);
										v601 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
										v602 = add_r(v600, v601);
										v603 = ld_u32(((cx.fp as u64).wrapping_add(17664)) as *const u8, iota(0), 8);
										v604 = add_r(v433, v603);
										v605 = (l64(v599)[first(&v570) & 15] as u64);
										v606 = i33f4b781620128b2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v570, a0, v36, v574, v576, v577, v518, v605, v602, a4, v604, v134);
										v581 = v599;
										break 'b113;
									} else {
										v581 = v431;
										break 'b113;
									}
								}
								v582 = fla((cx.fp as u64).wrapping_add(16644), 8);
								v583 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
								v585 = bsl_r(v443, add_r(v430, v583), v430);
								v586 = fla((cx.fp as u64).wrapping_add(17156), 8);
								v587 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
								v589 = bsl_r(v443, add_r(v432, v587), v432);
								v590 = fla((cx.fp as u64).wrapping_add(17668), 8);
								v591 = ld_u32(((cx.fp as u64).wrapping_add(17668)) as *const u8, iota(0), 8);
								v593 = bsl_r(v443, add_r(v433, v591), v433);
								if v444 {
									v609 = bsl_r(v443, add_r(v425, splat(a7 as u32)), v425);
									(v424, v425, v426, v427, v428, v429, v430, v431, v432, v433) = (v443, v609, v467, v491, v505, v525, v585, v581, v589, v593);
									continue 'l65;
								} else {
									v436 = v593;
									break 'b73;
								}
							} else {
								v436 = v433;
								break 'b73;
							}
						} else {
							v436 = v433;
							break 'b73;
						}
					}
					v438 = (words1(v436)[first(&v3) & 15] as u32);
					v439 = id1fbcd43484ba5e2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a4, v438, a6, a7, a8);
					return ;
				}
			}
		}
	}
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iecf949d6e92f06d2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i7d4039b990d99136(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = icba5d604087ff610(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `merge_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied00a8c707d601a7(cx: Cx) {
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
	i084fc83e42a6c0eb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_xpasses_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied05e11e5f45cd9a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v46: u32;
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
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v93: u32;
	let mut v94: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: u32;
	let mut v100: bool;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v103: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v122: u64;
	let mut v125: u64;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v134: R<1>;
	let mut v158: u32;
	let mut v142: u64;
	let mut v143: u32;
	let mut v149: u32;
	let mut v150: R<1>;
	let mut v154: R<1>;
	let mut v152: R<1>;
	let mut v155: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v36 = 0u32;
	v44 = false;
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v5, v59);
	v61 = bic_r(v5, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if v62 {
				if ((0u32 < v46)) {
					(v66, v67, v68, v69) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l8: loop {
						'b13: {
							v75 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v76 = a4.wrapping_add(v75);
							v77 = a5.wrapping_add(v75);
							v81 = v76.wrapping_add((((32u32.wrapping_add(v47) as u64)).wrapping_mul(4u64)));
							v82 = (((v81 as u64)) as *const u32).read_unaligned();
							v83 = (v82 == 0u32);
							if v83 {
								(v105, v106) = (splat(if v83 { u32::MAX } else { 0 }), v67);
								break 'b13;
							} else {
								v93 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v94 = (v93 != 0u32);
								v95 = splat(if v94 { u32::MAX } else { 0 });
								v96 = bic_r(v61, v95);
								v98 = (((base_on(&v96, (v77.wrapping_add(364u64) as u64)) as u64)) as *const u32).read_unaligned();
								v100 = (v94 | ((v98 != 0u32)));
								v101 = bsl_r(v61, splat(if v100 { u32::MAX } else { 0 }), v67);
								v102 = v100;
								v103 = bsl_r(v61, splat(if v102 { u32::MAX } else { 0 }), splat(if v83 { u32::MAX } else { 0 }));
								(v105, v106) = (v103, v101);
								break 'b13;
							}
						}
						'b16: {
							v107 = v105;
							v108 = and_r(v61, v107);
							v109 = any(&v108);
							if v109 {
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v108, v76, a3, 0u32);
								v114 = v108;
								break 'b16;
							} else {
								v114 = v35;
								break 'b16;
							}
						}
						'b21: {
							v115 = bic_r(v61, v114);
							v116 = bic_r(v115, v60);
							v117 = any(&v116);
							if v117 {
								'b22: {
									v122 = a1.wrapping_add((((v66.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
									v125 = a2.wrapping_add(((v66.wrapping_mul(v51) as u64)));
									v126 = i7c5d874286188803(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v116, v52, v122, v125, a3, v76, v77);
									if v126 {
										v132 = bsl_r(v116, splat(1u32 as u32), v68);
										v136 = v132;
										break 'b22;
									} else {
										v134 = bsl_r(v116, splat(0u32 as u32), v68);
										v136 = v134;
										break 'b22;
									}
								}
								'b29: {
									(((v81 as u64)) as *mut u32).write_unaligned((words1(v136)[last(&v116)] as u32));
									if v126 {
										v142 = v76.wrapping_add((((160u32.wrapping_add(v47) as u64)).wrapping_mul(4u64)));
										v143 = (((v142 as u64)) as *const u32).read_unaligned();
										(((v142 as u64)) as *mut u32).write_unaligned(v143.wrapping_add(1u32));
										break 'b29;
									} else {
										break 'b29;
									}
								}
								'b34: {
									if v126 {
										v149 = ib031014ef84eebf6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v116, v52, v122, v125, a3, v76, v77);
										v150 = bsl_r(v116, splat(v149 as u32), v69);
										v154 = v150;
										break 'b34;
									} else {
										v152 = bsl_r(v116, splat(0u32 as u32), v69);
										v154 = v152;
										break 'b34;
									}
								}
								v155 = (words1(v154)[first(&v116) & 15] as u32);
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v116, v76, a3, v155);
								(v129, v130) = (v136, v154);
								break 'b21;
							} else {
								(v129, v130) = (v68, v69);
								break 'b21;
							}
						}
						if v62 {
							v158 = v66.wrapping_add(1u32);
							if v62 {
								if ((v158 < v46)) {
									(v66, v67, v68, v69) = (v158, v106, v129, v130);
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v62 {
			i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `consolidate_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedce89a435a9cbe0(cx: Cx) {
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
	i29d3bd5fbb65f9ba(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `layer_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee0eee397814bbec(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v3: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v12: i64;
	let mut v14: R<1>;
	let mut v20: R<2>;
	v3 = k;
	v8 = lda_u64(a0, v3);
	v9 = lda_u64(a0, v3);
	v12 = (((112u32 & ((!7u32)))) as i64);
	v14 = lda_u32(add64(v9, splat64(112u64 as u64)), v3);
	v20 = add64(v8, cat_w((lo::<1, 2>(add64(splat64(v12 as u64), mul64(sx64(v14), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
	return add64(v20, splat64(((a1.wrapping_mul(120u32) as u64)) as u64));
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee3670c58a7d5a01(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v67: R<2>;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = lda_u64(add64(splat64(a0 as u64), a1), v1);
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = lda_u32(add64(splat64(a0 as u64), a1), v1);
				v25 = cat_w(v24, R([vdupq_n_u32(0); 1]));
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = lda_u16(add64(splat64(a0 as u64), a1), v1);
					v32 = cat_w(v31, R([vdupq_n_u32(0); 1]));
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = lda_u8(add64(splat64(a0 as u64), a1), v1);
						v39 = cat_w(v38, R([vdupq_n_u32(0); 1]));
						v20 = v39;
						break 'b3;
					} else {
						v42 = add64(splat64(a0 as u64), a1);
						v46 = lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
						v48 = sub64(v42, cat_w(v46, R([vdupq_n_u32(0); 1])));
						v49 = mul_r(v46, splat(8u32 as u32));
						v50 = lda_u64(v48, v1);
						v52 = shrv64(v50, and_r(lo::<1, 2>(cat_w(v49, R([vdupq_n_u32(0); 1]))), splat(63)));
						v53 = cne_r(v49, splat(0u32 as u32));
						v58 = and_r(v53, cgt_r(add_r(v49, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
						v59 = and_r(v1, v58);
						v60 = bic_r(v1, v58);
						v62 = lda_u64(add64(v48, splat64(8u64 as u64)), v59);
						v67 = bsl_w(v60, v52, orr_r(v52, shlv64(v62, and_r(lo::<1, 2>(cat_w(sub_r(splat(64u32 as u32), v49), R([vdupq_n_u32(0); 1]))), splat(63)))));
						v20 = v67;
						break 'b3;
					}
				}
			}
		}
	}
	return v20;
}

/// `packed_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieeb00c861d35f030(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v25: R<2>;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: i64;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v5 = k;
		v10 = ibb6003859fa024e9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = ie30541e962af6413(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10, a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = ibb6003859fa024e9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, 0u32);
			v18 = ie30541e962af6413(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v17, a1);
			v20 = ic2776bae7043fc29(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(8u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = ic2776bae7043fc29(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(72u64), a1);
				v31 = (v22 as i64);
				v35 = add64(v30, and_r(v18, splat64((((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))) as u64)));
				v38 = add64(v20, sar64(v18, (v31 as u32) % 64));
				v39 = (v22 as u64);
				v40 = shl64(v38, (v39 as u32) % 64);
				v43 = orr_r(v40, v35);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `rr_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieeb4541208101f04(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v7: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v26: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v7 = 0u32;
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(32u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = iecf949d6e92f06d2(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v12, v13, v14, a1);
	(v17, v18, v19, v20, v21) = (v0, v15, splat(v7 as u32), splat(v7 as u32), v4);
	'l1: loop {
		'b6: {
			v22 = any(&v17);
			if v22 {
				v30 = cne_r(v18, splat(4294967295u32 as u32));
				v31 = and_r(v17, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i09a90d647c5fc356(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v31, a0, v18);
					v39 = bsl_r(v31, R(core::array::from_fn(|r| vshlq_u32(and_r(v35, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v19);
					v41 = ceq_r(v39, splat(a2 as u32));
					v42 = and_r(v31, v41);
					v43 = bsl_r(v42, v18, v20);
					v44 = orr_r(v21, v42);
					v45 = bic_r(v31, v44);
					v46 = any(&v45);
					if v46 {
						v49 = i2154cee49b364571(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v45, a0, a1, v18);
						v50 = bsl_r(v45, v49, v18);
						(v17, v18, v19, v20, v21) = (v45, v50, v39, v43, v44);
						continue 'l1;
					} else {
						(v24, v25) = (v44, v43);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v0, v24);
		return bsl_r(v26, splat(4294967295u32 as u32), v25);
	}
}

/// `consolidate_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief31a07b31b50fc8(cx: Cx) {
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
	i4bfcdfd8c9364fca(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_encruns_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief666f42e52e8595(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v56: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v62: u32;
	'b3: {
		v3 = k;
		v10 = (cx.fp as u64).wrapping_add(7424);
		v11 = (cx.fp as u64).wrapping_add(14080);
		i422977d21a9dceb0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
		v13 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		core::ptr::copy((v11 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v16 = (cx.fp as u64).wrapping_add(20736);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(7628);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(22784);
		i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v19, v21);
		v24 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(25088);
		v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v32 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v31);
		v33 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v16 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v38 = (cx.fp as u64).wrapping_add(28416);
		i418f871f84ca4c3b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v32, v10, v37);
		v40 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v40 as u64) as *const u8, (v38 as u64) as *mut u8, 104);
		core::ptr::copy((v38 as u64) as *const u8, (v29 as u64) as *mut u8, 104);
		core::ptr::copy((v16 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v44 = (((v33 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v50 = (cx.fp as u64).wrapping_add(25168);
				v51 = (((v50 as u64)) as *const u32).read_unaligned();
				v52 = (cx.fp as u64).wrapping_add(25176);
				v53 = (((v52 as u64)) as *const u32).read_unaligned();
				if ((v53 > 1u32)) {
					v58 = (((v52 as u64)) as *const u32).read_unaligned();
					v61 = v58;
					break 'b6;
				} else {
					v61 = 1u32;
					break 'b6;
				}
			}
			v62 = v51.wrapping_mul(v61);
			v56 = v62;
			break 'b3;
		}
	}
	return v56;
}

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief814ff520c789c3(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: u32) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: i64;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 1]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), v13);
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<1, 2>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	{ let i = words1(a1); stj_u32(v0, v29, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v31 = add_r(a1, splat(4u32 as u32));
	{ let i = words1(v31); stj_u32(v0, a3, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `order_passes_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iefa0944b3a184e29(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v46: u32;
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
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v93: u32;
	let mut v94: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: u32;
	let mut v100: bool;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v103: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v122: u64;
	let mut v125: u64;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v134: R<1>;
	let mut v158: u32;
	let mut v142: u64;
	let mut v143: u32;
	let mut v149: u32;
	let mut v150: R<1>;
	let mut v154: R<1>;
	let mut v152: R<1>;
	let mut v155: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v36 = 0u32;
	v44 = false;
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v5, v59);
	v61 = bic_r(v5, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if v62 {
				if ((0u32 < v46)) {
					(v66, v67, v68, v69) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l8: loop {
						'b13: {
							v75 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v76 = a4.wrapping_add(v75);
							v77 = a5.wrapping_add(v75);
							v81 = v76.wrapping_add((((32u32.wrapping_add(v47) as u64)).wrapping_mul(4u64)));
							v82 = (((v81 as u64)) as *const u32).read_unaligned();
							v83 = (v82 == 0u32);
							if v83 {
								(v105, v106) = (splat(if v83 { u32::MAX } else { 0 }), v67);
								break 'b13;
							} else {
								v93 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v94 = (v93 != 0u32);
								v95 = splat(if v94 { u32::MAX } else { 0 });
								v96 = bic_r(v61, v95);
								v98 = (((base_on(&v96, (v77.wrapping_add(364u64) as u64)) as u64)) as *const u32).read_unaligned();
								v100 = (v94 | ((v98 != 0u32)));
								v101 = bsl_r(v61, splat(if v100 { u32::MAX } else { 0 }), v67);
								v102 = v100;
								v103 = bsl_r(v61, splat(if v102 { u32::MAX } else { 0 }), splat(if v83 { u32::MAX } else { 0 }));
								(v105, v106) = (v103, v101);
								break 'b13;
							}
						}
						'b16: {
							v107 = v105;
							v108 = and_r(v61, v107);
							v109 = any(&v108);
							if v109 {
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v108, v76, a3, 0u32);
								v114 = v108;
								break 'b16;
							} else {
								v114 = v35;
								break 'b16;
							}
						}
						'b21: {
							v115 = bic_r(v61, v114);
							v116 = bic_r(v115, v60);
							v117 = any(&v116);
							if v117 {
								'b22: {
									v122 = a1.wrapping_add((((v66.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
									v125 = a2.wrapping_add(((v66.wrapping_mul(v51) as u64)));
									v126 = id08d75b59e0ec20f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v116, v52, v122, v125, a3, v76, v77);
									if v126 {
										v132 = bsl_r(v116, splat(1u32 as u32), v68);
										v136 = v132;
										break 'b22;
									} else {
										v134 = bsl_r(v116, splat(0u32 as u32), v68);
										v136 = v134;
										break 'b22;
									}
								}
								'b29: {
									(((v81 as u64)) as *mut u32).write_unaligned((words1(v136)[last(&v116)] as u32));
									if v126 {
										v142 = v76.wrapping_add((((160u32.wrapping_add(v47) as u64)).wrapping_mul(4u64)));
										v143 = (((v142 as u64)) as *const u32).read_unaligned();
										(((v142 as u64)) as *mut u32).write_unaligned(v143.wrapping_add(1u32));
										break 'b29;
									} else {
										break 'b29;
									}
								}
								'b34: {
									if v126 {
										v149 = i92e56b2355e33c49(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v116, v52, v122, v125, a3, v76, v77);
										v150 = bsl_r(v116, splat(v149 as u32), v69);
										v154 = v150;
										break 'b34;
									} else {
										v152 = bsl_r(v116, splat(0u32 as u32), v69);
										v154 = v152;
										break 'b34;
									}
								}
								v155 = (words1(v154)[first(&v116) & 15] as u32);
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v116, v76, a3, v155);
								(v129, v130) = (v136, v154);
								break 'b21;
							} else {
								(v129, v130) = (v68, v69);
								break 'b21;
							}
						}
						if v62 {
							v158 = v66.wrapping_add(1u32);
							if v62 {
								if ((v158 < v46)) {
									(v66, v67, v68, v69) = (v158, v106, v129, v130);
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v62 {
			i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `phase_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if02de8e6a441e33a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: u32, a4: R<1>, a5: u32, a6: u64) {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v30: i32;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v47: u32;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v105: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v191: bool;
	let mut v229: u32;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v215: u64;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v221: u32;
	let mut v222: R<1>;
	let mut v226: R<1>;
	v3 = k;
	v13 = 0u32;
	v30 = 0i32;
	v31 = lda_u64(a1, v3);
	v33 = lda_u32(add64(a1, splat64(28u64 as u64)), v3);
	v34 = 4u32.wrapping_mul(a3);
	v38 = lda_u32(add64(v31, cat_w(add_r(v33, splat(v34 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v39 = lda_u64(a1, v3);
	v41 = lda_u32(add64(a1, splat64(32u64 as u64)), v3);
	v45 = lda_u32(add64(v39, cat_w(add_r(v41, splat(v34 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (0u32, splat(v30 as u32), splat(v13 as u32), splat(v13 as u32), v38, v45, splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32));
	'l1: loop {
		'b6: {
			v60 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v47) as u32), a4);
			v62 = clt_r(add_r(splat(v47 as u32), a4), splat(64u32 as u32));
			v63 = v62;
			v64 = and_r(v3, v63);
			v66 = lda_u32(add64(a0, splat64(204u64 as u64)), v64);
			v69 = and_r(v62, clt_r(v60, v66));
			v70 = and_r(v3, v69);
			v71 = bic_r(v3, v69);
			v72 = lda_u64(a1, v70);
			v74 = lda_u32(add64(a1, splat64(24u64 as u64)), v70);
			v75 = mul_r(splat(4u32 as u32), v60);
			v79 = lda_u32(add64(v72, cat_w(add_r(v74, v75), R([vdupq_n_u32(0); 1]))), v70);
			v81 = bsl_r(v71, splat((0i64 as i32) as u32), bsl_r(v70, v79, v48));
			v82 = fla((cx.fp as u64).wrapping_add(11264), 8);
			v84 = cne_r(v81, splat((0i64 as i32) as u32));
			v85 = and_r(v3, v84);
			v86 = bic_r(v3, v84);
			v88 = bsl_r(v86, splat(0u32 as u32), bsl_r(v85, splat(1u32 as u32), v49));
			v89 = fla((cx.fp as u64).wrapping_add(11520), 8);
			iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v88, a4, a5, a6);
			v91 = fla((cx.fp as u64).wrapping_add(17408), 8);
			cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(11264), (cx.fp as u64).wrapping_add(11520), &v3, 8);
			v94 = fla((cx.fp as u64).wrapping_add(11776), 8);
			v95 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v81.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
			v96 = v95;
			v97 = and_r(v3, v96);
			v98 = bic_r(v3, v96);
			v100 = bsl_r(v98, splat(0u32 as u32), bsl_r(v97, splat(1u32 as u32), v50));
			v101 = fla((cx.fp as u64).wrapping_add(12032), 8);
			iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v100, a4, a5, a6);
			cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(12032), &v3, 8);
			v105 = any(&v85);
			if v105 {
				'b7: {
					v107 = ld_u32(((cx.fp as u64).wrapping_add(11264)) as *const u8, iota(0), 8);
					v108 = add_r(v51, v107);
					v109 = ld_u32(((cx.fp as u64).wrapping_add(11776)) as *const u8, iota(0), 8);
					v110 = add_r(v52, v109);
					v111 = lda_u64(a1, v85);
					v112 = lda_u64(a1, v85);
					v114 = lda_u32(add64(a1, splat64(16u64 as u64)), v85);
					v116 = lda_u32(add64(a1, splat64(20u64 as u64)), v85);
					v118 = lda_u32(add64(v112, splat64(16u64 as u64)), v85);
					v120 = cne_r(v118, splat(0u32 as u32));
					v121 = and_r(v85, v120);
					v122 = bic_r(v85, v120);
					v124 = bsl_r(v122, v114, bsl_r(v121, v116, v53));
					v125 = bsl_r(v85, v124, v54);
					v129 = lda_u32(add64(v111, cat_w(add_r(v125, v75), R([vdupq_n_u32(0); 1]))), v85);
					v130 = lda_u64(a1, v85);
					v132 = lda_u32(add64(a1, splat64(36u64 as u64)), v85);
					v133 = mul_r(splat(4u32 as u32), v108);
					sta_u32(add64(v130, cat_w(add_r(v132, v133), R([vdupq_n_u32(0); 1]))), v85, v129);
					v138 = lda_u64(a1, v85);
					v140 = lda_u32(add64(a1, splat64(40u64 as u64)), v85);
					v143 = add64(v138, cat_w(add_r(v140, v133), R([vdupq_n_u32(0); 1])));
					v144 = and_r(v85, v96);
					v145 = bic_r(v85, v96);
					v147 = bsl_r(v145, splat(4294967295u32 as u32), bsl_r(v144, splat(1u32 as u32), v55));
					sta_u32(v143, v85, v147);
					v149 = lda_u64(a1, v85);
					v151 = lda_u32(add64(a1, splat64(48u64 as u64)), v85);
					sta_u32(add64(v149, cat_w(add_r(v151, v133), R([vdupq_n_u32(0); 1]))), v85, v110);
					v156 = add64(a0, splat64(184u64 as u64));
					v157 = lda_u64(v156, v144);
					v159 = lda_u32(add64(v157, splat64(12u64 as u64)), v144);
					v162 = and_r(v95, cne_r(v159, splat(0u32 as u32)));
					v163 = and_r(v85, v162);
					v164 = bic_r(v85, v162);
					v165 = any(&v163);
					if v165 {
						v181 = lda_u64(a1, v163);
						v183 = lda_u32(add64(a1, splat64(60u64 as u64)), v163);
						sta_u32(add64(v181, cat_w(add_r(v183, mul_r(splat(4u32 as u32), v110)), R([vdupq_n_u32(0); 1]))), v163, v129);
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v191 = any(&v164);
				if v191 {
					v193 = and_r(v164, v96);
					v194 = any(&v193);
					if v194 {
						v197 = lda_u64(v156, v193);
						v199 = lda_u32(add64(v197, splat64(0u64 as u64)), v193);
						v200 = bsl_r(v193, v199, v56);
						(v203, v204, v205) = (v193, splat(0u32 as u32), v57);
						'l18: loop {
							v206 = any(&v203);
							if v206 {
								v209 = clt_r(v204, v200);
								v210 = and_r(v203, v209);
								v211 = any(&v210);
								if v211 {
									v215 = (((a2.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
									v217 = bsl_r(v210, splat(((v215 as u32)) as u32), v205);
									v218 = icabddef1de350869(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v210, a0, v129, v204);
									v219 = add_r(v217, splat(40u32 as u32));
									v220 = v218;
									v221 = (words1(v204)[first(&v210) & 15] as u32);
									v222 = i9bad41e48e8d9ba8(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v210, a2, v219, v110, v221, v220);
									if v211 {
										v226 = bsl_r(v210, add_r(v204, splat(1u32 as u32)), v204);
										(v203, v204, v205) = (v210, v226, v217);
										continue 'l18;
									} else {
										(v168, v169, v170, v171, v172) = (v124, v125, v147, v200, v217);
										break 'b6;
									}
								} else {
									(v168, v169, v170, v171, v172) = (v124, v125, v147, v200, v205);
									break 'b6;
								}
							} else {
								(v168, v169, v170, v171, v172) = (v124, v125, v147, v200, v205);
								break 'b6;
							}
						}
					} else {
						(v168, v169, v170, v171, v172) = (v124, v125, v147, v56, v57);
						break 'b6;
					}
				} else {
					(v168, v169, v170, v171, v172) = (v124, v125, v147, v56, v57);
					break 'b6;
				}
			} else {
				(v168, v169, v170, v171, v172) = (v53, v54, v55, v56, v57);
				break 'b6;
			}
		}
		v173 = fla((cx.fp as u64).wrapping_add(11268), 8);
		v174 = ld_u32(((cx.fp as u64).wrapping_add(11268)) as *const u8, iota(0), 8);
		v175 = add_r(v51, v174);
		v176 = fla((cx.fp as u64).wrapping_add(11780), 8);
		v177 = ld_u32(((cx.fp as u64).wrapping_add(11780)) as *const u8, iota(0), 8);
		v178 = add_r(v52, v177);
		v179 = any(&v3);
		if v179 {
			v229 = v47.wrapping_add(a5);
			if v179 {
				if ((v229 < 64u32)) {
					(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v229, v81, v88, v100, v175, v178, v168, v169, v170, v171, v172);
					continue 'l1;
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

/// `ix_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if049e1b0fd98f8d0(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v14: R<2>;
	let mut v17: R<1>;
	let mut v21: R<1>;
	v2 = k;
	v10 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v11 = add_r(v10, splat(112u32 as u32));
	v14 = cat_w(and_r(v11, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v11), 1);
	v21 = lo::<1, 2>(add64(v14, mul64(sx64(v17), splat64((8i64 as i64) as u64))));
	return add_r(v21, mul_r(a2, splat(120u32 as u32)));
}

/// `runs_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if04dad1af271f43a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v21: R<1>;
	let mut v26: R<2>;
	let mut v36: R<2>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v21 = mul_r(splat(8u32 as u32), a1);
			v26 = ld_u64((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v21), 1);
			v36 = v26;
			break 'b3;
		} else {
			v28 = mul_r(splat(4u32 as u32), a1);
			v33 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
			v34 = sx64(v33);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `phase_scan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if06cd6be76f4b0f2(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: u64) {
	let mut v2: R<1>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	v2 = k;
	v13 = lda_u64(a0, v2);
	v14 = add64(a0, splat64(28u64 as u64));
	v15 = lda_u32(v14, v2);
	v16 = add64(a0, splat64(12u64 as u64));
	v17 = lda_u32(v16, v2);
	v18 = (l64(v13)[first(&v2) & 15] as u64);
	v19 = (words1(v15)[first(&v2) & 15] as u32);
	v20 = (words1(v17)[first(&v2) & 15] as u32);
	v21 = i3008d8c3fe0c1360(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, v18, v19, v20, a1, a2, a3);
	v22 = lda_u64(a0, v2);
	v23 = add64(a0, splat64(32u64 as u64));
	v24 = lda_u32(v23, v2);
	v25 = lda_u32(v16, v2);
	v26 = (l64(v22)[first(&v2) & 15] as u64);
	v27 = (words1(v24)[first(&v2) & 15] as u32);
	v28 = (words1(v25)[first(&v2) & 15] as u32);
	v29 = i3008d8c3fe0c1360(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, v26, v27, v28, a1, a2, a3);
	v31 = cne_r(a1, splat(0u32 as u32));
	v32 = and_r(v2, v31);
	v33 = bic_r(v2, v32);
	v34 = any(&v33);
	if v34 {
		v36 = lda_u64(a0, v33);
		v37 = lda_u32(v14, v33);
		v38 = lda_u32(v16, v33);
		sta_u32(add64(v36, cat_w(add_r(v37, mul_r(splat(4u32 as u32), v38)), R([vdupq_n_u32(0); 1]))), v33, v21);
		v44 = lda_u64(a0, v33);
		v45 = lda_u32(v23, v33);
		v46 = lda_u32(v16, v33);
		sta_u32(add64(v44, cat_w(add_r(v45, mul_r(splat(4u32 as u32), v46)), R([vdupq_n_u32(0); 1]))), v33, v29);
		v52 = lda_u64(a0, v33);
		sta_u32(add64(v52, splat64(0u64 as u64)), v33, v21);
		v55 = lda_u64(a0, v33);
		sta_u32(add64(v55, splat64(4u64 as u64)), v33, v29);
		v58 = lda_u64(a0, v33);
		v60 = lda_u32(add64(a0, splat64(48u64 as u64)), v33);
		sta_u32(add64(v58, cat_w(add_r(v60, mul_r(splat(4u32 as u32), v21)), R([vdupq_n_u32(0); 1]))), v33, v29);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_stats_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if092eb1e79ce7ba7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v59: u32;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v57: u32;
	'b3: {
		v2 = k;
		v8 = (cx.fp as u64).wrapping_add(7424);
		v9 = (cx.fp as u64).wrapping_add(14080);
		i422977d21a9dceb0(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, a1, a2, true);
		v11 = (cx.fp as u64).wrapping_add(54272);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
		v14 = (cx.fp as u64).wrapping_add(20736);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, v16);
		v18 = (cx.fp as u64).wrapping_add(7628);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(22784);
		i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v17, v19);
		v22 = (cx.fp as u64).wrapping_add(37888);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v14 as u64) as *mut u8, 64);
		v25 = (((v15 as u64)) as *const u32).read_unaligned();
		v26 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(34816);
		core::ptr::copy((v14 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v59 = 0u32;
			break 'b3;
		} else {
			v35 = (cx.fp as u64).wrapping_add(25088);
			ie6ced5f89744d6ed(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v8, v26);
			v37 = (cx.fp as u64).wrapping_add(58880);
			core::ptr::copy((v37 as u64) as *const u8, (v35 as u64) as *mut u8, 280);
			v39 = (cx.fp as u64).wrapping_add(34816);
			core::ptr::copy((v35 as u64) as *const u8, (v39 as u64) as *mut u8, 280);
			v41 = (cx.fp as u64).wrapping_add(34828);
			v42 = (((v41 as u64)) as *const u32).read_unaligned();
			v43 = (cx.fp as u64).wrapping_add(34840);
			v44 = (((v43 as u64)) as *const u32).read_unaligned();
			v45 = v42.wrapping_mul(v44);
			v46 = (cx.fp as u64).wrapping_add(34832);
			v47 = (((v46 as u64)) as *const u32).read_unaligned();
			v48 = (cx.fp as u64).wrapping_add(34844);
			v49 = (((v48 as u64)) as *const u32).read_unaligned();
			v51 = v45.wrapping_add(v47.wrapping_mul(v49));
			v52 = (cx.fp as u64).wrapping_add(34836);
			v53 = (((v52 as u64)) as *const u32).read_unaligned();
			v54 = (cx.fp as u64).wrapping_add(34848);
			v55 = (((v54 as u64)) as *const u32).read_unaligned();
			v57 = v51.wrapping_add(v53.wrapping_mul(v55));
			v59 = v57;
			break 'b3;
		}
	}
	return v59;
}

/// `ukl_stc_u32`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0992b9e795ea068(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v25: bool;
	'b3: {
		v2 = k;
		v14 = ceq_r(and_r((lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32));
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v14);
		v17 = any(&v15);
		if v17 {
			v20 = add64(splat64(a0 as u64), a1);
			sta_u32(v20, v15, (lo::<1, 2>(a2)));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v25 = any(&v16);
	if v25 {
		i00aaa0637410a674(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v16, a0, a1, a2, 32u32);
		return ;
	} else {
		return ;
	}
}

/// `order_fences_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0bbbbc2b222eb1f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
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
	let mut v77: R<1>;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v105: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	v4 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v77 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(16u32) as u32), a28);
			v82 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = cge_r(v77, splat(v82 as u32));
			v84 = v83;
			v85 = bic_r(v4, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v89 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v90 = (v89 != 0u32);
					if v90 {
						v105 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v101 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v103 = bsl_r(v85, splat(if ((v101 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
						v105 = v103;
						break 'b8;
					}
				}
				v106 = bsl_r(v85, v105, v83);
				v93 = v106;
				break 'b7;
			} else {
				v93 = v83;
				break 'b7;
			}
		}
		v94 = v93;
		v95 = and_r(v4, v94);
		v96 = bic_r(v4, v95);
		v97 = any(&v96);
		if v97 {
			v108 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v109 = fla((cx.fp as u64).wrapping_add(24576), 144);
			i883b7a044578fc2e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v96, v49, v63, v66);
			v111 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v96, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v96, 144);
			v115 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v116 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v96, v49, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20092), 144);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20092)) as *const u8, iota(0), 144);
			v120 = add_r(v118, mul_r(splat(8u32 as u32), v77));
			v122 = add64(splat64(v116 as u64), cat_w(v120, R([vdupq_n_u32(0); 1])));
			v123 = fla((cx.fp as u64).wrapping_add(20088), 144);
			v124 = ld_u32(((cx.fp as u64).wrapping_add(20088)) as *const u8, iota(0), 144);
			v127 = add_r(v124, mul_r(mul_r(splat(4u32 as u32), v77), splat(64u32 as u32)));
			v130 = ld_u32((0u64.wrapping_add((v116 as u64))) as *const u8, ix_on(v96, v127), 1);
			v131 = fla((cx.fp as u64).wrapping_add(20048), 144);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(20048)) as *const u8, iota(0), 144);
			v133 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v96, v108, v130, v132);
			{ let i = words1(v120); stj_u64(v96, v133, |j| ((0u64.wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `sk_label_slot`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0c6b6f72458a80c(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v42: R<1>;
	v1 = k;
	v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
	v13 = ((v11 as u32)).wrapping_sub(1u32);
	v15 = i5a040fc981a5d854(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, 0u64, 0u32, a1);
	v17 = and_r((lo::<1, 2>(v15)), splat(v13 as u32));
	(v19, v20) = (v1, v17);
	'l1: loop {
		v21 = any(&v19);
		if v21 {
			v23 = a0.wrapping_add(18768u64);
			v27 = add64(add64(splat64(v23 as u64), mul64(cat_w(v20, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64))), splat64(0u64 as u64));
			v28 = ld_u64((0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v19, v20), 16);
			v29 = ne64(v28, splat64((-1i64 as i64) as u64));
			v30 = v29;
			v31 = and_r(v19, v30);
			v32 = ld_u64(base_on(&v31, 0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)), ix_on(v31, v20), 16);
			v35 = and_r(v29, ne64(v32, a1));
			v36 = and_r(v19, v35);
			v37 = any(&v36);
			if v37 {
				v42 = bsl_r(v36, and_r(add_r(v20, splat(1u32 as u32)), splat(v13 as u32)), v20);
				(v19, v20) = (v36, v42);
				continue 'l1;
			} else {
				return v20;
			}
		} else {
			return v20;
		}
	}
}

/// `ch_measure`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0f8f0847d72e00d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v4: R<1>;
	let mut v16: i64;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v162: i64;
	let mut v163: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	v4 = k;
	v16 = 0i64;
	v26 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v30 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a2));
	v32 = add64(splat64(a1 as u64), cat_w(v30, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v30); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v34 = add_r(v30, splat(4u32 as u32));
	v36 = add64(splat64(a1 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v34); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v38 = add_r(v30, splat(8u32 as u32));
	v40 = add64(splat64(a1 as u64), cat_w(v38, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v38); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v42 = add_r(v30, splat(12u32 as u32));
	v44 = add64(splat64(a1 as u64), cat_w(v42, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v42); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v46 = if6d8aaa23b085ff2(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, a0, a2);
	v48 = ceq_r(v46, splat(4294967295u32 as u32));
	v49 = and_r(v4, v48);
	v50 = bic_r(v4, v49);
	v51 = any(&v50);
	if v51 {
		v53 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, a0, v26, a2);
		v54 = fla((cx.fp as u64).wrapping_add(18176), 80);
		idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, a0, v53);
		v56 = fla((cx.fp as u64).wrapping_add(30208), 80);
		cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v50, 80);
		v58 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, v54, a2, splat(0u32 as u32));
		v59 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, a0, v26, a2);
		idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, a0, v59);
		cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v50, 80);
		v62 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, v54, a2, splat(1u32 as u32));
		v63 = ibc90a551f1200fdd(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, a1, v58, v62);
		v64 = i7b2c08515a52532f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v58, v62, true, (0i64 as i64), (0i64 as i64));
		(v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79) = (v50, v64, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(v16 as u64), splat64(v16 as u64), splat(0u32 as u32), splat64(v16 as u64), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v80 = any(&v67);
				if v80 {
					v89 = cne_r(v68, splat(4294967295u32 as u32));
					v90 = and_r(v67, v89);
					v91 = any(&v90);
					if v91 {
						'b13: {
							v94 = i3083a495936fb4de(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v90, a0, v68);
							v95 = bsl_w(v90, v94, v69);
							v96 = i58b0ca702ad7e3aa(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v90, a0, v68);
							v97 = bsl_w(v90, v96, v70);
							v98 = bsl_r(v90, splat(if false { u32::MAX } else { 0 }), v71);
							v99 = i0f982e747737c04b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v90, a0, v58, v62, v95, v97);
							v101 = bsl_r(v90, add_r(v72, splat(1u32 as u32)), v72);
							v103 = bsl_r(v90, add_r(v73, v99), v73);
							v104 = cgt_r(v99, splat(16u32 as u32));
							v107 = and_r(v104, ceq_r(v74, splat(0u32 as u32)));
							v108 = and_r(v90, v107);
							v109 = bsl_r(v108, splat(2u32 as u32), v74);
							v110 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v90, a0, v28, v68);
							idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v90, a0, v110);
							cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v90, 80);
							v113 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v90, v54, v68, splat(4u32 as u32));
							v114 = bsl_w(v90, v113, v75);
							v116 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
							v118 = bsl_w(v90, splat64(((v116 as i64)) as u64), v76);
							v120 = eq64(v114, v118);
							v121 = and_r(v90, v120);
							v122 = bic_r(v90, v121);
							v123 = bic_r(v122, v49);
							v124 = any(&v123);
							if v124 {
								v128 = bsl_r(v123, add_r(v77, splat(1u32 as u32)), v77);
								v129 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v123, a0, v28, v68);
								idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v123, a0, v129);
								cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v123, 80);
								v132 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v123, v54, v68, splat(5u32 as u32));
								v133 = bsl_w(v123, v132, v78);
								v134 = i64bb8c7be52631c8(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v123, a1, v133, v99);
								v136 = ceq_r(v134, splat(4294967295u32 as u32));
								v137 = and_r(v123, v136);
								v138 = bic_r(v123, v136);
								v140 = bsl_r(v137, add_r(v79, splat(1u32 as u32)), v79);
								v141 = ceq_r(v63, R([vdupq_n_u32(0); 1]));
								v143 = and_r(v141, cne_r(v134, splat(6u32 as u32)));
								v146 = and_r(v143, ceq_r(v109, splat(0u32 as u32)));
								v147 = and_r(v138, v146);
								v148 = bsl_r(v147, splat(3u32 as u32), v109);
								(v151, v152, v153, v154) = (v148, v128, v133, v140);
								break 'b13;
							} else {
								(v151, v152, v153, v154) = (v109, v77, v78, v79);
								break 'b13;
							}
						}
						v155 = bic_r(v90, v49);
						v156 = any(&v155);
						if v156 {
							v158 = ia04744ab89a7cccd(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v155, a0, v58, v62, v98, v95, v97);
							v159 = bsl_r(v155, v158, v68);
							(v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79) = (v155, v159, v95, v97, v98, v101, v103, v151, v114, v118, v152, v153, v154);
							continue 'l3;
						} else {
							(v82, v83, v84, v85, v86) = (v101, v151, v103, v152, v154);
							break 'b8;
						}
					} else {
						(v82, v83, v84, v85, v86) = (v72, v74, v73, v77, v79);
						break 'b8;
					}
				} else {
					(v82, v83, v84, v85, v86) = (v72, v74, v73, v77, v79);
					break 'b8;
				}
			}
			if v51 {
				'b18: {
					v162 = ((-1i64 as i32) as i64);
					v163 = if916d3363e72a3b3(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v58, v62, v162, v162);
					v165 = cgt_r(v82, splat(64u32 as u32));
					v166 = and_r(v50, v165);
					v167 = bic_r(v50, v165);
					v168 = bsl_r(v166, splat(1u32 as u32), v83);
					v169 = cgt_r(v163, splat(16u32 as u32));
					v172 = and_r(v169, ceq_r(v168, splat(0u32 as u32)));
					v173 = and_r(v167, v172);
					v174 = bsl_r(v173, splat(2u32 as u32), v168);
					v176 = cne_r(v174, splat(0u32 as u32));
					v177 = and_r(v50, v176);
					v178 = any(&v177);
					if v178 {
						{ let i = words1(v42); stj_u32(v177, v174, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v182 = orr_r(v49, v177);
						v185 = v182;
						break 'b18;
					} else {
						v185 = v49;
						break 'b18;
					}
				}
				v186 = bic_r(v50, v185);
				v187 = any(&v186);
				if v187 {
					v189 = v63;
					v190 = bic_r(v186, v189);
					v192 = add_r(v82, bsl_r(v190, splat(1u32 as u32), splat(0u32 as u32)));
					v195 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v192, splat(1u32 as u32))));
					{ let i = words1(v30); stj_u32(v186, add_r(v195, mul_r(splat(4u32 as u32), add_r(v84, v163))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v34); stj_u32(v186, bsl_r(v190, add_r(splat(2u32 as u32), v85), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v38); stj_u32(v186, orr_r(v192, R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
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

/// `sk_vput`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if11fbbc777158c4f(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v11: u32;
	let mut v13: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v23: u64;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = v9.wrapping_add(1u32);
				v13 = a0.wrapping_add(((v9 as u64)));
				(((v13 as u64)) as *mut u8).write_unaligned(((((v10 | 128u64)) as u8)));
				v17 = any(&v2);
				if v17 {
					v29 = v10.wrapping_shr(7u64 as u32);
					if v17 {
						if ((v29 >= 128u64)) {
							(v9, v10) = (v11, v29);
							continue 'l3;
						} else {
							(v19, v20) = (v11, v29);
							break 'b4;
						}
					} else {
						(v19, v20) = (v11, v29);
						break 'b4;
					}
				} else {
					(v19, v20) = (v11, v10);
					break 'b4;
				}
			}
		} else {
			(v19, v20) = (a1, a2);
			break 'b4;
		}
	}
	v21 = v19.wrapping_add(1u32);
	v23 = a0.wrapping_add(((v19 as u64)));
	(((v23 as u64)) as *mut u8).write_unaligned(((v20 as u8)));
	return v21;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if12fc8daf8d43e3b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v68: bool;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v121: R<1>;
	'b5: {
		v8 = k;
		v23 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
		v24 = ic4ce09ef4e4ca123(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v23);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<1, 2>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = i658c0d836a1addb8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 1u32);
				if ((v34 == 1u32)) {
					'b9: {
						v41 = i41270c76119fd6b6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 2u32, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
						v43 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v31, a0, v41, and_r(v25, splat(1023u32 as u32)), 8u32);
						v44 = (!0u64);
						v48 = shrv64(splat64(v44 as u64), and_r(lo::<1, 2>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
						v50 = and_r(v48, splat64(((!255u64)) as u64));
						v51 = and_r(v43, v50);
						v52 = mvn_r(v51);
						v60 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v52, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v52)), splat64(9259542123273814144u64 as u64)), v50), splat64(0u64 as u64));
						v61 = and_r(v31, v60);
						v62 = any(&v61);
						if v62 {
							v70 = and_r(v51, splat64(71777214294589695u64 as u64));
							v74 = bsl_w(v61, add64(v70, and_r(shr64(v51, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v51);
							v75 = and_r(v74, splat64(281470681808895u64 as u64));
							v79 = bsl_w(v61, add64(v75, and_r(shr64(v74, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v51);
							v80 = and_r(v79, splat64(4294967295u64 as u64));
							v86 = bsl_r(v61, (lo::<1, 2>(add64(v24, bsl_w(v61, add64(v80, shr64(v79, (32u64 as u32) % 64)), v51)))), v30);
							v87 = orr_r(v29, v61);
							(v90, v91) = (v87, v86);
							break 'b9;
						} else {
							(v90, v91) = (v29, v30);
							break 'b9;
						}
					}
					v92 = bic_r(v31, v90);
					(v65, v66, v67) = (v92, v90, v91);
					break 'b8;
				} else {
					(v65, v66, v67) = (v31, v29, v30);
					break 'b8;
				}
			}
			v68 = any(&v65);
			if v68 {
				v94 = add_r(v25, splat(1u32 as u32));
				(v97, v98, v99) = (v65, v94, v24);
				'l12: loop {
					'b17: {
						v100 = any(&v97);
						if v100 {
							v108 = cle_r(v98, a3);
							v109 = and_r(v97, v108);
							v110 = any(&v109);
							if v110 {
								v113 = ie754d57690744eb2(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v109, a0, a1, a2, 1u32, v98);
								v115 = bsl_w(v109, add64(v99, v113), v99);
								v116 = bic_r(v109, v66);
								v117 = any(&v116);
								if v117 {
									v121 = bsl_r(v116, add_r(v98, splat(1u32 as u32)), v98);
									(v97, v98, v99) = (v116, v121, v115);
									continue 'l12;
								} else {
									v102 = v115;
									break 'b17;
								}
							} else {
								v102 = v99;
								break 'b17;
							}
						} else {
							v102 = v99;
							break 'b17;
						}
					}
					v103 = bic_r(v65, v66);
					v105 = bsl_r(v103, (lo::<1, 2>(v102)), v67);
					v38 = v105;
					break 'b5;
				}
			} else {
				v38 = v67;
				break 'b5;
			}
		} else {
			v38 = v30;
			break 'b5;
		}
	}
	return v38;
}

/// `replace_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if13c6b5d87fdae70(cx: Cx) {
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
	ifc5f02838d5d7ae2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

