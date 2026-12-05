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
pub(super) unsafe fn i24390a821b1c8fa2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<1>, a7: u32, a8: u64, a9: u64) {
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
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v130: i32;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v176: bool;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v165: R<1>;
	let mut v194: u32;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v180: u32;
	let mut v181: u32;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v168: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v236: u64;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v223: u32;
	let mut v225: u32;
	let mut v226: R<2>;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v244: u32;
	let mut v245: R<2>;
	let mut v247: u32;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v233: R<1>;
	let mut v256: u64;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v279: bool;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<2>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v287: R<1>;
	let mut v288: R<2>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v439: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v441: R<1>;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v456: u32;
	let mut v458: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v463: u32;
	let mut v464: bool;
	let mut v465: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: bool;
	let mut v443: u32;
	let mut v444: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v486: u32;
	let mut v488: u32;
	let mut v489: R<2>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v495: R<1>;
	let mut v314: R<1>;
	let mut v315: R<2>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v327: R<2>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<2>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v514: R<2>;
	let mut v515: R<1>;
	let mut v516: R<2>;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: R<2>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v348: R<2>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<2>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v557: u64;
	let mut v558: R<1>;
	let mut v380: u64;
	let mut v381: u32;
	let mut v366: R<2>;
	let mut v349: bool;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v351: u32;
	let mut v352: R<2>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v371: u64;
	let mut v372: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v400: u32;
	let mut v401: R<1>;
	let mut v402: R<2>;
	let mut v404: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v409: R<1>;
	let mut v415: R<2>;
	let mut v573: u32;
	let mut v575: u32;
	let mut v576: R<2>;
	let mut v580: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v416: R<2>;
	let mut v417: R<1>;
	let mut v419: R<1>;
	let mut v420: R<2>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v594: R<2>;
	let mut v598: R<2>;
	let mut v596: R<2>;
	let mut v581: R<2>;
	let mut v582: R<1>;
	let mut v584: R<1>;
	let mut v585: R<2>;
	let mut v586: R<1>;
	let mut v588: R<1>;
	let mut v589: R<2>;
	let mut v590: R<1>;
	let mut v592: R<1>;
	let mut v387: u32;
	let mut v426: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: u64;
	let mut v605: R<1>;
	let mut v608: R<1>;
	let mut v390: u32;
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
		v98 = splat(if v73 { u32::MAX } else { 0 });
		v99 = and_r(v3, v98);
		v100 = bic_r(v3, v98);
		v101 = fla((cx.fp as u64).wrapping_add(9488), 24);
		v102 = ld_u32(((cx.fp as u64).wrapping_add(9488)) as *const u8, iota(0), 24);
		v103 = bsl_r(v100, splat(0u32 as u32), v102);
		if a2 {
			v105 = splat(if v86 { u32::MAX } else { 0 });
			v106 = bic_r(v3, v105);
			v107 = and_r(v106, v98);
			v108 = fla((cx.fp as u64).wrapping_add(9492), 24);
			v109 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v112 = orr_r(splat(if v86 { u32::MAX } else { 0 }), and_r(splat(if v73 { u32::MAX } else { 0 }), ceq_r(v109, R([vdupq_n_u32(0); 1]))));
			v115 = v112;
			break 'b11;
		} else {
			v115 = splat(if a2 { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	v116 = v115;
	v117 = and_r(v3, v116);
	v118 = bic_r(v3, v116);
	v119 = fla((cx.fp as u64).wrapping_add(11024), 24);
	v120 = ld_u32(((cx.fp as u64).wrapping_add(11024)) as *const u8, iota(0), 24);
	v121 = bsl_r(v118, splat(0u32 as u32), v120);
	v122 = (v73 & a2);
	v123 = splat(if v122 { u32::MAX } else { 0 });
	v124 = and_r(v3, v123);
	v125 = fla((cx.fp as u64).wrapping_add(9492), 24);
	v126 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
	v128 = and_r(splat(if v122 { u32::MAX } else { 0 }), ceq_r(v126, R([vdupq_n_u32(0); 1])));
	v130 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v131 = (v130 as u32);
	(v133, v134, v135, v136) = (v3, a6, splat(v19 as u32), splat(0u32 as u32));
	'l12: loop {
		'b17: {
			v137 = any(&v133);
			if v137 {
				v140 = clt_r(v134, v103);
				v141 = and_r(v133, v140);
				v142 = any(&v141);
				if v142 {
					'b22: {
						v145 = i6ae35d3e976cbd76(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v141, splat64(a0 as u64), v87, v134);
						v146 = cne_r(v145, splat(4294967295u32 as u32));
						v147 = v146;
						v148 = and_r(v141, v147);
						v149 = any(&v148);
						if v149 {
							v152 = fla((cx.fp as u64).wrapping_add(14336), 4);
							v153 = i3261dc84ba510bf9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v148, splat64(a0 as u64), a1, a2, v145, v152);
							v155 = bsl_r(v148, cne_r(v153, splat((0i64 as i32) as u32)), v146);
							v158 = v155;
							break 'b22;
						} else {
							v158 = v146;
							break 'b22;
						}
					}
					v159 = v158;
					v160 = and_r(v141, v159);
					v161 = bic_r(v141, v159);
					v163 = bsl_r(v161, splat(0u32 as u32), bsl_r(v160, splat(1u32 as u32), v135));
					v165 = bsl_r(v141, add_r(v136, v163), v136);
					if v142 {
						v168 = bsl_r(v141, add_r(v134, splat(a7 as u32)), v134);
						(v133, v134, v135, v136) = (v141, v168, v163, v165);
						continue 'l12;
					} else {
						(v171, v172, v173, v174, v175) = (v3, a6, splat(v19 as u32), splat(0u32 as u32), v165);
						break 'b17;
					}
				} else {
					(v171, v172, v173, v174, v175) = (v3, a6, splat(v19 as u32), splat(0u32 as u32), v136);
					break 'b17;
				}
			} else {
				(v171, v172, v173, v174, v175) = (v3, a6, splat(v19 as u32), splat(0u32 as u32), v136);
				break 'b17;
			}
		}
		'l17: loop {
			'b25: {
				v176 = any(&v171);
				if v176 {
					v188 = clt_r(v172, v121);
					v189 = and_r(v171, v188);
					v190 = any(&v189);
					if v190 {
						'b34: {
							v194 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v195 = fla((cx.fp as u64).wrapping_add(14336), 8);
							v196 = i82d2efcce8e3faf3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v189, splat64(a0 as u64), v93, splat64(v52 as u64), v194, v172, v195);
							v200 = ceq_r(v196, splat((0i64 as i32) as u32));
							v201 = and_r(v189, v200);
							v202 = bic_r(v189, v201);
							v203 = any(&v202);
							if v203 {
								v206 = splat(if v86 { u32::MAX } else { 0 });
								v207 = and_r(v202, v206);
								v208 = bic_r(v202, v206);
								v210 = bsl_r(v208, splat(0u32 as u32), bsl_r(v207, splat(1u32 as u32), v173));
								v212 = bsl_r(v202, add_r(v174, v210), v174);
								v213 = v128;
								v214 = and_r(v202, v213);
								v215 = any(&v214);
								if v215 {
									v223 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v225 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v226 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									v227 = i750eb1ff9b58e3b6(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v214, a0, v36, v223, v225, v226, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v131);
									v229 = bsl_r(v214, add_r(v175, v227), v175);
									(v218, v219, v220) = (v210, v212, v229);
									break 'b34;
								} else {
									(v218, v219, v220) = (v210, v212, v175);
									break 'b34;
								}
							} else {
								(v218, v219, v220) = (v173, v174, v175);
								break 'b34;
							}
						}
						if v190 {
							v233 = bsl_r(v189, add_r(v172, splat(a7 as u32)), v172);
							(v171, v172, v173, v174, v175) = (v189, v233, v218, v219, v220);
							continue 'l17;
						} else {
							(v178, v179) = (v220, v219);
							break 'b25;
						}
					} else {
						(v178, v179) = (v175, v174);
						break 'b25;
					}
				} else {
					(v178, v179) = (v175, v174);
					break 'b25;
				}
			}
			'b37: {
				v180 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v178, a6, a7, a8);
				v181 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v179, a6, a7, a8);
				v183 = ceq_r(a6, splat(0u32 as u32));
				v184 = and_r(v3, v183);
				v185 = any(&v184);
				if v185 {
					'b40: {
						v236 = a9.wrapping_add(0u64);
						v237 = and_r(v184, v98);
						v238 = bic_r(v184, v98);
						v239 = any(&v237);
						if v239 {
							v250 = i43308f4bea9f4f93(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v237, a3, v180);
							v253 = v250;
							break 'b40;
						} else {
							v253 = splat(v19 as u32);
							break 'b40;
						}
					}
					'b46: {
						(((v236 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v238, splat(4294967295u32 as u32), v253))[last(&v184)] as u32));
						v256 = a9.wrapping_add(4u64);
						v257 = splat(if v86 { u32::MAX } else { 0 });
						v258 = and_r(v184, v257);
						v259 = bic_r(v184, v257);
						v260 = any(&v258);
						if v260 {
							v262 = i43308f4bea9f4f93(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v258, a5, v181);
							v265 = v262;
							break 'b46;
						} else {
							v265 = splat(v19 as u32);
							break 'b46;
						}
					}
					(((v256 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v259, splat(4294967295u32 as u32), v265))[last(&v184)] as u32));
					break 'b37;
				} else {
					break 'b37;
				}
			}
			v244 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v245 = fla((cx.fp as u64).wrapping_add(14336), 4);
			v247 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			{ let i = words1(iota(0)); stj_u32(v3, splat(v247 as u32), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v269, v270, v271, v272, v273, v274, v275, v276, v277, v278) = (v3, splat(0u32 as u32), splat(v19 as u32), splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v32 as u64), splat(0u32 as u32), splat64(v32 as u64));
			'l41: loop {
				'b49: {
					v279 = any(&v269);
					if v279 {
						v282 = clt_r(v270, v103);
						v283 = and_r(v269, v282);
						v284 = any(&v283);
						if v284 {
							'b54: {
								v287 = add_r(v270, a6);
								v288 = fla((cx.fp as u64).wrapping_add(15872), 4);
								{ let i = words1(iota(0)); stj_u32(v283, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v291 = clt_r(v287, v103);
								v292 = and_r(v283, v291);
								v293 = bic_r(v283, v291);
								v294 = any(&v292);
								if v294 {
									v297 = i6ae35d3e976cbd76(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v292, splat64(a0 as u64), v87, v287);
									v298 = bsl_r(v292, v297, v271);
									v301 = v298;
									break 'b54;
								} else {
									v301 = v271;
									break 'b54;
								}
							}
							'b62: {
								v302 = bsl_r(v293, splat(4294967295u32 as u32), v301);
								v304 = cne_r(v302, splat(4294967295u32 as u32));
								v305 = and_r(v283, v304);
								v306 = bic_r(v283, v304);
								v307 = any(&v305);
								if v307 {
									v309 = i3261dc84ba510bf9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v305, splat64(a0 as u64), a1, a2, v302, v288);
									v310 = bsl_r(v305, v309, v272);
									v313 = v310;
									break 'b62;
								} else {
									v313 = v272;
									break 'b62;
								}
							}
							'b70: {
								v314 = bsl_r(v306, splat((0i64 as i32) as u32), v313);
								v315 = fla((cx.fp as u64).wrapping_add(16640), 8);
								v316 = cne_r(v314, splat((0i64 as i32) as u32));
								v317 = v316;
								v318 = and_r(v283, v317);
								v319 = bic_r(v283, v317);
								v321 = bsl_r(v319, splat(0u32 as u32), bsl_r(v318, splat(1u32 as u32), v273));
								v322 = fla((cx.fp as u64).wrapping_add(16896), 8);
								iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v283, v321, a6, a7, a8);
								v324 = fla((cx.fp as u64).wrapping_add(22016), 8);
								cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v283, 8);
								cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v283, 8);
								v327 = fla((cx.fp as u64).wrapping_add(17152), 8);
								v331 = and_r(v316, ceq_r(v314, splat(v131 as u32)));
								v332 = and_r(v283, v331);
								v333 = bic_r(v283, v331);
								v335 = bsl_r(v333, splat(0u32 as u32), bsl_r(v332, splat(1u32 as u32), v274));
								v336 = fla((cx.fp as u64).wrapping_add(17408), 8);
								iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v283, v335, a6, a7, a8);
								cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v283, 8);
								cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v283, 8);
								v342 = and_r(v316, splat(if ((v244 != 4294967295u32)) { u32::MAX } else { 0 }));
								v343 = and_r(v283, v342);
								v344 = any(&v343);
								if v344 {
									'b74: {
										if v344 {
											v380 = a1.wrapping_add(32u64);
											v381 = (((v380 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v381)) {
												(v351, v352) = (0u32, v276);
												'l79: loop {
													v353 = add_r(splat(v244 as u32), v275);
													v354 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
													v355 = add_r(v353, v354);
													v356 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
													v357 = ia3fbd6ecaffa9b28(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v343, a0, v356, v302);
													v358 = fla((cx.fp as u64).wrapping_add(25344), 80);
													idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v343, a0, v357);
													v360 = fla((cx.fp as u64).wrapping_add(37376), 80);
													cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v343, 80);
													v362 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v343, v358, v302, splat(v351 as u32));
													v363 = bsl_w(v343, v362, v352);
													ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v343, a3, v355, v351, v363);
													if v344 {
														v387 = v351.wrapping_add(1u32);
														if v344 {
															v390 = (((v380 as u64)) as *const u32).read_unaligned();
															if ((v387 < v390)) {
																(v351, v352) = (v387, v363);
																continue 'l79;
															} else {
																v366 = v363;
																break 'b74;
															}
														} else {
															v366 = v363;
															break 'b74;
														}
													} else {
														v366 = v363;
														break 'b74;
													}
												}
											} else {
												v366 = v276;
												break 'b74;
											}
										} else {
											v366 = v276;
											break 'b74;
										}
									}
									v367 = add_r(splat(v244 as u32), v275);
									v368 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
									v369 = add_r(v367, v368);
									v371 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v372 = mul_r(splat(4u32 as u32), v369);
									{ let i = words1(v372); stj_u32(v343, v314, |j| ((0u64.wrapping_add((v371 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i16fabf052fae028b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v343, a3, v369, v314);
									v348 = v366;
									break 'b70;
								} else {
									v348 = v276;
									break 'b70;
								}
							}
							'b80: {
								v349 = any(&v332);
								if v349 {
									v396 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
									v397 = add_r(v277, v396);
									v398 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
									v400 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v401 = ia3fbd6ecaffa9b28(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v332, a0, v398, v302);
									v402 = fla((cx.fp as u64).wrapping_add(25344), 80);
									idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v332, a0, v401);
									v404 = fla((cx.fp as u64).wrapping_add(37376), 80);
									cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v332, 80);
									v406 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v332, v402, v302, splat(v400 as u32));
									v407 = bsl_w(v332, v406, v278);
									v409 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v397));
									{ let i = words1(v409); stj_u64(v332, v407, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v415 = v407;
									break 'b80;
								} else {
									v415 = v278;
									break 'b80;
								}
							}
							v416 = fla((cx.fp as u64).wrapping_add(16644), 8);
							v417 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
							v419 = bsl_r(v283, add_r(v275, v417), v275);
							v420 = fla((cx.fp as u64).wrapping_add(17156), 8);
							v421 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
							v423 = bsl_r(v283, add_r(v277, v421), v277);
							if v284 {
								v426 = bsl_r(v283, add_r(v270, splat(a7 as u32)), v270);
								(v269, v270, v271, v272, v273, v274, v275, v276, v277, v278) = (v283, v426, v302, v314, v321, v335, v419, v348, v423, v415);
								continue 'l41;
							} else {
								(v429, v430, v431, v432, v433, v434, v435, v436, v437, v438) = (v3, splat(0u32 as u32), splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v35 as u64), v419, v423);
								break 'b49;
							}
						} else {
							(v429, v430, v431, v432, v433, v434, v435, v436, v437, v438) = (v3, splat(0u32 as u32), splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v35 as u64), v275, v277);
							break 'b49;
						}
					} else {
						(v429, v430, v431, v432, v433, v434, v435, v436, v437, v438) = (v3, splat(0u32 as u32), splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v35 as u64), v275, v277);
						break 'b49;
					}
				}
				'l49: loop {
					'b57: {
						v439 = any(&v429);
						if v439 {
							v447 = clt_r(v430, v121);
							v448 = and_r(v429, v447);
							v449 = any(&v448);
							if v449 {
								'b63: {
									v452 = fla((cx.fp as u64).wrapping_add(15616), 8);
									{ let i = words1(iota(0)); stj_u64(v448, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v454 = fla((cx.fp as u64).wrapping_add(15872), 4);
									v456 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v458 = i82d2efcce8e3faf3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v448, splat64(a0 as u64), v93, splat64(v52 as u64), v456, add_r(v430, a6), v452);
									{ let i = words1(iota(0)); stj_u32(v448, v458, |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v460 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
									v461 = ceq_r(v460, splat((1i64 as i32) as u32));
									v463 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v464 = (v463 != 0u32);
									v465 = and_r(v461, splat(1));
									v468 = cne_r(v465, splat(((v464 as i32)) as u32));
									v469 = and_r(v448, v468);
									v470 = bic_r(v448, v468);
									v472 = bsl_r(v470, splat((-1i64 as i32) as u32), bsl_r(v469, splat((1i64 as i32) as u32), v431));
									v473 = v472;
									v474 = v128;
									v475 = and_r(v448, v474);
									v476 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
									v479 = and_r(v128, cne_r(v476, splat((0i64 as i32) as u32)));
									v480 = and_r(v448, v479);
									v481 = bic_r(v448, v479);
									v482 = any(&v480);
									if v482 {
										v486 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v488 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v489 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										v491 = i29048dc34b6e4548(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v480, a0, v36, v486, v488, v489, v473, 0u64, 0u32, 0u64, 0u32, v131);
										v492 = bsl_r(v480, v491, v432);
										v495 = v492;
										break 'b63;
									} else {
										v495 = v432;
										break 'b63;
									}
								}
								'b71: {
									v496 = bsl_r(v481, splat(0u32 as u32), v495);
									v497 = v496;
									v498 = fla((cx.fp as u64).wrapping_add(16640), 8);
									v499 = splat(if v86 { u32::MAX } else { 0 });
									v500 = and_r(v448, v499);
									v501 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
									v504 = and_r(splat(if v86 { u32::MAX } else { 0 }), cne_r(v501, splat((0i64 as i32) as u32)));
									v505 = and_r(v448, v504);
									v506 = bic_r(v448, v504);
									v508 = bsl_r(v506, splat(0u32 as u32), bsl_r(v505, splat(1u32 as u32), v433));
									v509 = fla((cx.fp as u64).wrapping_add(16896), 8);
									iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v448, v508, a6, a7, a8);
									v511 = fla((cx.fp as u64).wrapping_add(22016), 8);
									cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v448, 8);
									cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v448, 8);
									v514 = fla((cx.fp as u64).wrapping_add(17152), 8);
									v515 = v497;
									v516 = fla((cx.fp as u64).wrapping_add(17408), 8);
									iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v448, v515, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v448, 8);
									cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v448, 8);
									v520 = fla((cx.fp as u64).wrapping_add(17664), 8);
									v521 = v473;
									v524 = ceq_r(v521, splat(v131 as u32));
									v525 = and_r(v448, v524);
									v526 = bic_r(v448, v524);
									v528 = bsl_r(v526, splat(0u32 as u32), bsl_r(v525, v515, v434));
									v529 = fla((cx.fp as u64).wrapping_add(17920), 8);
									iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v448, v528, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(22016), &v448, 8);
									cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(17920), &v448, 8);
									v533 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
									v535 = and_r(splat(if v86 { u32::MAX } else { 0 }), cne_r(v533, splat((0i64 as i32) as u32)));
									v536 = v535;
									v537 = and_r(v448, v536);
									v538 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(16 * r))));
									v541 = and_r(v535, cne_r(v538, splat(4294967295u32 as u32)));
									v542 = and_r(v448, v541);
									v543 = any(&v542);
									if v543 {
										v545 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(16 * r))));
										v546 = add_r(v545, v435);
										v547 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v548 = add_r(v546, v547);
										v549 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v542, a5, v548, 0u32, v549);
										v551 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(16 * r))));
										v552 = add_r(v551, v435);
										v553 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v554 = add_r(v552, v553);
										v555 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
										v557 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v558 = mul_r(splat(4u32 as u32), v554);
										{ let i = words1(v558); stj_u32(v542, v555, |j| ((0u64.wrapping_add((v557 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i16fabf052fae028b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v542, a5, v554, v555);
										break 'b71;
									} else {
										break 'b71;
									}
								}
								'b83: {
									v568 = cne_r(v515, splat(0u32 as u32));
									v569 = and_r(v448, v568);
									v570 = any(&v569);
									if v570 {
										'b88: {
											v573 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v575 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v576 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
											if ((v244 != 4294967295u32)) {
												v594 = bsl_w(v569, splat64(a3 as u64), v436);
												v598 = v594;
												break 'b88;
											} else {
												v596 = bsl_w(v569, splat64(0u64 as u64), v436);
												v598 = v596;
												break 'b88;
											}
										}
										v599 = add_r(splat(v244 as u32), v437);
										v600 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
										v601 = add_r(v599, v600);
										v602 = ld_u32(((cx.fp as u64).wrapping_add(17664)) as *const u8, iota(0), 8);
										v603 = add_r(v438, v602);
										v604 = (l64(v598)[first(&v569) & 15] as u64);
										v605 = if0e39b049780bb2f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v569, a0, v36, v573, v575, v576, v521, v604, v601, a4, v603, v131);
										v580 = v598;
										break 'b83;
									} else {
										v580 = v436;
										break 'b83;
									}
								}
								v581 = fla((cx.fp as u64).wrapping_add(16644), 8);
								v582 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
								v584 = bsl_r(v448, add_r(v435, v582), v435);
								v585 = fla((cx.fp as u64).wrapping_add(17156), 8);
								v586 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
								v588 = bsl_r(v448, add_r(v437, v586), v437);
								v589 = fla((cx.fp as u64).wrapping_add(17668), 8);
								v590 = ld_u32(((cx.fp as u64).wrapping_add(17668)) as *const u8, iota(0), 8);
								v592 = bsl_r(v448, add_r(v438, v590), v438);
								if v449 {
									v608 = bsl_r(v448, add_r(v430, splat(a7 as u32)), v430);
									(v429, v430, v431, v432, v433, v434, v435, v436, v437, v438) = (v448, v608, v472, v496, v508, v528, v584, v580, v588, v592);
									continue 'l49;
								} else {
									v441 = v592;
									break 'b57;
								}
							} else {
								v441 = v438;
								break 'b57;
							}
						} else {
							v441 = v438;
							break 'b57;
						}
					}
					v443 = (words1(v441)[first(&v3) & 15] as u32);
					v444 = id1fbcd43484ba5e2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a4, v443, a6, a7, a8);
					return ;
				}
			}
		}
	}
}

