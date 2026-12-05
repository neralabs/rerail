//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `semi_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f9bb4ad6deb2116(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<1>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<1>;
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
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v128: i32;
	let mut v129: u32;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v170: bool;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v188: u32;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v174: u32;
	let mut v175: u32;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v163: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v227: u64;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v214: u32;
	let mut v216: u32;
	let mut v217: R<2>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v235: u32;
	let mut v236: R<2>;
	let mut v238: u32;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v224: R<1>;
	let mut v247: u64;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v264: bool;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v408: bool;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v410: R<1>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v425: u32;
	let mut v427: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: u32;
	let mut v433: bool;
	let mut v434: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v412: u32;
	let mut v413: R<1>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v453: u32;
	let mut v455: u32;
	let mut v456: R<2>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v297: R<1>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v308: R<2>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<2>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v463: R<1>;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<2>;
	let mut v475: R<2>;
	let mut v478: R<2>;
	let mut v479: R<1>;
	let mut v480: R<2>;
	let mut v484: R<2>;
	let mut v485: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<2>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<2>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v519: u64;
	let mut v520: R<1>;
	let mut v356: u64;
	let mut v357: u32;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: bool;
	let mut v330: u32;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v347: u64;
	let mut v348: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v376: u32;
	let mut v377: R<1>;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v384: R<1>;
	let mut v535: u32;
	let mut v537: u32;
	let mut v538: R<2>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v340: R<2>;
	let mut v390: R<2>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v394: R<2>;
	let mut v395: R<1>;
	let mut v397: R<1>;
	let mut v557: u64;
	let mut v542: R<2>;
	let mut v543: R<1>;
	let mut v545: R<1>;
	let mut v546: R<2>;
	let mut v547: R<1>;
	let mut v549: R<1>;
	let mut v550: R<2>;
	let mut v551: R<1>;
	let mut v553: R<1>;
	let mut v363: u32;
	let mut v400: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v563: R<1>;
	let mut v566: R<1>;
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
		i2922a5638913e37c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v34);
		v88 = fla((cx.fp as u64).wrapping_add(31232), 24);
		cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(10240), &v3, 24);
		v91 = fla((cx.fp as u64).wrapping_add(11008), 24);
		v92 = fla((cx.fp as u64).wrapping_add(11776), 24);
		i2922a5638913e37c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v50);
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
			v107 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v110 = orr_r(splat(if v84 { u32::MAX } else { 0 }), and_r(splat(if v71 { u32::MAX } else { 0 }), ceq_r(v107, R([vdupq_n_u32(0); 1]))));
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
	v124 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
	v126 = and_r(splat(if v120 { u32::MAX } else { 0 }), ceq_r(v124, R([vdupq_n_u32(0); 1])));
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
						v142 = if6b67323e178f265(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v138, splat64(a0 as u64), v85, v132);
						v143 = cne_r(v142, splat(4294967295u32 as u32));
						v144 = v143;
						v145 = and_r(v138, v144);
						v146 = any(&v145);
						if v146 {
							v149 = fla((cx.fp as u64).wrapping_add(14336), 4);
							v150 = i85997205babde42e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v145, splat64(a0 as u64), a1, a2, v142, v149);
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
							v190 = id97d2365f3e28394(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v183, splat64(a0 as u64), v91, splat64(v50 as u64), v188, v167, v189);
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
									v218 = i2717a7af521ca186(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v206, a0, v34, v214, v216, v217, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v129);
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
				v174 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v172, a6, a7, a8);
				v175 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v173, a6, a7, a8);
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
							v241 = ie3bb0a52dd84dcdd(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v228, a3, v174);
							v244 = v241;
							break 'b40;
						} else {
							v244 = splat(v19 as u32);
							break 'b40;
						}
					}
					'b46: {
						(((v227 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v229, splat(4294967295u32 as u32), v244))[last(&v178)] as u32));
						v247 = a9.wrapping_add(4u64);
						v248 = splat(if v84 { u32::MAX } else { 0 });
						v249 = and_r(v178, v248);
						v250 = bic_r(v178, v248);
						v251 = any(&v249);
						if v251 {
							v253 = ie3bb0a52dd84dcdd(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v249, a5, v175);
							v256 = v253;
							break 'b46;
						} else {
							v256 = splat(v19 as u32);
							break 'b46;
						}
					}
					(((v247 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v250, splat(4294967295u32 as u32), v256))[last(&v178)] as u32));
					break 'b37;
				} else {
					break 'b37;
				}
			}
			v235 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v236 = fla((cx.fp as u64).wrapping_add(14336), 4);
			v238 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			{ let i = words1(iota(0)); stj_u32(v3, splat(v238 as u32), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
								{ let i = words1(iota(0)); stj_u32(v268, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v276 = clt_r(v272, v101);
								v277 = and_r(v268, v276);
								v278 = bic_r(v268, v276);
								v279 = any(&v277);
								if v279 {
									v282 = if6b67323e178f265(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v277, splat64(a0 as u64), v85, v272);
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
									v293 = i85997205babde42e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v289, splat64(a0 as u64), a1, a2, v286, v273);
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
								icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v268, v302, a6, a7, a8);
								v305 = fla((cx.fp as u64).wrapping_add(22016), 8);
								cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v268, 8);
								cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v268, 8);
								v308 = fla((cx.fp as u64).wrapping_add(17152), 8);
								v312 = and_r(v299, ceq_r(v297, splat(v129 as u32)));
								v313 = bic_r(v268, v312);
								v314 = bsl_r(v313, splat(0u32 as u32), splat(1u32 as u32));
								v315 = fla((cx.fp as u64).wrapping_add(17408), 8);
								icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v268, v314, a6, a7, a8);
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
													v334 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
													v335 = i1875e4bf43c75ef1(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v322, a0, v334, v286);
													v336 = fla((cx.fp as u64).wrapping_add(25344), 80);
													ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v322, a0, v335);
													v338 = fla((cx.fp as u64).wrapping_add(37376), 80);
													cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v322, 80);
													v340 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v322, v336, v286, splat(v330 as u32));
													i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v322, a3, v333, v330, v340);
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
									{ let i = words1(v348); stj_u32(v322, v297, |j| ((0u64.wrapping_add((v347 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i8aa46838fdf58a4f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v322, a3, v345, v297);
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
									v374 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v376 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v377 = i1875e4bf43c75ef1(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v327, a0, v374, v286);
									v378 = fla((cx.fp as u64).wrapping_add(25344), 80);
									ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v327, a0, v377);
									v380 = fla((cx.fp as u64).wrapping_add(37376), 80);
									cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v327, 80);
									v382 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v327, v378, v286, splat(v376 as u32));
									v384 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v373));
									{ let i = words1(v384); stj_u64(v327, v382, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
									{ let i = words1(iota(0)); stj_u64(v417, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v423 = fla((cx.fp as u64).wrapping_add(15872), 4);
									v425 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v427 = id97d2365f3e28394(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v417, splat64(a0 as u64), v91, splat64(v50 as u64), v425, add_r(v404, a6), v421);
									{ let i = words1(iota(0)); stj_u32(v417, v427, |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v429 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v430 = ceq_r(v429, splat((1i64 as i32) as u32));
									v432 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v433 = (v432 != 0u32);
									v434 = and_r(v430, splat(1));
									v437 = cne_r(v434, splat(((v433 as i32)) as u32));
									v438 = bic_r(v417, v437);
									v440 = bsl_r(v438, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
									v441 = v126;
									v442 = and_r(v417, v441);
									v443 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v446 = and_r(v126, cne_r(v443, splat((0i64 as i32) as u32)));
									v447 = and_r(v417, v446);
									v448 = bic_r(v417, v446);
									v449 = any(&v447);
									if v449 {
										v453 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v455 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v456 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										v458 = if5850d7bbf6e184d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v447, a0, v34, v453, v455, v456, v440, 0u64, 0u32, 0u64, 0u32, v129);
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
									v467 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v470 = and_r(splat(if v84 { u32::MAX } else { 0 }), cne_r(v467, splat((0i64 as i32) as u32)));
									v471 = bic_r(v417, v470);
									v472 = bsl_r(v471, splat(0u32 as u32), splat(1u32 as u32));
									v473 = fla((cx.fp as u64).wrapping_add(16896), 8);
									icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v417, v472, a6, a7, a8);
									v475 = fla((cx.fp as u64).wrapping_add(22016), 8);
									cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v417, 8);
									cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v417, 8);
									v478 = fla((cx.fp as u64).wrapping_add(17152), 8);
									v479 = v463;
									v480 = fla((cx.fp as u64).wrapping_add(17408), 8);
									icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v417, v479, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v417, 8);
									cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v417, 8);
									v484 = fla((cx.fp as u64).wrapping_add(17664), 8);
									v485 = v440;
									v488 = ceq_r(v485, splat(v129 as u32));
									v489 = bic_r(v417, v488);
									v490 = bsl_r(v489, splat(0u32 as u32), v479);
									v491 = fla((cx.fp as u64).wrapping_add(17920), 8);
									icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v417, v490, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(22016), &v417, 8);
									cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(17920), &v417, 8);
									v495 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v497 = and_r(splat(if v84 { u32::MAX } else { 0 }), cne_r(v495, splat((0i64 as i32) as u32)));
									v498 = v497;
									v499 = and_r(v417, v498);
									v500 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(8 * r))));
									v503 = and_r(v497, cne_r(v500, splat(4294967295u32 as u32)));
									v504 = and_r(v417, v503);
									v505 = any(&v504);
									if v505 {
										v507 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(8 * r))));
										v508 = add_r(v507, v405);
										v509 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v510 = add_r(v508, v509);
										v511 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v504, a5, v510, 0u32, v511);
										v513 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(8 * r))));
										v514 = add_r(v513, v405);
										v515 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v516 = add_r(v514, v515);
										v517 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
										v519 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v520 = mul_r(splat(4u32 as u32), v516);
										{ let i = words1(v520); stj_u32(v504, v517, |j| ((0u64.wrapping_add((v519 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i8aa46838fdf58a4f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v504, a5, v516, v517);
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
										v563 = i924876af4d26b74a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v531, a0, v34, v535, v537, v538, v485, v557, v560, a4, add_r(v407, v561), v129);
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
					v412 = (words1(v410)[first(&v3) & 7] as u32);
					v413 = i3656129e937f5053(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a4, v412, a6, a7, a8);
					return ;
				}
			}
		}
	}
}

