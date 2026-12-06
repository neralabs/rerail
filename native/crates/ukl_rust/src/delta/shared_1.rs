//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `semi_group`, called.
pub(super) unsafe fn i0056016e4375372c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<2>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<2>;
	let mut v19: u32;
	let mut v28: i32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v50: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v64: u64;
	let mut v65: u32;
	let mut v66: bool;
	let mut v68: bool;
	let mut v71: bool;
	let mut v75: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v72: bool;
	let mut v79: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v84: bool;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v128: i32;
	let mut v129: u32;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v170: bool;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v188: u32;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v174: u32;
	let mut v175: u32;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v163: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v227: u64;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v214: u32;
	let mut v216: u32;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v235: u32;
	let mut v236: R<4>;
	let mut v238: u32;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v224: R<2>;
	let mut v247: u64;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v264: bool;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v272: R<2>;
	let mut v273: R<4>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v408: bool;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v410: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v421: R<4>;
	let mut v423: R<4>;
	let mut v425: u32;
	let mut v427: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v432: u32;
	let mut v433: bool;
	let mut v434: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v412: u32;
	let mut v413: R<2>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v453: u32;
	let mut v455: u32;
	let mut v456: R<4>;
	let mut v458: R<2>;
	let mut v461: R<2>;
	let mut v297: R<2>;
	let mut v298: R<4>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<4>;
	let mut v305: R<4>;
	let mut v308: R<4>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<4>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v463: R<2>;
	let mut v464: R<4>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<4>;
	let mut v475: R<4>;
	let mut v478: R<4>;
	let mut v479: R<2>;
	let mut v480: R<4>;
	let mut v484: R<4>;
	let mut v485: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<4>;
	let mut v495: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<4>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v519: u64;
	let mut v520: R<2>;
	let mut v356: u64;
	let mut v357: u32;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v330: u32;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v347: u64;
	let mut v348: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v376: u32;
	let mut v377: R<2>;
	let mut v378: R<4>;
	let mut v380: R<4>;
	let mut v382: R<4>;
	let mut v384: R<2>;
	let mut v535: u32;
	let mut v537: u32;
	let mut v538: R<4>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<4>;
	let mut v338: R<4>;
	let mut v340: R<4>;
	let mut v390: R<4>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v394: R<4>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v557: u64;
	let mut v542: R<4>;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v546: R<4>;
	let mut v547: R<2>;
	let mut v549: R<2>;
	let mut v550: R<4>;
	let mut v551: R<2>;
	let mut v553: R<2>;
	let mut v363: u32;
	let mut v400: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v563: R<2>;
	let mut v566: R<2>;
	let mut v366: u32;
	'b5: {
		v3 = k;
		v19 = 0u32;
		v28 = 0i32;
		v34 = (cx.fp as u64).wrapping_add(7936);
		v35 = (cx.fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 8);
		v37 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v35 as u64)) as *mut u32).write_unaligned(((v37 as u32)));
		v40 = (cx.fp as u64).wrapping_add(19204);
		v42 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v40 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		v45 = (cx.fp as u64).wrapping_add(19456);
		core::ptr::copy((v35 as u64) as *const u8, (v45 as u64) as *mut u8, 8);
		v47 = (cx.fp as u64).wrapping_add(8192);
		core::ptr::copy((v45 as u64) as *const u8, (v47 as u64) as *mut u8, 8);
		core::ptr::copy((v47 as u64) as *const u8, (v34 as u64) as *mut u8, 8);
		v50 = (cx.fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 8);
		v53 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v35 as u64)) as *mut u32).write_unaligned(((v53 as u32)));
		v57 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v40 as u64)) as *mut u32).write_unaligned(((v57 as u32)));
		core::ptr::copy((v35 as u64) as *const u8, (v45 as u64) as *mut u8, 8);
		v61 = (cx.fp as u64).wrapping_add(8704);
		core::ptr::copy((v45 as u64) as *const u8, (v61 as u64) as *mut u8, 8);
		core::ptr::copy((v61 as u64) as *const u8, (v50 as u64) as *mut u8, 8);
		v64 = (cx.fp as u64).wrapping_add(7940);
		v65 = (((v64 as u64)) as *const u32).read_unaligned();
		v66 = (v65 != 4294967295u32);
		if v66 {
			v68 = (!a2);
			if v68 {
				v71 = v68;
				break 'b5;
			} else {
				v75 = (cx.fp as u64).wrapping_add(8452);
				v76 = (((v75 as u64)) as *const u32).read_unaligned();
				v77 = (v76 != 4294967295u32);
				v71 = v77;
				break 'b5;
			}
		} else {
			v71 = v66;
			break 'b5;
		}
	}
	'b8: {
		v72 = (a5 != 0u64);
		if v72 {
			v79 = (cx.fp as u64).wrapping_add(8452);
			v80 = (((v79 as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 4294967295u32);
			v84 = v81;
			break 'b8;
		} else {
			v84 = v72;
			break 'b8;
		}
	}
	'b11: {
		v85 = fla((cx.fp as u64).wrapping_add(9472), 24);
		v86 = fla((cx.fp as u64).wrapping_add(10240), 24);
		ic887e4191bc74a4d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v34);
		v88 = fla((cx.fp as u64).wrapping_add(31232), 24);
		cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(10240), &v3, 24);
		v91 = fla((cx.fp as u64).wrapping_add(11008), 24);
		v92 = fla((cx.fp as u64).wrapping_add(11776), 24);
		ic887e4191bc74a4d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v50);
		cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(11008), (cx.fp as u64).wrapping_add(11776), &v3, 24);
		v96 = splat(if v71 { u32::MAX } else { 0 });
		v97 = and_r(v3, v96);
		v98 = bic_r(v3, v96);
		v99 = fla((cx.fp as u64).wrapping_add(9488), 24);
		v100 = ld_u32(((cx.fp as u64).wrapping_add(9488)) as *const u8, iota(0), 24);
		v101 = bsl_r(v98, splat(0u32 as u32), v100);
		if a2 {
			v103 = splat(if v84 { u32::MAX } else { 0 });
			v104 = bic_r(v3, v103);
			v105 = and_r(v104, v96);
			v106 = fla((cx.fp as u64).wrapping_add(9492), 24);
			v107 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
			v110 = orr_r(splat(if v84 { u32::MAX } else { 0 }), and_r(splat(if v71 { u32::MAX } else { 0 }), ceq_r(v107, R([vdupq_n_u32(0); 2]))));
			v113 = v110;
			break 'b11;
		} else {
			v113 = splat(if a2 { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	v114 = v113;
	v115 = and_r(v3, v114);
	v116 = bic_r(v3, v114);
	v117 = fla((cx.fp as u64).wrapping_add(11024), 24);
	v118 = ld_u32(((cx.fp as u64).wrapping_add(11024)) as *const u8, iota(0), 24);
	v119 = bsl_r(v116, splat(0u32 as u32), v118);
	v120 = (v71 & a2);
	v121 = splat(if v120 { u32::MAX } else { 0 });
	v122 = and_r(v3, v121);
	v123 = fla((cx.fp as u64).wrapping_add(9492), 24);
	v124 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
	v126 = and_r(splat(if v120 { u32::MAX } else { 0 }), ceq_r(v124, R([vdupq_n_u32(0); 2])));
	v128 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v129 = (v128 as u32);
	(v131, v132, v133) = (v3, a6, splat(0u32 as u32));
	'l12: loop {
		'b17: {
			v134 = any(&v131);
			if v134 {
				v137 = clt_r(v132, v101);
				v138 = and_r(v131, v137);
				v139 = any(&v138);
				if v139 {
					'b22: {
						v142 = ic40c79dcff96c636(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v138, splat64(a0 as u64), v85, v132);
						v143 = cne_r(v142, splat(4294967295u32 as u32));
						v144 = v143;
						v145 = and_r(v138, v144);
						v146 = any(&v145);
						if v146 {
							v149 = fla((cx.fp as u64).wrapping_add(14336), 4);
							v150 = i5559a1e509bbc387(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v145, splat64(a0 as u64), a1, a2, v142, v149);
							v152 = bsl_r(v145, cne_r(v150, splat((0i64 as i32) as u32)), v143);
							v155 = v152;
							break 'b22;
						} else {
							v155 = v143;
							break 'b22;
						}
					}
					v156 = v155;
					v157 = bic_r(v138, v156);
					v160 = bsl_r(v138, add_r(v133, bsl_r(v157, splat(0u32 as u32), splat(1u32 as u32))), v133);
					if v139 {
						v163 = bsl_r(v138, add_r(v132, splat(a7 as u32)), v132);
						(v131, v132, v133) = (v138, v163, v160);
						continue 'l12;
					} else {
						(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v160);
						break 'b17;
					}
				} else {
					(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v133);
					break 'b17;
				}
			} else {
				(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v133);
				break 'b17;
			}
		}
		'l17: loop {
			'b25: {
				v170 = any(&v166);
				if v170 {
					v182 = clt_r(v167, v119);
					v183 = and_r(v166, v182);
					v184 = any(&v183);
					if v184 {
						'b34: {
							v188 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v189 = fla((cx.fp as u64).wrapping_add(14336), 8);
							v190 = i42801e24e56ad514(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v183, splat64(a0 as u64), v91, splat64(v50 as u64), v188, v167, v189);
							v194 = ceq_r(v190, splat((0i64 as i32) as u32));
							v195 = and_r(v183, v194);
							v196 = bic_r(v183, v195);
							v197 = any(&v196);
							if v197 {
								v200 = splat(if v84 { u32::MAX } else { 0 });
								v201 = bic_r(v196, v200);
								v204 = bsl_r(v196, add_r(v168, bsl_r(v201, splat(0u32 as u32), splat(1u32 as u32))), v168);
								v205 = v126;
								v206 = and_r(v196, v205);
								v207 = any(&v206);
								if v207 {
									v214 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v216 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v217 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									v218 = i56748bddd786333b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v206, a0, v34, v214, v216, v217, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v129);
									v220 = bsl_r(v206, add_r(v169, v218), v169);
									(v210, v211) = (v204, v220);
									break 'b34;
								} else {
									(v210, v211) = (v204, v169);
									break 'b34;
								}
							} else {
								(v210, v211) = (v168, v169);
								break 'b34;
							}
						}
						if v184 {
							v224 = bsl_r(v183, add_r(v167, splat(a7 as u32)), v167);
							(v166, v167, v168, v169) = (v183, v224, v210, v211);
							continue 'l17;
						} else {
							(v172, v173) = (v211, v210);
							break 'b25;
						}
					} else {
						(v172, v173) = (v169, v168);
						break 'b25;
					}
				} else {
					(v172, v173) = (v169, v168);
					break 'b25;
				}
			}
			'b37: {
				v174 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v172, a6, a7, a8);
				v175 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v173, a6, a7, a8);
				v177 = ceq_r(a6, splat(0u32 as u32));
				v178 = and_r(v3, v177);
				v179 = any(&v178);
				if v179 {
					'b40: {
						v227 = a9.wrapping_add(0u64);
						v228 = and_r(v178, v96);
						v229 = bic_r(v178, v96);
						v230 = any(&v228);
						if v230 {
							v241 = i792c6eec1cd60777(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v228, a3, v174);
							v244 = v241;
							break 'b40;
						} else {
							v244 = splat(v19 as u32);
							break 'b40;
						}
					}
					'b46: {
						(((v227 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v229, splat(4294967295u32 as u32), v244))[last(&v178)] as u32));
						v247 = a9.wrapping_add(4u64);
						v248 = splat(if v84 { u32::MAX } else { 0 });
						v249 = and_r(v178, v248);
						v250 = bic_r(v178, v248);
						v251 = any(&v249);
						if v251 {
							v253 = i792c6eec1cd60777(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v249, a5, v175);
							v256 = v253;
							break 'b46;
						} else {
							v256 = splat(v19 as u32);
							break 'b46;
						}
					}
					(((v247 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v250, splat(4294967295u32 as u32), v256))[last(&v178)] as u32));
					break 'b37;
				} else {
					break 'b37;
				}
			}
			v235 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v236 = fla((cx.fp as u64).wrapping_add(14336), 4);
			v238 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			{ let i = words2(iota(0)); stj_u32(v3, splat(v238 as u32), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v260, v261, v262, v263) = (v3, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
			'l41: loop {
				'b49: {
					v264 = any(&v260);
					if v264 {
						v267 = clt_r(v261, v101);
						v268 = and_r(v260, v267);
						v269 = any(&v268);
						if v269 {
							'b54: {
								v272 = add_r(v261, a6);
								v273 = fla((cx.fp as u64).wrapping_add(15872), 4);
								{ let i = words2(iota(0)); stj_u32(v268, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v276 = clt_r(v272, v101);
								v277 = and_r(v268, v276);
								v278 = bic_r(v268, v276);
								v279 = any(&v277);
								if v279 {
									v282 = ic40c79dcff96c636(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v277, splat64(a0 as u64), v85, v272);
									v285 = v282;
									break 'b54;
								} else {
									v285 = splat(v19 as u32);
									break 'b54;
								}
							}
							'b62: {
								v286 = bsl_r(v278, splat(4294967295u32 as u32), v285);
								v288 = cne_r(v286, splat(4294967295u32 as u32));
								v289 = and_r(v268, v288);
								v290 = bic_r(v268, v288);
								v291 = any(&v289);
								if v291 {
									v293 = i5559a1e509bbc387(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v289, splat64(a0 as u64), a1, a2, v286, v273);
									v296 = v293;
									break 'b62;
								} else {
									v296 = splat(v28 as u32);
									break 'b62;
								}
							}
							'b70: {
								v297 = bsl_r(v290, splat((0i64 as i32) as u32), v296);
								v298 = fla((cx.fp as u64).wrapping_add(16640), 8);
								v299 = cne_r(v297, splat((0i64 as i32) as u32));
								v300 = v299;
								v301 = bic_r(v268, v300);
								v302 = bsl_r(v301, splat(0u32 as u32), splat(1u32 as u32));
								v303 = fla((cx.fp as u64).wrapping_add(16896), 8);
								ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v268, v302, a6, a7, a8);
								v305 = fla((cx.fp as u64).wrapping_add(22016), 8);
								cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v268, 8);
								cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v268, 8);
								v308 = fla((cx.fp as u64).wrapping_add(17152), 8);
								v312 = and_r(v299, ceq_r(v297, splat(v129 as u32)));
								v313 = bic_r(v268, v312);
								v314 = bsl_r(v313, splat(0u32 as u32), splat(1u32 as u32));
								v315 = fla((cx.fp as u64).wrapping_add(17408), 8);
								ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v268, v314, a6, a7, a8);
								cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v268, 8);
								cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v268, 8);
								v321 = and_r(v299, splat(if ((v235 != 4294967295u32)) { u32::MAX } else { 0 }));
								v322 = and_r(v268, v321);
								v323 = any(&v322);
								if v323 {
									'b74: {
										if v323 {
											v356 = a1.wrapping_add(32u64);
											v357 = (((v356 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v357)) {
												v330 = 0u32;
												'l79: loop {
													v331 = add_r(splat(v235 as u32), v262);
													v332 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
													v333 = add_r(v331, v332);
													v334 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
													v335 = ibed0439fe1ddd212(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v322, a0, v334, v286);
													v336 = fla((cx.fp as u64).wrapping_add(25344), 80);
													ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v322, a0, v335);
													v338 = fla((cx.fp as u64).wrapping_add(37376), 80);
													cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v322, 80);
													v340 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v322, v336, v286, splat(v330 as u32));
													i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v322, a3, v333, v330, v340);
													if v323 {
														v363 = v330.wrapping_add(1u32);
														if v323 {
															v366 = (((v356 as u64)) as *const u32).read_unaligned();
															if ((v363 < v366)) {
																v330 = v363;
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
									v343 = add_r(splat(v235 as u32), v262);
									v344 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
									v345 = add_r(v343, v344);
									v347 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v348 = mul_r(splat(4u32 as u32), v345);
									{ let i = words2(v348); stj_u32(v322, v297, |j| ((0u64.wrapping_add((v347 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i3b3e4f5c4b8c163e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v322, a3, v345, v297);
									break 'b70;
								} else {
									break 'b70;
								}
							}
							'b80: {
								v327 = and_r(v268, v312);
								v328 = any(&v327);
								if v328 {
									v372 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
									v373 = add_r(v263, v372);
									v374 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
									v376 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v377 = ibed0439fe1ddd212(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v327, a0, v374, v286);
									v378 = fla((cx.fp as u64).wrapping_add(25344), 80);
									ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v327, a0, v377);
									v380 = fla((cx.fp as u64).wrapping_add(37376), 80);
									cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v327, 80);
									v382 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v327, v378, v286, splat(v376 as u32));
									v384 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v373));
									{ let i = words2(v384); stj_u64(v327, v382, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b80;
								} else {
									break 'b80;
								}
							}
							v390 = fla((cx.fp as u64).wrapping_add(16644), 8);
							v391 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
							v393 = bsl_r(v268, add_r(v262, v391), v262);
							v394 = fla((cx.fp as u64).wrapping_add(17156), 8);
							v395 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
							v397 = bsl_r(v268, add_r(v263, v395), v263);
							if v269 {
								v400 = bsl_r(v268, add_r(v261, splat(a7 as u32)), v261);
								(v260, v261, v262, v263) = (v268, v400, v393, v397);
								continue 'l41;
							} else {
								(v403, v404, v405, v406, v407) = (v3, splat(0u32 as u32), splat(0u32 as u32), v393, v397);
								break 'b49;
							}
						} else {
							(v403, v404, v405, v406, v407) = (v3, splat(0u32 as u32), splat(0u32 as u32), v262, v263);
							break 'b49;
						}
					} else {
						(v403, v404, v405, v406, v407) = (v3, splat(0u32 as u32), splat(0u32 as u32), v262, v263);
						break 'b49;
					}
				}
				'l49: loop {
					'b57: {
						v408 = any(&v403);
						if v408 {
							v416 = clt_r(v404, v119);
							v417 = and_r(v403, v416);
							v418 = any(&v417);
							if v418 {
								'b63: {
									v421 = fla((cx.fp as u64).wrapping_add(15616), 8);
									{ let i = words2(iota(0)); stj_u64(v417, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v423 = fla((cx.fp as u64).wrapping_add(15872), 4);
									v425 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v427 = i42801e24e56ad514(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v417, splat64(a0 as u64), v91, splat64(v50 as u64), v425, add_r(v404, a6), v421);
									{ let i = words2(iota(0)); stj_u32(v417, v427, |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v429 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
									v430 = ceq_r(v429, splat((1i64 as i32) as u32));
									v432 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v433 = (v432 != 0u32);
									v434 = and_r(v430, splat(1));
									v437 = cne_r(v434, splat(((v433 as i32)) as u32));
									v438 = bic_r(v417, v437);
									v440 = bsl_r(v438, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
									v441 = v126;
									v442 = and_r(v417, v441);
									v443 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
									v446 = and_r(v126, cne_r(v443, splat((0i64 as i32) as u32)));
									v447 = and_r(v417, v446);
									v448 = bic_r(v417, v446);
									v449 = any(&v447);
									if v449 {
										v453 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v455 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v456 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										v458 = i8c965589b78909bd(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v447, a0, v34, v453, v455, v456, v440, 0u64, 0u32, 0u64, 0u32, v129);
										v461 = v458;
										break 'b63;
									} else {
										v461 = splat(v19 as u32);
										break 'b63;
									}
								}
								'b71: {
									v463 = bsl_r(v448, splat(0u32 as u32), v461);
									v464 = fla((cx.fp as u64).wrapping_add(16640), 8);
									v465 = splat(if v84 { u32::MAX } else { 0 });
									v466 = and_r(v417, v465);
									v467 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
									v470 = and_r(splat(if v84 { u32::MAX } else { 0 }), cne_r(v467, splat((0i64 as i32) as u32)));
									v471 = bic_r(v417, v470);
									v472 = bsl_r(v471, splat(0u32 as u32), splat(1u32 as u32));
									v473 = fla((cx.fp as u64).wrapping_add(16896), 8);
									ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v417, v472, a6, a7, a8);
									v475 = fla((cx.fp as u64).wrapping_add(22016), 8);
									cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v417, 8);
									cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v417, 8);
									v478 = fla((cx.fp as u64).wrapping_add(17152), 8);
									v479 = v463;
									v480 = fla((cx.fp as u64).wrapping_add(17408), 8);
									ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v417, v479, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v417, 8);
									cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v417, 8);
									v484 = fla((cx.fp as u64).wrapping_add(17664), 8);
									v485 = v440;
									v488 = ceq_r(v485, splat(v129 as u32));
									v489 = bic_r(v417, v488);
									v490 = bsl_r(v489, splat(0u32 as u32), v479);
									v491 = fla((cx.fp as u64).wrapping_add(17920), 8);
									ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v417, v490, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(22016), &v417, 8);
									cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(17920), &v417, 8);
									v495 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
									v497 = and_r(splat(if v84 { u32::MAX } else { 0 }), cne_r(v495, splat((0i64 as i32) as u32)));
									v498 = v497;
									v499 = and_r(v417, v498);
									v500 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(4 * r))));
									v503 = and_r(v497, cne_r(v500, splat(4294967295u32 as u32)));
									v504 = and_r(v417, v503);
									v505 = any(&v504);
									if v505 {
										v507 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(4 * r))));
										v508 = add_r(v507, v405);
										v509 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v510 = add_r(v508, v509);
										v511 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v504, a5, v510, 0u32, v511);
										v513 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(4 * r))));
										v514 = add_r(v513, v405);
										v515 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v516 = add_r(v514, v515);
										v517 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
										v519 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v520 = mul_r(splat(4u32 as u32), v516);
										{ let i = words2(v520); stj_u32(v504, v517, |j| ((0u64.wrapping_add((v519 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i3b3e4f5c4b8c163e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v504, a5, v516, v517);
										break 'b71;
									} else {
										break 'b71;
									}
								}
								'b83: {
									v530 = cne_r(v479, splat(0u32 as u32));
									v531 = and_r(v417, v530);
									v532 = any(&v531);
									if v532 {
										'b88: {
											v535 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v537 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v538 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
											if ((v235 != 4294967295u32)) {
												v557 = a3;
												break 'b88;
											} else {
												v557 = 0u64;
												break 'b88;
											}
										}
										v558 = add_r(splat(v235 as u32), v406);
										v559 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
										v560 = add_r(v558, v559);
										v561 = ld_u32(((cx.fp as u64).wrapping_add(17664)) as *const u8, iota(0), 8);
										v563 = ia12fd60ddd1f8a0c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v531, a0, v34, v535, v537, v538, v485, v557, v560, a4, add_r(v407, v561), v129);
										break 'b83;
									} else {
										break 'b83;
									}
								}
								v542 = fla((cx.fp as u64).wrapping_add(16644), 8);
								v543 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
								v545 = bsl_r(v417, add_r(v405, v543), v405);
								v546 = fla((cx.fp as u64).wrapping_add(17156), 8);
								v547 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
								v549 = bsl_r(v417, add_r(v406, v547), v406);
								v550 = fla((cx.fp as u64).wrapping_add(17668), 8);
								v551 = ld_u32(((cx.fp as u64).wrapping_add(17668)) as *const u8, iota(0), 8);
								v553 = bsl_r(v417, add_r(v407, v551), v407);
								if v418 {
									v566 = bsl_r(v417, add_r(v404, splat(a7 as u32)), v404);
									(v403, v404, v405, v406, v407) = (v417, v566, v545, v549, v553);
									continue 'l49;
								} else {
									v410 = v553;
									break 'b57;
								}
							} else {
								v410 = v407;
								break 'b57;
							}
						} else {
							v410 = v407;
							break 'b57;
						}
					}
					v412 = (words2(v410)[first(&v3) & 7] as u32);
					v413 = ibfc94ce243a3715c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a4, v412, a6, a7, a8);
					return ;
				}
			}
		}
	}
}

