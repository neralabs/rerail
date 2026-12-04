//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_stats`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a92ae6cbedfed21(cx: Cx) {
	let mut v9: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v55: i64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v67: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v104: u32;
	let mut v85: u32;
	let mut v90: u32;
	let mut v108: u32;
	let mut v112: u64;
	let mut v115: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: u64;
	let mut v134: u32;
	let mut v135: bool;
	let mut v149: R<1>;
	let mut v146: u32;
	let mut v147: bool;
	let mut v140: u32;
	let mut v141: bool;
	let mut v150: bool;
	let mut v158: R<1>;
	let mut v154: u32;
	let mut v156: R<1>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: u64;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v166: u32;
	let mut v160: i32;
	let mut v162: R<1>;
	let mut v190: R<2>;
	let mut v194: R<2>;
	let mut v198: u32;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: u64;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v222: R<2>;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v231: u64;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v275: R<2>;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v301: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: i64;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v332: R<2>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v384: R<2>;
	let mut v385: u32;
	let mut v386: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v387: R<1>;
	let mut v388: u32;
	let mut v389: R<1>;
	let mut v392: R<1>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v403: R<2>;
	let mut v404: u32;
	let mut v354: bool;
	let mut v408: bool;
	let mut v357: R<1>;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v415: R<2>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v478: R<2>;
	let mut v479: u32;
	let mut v480: R<2>;
	let mut v419: R<1>;
	let mut v422: R<2>;
	let mut v425: R<1>;
	let mut v428: R<2>;
	let mut v381: R<1>;
	let mut v481: R<1>;
	let mut v482: u32;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v497: R<2>;
	let mut v498: u32;
	let mut v436: u32;
	let mut v438: u64;
	let mut v440: u32;
	let mut v442: u64;
	let mut v445: u64;
	let mut v446: u32;
	let mut v465: u64;
	let mut v508: R<2>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v447: u32;
	let mut v452: u32;
	let mut v454: u64;
	let mut v458: u32;
	let mut v460: u64;
	let mut v461: i64;
	let mut v509: R<2>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v515: R<1>;
	let mut v518: R<2>;
	let mut v521: R<1>;
	let mut v524: R<2>;
	let mut v470: u64;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<1>;
	let mut v577: u32;
	let mut v582: R<2>;
	let mut v583: R<1>;
	let mut v532: u32;
	let mut v534: u64;
	let mut v536: u32;
	let mut v538: u64;
	let mut v471: u32;
	let mut v541: u64;
	let mut v542: u32;
	let mut v561: u64;
	let mut v543: u32;
	let mut v548: u32;
	let mut v550: u64;
	let mut v554: u32;
	let mut v556: u64;
	let mut v557: i64;
	let mut v566: u64;
	let mut v567: u32;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 1]);
		v10 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as u64);
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v43 = (cx.tg as u64 + 528);
		v44 = 0u32;
		v55 = 0i64;
		v58 = 0u64;
		v61 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v67 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v71 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v67 >= v71)) {
				return;
			} else {
				v76 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v81 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v76 >= v81)) {
					return;
				} else {
					v85 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v90 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v85 >= v90)) {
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
	v95 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v96 = iota(cx.lid0);
	v97 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v98 = (cx.fp as u64 + 16896);
	v99 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v101 = (cx.fp as u64 + 79872);
	{ let f = [(v101 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v99 as u64) as *mut u8, 176); }
	{ let f = [(v99 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v98 as u64) as *mut u8, 176); }
	v104 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v15, v13, v95);
	if ((v104 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v108 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v15, v13, v104);
			v112 = v11.wrapping_add((((v104.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v115 = v12.wrapping_add(((v104.wrapping_mul(v63) as u64)));
			v121 = ((v104.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v122 = v14.wrapping_add(v121);
			v123 = v15.wrapping_add(v121);
			v124 = v95.wrapping_sub(v108);
			v126 = ceq_r(v96, splat(0u32 as u32));
			v127 = any(&v126);
			if v127 {
				'b17: {
					v129 = v42.wrapping_add(0u64);
					v134 = (((v122.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v135 = (v124 >= v134);
					if v135 {
						v149 = splat(if v135 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v146 = (((v123.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v147 = (v146 != 0u32);
							if v147 {
								v158 = splat(if v147 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v154 = (((v123.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v156 = bsl_r(v126, splat(if ((v154 != 0u32)) { u32::MAX } else { 0 }), splat(if v147 { u32::MAX } else { 0 }));
								v158 = v156;
								break 'b24;
							}
						}
						v160 = (words1(and_r(v158, splat(1)))[first(&v126)] as i32);
						v162 = bsl_r(v126, splat(if ((v160 != 0)) { u32::MAX } else { 0 }), splat(if v135 { u32::MAX } else { 0 }));
						v149 = v162;
						break 'b17;
					}
				}
				'b27: {
					v150 = (words1(v149)[first(&v126)] != 0);
					if v150 {
						v166 = 1u32;
						break 'b27;
					} else {
						v166 = 0u32;
						break 'b27;
					}
				}
				(((v129 as u64)) as *mut u32).write_unaligned(v166);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v140 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v141 = (v140 != 0u32);
		if v141 {
			return;
		} else {
			'b28: {
				v170 = fla(cx.fp as u64 + 29184, 208);
				v171 = fla(cx.fp as u64 + 35840, 208);
				i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v98, v112, v115, true);
				v173 = fla(cx.fp as u64 + 82432, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 82432), iota(0), 208), &v9, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v9, 208);
				v176 = fla(cx.fp as u64 + 42496, 64);
				v177 = v112.wrapping_add(4u64);
				v178 = (((v177 as u64)) as *const u32).read_unaligned();
				v179 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v98, splat(v178 as u32));
				v180 = fla(cx.fp as u64 + 29388, 208);
				v181 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v182 = fla(cx.fp as u64 + 44544, 64);
				v183 = (l64(v179)[first(&v9)] as u64);
				v185 = eq64(v179, splat64(v183 as u64));
				v186 = bic_r(v9, v185);
				v187 = any(&v186);
				if v187 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v179, v181);
					v190 = fla(cx.fp as u64 + 66048, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 66048), iota(0), 64), &v9, 64);
					break 'b28;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v183, v181);
					v194 = fla(cx.fp as u64 + 66048, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 66048), iota(0), 64), &v9, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v9, 64);
				v198 = (((v177 as u64)) as *const u32).read_unaligned();
				v199 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v98, splat(v198 as u32));
				v200 = fla(cx.fp as u64 + 46848, 104);
				v202 = (((v112.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v203 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v98, splat(v202 as u32));
				v204 = fla(cx.fp as u64 + 62976, 64);
				cpy(at((cx.fp as u64 + 62976), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v9, 64);
				v206 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 64);
				v208 = lda_u32(add64(v206, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
				v209 = fla(cx.fp as u64 + 50176, 104);
				v210 = (l64(v203)[first(&v9)] as u64);
				v212 = eq64(v203, splat64(v210 as u64));
				v213 = bic_r(v9, v212);
				v214 = (l64(v170)[first(&v9)] as u64);
				v216 = eq64(v170, splat64(v214 as u64));
				v217 = bic_r(v9, v216);
				v218 = orr_r(v213, v217);
				v219 = any(&v218);
				if v219 {
					iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v203, v170, v208);
					v222 = fla(cx.fp as u64 + 88576, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 88576), iota(0), 104), &v9, 104);
					break 'b31;
				} else {
					i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v210, v214, v208);
					v226 = fla(cx.fp as u64 + 88576, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 88576), iota(0), 104), &v9, 104);
					break 'b31;
				}
			}
			'b34: {
				cpy(at((cx.fp as u64 + 46848), iota(0), 104), at((cx.fp as u64 + 50176), iota(0), 104), &v9, 104);
				v230 = fla(cx.fp as u64 + 53504, 280);
				v231 = (l64(v199)[first(&v9)] as u64);
				v233 = eq64(v199, splat64(v231 as u64));
				v234 = bic_r(v9, v233);
				v235 = orr_r(v217, v234);
				v236 = any(&v235);
				if v236 {
					ic630c8e3785f8995(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v170, v199);
					v239 = fla(cx.fp as u64 + 87040, 280);
					cpy(at((cx.fp as u64 + 53504), iota(0), 280), at((cx.fp as u64 + 87040), iota(0), 280), &v9, 280);
					break 'b34;
				} else {
					i64b4208a05b778aa(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v214, v231);
					v243 = fla(cx.fp as u64 + 87040, 280);
					cpy(at((cx.fp as u64 + 53504), iota(0), 280), at((cx.fp as u64 + 87040), iota(0), 280), &v9, 280);
					break 'b34;
				}
			}
			v246 = fla(cx.fp as u64 + 63232, 104);
			cpy(at((cx.fp as u64 + 63232), iota(0), 104), at((cx.fp as u64 + 46848), iota(0), 104), &v9, 104);
			v248 = fla(cx.fp as u64 + 66560, 280);
			cpy(at((cx.fp as u64 + 66560), iota(0), 280), at((cx.fp as u64 + 53504), iota(0), 280), &v9, 280);
			(v251, v252, v253) = (v9, splat(v124 as u32), splat(0u32 as u32));
			'l35: loop {
				'b40: {
					v254 = any(&v251);
					if v254 {
						v269 = add64(v248, splat64(12u64 as u64));
						v271 = mul64(cat_w(v253, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v272 = add64(v269, v271);
						v273 = lda_u32(v272, v251);
						v275 = add64(add64(v248, splat64(24u64 as u64)), v271);
						v276 = lda_u32(v275, v251);
						v279 = cge_r(v252, mul_r(v273, v276));
						v280 = and_r(v251, v279);
						v281 = any(&v280);
						if v281 {
							v284 = lda_u32(v272, v280);
							v285 = lda_u32(v275, v280);
							v288 = bsl_r(v280, sub_r(v252, mul_r(v284, v285)), v252);
							v290 = bsl_r(v280, add_r(v253, splat(1u32 as u32)), v253);
							(v251, v252, v253) = (v280, v288, v290);
							continue 'l35;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				}
				'b43: {
					v256 = add64(v248, splat64(24u64 as u64));
					v258 = mul64(cat_w(v253, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
					v259 = add64(v256, v258);
					v260 = lda_u32(v259, R([vdupq_n_u32(u32::MAX); 1]));
					v261 = { let w0 = words1(v252); let w1 = words1(v260); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v262 = lda_u32(v259, R([vdupq_n_u32(u32::MAX); 1]));
					v263 = { let w0 = words1(v252); let w1 = words1(v262); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v265 = ceq_r(v253, splat(0u32 as u32));
					v266 = bic_r(v9, v265);
					v267 = any(&v265);
					if v267 {
						v294 = ia30808b8d9a55259(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v265, add64(v248, splat64(40u64 as u64)));
						v297 = v294;
						break 'b43;
					} else {
						v297 = splat(v44 as u32);
						break 'b43;
					}
				}
				'b46: {
					v298 = any(&v266);
					if v298 {
						v301 = lda_u32(add64(v248, v258), v266);
						v306 = lda_u32(add64(v199, cat_w(add_r(add_r(v301, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v266);
						v307 = bsl_r(v266, v306, v297);
						v310 = v307;
						break 'b46;
					} else {
						v310 = v297;
						break 'b46;
					}
				}
				v312 = mul_r(add_r(v263, splat(1u32 as u32)), splat(1024u32 as u32));
				v314 = clt_r(v312, v310);
				v315 = bic_r(v9, v314);
				v316 = bsl_r(v315, v310, v312);
				v317 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v319 = add_r(mul_r(v263, splat(1024u32 as u32)), v96);
				(v321, v322, v323, v324, v325, v326, v327) = (v9, v319, splat64(v55 as u64), splat64((9223372036854775807i64 as i64) as u64), splat64(v55 as u64), splat64(v317 as u64), splat64(v55 as u64));
				'l47: loop {
					'b52: {
						v328 = any(&v321);
						if v328 {
							v338 = clt_r(v322, v316);
							v339 = and_r(v321, v338);
							v340 = any(&v339);
							if v340 {
								'b56: {
									v343 = and_r(v339, v265);
									v344 = bic_r(v339, v265);
									v345 = any(&v343);
									if v345 {
										v349 = i8dedc117221443aa(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v343, add64(v248, splat64(40u64 as u64)), v322, v261);
										v350 = bsl_w(v343, v349, v323);
										v353 = v350;
										break 'b56;
									} else {
										v353 = v323;
										break 'b56;
									}
								}
								'b63: {
									v354 = any(&v344);
									if v354 {
										v357 = lda_u32(add64(v248, v258), v344);
										v359 = i2f2354d52fb1eacb(Cx { fp: cx.fp.wrapping_add(81408), ..cx }, v344, v199, add_r(v357, splat(40u32 as u32)), v322, v261);
										v361 = bsl_w(v344, v359, v353);
										v364 = v361;
										break 'b63;
									} else {
										v364 = v353;
										break 'b63;
									}
								}
								v366 = lt64s(v364, v324);
								v367 = and_r(v339, v366);
								v368 = bic_r(v339, v366);
								v370 = bsl_w(v368, v324, bsl_w(v367, v364, v325));
								v371 = bsl_w(v339, v370, v324);
								v373 = lt64s(v326, v364);
								v374 = and_r(v339, v373);
								v375 = bic_r(v339, v373);
								v377 = bsl_w(v375, v326, bsl_w(v374, v364, v327));
								v378 = bsl_w(v339, v377, v326);
								if v340 {
									v381 = bsl_r(v339, add_r(v322, splat(v97 as u32)), v322);
									(v321, v322, v323, v324, v325, v326, v327) = (v339, v381, v364, v371, v370, v378, v377);
									continue 'l47;
								} else {
									(v330, v331) = (v371, v378);
									break 'b52;
								}
							} else {
								(v330, v331) = (v324, v326);
								break 'b52;
							}
						} else {
							(v330, v331) = (v324, v326);
							break 'b52;
						}
					}
					v332 = v330;
					v333 = and_r(v96, splat(7));
					v334 = R(core::array::from_fn(|r| vshlq_u32(v96.0[r], vdupq_n_s32(-3))));
					v335 = v97.checked_div(8u32).unwrap_or(0);
					(v384, v385, v386) = (v332, 1u32, splat64(v58 as u64));
					'l55: loop {
						v387 = lo::<1, 2>(v384);
						v388 = (v385 & 7u32);
						v389 = { let v = words1(v387); let l = words1(splat(v388 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v392 = { let v = words1((lo::<1, 2>(shr64(v384, (32u64 as u32) % 64)))); let l = words1(splat(v388 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v394 = shl64(cat_w(v392, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
						v396 = orr_r(v394, cat_w(v389, R([vdupq_n_u32(0); 1])));
						v397 = v384;
						v400 = lt64s(v397, v396);
						v401 = bic_r(v9, v400);
						v403 = bsl_w(v401, v396, bsl_w(v400, v384, v386));
						v404 = v385.wrapping_shl(1u32 as u32);
						if ((v404 < 8u32)) {
							(v384, v385, v386) = (v403, v404, v403);
							continue 'l55;
						} else {
							'b64: {
								v408 = (v335 <= 1u32);
								if v408 {
									v415 = v403;
									break 'b64;
								} else {
									'b70: {
										v412 = ceq_r(v333, splat(0u32 as u32));
										v413 = any(&v412);
										if v413 {
											v419 = mul_r(splat(2u32 as u32), v334);
											v422 = add64(splat64(v43 as u64), mul64(cat_w(v419, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											{ let i = words1(v419); stj_u32(v412, (lo::<1, 2>(v403)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v425 = add_r(v419, splat(1u32 as u32));
											v428 = add64(splat64(v43 as u64), mul64(cat_w(v425, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											{ let i = words1(v425); stj_u32(v412, (lo::<1, 2>(shr64(v403, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b70;
										} else {
											break 'b70;
										}
									}
									'b78: {
										v436 = (((v43.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
										v438 = ((v436 as u64)).wrapping_shl(32u64 as u32);
										v440 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
										v442 = (v438 | ((v440 as u64)));
										if ((1u32 < v335)) {
											(v445, v446) = (v442, 1u32);
											'l77: loop {
												'b87: {
													v447 = 2u32.wrapping_mul(v446);
													v452 = (((v43.wrapping_add((((v447.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v454 = ((v452 as u64)).wrapping_shl(32u64 as u32);
													v458 = (((v43.wrapping_add((((v447 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v460 = (v454 | ((v458 as u64)));
													v461 = (v445 as i64);
													if ((v461 < ((v460 as i64)))) {
														v470 = v445;
														break 'b87;
													} else {
														v470 = v460;
														break 'b87;
													}
												}
												v471 = v446.wrapping_add(1u32);
												if ((v471 < v335)) {
													(v445, v446) = (v470, v471);
													continue 'l77;
												} else {
													v465 = v470;
													break 'b78;
												}
											}
										} else {
											v465 = v442;
											break 'b78;
										}
									}
									v415 = splat64(v465 as u64);
									break 'b64;
								}
							}
							v416 = v415;
							v417 = v331;
							(v478, v479, v480) = (v417, 1u32, splat64(v58 as u64));
							'l69: loop {
								v481 = lo::<1, 2>(v478);
								v482 = (v479 & 7u32);
								v483 = { let v = words1(v481); let l = words1(splat(v482 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								v486 = { let v = words1((lo::<1, 2>(shr64(v478, (32u64 as u32) % 64)))); let l = words1(splat(v482 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								v488 = shl64(cat_w(v486, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
								v490 = orr_r(v488, cat_w(v483, R([vdupq_n_u32(0); 1])));
								v491 = v478;
								v494 = lt64s(v491, v490);
								v495 = bic_r(v9, v494);
								v497 = bsl_w(v495, v478, bsl_w(v494, v490, v480));
								v498 = v479.wrapping_shl(1u32 as u32);
								if ((v498 < 8u32)) {
									(v478, v479, v480) = (v497, v498, v497);
									continue 'l69;
								} else {
									'b79: {
										if v408 {
											v508 = v497;
											break 'b79;
										} else {
											'b86: {
												v505 = ceq_r(v333, splat(0u32 as u32));
												v506 = any(&v505);
												if v506 {
													v515 = mul_r(splat(2u32 as u32), v334);
													v518 = add64(splat64(v43 as u64), mul64(cat_w(v515, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													{ let i = words1(v515); stj_u32(v505, (lo::<1, 2>(v497)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v521 = add_r(v515, splat(1u32 as u32));
													v524 = add64(splat64(v43 as u64), mul64(cat_w(v521, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													{ let i = words1(v521); stj_u32(v505, (lo::<1, 2>(shr64(v497, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b86;
												} else {
													break 'b86;
												}
											}
											'b93: {
												v532 = (((v43.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v534 = ((v532 as u64)).wrapping_shl(32u64 as u32);
												v536 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v538 = (v534 | ((v536 as u64)));
												if ((1u32 < v335)) {
													(v541, v542) = (v538, 1u32);
													'l92: loop {
														'b96: {
															v543 = 2u32.wrapping_mul(v542);
															v548 = (((v43.wrapping_add((((v543.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v550 = ((v548 as u64)).wrapping_shl(32u64 as u32);
															v554 = (((v43.wrapping_add((((v543 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v556 = (v550 | ((v554 as u64)));
															v557 = (v541 as i64);
															if ((v557 < ((v556 as i64)))) {
																v566 = v556;
																break 'b96;
															} else {
																v566 = v541;
																break 'b96;
															}
														}
														v567 = v542.wrapping_add(1u32);
														if ((v567 < v335)) {
															(v541, v542) = (v566, v567);
															continue 'l92;
														} else {
															v561 = v566;
															break 'b93;
														}
													}
												} else {
													v561 = v538;
													break 'b93;
												}
											}
											v508 = splat64(v561 as u64);
											break 'b79;
										}
									}
									v509 = v508;
									v511 = cne_r(v96, splat(0u32 as u32));
									v512 = bic_r(v9, v511);
									v513 = any(&v512);
									if v513 {
										v574 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v575 = fla(cx.fp as u64 + 63248, 104);
										v576 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										v577 = 16u32.wrapping_mul(v124);
										sta_u64(add64(v574, cat_w(add_r(v576, splat(v577 as u32)), R([vdupq_n_u32(0); 1]))), v512, v416);
										v582 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v583 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										sta_u64(add64(v582, cat_w(add_r(add_r(v583, splat(v577 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v512, v509);
										return;
									} else {
										return;
									}
								}
							}
						}
					}
				}
			}
		}
	}
}

/// `consolidate_enc_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a9ac2b2491402fe(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: u64;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v135: u32;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: u64;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u64;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v186: R<2>;
	let mut v190: R<2>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 73216);
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			'b13: {
				v106 = fla(cx.fp as u64 + 19968, 208);
				v107 = fla(cx.fp as u64 + 26624, 208);
				i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v61, v64, true);
				v109 = fla(cx.fp as u64 + 75776, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 75776), iota(0), 208), &v94, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v94, 208);
				v112 = fla(cx.fp as u64 + 33280, 64);
				v113 = v61.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, splat(v114 as u32));
				v116 = fla(cx.fp as u64 + 20172, 208);
				v117 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v118 = fla(cx.fp as u64 + 35328, 64);
				v119 = (l64(v115)[first(&v94)] as u64);
				v121 = eq64(v115, splat64(v119 as u64));
				v122 = bic_r(v94, v121);
				v123 = any(&v122);
				if v123 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v115, v117);
					v127 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v94, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v119, v117);
					v131 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v94, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v94, 64);
				v135 = (((v113 as u64)) as *const u32).read_unaligned();
				v136 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, splat(v135 as u32));
				v137 = fla(cx.fp as u64 + 37632, 104);
				v139 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v140 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, splat(v139 as u32));
				v141 = fla(cx.fp as u64 + 56320, 64);
				cpy(at((cx.fp as u64 + 56320), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v94, 64);
				v143 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(4u64 as u64)), v94);
				v146 = fla(cx.fp as u64 + 40960, 104);
				v147 = (l64(v140)[first(&v94)] as u64);
				v149 = eq64(v140, splat64(v147 as u64));
				v150 = bic_r(v94, v149);
				v151 = (l64(v106)[first(&v94)] as u64);
				v153 = eq64(v106, splat64(v151 as u64));
				v154 = bic_r(v94, v153);
				v155 = orr_r(v150, v154);
				v156 = any(&v155);
				if v156 {
					iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v140, v106, v145);
					v159 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v94, 104);
					break 'b16;
				} else {
					i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v147, v151, v145);
					v163 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v94, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v94, 104);
				v167 = fla(cx.fp as u64 + 44288, 352);
				v168 = (l64(v112)[first(&v94)] as u64);
				v170 = eq64(v112, splat64(v168 as u64));
				v171 = bic_r(v94, v170);
				v172 = orr_r(v154, v171);
				v173 = (l64(v136)[first(&v94)] as u64);
				v175 = eq64(v136, splat64(v173 as u64));
				v176 = bic_r(v94, v175);
				v177 = orr_r(v172, v176);
				v178 = (l64(v137)[first(&v94)] as u64);
				v180 = eq64(v137, splat64(v178 as u64));
				v181 = bic_r(v94, v180);
				v182 = orr_r(v177, v181);
				v183 = any(&v182);
				if v183 {
					i169ceccb3de1df44(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v106, v112, v136, v137);
					v186 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v94, 352);
					break 'b19;
				} else {
					i904e0b2934816f58(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v151, v168, v173, v178);
					v190 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v94, 352);
					break 'b19;
				}
			}
			i2e348a0aa4233b9e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v167, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `wave_head_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ae9dc1664944242(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v10: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: u32;
	let mut v118: u32;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: u32;
	let mut v140: u32;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v162: u32;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u32;
	let mut v184: u32;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v31 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v30 as u32));
			v33 = lda_u32(add64(v31, splat64(320u64 as u64)), v10);
			v34 = add_r(splat(320u32 as u32), v33);
			v36 = lda_u32(add64(v31, splat64(616u64 as u64)), v10);
			v38 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v34, v36).0[r], vdupq_n_s32(-2))));
			v41 = v38;
			break 'b3;
		} else {
			v41 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v43 = cgt_r(v41, splat(0u32 as u32));
		v44 = and_r(v10, v43);
		v45 = bsl_r(v44, v41, splat(0u32 as u32));
		v46 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v46.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v52 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v53 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v52 as u32));
			v55 = lda_u32(add64(v53, splat64(320u64 as u64)), v10);
			v56 = add_r(splat(320u32 as u32), v55);
			v58 = lda_u32(add64(v53, splat64(616u64 as u64)), v10);
			v60 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v56, v58).0[r], vdupq_n_s32(-2))));
			v63 = v60;
			break 'b6;
		} else {
			v63 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		v65 = cgt_r(v63, v45);
		v66 = and_r(v10, v65);
		v67 = bsl_r(v66, v63, v45);
		v68 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v68.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v74 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v75 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v74 as u32));
			v77 = lda_u32(add64(v75, splat64(320u64 as u64)), v10);
			v78 = add_r(splat(320u32 as u32), v77);
			v80 = lda_u32(add64(v75, splat64(616u64 as u64)), v10);
			v82 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v78, v80).0[r], vdupq_n_s32(-2))));
			v85 = v82;
			break 'b9;
		} else {
			v85 = splat(0u32 as u32);
			break 'b9;
		}
	}
	'b12: {
		v87 = cgt_r(v85, v67);
		v88 = and_r(v10, v87);
		v89 = bsl_r(v88, v85, v67);
		v90 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v90.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v96 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v97 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v96 as u32));
			v99 = lda_u32(add64(v97, splat64(320u64 as u64)), v10);
			v100 = add_r(splat(320u32 as u32), v99);
			v102 = lda_u32(add64(v97, splat64(616u64 as u64)), v10);
			v104 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v100, v102).0[r], vdupq_n_s32(-2))));
			v107 = v104;
			break 'b12;
		} else {
			v107 = splat(0u32 as u32);
			break 'b12;
		}
	}
	'b15: {
		v109 = cgt_r(v107, v89);
		v110 = and_r(v10, v109);
		v111 = bsl_r(v110, v107, v89);
		v112 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v112.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v118 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v119 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v118 as u32));
			v121 = lda_u32(add64(v119, splat64(320u64 as u64)), v10);
			v122 = add_r(splat(320u32 as u32), v121);
			v124 = lda_u32(add64(v119, splat64(616u64 as u64)), v10);
			v126 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v122, v124).0[r], vdupq_n_s32(-2))));
			v129 = v126;
			break 'b15;
		} else {
			v129 = splat(0u32 as u32);
			break 'b15;
		}
	}
	'b18: {
		v131 = cgt_r(v129, v111);
		v132 = and_r(v10, v131);
		v133 = bsl_r(v132, v129, v111);
		v134 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v134.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v140 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v141 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v140 as u32));
			v143 = lda_u32(add64(v141, splat64(320u64 as u64)), v10);
			v144 = add_r(splat(320u32 as u32), v143);
			v146 = lda_u32(add64(v141, splat64(616u64 as u64)), v10);
			v148 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v144, v146).0[r], vdupq_n_s32(-2))));
			v151 = v148;
			break 'b18;
		} else {
			v151 = splat(0u32 as u32);
			break 'b18;
		}
	}
	'b21: {
		v153 = cgt_r(v151, v133);
		v154 = and_r(v10, v153);
		v155 = bsl_r(v154, v151, v133);
		v156 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v156.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v162 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v163 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v162 as u32));
			v165 = lda_u32(add64(v163, splat64(320u64 as u64)), v10);
			v166 = add_r(splat(320u32 as u32), v165);
			v168 = lda_u32(add64(v163, splat64(616u64 as u64)), v10);
			v170 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v166, v168).0[r], vdupq_n_s32(-2))));
			v173 = v170;
			break 'b21;
		} else {
			v173 = splat(0u32 as u32);
			break 'b21;
		}
	}
	'b24: {
		v175 = cgt_r(v173, v155);
		v176 = and_r(v10, v175);
		v177 = bsl_r(v176, v173, v155);
		v178 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v178.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v184 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v185 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v184 as u32));
			v187 = lda_u32(add64(v185, splat64(320u64 as u64)), v10);
			v188 = add_r(splat(320u32 as u32), v187);
			v190 = lda_u32(add64(v185, splat64(616u64 as u64)), v10);
			v192 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v188, v190).0[r], vdupq_n_s32(-2))));
			v195 = v192;
			break 'b24;
		} else {
			v195 = splat(0u32 as u32);
			break 'b24;
		}
	}
	v197 = cgt_r(v195, v177);
	v198 = and_r(v10, v197);
	return bsl_r(v198, v195, v177);
}

/// `merge_ranges_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b03ca423197278d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	'b3: {
		v2 = k;
		v10 = fla(cx.fp as u64 + 7424, 208);
		v11 = fla(cx.fp as u64 + 14080, 208);
		i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, false);
		v13 = fla(cx.fp as u64 + 58880, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v16 = fla(cx.fp as u64 + 20736, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v18 as u32));
		v20 = fla(cx.fp as u64 + 7628, 208);
		v21 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v22 = fla(cx.fp as u64 + 22784, 64);
		v23 = (l64(v19)[first(&v2)] as u64);
		v25 = eq64(v19, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v19, v21);
			v30 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v23, v21);
			v34 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
		v38 = (((v17 as u64)) as *const u32).read_unaligned();
		v39 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v38 as u32));
		v40 = fla(cx.fp as u64 + 39424, 64);
		cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
		v42 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v2);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v2, v46);
		v48 = any(&v47);
		if v48 {
			'b9: {
				v50 = fla(cx.fp as u64 + 39424, 208);
				cpy(at((cx.fp as u64 + 39424), iota(0), 208), at((cx.fp as u64 + 7424), iota(0), 208), &v47, 208);
				v52 = fla(cx.fp as u64 + 39608, 208);
				v53 = ld_u64(((cx.fp as u64 + 39608)) as *const u8, iota(0), 208);
				v55 = lda_u32(add64(v53, splat64(0u64 as u64)), v47);
				v56 = add_r(v55, splat(8u32 as u32));
				v57 = fla(cx.fp as u64 + 25088, 216);
				v58 = (l64(v10)[first(&v47)] as u64);
				v60 = eq64(v10, splat64(v58 as u64));
				v61 = bic_r(v47, v60);
				v62 = any(&v61);
				if v62 {
					i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v10);
					v68 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v47, 216);
					break 'b9;
				} else {
					i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v58);
					v72 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v47, 216);
					break 'b9;
				}
			}
			'b12: {
				v75 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
				v76 = fla(cx.fp as u64 + 32000, 216);
				if v62 {
					i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v10);
					v79 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v47, 216);
					break 'b12;
				} else {
					i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v58);
					v83 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v47, 216);
					break 'b12;
				}
			}
			v87 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v88 = add_r(v75, v87);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v47, 64);
			v90 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v92 = lda_u32(add64(v90, splat64(4u64 as u64)), v47);
			v93 = mul_r(v88, v92);
			v95 = cgt_r(v56, v93);
			v96 = bic_r(v47, v95);
			v98 = bsl_r(v47, bsl_r(v96, v93, v56), splat(0u32 as u32));
			v65 = v98;
			break 'b8;
		} else {
			v65 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v65;
}

/// `sk_rank_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b18bd191b75a4ab(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v6: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v43: R<1>;
	v6 = k;
	v17 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v6, 0u64, 0u32, a1);
	v18 = a0.wrapping_add(51536u64);
	v20 = v17;
	v22 = lo::<1, 2>(shr64(v20, (56u64 as u32) % 64));
	v24 = orr_r(shl64(v20, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v26, v27, v28) = (v6, v24, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v29 = any(&v26);
			if v29 {
				v49 = eq64(and_r(v27, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v50 = and_r(v26, v49);
				v51 = any(&v50);
				if v51 {
					v55 = bsl_w(v50, shl64(v27, (1u64 as u32) % 64), v27);
					v57 = bsl_r(v50, add_r(v28, splat(1u32 as u32)), v28);
					(v26, v27, v28) = (v50, v55, v57);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v31 = add_r(v28, splat(1u32 as u32));
		v32 = mul_r(v22, splat(32u32 as u32));
		v34 = clt_r(v31, splat(32u32 as u32));
		v35 = bic_r(v6, v34);
		v38 = sub_r(add_r(v32, bsl_r(v35, splat(32u32 as u32), v31)), splat(1u32 as u32));
		v41 = add64(splat64(v18 as u64), mul64(cat_w(v38, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v42 = (a2 as u32);
		v43 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v6, v38), 4);
		{ let i = words1(v38); stj_u32(v6, add_r(v43, splat(v42 as u32)), |j| ((0u64.wrapping_add((v18 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return ;
	}
}

/// `merge_encsum_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b241e804dd54183(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	'b5: {
		v2 = k;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = (l64(a3)[first(&v2)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 208);
				v24 = fla(cx.fp as u64 + 14080, 208);
				v25 = any(&v15);
				if v25 {
					i4c302e6cdbd9fd37(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v40 = fla(cx.fp as u64 + 20736, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v2)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v43, v45);
					v54 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v47, v45);
					v58 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
				v62 = (((v41 as u64)) as *const u32).read_unaligned();
				v63 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v62 as u32));
				v64 = fla(cx.fp as u64 + 25088, 104);
				v66 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v66 as u32));
				v68 = fla(cx.fp as u64 + 32256, 64);
				cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
				v70 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v72 = lda_u32(add64(v70, splat64(4u64 as u64)), v2);
				v73 = fla(cx.fp as u64 + 28416, 104);
				v74 = (l64(v67)[first(&v2)] as u64);
				v76 = eq64(v67, splat64(v74 as u64));
				v77 = bic_r(v2, v76);
				v78 = (l64(v23)[first(&v2)] as u64);
				v80 = eq64(v23, splat64(v78 as u64));
				v81 = bic_r(v2, v80);
				v82 = orr_r(v77, v81);
				v83 = any(&v82);
				if v83 {
					iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v67, v23, v72);
					v86 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
					break 'b12;
				} else {
					i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v74, v78, v72);
					v90 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
					break 'b12;
				}
			}
			cpy(at((cx.fp as u64 + 25088), iota(0), 104), at((cx.fp as u64 + 28416), iota(0), 104), &v2, 104);
			cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
			v95 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(8u64 as u64)), v2);
			v99 = cne_r(v97, splat(0u32 as u32));
			v100 = bic_r(v2, v99);
			v101 = fla(cx.fp as u64 + 25188, 104);
			v102 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
			v103 = fla(cx.fp as u64 + 25184, 104);
			v104 = ld_u32(((cx.fp as u64 + 25184)) as *const u8, iota(0), 104);
			v107 = bsl_r(v100, mul_r(mul_r(v102, v104), splat(6u32 as u32)), splat(0u32 as u32));
			v29 = v107;
			break 'b5;
		} else {
			v27 = ibc2b7e11c91dc601(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `enc_raw`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b26e701f4a20424(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v58: R<1>;
	let mut v61: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	'b3: {
		v0 = k;
		v18 = (((a1 as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(292u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 0u32)) {
			v38 = i78f00742672a00f9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, add_r(splat(v20 as u32), a2), splat(v22 as u32));
			v42 = v38;
			break 'b3;
		} else {
			if ((v18 == 1u32)) {
				v44 = i52f57e646a554332(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, splat(v24 as u32), a2);
				v45 = ic13463d04c5ad273(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, v26, splat(v24 as u32));
				v46 = i78f00742672a00f9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v44, v45);
				v42 = v46;
				break 'b3;
			} else {
				if ((v18 == 2u32)) {
					v50 = i52f57e646a554332(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, splat(v24 as u32), a2);
					v51 = cat_w(v50, R([vdupq_n_u32(0); 1]));
					v42 = v51;
					break 'b3;
				} else {
					if ((v18 == 3u32)) {
						v58 = add_r(splat(v30 as u32), mul_r(splat(8u32 as u32), add_r(splat(v24.wrapping_mul(v32) as u32), a2)));
						v61 = ld_u64((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v0, v58), 1);
						v42 = v61;
						break 'b3;
					} else {
						v67 = add_r(splat(v34 as u32), mul_r(splat(4u32 as u32), add_r(splat(v24.wrapping_mul(v32.wrapping_add(1u32)) as u32), a2)));
						v70 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v0, v67), 1);
						v71 = cat_w(v70, R([vdupq_n_u32(0); 1]));
						v42 = v71;
						break 'b3;
					}
				}
			}
		}
	}
	return v42;
}

/// `consolidate_stats_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b448e39a899113d(cx: Cx) {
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
	i1993175779828ba6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `src_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b583f081b8d0e26(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v13: bool;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v40: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v73: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v108: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v77: R<1>;
	v0 = k;
	v8 = 0u32;
	v13 = false;
	v14 = mul_r(a4, splat(16u32 as u32));
	v16 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v14); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v14);
	v18 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
	v20 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v23 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v20), 1);
	v25 = add_r(v16, sub_r(a5, v18));
	v28 = clt_r(sub_r(a3, v16), v14);
	v29 = bic_r(v0, v28);
	v31 = bsl_r(v29, add_r(v16, v14), a3);
	(v33, v34, v35, v36, v37) = (v0, v16, splat(v8 as u32), splat(if v13 { u32::MAX } else { 0 }), v25);
	'l1: loop {
		'b6: {
			v38 = any(&v33);
			if v38 {
				v43 = clt_r(v34, v31);
				v44 = and_r(v33, v43);
				v45 = any(&v44);
				if v45 {
					'b10: {
						v49 = ceq_r(v34, v18);
						v50 = and_r(v44, v49);
						v51 = bic_r(v44, v50);
						v52 = any(&v51);
						if v52 {
							v57 = clt_r(sub_r(v31, v34), a4);
							v58 = and_r(v51, v57);
							v59 = bic_r(v51, v57);
							v60 = bsl_r(v58, v31, v35);
							v62 = bsl_r(v59, add_r(v34, a4), v60);
							(v69, v70, v71, v72) = (v51, v34, v62, v36);
							'l9: loop {
								'b17: {
									v73 = any(&v69);
									if v73 {
										v80 = clt_r(v70, v71);
										v81 = and_r(v69, v80);
										v82 = any(&v81);
										if v82 {
											v86 = R(core::array::from_fn(|r| vshlq_u32(add_r(v70, v71).0[r], vdupq_n_s32(-1))));
											v88 = add_r(a2, mul_r(splat(4u32 as u32), v86));
											v91 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v81, v88), 1);
											v92 = ida8cac55919fe071(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v81, a0, v91, v23);
											v93 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v92.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v94 = ceq_r(v92, splat((0i64 as i32) as u32));
											v98 = bsl_r(v81, orr_r(v93, and_r(v94, clt_r(v91, v23))), v72);
											v99 = v98;
											v100 = and_r(v81, v99);
											v101 = bic_r(v81, v99);
											v103 = bsl_r(v100, add_r(v86, splat(1u32 as u32)), v70);
											v104 = bsl_r(v101, v86, v71);
											(v69, v70, v71, v72) = (v81, v103, v104, v98);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v77 = bsl_r(v51, add_r(v37, sub_r(v70, v34)), v37);
								(v65, v66, v67) = (v62, v72, v77);
								break 'b10;
							}
						} else {
							(v65, v66, v67) = (v35, v36, v37);
							break 'b10;
						}
					}
					if v45 {
						v108 = bsl_r(v44, add_r(v34, a4), v34);
						(v33, v34, v35, v36, v37) = (v44, v108, v65, v66, v67);
						continue 'l1;
					} else {
						v40 = v67;
						break 'b6;
					}
				} else {
					v40 = v37;
					break 'b6;
				}
			} else {
				v40 = v37;
				break 'b6;
			}
		}
		return v40;
	}
}

