//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `ch_rank_of`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0b160ff769e8d21b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<4>, a4: R<4>, a5: R<2>, a6: R<2>, a7: R<2>) -> R<2> {
	let mut v6: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v95: R<2>;
	let mut v101: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v154: u32;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v176: R<4>;
	let mut v179: R<2>;
	let mut v180: u32;
	let mut v181: R<2>;
	let mut v148: R<2>;
	let mut v182: bool;
	let mut v194: bool;
	let mut v184: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v232: R<4>;
	let mut v233: R<2>;
	let mut v234: R<4>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v210: u64;
	let mut v211: u32;
	let mut v213: bool;
	let mut v246: R<4>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<4>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<4>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<4>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v216: u32;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v277: R<2>;
	let mut v278: u32;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v281: bool;
	let mut v229: u32;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v294: u32;
	let mut v295: R<2>;
	let mut v298: R<4>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v308: u32;
	let mut v311: R<4>;
	let mut v314: R<4>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v334: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v325: R<2>;
	let mut v342: R<4>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v349: R<4>;
	let mut v351: R<2>;
	let mut v354: R<2>;
	let mut v373: R<4>;
	let mut v376: R<4>;
	let mut v379: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v385: bool;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v365: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: bool;
	let mut v387: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v395: R<4>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v370: R<2>;
	let mut v402: R<4>;
	let mut v404: R<2>;
	let mut v407: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: bool;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v550: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v560: R<2>;
	let mut v562: R<2>;
	let mut v565: R<2>;
	let mut v416: R<4>;
	let mut v417: R<4>;
	let mut v418: R<2>;
	let mut v425: R<2>;
	let mut v426: u32;
	let mut v427: R<2>;
	let mut v421: R<2>;
	let mut v428: bool;
	let mut v422: R<2>;
	let mut v423: bool;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v537: R<2>;
	let mut v436: R<4>;
	let mut v437: R<2>;
	let mut v440: R<2>;
	let mut v441: u32;
	let mut v442: R<2>;
	let mut v443: bool;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v445: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v463: u32;
	let mut v464: R<2>;
	let mut v467: R<4>;
	let mut v468: R<4>;
	let mut v470: R<2>;
	let mut v473: R<2>;
	let mut v482: u32;
	let mut v485: R<2>;
	let mut v488: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: bool;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v493: R<2>;
	let mut v494: bool;
	let mut v478: u32;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<4>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v509: R<2>;
	let mut v512: R<4>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v510: bool;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: bool;
	let mut v534: u32;
	let mut v522: R<4>;
	let mut v523: R<2>;
	let mut v525: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	'b3: {
		v6 = k;
		v33 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v34 = add_r(a2, splat(0u32 as u32));
		v37 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v6, v34), 1);
		v39 = sx64(v37);
		v40 = add_r(a2, splat(4u32 as u32));
		v43 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v6, v40), 1);
		v44 = cne_r(v43, splat(1u32 as u32));
		v45 = v44;
		v46 = bic_r(v6, v45);
		v47 = any(&v46);
		if v47 {
			v49 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vpopcntq_u32(a6.0[r]); r += 1; } R(_o) };
			v51 = bsl_r(v46, cne_r(v49, splat(1u32 as u32)), v44);
			v54 = v51;
			break 'b3;
		} else {
			v54 = v44;
			break 'b3;
		}
	}
	'b7: {
		v58 = orr_r(v54, cne_r(a7, sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(a5.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32))));
		v62 = orr_r(v58, cge_r(add_r(a5, splat(1u32 as u32)), splat(16u32 as u32)));
		v63 = and_r(v6, v62);
		v64 = bic_r(v6, v63);
		v65 = any(&v64);
		if v65 {
			v68 = ceq_r(a6, splat(0u32 as u32));
			v69 = bic_r(v64, v68);
			v72 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vclzq_u32(and_r(a6, sub_r(splat(0u32 as u32), a6)).0[r]); r += 1; } R(_o) };
			v74 = bsl_r(v69, sub_r(splat(31u32 as u32), v72), splat(32u32 as u32));
			v75 = add_r(a2, splat(56u32 as u32));
			v77 = add_r(v75, mul_r(splat(8u32 as u32), v74));
			v80 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v64, v77), 1);
			v81 = fla((fp as u64).wrapping_add(9984), 384);
			v82 = fla((fp as u64).wrapping_add(96512), 384);
			v83 = (fp as u64).wrapping_add(96512);
			v84 = (fp as u64).wrapping_add(153088);
			v85 = v83.wrapping_sub(v84);
			i199bd405137da707(cx, fp.wrapping_add(121344), v64, a0, v33, 0u32, a3, 1u32, a4, v85);
			v87 = fla((fp as u64).wrapping_add(109056), 384);
			cpyb((fp as u64).wrapping_add(109056), (fp as u64).wrapping_add(96512), &v64, 384);
			v89 = fla((fp as u64).wrapping_add(22272), 4);
			cpyb((fp as u64).wrapping_add(9984), (fp as u64).wrapping_add(96512), &v64, 384);
			v92 = i94256fa14f289fee(cx, fp.wrapping_add(89088), v64, v81);
			(v97, v98, v99, v100) = (v64, v92, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v101 = any(&v97);
					if v101 {
						v113 = cne_r(v98, splat(4294967295u32 as u32));
						v114 = and_r(v97, v113);
						v115 = any(&v114);
						if v115 {
							'b17: {
								v118 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(96768), v114, a0, splat(v33 as u32), v98, splat(2u32 as u32));
								v119 = eq64(v118, v39);
								v120 = v119;
								v121 = and_r(v114, v120);
								v122 = any(&v121);
								if v122 {
									v125 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(96768), v121, a0, splat(v33 as u32), v98, splat(3u32 as u32));
									v127 = bsl_r(v121, ge64s(v125, splat64((0i64 as i64) as u64)), v119);
									v130 = v127;
									break 'b17;
								} else {
									v130 = v119;
									break 'b17;
								}
							}
							'b23: {
								v131 = v130;
								v132 = and_r(v114, v131);
								v133 = any(&v132);
								if v133 {
									v135 = i73f0fc45eaef04ed(cx, fp.wrapping_add(89088), v132, a0, a1, a3, a4, v98, v80);
									v136 = bsl_r(v132, v135, v130);
									v139 = v136;
									break 'b23;
								} else {
									v139 = v130;
									break 'b23;
								}
							}
							v140 = v139;
							v141 = and_r(v114, v140);
							v143 = bsl_r(v141, add_r(v99, splat(1u32 as u32)), v99);
							v144 = bsl_r(v141, v98, v100);
							v145 = bic_r(v114, v63);
							v146 = any(&v145);
							if v146 {
								v148 = i94256fa14f289fee(cx, fp.wrapping_add(89088), v145, v81);
								(v97, v98, v99, v100) = (v145, v148, v143, v144);
								continue 'l6;
							} else {
								(v103, v104) = (v143, v144);
								break 'b12;
							}
						} else {
							(v103, v104) = (v99, v100);
							break 'b12;
						}
					} else {
						(v103, v104) = (v99, v100);
						break 'b12;
					}
				}
				v106 = cne_r(v103, splat(1u32 as u32));
				v107 = and_r(v64, v106);
				v108 = orr_r(v63, v107);
				v109 = bic_r(v64, v108);
				v110 = any(&v109);
				if v110 {
					'b22: {
						v151 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(96768), v109, a0, splat(v33 as u32), v104, splat(3u32 as u32));
						v152 = i99e1724416cc1857(cx, fp.wrapping_add(89088), v109, a0, v33, v104, 4u32);
						v154 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
						v156 = ne64(v152, splat64(((v154 as i64)) as u64));
						v157 = v156;
						v158 = bic_r(v109, v157);
						v159 = any(&v158);
						if v159 {
							v162 = idbaddcd4a3ed8193(cx, fp.wrapping_add(89088), v158, a0, a3, a4, v39, v151);
							v164 = bsl_r(v158, cne_r(v162, splat(2u32 as u32)), v156);
							v167 = v164;
							break 'b22;
						} else {
							v167 = v156;
							break 'b22;
						}
					}
					v170 = orr_r(v167, ge64s(v151, splat64((64i64 as i64) as u64)));
					v171 = and_r(v109, v170);
					v172 = orr_r(v108, v171);
					v173 = bic_r(v109, v172);
					v174 = any(&v173);
					if v174 {
						v176 = i99e1724416cc1857(cx, fp.wrapping_add(89088), v173, a0, v33, v104, 5u32);
						(v179, v180, v181) = (v173, 0u32, splat(4294967295u32 as u32));
						'l28: loop {
							'b33: {
								v182 = any(&v179);
								if v182 {
									'b34: {
										v194 = (v180 < 6u32);
										if v194 {
											v198 = bsl_r(v179, ceq_r(v181, splat(4294967295u32 as u32)), splat(if v194 { u32::MAX } else { 0 }));
											v201 = v198;
											break 'b34;
										} else {
											v201 = splat(if v194 { u32::MAX } else { 0 });
											break 'b34;
										}
									}
									v202 = v201;
									v203 = and_r(v179, v202);
									v204 = any(&v203);
									if v204 {
										'b45: {
											v210 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v180))) as u64)));
											v211 = (((v210 as u64)) as *const u32).read_unaligned();
											v213 = (((v211 as i64)) != (0i64 as i64));
											if v213 {
												v216 = (((v210 as u64)) as *const u32).read_unaligned();
												v219 = bsl_r(v203, eq64(splat64(((v216 as i64)) as u64), v176), splat(if v213 { u32::MAX } else { 0 }));
												v222 = v219;
												break 'b45;
											} else {
												v222 = splat(if v213 { u32::MAX } else { 0 });
												break 'b45;
											}
										}
										v223 = v222;
										v224 = and_r(v203, v223);
										v225 = bsl_r(v224, splat(v180 as u32), v181);
										v226 = bic_r(v203, v172);
										v227 = any(&v226);
										if v227 {
											v229 = v180.wrapping_add(1u32);
											(v179, v180, v181) = (v226, v229, v225);
											continue 'l28;
										} else {
											v184 = v225;
											break 'b33;
										}
									} else {
										v184 = v181;
										break 'b33;
									}
								} else {
									v184 = v181;
									break 'b33;
								}
							}
							v185 = clt_r(v184, splat(2u32 as u32));
							v188 = orr_r(v185, cgt_r(v184, splat(5u32 as u32)));
							v189 = and_r(v173, v188);
							v190 = orr_r(v172, v189);
							v191 = bic_r(v173, v190);
							v192 = any(&v191);
							if v192 {
								v232 = fla((fp as u64).wrapping_add(35072), 8);
								v233 = i1449afa46bc426f2(cx, fp.wrapping_add(89088), v191, splat64(a0 as u64), splat64(a1 as u64), a3, a4, v104, splat(0u32 as u32), v232);
								v234 = fla((fp as u64).wrapping_add(35328), 8);
								v235 = i1449afa46bc426f2(cx, fp.wrapping_add(89088), v191, splat64(a0 as u64), splat64(a1 as u64), a3, a4, v104, splat(1u32 as u32), v234);
								v236 = cne_r(v233, splat(1u32 as u32));
								v239 = orr_r(v236, cne_r(v235, splat(1u32 as u32)));
								v240 = and_r(v191, v239);
								v241 = orr_r(v190, v240);
								v242 = bic_r(v191, v241);
								v243 = any(&v242);
								if v243 {
									v246 = ld64n((fp as u64).wrapping_add(35328) as u64);
									v247 = eq64(v246, v80);
									v248 = v247;
									v249 = and_r(v242, v248);
									v250 = ld64n((fp as u64).wrapping_add(35072) as u64);
									v253 = and_r(v247, ne64(v250, v80));
									v254 = and_r(v242, v253);
									v255 = bic_r(v242, v253);
									v256 = ld64n((fp as u64).wrapping_add(35072) as u64);
									v257 = ld64n((fp as u64).wrapping_add(35072) as u64);
									v258 = eq64(v257, v80);
									v259 = v258;
									v260 = and_r(v255, v259);
									v261 = ld64n((fp as u64).wrapping_add(35328) as u64);
									v264 = and_r(v258, ne64(v261, v80));
									v265 = and_r(v255, v264);
									v266 = bic_r(v255, v264);
									v267 = bsl_r(v265, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									v268 = ld64n((fp as u64).wrapping_add(35328) as u64);
									v269 = bsl_w(v265, v268, v256);
									v270 = orr_r(v241, v266);
									v271 = bic_r(v242, v270);
									v272 = any(&v271);
									if v272 {
										(v277, v278, v279, v280) = (v271, 0u32, splat(0u32 as u32), v270);
										'l46: loop {
											'b53: {
												v281 = any(&v277);
												if v281 {
													v289 = clt_r(splat(v278 as u32), a5);
													v290 = and_r(v277, v289);
													v291 = any(&v290);
													if v291 {
														v294 = 8u32.wrapping_mul(v278);
														v295 = add_r(v75, splat(v294 as u32));
														v298 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v290, v295), 1);
														v300 = eq64(v298, v269);
														v301 = and_r(v290, v300);
														v302 = bsl_r(v301, splat(0u32 as u32), v279);
														v303 = orr_r(v280, v301);
														v304 = bic_r(v290, v303);
														v305 = any(&v304);
														if v305 {
															v308 = v278.wrapping_add(1u32);
															(v277, v278, v279, v280) = (v304, v308, v302, v303);
															continue 'l46;
														} else {
															(v283, v284) = (v303, v302);
															break 'b53;
														}
													} else {
														(v283, v284) = (v280, v279);
														break 'b53;
													}
												} else {
													(v283, v284) = (v280, v279);
													break 'b53;
												}
											}
											v285 = bic_r(v271, v283);
											v286 = any(&v285);
											if v286 {
												v311 = fla((fp as u64).wrapping_add(37120), 384);
												i199bd405137da707(cx, fp.wrapping_add(121344), v285, a0, v33, 0u32, a3, 1u32, a4, v85);
												cpyb((fp as u64).wrapping_add(109056), (fp as u64).wrapping_add(96512), &v285, 384);
												v314 = fla((fp as u64).wrapping_add(49408), 4);
												cpyb((fp as u64).wrapping_add(37120), (fp as u64).wrapping_add(96512), &v285, 384);
												v317 = i94256fa14f289fee(cx, fp.wrapping_add(89088), v285, v311);
												(v320, v321, v322) = (v285, v317, splat(if false { u32::MAX } else { 0 }));
												'l58: loop {
													'b63: {
														v323 = any(&v320);
														if v323 {
															v334 = cne_r(v321, splat(4294967295u32 as u32));
															v337 = and_r(v334, ceq_r(v322, R([vdupq_n_u32(0); 2])));
															v338 = and_r(v320, v337);
															v339 = any(&v338);
															if v339 {
																'b68: {
																	v342 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(96768), v338, a0, splat(v33 as u32), v321, splat(2u32 as u32));
																	v343 = eq64(v342, v39);
																	v344 = v343;
																	v345 = and_r(v338, v344);
																	v346 = any(&v345);
																	if v346 {
																		v349 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(96768), v345, a0, splat(v33 as u32), v321, splat(3u32 as u32));
																		v351 = bsl_r(v345, ge64s(v349, splat64((0i64 as i64) as u64)), v343);
																		v354 = v351;
																		break 'b68;
																	} else {
																		v354 = v343;
																		break 'b68;
																	}
																}
																'b74: {
																	v356 = and_r(v354, cne_r(v321, v104));
																	v357 = v356;
																	v358 = and_r(v338, v357);
																	v359 = any(&v358);
																	if v359 {
																		v361 = i0b194a241ac5cb99(cx, fp.wrapping_add(89088), v358, a0, a1, a3, a4, v321, v269);
																		v362 = bsl_r(v358, v361, v356);
																		v365 = v362;
																		break 'b74;
																	} else {
																		v365 = v356;
																		break 'b74;
																	}
																}
																v366 = bsl_r(v338, v365, v322);
																v367 = bic_r(v338, v283);
																v368 = any(&v367);
																if v368 {
																	v370 = i94256fa14f289fee(cx, fp.wrapping_add(89088), v367, v311);
																	(v320, v321, v322) = (v367, v370, v366);
																	continue 'l58;
																} else {
																	v325 = v366;
																	break 'b63;
																}
															} else {
																v325 = v322;
																break 'b63;
															}
														} else {
															v325 = v322;
															break 'b63;
														}
													}
													v327 = ceq_r(v325, R([vdupq_n_u32(0); 2]));
													v328 = and_r(v285, v327);
													v329 = bsl_r(v328, splat(0u32 as u32), v284);
													v330 = orr_r(v283, v328);
													v331 = bic_r(v285, v330);
													v332 = any(&v331);
													if v332 {
														v373 = fla((fp as u64).wrapping_add(61952), 384);
														i199bd405137da707(cx, fp.wrapping_add(121344), v331, a0, v33, 0u32, a3, 1u32, a4, v85);
														cpyb((fp as u64).wrapping_add(109056), (fp as u64).wrapping_add(96512), &v331, 384);
														v376 = fla((fp as u64).wrapping_add(74240), 4);
														cpyb((fp as u64).wrapping_add(61952), (fp as u64).wrapping_add(96512), &v331, 384);
														v379 = i94256fa14f289fee(cx, fp.wrapping_add(89088), v331, v373);
														(v382, v383, v384) = (v331, v379, a5);
														'l69: loop {
															'b77: {
																v385 = any(&v382);
																if v385 {
																	v390 = cne_r(v383, splat(4294967295u32 as u32));
																	v391 = and_r(v382, v390);
																	v392 = any(&v391);
																	if v392 {
																		'b84: {
																			v395 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(96768), v391, a0, splat(v33 as u32), v383, splat(2u32 as u32));
																			v396 = ne64(v395, v39);
																			v397 = v396;
																			v398 = bic_r(v391, v397);
																			v399 = any(&v398);
																			if v399 {
																				v402 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(96768), v398, a0, splat(v33 as u32), v383, splat(3u32 as u32));
																				v404 = bsl_r(v398, lt64s(v402, splat64((0i64 as i64) as u64)), v396);
																				v407 = v404;
																				break 'b84;
																			} else {
																				v407 = v396;
																				break 'b84;
																			}
																		}
																		'b90: {
																			v410 = orr_r(v407, ceq_r(v383, v104));
																			v411 = and_r(v391, v410);
																			v412 = bic_r(v391, v411);
																			v413 = bic_r(v412, v330);
																			v414 = any(&v413);
																			if v414 {
																				v416 = i99e1724416cc1857(cx, fp.wrapping_add(89088), v413, a0, v33, v383, 4u32);
																				v417 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(96768), v413, a0, splat(v33 as u32), v383, splat(3u32 as u32));
																				v418 = idbaddcd4a3ed8193(cx, fp.wrapping_add(89088), v413, a0, a3, a4, v39, v417);
																				(v425, v426, v427) = (v413, 0u32, v384);
																				'l89: loop {
																					v428 = any(&v425);
																					if v428 {
																						v431 = clt_r(splat(v426 as u32), v418);
																						v432 = and_r(v425, v431);
																						v433 = any(&v432);
																						if v433 {
																							v436 = fla((fp as u64).wrapping_add(87552), 8);
																							v437 = i1449afa46bc426f2(cx, fp.wrapping_add(89088), v432, splat64(a0 as u64), splat64(a1 as u64), a3, a4, v383, splat(v426 as u32), v436);
																							(v440, v441, v442) = (v432, 0u32, splat(if false { u32::MAX } else { 0 }));
																							'l97: loop {
																								'b102: {
																									v443 = any(&v440);
																									if v443 {
																										v453 = clt_r(splat(v441 as u32), a5);
																										v454 = and_r(v440, v453);
																										v455 = any(&v454);
																										if v455 {
																											'b107: {
																												v458 = v442;
																												v459 = bic_r(v454, v458);
																												v460 = any(&v459);
																												if v460 {
																													v463 = 8u32.wrapping_mul(v441);
																													v464 = add_r(v75, splat(v463 as u32));
																													v467 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v459, v464), 1);
																													v468 = ld64n((fp as u64).wrapping_add(87552) as u64);
																													v470 = bsl_r(v459, eq64(v467, v468), v442);
																													v473 = v470;
																													break 'b107;
																												} else {
																													v473 = v442;
																													break 'b107;
																												}
																											}
																											v474 = bsl_r(v454, v473, v442);
																											v475 = bic_r(v454, v330);
																											v476 = any(&v475);
																											if v476 {
																												v478 = v441.wrapping_add(1u32);
																												(v440, v441, v442) = (v475, v478, v474);
																												continue 'l97;
																											} else {
																												v445 = v474;
																												break 'b102;
																											}
																										} else {
																											v445 = v442;
																											break 'b102;
																										}
																									} else {
																										v445 = v442;
																										break 'b102;
																									}
																								}
																								'b108: {
																									v446 = bic_r(v432, v330);
																									v447 = ceq_r(v437, splat(6u32 as u32));
																									v448 = v447;
																									v449 = and_r(v446, v448);
																									v450 = any(&v449);
																									if v450 {
																										v482 = (((a1.wrapping_add(416u64) as u64)) as *const u32).read_unaligned();
																										v485 = bsl_r(v449, eq64(v416, splat64(((v482 as i64)) as u64)), v447);
																										v488 = v485;
																										break 'b108;
																									} else {
																										v488 = v447;
																										break 'b108;
																									}
																								}
																								'b115: {
																									v489 = v488;
																									v490 = and_r(v446, v489);
																									v491 = bic_r(v446, v489);
																									v493 = bsl_r(v490, add_r(v427, splat(1u32 as u32)), v427);
																									v494 = any(&v491);
																									if v494 {
																										'b116: {
																											v496 = ceq_r(v437, splat(1u32 as u32));
																											v497 = v496;
																											v498 = and_r(v491, v497);
																											v499 = ld64n((fp as u64).wrapping_add(87552) as u64);
																											v501 = and_r(v496, ne64(v499, v269));
																											v503 = and_r(v501, ceq_r(v445, R([vdupq_n_u32(0); 2])));
																											v504 = v503;
																											v505 = and_r(v491, v504);
																											v506 = any(&v505);
																											if v506 {
																												v512 = ld64n((fp as u64).wrapping_add(87552) as u64);
																												v513 = i0b194a241ac5cb99(cx, fp.wrapping_add(89088), v505, a0, a1, a3, a4, v383, v512);
																												v514 = bsl_r(v505, v513, v503);
																												v517 = v514;
																												break 'b116;
																											} else {
																												v517 = v503;
																												break 'b116;
																											}
																										}
																										'b121: {
																											v518 = v517;
																											v519 = and_r(v491, v518);
																											v520 = any(&v519);
																											if v520 {
																												v522 = ld64n((fp as u64).wrapping_add(87552) as u64);
																												v523 = ic75bf98b6f3a66ac(cx, fp.wrapping_add(89088), v519, a0, a1, a3, a4, v39, v104, v383, v426, v522);
																												v525 = bsl_r(v519, ceq_r(v523, R([vdupq_n_u32(0); 2])), v517);
																												v528 = v525;
																												break 'b121;
																											} else {
																												v528 = v517;
																												break 'b121;
																											}
																										}
																										v529 = v528;
																										v530 = and_r(v491, v529);
																										v532 = bsl_r(v530, add_r(v493, splat(1u32 as u32)), v493);
																										v509 = v532;
																										break 'b115;
																									} else {
																										v509 = v493;
																										break 'b115;
																									}
																								}
																								v510 = any(&v446);
																								if v510 {
																									v534 = v426.wrapping_add(1u32);
																									(v425, v426, v427) = (v446, v534, v509);
																									continue 'l89;
																								} else {
																									v421 = v509;
																									break 'b90;
																								}
																							}
																						} else {
																							v421 = v427;
																							break 'b90;
																						}
																					} else {
																						v421 = v427;
																						break 'b90;
																					}
																				}
																			} else {
																				v421 = v384;
																				break 'b90;
																			}
																		}
																		v422 = bic_r(v391, v330);
																		v423 = any(&v422);
																		if v423 {
																			v537 = i94256fa14f289fee(cx, fp.wrapping_add(89088), v422, v373);
																			(v382, v383, v384) = (v422, v537, v421);
																			continue 'l69;
																		} else {
																			v387 = v421;
																			break 'b77;
																		}
																	} else {
																		v387 = v384;
																		break 'b77;
																	}
																} else {
																	v387 = v384;
																	break 'b77;
																}
															}
															if v332 {
																v541 = cgt_r(v387, splat(16u32 as u32));
																v542 = and_r(v331, v541);
																v543 = bsl_r(v542, splat(0u32 as u32), v329);
																v544 = orr_r(v330, v542);
																v545 = bic_r(v331, v544);
																v546 = any(&v545);
																if v546 {
																	v550 = add_r(v75, mul_r(splat(8u32 as u32), a5));
																	stg_u64_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v550, 1, v545, v269);
																	v554 = v267;
																	v555 = bic_r(v545, v554);
																	v557 = orr_r(v184, bsl_r(v555, splat(0u32 as u32), splat(8u32 as u32)));
																	v560 = orr_r(v557, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32((lo::<2, 4>(v151)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																	v562 = orr_r(v560, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v74.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																	v565 = bsl_r(v545, orr_r(v562, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v387.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), v543);
																	v95 = v565;
																	break 'b7;
																} else {
																	v95 = v543;
																	break 'b7;
																}
															} else {
																v95 = v329;
																break 'b7;
															}
														}
													} else {
														v95 = v329;
														break 'b7;
													}
												}
											} else {
												v95 = v284;
												break 'b7;
											}
										}
									} else {
										v95 = splat(0u32 as u32);
										break 'b7;
									}
								} else {
									v95 = splat(0u32 as u32);
									break 'b7;
								}
							} else {
								v95 = splat(0u32 as u32);
								break 'b7;
							}
						}
					} else {
						v95 = splat(0u32 as u32);
						break 'b7;
					}
				} else {
					v95 = splat(0u32 as u32);
					break 'b7;
				}
			}
		} else {
			v95 = splat(0u32 as u32);
			break 'b7;
		}
	}
	return v95;
}