/// `consolidate_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24698ce380698978(cx: Cx) {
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
	i00e44dd40aa76ff0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_first_child`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2484a82123fb0365(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	v0 = k;
	v7 = i57ec2382684f90b3(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i248f9523d9d4ffae(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v34: R<1>;
	let mut v41: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v54: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v75: R<1>;
	'b4: {
		v3 = k;
		v11 = 0u32;
		v16 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v18 = cne_r(v17, a2);
		v19 = v18;
		v20 = bic_r(v3, v19);
		v21 = add_r(a1, splat(4u32 as u32));
		v24 = ld_u32(base_on(&v20, 0u64.wrapping_add((a0 as u64))), ix_on(v20, v21), 1);
		v27 = orr_r(v18, cne_r(v24, splat(a3 as u32)));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			(v36, v37, v38, v39, v40) = (v29, splat(0u32 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v28);
			'l3: loop {
				'b9: {
					v41 = any(&v36);
					if v41 {
						v49 = clt_r(v37, splat(a3 as u32));
						v50 = and_r(v36, v49);
						v51 = any(&v50);
						if v51 {
							v54 = add64(v16, splat64(8u64 as u64));
							v58 = lda_u16(add64(v54, cat_w(mul_r(splat(2u32 as u32), v37), R([vdupq_n_u32(0); 1]))), v50);
							v60 = bsl_r(v50, v58, v38);
							v64 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v50, v37), 4);
							v66 = cne_r(v60, v64);
							v67 = and_r(v50, v66);
							v68 = bsl_r(v67, splat(if false { u32::MAX } else { 0 }), v39);
							v69 = orr_r(v40, v67);
							v70 = bic_r(v50, v69);
							v71 = any(&v70);
							if v71 {
								v75 = bsl_r(v70, add_r(v37, splat(1u32 as u32)), v37);
								(v36, v37, v38, v39, v40) = (v70, v75, v60, v68, v69);
								continue 'l3;
							} else {
								(v43, v44) = (v69, v68);
								break 'b9;
							}
						} else {
							(v43, v44) = (v40, v39);
							break 'b9;
						}
					} else {
						(v43, v44) = (v40, v39);
						break 'b9;
					}
				}
				v45 = bic_r(v29, v43);
				v46 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v44);
				v34 = v46;
				break 'b4;
			}
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v34;
}

/// `consolidate_segments`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i249e2351b5464f02(cx: Cx) {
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
	i44669fe107b8a809(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24f58c8f044f0781(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v41: R<1>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = add_r(splat(v23 as u32), mul_r(a3, splat(776u32 as u32)));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 15] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words1(v25)[first(&v36) & 15] as u32);
			v38 = (words1(a2)[first(&v36) & 15] as u32);
			v39 = i8badc6a6cf92ea70(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v37, v13, v38);
			v40 = bsl_w(v36, splat64(v39 as u64), v29);
			v41 = bic_r(v27, v36);
			(v27, v28, v29) = (v41, v36, v40);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `sk_remove_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25082445f8395f9d(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: bool;
	let mut v44: u32;
	v1 = k;
	v12 = (l64(a1)[first(&v1) & 15] as u64);
	v14 = eq64(a1, splat64(v12 as u64));
	v15 = bic_r(v1, v14);
	v16 = any(&v15);
	if v16 {
		if ((a6 < a7)) {
			v22 = a6;
			'l5: loop {
				'b8: {
					v24 = i4d2623e309af7b5f(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a3, a4.wrapping_add(40u32), v22, 1u32);
					v26 = lo::<1, 2>(v24);
					v27 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, splat(a2 as u32), v26);
					v28 = fla((cx.fp as u64).wrapping_add(14592), 80);
					if v16 {
						i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, v27);
						v33 = fla((cx.fp as u64).wrapping_add(26624), 80);
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v1, 80);
						break 'b8;
					} else {
						idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v12, v27);
						v37 = fla((cx.fp as u64).wrapping_add(26624), 80);
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v1, 80);
						break 'b8;
					}
				}
				v40 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v28, v26, splat(a5 as u32));
				i58a5666993515ebb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v40, 1u64);
				v42 = any(&v1);
				if v42 {
					v44 = v22.wrapping_add(1u32);
					if v42 {
						if ((v44 < a7)) {
							v22 = v44;
							continue 'l5;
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
		ia2e39554b2f71dfc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, v12, a2, a3, a4, a5, a6, a7);
		return ;
	}
}