/// `consolidate_passes_more`, called.
pub(super) unsafe fn i00569fac40cad058(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	'b3: {
		v4 = k;
		v11 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v12 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, a1, a2, true);
		v14 = fla((cx.fp as u64).wrapping_add(46080), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(46080), &v4, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v4, 216);
		v17 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, v19);
		v21 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v22 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v23 = fla((cx.fp as u64).wrapping_add(23296), 64);
		if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, v20, v22);
		v25 = fla((cx.fp as u64).wrapping_add(29184), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(29184), &v4, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v4, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, v28);
		v30 = ld_u64(((cx.fp as u64).wrapping_add(21248)) as *const u8, iota(0), 64);
		v31 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v32 = add64(v30, splat64(12u64 as u64));
		v33 = lda_u32(v32, v4);
		v35 = cge_r(v33, v31);
		v36 = and_r(v4, v35);
		v37 = bic_r(v4, v36);
		v38 = any(&v37);
		if v38 {
			v40 = mul_r(splat(16u32 as u32), v33);
			sta_u32(v32, v37, v40);
			v42 = add64(v30, splat64(16u64 as u64));
			v43 = lda_u32(v42, v37);
			sta_u32(v42, v37, eor_r(v43, splat(1u32 as u32)));
			v47 = bsl_r(v37, clt_r(v40, v31), splat(if false { u32::MAX } else { 0 }));
			v50 = v47;
			break 'b3;
		} else {
			v50 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v50;
}