/// `ch_binds_var`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0b194a241ac5cb99(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v17: bool;
	let mut v19: u32;
	let mut v20: R<4>;
	let mut v22: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v60: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	'b5: {
		v2 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v19 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v20 = i99e1724416cc1857(cx, fp.wrapping_add(9728), v2, a0, v19, a4, 4u32);
		v22 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
		v25 = eq64(v20, splat64(((v22 as i64)) as u64));
		v26 = and_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = i99e1724416cc1857(cx, fp.wrapping_add(17408), v26, a0, v19, a4, 2u32);
				v30 = i99e1724416cc1857(cx, fp.wrapping_add(17408), v26, a0, v19, a4, 3u32);
				v32 = i6aacc243fa4cba98(cx, fp.wrapping_add(9728), v26, a0, a2, a3, v29, v30, (((-1i64 as i32) as i64)));
				v33 = cne_r(v32, splat(4294967295u32 as u32));
				v34 = v33;
				v35 = and_r(v26, v34);
				v36 = any(&v35);
				if v36 {
					v44 = cat_w(v32, R([vdupq_n_u32(0); 2]));
					v45 = fla((fp as u64).wrapping_add(8448), 8);
					v46 = ibdb0f2399798f81b(cx, fp.wrapping_add(9728), v35, splat64(a0 as u64), a2, v44, v45);
					v48 = bsl_r(v35, ceq_r(v46, splat(1u32 as u32)), v33);
					v51 = v48;
					break 'b6;
				} else {
					v51 = v33;
					break 'b6;
				}
			}
			v52 = v51;
			v53 = and_r(v26, v52);
			v54 = fla((fp as u64).wrapping_add(8448), 8);
			v55 = ld64n((fp as u64).wrapping_add(8448) as u64);
			v57 = and_r(v51, eq64(v55, a5));
			(v39, v40) = (v26, v57);
			break 'b5;
		} else {
			(v39, v40) = (v11, splat(if v17 { u32::MAX } else { 0 }));
			break 'b5;
		}
	}
	'b11: {
		v41 = bic_r(v2, v39);
		v42 = any(&v41);
		if v42 {
			'b12: {
				v60 = (((a1.wrapping_add(416u64) as u64)) as *const u32).read_unaligned();
				v62 = eq64(v20, splat64(((v60 as i64)) as u64));
				v63 = v62;
				v64 = and_r(v41, v63);
				v65 = any(&v64);
				if v65 {
					v70 = i73f0fc45eaef04ed(cx, fp.wrapping_add(9728), v64, a0, a1, a2, a3, a4, a5);
					v71 = bsl_r(v64, v70, v62);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v62;
					break 'b12;
				}
			}
			v75 = bsl_r(v41, v74, v40);
			v68 = v75;
			break 'b11;
		} else {
			v68 = v40;
			break 'b11;
		}
	}
	return v68;
}