/// `k0_index_for`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2518f02a26a37d22(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v20: u32;
	let mut v18: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: bool;
	'b3: {
		v2 = k;
		v10 = (((a0.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		if ((v11 == 0u32)) {
			v20 = 0u32;
			break 'b3;
		} else {
			v18 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v20 = v18;
			break 'b3;
		}
	}
	'b6: {
		v22 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		if ((a1 == 0u32)) {
			v35 = v20;
			break 'b6;
		} else {
			v28 = 2u32.wrapping_mul(v23.wrapping_add(a1));
			if ((v28 <= v20)) {
				v35 = v20;
				break 'b6;
			} else {
				'b11: {
					if ((v20 > 16u32.checked_div(2u32).unwrap_or(0))) {
						v37 = 2u32.wrapping_mul(v20);
						v40 = v37;
						break 'b11;
					} else {
						v40 = 16u32;
						break 'b11;
					}
				}
				if ((v28 > v40)) {
					v43 = v40;
					'l14: loop {
						v44 = v43.wrapping_mul(2u32);
						v45 = any(&v2);
						if v45 {
							if ((v28 > v44)) {
								v43 = v44;
								continue 'l14;
							} else {
								v35 = v44;
								break 'b6;
							}
						} else {
							v35 = v44;
							break 'b6;
						}
					}
				} else {
					v35 = v40;
					break 'b6;
				}
			}
		}
	}
	return v35;
}