/// `semi_change_clear_items`'s chunk of every lane.
pub(super) unsafe fn i005be301d2da7e38(cx: Cx) {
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
	i9c582a1a688988ab(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_passes_items`'s chunk of every lane.
pub(super) unsafe fn i0077acbc85a6bd60(cx: Cx) {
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
	i820b15f87484a321(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_parent`, called.
pub(super) unsafe fn i0083980d933355ef(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v32: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v34: R<2>;
	'b4: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = (l64(a1)[first(&v3) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v3) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i0cc149f8df57ada1(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, a3);
			(v30, v31) = (v3, v24);
			'l3: loop {
				'b9: {
					v32 = any(&v30);
					if v32 {
						v39 = ne64(and_r(v31, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
						v40 = and_r(v30, v39);
						v41 = any(&v40);
						if v41 {
							v45 = i0cc149f8df57ada1(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v40, a0, a1, a2, (lo::<2, 4>(v31)));
							v46 = bsl_w(v40, v45, v31);
							(v30, v31) = (v40, v46);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v34 = lo::<2, 4>(v31);
				v28 = v34;
				break 'b4;
			}
		} else {
			v26 = ifc3c0164e23943e7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v8, v12, v17, a3);
			v28 = v26;
			break 'b4;
		}
	}
	return v28;
}

/// `merge_passes_more`, called.
pub(super) unsafe fn i0091f038fc342d8e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	'b3: {
		v3 = k;
		v10 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v11 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, a1, a2, false);
		v13 = fla((cx.fp as u64).wrapping_add(46080), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(46080), &v3, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v3, 216);
		v16 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v18);
		v20 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v21 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v22 = fla((cx.fp as u64).wrapping_add(23296), 64);
		if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, v19, v21);
		v24 = fla((cx.fp as u64).wrapping_add(29184), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(29184), &v3, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v3, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v27);
		v29 = ld_u64(((cx.fp as u64).wrapping_add(21248)) as *const u8, iota(0), 64);
		v30 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v31 = add64(v29, splat64(12u64 as u64));
		v32 = lda_u32(v31, v3);
		v34 = cge_r(v32, v30);
		v35 = and_r(v3, v34);
		v36 = bic_r(v3, v35);
		v37 = any(&v36);
		if v37 {
			v39 = mul_r(splat(16u32 as u32), v32);
			sta_u32(v31, v36, v39);
			v41 = add64(v29, splat64(16u64 as u64));
			v42 = lda_u32(v41, v36);
			sta_u32(v41, v36, eor_r(v42, splat(1u32 as u32)));
			v46 = bsl_r(v36, clt_r(v39, v30), splat(if false { u32::MAX } else { 0 }));
			v49 = v46;
			break 'b3;
		} else {
			v49 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v49;
}