/// `anti_rows_anti_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0b1967fb6db202df(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0b67ad26c85a14b8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: bool, a4: i64, a5: i64) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v28: R<2>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v15 == 4294967295u32)) {
			v28 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v19 = fla((fp as u64).wrapping_add(8960), 384);
			v20 = fla((fp as u64).wrapping_add(21248), 384);
			v21 = (fp as u64).wrapping_add(21248);
			v22 = (fp as u64).wrapping_add(66560);
			i199bd405137da707(cx, fp.wrapping_add(34816), v1, a0, v15, 0u32, a1, 1u32, a2, v21.wrapping_sub(v22));
			cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(21248), &v1, 384);
			v26 = i94256fa14f289fee(cx, fp.wrapping_add(34816), v1, v19);
			(v30, v31, v32, v33, v34) = (v1, v26, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v35 = any(&v30);
				if v35 {
					v38 = cne_r(v31, splat(4294967295u32 as u32));
					v39 = and_r(v30, v38);
					v40 = any(&v39);
					if v40 {
						'b11: {
							v43 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(34816), v39, a0, splat(v15 as u32), v31, splat(2u32 as u32));
							v44 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(34816), v39, a0, splat(v15 as u32), v31, splat(3u32 as u32));
							v45 = (!a3);
							if v45 {
								v48 = lt64s(splat64(a4 as u64), v43);
								v49 = eq64(splat64(a4 as u64), v43);
								v54 = bsl_r(v39, ceq_r(orr_r(v48, and_r(v49, lt64s(splat64(a5 as u64), v44))), R([vdupq_n_u32(0); 2])), splat(if v45 { u32::MAX } else { 0 }));
								v57 = v54;
								break 'b11;
							} else {
								v57 = splat(if v45 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v58 = v57;
							v59 = and_r(v39, v58);
							v60 = bic_r(v39, v59);
							v61 = any(&v60);
							if v61 {
								'b17: {
									v63 = ceq_r(v32, splat(4294967295u32 as u32));
									v64 = v63;
									v65 = bic_r(v60, v64);
									v66 = any(&v65);
									if v66 {
										v73 = lt64s(v43, v33);
										v74 = eq64(v43, v33);
										v78 = bsl_r(v65, orr_r(v73, and_r(v74, lt64s(v44, v34))), v63);
										v81 = v78;
										break 'b17;
									} else {
										v81 = v63;
										break 'b17;
									}
								}
								v82 = v81;
								v83 = and_r(v60, v82);
								v84 = bsl_r(v83, v31, v32);
								v85 = bsl_w(v83, v43, v33);
								v86 = bsl_w(v83, v44, v34);
								(v69, v70, v71) = (v84, v85, v86);
								break 'b16;
							} else {
								(v69, v70, v71) = (v32, v33, v34);
								break 'b16;
							}
						}
						if v40 {
							v88 = i94256fa14f289fee(cx, fp.wrapping_add(34816), v39, v19);
							(v30, v31, v32, v33, v34) = (v39, v88, v69, v70, v71);
							continue 'l4;
						} else {
							v28 = v69;
							break 'b3;
						}
					} else {
						v28 = v32;
						break 'b3;
					}
				} else {
					v28 = v32;
					break 'b3;
				}
			}
		}
	}
	return v28;
}