/// `unheld_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25296106a26fdeb5(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v15: i64;
	let mut v20: i32;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v38: u32;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v74: u64;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v111: R<1>;
	let mut v113: u32;
	let mut v114: R<2>;
	let mut v122: u32;
	let mut v124: u64;
	let mut v129: u64;
	let mut v130: i32;
	let mut v115: R<1>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v139: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v15 = 0i64;
		v20 = 0i32;
		v22 = i7d9c2ec58ce56695(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, a1, a2);
		v24 = ceq_r(v22, R([vdupq_n_u32(0); 1]));
		v25 = and_r(v4, v24);
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, a0, a1, a2);
				v30 = fla((cx.fp as u64).wrapping_add(15616), 80);
				idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, a0, v29);
				v32 = fla((cx.fp as u64).wrapping_add(27648), 80);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v26, 80);
				v34 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, v30, a2, splat(a5 as u32));
				v36 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v38 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v36 < v38)) {
					(v46, v47, v48, v49, v50, v51, v52) = (v26, splat(0u32 as u32), splat(v36 as u32), splat(v20 as u32), splat(0u32 as u32), v25, v13);
					break 'b6;
				} else {
					(v46, v47, v48, v49, v50, v51, v52) = (v26, splat(0u32 as u32), splat(v38 as u32), splat(v20 as u32), splat(0u32 as u32), v25, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v53 = any(&v46);
					if v53 {
						v59 = clt_r(v47, v48);
						v60 = and_r(v46, v59);
						v61 = any(&v60);
						if v61 {
							'b16: {
								v65 = R(core::array::from_fn(|r| vshlq_u32(add_r(v47, v48).0[r], vdupq_n_s32(-1))));
								v66 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v60, a3, v65, 0u32);
								v68 = eq64(v66, v34);
								v69 = and_r(v60, v68);
								v70 = any(&v69);
								if v70 {
									v74 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v75 = mul_r(splat(4u32 as u32), v65);
									v80 = ld_u32((0u64.wrapping_add((v74 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v69, v75), 1);
									v81 = bsl_r(v69, v80, v49);
									v83 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v81.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v84 = and_r(v69, v83);
									v85 = bsl_r(v84, splat(0u32 as u32), v50);
									v86 = orr_r(v51, v84);
									v87 = bic_r(v69, v52);
									v88 = bic_r(v87, v86);
									v89 = orr_r(v52, v88);
									(v92, v93, v94, v95) = (v89, v86, v81, v85);
									break 'b16;
								} else {
									(v92, v93, v94, v95) = (v52, v51, v49, v50);
									break 'b16;
								}
							}
							v96 = bic_r(v60, v92);
							v97 = bic_r(v96, v93);
							v99 = lt64s(v66, v34);
							v100 = and_r(v97, v99);
							v101 = bic_r(v97, v99);
							v103 = bsl_r(v100, add_r(v65, splat(1u32 as u32)), v47);
							v104 = bsl_r(v101, v65, v48);
							(v46, v47, v48, v49, v50, v51, v52) = (v97, v103, v104, v94, v95, v93, v92);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v55 = bic_r(v26, v51);
				v56 = any(&v55);
				if v56 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v56 {
									if ((0u32 < a4)) {
										(v113, v114) = (0u32, splat64(v15 as u64));
										'l25: loop {
											v115 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v55, a0, a1, a2);
											idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v55, a0, v115);
											cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v55, 80);
											v118 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v55, v30, a2, splat(v113 as u32));
											v119 = bsl_w(v55, v118, v114);
											i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v55, a6, a7, v113, v119);
											if v56 {
												v139 = v113.wrapping_add(1u32);
												if v56 {
													if ((v139 < a4)) {
														(v113, v114) = (v139, v119);
														continue 'l25;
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
								} else {
									break 'b24;
								}
							}
							v122 = ((-1i64 as i32) as u32);
							v124 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v129 = a6.wrapping_add(((v124.wrapping_add(((4u32.wrapping_mul(a7) as u64))) as u64)));
							v130 = (v122 as i32);
							(((v129 as u64)) as *mut i32).write_unaligned(v130);
							i92626e20853078dd(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v55, a6, a7, v130);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v111 = bsl_r(v55, splat(1u32 as u32), v50);
					v42 = v111;
					break 'b5;
				} else {
					v42 = v50;
					break 'b5;
				}
			}
		} else {
			v42 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v42;
}