/// `sw_of`, called.
pub(super) unsafe fn i00c8dd84ede31406(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v9: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<4>;
	let mut v43: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v127: R<4>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v174: R<2>;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v195: R<2>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v211: R<2>;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v226: R<4>;
	'b3: {
		v9 = k;
		v28 = fla((cx.fp as u64).wrapping_add(7424), 104);
		{ let i = words2(iota(0)); stj_u64(v9, a0, |j| (((cx.fp as u64).wrapping_add(7424)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
		v30 = fla((cx.fp as u64).wrapping_add(10752), 216);
		v31 = fla((cx.fp as u64).wrapping_add(17664), 216);
		v32 = (l64(a1)[first(&v9) & 7] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v9, v34);
		v36 = any(&v35);
		if v36 {
			i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v9, a1);
			v39 = fla((cx.fp as u64).wrapping_add(45568), 216);
			cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(45568), &v9, 216);
			break 'b3;
		} else {
			ie3e7d449ac665097(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v9, v32);
			v43 = (cx.fp as u64).wrapping_add(45568);
			cpy(at((cx.fp as u64).wrapping_add(17664), iota(0), 216), [(v43 as u64); 8], &v9, 216);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(17664), &v9, 216);
	v48 = lda_u32(add64(a1, splat64(212u64 as u64)), v9);
	v49 = ld_u32(((cx.fp as u64).wrapping_add(10752)) as *const u8, iota(0), 216);
	v50 = fla((cx.fp as u64).wrapping_add(10760), 216);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(10760)) as *const u8, iota(0), 216);
	v53 = mul_r(add_r(v49, v51), a2);
	v54 = (!63u32);
	v56 = ((383u32 & v54)).wrapping_add(4194304u32);
	v59 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v48, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v60 = fla((cx.fp as u64).wrapping_add(7432), 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v56 as u32), |j| (((cx.fp as u64).wrapping_add(7432)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v65 = and_r(add_r(add_r(splat(v56 as u32), mul_r(splat(8u32 as u32), v48)), splat(63u32 as u32)), splat(v54 as u32));
	v66 = fla((cx.fp as u64).wrapping_add(7436), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v65, |j| (((cx.fp as u64).wrapping_add(7436)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v72 = and_r(add_r(add_r(v65, mul_r(splat(8u32 as u32), add_r(v59, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v54 as u32));
	v73 = fla((cx.fp as u64).wrapping_add(7440), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v72, |j| (((cx.fp as u64).wrapping_add(7440)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v81 = and_r(add_r(add_r(v72, mul_r(splat(16u32 as u32), mul_r(splat(24u32 as u32), add_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vdupq_n_s32(-10)))), splat(1u32 as u32))))), splat(63u32 as u32)), splat(v54 as u32));
	v82 = fla((cx.fp as u64).wrapping_add(7444), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v81, |j| (((cx.fp as u64).wrapping_add(7444)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v87 = and_r(add_r(add_r(v81, mul_r(splat(8u32 as u32), v53)), splat(63u32 as u32)), splat(v54 as u32));
	v88 = fla((cx.fp as u64).wrapping_add(7448), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v87, |j| (((cx.fp as u64).wrapping_add(7448)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v90 = mul_r(splat(4u32 as u32), v53);
	v93 = and_r(add_r(add_r(v87, v90), splat(63u32 as u32)), splat(v54 as u32));
	v94 = fla((cx.fp as u64).wrapping_add(7452), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v93, |j| (((cx.fp as u64).wrapping_add(7452)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v98 = and_r(add_r(add_r(v93, v90), splat(63u32 as u32)), splat(v54 as u32));
	v99 = fla((cx.fp as u64).wrapping_add(7488), 104);
	{ let i = words2(iota(0)); stj_u32(v9, a2, |j| (((cx.fp as u64).wrapping_add(7488)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v101 = fla((cx.fp as u64).wrapping_add(7492), 104);
	v102 = add64(a1, splat64(184u64 as u64));
	v103 = lda_u64(v102, v9);
	v105 = lda_u32(add64(v103, splat64(0u64 as u64)), v9);
	{ let i = words2(iota(0)); stj_u32(v9, v105, |j| (((cx.fp as u64).wrapping_add(7492)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v107 = fla((cx.fp as u64).wrapping_add(7496), 104);
	v108 = lda_u64(v102, v9);
	v110 = lda_u32(add64(v108, splat64(12u64 as u64)), v9);
	{ let i = words2(iota(0)); stj_u32(v9, v110, |j| (((cx.fp as u64).wrapping_add(7496)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v112 = fla((cx.fp as u64).wrapping_add(7500), 104);
	v113 = fla((cx.fp as u64).wrapping_add(10764), 216);
	v114 = ld_u32(((cx.fp as u64).wrapping_add(10764)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v114, |j| (((cx.fp as u64).wrapping_add(7500)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v116 = fla((cx.fp as u64).wrapping_add(7504), 104);
	v117 = ld_u32(((cx.fp as u64).wrapping_add(10760)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v117, |j| (((cx.fp as u64).wrapping_add(7504)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v119 = fla((cx.fp as u64).wrapping_add(7508), 104);
	v120 = ld_u32(((cx.fp as u64).wrapping_add(10752)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v120, |j| (((cx.fp as u64).wrapping_add(7508)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v122 = fla((cx.fp as u64).wrapping_add(7512), 104);
	v123 = add_r(a2, splat(128u32 as u32));
	{ let i = words2(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(sub_r(v123, splat(1u32 as u32)).0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64).wrapping_add(7512)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v127 = fla((cx.fp as u64).wrapping_add(7516), 104);
	{ let i = words2(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(v123.0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64).wrapping_add(7516)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v130 = fla((cx.fp as u64).wrapping_add(7520), 104);
	v131 = ld_u32(((cx.fp as u64).wrapping_add(7496)) as *const u8, iota(0), 104);
	v133 = ceq_r(v131, splat(2u32 as u32));
	v134 = bic_r(v9, v133);
	{ let i = words2(iota(0)); stj_u32(v9, bsl_r(v134, splat(1u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64).wrapping_add(7520)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v140 = fla((cx.fp as u64).wrapping_add(7524), 104);
	v141 = ld_u32(((cx.fp as u64).wrapping_add(7496)) as *const u8, iota(0), 104);
	v143 = ceq_r(v141, splat(0u32 as u32));
	v144 = bic_r(v9, v143);
	v145 = ld_u32(((cx.fp as u64).wrapping_add(7492)) as *const u8, iota(0), 104);
	v146 = ld_u32(((cx.fp as u64).wrapping_add(7504)) as *const u8, iota(0), 104);
	{ let i = words2(iota(0)); stj_u32(v9, bsl_r(v144, add_r(v145, mul_r(splat(2u32 as u32), v146)), splat(0u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7524)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v151 = ld_u32(((cx.fp as u64).wrapping_add(7496)) as *const u8, iota(0), 104);
	v153 = ceq_r(v151, splat(2u32 as u32));
	v154 = and_r(v9, v153);
	v155 = bic_r(v9, v153);
	v156 = ld_u32(((cx.fp as u64).wrapping_add(7492)) as *const u8, iota(0), 104);
	v157 = mul_r(splat(2u32 as u32), v156);
	v158 = ld_u32(((cx.fp as u64).wrapping_add(7520)) as *const u8, iota(0), 104);
	v159 = mul_r(v157, v158);
	v160 = ld_u32(((cx.fp as u64).wrapping_add(7492)) as *const u8, iota(0), 104);
	v161 = mul_r(splat(4u32 as u32), v160);
	v162 = ld_u32(((cx.fp as u64).wrapping_add(7500)) as *const u8, iota(0), 104);
	v165 = bsl_r(v155, add_r(v161, mul_r(splat(6u32 as u32), v162)), v159);
	v166 = fla((cx.fp as u64).wrapping_add(7460), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v98, |j| (((cx.fp as u64).wrapping_add(7460)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v168 = ld_u32(((cx.fp as u64).wrapping_add(7524)) as *const u8, iota(0), 104);
	v169 = mul_r(splat(384u32 as u32), v168);
	v170 = ld_u32(((cx.fp as u64).wrapping_add(7512)) as *const u8, iota(0), 104);
	v174 = and_r(add_r(add_r(v98, mul_r(v169, v170)), splat(63u32 as u32)), splat(v54 as u32));
	v175 = fla((cx.fp as u64).wrapping_add(7464), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v174, |j| (((cx.fp as u64).wrapping_add(7464)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v177 = ld_u32(((cx.fp as u64).wrapping_add(7524)) as *const u8, iota(0), 104);
	v178 = mul_r(splat(768u32 as u32), v177);
	v179 = ld_u32(((cx.fp as u64).wrapping_add(7520)) as *const u8, iota(0), 104);
	v183 = and_r(add_r(add_r(v174, mul_r(v178, v179)), splat(63u32 as u32)), splat(v54 as u32));
	v184 = fla((cx.fp as u64).wrapping_add(7468), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v183, |j| (((cx.fp as u64).wrapping_add(7468)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v186 = ld_u32(((cx.fp as u64).wrapping_add(7500)) as *const u8, iota(0), 104);
	v187 = mul_r(splat(128u32 as u32), v186);
	v188 = ld_u32(((cx.fp as u64).wrapping_add(7516)) as *const u8, iota(0), 104);
	v192 = and_r(add_r(add_r(v183, mul_r(v187, v188)), splat(63u32 as u32)), splat(v54 as u32));
	v193 = fla((cx.fp as u64).wrapping_add(7472), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v192, |j| (((cx.fp as u64).wrapping_add(7472)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v195 = ld_u32(((cx.fp as u64).wrapping_add(7500)) as *const u8, iota(0), 104);
	v199 = and_r(add_r(add_r(v192, mul_r(splat(256u32 as u32), v195)), splat(63u32 as u32)), splat(v54 as u32));
	v200 = fla((cx.fp as u64).wrapping_add(7476), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v199, |j| (((cx.fp as u64).wrapping_add(7476)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v202 = ld_u32(((cx.fp as u64).wrapping_add(7504)) as *const u8, iota(0), 104);
	v203 = mul_r(splat(4u32 as u32), v202);
	v208 = and_r(add_r(add_r(v199, mul_r(v203, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v54 as u32));
	v209 = fla((cx.fp as u64).wrapping_add(7480), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v208, |j| (((cx.fp as u64).wrapping_add(7480)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v211 = ld_u32(((cx.fp as u64).wrapping_add(7504)) as *const u8, iota(0), 104);
	v216 = and_r(add_r(add_r(v208, mul_r(mul_r(splat(8u32 as u32), v211), a2)), splat(63u32 as u32)), splat(v54 as u32));
	v217 = fla((cx.fp as u64).wrapping_add(7484), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v216, |j| (((cx.fp as u64).wrapping_add(7484)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v219 = add_r(v216, splat(64u32 as u32));
	v223 = and_r(add_r(add_r(v219, mul_r(splat(32u32 as u32), v165)), splat(63u32 as u32)), splat(v54 as u32));
	v224 = fla((cx.fp as u64).wrapping_add(7456), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v223, |j| (((cx.fp as u64).wrapping_add(7456)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v226 = fla((cx.fp as u64).wrapping_add(26112), 104);
	cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(7424), &v9, 104);
	return ;
}

/// `k0_shape`, called.
pub(super) unsafe fn i00de1a28d0eddcd1(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v16: u32;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v44: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v131: R<2>;
	let mut v147: R<2>;
	let mut v148: u32;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v163: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v179: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v202: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v272: R<4>;
	let mut v273: R<4>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<4>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<4>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v309: R<4>;
	let mut v310: R<4>;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v317: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v250: R<4>;
	let mut v251: R<4>;
	let mut v254: R<4>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v319: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v334: R<2>;
	let mut v339: R<2>;
	let mut v342: R<2>;
	let mut v260: R<4>;
	let mut v261: R<4>;
	let mut v264: R<4>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v266: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v355: R<2>;
	let mut v360: R<4>;
	let mut v361: R<4>;
	let mut v362: R<4>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v368: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v16 = 0u32;
	v36 = lda_u32(add64(a0, splat64(260u64 as u64)), v3);
	(v38, v39, v40, v41) = (v3, v36, v10, splat(4294967295u32 as u32));
	'l1: loop {
		'b6: {
			v42 = any(&v38);
			if v42 {
				v51 = cgt_r(v39, splat(0u32 as u32));
				v52 = and_r(v38, v51);
				v53 = any(&v52);
				if v53 {
					'b13: {
						v56 = add64(a0, splat64(248u64 as u64));
						v57 = lda_u64(v56, v52);
						v58 = add64(a0, splat64(256u64 as u64));
						v59 = lda_u32(v58, v52);
						v62 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v59, splat(1u32 as u32))));
						v63 = lda_u64(v56, v52);
						v64 = lda_u32(v58, v52);
						v69 = lda_u32(add64(v63, cat_w(add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), v64)), R([vdupq_n_u32(0); 2]))), v52);
						v71 = add_r(v62, mul_r(splat(36u32 as u32), v69));
						v72 = sub_r(v39, splat(1u32 as u32));
						v73 = mul_r(splat(2u32 as u32), v72);
						v79 = lda_u32(add64(v57, cat_w(add_r(v71, mul_r(splat(4u32 as u32), add_r(v73, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v52);
						v81 = lda_u32(add64(a0, splat64(264u64 as u64)), v52);
						v83 = cne_r(v79, v81);
						v84 = and_r(v52, v83);
						v85 = orr_r(v40, v84);
						v86 = bic_r(v52, v85);
						v87 = any(&v86);
						if v87 {
							v90 = lda_u64(v56, v86);
							v91 = lda_u32(v58, v86);
							v94 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v91, splat(1u32 as u32))));
							v95 = lda_u64(v56, v86);
							v96 = lda_u32(v58, v86);
							v101 = lda_u32(add64(v95, cat_w(add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), v96)), R([vdupq_n_u32(0); 2]))), v86);
							v103 = add_r(v94, mul_r(splat(36u32 as u32), v101));
							v109 = lda_u32(add64(v90, cat_w(add_r(v103, mul_r(splat(4u32 as u32), add_r(v73, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v86);
							v110 = i58b35f6ad5f84eee(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v86, a0, v109);
							v111 = v110;
							v112 = and_r(v86, v111);
							v113 = bic_r(v86, v112);
							v114 = any(&v113);
							if v114 {
								v122 = i4e059ede5928e9a4(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v113, a0, v109);
								v125 = ceq_r(and_r(v122, splat(65535u32 as u32)), splat(21u32 as u32));
								v126 = and_r(v113, v125);
								v127 = bsl_r(v126, v109, v41);
								v128 = orr_r(v85, v113);
								(v117, v118) = (v128, v127);
								break 'b13;
							} else {
								(v117, v118) = (v85, v41);
								break 'b13;
							}
						} else {
							(v117, v118) = (v85, v41);
							break 'b13;
						}
					}
					v119 = bic_r(v52, v117);
					v120 = any(&v119);
					if v120 {
						v131 = bsl_r(v119, v72, v39);
						(v38, v39, v40, v41) = (v119, v131, v117, v118);
						continue 'l1;
					} else {
						v44 = v118;
						break 'b6;
					}
				} else {
					v44 = v41;
					break 'b6;
				}
			} else {
				v44 = v41;
				break 'b6;
			}
		}
		'b14: {
			v46 = ceq_r(v44, splat(4294967295u32 as u32));
			v47 = bic_r(v3, v46);
			v48 = any(&v47);
			if v48 {
				v134 = icf11ac93084fbc87(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v47, a0, v44, 26u32);
				v135 = bsl_r(v47, v134, splat(4294967295u32 as u32));
				v138 = v135;
				break 'b14;
			} else {
				v138 = splat(4294967295u32 as u32);
				break 'b14;
			}
		}
		'b19: {
			v140 = ceq_r(v138, splat(4294967295u32 as u32));
			v141 = and_r(v3, v140);
			v142 = any(&v141);
			if v142 {
				sta_u32(a3, v141, a2);
				(v147, v148) = (v141, 14u32);
				break 'b19;
			} else {
				(v147, v148) = (v10, v16);
				break 'b19;
			}
		}
		'b24: {
			v149 = bic_r(v3, v147);
			v150 = any(&v149);
			if v150 {
				v152 = fla((cx.fp as u64).wrapping_add(1536), 8);
				v153 = if96f7d494b5d6864(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v149, a0, v138, v152, a3);
				v155 = cne_r(v153, splat(4294967295u32 as u32));
				v156 = and_r(v149, v155);
				v157 = bsl_r(v156, v153, splat(v148 as u32));
				v158 = orr_r(v147, v156);
				v159 = bic_r(v149, v158);
				v160 = any(&v159);
				if v160 {
					v165 = add64(a0, splat64(8u64 as u64));
					v166 = lda_u64(v165, v159);
					v167 = add64(a0, splat64(40u64 as u64));
					v168 = lda_u64(v165, v159);
					v169 = i563dfa148b9776ac(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v159, v166, v167, v168, a2);
					(v172, v173, v174, v175, v176, v177, v178) = (v159, v169, v158, v157, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					'l25: loop {
						'b30: {
							v179 = any(&v172);
							if v179 {
								v190 = cne_r(v173, splat(4294967295u32 as u32));
								v191 = and_r(v172, v190);
								v192 = any(&v191);
								if v192 {
									'b35: {
										v195 = ib52a55dbf4c327fe(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v191, a0, v173);
										v196 = ceq_r(v195, R([vdupq_n_u32(0); 2]));
										v197 = v196;
										v198 = bic_r(v191, v197);
										v199 = any(&v198);
										if v199 {
											v202 = i4e059ede5928e9a4(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v198, a0, v173);
											v207 = bsl_r(v198, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v202, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v196);
											v210 = v207;
											break 'b35;
										} else {
											v210 = v196;
											break 'b35;
										}
									}
									'b43: {
										v211 = v210;
										v212 = and_r(v191, v211);
										v213 = bic_r(v191, v212);
										v214 = bic_r(v213, v174);
										v215 = any(&v214);
										if v215 {
											'b46: {
												v217 = i4e059ede5928e9a4(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v214, a0, v173);
												v220 = cne_r(and_r(v217, splat(65535u32 as u32)), splat(41u32 as u32));
												v221 = and_r(v214, v220);
												v222 = any(&v221);
												if v222 {
													sta_u32(a3, v221, a2);
													v234 = bsl_r(v221, splat(15u32 as u32), v175);
													v235 = orr_r(v174, v221);
													(v238, v239) = (v235, v234);
													break 'b46;
												} else {
													(v238, v239) = (v174, v175);
													break 'b46;
												}
											}
											v240 = bic_r(v214, v212);
											v241 = bic_r(v240, v238);
											v242 = any(&v241);
											if v242 {
												'b59: {
													v245 = ceq_r(v176, splat(0u32 as u32));
													v246 = and_r(v241, v245);
													v247 = any(&v246);
													if v247 {
														v250 = ie8a566d047beaa04(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v246, a0, v173);
														v251 = bsl_w(v246, v250, v177);
														v254 = v251;
														break 'b59;
													} else {
														v254 = v177;
														break 'b59;
													}
												}
												'b65: {
													v256 = ceq_r(v176, splat(1u32 as u32));
													v257 = and_r(v241, v256);
													v258 = any(&v257);
													if v258 {
														v260 = ie8a566d047beaa04(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v257, a0, v173);
														v261 = bsl_w(v257, v260, v178);
														v264 = v261;
														break 'b65;
													} else {
														v264 = v178;
														break 'b65;
													}
												}
												v266 = bsl_r(v241, add_r(v176, splat(1u32 as u32)), v176);
												(v225, v226, v227, v228, v229) = (v238, v239, v266, v254, v264);
												break 'b43;
											} else {
												(v225, v226, v227, v228, v229) = (v238, v239, v176, v177, v178);
												break 'b43;
											}
										} else {
											(v225, v226, v227, v228, v229) = (v174, v175, v176, v177, v178);
											break 'b43;
										}
									}
									v230 = bic_r(v191, v225);
									v231 = any(&v230);
									if v231 {
										v268 = i1d7ce24a119485ea(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v230, a0, a2, v173);
										v269 = bsl_r(v230, v268, v173);
										(v172, v173, v174, v175, v176, v177, v178) = (v230, v269, v225, v226, v227, v228, v229);
										continue 'l25;
									} else {
										(v181, v182, v183, v184, v185) = (v225, v229, v227, v226, v228);
										break 'b30;
									}
								} else {
									(v181, v182, v183, v184, v185) = (v174, v178, v176, v175, v177);
									break 'b30;
								}
							} else {
								(v181, v182, v183, v184, v185) = (v174, v178, v176, v175, v177);
								break 'b30;
							}
						}
						v186 = bic_r(v159, v181);
						v187 = any(&v186);
						if v187 {
							'b40: {
								v272 = add64(a0, splat64(232u64 as u64));
								v273 = lda_u64(v272, v186);
								v274 = eq64(v182, v273);
								v275 = v274;
								v276 = and_r(v186, v275);
								v277 = lda_u64(v272, v276);
								v279 = and_r(v274, ne64(v277, splat64((0i64 as i64) as u64)));
								v281 = and_r(v279, ceq_r(v183, splat(3u32 as u32)));
								v282 = add64(a0, splat64(240u64 as u64));
								v283 = lda_u64(v282, v186);
								v284 = eq64(v182, v283);
								v285 = v284;
								v286 = and_r(v186, v285);
								v287 = lda_u64(v282, v286);
								v289 = and_r(v284, ne64(v287, splat64((0i64 as i64) as u64)));
								v290 = clt_r(v183, splat(3u32 as u32));
								v294 = orr_r(v290, ceq_r(orr_r(v281, v289), R([vdupq_n_u32(0); 2])));
								v295 = and_r(v186, v294);
								v296 = any(&v295);
								if v296 {
									sta_u32(a3, v295, a2);
									v300 = bsl_r(v295, splat(15u32 as u32), v184);
									v301 = orr_r(v181, v295);
									(v304, v305) = (v301, v300);
									break 'b40;
								} else {
									(v304, v305) = (v181, v184);
									break 'b40;
								}
							}
							v306 = bic_r(v186, v304);
							v307 = any(&v306);
							if v307 {
								v309 = lda_u64(v165, v306);
								v310 = lda_u64(v165, v306);
								v311 = i563dfa148b9776ac(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v306, v309, v167, v310, a2);
								(v314, v315, v316) = (v306, v311, splat(0u32 as u32));
								'l49: loop {
									'b58: {
										v317 = any(&v314);
										if v317 {
											v322 = cne_r(v315, splat(4294967295u32 as u32));
											v323 = and_r(v314, v322);
											v324 = any(&v323);
											if v324 {
												'b64: {
													v327 = ib52a55dbf4c327fe(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v323, a0, v315);
													v328 = ceq_r(v327, R([vdupq_n_u32(0); 2]));
													v329 = v328;
													v330 = bic_r(v323, v329);
													v331 = any(&v330);
													if v331 {
														v334 = i4e059ede5928e9a4(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v330, a0, v315);
														v339 = bsl_r(v330, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v334, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v328);
														v342 = v339;
														break 'b64;
													} else {
														v342 = v328;
														break 'b64;
													}
												}
												'b70: {
													v343 = v342;
													v344 = and_r(v323, v343);
													v345 = bic_r(v323, v344);
													v346 = bic_r(v345, v304);
													v347 = any(&v346);
													if v347 {
														'b71: {
															v350 = cge_r(v316, splat(2u32 as u32));
															v351 = and_r(v346, v350);
															v352 = any(&v351);
															if v352 {
																v360 = lda_u64(add64(a0, splat64(176u64 as u64)), v351);
																v361 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
																v362 = ie8a566d047beaa04(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v351, a0, v315);
																i6b3bae0b75796f38(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v351, a1, 8u32, v360, v361, v185, v182, v362, cat_w(a2, R([vdupq_n_u32(0); 2])));
																break 'b71;
															} else {
																break 'b71;
															}
														}
														v368 = bsl_r(v346, add_r(v316, splat(1u32 as u32)), v316);
														v355 = v368;
														break 'b70;
													} else {
														v355 = v316;
														break 'b70;
													}
												}
												v356 = bic_r(v323, v304);
												v357 = any(&v356);
												if v357 {
													v370 = i1d7ce24a119485ea(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v356, a0, a2, v315);
													v371 = bsl_r(v356, v370, v315);
													(v314, v315, v316) = (v356, v371, v355);
													continue 'l49;
												} else {
													break 'b58;
												}
											} else {
												break 'b58;
											}
										} else {
											break 'b58;
										}
									}
									v319 = bsl_r(v306, splat(4294967295u32 as u32), v305);
									v163 = v319;
									break 'b24;
								}
							} else {
								v163 = v305;
								break 'b24;
							}
						} else {
							v163 = v184;
							break 'b24;
						}
					}
				} else {
					v163 = v157;
					break 'b24;
				}
			} else {
				v163 = splat(v148 as u32);
				break 'b24;
			}
		}
		return v163;
	}
}

/// `stats_of`, called.
pub(super) unsafe fn i010f277199b5ed14(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v4: R<2>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<4>;
	let mut v41: u64;
	let mut v46: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v66: u32;
	let mut v67: R<4>;
	let mut v69: u64;
	let mut v70: R<4>;
	let mut v76: R<2>;
	let mut v86: R<2>;
	let mut v79: R<2>;
	let mut v84: R<2>;
	let mut v91: bool;
	let mut v93: u32;
	let mut v73: R<4>;
	'b3: {
		v4 = k;
		v19 = lda_u64(add64(a0, splat64(184u64 as u64)), v4);
		v21 = lda_u32(add64(v19, splat64(0u64 as u64)), v4);
		v22 = fla((cx.fp as u64).wrapping_add(7168), 288);
		v23 = add64(v22, splat64(40u64 as u64));
		v24 = fla((cx.fp as u64).wrapping_add(16640), 248);
		v25 = (l64(a0)[first(&v4) & 7] as u64);
		v27 = eq64(a0, splat64(v25 as u64));
		v28 = bic_r(v4, v27);
		v29 = (l64(a1)[first(&v4) & 7] as u64);
		v31 = eq64(a1, splat64(v29 as u64));
		v32 = bic_r(v4, v31);
		v33 = orr_r(v28, v32);
		v34 = any(&v33);
		if v34 {
			i45c94b9b732fbed0(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, a0, a1);
			v37 = fla((cx.fp as u64).wrapping_add(51712), 248);
			cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(51712), &v4, 248);
			break 'b3;
		} else {
			i37a886ff9c5eaee6(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, v25, v29);
			v41 = (cx.fp as u64).wrapping_add(51712);
			cpy(at((cx.fp as u64).wrapping_add(16640), iota(0), 248), [(v41 as u64); 8], &v4, 248);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64).wrapping_add(7168).wrapping_add(40u64), iota(0), 288), at((cx.fp as u64).wrapping_add(16640), iota(0), 248), &v4, 248);
	v46 = lda_u64(add64(a1, splat64(336u64 as u64)), v4);
	{ let i = words2(iota(0)); stj_u32(v4, (lo::<2, 4>(v46)), |j| (((cx.fp as u64).wrapping_add(7168)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v49 = fla((cx.fp as u64).wrapping_add(7172), 288);
	v51 = lda_u64(add64(a1, splat64(344u64 as u64)), v4);
	{ let i = words2(iota(0)); stj_u32(v4, (lo::<2, 4>(v51)), |j| (((cx.fp as u64).wrapping_add(7172)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v54 = fla((cx.fp as u64).wrapping_add(7176), 288);
	v56 = lda_u64(add64(a1, splat64(352u64 as u64)), v4);
	{ let i = words2(iota(0)); stj_u32(v4, (lo::<2, 4>(v56)), |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v59 = fla((cx.fp as u64).wrapping_add(7180), 288);
	{ let i = words2(iota(0)); stj_u32(v4, v21, |j| (((cx.fp as u64).wrapping_add(7180)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(7184), 288);
	{ let i = words2(iota(0)); stj_u32(v4, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v63 = fla((cx.fp as u64).wrapping_add(7188), 288);
	{ let i = words2(iota(0)); stj_u32(v4, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(7188)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v66 = 0u32;
	'l4: loop {
		'b7: {
			v67 = add64(v22, splat64(24u64 as u64));
			v69 = ((v66 as u64)).wrapping_mul(4u64);
			v70 = add64(v67, splat64(v69 as u64));
			if ((v66 == 0u32)) {
				v76 = i2fead3e76ef900ac(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, v23);
				v86 = v76;
				break 'b7;
			} else {
				v79 = ld_u32(((cx.fp as u64).wrapping_add(7168).wrapping_add((v69 as u64))) as *const u8, iota(0), 288);
				v84 = lda_u32(add64(a1, cat_w(add_r(add_r(v79, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
				v86 = v84;
				break 'b7;
			}
		}
		'b12: {
			{ let i = words2(iota(0)); stj_u32(v4, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v86, splat(1024u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-10)))), |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add(24u64).wrapping_add((v69 as u64))).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
			v91 = any(&v4);
			if v91 {
				v93 = v66.wrapping_add(1u32);
				if v91 {
					if ((v93 < 3u32)) {
						v66 = v93;
						continue 'l4;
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
		v73 = fla((cx.fp as u64).wrapping_add(25088), 288);
		cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(7168), &v4, 288);
		return ;
	}
}

/// `merge_sort`'s chunk of every lane.
pub(super) unsafe fn i0135d6207ce03506(cx: Cx) {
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
	i30c1ecd2745a30c3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `layer_kept`, called.
pub(super) unsafe fn i013fd0f8c1fe74ae(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u64) -> bool {
	let mut v5: R<2>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v25: bool;
	let mut v22: u32;
	let mut v33: u32;
	let mut v35: i64;
	let mut v37: i32;
	let mut v41: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v52: i64;
	let mut v55: i32;
	let mut v61: u32;
	'b3: {
		v5 = k;
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		if v17 {
			v25 = false;
			break 'b3;
		} else {
			v22 = (((v18.wrapping_add(220u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v25 = false;
				break 'b3;
			} else {
				if ((8u32.wrapping_mul(a1.wrapping_add(1u32)) > v22)) {
					v25 = false;
					break 'b3;
				} else {
					v33 = (!0u32);
					v35 = (((216u32 & v33)) as i64);
					v37 = (((v18.wrapping_add(216u64) as u64)) as *const i32).read_unaligned();
					v41 = (v35.wrapping_add((((v37 as i64)).wrapping_mul((1i64 as i64)))) as u32);
					v43 = v41.wrapping_add(8u32.wrapping_mul(a1));
					v47 = (((v18.wrapping_add(((v43.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v47 == 0u32)) {
						v25 = false;
						break 'b3;
					} else {
						v52 = (((v43 & v33)) as i64);
						v55 = (((v18.wrapping_add(((v43 as u64))) as u64)) as *const i32).read_unaligned();
						(((a2 as u64)) as *mut u32).write_unaligned(((v52.wrapping_add((((v55 as i64)).wrapping_mul((1i64 as i64)))) as u32)));
						v61 = (((a2 as u64)) as *const u32).read_unaligned();
						(((a3 as u64)) as *mut u32).write_unaligned(v61.wrapping_add(v47));
						v25 = true;
						break 'b3;
					}
				}
			}
		}
	}
	return v25;
}