/// `wave_head_claim_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0b6db909d654f2d2(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = if4d177b29973b08b(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `merge_sort`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0ba49aab2be0853f(cx: Cx) {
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
	i2e1ae11b7b1f1fb7(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_gfind`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0bb6aeffc6414fa5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32, a13: u32) -> u32 {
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
		v24 = i43cc4489748c2ccb(cx, fp.wrapping_add(12288), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, a11);
		v25 = (v24 & v23);
		if ((0u32 <= v23)) {
			(v28, v29, v30, v31) = (v25, v18, 0u32, v20);
			'l3: loop {
				'b7: {
					v32 = id9a3bc5719d558ca(cx, fp.wrapping_add(12288), v1, a7, v28, 0u32);
					v35 = (((a7.wrapping_add(((v32 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 == 0u32)) {
						v45 = orr_r(v29, v1);
						(v50, v51, v52) = (v45, v28, 4294967295u32);
						break 'b7;
					} else {
						v48 = i177495140962f3d6(cx, fp.wrapping_add(12288), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, a11, v35.wrapping_sub(1u32), a12, a13);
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

/// `wv_present`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0bb83db7e331200c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: bool;
	let mut v53: bool;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v70: R<2>;
	let mut v72: bool;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v85: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<4>;
	let mut v105: u64;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v113: u32;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v167: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v185: R<4>;
	let mut v187: R<4>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	'b3: {
		v3 = k;
		v30 = (((a2.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a2.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a2.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a2.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a2 as u64)) as *const u64).read_unaligned();
		v41 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v45 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32))));
		v48 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v45), 1);
		v49 = sub_r(v48, splat(1u32 as u32));
		v50 = ie0ba4d27e637fb0c(cx, fp.wrapping_add(14848), v3, a0, a1, a3, a5, a6, v49);
		v51 = (v30 == 4u32);
		if v51 {
			v53 = (v32 == 1u32);
			v56 = v53;
			break 'b3;
		} else {
			v56 = v51;
			break 'b3;
		}
	}
	'b6: {
		if v56 {
			v59 = lt64s(splat64(((v34 as i64)) as u64), v50);
			v62 = v59;
			break 'b6;
		} else {
			v62 = splat(if v56 { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	'b11: {
		v63 = v62;
		v64 = and_r(v3, v63);
		v65 = bic_r(v3, v64);
		v66 = any(&v65);
		if v66 {
			'b12: {
				if v51 {
					v72 = (v32 == 1u32);
					v75 = v72;
					break 'b12;
				} else {
					v75 = v51;
					break 'b12;
				}
			}
			'b15: {
				if v75 {
					v78 = eq64(v50, splat64(((v34 as i64)) as u64));
					v81 = v78;
					break 'b15;
				} else {
					v81 = splat(if v75 { u32::MAX } else { 0 });
					break 'b15;
				}
			}
			(v83, v84) = (v65, 0u32);
			'l16: loop {
				'b21: {
					v85 = any(&v83);
					if v85 {
						v98 = clt_r(splat(v84 as u32), v49);
						v99 = and_r(v83, v98);
						v100 = any(&v99);
						if v100 {
							v103 = fla((fp as u64).wrapping_add(9728), 128);
							v105 = ((v84 as u64)).wrapping_mul(8u64);
							v106 = add64(v103, splat64(v105 as u64));
							v107 = i16e5fbe44cdb2816(cx, fp.wrapping_add(14848), v99, a0, a1, a3, a5, a6, v84);
							stj_u64(v99, v107, |j| (((fp as u64).wrapping_add(9728).wrapping_add((v105 as u64))).wrapping_add(j as u64 * 128)) as *mut u8);
							v109 = bic_r(v99, v64);
							v110 = any(&v109);
							if v110 {
								v113 = v84.wrapping_add(1u32);
								(v83, v84) = (v109, v113);
								continue 'l16;
							} else {
								break 'b21;
							}
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				}
				v87 = fla((fp as u64).wrapping_add(9728), 128);
				v88 = i5f00419fe48d3ae1(cx, fp.wrapping_add(14848), v65, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a4, v87, v49);
				v90 = ceq_r(v88, splat(0u32 as u32));
				v91 = and_r(v65, v90);
				v92 = bsl_r(v91, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v93 = orr_r(v64, v91);
				v94 = bic_r(v65, v93);
				v95 = any(&v94);
				if v95 {
					v118 = cne_r(and_r(v88, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v119 = and_r(v94, v118);
					v121 = bsl_r(v119, ceq_r(v81, R([vdupq_n_u32(0); 2])), v92);
					v122 = orr_r(v93, v119);
					v123 = bic_r(v94, v122);
					v124 = any(&v123);
					if v124 {
						'b30: {
							v128 = sub_r(and_r(v88, splat(268435455u32 as u32)), splat(1u32 as u32));
							v129 = a7;
							v130 = and_r(v123, v129);
							v131 = any(&v130);
							if v131 {
								v135 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4));
								v138 = ldg_u32_o((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v130, v135), 1);
								v140 = bsl_r(v130, cge_r(v128, v138), a7);
								v143 = v140;
								break 'b30;
							} else {
								v143 = a7;
								break 'b30;
							}
						}
						'b33: {
							v144 = v143;
							v145 = and_r(v123, v144);
							v146 = any(&v145);
							if v146 {
								v150 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32));
								v153 = ldg_u32_o((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v145, v150), 1);
								v155 = bsl_r(v145, clt_r(v128, v153), v143);
								v158 = v155;
								break 'b33;
							} else {
								v158 = v143;
								break 'b33;
							}
						}
						'b38: {
							v159 = v158;
							v160 = and_r(v123, v159);
							v161 = any(&v160);
							if v161 {
								'b39: {
									v163 = (v30 == 2u32);
									if v163 {
										v170 = bsl_r(v160, splat(if ((v32 == 1u32)) { u32::MAX } else { 0 }), splat(if v163 { u32::MAX } else { 0 }));
										v173 = v170;
										break 'b39;
									} else {
										v173 = splat(if v163 { u32::MAX } else { 0 });
										break 'b39;
									}
								}
								'b42: {
									v175 = and_r(v173, splat(if ((v38 != 0u32)) { u32::MAX } else { 0 }));
									v176 = v175;
									v177 = bic_r(v160, v176);
									v178 = any(&v177);
									if v178 {
										v180 = add_r(splat(v41 as u32), a4);
										v184 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v39 as u64))) as *const u32, v180.0[r], v177.0[r]); r += 1; } R(_o) };
										v185 = ie57194e366189d18(cx, fp.wrapping_add(23040), v177, a0, v184);
										v187 = lda_u64_o(add64(v185, splat64(600u64 as u64)), v177);
										v193 = lda_u32_o(add64(v185, add64(v187, mul64(splat64(4u64 as u64), cat_w(v128, R([vdupq_n_u32(0); 2]))))), v177);
										v195 = bsl_r(v177, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v193.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v175);
										v198 = v195;
										break 'b42;
									} else {
										v198 = v175;
										break 'b42;
									}
								}
								v199 = bsl_r(v160, v198, v158);
								v166 = v199;
								break 'b38;
							} else {
								v166 = v158;
								break 'b38;
							}
						}
						v167 = bsl_r(v123, v166, v121);
						v70 = v167;
						break 'b11;
					} else {
						v70 = v121;
						break 'b11;
					}
				} else {
					v70 = v92;
					break 'b11;
				}
			}
		} else {
			v70 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v70;
}

/// `rr_next`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0bd3fee7f2c77de0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	'b3: {
		v0 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = (((v7 as u64)) as *const u64).read_unaligned();
		v9 = a0.wrapping_add(40u64);
		v10 = (((v7 as u64)) as *const u64).read_unaligned();
		v11 = iaf32ce6e11e2c101(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
		v12 = (((v7 as u64)) as *const u64).read_unaligned();
		v13 = (((v7 as u64)) as *const u64).read_unaligned();
		v14 = iaf32ce6e11e2c101(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
		if ((v11 < v14)) {
			v19 = v11;
			break 'b3;
		} else {
			v19 = 4294967295u32;
			break 'b3;
		}
	}
	return v19;
}

/// `packed_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0c319ebd69d255bc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v16: R<4>;
	let mut v26: R<4>;
	let mut v18: u64;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: u32;
	let mut v28: R<4>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v41: R<4>;
	let mut v42: i64;
	let mut v46: R<4>;
	let mut v49: R<4>;
	'b3: {
		v4 = k;
		v11 = id133974328ec98cb(cx, fp.wrapping_add(2560), v4, a0, a2);
		v13 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 0u32)) {
			v16 = ie1fd322e2008a16f(cx, fp.wrapping_add(2560), v4, v11, a1);
			v26 = v16;
			break 'b3;
		} else {
			'b6: {
				v18 = id133974328ec98cb(cx, fp.wrapping_add(2560), v4, a0, 0u32);
				v19 = ie1fd322e2008a16f(cx, fp.wrapping_add(2560), v4, v18, a1);
				v21 = i6180fab764616ef5(cx, fp.wrapping_add(2560), v4, v11.wrapping_add(8u64), a1);
				v23 = (((v11.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v23 == 0u32)) {
					break 'b6;
				} else {
					if ((v23 >= 63u32)) {
						break 'b6;
					} else {
						v35 = i6180fab764616ef5(cx, fp.wrapping_add(2560), v4, v11.wrapping_add(72u64), a1);
						v36 = (v23 as u64);
						v41 = add64(v35, and_r(v19, splat64(((1u64.wrapping_shl(v36 as u32).wrapping_sub(1u64) as i64)) as u64)));
						v42 = (v23 as i64);
						v46 = shl64(add64(v21, sar64(v19, (v42 as u32) % 64)), (v36 as u32) % 64);
						v49 = orr_r(v46, v41);
						v26 = v49;
						break 'b3;
					}
				}
			}
			v28 = add64(v21, v19);
			v26 = v28;
			break 'b3;
		}
	}
	return v26;
}