/// `rr_view`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i253c10dbddb747fa(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) {
	let mut v24: R<1>;
	let mut v29: u32;
	let mut v50: u32;
	let mut v55: bool;
	let mut v82: u32;
	let mut v57: u32;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v175: u32;
	let mut v176: R<1>;
	let mut v187: R<1>;
	let mut v167: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: u32;
	let mut v185: R<1>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v214: u32;
	let mut v222: u32;
	let mut v223: R<1>;
	let mut v227: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v246: u32;
	v24 = k;
	v29 = 0u32;
	v50 = 0u32;
	'l1: loop {
		'b6: {
			sta_u32(add64(a2, splat64((((v50 as u64)).wrapping_mul(4u64)) as u64)), v24, splat(0u32 as u32));
			v55 = any(&v24);
			if v55 {
				v82 = v50.wrapping_add(1u32);
				if v55 {
					if ((v82 < 34u32)) {
						v50 = v82;
						continue 'l1;
					} else {
						v57 = v82;
						break 'b6;
					}
				} else {
					v57 = v82;
					break 'b6;
				}
			} else {
				v57 = v50;
				break 'b6;
			}
		}
		'b11: {
			v58 = add64(a2, splat64(4u64 as u64));
			v60 = lda_u32(add64(a0, splat64(24u64 as u64)), v24);
			sta_u32(v58, v24, v60);
			sta_u32(add64(a2, splat64(76u64 as u64)), v24, splat(255u32 as u32));
			sta_u32(add64(a2, splat64(80u64 as u64)), v24, splat(14641u32 as u32));
			v66 = add64(a2, splat64(92u64 as u64));
			v68 = lda_u32(add64(a0, splat64(16u64 as u64)), v24);
			sta_u32(v66, v24, v68);
			v70 = add64(a2, splat64(100u64 as u64));
			v72 = lda_u32(add64(a0, splat64(12u64 as u64)), v24);
			sta_u32(v70, v24, add_r(v72, splat(1u32 as u32)));
			v76 = lda_u32(add64(a0, splat64(0u64 as u64)), v24);
			v77 = ceq_r(v76, splat(1414548820u32 as u32));
			v78 = v77;
			v79 = and_r(v24, v78);
			v80 = any(&v79);
			if v80 {
				v91 = lda_u32(add64(a0, splat64(4u64 as u64)), v79);
				v93 = bsl_r(v79, ceq_r(v91, splat(927092801u32 as u32)), v77);
				v96 = v93;
				break 'b11;
			} else {
				v96 = v77;
				break 'b11;
			}
		}
		'b14: {
			v97 = v96;
			v98 = and_r(v24, v97);
			v99 = bic_r(v24, v97);
			v100 = any(&v98);
			if v100 {
				v102 = add64(a0, splat64(60u64 as u64));
				v103 = lda_u32(v102, v98);
				v104 = ceq_r(v103, splat(1u32 as u32));
				sta_u32(add64(a2, splat64(12u64 as u64)), v98, splat(17u32 as u32));
				v107 = add64(a2, splat64(20u64 as u64));
				v109 = lda_u32(add64(a0, splat64(32u64 as u64)), v98);
				sta_u32(v107, v98, v109);
				v111 = add64(a2, splat64(24u64 as u64));
				v113 = lda_u32(add64(a0, splat64(36u64 as u64)), v98);
				sta_u32(v111, v98, v113);
				v115 = add64(a2, splat64(28u64 as u64));
				v117 = lda_u32(add64(a0, splat64(56u64 as u64)), v98);
				sta_u32(v115, v98, v117);
				v119 = add64(a2, splat64(32u64 as u64));
				v120 = lda_u32(v102, v98);
				sta_u32(v119, v98, v120);
				v122 = add64(a2, splat64(36u64 as u64));
				v124 = lda_u32(add64(a0, splat64(64u64 as u64)), v98);
				sta_u32(v122, v98, v124);
				v126 = add64(a2, splat64(40u64 as u64));
				v127 = v104;
				v128 = bic_r(v98, v127);
				sta_u32(v126, v98, bsl_r(v128, splat(15u32 as u32), splat(12u32 as u32)));
				v131 = add64(a2, splat64(44u64 as u64));
				sta_u32(v131, v98, bsl_r(v128, splat(2290649225u32 as u32), splat(2863311531u32 as u32)));
				v134 = add64(a2, splat64(96u64 as u64));
				v136 = lda_u32(add64(a0, splat64(40u64 as u64)), v98);
				sta_u32(v134, v98, v136);
				v139 = lda_u32(add64(a0, splat64(48u64 as u64)), v98);
				v140 = bsl_r(v98, v139, splat(v57 as u32));
				v143 = v140;
				break 'b14;
			} else {
				v143 = splat(v57 as u32);
				break 'b14;
			}
		}
		'b19: {
			v144 = any(&v99);
			if v144 {
				'b21: {
					v147 = lda_u8(add64(a0, splat64(36u64 as u64)), v99);
					v148 = v147;
					v150 = lda_u8(add64(a0, splat64(37u64 as u64)), v99);
					v151 = v150;
					v153 = lda_u8(add64(a0, splat64(38u64 as u64)), v99);
					v154 = v153;
					v156 = orr_r(v148, R(core::array::from_fn(|r| vshlq_u32(v151.0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))));
					v158 = orr_r(v156, R(core::array::from_fn(|r| vshlq_u32(v154.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
					v160 = lda_u8(add64(a0, splat64(10u64 as u64)), v99);
					v163 = orr_r(v158, R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))))));
					if v144 {
						(v175, v176) = (0u32, v163);
						'l20: loop {
							v180 = lda_u8(add64(a0, splat64(((32u32.wrapping_add(v175) as u64)) as u64)), v99);
							v181 = v180;
							v183 = 16u32.wrapping_add(4u32.wrapping_mul(v175));
							v185 = orr_r(v176, R(core::array::from_fn(|r| vshlq_u32(v181.0[r], vdupq_n_s32((((v183 as u32) % 32) as i32))))));
							if v144 {
								v214 = v175.wrapping_add(1u32);
								if v144 {
									if ((v214 < 4u32)) {
										(v175, v176) = (v214, v185);
										continue 'l20;
									} else {
										v187 = v185;
										break 'b21;
									}
								} else {
									v187 = v185;
									break 'b21;
								}
							} else {
								v187 = v185;
								break 'b21;
							}
						}
					} else {
						v187 = v163;
						break 'b21;
					}
				}
				'b32: {
					sta_u32(add64(a2, splat64(12u64 as u64)), v99, splat(16u32 as u32));
					sta_u32(add64(a2, splat64(16u64 as u64)), v99, v187);
					v192 = add64(a2, splat64(20u64 as u64));
					v194 = lda_u32(add64(a0, splat64(44u64 as u64)), v99);
					sta_u32(v192, v99, v194);
					sta_u32(add64(a2, splat64(24u64 as u64)), v99, splat(1u32 as u32));
					v198 = add64(a2, splat64(28u64 as u64));
					v199 = add_r(splat(1u32 as u32), v148);
					sta_u32(v198, v99, v199);
					v201 = add64(a2, splat64(32u64 as u64));
					v202 = add_r(v199, v151);
					sta_u32(v201, v99, v202);
					v204 = add64(a2, splat64(36u64 as u64));
					sta_u32(v204, v99, add_r(v202, v154));
					v207 = add64(a2, splat64(40u64 as u64));
					v209 = lda_u32(add64(a0, splat64(40u64 as u64)), v99);
					sta_u32(v207, v99, v209);
					if v144 {
						(v222, v223) = (0u32, splat(v29 as u32));
						'l31: loop {
							v227 = add64(a2, splat64((((11u32.wrapping_add(v222) as u64)).wrapping_mul(4u64)) as u64));
							v232 = lda_u32(add64(a0, splat64(((48u32.wrapping_add(4u32.wrapping_mul(v222)) as u64)) as u64)), v99);
							v233 = bsl_r(v99, v232, v223);
							sta_u32(v227, v99, v233);
							if v144 {
								v246 = v222.wrapping_add(1u32);
								if v144 {
									if ((v246 < 8u32)) {
										(v222, v223) = (v246, v233);
										continue 'l31;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							} else {
								break 'b32;
							}
						}
					} else {
						break 'b32;
					}
				}
				v236 = add64(a2, splat64(96u64 as u64));
				v238 = lda_u32(add64(a0, splat64(80u64 as u64)), v99);
				sta_u32(v236, v99, v238);
				v241 = lda_u32(add64(a0, splat64(84u64 as u64)), v99);
				v242 = bsl_r(v99, v241, v143);
				v166 = v242;
				break 'b19;
			} else {
				v166 = v143;
				break 'b19;
			}
		}
		'b28: {
			v167 = add64(a2, splat64(120u64 as u64));
			v170 = lt64(cat_w(v166, R([vdupq_n_u32(0); 1])), a1);
			v171 = and_r(v24, v170);
			v172 = bic_r(v24, v170);
			v173 = any(&v171);
			if v173 {
				v256 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v166, splat(7u32 as u32)).0[r], vdupq_n_s32(-3)))), splat(8u32 as u32));
				v259 = v256;
				break 'b28;
			} else {
				v259 = splat(v29 as u32);
				break 'b28;
			}
		}
		sta_u32(v167, v24, bsl_r(v172, splat(0u32 as u32), v259));
		return ;
	}
}