/// `plan_order_patterns_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9fa2639ac620f34a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v18: R<1>;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v157: R<1>;
	let mut v161: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u32;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u32;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v170: R<1>;
	let mut v176: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v178: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v201: u32;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v226: u32;
	let mut v228: u32;
	let mut v229: u32;
	let mut v231: u32;
	let mut v233: u32;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v239: bool;
	let mut v222: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v241: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v284: R<1>;
	let mut v291: bool;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v293: R<1>;
	let mut v382: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v327: u32;
	let mut v328: R<1>;
	let mut v329: R<2>;
	let mut v344: R<2>;
	let mut v345: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v373: R<1>;
	let mut v378: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: u64;
	let mut v340: R<2>;
	let mut v342: R<1>;
	let mut v346: u32;
	let mut v347: u64;
	let mut v348: u32;
	let mut v349: R<1>;
	let mut v351: R<1>;
	let mut v364: R<1>;
	let mut v355: u32;
	v18 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64).wrapping_add(7936);
	v66 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v18, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64).wrapping_add(42496);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v18, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v18, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v85 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v18, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v18, v107);
		v109 = bic_r(v18, v108);
		v110 = any(&v109);
		if v110 {
			v122 = (((v79.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v123 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v109, v65, v122);
			v125 = (((v79.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v126 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v109, v65, v125);
			v128 = (((v79.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v109, v65, v128);
			v131 = (((v123.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
			v133 = (((v123.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
			(v136, v137) = (v109, splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v138 = any(&v136);
					if v138 {
						v151 = clt_r(v137, splat(v133 as u32));
						v152 = and_r(v136, v151);
						v153 = any(&v152);
						if v153 {
							v157 = add_r(splat(v131 as u32), mul_r(splat(8u32 as u32), v137));
							{ let i = words1(v157); stj_u32(v152, splat(0u32 as u32), |j| ((0u64.wrapping_add((v123 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v161 = add_r(v157, splat(4u32 as u32));
							{ let i = words1(v161); stj_u32(v152, splat(0u32 as u32), |j| ((0u64.wrapping_add((v123 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v165 = bic_r(v152, v108);
							v166 = any(&v165);
							if v166 {
								v170 = bsl_r(v165, add_r(v137, splat(1u32 as u32)), v137);
								(v136, v137) = (v165, v170);
								continue 'l11;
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
				v140 = v123.wrapping_add(476u64);
				v142 = (((v123.wrapping_add(448u64) as u64)) as *const u32).read_unaligned();
				v143 = iab20adc8d26e0a41(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v109, v123, v142);
				(((v140 as u64)) as *mut u32).write_unaligned(v143);
				v145 = v123.wrapping_add(496u64);
				v146 = (((v145 as u64)) as *const u32).read_unaligned();
				v147 = v123.wrapping_add(452u64);
				v148 = (((v147 as u64)) as *const u32).read_unaligned();
				(v173, v174, v175) = (v109, splat(0u32 as u32), splat(v146 as u32));
				'l19: loop {
					'b24: {
						v176 = any(&v173);
						if v176 {
							v181 = clt_r(v174, splat(v148 as u32));
							v182 = and_r(v173, v181);
							v183 = any(&v182);
							if v183 {
								'b29: {
									v188 = add_r(add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v174)), splat(16u32 as u32));
									v191 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v182, v188), 1);
									v193 = ceq_r(v191, splat(0u32 as u32));
									v194 = and_r(v182, v193);
									v195 = bic_r(v182, v194);
									v196 = bic_r(v195, v108);
									v197 = any(&v196);
									if v197 {
										v201 = (((v123.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
										v203 = add_r(splat(v201 as u32), mul_r(splat(4u32 as u32), v174));
										v206 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v196, v203), 1);
										v207 = add_r(v206, splat(28u32 as u32));
										v210 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v196, v207), 1);
										v212 = cgt_r(v210, v175);
										v213 = and_r(v196, v212);
										v214 = bsl_r(v213, v210, v175);
										v217 = v214;
										break 'b29;
									} else {
										v217 = v175;
										break 'b29;
									}
								}
								v218 = bic_r(v182, v108);
								v219 = any(&v218);
								if v219 {
									v222 = bsl_r(v218, add_r(v174, splat(1u32 as u32)), v174);
									(v173, v174, v175) = (v218, v222, v217);
									continue 'l19;
								} else {
									v178 = v217;
									break 'b24;
								}
							} else {
								v178 = v175;
								break 'b24;
							}
						} else {
							v178 = v175;
							break 'b24;
						}
					}
					if v110 {
						(((v145 as u64)) as *mut u32).write_unaligned((words1(v178)[last(&v109)] as u32));
						v226 = (((v147 as u64)) as *const u32).read_unaligned();
						v228 = 336u32.wrapping_add(1704u32.wrapping_mul(v226));
						v229 = (((v147 as u64)) as *const u32).read_unaligned();
						v231 = v228.wrapping_add(4u32.wrapping_mul(v229));
						v233 = (((v129.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						(v236, v237, v238) = (v109, splat(0u32 as u32), splat(0u32 as u32));
						'l30: loop {
							'b37: {
								v239 = any(&v236);
								if v239 {
									v244 = clt_r(v237, splat(v233 as u32));
									v245 = and_r(v236, v244);
									v246 = any(&v245);
									if v246 {
										'b43: {
											v249 = mul_r(splat(8u32 as u32), v237);
											v252 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(0u32 as u32))));
											v255 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v245, v252), 1);
											v258 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(3u32 as u32))));
											v261 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v245, v258), 1);
											v264 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(2u32 as u32))));
											v267 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v245, v264), 1);
											v269 = cne_r(v261, splat(4294967295u32 as u32));
											v270 = bic_r(v245, v269);
											v271 = bsl_r(v270, v267, v261);
											v272 = ceq_r(v255, splat(0u32 as u32));
											v275 = orr_r(v272, ceq_r(v271, splat(4294967295u32 as u32)));
											v276 = and_r(v245, v275);
											v277 = bic_r(v245, v276);
											v278 = bic_r(v277, v108);
											v279 = any(&v278);
											if v279 {
												(v288, v289, v290) = (v278, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
												'l42: loop {
													'b50: {
														v291 = any(&v288);
														if v291 {
															v295 = clt_r(v289, splat(v133 as u32));
															v298 = and_r(v295, ceq_r(v290, R([vdupq_n_u32(0); 1])));
															v299 = and_r(v288, v298);
															v300 = any(&v299);
															if v300 {
																'b57: {
																	v304 = add_r(splat(v131 as u32), mul_r(splat(8u32 as u32), v289));
																	v307 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v299, v304), 1);
																	v309 = cne_r(v307, v255);
																	v310 = and_r(v299, v309);
																	v311 = bic_r(v299, v310);
																	v312 = bic_r(v311, v108);
																	v313 = any(&v312);
																	if v313 {
																		'b61: {
																			v316 = add_r(v304, splat(4u32 as u32));
																			v319 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v312, v316), 1);
																			v320 = R(core::array::from_fn(|r| vshlq_u32(v319.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))));
																			if v313 {
																				(v327, v328, v329) = (0u32, splat(0u32 as u32), splat64(0u64 as u64));
																				'l60: loop {
																					v333 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v320.0[r], vdupq_n_s32(-(((v327 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
																					v334 = and_r(v312, v333);
																					v335 = (v327 as u64);
																					v340 = bsl_w(v334, orr_r(v329, shlv64(splat64(v335 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v328), R([vdupq_n_u32(0); 1]))), splat(63)))), v329);
																					v342 = bsl_r(v334, add_r(v328, splat(1u32 as u32)), v328);
																					if v313 {
																						v355 = v327.wrapping_add(1u32);
																						if v313 {
																							if ((v355 < 16u32)) {
																								(v327, v328, v329) = (v355, v342, v340);
																								continue 'l60;
																							} else {
																								(v344, v345) = (v340, v342);
																								break 'b61;
																							}
																						} else {
																							(v344, v345) = (v340, v342);
																							break 'b61;
																						}
																					} else {
																						(v344, v345) = (v340, v342);
																						break 'b61;
																					}
																				}
																			} else {
																				(v344, v345) = (splat64(0u64 as u64), splat(0u32 as u32));
																				break 'b61;
																			}
																		}
																		v346 = (words1(v271)[first(&v312) & 7] as u32);
																		v347 = (l64(v344)[first(&v312) & 7] as u64);
																		v348 = (words1(v345)[first(&v312) & 7] as u32);
																		v349 = ibe6d2a39507c3c2f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v312, v65, v346, v347, v348);
																		v351 = bsl_r(v312, ceq_r(v349, R([vdupq_n_u32(0); 1])), v290);
																		v323 = v351;
																		break 'b57;
																	} else {
																		v323 = v290;
																		break 'b57;
																	}
																}
																v324 = bic_r(v299, v108);
																v325 = any(&v324);
																if v325 {
																	v364 = bsl_r(v324, add_r(v289, splat(1u32 as u32)), v289);
																	(v288, v289, v290) = (v324, v364, v323);
																	continue 'l42;
																} else {
																	v293 = v323;
																	break 'b50;
																}
															} else {
																v293 = v290;
																break 'b50;
															}
														} else {
															v293 = v290;
															break 'b50;
														}
													}
													if v279 {
														v367 = v293;
														v368 = and_r(v278, v367);
														v369 = any(&v368);
														if v369 {
															v373 = add_r(splat(v231 as u32), mul_r(splat(4u32 as u32), v238));
															{ let i = words1(v373); stj_u32(v368, v255, |j| ((0u64.wrapping_add((v126 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v378 = bsl_r(v368, add_r(v238, splat(1u32 as u32)), v238);
															v284 = v378;
															break 'b43;
														} else {
															v284 = v238;
															break 'b43;
														}
													} else {
														v284 = v238;
														break 'b43;
													}
												}
											} else {
												v284 = v238;
												break 'b43;
											}
										}
										v285 = bic_r(v245, v108);
										v286 = any(&v285);
										if v286 {
											v382 = bsl_r(v285, add_r(v237, splat(1u32 as u32)), v237);
											(v236, v237, v238) = (v285, v382, v284);
											continue 'l30;
										} else {
											v241 = v284;
											break 'b37;
										}
									} else {
										v241 = v238;
										break 'b37;
									}
								} else {
									v241 = v238;
									break 'b37;
								}
							}
							if v110 {
								(((v126.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words1(v241)[last(&v109)] as u32));
								return ;
							} else {
								return ;
							}
						}
					} else {
						return ;
					}
				}
			}
		} else {
			return ;
		}
	}
}