/// `consolidate_sketch_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0c6f044aadaf12b8(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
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
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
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
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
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
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = iad6e4d5dd251b799(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `wv_port`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0c85a8d8028fef7f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	'b3: {
		v1 = k;
		v15 = iefd02bc9d04c7d43(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3, a4, a5);
		v16 = add64(a2, splat64(324u64 as u64));
		v17 = lda_u32(v16, v1);
		v24 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v17, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
		v25 = ia3072332fb79b6bf(cx, fp.wrapping_add(3072), v1, a0, v24, splat(a4 as u32));
		v26 = lda_u32(v16, v1);
		v33 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v26, a3), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
		v35 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v33.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
		v36 = v35;
		v37 = and_r(v1, v36);
		v38 = any(&v37);
		if v38 {
			v40 = ifd419491ac0cfe69(cx, fp.wrapping_add(3072), v37, a0, a1, a2, a3, a4);
			v42 = bsl_r(v37, ceq_r(v40, splat(4294967295u32 as u32)), v35);
			v45 = v42;
			break 'b3;
		} else {
			v45 = v35;
			break 'b3;
		}
	}
	'b6: {
		v46 = v45;
		v47 = and_r(v1, v46);
		v48 = any(&v47);
		if v48 {
			v50 = i1e5c26faf86e29bb(cx, fp.wrapping_add(3072), v47, a0, v25);
			v52 = bsl_r(v47, ceq_r(v50, R([vdupq_n_u32(0); 2])), v45);
			v55 = v52;
			break 'b6;
		} else {
			v55 = v45;
			break 'b6;
		}
	}
	'b9: {
		v56 = v55;
		v57 = and_r(v1, v56);
		v58 = any(&v57);
		if v58 {
			v60 = i75361b1309177e88(cx, fp.wrapping_add(3072), v57, a0, v25);
			v62 = bsl_r(v57, ceq_r(v60, R([vdupq_n_u32(0); 2])), v55);
			v65 = v62;
			break 'b9;
		} else {
			v65 = v55;
			break 'b9;
		}
	}
	v66 = v65;
	v67 = bic_r(v1, v66);
	return orr_r(v15, bsl_r(v67, splat(0u32 as u32), splat(2147483648u32 as u32)));
}