/// `sk_clear_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25a376f8ef026fe4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<1>, a5: u32) {
	let mut v1: R<1>;
	let mut v23: u8;
	let mut v24: u32;
	let mut v27: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v44: u64;
	let mut v59: bool;
	let mut v52: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: u64;
	let mut v75: R<1>;
	'b3: {
		v1 = k;
		if ((a3.wrapping_sub(a2) >= 2u32)) {
			v23 = (((a1.wrapping_add(((a2.wrapping_add(1u32) as u64))) as u64)) as *const u8).read_unaligned();
			v24 = (v23 as u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = 4294967295u32;
			break 'b3;
		}
	}
	'b7: {
		if ((v27 == 1u32)) {
			(v34, v35) = (v1, a4);
			'l6: loop {
				v36 = any(&v34);
				if v36 {
					v39 = clt_r(v35, splat(4096u32 as u32));
					v40 = and_r(v34, v39);
					v41 = any(&v40);
					if v41 {
						v44 = a0.wrapping_add(2384u64);
						{ let i = words1(v35); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						if v41 {
							v52 = bsl_r(v40, add_r(v35, splat(a5 as u32)), v35);
							(v34, v35) = (v40, v52);
							continue 'l6;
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
	}
	if ((v27 == 3u32)) {
		(v57, v58) = (v1, a4);
		'l14: loop {
			v59 = any(&v57);
			if v59 {
				v62 = clt_r(v58, splat(8192u32 as u32));
				v63 = and_r(v57, v62);
				v64 = any(&v63);
				if v64 {
					v67 = a0.wrapping_add(51536u64);
					{ let i = words1(v58); stj_u32(v63, splat(0u32 as u32), |j| ((0u64.wrapping_add((v67 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					if v64 {
						v75 = bsl_r(v63, add_r(v58, splat(a5 as u32)), v58);
						(v57, v58) = (v63, v75);
						continue 'l14;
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

/// `cache_commit_commit_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i263e71c68bb2fc9f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = if76af3583975c8dd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `refs_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26400599388cfa92(cx: Cx) {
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
	i60997725891da7c8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `order_passes`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26773935a0474095(cx: Cx) {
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
	i2d298ad5f678c8a9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_segments_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26778bc6039cb38b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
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
								v127 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v61, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = ia2570aba3906457d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, v142, v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words1(v147)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
						if v62 {
							v151 = v77.wrapping_add(1u32);
							if v62 {
								if ((v151 < v47)) {
									(v77, v78, v79) = (v151, v108, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i268e7f65c3cb2213(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v35: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 15] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 15] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i4f3de8361574e508(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v29 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v31 = clt_r(v24, v29);
			v32 = bic_r(v0, v31);
			v33 = bsl_r(v32, v29, v24);
			v37 = v33;
			break 'b3;
		} else {
			v35 = iacd0c9daa7c1be14(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `one_level`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26af5f92575875d6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v15: bool;
	let mut v19: i64;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v54: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v86: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v80: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v122: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v115: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v157: R<1>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v233: R<1>;
	let mut v251: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v270: R<1>;
	let mut v271: R<2>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v282: R<1>;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v15 = false;
		v19 = 0i64;
		v20 = (l64(a0)[first(&v3) & 15] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v3, v22);
		v24 = (l64(a1)[first(&v3) & 15] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v3, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v31 = add64(a0, splat64(184u64 as u64));
			v32 = lda_u64(v31, v3);
			v34 = lda_u32(add64(v32, splat64(0u64 as u64)), v3);
			v35 = sub_r(v34, splat(1u32 as u32));
			v36 = lda_u64(a1, v3);
			v37 = add64(a1, splat64(36u64 as u64));
			v38 = lda_u32(v37, v3);
			v43 = lda_u32(add64(v36, cat_w(add_r(v38, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v3);
			v44 = add_r(a2, splat(1u32 as u32));
			v45 = lda_u64(v31, v3);
			v46 = ib86a034429347d90(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v3, v45, v35);
			(v52, v53) = (v3, a2);
			'l3: loop {
				'b9: {
					v54 = any(&v52);
					if v54 {
						'b10: {
							v56 = cgt_r(v53, splat(0u32 as u32));
							v57 = v56;
							v58 = and_r(v52, v57);
							v59 = any(&v58);
							if v59 {
								v62 = lda_u64(a1, v58);
								v63 = lda_u32(v37, v58);
								v69 = lda_u32(add64(v62, cat_w(add_r(v63, mul_r(splat(4u32 as u32), sub_r(v53, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v58);
								v70 = i0bd5199a303d3c29(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v58, a0, v46, v35, v69, v43);
								v71 = bsl_r(v58, v70, v56);
								v74 = v71;
								break 'b10;
							} else {
								v74 = v56;
								break 'b10;
							}
						}
						v75 = v74;
						v76 = and_r(v52, v75);
						v77 = any(&v76);
						if v77 {
							v80 = bsl_r(v76, sub_r(v53, splat(1u32 as u32)), v53);
							(v52, v53) = (v76, v80);
							continue 'l3;
						} else {
							(v83, v84, v85) = (v3, v44, splat(v10 as u32));
							break 'b9;
						}
					} else {
						(v83, v84, v85) = (v3, v44, splat(v10 as u32));
						break 'b9;
					}
				}
				'l9: loop {
					'b17: {
						v86 = any(&v83);
						if v86 {
							'b18: {
								v88 = lda_u64(a1, v83);
								v90 = lda_u32(add64(v88, splat64(0u64 as u64)), v83);
								v91 = bsl_r(v83, v90, v85);
								v92 = clt_r(v84, v91);
								v93 = v92;
								v94 = and_r(v83, v93);
								v95 = any(&v94);
								if v95 {
									v98 = lda_u64(a1, v94);
									v99 = lda_u32(v37, v94);
									v104 = lda_u32(add64(v98, cat_w(add_r(v99, mul_r(splat(4u32 as u32), v84)), R([vdupq_n_u32(0); 1]))), v94);
									v105 = i0bd5199a303d3c29(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v94, a0, v46, v35, v104, v43);
									v106 = bsl_r(v94, v105, v92);
									v109 = v106;
									break 'b18;
								} else {
									v109 = v92;
									break 'b18;
								}
							}
							v110 = v109;
							v111 = and_r(v83, v110);
							v112 = any(&v111);
							if v112 {
								v115 = bsl_r(v111, add_r(v84, splat(1u32 as u32)), v84);
								(v83, v84, v85) = (v111, v115, v91);
								continue 'l9;
							} else {
								(v118, v119, v120, v121) = (v3, v53, splat(if v15 { u32::MAX } else { 0 }), v7);
								break 'b17;
							}
						} else {
							(v118, v119, v120, v121) = (v3, v53, splat(if v15 { u32::MAX } else { 0 }), v7);
							break 'b17;
						}
					}
					'l17: loop {
						'b25: {
							v122 = any(&v118);
							if v122 {
								v130 = clt_r(v119, v84);
								v131 = and_r(v118, v130);
								v132 = any(&v131);
								if v132 {
									v135 = cne_r(v119, a2);
									v136 = v135;
									v137 = and_r(v131, v136);
									v138 = lda_u64(a1, v137);
									v140 = lda_u32(add64(a1, splat64(40u64 as u64)), v137);
									v145 = lda_u32(add64(v138, cat_w(add_r(v140, mul_r(splat(4u32 as u32), v119)), R([vdupq_n_u32(0); 1]))), v137);
									v148 = and_r(v135, ceq_r(v145, splat(1u32 as u32)));
									v149 = and_r(v131, v148);
									v150 = bsl_r(v149, splat(if false { u32::MAX } else { 0 }), v120);
									v151 = orr_r(v121, v149);
									v152 = bic_r(v131, v151);
									v153 = any(&v152);
									if v153 {
										v157 = bsl_r(v152, add_r(v119, splat(1u32 as u32)), v119);
										(v118, v119, v120, v121) = (v152, v157, v150, v151);
										continue 'l17;
									} else {
										(v124, v125) = (v151, v150);
										break 'b25;
									}
								} else {
									(v124, v125) = (v121, v120);
									break 'b25;
								}
							} else {
								(v124, v125) = (v121, v120);
								break 'b25;
							}
						}
						v126 = bic_r(v3, v124);
						v127 = any(&v126);
						if v127 {
							'b32: {
								v160 = fla((cx.fp as u64).wrapping_add(10240), 352);
								v161 = add64(a0, splat64(200u64 as u64));
								v162 = lda_u32(v161, v126);
								v164 = lda_u64(add64(a0, splat64(176u64 as u64)), v126);
								v165 = fla((cx.fp as u64).wrapping_add(21504), 352);
								v166 = (l64(a0)[first(&v126) & 15] as u64);
								v168 = eq64(a0, splat64(v166 as u64));
								v169 = bic_r(v126, v168);
								v170 = (l64(v164)[first(&v126) & 15] as u64);
								v172 = eq64(v164, splat64(v170 as u64));
								v173 = bic_r(v126, v172);
								v174 = orr_r(v169, v173);
								v175 = any(&v174);
								if v175 {
									if626ab54d3b8adf9(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v126, a0, v162, v164, v43, v46, v35);
									v179 = fla((cx.fp as u64).wrapping_add(64000), 352);
									cpyb((cx.fp as u64).wrapping_add(21504), (cx.fp as u64).wrapping_add(64000), &v126, 352);
									break 'b32;
								} else {
									i435f884455d8a5e1(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v126, v166, v162, v170, v43, v46, v35);
									v183 = fla((cx.fp as u64).wrapping_add(64000), 352);
									cpyb((cx.fp as u64).wrapping_add(21504), (cx.fp as u64).wrapping_add(64000), &v126, 352);
									break 'b32;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(21504), &v126, 352);
							v187 = i46bc443e66757aa6(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v126, v160);
							(v189, v190, v191, v192, v193) = (v126, v187, splat64(v19 as u64), v124, v125);
							'l33: loop {
								'b38: {
									v194 = any(&v189);
									if v194 {
										v202 = cne_r(v190, splat(4294967295u32 as u32));
										v203 = and_r(v189, v202);
										v204 = any(&v203);
										if v204 {
											'b41: {
												v207 = lda_u32(v161, v203);
												v208 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v203, a0, v207, v190);
												v209 = fla((cx.fp as u64).wrapping_add(40704), 80);
												v210 = (l64(a0)[first(&v203) & 15] as u64);
												v212 = eq64(a0, splat64(v210 as u64));
												v213 = bic_r(v203, v212);
												v214 = any(&v213);
												if v214 {
													i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v203, a0, v208);
													v218 = fla((cx.fp as u64).wrapping_add(52736), 80);
													cpyb((cx.fp as u64).wrapping_add(40704), (cx.fp as u64).wrapping_add(52736), &v203, 80);
													break 'b41;
												} else {
													idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v203, v210, v208);
													v222 = fla((cx.fp as u64).wrapping_add(52736), 80);
													cpyb((cx.fp as u64).wrapping_add(40704), (cx.fp as u64).wrapping_add(52736), &v203, 80);
													break 'b41;
												}
											}
											v225 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v203, v209, v190, v35);
											v226 = bsl_w(v203, v225, v191);
											(v228, v229, v230) = (v203, v53, splat(if false { u32::MAX } else { 0 }));
											'l42: loop {
												'b47: {
													v231 = any(&v228);
													if v231 {
														v243 = clt_r(v229, v84);
														v246 = and_r(v243, ceq_r(v230, R([vdupq_n_u32(0); 1])));
														v247 = and_r(v228, v246);
														v248 = any(&v247);
														if v248 {
															'b52: {
																v251 = lda_u64(a1, v247);
																v253 = lda_u32(add64(a1, splat64(40u64 as u64)), v247);
																v254 = mul_r(splat(4u32 as u32), v229);
																v258 = lda_u32(add64(v251, cat_w(add_r(v253, v254), R([vdupq_n_u32(0); 1]))), v247);
																v259 = cne_r(v258, splat(1u32 as u32));
																v260 = v259;
																v261 = and_r(v247, v260);
																v262 = any(&v261);
																if v262 {
																	v265 = lda_u64(a1, v261);
																	v266 = lda_u32(v37, v261);
																	v270 = lda_u32(add64(v265, cat_w(add_r(v266, v254), R([vdupq_n_u32(0); 1]))), v261);
																	v271 = i676eefb47ed8be67(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v261, a0, v270, v35);
																	v273 = bsl_r(v261, eq64(v271, v226), v259);
																	v276 = v273;
																	break 'b52;
																} else {
																	v276 = v259;
																	break 'b52;
																}
															}
															v277 = bsl_r(v247, v276, v230);
															v278 = bic_r(v247, v192);
															v279 = any(&v278);
															if v279 {
																v282 = bsl_r(v278, add_r(v229, splat(1u32 as u32)), v229);
																(v228, v229, v230) = (v278, v282, v277);
																continue 'l42;
															} else {
																v233 = v277;
																break 'b47;
															}
														} else {
															v233 = v230;
															break 'b47;
														}
													} else {
														v233 = v230;
														break 'b47;
													}
												}
												v234 = bic_r(v203, v192);
												v236 = ceq_r(v233, R([vdupq_n_u32(0); 1]));
												v237 = and_r(v234, v236);
												v238 = bsl_r(v237, splat(if false { u32::MAX } else { 0 }), v193);
												v239 = orr_r(v192, v237);
												v240 = bic_r(v203, v239);
												v241 = any(&v240);
												if v241 {
													v285 = i46bc443e66757aa6(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v240, v160);
													v286 = bsl_r(v240, v285, v190);
													(v189, v190, v191, v192, v193) = (v240, v286, v226, v239, v238);
													continue 'l33;
												} else {
													(v196, v197) = (v239, v238);
													break 'b38;
												}
											}
										} else {
											(v196, v197) = (v192, v193);
											break 'b38;
										}
									} else {
										(v196, v197) = (v192, v193);
										break 'b38;
									}
								}
								v198 = bic_r(v126, v196);
								v199 = bsl_r(v198, splat(if true { u32::MAX } else { 0 }), v197);
								v50 = v199;
								break 'b4;
							}
						} else {
							v50 = v125;
							break 'b4;
						}
					}
				}
			}
		} else {
			v48 = i2df04272301fe453(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v20, v24, a2);
			v50 = v48;
			break 'b4;
		}
	}
	return v50;
}

/// `own_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i272e013a5d77e561(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v3: R<1>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v55: R<2>;
	'b3: {
		v3 = k;
		v12 = fla((cx.fp as u64).wrapping_add(6912), 240);
		{ let i = words1(iota(0)); stj_u64(v3, a1, |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
		v14 = fla((cx.fp as u64).wrapping_add(6920), 240);
		{ let i = words1(iota(0)); stj_u64(v3, add64(a1, splat64(((((623u32 & ((!63u32)))) as u64)) as u64)), |j| (((cx.fp as u64).wrapping_add(6920)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
		v20 = fla((cx.fp as u64).wrapping_add(6928), 240);
		v22 = lda_u64(add64(a1, splat64(336u64 as u64)), v3);
		{ let i = words1(iota(0)); stj_u32(v3, (lo::<1, 2>(v22)), |j| (((cx.fp as u64).wrapping_add(6928)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
		v25 = fla((cx.fp as u64).wrapping_add(6932), 240);
		v27 = lda_u32(add64(a0, splat64(204u64 as u64)), v3);
		v28 = fla((cx.fp as u64).wrapping_add(14592), 64);
		v29 = (l64(a1)[first(&v3) & 15] as u64);
		v31 = eq64(a1, splat64(v29 as u64));
		v32 = bic_r(v3, v31);
		v33 = any(&v32);
		if v33 {
			iac65ed64d893059b(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, a1, v27);
			v36 = fla((cx.fp as u64).wrapping_add(27648), 64);
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(27648), &v3, 64);
			break 'b3;
		} else {
			i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, v29, v27);
			v40 = fla((cx.fp as u64).wrapping_add(27648), 64);
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(27648), &v3, 64);
			break 'b3;
		}
	}
	v44 = ld_u32(((cx.fp as u64).wrapping_add(14592).wrapping_add(60u64)) as *const u8, iota(0), 64);
	{ let i = words1(iota(0)); stj_u32(v3, v44, |j| (((cx.fp as u64).wrapping_add(6932)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	v46 = fla((cx.fp as u64).wrapping_add(6936), 240);
	v48 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
	v50 = lda_u32(add64(v48, splat64(12u64 as u64)), v3);
	{ let i = words1(iota(0)); stj_u8(v3, and_r(cne_r(v50, splat(0u32 as u32)), splat(1)), |j| (((cx.fp as u64).wrapping_add(6936)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(6912).wrapping_add(32u64), iota(0), 240), l64(a0), &v3, 208);
	v55 = fla((cx.fp as u64).wrapping_add(16896), 240);
	cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(6912), &v3, 240);
	return ;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2748db4f2d84bf73(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v46: R<2>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v17 = eor_r(a2, a3);
			v18 = lo::<1, 2>(v17);
			v20 = lo::<1, 2>(shr64(v17, (32u64 as u32) % 64));
			v21 = R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
			v23 = orr_r(v21, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v24 = R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
			v26 = orr_r(v24, R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v27 = eor_r(v18, v23);
			v29 = mul_r(v27, splat(((18446744072069020081u64 as u32)) as u32));
			v30 = eor_r(v20, v26);
			v32 = mul_r(v30, splat(((18446744071661406839u64 as u32)) as u32));
			v34 = eor_r(v29, R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
			v36 = eor_r(v32, R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
			v38 = eor_r(v34, R(core::array::from_fn(|r| vshlq_u32(v36.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v40 = eor_r(v36, R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v41 = cat_w(v38, R([vdupq_n_u32(0); 1]));
			v44 = orr_r(shl64(cat_w(v40, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v41);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v11, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `rows_init`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27653806b75e39bd(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: u32, a5: u32) {
	let mut v0: R<1>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v29: u64;
	let mut v30: u32;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v52: i32;
	let mut v55: i32;
	let mut v57: bool;
	let mut v59: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a4)) {
			v21 = 0u32;
			'l3: loop {
				'b7: {
					v22 = v21.wrapping_mul(776u32);
					v23 = add_r(a2, splat(v22 as u32));
					v24 = add_r(v23, splat(0u32 as u32));
					v26 = add64(splat64(a0 as u64), cat_w(v24, R([vdupq_n_u32(0); 1])));
					v29 = a3.wrapping_add((((v21 as u64)).wrapping_mul(4u64)));
					v30 = (((v29 as u64)) as *const u32).read_unaligned();
					{ let i = words1(v24); stj_u32(v0, splat(((v30 & 255u32)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v33 = add_r(v23, splat(4u32 as u32));
					v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 1])));
					v36 = (((v29 as u64)) as *const u32).read_unaligned();
					if ((v36 == 65540u32)) {
						v52 = (2147483648u32 as i32);
						v55 = v52;
						break 'b7;
					} else {
						v55 = (0i64 as i32);
						break 'b7;
					}
				}
				{ let i = words1(v33); stj_u32(v0, splat(v55 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v57 = any(&v0);
				if v57 {
					v59 = v21.wrapping_add(1u32);
					if v57 {
						if ((v59 < a4)) {
							v21 = v59;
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
	v39 = add_r(a1, splat(8u32 as u32));
	{ let i = words1(v39); stj_u32(v0, splat(a5 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v43 = add_r(a1, splat(20u32 as u32));
	{ let i = words1(v43); stj_u32(v0, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	i5ee344bfe84cbff9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

/// `src_diff`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27973287a512b649(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v8: i32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v67: R<1>;
	let mut v86: R<1>;
	'b5: {
		v2 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0i32;
		v11 = (l64(a0)[first(&v2) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v17 = add64(a0, splat64(176u64 as u64));
				v18 = lda_u64(v17, v2);
				v20 = ne64(v18, splat64(0u64 as u64));
				v21 = and_r(v2, v20);
				v22 = any(&v21);
				if v22 {
					v28 = lda_u64(v17, v21);
					v30 = lda_u64(add64(v28, splat64(600u64 as u64)), v21);
					v36 = lda_u32(add64(v28, add64(v30, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v21);
					(v39, v40) = (v21, v36);
					break 'b6;
				} else {
					(v39, v40) = (v5, splat(v8 as u32));
					break 'b6;
				}
			}
			v41 = bic_r(v2, v39);
			v42 = any(&v41);
			if v42 {
				'b13: {
					v44 = fla((cx.fp as u64).wrapping_add(7424), 80);
					v45 = fla((cx.fp as u64).wrapping_add(6912), 4);
					v46 = fla((cx.fp as u64).wrapping_add(7168), 1);
					v47 = fla((cx.fp as u64).wrapping_add(9984), 80);
					ifd02c2c8c73ff25c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v41, a0, a1, v45, v46);
					v49 = fla((cx.fp as u64).wrapping_add(29184), 80);
					cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(29184), &v41, 80);
					cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(9984), &v41, 80);
					v52 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7168)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
					v53 = v52;
					v54 = bic_r(v41, v53);
					v55 = any(&v54);
					if v55 {
						'b14: {
							v58 = fla((cx.fp as u64).wrapping_add(7488), 80);
							v59 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7488)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
							v60 = v59;
							v61 = and_r(v54, v60);
							v62 = bic_r(v54, v60);
							v63 = any(&v61);
							if v63 {
								v69 = ld_u64(((cx.fp as u64).wrapping_add(7424)) as *const u8, iota(0), 80);
								v70 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(6912)) as *const u32).add(16 * r))));
								v71 = fla((cx.fp as u64).wrapping_add(7468), 80);
								v72 = ld_u32(((cx.fp as u64).wrapping_add(7468)) as *const u8, iota(0), 80);
								v73 = sub_r(v70, v72);
								v75 = lda_u64(add64(v69, splat64(600u64 as u64)), v61);
								v81 = lda_u32(add64(v69, add64(v75, cat_w(mul_r(splat(4u32 as u32), v73), R([vdupq_n_u32(0); 1])))), v61);
								v84 = v81;
								break 'b14;
							} else {
								v84 = splat(v8 as u32);
								break 'b14;
							}
						}
						v86 = bsl_r(v54, bsl_r(v62, splat((1i64 as i32) as u32), v84), splat((-1i64 as i32) as u32));
						v66 = v86;
						break 'b13;
					} else {
						v66 = splat((-1i64 as i32) as u32);
						break 'b13;
					}
				}
				v67 = bsl_r(v41, v66, v40);
				v26 = v67;
				break 'b5;
			} else {
				v26 = v40;
				break 'b5;
			}
		} else {
			v24 = if078ecd567ed7205(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