/// `wave_join_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9fc309037c34a9ca(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia00aee8a8156deae(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v17: R<1>;
	let mut v48: R<1>;
	let mut v60: bool;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v103: R<1>;
	let mut v108: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: u32;
	let mut v116: bool;
	let mut v119: R<1>;
	let mut v131: R<1>;
	let mut v127: u32;
	let mut v129: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v132: R<1>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u64;
	let mut v153: u32;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v170: u32;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v174: u32;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: u64;
	let mut v184: u32;
	let mut v185: u32;
	let mut v186: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v196: u64;
	let mut v198: u64;
	let mut v201: u32;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v233: u64;
	let mut v234: R<1>;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v332: u64;
	let mut v335: R<1>;
	let mut v337: R<2>;
	let mut v339: R<1>;
	let mut v342: R<1>;
	let mut v255: R<1>;
	let mut v256: u32;
	let mut v258: u32;
	let mut v260: u32;
	let mut v261: u32;
	let mut v263: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v343: bool;
	let mut v274: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v349: u32;
	let mut v352: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v362: R<1>;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v368: u64;
	let mut v371: R<1>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v377: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v290: R<1>;
	let mut v292: R<2>;
	let mut v293: u32;
	let mut v294: R<2>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v513: u32;
	let mut v517: R<1>;
	let mut v301: R<1>;
	let mut v323: R<1>;
	let mut v387: R<1>;
	let mut v388: u64;
	let mut v389: u32;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v398: R<2>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v411: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v425: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v428: R<2>;
	let mut v433: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v426: bool;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v492: R<2>;
	let mut v497: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v507: R<1>;
	let mut v510: R<1>;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v511: R<1>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v463: R<1>;
	let mut v464: R<2>;
	let mut v466: R<1>;
	let mut v468: R<2>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 1]);
	v60 = false;
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (cx.fp as u64).wrapping_add(7936);
	v76 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v78 = (cx.fp as u64).wrapping_add(50688);
	core::ptr::copy((v78 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	core::ptr::copy((v76 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v81 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v17, a5, a3, a27);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v85 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v17, a5, a3, v81);
			v89 = a1.wrapping_add((((v81.wrapping_mul(v71) as u64)).wrapping_mul(4u64)));
			v92 = a2.wrapping_add(((v81.wrapping_mul(v73) as u64)));
			v98 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v103 = add_r(splat(a27.wrapping_sub(v85).wrapping_mul(8u32) as u32), a28);
			v108 = (((v99.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v103, splat(v108 as u32));
			v110 = v109;
			v111 = bic_r(v17, v110);
			v112 = any(&v111);
			if v112 {
				'b8: {
					v115 = (((v100.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v116 = (v115 != 0u32);
					if v116 {
						v131 = splat(if v116 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v127 = (((v100.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v129 = bsl_r(v111, splat(if ((v127 != 0u32)) { u32::MAX } else { 0 }), splat(if v116 { u32::MAX } else { 0 }));
						v131 = v129;
						break 'b8;
					}
				}
				v132 = bsl_r(v111, v131, v109);
				v119 = v132;
				break 'b7;
			} else {
				v119 = v109;
				break 'b7;
			}
		}
		v120 = v119;
		v121 = and_r(v17, v120);
		v122 = bic_r(v17, v121);
		v123 = any(&v122);
		if v123 {
			v135 = (((v89.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v122, v75, v135);
			v138 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v122, v75, v138);
			v141 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v122, v75, v141);
			v144 = (((v89.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v122, v75, v144);
			v147 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v148 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v122, v75, v147);
			v150 = (((v89.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v151 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v122, v75, v150);
			v152 = v148.wrapping_add(324u64);
			v153 = (((v152 as u64)) as *const u32).read_unaligned();
			v157 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v153 as u32), v103), splat(3u32 as u32))));
			v160 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v122, v157), 1);
			v163 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v164 = and_r(v122, v163);
			v165 = orr_r(v121, v164);
			v166 = bic_r(v122, v165);
			v167 = any(&v166);
			if v167 {
				v170 = (((v92 as u64)) as *const u32).read_unaligned();
				v172 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v173 = i4b73c8475ffcb7fc(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v166, v136, v145, v148, v103, v170);
				v174 = (((v152 as u64)) as *const u32).read_unaligned();
				v178 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v174 as u32), v103), splat(0u32 as u32))));
				v181 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v166, v178), 1);
				v182 = ifa47c79e99d04adc(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v166, v136, v181, v170);
				v183 = v151.wrapping_add(320u64);
				v184 = (((v183 as u64)) as *const u32).read_unaligned();
				v185 = v184.wrapping_sub(1u32);
				v186 = (cx.fp as u64).wrapping_add(22784);
				v188 = (((v89.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v189 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v166, v75, v188);
				v191 = (((v89.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				v192 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v166, v75, v191);
				v194 = (((v89.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v195 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v166, v75, v194);
				v196 = (cx.fp as u64).wrapping_add(24576);
				iadbe811e8bd759e5(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v166, v89, v189, v192, 5u32, v172, 2u32, v195);
				v198 = (cx.fp as u64).wrapping_add(37376);
				core::ptr::copy((v198 as u64) as *const u8, (v196 as u64) as *mut u8, 56);
				core::ptr::copy((v196 as u64) as *const u8, (v186 as u64) as *mut u8, 56);
				v201 = (((v152 as u64)) as *const u32).read_unaligned();
				v205 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v201 as u32), v103), splat(2u32 as u32))));
				v208 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v166, v205), 1);
				v209 = v208;
				v210 = iedf780082279d425(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v166, v136, v145, v148, v103, v170);
				v211 = cne_r(v210, splat(4294967295u32 as u32));
				v212 = idf69d48dfc05bccb(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v166, v136, v145, v148, v103, v170, v172);
				v213 = iddd6c00586096581(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v166, v75, v136, v139, v142, v145, v186, v148, v103, v182, v212);
				v214 = and_r(v213, splat(v185 as u32));
				(v217, v218, v219, v220, v221) = (v166, splat(0u32 as u32), v214, splat(if false { u32::MAX } else { 0 }), v48);
				'l13: loop {
					'b18: {
						v222 = any(&v217);
						if v222 {
							v228 = cle_r(v218, splat(v185 as u32));
							v229 = and_r(v217, v228);
							v230 = any(&v229);
							if v230 {
								'b23: {
									v233 = v151.wrapping_add(384u64);
									v234 = mul_r(splat(16u32 as u32), v219);
									v236 = add64(splat64(v233 as u64), cat_w(v234, R([vdupq_n_u32(0); 1])));
									v237 = { let a = at(0u64.wrapping_add((v233 as u64)), v234, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v229); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v239 = ceq_r(v237, splat(0u32 as u32));
									v240 = and_r(v229, v239);
									v241 = any(&v240);
									if v241 {
										v245 = { let a = at(0u64.wrapping_add((v233 as u64)), v234, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v103, splat(1u32 as u32))); let b = bits(&v240); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
										v246 = bsl_r(v240, v245, v237);
										v249 = v246;
										break 'b23;
									} else {
										v249 = v237;
										break 'b23;
									}
								}
								'b30: {
									v251 = ceq_r(v249, splat(0u32 as u32));
									v252 = and_r(v229, v251);
									v253 = any(&v252);
									if v253 {
										v255 = bsl_r(v252, splat(if true { u32::MAX } else { 0 }), v220);
										v256 = (((v183 as u64)) as *const u32).read_unaligned();
										v258 = 384u32.wrapping_add(16u32.wrapping_mul(v256));
										v260 = (((v151.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v261 = 8u32.wrapping_mul(v260);
										v263 = add_r(splat(v258 as u32), mul_r(splat(v261 as u32), v219));
										(v272, v273) = (v252, splat(0u32 as u32));
										'l29: loop {
											'b42: {
												v274 = any(&v272);
												if v274 {
													v279 = add_r(v182, splat(8u32 as u32));
													v282 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v272, v279), 1);
													v284 = clt_r(v273, v282);
													v285 = and_r(v272, v284);
													v286 = any(&v285);
													if v286 {
														v290 = add_r(v263, mul_r(splat(8u32 as u32), v273));
														v292 = add64(splat64(v151 as u64), cat_w(v290, R([vdupq_n_u32(0); 1])));
														v293 = (words1(v273)[first(&v285) & 7] as u32);
														v294 = i60fab9acfd7a0e09(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v285, v75, v136, v139, v142, v145, v186, v148, v103, v182, v293);
														{ let i = words1(v290); stj_u64(v285, v294, |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v296 = bic_r(v285, v165);
														v297 = any(&v296);
														if v297 {
															v301 = bsl_r(v296, add_r(v273, splat(1u32 as u32)), v273);
															(v272, v273) = (v296, v301);
															continue 'l29;
														} else {
															break 'b42;
														}
													} else {
														break 'b42;
													}
												} else {
													break 'b42;
												}
											}
											v276 = bic_r(v252, v165);
											v277 = orr_r(v221, v276);
											(v266, v267) = (v277, v255);
											break 'b30;
										}
									} else {
										(v266, v267) = (v221, v220);
										break 'b30;
									}
								}
								'b43: {
									v268 = bic_r(v229, v266);
									v269 = bic_r(v268, v165);
									v270 = any(&v269);
									if v270 {
										v305 = i0cfaaf5fe077f111(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v269, v75, v136, v139, v142, v145, v186, v148, v103, v182, v212, sub_r(v249, splat(1u32 as u32)), v170, v172);
										v306 = v305;
										v307 = and_r(v269, v306);
										v308 = orr_r(v266, v307);
										v309 = bic_r(v269, v308);
										v310 = bic_r(v309, v165);
										v313 = bsl_r(v310, and_r(add_r(v219, splat(1u32 as u32)), splat(v185 as u32)), v219);
										(v316, v317) = (v308, v313);
										break 'b43;
									} else {
										(v316, v317) = (v266, v219);
										break 'b43;
									}
								}
								v318 = bic_r(v229, v316);
								v319 = bic_r(v318, v165);
								v320 = any(&v319);
								if v320 {
									v323 = bsl_r(v319, add_r(v218, splat(1u32 as u32)), v218);
									(v217, v218, v219, v220, v221) = (v319, v323, v317, v267, v316);
									continue 'l13;
								} else {
									(v224, v225) = (v317, v267);
									break 'b18;
								}
							} else {
								(v224, v225) = (v219, v220);
								break 'b18;
							}
						} else {
							(v224, v225) = (v219, v220);
							break 'b18;
						}
					}
					if v167 {
						'b28: {
							v326 = v211;
							v327 = and_r(v166, v326);
							v328 = bic_r(v166, v326);
							v329 = any(&v327);
							if v329 {
								v332 = v151.wrapping_add(384u64);
								v335 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v224), splat(1u32 as u32)));
								v337 = add64(splat64(v332 as u64), cat_w(v335, R([vdupq_n_u32(0); 1])));
								{ let a = at(0u64.wrapping_add((v332 as u64)), v335, 1); let xs = words1(v209); let ys = [0; 8]; let b = bits(&v327); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v342 = v225;
								break 'b28;
							} else {
								v342 = splat(if v60 { u32::MAX } else { 0 });
								break 'b28;
							}
						}
						'b39: {
							v343 = any(&v328);
							if v343 {
								'b44: {
									v345 = and_r(v212, splat(2147483647u32 as u32));
									v347 = add_r(splat(v172.wrapping_mul(8u32) as u32), v345);
									v349 = (((v145.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v352 = add_r(add_r(splat(v349 as u32), mul_r(splat(128u32 as u32), v347)), splat(8u32 as u32));
									v355 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v328, v352), 1);
									v356 = cne_r(v355, splat(0u32 as u32));
									v357 = v356;
									v358 = and_r(v328, v357);
									v359 = any(&v358);
									if v359 {
										v368 = v151.wrapping_add(384u64);
										v371 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v224), splat(2u32 as u32)));
										v373 = add64(splat64(v368 as u64), cat_w(v371, R([vdupq_n_u32(0); 1])));
										v374 = iec4606c206b55a54(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v358, v75, v136, v145, v186, v148, v103);
										{ let a = at(0u64.wrapping_add((v368 as u64)), v371, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v374)))); let ys = [0; 8]; let b = bits(&v358); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b44;
									} else {
										break 'b44;
									}
								}
								v381 = ceq_r(v225, R([vdupq_n_u32(0); 1]));
								v382 = and_r(v328, v381);
								v383 = bic_r(v328, v381);
								v384 = bsl_r(v382, splat(if false { u32::MAX } else { 0 }), v342);
								v385 = any(&v383);
								if v385 {
									'b57: {
										v387 = and_r(v383, v357);
										v388 = (cx.fp as u64).wrapping_add(22824);
										v389 = (((base_on(&v387, (v388 as u64)) as u64)) as *const u32).read_unaligned();
										v392 = and_r(v356, splat(if ((v389 != 0u32)) { u32::MAX } else { 0 }));
										v393 = and_r(v383, v392);
										v394 = bic_r(v383, v392);
										v395 = any(&v393);
										if v395 {
											v398 = fla((cx.fp as u64).wrapping_add(28416), 128);
											v399 = i26a78f58fef95fed(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v393, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), splat64(v186 as u64), splat64(v148 as u64), v103, v182, v398);
											v400 = ib5c7a6c8d54a50c4(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v393, splat64(v75 as u64), splat64(v145 as u64), splat64(v186 as u64), v345, v398, v399);
											v402 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v209.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v403 = and_r(v393, v402);
											v404 = bic_r(v393, v402);
											v405 = ceq_r(v400, splat(0u32 as u32));
											v406 = bsl_r(v403, v405, v384);
											v407 = any(&v404);
											if v407 {
												'b64: {
													v413 = v405;
													v414 = and_r(v404, v413);
													v415 = bic_r(v404, v413);
													v416 = any(&v414);
													if v416 {
														'b67: {
															v419 = ceq_r(v173, splat(4294967295u32 as u32));
															v420 = v419;
															v421 = bic_r(v414, v420);
															v422 = any(&v421);
															if v422 {
																v428 = fla((cx.fp as u64).wrapping_add(33792), 176);
																cpy(at((cx.fp as u64).wrapping_add(33792), iota(0), 176), [(v75 as u64); 8], &v421, 176);
																v433 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v173), splat(2u32 as u32))));
																v436 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v421, v433), 1);
																v437 = i9b0a959611412897(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v421, v428, splat64(v151 as u64), v224, v399, v436);
																v439 = bsl_r(v421, ceq_r(v437, splat(4294967295u32 as u32)), v419);
																v442 = v439;
																break 'b67;
															} else {
																v442 = v419;
																break 'b67;
															}
														}
														v443 = bsl_r(v414, v442, v406);
														v425 = v443;
														break 'b64;
													} else {
														v425 = v406;
														break 'b64;
													}
												}
												v426 = any(&v415);
												if v426 {
													'b73: {
														v446 = ceq_r(and_r(v400, splat(2147483648u32 as u32)), splat(0u32 as u32));
														v447 = v446;
														v448 = and_r(v415, v447);
														v449 = any(&v448);
														if v449 {
															v452 = fla((cx.fp as u64).wrapping_add(33792), 176);
															cpy(at((cx.fp as u64).wrapping_add(33792), iota(0), 176), [(v75 as u64); 8], &v448, 176);
															v454 = fla((cx.fp as u64).wrapping_add(39424), 56);
															cpy(at((cx.fp as u64).wrapping_add(39424), iota(0), 56), [(v186 as u64); 8], &v448, 56);
															v456 = ld_u64(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 56);
															v457 = fla((cx.fp as u64).wrapping_add(39456), 56);
															v458 = ld_u32(((cx.fp as u64).wrapping_add(39456)) as *const u8, iota(0), 56);
															v463 = lda_u32(add64(v456, mul64(cat_w(add_r(v458, v345), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v448);
															v464 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v448, v452, v463);
															v466 = sub_r(and_r(v400, splat(268435455u32 as u32)), splat(1u32 as u32));
															v468 = lda_u64(add64(v464, splat64(600u64 as u64)), v448);
															v474 = lda_u32(add64(v464, add64(v468, cat_w(mul_r(splat(4u32 as u32), v466), R([vdupq_n_u32(0); 1])))), v448);
															v476 = bsl_r(v448, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v474.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v446);
															v479 = v476;
															break 'b73;
														} else {
															v479 = v446;
															break 'b73;
														}
													}
													v480 = bsl_r(v415, v479, v425);
													v410 = v480;
													break 'b57;
												} else {
													v410 = v425;
													break 'b57;
												}
											} else {
												v410 = v406;
												break 'b57;
											}
										} else {
											v410 = v384;
											break 'b57;
										}
									}
									v411 = any(&v394);
									if v411 {
										'b70: {
											v482 = ceq_r(v173, splat(4294967295u32 as u32));
											v483 = v482;
											v484 = bic_r(v394, v483);
											v485 = any(&v484);
											if v485 {
												v488 = add_r(v182, splat(8u32 as u32));
												v491 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v484, v488), 1);
												v492 = fla((cx.fp as u64).wrapping_add(33792), 176);
												cpy(at((cx.fp as u64).wrapping_add(33792), iota(0), 176), [(v75 as u64); 8], &v484, 176);
												v497 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v173), splat(2u32 as u32))));
												v500 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v484, v497), 1);
												v501 = i9b0a959611412897(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v484, v492, splat64(v151 as u64), v224, v491, v500);
												v502 = cne_r(v501, splat(4294967295u32 as u32));
												v503 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v209.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v504 = and_r(v502, splat(1));
												v507 = bsl_r(v484, ceq_r(v504, and_r(v503, splat(1))), v482);
												v510 = v507;
												break 'b70;
											} else {
												v510 = v482;
												break 'b70;
											}
										}
										v511 = bsl_r(v394, v510, v410);
										v362 = v511;
										break 'b39;
									} else {
										v362 = v410;
										break 'b39;
									}
								} else {
									v362 = v384;
									break 'b39;
								}
							} else {
								v362 = v342;
								break 'b39;
							}
						}
						v364 = ceq_r(v362, R([vdupq_n_u32(0); 1]));
						v365 = and_r(v166, v364);
						v366 = any(&v365);
						if v366 {
							v513 = (((v152 as u64)) as *const u32).read_unaligned();
							v517 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v513 as u32), v103), splat(3u32 as u32))));
							{ let i = words1(v517); stj_u32(v365, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
		} else {
			return ;
		}
	}
}