/// `consolidate_ixplaces_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0cdc0f628c0a71e1(cx: Cx) {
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
	i2d0bc9fd7d5dd45d(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_agg_result`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0cdf2358bdb921e7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v15: bool;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v39: R<2>;
	let mut v57: R<4>;
	let mut v58: i64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	v2 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v15 = false;
	v17 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v18 = fla((fp as u64).wrapping_add(7936), 384);
	v19 = fla((fp as u64).wrapping_add(41216), 384);
	v20 = (fp as u64).wrapping_add(41216);
	v21 = (fp as u64).wrapping_add(97792);
	i199bd405137da707(cx, fp.wrapping_add(66048), v2, a0, v17, 0u32, a2, 1u32, a3, v20.wrapping_sub(v21));
	v24 = fla((fp as u64).wrapping_add(53760), 4);
	v26 = fla((fp as u64).wrapping_add(20224), 4);
	cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(41216), &v2, 384);
	v29 = i94256fa14f289fee(cx, fp.wrapping_add(33792), v2, v18);
	(v31, v32, v33, v34) = (v2, v29, v8, splat(if v15 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v35 = any(&v31);
			if v35 {
				v43 = cne_r(v32, splat(4294967295u32 as u32));
				v44 = and_r(v31, v43);
				v45 = any(&v44);
				if v45 {
					'b11: {
						v48 = i4200e37bbee83176(cx, fp.wrapping_add(33792), v44, a0, a1, v32);
						v50 = ceq_r(v48, R([vdupq_n_u32(0); 2]));
						v51 = and_r(v44, v50);
						v52 = bic_r(v44, v51);
						v53 = bic_r(v52, v33);
						v54 = any(&v53);
						if v54 {
							'b12: {
								v57 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(41472), v53, a0, splat(v17 as u32), v32, splat(2u32 as u32));
								v58 = ((-1i64 as i32) as i64);
								v59 = i93ede744869a83f5(cx, fp.wrapping_add(33792), v53, a0, a2, a3, v57, v58, v58);
								v60 = cne_r(v59, splat(4294967295u32 as u32));
								v61 = v60;
								v62 = and_r(v53, v61);
								v63 = any(&v62);
								if v63 {
									v71 = cat_w(v59, R([vdupq_n_u32(0); 2]));
									v72 = fla((fp as u64).wrapping_add(33024), 8);
									v73 = ibdb0f2399798f81b(cx, fp.wrapping_add(33792), v62, splat64(a0 as u64), a2, v71, v72);
									v75 = bsl_r(v62, ceq_r(v73, splat(1u32 as u32)), v60);
									v78 = v75;
									break 'b12;
								} else {
									v78 = v60;
									break 'b12;
								}
							}
							v79 = v78;
							v80 = and_r(v53, v79);
							v81 = fla((fp as u64).wrapping_add(33024), 8);
							v82 = ld64n((fp as u64).wrapping_add(33024) as u64);
							v85 = and_r(v78, eq64(v82, a4));
							v86 = and_r(v53, v85);
							v87 = bsl_r(v86, splat(if true { u32::MAX } else { 0 }), v34);
							v88 = orr_r(v33, v86);
							(v66, v67) = (v88, v87);
							break 'b11;
						} else {
							(v66, v67) = (v33, v34);
							break 'b11;
						}
					}
					v68 = bic_r(v44, v66);
					v69 = any(&v68);
					if v69 {
						v90 = i94256fa14f289fee(cx, fp.wrapping_add(33792), v68, v18);
						(v31, v32, v33, v34) = (v68, v90, v66, v67);
						continue 'l1;
					} else {
						(v37, v38) = (v66, v67);
						break 'b6;
					}
				} else {
					(v37, v38) = (v33, v34);
					break 'b6;
				}
			} else {
				(v37, v38) = (v33, v34);
				break 'b6;
			}
		}
		v39 = bic_r(v2, v37);
		return bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v38);
	}
}

/// `merge_xpasses_again_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0cee4c2fcbbf526a(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v35: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: u32;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v93: R<2>;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v110: R<2>;
	let mut v105: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v118: u64;
	let mut v121: u64;
	let mut v122: bool;
	let mut v127: u32;
	let mut v146: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v140: u32;
	let mut v143: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7680);
	v51 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v5, v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7680), 176);
	v55 = (l64(v54)[first(&v5) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if v61 {
				if ((0u32 < v44)) {
					v65 = 0u32;
					'l8: loop {
						'b13: {
							v71 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v72 = a4.wrapping_add(v71);
							v73 = a5.wrapping_add(v71);
							v77 = v72.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v78 = (((v77 as u64)) as *const u32).read_unaligned();
							v79 = (v78 == 0u32);
							if v79 {
								v93 = splat(if v79 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v90 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v91 = (v90 != 0u32);
									if v91 {
										v104 = splat(if v91 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v102 = bsl_r(v60, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
										v104 = v102;
										break 'b18;
									}
								}
								v105 = bsl_r(v60, v104, splat(if v79 { u32::MAX } else { 0 }));
								v93 = v105;
								break 'b13;
							}
						}
						'b19: {
							v94 = v93;
							v95 = and_r(v60, v94);
							v96 = any(&v95);
							if v96 {
								i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v95, v72, 0u32);
								v110 = v95;
								break 'b19;
							} else {
								v110 = v35;
								break 'b19;
							}
						}
						'b24: {
							v111 = bic_r(v60, v110);
							v112 = bic_r(v111, v59);
							v113 = any(&v112);
							if v113 {
								'b25: {
									v118 = a1.wrapping_add((((v65.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v121 = a2.wrapping_add(((v65.wrapping_mul(v49) as u64)));
									v122 = i0e3651c10659dd5e(cx, fp.wrapping_add(20480), v112, v50, v118, v121, v72, v73);
									if v122 {
										v127 = 1u32;
										break 'b25;
									} else {
										v127 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v77 as u64)) as *mut u32).write_unaligned(v127);
									if v122 {
										v133 = v72.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v134 = (((v133 as u64)) as *const u32).read_unaligned();
										(((v133 as u64)) as *mut u32).write_unaligned(v134.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v122 {
										v140 = i4ef037ece3743789(cx, fp.wrapping_add(20480), v112, v50, v118, v121, v72, v73);
										v143 = v140;
										break 'b37;
									} else {
										v143 = 0u32;
										break 'b37;
									}
								}
								i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v112, v72, v143);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v61 {
							v146 = v65.wrapping_add(1u32);
							if v61 {
								if ((v146 < v44)) {
									v65 = v146;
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
		if v61 {
			ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v60);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `cache_commit_commit_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0cf67b24ac927bce(cx: Cx) {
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
	i2c7b4b67e4d882e0(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_item_reads`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0d4406b207501480(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v11: bool;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v16: u32;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v31: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v11 = false;
	(v13, v14, v15) = (0u32, v7, v11);
	'l1: loop {
		'b4: {
			v16 = ida32e076385bcec4(cx, fp.wrapping_add(2048), v1, a0, a1, a2, v13);
			if ((v16 == 4294967295u32)) {
				v19 = orr_r(v14, v1);
				(v23, v24) = (v19, false);
				break 'b4;
			} else {
				v21 = i16f9d33af4ea44dc(cx, fp.wrapping_add(2048), v1, a0, v16, a3);
				if v21 {
					v28 = orr_r(v14, v1);
					(v23, v24) = (v28, true);
					break 'b4;
				} else {
					(v23, v24) = (v14, v15);
					break 'b4;
				}
			}
		}
		v25 = bic_r(v1, v23);
		v26 = any(&v25);
		if v26 {
			v31 = v13.wrapping_add(1u32);
			if v26 {
				(v13, v14, v15) = (v31, v23, v24);
				continue 'l1;
			} else {
				return v24;
			}
		} else {
			return v24;
		}
	}
}

/// `wv_srow`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0d495fcbd457c56d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v22: i64;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v71: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: i64;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	'b5: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v22 = 0i64;
		v24 = (l64(a0)[first(&v3) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v3, v26);
		v28 = (l64(a1)[first(&v3) & 7] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v3, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v3) & 7] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v3, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a3)[first(&v3) & 7] as u64);
		v40 = eq64(a3, splat64(v38 as u64));
		v41 = bic_r(v3, v40);
		v42 = orr_r(v37, v41);
		v43 = any(&v42);
		if v43 {
			'b6: {
				v45 = and_r(a5, splat(255u32 as u32));
				v47 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
				v48 = add64(a3, splat64(324u64 as u64));
				v49 = lda_u32(v48, v3);
				v56 = lda_u32_o(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v49, a4), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v3);
				v57 = i2856a13ffde33794(cx, fp.wrapping_add(8704), v3, a1, v56, v45);
				v61 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
				v62 = i7baeab61bf5819cd(cx, fp.wrapping_add(8704), v3, a2, v61);
				v63 = add_r(splat(4u32 as u32), v45);
				v64 = lda_u32(v48, v3);
				v71 = lda_u32_o(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v64, a4), v63))), R([vdupq_n_u32(0); 2]))), v3);
				v75 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
				v77 = cne_r(and_r(v75, splat(536870912u32 as u32)), splat(0u32 as u32));
				v81 = and_r(v77, cne_r(and_r(v71, splat(1073741824u32 as u32)), splat(0u32 as u32)));
				v82 = and_r(v3, v81);
				v83 = any(&v82);
				if v83 {
					v92 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v82);
					v94 = ceq_r(v47, sub_r(v92, splat(1u32 as u32)));
					v97 = orr_r(v94, ceq_r(v71, splat(2147483647u32 as u32)));
					v98 = and_r(v82, v97);
					v99 = bic_r(v82, v98);
					v101 = bsl_r(v99, and_r(v71, splat(1073741823u32 as u32)), v71);
					(v104, v105, v106) = (v98, v101, (0i64 as i64));
					break 'b6;
				} else {
					(v104, v105, v106) = (v10, v71, v22);
					break 'b6;
				}
			}
			v107 = bic_r(v3, v104);
			v108 = any(&v107);
			if v108 {
				v116 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v62), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v107);
				v117 = ica37937276c61c21(cx, fp.wrapping_add(8704), v107, a0, a2, v62, v116, v105, v47);
				v118 = bsl_w(v107, v117, splat64(v106 as u64));
				v87 = v118;
				break 'b5;
			} else {
				v87 = splat64(v106 as u64);
				break 'b5;
			}
		} else {
			v85 = ife0433ac2193ff41(cx, fp.wrapping_add(0), v3, v24, v28, v33, v38, a4, a5);
			v87 = v85;
			break 'b5;
		}
	}
	return v87;
}

/// `k0_doc`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0d56cad58129b565(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u64) {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v28: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v42: R<4>;
	let mut v48: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: u64;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v89: R<4>;
	'b3: {
		v0 = k;
		v14 = mul_r(splat(8u32 as u32), a3);
		v20 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v22 = if7c502eb9662b5bd(cx, fp.wrapping_add(18432), v0, a0, (lo::<2, 4>(v20)));
		v28 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v34 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v36 = if7c502eb9662b5bd(cx, fp.wrapping_add(18432), v0, a0, (lo::<2, 4>(v34)));
		v42 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v48 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v54 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v56 = if7c502eb9662b5bd(cx, fp.wrapping_add(18432), v0, a0, (lo::<2, 4>(v54)));
		v57 = fla((fp as u64).wrapping_add(6400), 184);
		v58 = (l64(v22)[first(&v0) & 7] as u64);
		v60 = eq64(v22, splat64(v58 as u64));
		v61 = bic_r(v0, v60);
		v62 = (l64(v36)[first(&v0) & 7] as u64);
		v64 = eq64(v36, splat64(v62 as u64));
		v65 = bic_r(v0, v64);
		v66 = orr_r(v61, v65);
		v67 = (l64(v56)[first(&v0) & 7] as u64);
		v69 = eq64(v56, splat64(v67 as u64));
		v70 = bic_r(v0, v69);
		v71 = orr_r(v66, v70);
		v72 = (l64(a2)[first(&v0) & 7] as u64);
		v74 = eq64(a2, splat64(v72 as u64));
		v75 = bic_r(v0, v74);
		v76 = orr_r(v71, v75);
		v77 = any(&v76);
		if v77 {
			v79 = (fp as u64).wrapping_add(6400);
			v80 = (fp as u64).wrapping_add(26112);
			i8e69dc28d55a2785(cx, fp.wrapping_add(18432), v0, v22, v28, v36, v42, v48, v56, a2, v79.wrapping_sub(v80));
			break 'b3;
		} else {
			v84 = (fp as u64).wrapping_add(6400);
			v85 = (fp as u64).wrapping_add(26112);
			i7e43c054f71d18e5(cx, fp.wrapping_add(18432), v0, v58, v28, v62, v42, v48, v67, v72, v84.wrapping_sub(v85));
			break 'b3;
		}
	}
	v89 = fla((fp as u64).wrapping_add(12288), 184);
	cpyb((fp as u64).wrapping_add(12288).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(6400), &v0, 184);
	return ;
}

/// `phase_bloom_set`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0d876cc487d43381(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v3: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v59: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v77: R<2>;
	v3 = k;
	v17 = add64(a2, splat64(24u64 as u64));
	v18 = lda_u32(v17, v3);
	v19 = { let w0 = words2(a3); let w1 = words2(v18); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
	v20 = add64(a0, splat64(184u64 as u64));
	v21 = lda_u64(v20, v3);
	v22 = i86672da441e8a651(cx, fp.wrapping_add(18944), v3, v21, v19);
	v23 = lda_u32(v17, v3);
	v26 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(mul_r(v23, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) };
	(v28, v29) = (v3, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v53 = clt_r(v29, v26);
				v54 = and_r(v28, v53);
				v55 = any(&v54);
				if v55 {
					v59 = bsl_r(v54, mul_r(v29, splat(2u32 as u32)), v29);
					(v28, v29) = (v54, v59);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v32 = add64(a2, splat64(40u64 as u64));
			v33 = lda_u64(v20, v3);
			v34 = lda_u32(v17, v3);
			v36 = ic5e2a04e19b21403(cx, fp.wrapping_add(18944), v3, v32, v33, v22, ({ let w0 = words2(a3); let w1 = words2(v34); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) }));
			v37 = i11722694dbd53e5b(cx, fp.wrapping_add(18944), v3, 0u64, splat(0u32 as u32), v36);
			v38 = lda_u64(v20, v3);
			v39 = mul_r(v19, v29);
			v41 = lo::<2, 4>(shr64(v36, (32u64 as u32) % 64));
			v45 = if1eed217ce2f91b5(cx, fp.wrapping_add(18944), v3, a1, v38, v29, add_r(v39, and_r(v41, sub_r(v29, splat(1u32 as u32)))));
			v46 = lo::<2, 4>(v37);
			v48 = cne_r(v46, splat(0u32 as u32));
			v49 = and_r(v3, v48);
			v50 = any(&v49);
			if v50 {
				{ let mut b = bits(&v49); if b != 0 { let a = l64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 2])))); let xs = words2(v46);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed); } } }
				break 'b9;
			} else {
				break 'b9;
			}
		}
		v68 = lo::<2, 4>(shr64(v37, (32u64 as u32) % 64));
		v70 = cne_r(v68, splat(0u32 as u32));
		v71 = and_r(v3, v70);
		v72 = any(&v71);
		if v72 {
			{ let mut b = bits(&v71); if b != 0 { let a = l64(add64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 2]))), splat64(4u64 as u64))); let xs = words2(v68);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed); } } }
			return ;
		} else {
			return ;
		}
	}
}