/// `xt_full`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia00fca5c1224ce0a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32, a5: u64, a6: u32, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: R<1>) {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v14 = fla((cx.fp as u64).wrapping_add(9984), 288);
	cpy(at((cx.fp as u64).wrapping_add(9984), iota(0), 288), [(a0 as u64); 8], &v0, 176);
	v16 = fla((cx.fp as u64).wrapping_add(10160), 288);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(10160)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(10168), 288);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(10168)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(10176), 288);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(10176)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(10184), 288);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a4 as u32), |j| (((cx.fp as u64).wrapping_add(10184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(9984).wrapping_add(208u64), iota(0), 288), [(a5 as u64); 8], &v0, 56);
	v26 = fla((cx.fp as u64).wrapping_add(10248), 288);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a6 as u32), |j| (((cx.fp as u64).wrapping_add(10248)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(10252), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a7, |j| (((cx.fp as u64).wrapping_add(10252)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(10256), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a8, |j| (((cx.fp as u64).wrapping_add(10256)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(10260), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a9, |j| (((cx.fp as u64).wrapping_add(10260)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(10264), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a10, |j| (((cx.fp as u64).wrapping_add(10264)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(10268), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a11, |j| (((cx.fp as u64).wrapping_add(10268)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(19456), 288);
	cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(9984), &v0, 288);
	return ;
}

/// `merge_enc_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia03a855349800b66(cx: Cx) {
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
	i7ef100a36c209fc4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_place_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia05f72c02c60734d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v102: R<1>;
	let mut v99: u32;
	let mut v100: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: u32;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v116: R<1>;
	v6 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(8704);
	v51 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(56832);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a5, a3, a29);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v76 = a29.wrapping_sub(v60);
			v78 = ceq_r(a30, splat(0u32 as u32));
			v79 = and_r(v6, v78);
			v80 = any(&v79);
			if v80 {
				'b8: {
					v82 = a27.wrapping_add(0u64);
					v87 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v88 = (v76 >= v87);
					if v88 {
						v102 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v99 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v100 = (v99 != 0u32);
							if v100 {
								v115 = splat(if v100 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v111 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v113 = bsl_r(v79, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v100 { u32::MAX } else { 0 }));
								v115 = v113;
								break 'b13;
							}
						}
						v116 = bsl_r(v79, v115, splat(if v88 { u32::MAX } else { 0 }));
						v102 = v116;
						break 'b8;
					}
				}
				v103 = v102;
				v104 = bic_r(v79, v103);
				v106 = (words1(bsl_r(v104, splat(0u32 as u32), splat(1u32 as u32)))[first(&v79) & 7] as u32);
				(((v82 as u64)) as *mut u32).write_unaligned(v106);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v93 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v94 = (v93 != 0u32);
		if v94 {
			return ;
		} else {
			v119 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v120 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v50, v64, v67, true);
			v122 = fla((cx.fp as u64).wrapping_add(59904), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(59904), &v6, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v6, 216);
			v125 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v126 = v64.wrapping_add(4u64);
			v127 = (((v126 as u64)) as *const u32).read_unaligned();
			v128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v50, v127);
			v129 = fla((cx.fp as u64).wrapping_add(21204), 216);
			v130 = ld_u32(((cx.fp as u64).wrapping_add(21204)) as *const u8, iota(0), 216);
			v131 = fla((cx.fp as u64).wrapping_add(36864), 64);
			i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v128, v130);
			v133 = fla((cx.fp as u64).wrapping_add(43008), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(43008), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v6, 64);
			v136 = (((v126 as u64)) as *const u32).read_unaligned();
			v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v50, v136);
			i6bf4e5aa191a7bee(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v119, v125, splat64(v137 as u64), v76, a30, a31, a27);
			return ;
		}
	}
}

/// `layer_kept`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0740f8d9a8d5ac8(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v61: i64;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v88: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	'b5: {
		v5 = k;
		v16 = (l64(a0)[first(&v5) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v5, v18);
		v20 = (l64(a2)[first(&v5) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v5, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a3)[first(&v5) & 7] as u64);
		v27 = eq64(a3, splat64(v25 as u64));
		v28 = bic_r(v5, v27);
		v29 = orr_r(v24, v28);
		v30 = any(&v29);
		if v30 {
			v33 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v5), R([vdupq_n_u32(0); 1]));
			v34 = v33;
			v35 = and_r(v5, v34);
			v36 = bic_r(v5, v35);
			v37 = any(&v36);
			if v37 {
				v43 = lda_u64(a0, v36);
				v45 = lda_u32(add64(v43, splat64(220u64 as u64)), v36);
				v46 = ceq_r(v45, splat(0u32 as u32));
				v51 = orr_r(v46, cgt_r(splat(8u32.wrapping_mul(a1.wrapping_add(1u32)) as u32), v45));
				v52 = and_r(v36, v51);
				v53 = orr_r(v35, v52);
				v54 = bic_r(v36, v53);
				v55 = any(&v54);
				if v55 {
					v58 = lda_u64(a0, v54);
					v59 = (!0u32);
					v61 = (((216u32 & v59)) as i64);
					v63 = lda_u32(add64(v58, splat64(216u64 as u64)), v54);
					v67 = lo::<1, 2>(add64(splat64(v61 as u64), mul64(sx64(v63), splat64((1i64 as i64) as u64))));
					v69 = add_r(v67, splat(8u32.wrapping_mul(a1) as u32));
					v70 = lda_u64(a0, v54);
					v74 = lda_u32(add64(v70, cat_w(add_r(v69, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v54);
					v76 = ceq_r(v74, splat(0u32 as u32));
					v77 = and_r(v54, v76);
					v78 = orr_r(v53, v77);
					v79 = bic_r(v54, v78);
					v80 = any(&v79);
					if v80 {
						v83 = lda_u64(a0, v79);
						v85 = cat_w(and_r(v69, splat(v59 as u32)), R([vdupq_n_u32(0); 1]));
						v88 = lda_u32(add64(v83, cat_w(v69, R([vdupq_n_u32(0); 1]))), v79);
						sta_u32(a2, v79, (lo::<1, 2>(add64(v85, mul64(sx64(v88), splat64((1i64 as i64) as u64))))));
						v94 = lda_u32(a2, v79);
						sta_u32(a3, v79, add_r(v94, v74));
						v97 = bsl_r(v79, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v41 = v97;
						break 'b5;
					} else {
						v41 = splat(if false { u32::MAX } else { 0 });
						break 'b5;
					}
				} else {
					v41 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v41 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v39 = i4248f5729dd17b85(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v16, a1, v20, v25);
			v41 = splat(if v39 { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v41;
}

/// `order_passes_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0c2a5aafc5f2c84(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
	let mut v42: u32;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v52: u32;
	let mut v56: u32;
	let mut v60: u64;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v74: R<1>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v102: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: u32;
	let mut v121: u32;
	let mut v122: u32;
	let mut v123: u32;
	v4 = k;
	v42 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (cx.fp as u64).wrapping_add(7936);
	v47 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v49 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v49 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	core::ptr::copy((v47 as u64) as *const u8, (v46 as u64) as *mut u8, 176);
	v52 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v52 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v56 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v52);
			v60 = a1.wrapping_add((((v52.wrapping_mul(v42) as u64)).wrapping_mul(4u64)));
			v63 = a2.wrapping_add(((v52.wrapping_mul(v44) as u64)));
			v69 = ((v52.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v74 = add_r(splat(a27.wrapping_sub(v56).wrapping_mul(8u32) as u32), a28);
			v79 = (((v70.wrapping_add((((0u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v80 = cge_r(v74, splat(v79 as u32));
			v81 = v80;
			v82 = bic_r(v4, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v86 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v87 = (v86 != 0u32);
					if v87 {
						v102 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v98 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v100 = bsl_r(v82, splat(if ((v98 != 0u32)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
						v102 = v100;
						break 'b8;
					}
				}
				v103 = bsl_r(v82, v102, v80);
				v90 = v103;
				break 'b7;
			} else {
				v90 = v80;
				break 'b7;
			}
		}
		v91 = v90;
		v92 = and_r(v4, v91);
		v93 = bic_r(v4, v92);
		v94 = any(&v93);
		if v94 {
			v105 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v106 = fla((cx.fp as u64).wrapping_add(24576), 144);
			i4004cd0d4c19d82f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v46, v60, v63);
			v108 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v93, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v93, 144);
			v112 = (((v60.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v113 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v46, v112);
			v114 = fla((cx.fp as u64).wrapping_add(20096), 144);
			v115 = ld_u32(((cx.fp as u64).wrapping_add(20096)) as *const u8, iota(0), 144);
			v116 = ic3472fd33ad5fce3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v105);
			v117 = iebe255271f967c1c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v105);
			v118 = fla((cx.fp as u64).wrapping_add(20076), 144);
			v119 = ld_u32(((cx.fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
			v120 = (((cx.fp as u64).wrapping_add(20096).wrapping_add(first(&v93) as u64 * 144)) as *const u32).read_unaligned();
			v121 = (words1(v116)[first(&v93) & 7] as u32);
			v122 = (words1(v117)[first(&v93) & 7] as u32);
			v123 = (((cx.fp as u64).wrapping_add(20076).wrapping_add(first(&v93) as u64 * 144)) as *const u32).read_unaligned();
			if1c6a64ba46c7e55(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v105, v113, v120, v113, v121, v122, v123, v74);
			return ;
		} else {
			return ;
		}
	}
}

/// `wv_xany`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0fd9c104191269e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: u32;
	let mut v42: u32;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	'b5: {
		v3 = k;
		v16 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v23 = add_r(a1, splat(4u32 as u32));
		v26 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v3, v23), 1);
		v27 = i73dc7f157f8ff9a4(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v3, v16, v26);
		v29 = ceq_r(v27, splat(4294967295u32 as u32));
		v30 = and_r(v3, v29);
		v31 = bic_r(v3, v30);
		v32 = any(&v31);
		if v32 {
			v35 = (((v20.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v42 = (((v20.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v35.wrapping_mul(v22).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v44 = if3bbe4634f368aeb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v31, a0, v27, a2, ((v42 as i32)));
			v46 = ceq_r(v44, splat(4294967295u32 as u32));
			v47 = and_r(v31, v46);
			v48 = orr_r(v30, v47);
			v49 = bic_r(v31, v48);
			v50 = any(&v49);
			if v50 {
				v55 = fla((cx.fp as u64).wrapping_add(10240), 368);
				v56 = fla((cx.fp as u64).wrapping_add(22016), 368);
				ifd1affbf6739c015(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v49, a0, a1, v27, v44);
				v58 = fla((cx.fp as u64).wrapping_add(69632), 368);
				cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(69632), &v49, 368);
				cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(22016), &v49, 368);
				v61 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v49, v55);
				(v64, v65, v66, v67) = (v49, v61, splat(if false { u32::MAX } else { 0 }), v48);
				'l6: loop {
					'b11: {
						v68 = any(&v64);
						if v68 {
							v76 = cne_r(v65, splat(4294967295u32 as u32));
							v77 = and_r(v64, v76);
							v78 = any(&v77);
							if v78 {
								v81 = ib466152a1f6ed672(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v77, a0, a1, v27, v44, v65);
								v82 = v81;
								v83 = and_r(v77, v82);
								v84 = bsl_r(v83, splat(if true { u32::MAX } else { 0 }), v66);
								v85 = orr_r(v67, v83);
								v86 = bic_r(v77, v85);
								v87 = any(&v86);
								if v87 {
									v90 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v86, v55);
									v91 = bsl_r(v86, v90, v65);
									(v64, v65, v66, v67) = (v86, v91, v84, v85);
									continue 'l6;
								} else {
									(v70, v71) = (v85, v84);
									break 'b11;
								}
							} else {
								(v70, v71) = (v67, v66);
								break 'b11;
							}
						} else {
							(v70, v71) = (v67, v66);
							break 'b11;
						}
					}
					v72 = bic_r(v49, v70);
					v73 = bsl_r(v72, splat(if false { u32::MAX } else { 0 }), v71);
					v53 = v73;
					break 'b5;
				}
			} else {
				v53 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v53 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v53;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia131652866cad4db(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	v1 = k;
	v10 = i7b0799f45714a1dc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
	v12 = lo::<1, 2>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<1, 2>(v10);
	v14 = i4fe43e6d8ebc1b10(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, 0u32, 4u32);
	v15 = lo::<1, 2>(v14);
	(v17, v18, v19) = (v1, splat(1u32 as u32), v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(v18, v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = id7a326498bfd38b6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, a0, a1, a2, v12, v18, 1u32, 2u32, add_r(sub_r(a3, v13), v18));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v38 = bsl_r(v26, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19) = (v26, v38, v34);
						continue 'l1;
					} else {
						v22 = v34;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `sk_group_add_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia16b5b21e1e181cd(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: R<1>, a4: u32, a5: u64) {
	let mut v7: R<1>;
	let mut v16: i64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v65: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: u32;
	let mut v70: i64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v82: R<1>;
	let mut v85: u64;
	let mut v86: i64;
	let mut v87: R<2>;
	let mut v88: i64;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v83: R<1>;
	let mut v113: u32;
	let mut v103: R<1>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v125: R<2>;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: u32;
	let mut v175: bool;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v143: R<2>;
	let mut v144: u64;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v192: R<1>;
	let mut v150: u64;
	let mut v151: u64;
	let mut v154: u64;
	let mut v155: u64;
	let mut v158: u64;
	let mut v159: u64;
	let mut v160: u64;
	let mut v183: R<2>;
	let mut v188: R<1>;
	v7 = k;
	v16 = 0i64;
	v21 = 0u64;
	v24 = (l64(a1)[first(&v7) & 7] as u64);
	v26 = eq64(a1, splat64(v24 as u64));
	v27 = bic_r(v7, v26);
	v28 = any(&v27);
	if v28 {
		v30 = i4f569fe8415ca00c(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v7, a1);
		(v34, v35) = (v7, splat(0u32 as u32));
		'l3: loop {
			v36 = any(&v34);
			if v36 {
				v39 = clt_r(v35, v30);
				v40 = and_r(v34, v39);
				v41 = any(&v40);
				if v41 {
					'b10: {
						v44 = add_r(v35, a3);
						v46 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
						v47 = (v46 as u32);
						v49 = clt_r(v44, v30);
						v50 = and_r(v40, v49);
						v51 = bic_r(v40, v49);
						v52 = any(&v50);
						if v52 {
							v55 = ie6a3059b97ea9a05(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v50, a1, v44, splat(a2 as u32));
							v58 = v55;
							break 'b10;
						} else {
							v58 = splat64(v16 as u64);
							break 'b10;
						}
					}
					'b13: {
						v59 = bsl_w(v51, splat64((0i64 as i64) as u64), v58);
						v60 = (v47 == 3u32);
						if v60 {
							v65 = splat(if v60 { u32::MAX } else { 0 });
							break 'b13;
						} else {
							'b20: {
								v63 = (v47 == 1u32);
								if v63 {
									'b22: {
										v76 = cge_r(v44, v30);
										v77 = v76;
										v78 = bic_r(v40, v77);
										v79 = any(&v78);
										if v79 {
											v85 = a0.wrapping_add(24u64);
											v86 = (((v85 as u64)) as *const i64).read_unaligned();
											v87 = sub64(v59, splat64(v86 as u64));
											v88 = (((v85 as u64)) as *const i64).read_unaligned();
											v89 = ge64s(v59, splat64(v88 as u64));
											v91 = and_r(v89, ge64s(v87, splat64((0i64 as i64) as u64)));
											v94 = and_r(v91, lt64s(v87, splat64((4096i64 as i64) as u64)));
											v95 = bic_r(v78, v94);
											v99 = bsl_r(v78, cne_r(bsl_r(v95, splat(4294967295u32 as u32), (lo::<1, 2>(v87))), splat(4294967295u32 as u32)), v76);
											v102 = v99;
											break 'b22;
										} else {
											v102 = v76;
											break 'b22;
										}
									}
									v103 = bsl_r(v40, v102, splat(if v63 { u32::MAX } else { 0 }));
									v82 = v103;
									break 'b20;
								} else {
									v82 = splat(if v63 { u32::MAX } else { 0 });
									break 'b20;
								}
							}
							v83 = bsl_r(v40, v82, splat(if v60 { u32::MAX } else { 0 }));
							v65 = v83;
							break 'b13;
						}
					}
					'b21: {
						v66 = v65;
						v67 = bic_r(v40, v66);
						v69 = i776cc07a2c411126(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v40, bsl_r(v67, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
						v70 = (a5 as i64);
						v72 = ceq_r(a3, splat(0u32 as u32));
						v73 = and_r(v40, v72);
						v74 = any(&v73);
						if v74 {
							((((((v70 as u64)).wrapping_add(0u64)) as u64)) as *mut u32).write_unaligned(v69);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					'b31: {
						v113 = ((((((v70 as u64)).wrapping_add(0u64)) as u64)) as *const u32).read_unaligned();
						if ((v113 != 0u32)) {
							'b29: {
								if v52 {
									v121 = i42c81d183e838b6c(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v50, a0, v59);
									v124 = v121;
									break 'b29;
								} else {
									v124 = splat64(v21 as u64);
									break 'b29;
								}
							}
							v125 = bsl_w(v51, splat64(0u64 as u64), v124);
							v128 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v40, (lo::<1, 2>(and_r(v125, splat64(65535u64 as u64)))), a3, a4, a5);
							v131 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v40, (lo::<1, 2>(shr64(v125, (16u64 as u32) % 64))), a3, a4, a5);
							v133 = eq64(v125, splat64(1u64 as u64));
							v134 = bic_r(v40, v133);
							v136 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v40, bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
							if v74 {
								v138 = sub_r(v30, v35);
								v140 = clt_r(v138, splat(a4 as u32));
								v141 = bic_r(v73, v140);
								v143 = cat_w(bsl_r(v141, splat(a4 as u32), v138), R([vdupq_n_u32(0); 1]));
								v144 = (((a0 as u64)) as *const u64).read_unaligned();
								(((a0 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v144 as u64), v143))[last(&v73)] as u64));
								if ((v47 == 1u32)) {
									v150 = a0.wrapping_add(40u64);
									v151 = (v128 as u64);
									v154 = v151.wrapping_add((((v131 as u64)).wrapping_shl(16u64 as u32)));
									v155 = (((v150 as u64)) as *const u64).read_unaligned();
									(((v150 as u64)) as *mut u64).write_unaligned(v155.wrapping_add(v154));
									v158 = a0.wrapping_add(32u64);
									v159 = (v136 as u64);
									v160 = (((v158 as u64)) as *const u64).read_unaligned();
									(((v158 as u64)) as *mut u64).write_unaligned(v160.wrapping_add(v159));
									break 'b31;
								} else {
									break 'b31;
								}
							} else {
								break 'b31;
							}
						} else {
							if v74 {
								v167 = clt_r(sub_r(v30, v35), splat(a4 as u32));
								v168 = bic_r(v73, v167);
								v170 = bsl_r(v168, add_r(v35, splat(a4 as u32)), v30);
								(v173, v174) = (v73, v35);
								'l30: loop {
									v175 = any(&v173);
									if v175 {
										v178 = clt_r(v174, v170);
										v179 = and_r(v173, v178);
										v180 = any(&v179);
										if v180 {
											v183 = ie6a3059b97ea9a05(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v179, a1, v174, splat(a2 as u32));
											i0e40ea8bdd61f15d(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v179, a0, v183, 1u64);
											if v180 {
												v188 = bsl_r(v179, add_r(v174, splat(1u32 as u32)), v174);
												(v173, v174) = (v179, v188);
												continue 'l30;
											} else {
												break 'b31;
											}
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								}
							} else {
								break 'b31;
							}
						}
					}
					if v41 {
						v192 = bsl_r(v40, add_r(v35, splat(a4 as u32)), v35);
						(v34, v35) = (v40, v192);
						continue 'l3;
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
		i506f07d04da6dbfe(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, v24, a2, a3, a4, a5);
		return ;
	}
}