/// `wv_holds_key`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0d9215225a58cdb9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v15: u32;
	let mut v20: i64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: u64;
	let mut v39: u64;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<4>;
	let mut v89: R<4>;
	let mut v92: R<4>;
	let mut v87: R<4>;
	let mut v93: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: R<4>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v111: R<4>;
	let mut v114: R<4>;
	let mut v109: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v115: bool;
	let mut v125: bool;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v140: R<2>;
	let mut v141: u32;
	let mut v142: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v143: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v145: R<2>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v169: R<4>;
	let mut v172: R<4>;
	let mut v188: R<2>;
	let mut v173: bool;
	let mut v175: R<4>;
	let mut v176: R<4>;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v185: u32;
	'b5: {
		v4 = k;
		v15 = 0u32;
		v20 = 0i64;
		v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v26 = ceq_r(a4, splat(4294967295u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = add_r(a2, splat(8u32 as u32));
				v34 = ldg_u32_o((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v28, v31), 1);
				v35 = sub_r(v34, splat(1u32 as u32));
				v36 = fla((fp as u64).wrapping_add(11264), 384);
				v37 = fla((fp as u64).wrapping_add(23552), 384);
				v38 = (fp as u64).wrapping_add(23552);
				v39 = (fp as u64).wrapping_add(55808);
				i0fe57e9ecf0dca34(cx, fp.wrapping_add(37376), v28, a0, a4, v38.wrapping_sub(v39));
				cpyb((fp as u64).wrapping_add(11264), (fp as u64).wrapping_add(23552), &v28, 384);
				v43 = fla((fp as u64).wrapping_add(11568), 384);
				v45 = clt_r(v35, splat(2u32 as u32));
				v46 = bic_r(v28, v45);
				stj_u32(v28, bsl_r(v46, splat(2u32 as u32), v35), |j| (((fp as u64).wrapping_add(11568)).wrapping_add(j as u64 * 384)) as *mut u8);
				v49 = fla((fp as u64).wrapping_add(11544), 384);
				v50 = i4c5e9a09f27d836d(cx, fp.wrapping_add(37376), v28, v24, a3, 0u32);
				v51 = cat_w(v50, R([vdupq_n_u32(0); 2]));
				v53 = cgt_r(v35, splat(1u32 as u32));
				v54 = and_r(v28, v53);
				v55 = bic_r(v28, v53);
				v56 = any(&v54);
				if v56 {
					v61 = i4c5e9a09f27d836d(cx, fp.wrapping_add(37376), v54, v24, a3, 1u32);
					v64 = v61;
					break 'b6;
				} else {
					v64 = splat(v15 as u32);
					break 'b6;
				}
			}
			'b11: {
				stj_u64(v28, orr_r(v51, shl64(cat_w(bsl_r(v55, splat(0u32 as u32), v64), R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 384)) as *mut u8);
				v70 = fla((fp as u64).wrapping_add(11528), 384);
				v72 = cgt_r(v35, splat(0u32 as u32));
				v73 = and_r(v28, v72);
				v74 = bic_r(v28, v72);
				v75 = any(&v73);
				if v75 {
					'b12: {
						v78 = ceq_r(a6, splat(4294967295u32 as u32));
						v79 = and_r(v73, v78);
						v80 = bic_r(v73, v78);
						v81 = any(&v79);
						if v81 {
							v89 = i65d68da5f7809b68(cx, fp.wrapping_add(49152), v79, a0, a1, a2, 0u32);
							v92 = v89;
							break 'b12;
						} else {
							v92 = splat64(v20 as u64);
							break 'b12;
						}
					}
					v93 = any(&v80);
					if v93 {
						v95 = i16e5fbe44cdb2816(cx, fp.wrapping_add(49152), v80, a0, v24, a3, a5, a6, 0u32);
						v96 = bsl_w(v80, v95, v92);
						v84 = v96;
						break 'b11;
					} else {
						v84 = v92;
						break 'b11;
					}
				} else {
					v84 = splat64(v20 as u64);
					break 'b11;
				}
			}
			'b19: {
				stj_u64(v28, bsl_w(v74, splat64((0i64 as i64) as u64), v84), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 384)) as *mut u8);
				v87 = fla((fp as u64).wrapping_add(11536), 384);
				if v56 {
					'b20: {
						v100 = ceq_r(a6, splat(4294967295u32 as u32));
						v101 = and_r(v54, v100);
						v102 = bic_r(v54, v100);
						v103 = any(&v101);
						if v103 {
							v111 = i65d68da5f7809b68(cx, fp.wrapping_add(49152), v101, a0, a1, a2, 1u32);
							v114 = v111;
							break 'b20;
						} else {
							v114 = splat64(v20 as u64);
							break 'b20;
						}
					}
					v115 = any(&v102);
					if v115 {
						v117 = i16e5fbe44cdb2816(cx, fp.wrapping_add(49152), v102, a0, v24, a3, a5, a6, 1u32);
						v118 = bsl_w(v102, v117, v114);
						v106 = v118;
						break 'b19;
					} else {
						v106 = v114;
						break 'b19;
					}
				} else {
					v106 = splat64(v20 as u64);
					break 'b19;
				}
			}
			stj_u64(v28, bsl_w(v55, splat64((0i64 as i64) as u64), v106), |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 384)) as *mut u8);
			v109 = i94256fa14f289fee(cx, fp.wrapping_add(37376), v28, v36);
			(v121, v122, v123, v124) = (v28, v109, v27, splat(if false { u32::MAX } else { 0 }));
			'l21: loop {
				'b28: {
					v125 = any(&v121);
					if v125 {
						v133 = cne_r(v122, splat(4294967295u32 as u32));
						v134 = and_r(v121, v133);
						v135 = any(&v134);
						if v135 {
							(v140, v141, v142) = (v134, 2u32, splat(if true { u32::MAX } else { 0 }));
							'l29: loop {
								'b34: {
									v143 = any(&v140);
									if v143 {
										v156 = and_r(clt_r(splat(v141 as u32), v35), v142);
										v157 = and_r(v140, v156);
										v158 = any(&v157);
										if v158 {
											'b39: {
												v161 = ie0ba4d27e637fb0c(cx, fp.wrapping_add(37376), v157, a0, v24, a3, a4, v122, splat(v141 as u32));
												v163 = ceq_r(a6, splat(4294967295u32 as u32));
												v164 = and_r(v157, v163);
												v165 = bic_r(v157, v163);
												v166 = any(&v164);
												if v166 {
													v169 = i65d68da5f7809b68(cx, fp.wrapping_add(49152), v164, a0, a1, a2, v141);
													v172 = v169;
													break 'b39;
												} else {
													v172 = splat64(v20 as u64);
													break 'b39;
												}
											}
											'b42: {
												v173 = any(&v165);
												if v173 {
													v175 = i16e5fbe44cdb2816(cx, fp.wrapping_add(49152), v165, a0, v24, a3, a5, a6, v141);
													v176 = bsl_w(v165, v175, v172);
													v179 = v176;
													break 'b42;
												} else {
													v179 = v172;
													break 'b42;
												}
											}
											v181 = bsl_r(v157, eq64(v161, v179), v142);
											v182 = bic_r(v157, v123);
											v183 = any(&v182);
											if v183 {
												v185 = v141.wrapping_add(1u32);
												(v140, v141, v142) = (v182, v185, v181);
												continue 'l29;
											} else {
												v145 = v181;
												break 'b34;
											}
										} else {
											v145 = v142;
											break 'b34;
										}
									} else {
										v145 = v142;
										break 'b34;
									}
								}
								v146 = bic_r(v134, v123);
								v147 = v145;
								v148 = and_r(v146, v147);
								v149 = bsl_r(v148, splat(if true { u32::MAX } else { 0 }), v124);
								v150 = orr_r(v123, v148);
								v151 = bic_r(v134, v150);
								v152 = any(&v151);
								if v152 {
									v188 = i94256fa14f289fee(cx, fp.wrapping_add(37376), v151, v36);
									(v121, v122, v123, v124) = (v151, v188, v150, v149);
									continue 'l21;
								} else {
									(v127, v128) = (v150, v149);
									break 'b28;
								}
							}
						} else {
							(v127, v128) = (v123, v124);
							break 'b28;
						}
					} else {
						(v127, v128) = (v123, v124);
						break 'b28;
					}
				}
				v129 = bic_r(v28, v127);
				v130 = bsl_r(v129, splat(if false { u32::MAX } else { 0 }), v128);
				v59 = v130;
				break 'b5;
			}
		} else {
			v59 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v59;
}

