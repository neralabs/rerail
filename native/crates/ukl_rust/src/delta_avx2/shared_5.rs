//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_place`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i098a419d49e532df(cx: Cx) {
	let mut v8: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v53: i32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v98: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v102: u32;
	let mut v106: u64;
	let mut v109: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: u64;
	let mut v128: u32;
	let mut v129: bool;
	let mut v143: R<1>;
	let mut v140: u32;
	let mut v141: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v144: bool;
	let mut v152: R<1>;
	let mut v148: u32;
	let mut v150: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v160: u32;
	let mut v154: i32;
	let mut v156: R<1>;
	let mut v183: R<2>;
	let mut v187: R<2>;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v200: u32;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<1>;
	let mut v211: R<1>;
	let mut v213: u32;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<2>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: u32;
	let mut v263: bool;
	let mut v265: R<2>;
	let mut v270: R<1>;
	let mut v271: u32;
	let mut v272: R<1>;
	let mut v268: R<2>;
	let mut v315: R<1>;
	let mut v316: u32;
	let mut v317: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: u32;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v329: u32;
	let mut v288: R<1>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v294: R<1>;
	let mut v295: u32;
	let mut v297: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v308: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v340: R<2>;
	let mut v341: R<1>;
	let mut v442: R<2>;
	let mut v447: R<1>;
	let mut v448: u32;
	let mut v449: R<1>;
	let mut v445: R<2>;
	let mut v485: R<1>;
	let mut v486: u32;
	let mut v487: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v456: R<1>;
	let mut v458: R<1>;
	let mut v460: R<1>;
	let mut v461: u32;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v499: u32;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v366: R<1>;
	let mut v367: u32;
	let mut v368: R<1>;
	let mut v465: R<1>;
	let mut v467: R<2>;
	let mut v470: R<2>;
	let mut v471: R<1>;
	let mut v472: u32;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v374: R<1>;
	let mut v376: R<1>;
	let mut v378: R<1>;
	let mut v379: u32;
	let mut v480: R<2>;
	let mut v483: bool;
	let mut v510: R<2>;
	let mut v511: R<1>;
	let mut v383: R<2>;
	let mut v384: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v391: R<2>;
	let mut v392: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v423: u32;
	let mut v398: R<2>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v407: R<2>;
	let mut v411: u32;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<1>;
	let mut v619: u32;
	let mut v620: R<2>;
	let mut v621: R<1>;
	let mut v623: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v634: R<1>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<1>;
	let mut v648: R<2>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v652: R<1>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<1>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v664: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: bool;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v414: u32;
	let mut v415: u32;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<1>;
	let mut v678: R<2>;
	let mut v679: R<1>;
	let mut v680: u32;
	let mut v681: R<1>;
	let mut v682: R<2>;
	let mut v683: R<1>;
	let mut v684: u32;
	let mut v685: R<1>;
	let mut v686: u32;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v524: R<1>;
	let mut v526: R<1>;
	let mut v535: R<1>;
	let mut v536: u32;
	let mut v537: R<1>;
	let mut v418: u64;
	let mut v419: u32;
	let mut v421: u32;
	let mut v699: bool;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v545: R<1>;
	let mut v547: R<1>;
	let mut v548: u32;
	let mut v434: u32;
	let mut v701: R<1>;
	let mut v702: bool;
	let mut v552: R<2>;
	let mut v553: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v560: R<2>;
	let mut v561: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v592: u32;
	let mut v567: R<2>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v576: R<2>;
	let mut v580: u32;
	let mut v705: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v532: R<2>;
	let mut v583: u32;
	let mut v584: u32;
	let mut v717: bool;
	let mut v587: u64;
	let mut v588: u32;
	let mut v590: u32;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: bool;
	let mut v603: u32;
	let mut v726: u64;
	let mut v728: R<1>;
	let mut v729: u32;
	let mut v730: R<2>;
	let mut v731: R<1>;
	let mut v733: R<1>;
	let mut v737: R<1>;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 1]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v43 = 0u32;
		v53 = 0i32;
		v55 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v61 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v65 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v61 >= v65)) {
				return;
			} else {
				v70 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v75 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v70 >= v75)) {
					return;
				} else {
					v79 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v84 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v79 >= v84)) {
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
	v89 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v90 = iota(cx.lid0);
	v91 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v92 = (cx.fp as u64 + 16896);
	v93 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v95 = (cx.fp as u64 + 65024);
	{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v93 as u64) as *mut u8, 176); }
	{ let f = [(v93 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v92 as u64) as *mut u8, 176); }
	v98 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v14, v12, v89);
	if ((v98 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v102 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v14, v12, v98);
			v106 = v10.wrapping_add((((v98.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v109 = v11.wrapping_add(((v98.wrapping_mul(v57) as u64)));
			v115 = ((v98.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v116 = v13.wrapping_add(v115);
			v117 = v14.wrapping_add(v115);
			v118 = v89.wrapping_sub(v102);
			v120 = ceq_r(v90, splat(0u32 as u32));
			v121 = any(&v120);
			if v121 {
				'b17: {
					v123 = v42.wrapping_add(0u64);
					v128 = (((v116.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v129 = (v118 >= v128);
					if v129 {
						v143 = splat(if v129 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v140 = (((v117.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v141 = (v140 != 0u32);
							if v141 {
								v152 = splat(if v141 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v148 = (((v117.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v150 = bsl_r(v120, splat(if ((v148 != 0u32)) { u32::MAX } else { 0 }), splat(if v141 { u32::MAX } else { 0 }));
								v152 = v150;
								break 'b24;
							}
						}
						v154 = (words1(and_r(v152, splat(1)))[first(&v120)] as i32);
						v156 = bsl_r(v120, splat(if ((v154 != 0)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v143 = v156;
						break 'b17;
					}
				}
				'b27: {
					v144 = (words1(v143)[first(&v120)] != 0);
					if v144 {
						v160 = 1u32;
						break 'b27;
					} else {
						v160 = 0u32;
						break 'b27;
					}
				}
				(((v123 as u64)) as *mut u32).write_unaligned(v160);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v134 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v135 = (v134 != 0u32);
		if v135 {
			return;
		} else {
			'b28: {
				v164 = fla(cx.fp as u64 + 29184, 216);
				v165 = fla(cx.fp as u64 + 36096, 216);
				i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v92, v106, v109, true);
				v167 = fla(cx.fp as u64 + 68096, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 68096), iota(0), 216), &v8, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v8, 216);
				v170 = fla(cx.fp as u64 + 43008, 64);
				v171 = v106.wrapping_add(4u64);
				v172 = (((v171 as u64)) as *const u32).read_unaligned();
				v173 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v92, v172);
				v174 = fla(cx.fp as u64 + 29396, 216);
				v175 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v176 = fla(cx.fp as u64 + 45056, 64);
				v178 = splat(if ((v173 == v173)) { u32::MAX } else { 0 });
				v179 = bic_r(v8, v178);
				v180 = any(&v179);
				if v180 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, splat64(v173 as u64), v175);
					v183 = fla(cx.fp as u64 + 51200, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 51200), iota(0), 64), &v8, 64);
					break 'b28;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v173, v175);
					v187 = fla(cx.fp as u64 + 51200, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 51200), iota(0), 64), &v8, 64);
					break 'b28;
				}
			}
			cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v8, 64);
			v191 = (((v171 as u64)) as *const u32).read_unaligned();
			v192 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v92, v191);
			v193 = fla(cx.fp as u64 + 48128, 216);
			cpy(at((cx.fp as u64 + 48128), iota(0), 216), at((cx.fp as u64 + 29184), iota(0), 216), &v8, 216);
			v195 = fla(cx.fp as u64 + 55040, 64);
			cpy(at((cx.fp as u64 + 55040), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v8, 64);
			v197 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
			v198 = fla(cx.fp as u64 + 55068, 64);
			v199 = ld_u32(((cx.fp as u64 + 55068)) as *const u8, iota(0), 64);
			v200 = 4u32.wrapping_mul(v118);
			v204 = lda_u32(add64(v197, cat_w(add_r(v199, splat(v200 as u32)), R([vdupq_n_u32(0); 1]))), R([vdupq_n_u32(u32::MAX); 1]));
			v205 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
			v206 = fla(cx.fp as u64 + 55072, 64);
			v207 = ld_u32(((cx.fp as u64 + 55072)) as *const u8, iota(0), 64);
			v211 = lda_u32(add64(v205, cat_w(add_r(v207, splat(v200 as u32)), R([vdupq_n_u32(0); 1]))), R([vdupq_n_u32(u32::MAX); 1]));
			(v213, v214, v215, v216, v217, v218, v219, v220, v221, v222, v223, v224, v225, v226, v227, v228, v229, v230, v231) = (0u32, splat(v53 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), v204, v211, splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32));
			'l29: loop {
				'b38: {
					v234 = add_r(splat(v118.wrapping_mul(64u32).wrapping_add(v213) as u32), v90);
					v236 = clt_r(add_r(splat(v213 as u32), v90), splat(64u32 as u32));
					v237 = v236;
					v238 = fla(cx.fp as u64 + 48340, 216);
					v239 = ld_u32(((cx.fp as u64 + 48340)) as *const u8, iota(0), 216);
					v242 = and_r(v236, clt_r(v234, v239));
					v243 = bic_r(v8, v242);
					v244 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
					v245 = fla(cx.fp as u64 + 55064, 64);
					v246 = ld_u32(((cx.fp as u64 + 55064)) as *const u8, iota(0), 64);
					v247 = mul_r(splat(4u32 as u32), v234);
					v251 = lda_u32(add64(v244, cat_w(add_r(v246, v247), R([vdupq_n_u32(0); 1]))), v242);
					v253 = bsl_r(v243, splat((0i64 as i32) as u32), bsl_r(v242, v251, v214));
					v254 = fla(cx.fp as u64 + 59648, 8);
					v256 = cne_r(v253, splat((0i64 as i32) as u32));
					v257 = bic_r(v8, v256);
					v259 = bsl_r(v257, splat(0u32 as u32), bsl_r(v256, splat(1u32 as u32), v215));
					v260 = and_r(v90, splat(7));
					v261 = R(core::array::from_fn(|r| vshlq_u32(v90.0[r], vdupq_n_s32(-3))));
					v262 = v91.checked_div(8u32).unwrap_or(0);
					v263 = (v262 <= 1u32);
					if v263 {
						v265 = fla(cx.fp as u64 + 64512, 4);
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(8 * r), v.0[r]); } }
						(v270, v271, v272) = (v259, 1u32, v216);
						'l32: loop {
							v273 = { let v = words1(v270); let l = words1(splat(v271 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v274 = iota(cx.lid0 % 32);
							v276 = cge_r(v274, splat(v271 as u32));
							v277 = bic_r(v8, v276);
							v279 = bsl_r(v277, v270, bsl_r(v276, v273, v272));
							v281 = cge_r(v260, splat(v271 as u32));
							v283 = bsl_r(v281, add_r(v270, v279), v270);
							v284 = v271.wrapping_shl(1u32 as u32);
							if ((v284 < 8u32)) {
								(v270, v271, v272) = (v283, v284, v279);
								continue 'l32;
							} else {
								v288 = { let v = words1(v283); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v288; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(8 * r), v.0[r]); } }
								v290 = fla(cx.fp as u64 + 64256, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v283, v259), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v293 = fla(cx.fp as u64 + 64260, 8);
								v294 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(8 * r))));
								v295 = (((cx.fp as u64 + 64512).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v295 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v297 = fla(cx.fp as u64 + 65536, 8);
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v8, 8);
								(v300, v301, v302, v303) = (v279, v217, v218, v219);
								break 'b38;
							}
						}
					} else {
						v268 = fla(cx.fp as u64 + 64512, 4);
						(v315, v316, v317) = (v259, 1u32, v217);
						'l33: loop {
							v318 = { let v = words1(v315); let l = words1(splat(v316 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v319 = iota(cx.lid0 % 32);
							v321 = cge_r(v319, splat(v316 as u32));
							v322 = bic_r(v8, v321);
							v324 = bsl_r(v322, v315, bsl_r(v321, v318, v317));
							v326 = cge_r(v260, splat(v316 as u32));
							v328 = bsl_r(v326, add_r(v315, v324), v315);
							v329 = v316.wrapping_shl(1u32 as u32);
							if ((v329 < 8u32)) {
								(v315, v316, v317) = (v328, v329, v324);
								continue 'l33;
							} else {
								'b43: {
									{ let v: R<1> = v328; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(8 * r), v.0[r]); } }
									v335 = ceq_r(v260, splat(7u32 as u32));
									v336 = any(&v335);
									if v336 {
										v340 = add64(splat64(v42 as u64), mul64(cat_w(v261, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v341 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(8 * r))));
										{ let i = words1(v261); stj_u32(v335, v341, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b43;
									} else {
										break 'b43;
									}
								}
								'b66: {
									if ((v262 <= 8u32)) {
										v349 = clt_r(v260, splat(v262 as u32));
										v350 = bic_r(v8, v349);
										v354 = ld_u32(base_on(&v349, 0u64.wrapping_add((v42 as u64))), ix_on(v349, v260), 4);
										v356 = bsl_r(v350, splat(0u32 as u32), bsl_r(v349, v354, v218));
										(v366, v367, v368) = (v356, 1u32, v219);
										'l52: loop {
											v369 = { let v = words1(v366); let l = words1(splat(v367 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v371 = cge_r(v319, splat(v367 as u32));
											v372 = bic_r(v8, v371);
											v374 = bsl_r(v372, v366, bsl_r(v371, v369, v368));
											v376 = cge_r(v260, splat(v367 as u32));
											v378 = bsl_r(v376, add_r(v366, v374), v366);
											v379 = v367.wrapping_shl(1u32 as u32);
											if ((v379 < 8u32)) {
												(v366, v367, v368) = (v378, v379, v374);
												continue 'l52;
											} else {
												v383 = fla(cx.fp as u64 + 64256, 8);
												v384 = sub_r(v378, v356);
												v386 = { let v = words1(v384); let l = words1(and_r(v261, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												v387 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v386, v387), v259), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v391 = fla(cx.fp as u64 + 64260, 8);
												v392 = { let v = words1(v378); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												{ let i = words1(iota(0)); stjf_u32(v392, |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v359, v360) = (v356, v374);
												break 'b66;
											}
										}
									} else {
										'b62: {
											if v121 {
												'b69: {
													if v121 {
														if ((0u32 < v262)) {
															(v414, v415) = (0u32, 0u32);
															'l75: loop {
																v418 = v42.wrapping_add((((v414 as u64)).wrapping_mul(4u64)));
																v419 = (((v418 as u64)) as *const u32).read_unaligned();
																(((v418 as u64)) as *mut u32).write_unaligned(v415);
																v421 = v415.wrapping_add(v419);
																if v121 {
																	v434 = v414.wrapping_add(1u32);
																	if v121 {
																		if ((v434 < v262)) {
																			(v414, v415) = (v434, v421);
																			continue 'l75;
																		} else {
																			v423 = v421;
																			break 'b69;
																		}
																	} else {
																		v423 = v421;
																		break 'b69;
																	}
																} else {
																	v423 = v421;
																	break 'b69;
																}
															}
														} else {
															v423 = 0u32;
															break 'b69;
														}
													} else {
														v423 = 0u32;
														break 'b69;
													}
												}
												(((v42.wrapping_add((((v262 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v423);
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v398 = fla(cx.fp as u64 + 64256, 8);
										v402 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v261, 4);
										v403 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(8 * r))));
										{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v402, v403), v259), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v407 = fla(cx.fp as u64 + 64260, 8);
										v411 = (((v42.wrapping_add((((v262 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v411 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										(v359, v360) = (v218, v219);
										break 'b66;
									}
								}
								v362 = fla(cx.fp as u64 + 64256, 8);
								v363 = fla(cx.fp as u64 + 65536, 8);
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v8, 8);
								(v300, v301, v302, v303) = (v216, v324, v359, v360);
								break 'b38;
							}
						}
					}
				}
				'b55: {
					v304 = fla(cx.fp as u64 + 65536, 8);
					v305 = fla(cx.fp as u64 + 59904, 8);
					cpy(at((cx.fp as u64 + 59904), iota(0), 8), at((cx.fp as u64 + 65536), iota(0), 8), &v8, 8);
					cpy(at((cx.fp as u64 + 59648), iota(0), 8), at((cx.fp as u64 + 59904), iota(0), 8), &v8, 8);
					v308 = fla(cx.fp as u64 + 60160, 8);
					v309 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v253.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v310 = v309;
					v311 = bic_r(v8, v310);
					v313 = bsl_r(v311, splat(0u32 as u32), bsl_r(v310, splat(1u32 as u32), v220));
					if v263 {
						v442 = fla(cx.fp as u64 + 64512, 4);
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(8 * r), v.0[r]); } }
						(v447, v448, v449) = (v313, 1u32, v221);
						'l44: loop {
							v450 = { let v = words1(v447); let l = words1(splat(v448 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v451 = iota(cx.lid0 % 32);
							v453 = cge_r(v451, splat(v448 as u32));
							v454 = bic_r(v8, v453);
							v456 = bsl_r(v454, v447, bsl_r(v453, v450, v449));
							v458 = cge_r(v260, splat(v448 as u32));
							v460 = bsl_r(v458, add_r(v447, v456), v447);
							v461 = v448.wrapping_shl(1u32 as u32);
							if ((v461 < 8u32)) {
								(v447, v448, v449) = (v460, v461, v456);
								continue 'l44;
							} else {
								v465 = { let v = words1(v460); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v465; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(8 * r), v.0[r]); } }
								v467 = fla(cx.fp as u64 + 64256, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v460, v313), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v470 = fla(cx.fp as u64 + 64260, 8);
								v471 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(8 * r))));
								v472 = (((cx.fp as u64 + 64512).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v472 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v8, 8);
								(v476, v477, v478, v479) = (v456, v222, v223, v224);
								break 'b55;
							}
						}
					} else {
						v445 = fla(cx.fp as u64 + 64512, 4);
						(v485, v486, v487) = (v313, 1u32, v222);
						'l45: loop {
							v488 = { let v = words1(v485); let l = words1(splat(v486 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v489 = iota(cx.lid0 % 32);
							v491 = cge_r(v489, splat(v486 as u32));
							v492 = bic_r(v8, v491);
							v494 = bsl_r(v492, v485, bsl_r(v491, v488, v487));
							v496 = cge_r(v260, splat(v486 as u32));
							v498 = bsl_r(v496, add_r(v485, v494), v485);
							v499 = v486.wrapping_shl(1u32 as u32);
							if ((v499 < 8u32)) {
								(v485, v486, v487) = (v498, v499, v494);
								continue 'l45;
							} else {
								'b65: {
									{ let v: R<1> = v498; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(8 * r), v.0[r]); } }
									v505 = ceq_r(v260, splat(7u32 as u32));
									v506 = any(&v505);
									if v506 {
										v510 = add64(splat64(v42 as u64), mul64(cat_w(v261, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v511 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(8 * r))));
										{ let i = words1(v261); stj_u32(v505, v511, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								'b95: {
									if ((v262 <= 8u32)) {
										v519 = clt_r(v260, splat(v262 as u32));
										v520 = bic_r(v8, v519);
										v524 = ld_u32(base_on(&v519, 0u64.wrapping_add((v42 as u64))), ix_on(v519, v260), 4);
										v526 = bsl_r(v520, splat(0u32 as u32), bsl_r(v519, v524, v223));
										(v535, v536, v537) = (v526, 1u32, v224);
										'l79: loop {
											v538 = { let v = words1(v535); let l = words1(splat(v536 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v540 = cge_r(v489, splat(v536 as u32));
											v541 = bic_r(v8, v540);
											v543 = bsl_r(v541, v535, bsl_r(v540, v538, v537));
											v545 = cge_r(v260, splat(v536 as u32));
											v547 = bsl_r(v545, add_r(v535, v543), v535);
											v548 = v536.wrapping_shl(1u32 as u32);
											if ((v548 < 8u32)) {
												(v535, v536, v537) = (v547, v548, v543);
												continue 'l79;
											} else {
												v552 = fla(cx.fp as u64 + 64256, 8);
												v553 = sub_r(v547, v526);
												v555 = { let v = words1(v553); let l = words1(and_r(v261, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												v556 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v555, v556), v313), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v560 = fla(cx.fp as u64 + 64260, 8);
												v561 = { let v = words1(v547); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												{ let i = words1(iota(0)); stjf_u32(v561, |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v529, v530) = (v526, v543);
												break 'b95;
											}
										}
									} else {
										'b90: {
											if v121 {
												'b98: {
													if v121 {
														if ((0u32 < v262)) {
															(v583, v584) = (0u32, 0u32);
															'l102: loop {
																v587 = v42.wrapping_add((((v583 as u64)).wrapping_mul(4u64)));
																v588 = (((v587 as u64)) as *const u32).read_unaligned();
																(((v587 as u64)) as *mut u32).write_unaligned(v584);
																v590 = v584.wrapping_add(v588);
																if v121 {
																	v603 = v583.wrapping_add(1u32);
																	if v121 {
																		if ((v603 < v262)) {
																			(v583, v584) = (v603, v590);
																			continue 'l102;
																		} else {
																			v592 = v590;
																			break 'b98;
																		}
																	} else {
																		v592 = v590;
																		break 'b98;
																	}
																} else {
																	v592 = v590;
																	break 'b98;
																}
															}
														} else {
															v592 = 0u32;
															break 'b98;
														}
													} else {
														v592 = 0u32;
														break 'b98;
													}
												}
												(((v42.wrapping_add((((v262 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v592);
												break 'b90;
											} else {
												break 'b90;
											}
										}
										v567 = fla(cx.fp as u64 + 64256, 8);
										v571 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v261, 4);
										v572 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(8 * r))));
										{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v571, v572), v313), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v576 = fla(cx.fp as u64 + 64260, 8);
										v580 = (((v42.wrapping_add((((v262 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v580 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										(v529, v530) = (v223, v224);
										break 'b95;
									}
								}
								v532 = fla(cx.fp as u64 + 64256, 8);
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v8, 8);
								(v476, v477, v478, v479) = (v221, v494, v529, v530);
								break 'b55;
							}
						}
					}
				}
				'b72: {
					v480 = fla(cx.fp as u64 + 60416, 8);
					cpy(at((cx.fp as u64 + 60416), iota(0), 8), at((cx.fp as u64 + 65536), iota(0), 8), &v8, 8);
					cpy(at((cx.fp as u64 + 60160), iota(0), 8), at((cx.fp as u64 + 60416), iota(0), 8), &v8, 8);
					v483 = any(&v256);
					if v483 {
						'b76: {
							v611 = ld_u32(((cx.fp as u64 + 59648)) as *const u8, iota(0), 8);
							v612 = add_r(v225, v611);
							v613 = ld_u32(((cx.fp as u64 + 60160)) as *const u8, iota(0), 8);
							v614 = add_r(v226, v613);
							v615 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v616 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v617 = fla(cx.fp as u64 + 55056, 64);
							v618 = ld_u32(((cx.fp as u64 + 55056)) as *const u8, iota(0), 64);
							v619 = (((cx.fp as u64 + 55056).wrapping_add(first(&v256) as u64 * 64)) as *const u32).read_unaligned();
							v620 = fla(cx.fp as u64 + 55060, 64);
							v621 = ld_u32(((cx.fp as u64 + 55060)) as *const u8, iota(0), 64);
							v623 = lda_u32(add64(v616, splat64(16u64 as u64)), v256);
							v625 = cne_r(v623, splat(0u32 as u32));
							v626 = and_r(v256, v625);
							v627 = bic_r(v256, v625);
							v629 = bsl_r(v627, splat(v619 as u32), bsl_r(v626, v621, v227));
							v630 = bsl_r(v256, v629, v228);
							v634 = lda_u32(add64(v615, cat_w(add_r(v630, v247), R([vdupq_n_u32(0); 1]))), v256);
							v635 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v636 = fla(cx.fp as u64 + 55076, 64);
							v637 = ld_u32(((cx.fp as u64 + 55076)) as *const u8, iota(0), 64);
							v638 = mul_r(splat(4u32 as u32), v612);
							sta_u32(add64(v635, cat_w(add_r(v637, v638), R([vdupq_n_u32(0); 1]))), v256, v634);
							v643 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v644 = fla(cx.fp as u64 + 55080, 64);
							v645 = ld_u32(((cx.fp as u64 + 55080)) as *const u8, iota(0), 64);
							v648 = add64(v643, cat_w(add_r(v645, v638), R([vdupq_n_u32(0); 1])));
							v649 = and_r(v256, v310);
							v650 = bic_r(v256, v310);
							v652 = bsl_r(v650, splat(4294967295u32 as u32), bsl_r(v649, splat(1u32 as u32), v229));
							sta_u32(v648, v256, v652);
							v654 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v655 = fla(cx.fp as u64 + 55088, 64);
							v656 = ld_u32(((cx.fp as u64 + 55088)) as *const u8, iota(0), 64);
							sta_u32(add64(v654, cat_w(add_r(v656, v638), R([vdupq_n_u32(0); 1]))), v256, v614);
							v661 = fla(cx.fp as u64 + 48312, 216);
							v662 = ld_u64(((cx.fp as u64 + 48312)) as *const u8, iota(0), 216);
							v664 = lda_u32(add64(v662, splat64(12u64 as u64)), v649);
							v667 = and_r(v309, cne_r(v664, splat(0u32 as u32)));
							v668 = and_r(v256, v667);
							v669 = bic_r(v256, v667);
							v670 = any(&v668);
							if v670 {
								v689 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
								v690 = fla(cx.fp as u64 + 55100, 64);
								v691 = ld_u32(((cx.fp as u64 + 55100)) as *const u8, iota(0), 64);
								sta_u32(add64(v689, cat_w(add_r(v691, mul_r(splat(4u32 as u32), v614)), R([vdupq_n_u32(0); 1]))), v668, v634);
								break 'b76;
							} else {
								break 'b76;
							}
						}
						v699 = any(&v669);
						if v699 {
							v701 = and_r(v669, v310);
							v702 = any(&v701);
							if v702 {
								v705 = fla(cx.fp as u64 + 62464, 216);
								cpy(at((cx.fp as u64 + 62464), iota(0), 216), at((cx.fp as u64 + 48128), iota(0), 216), &v701, 216);
								v707 = fla(cx.fp as u64 + 62648, 216);
								v708 = ld_u64(((cx.fp as u64 + 62648)) as *const u8, iota(0), 216);
								v710 = lda_u32(add64(v708, splat64(0u64 as u64)), v701);
								v711 = bsl_r(v701, v710, v230);
								(v714, v715, v716) = (v701, splat(0u32 as u32), v231);
								'l101: loop {
									v717 = any(&v714);
									if v717 {
										v720 = clt_r(v715, v711);
										v721 = and_r(v714, v720);
										v722 = any(&v721);
										if v722 {
											v726 = (((v192.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
											v728 = bsl_r(v721, splat(((v726 as u32)) as u32), v716);
											v729 = (words1(v715)[first(&v721)] as u32);
											v730 = i78280d0032353430(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v721, v193, v634, splat(v729 as u32));
											v731 = add_r(v728, splat(40u32 as u32));
											v733 = i0d8180343098f7c9(Cx { fp: cx.fp.wrapping_add(64512), ..cx }, v721, splat64(v192 as u64), v731, v614, v729, v730);
											if v722 {
												v737 = bsl_r(v721, add_r(v715, splat(1u32 as u32)), v715);
												(v714, v715, v716) = (v721, v737, v728);
												continue 'l101;
											} else {
												(v673, v674, v675, v676, v677) = (v629, v630, v652, v711, v728);
												break 'b72;
											}
										} else {
											(v673, v674, v675, v676, v677) = (v629, v630, v652, v711, v716);
											break 'b72;
										}
									} else {
										(v673, v674, v675, v676, v677) = (v629, v630, v652, v711, v716);
										break 'b72;
									}
								}
							} else {
								(v673, v674, v675, v676, v677) = (v629, v630, v652, v230, v231);
								break 'b72;
							}
						} else {
							(v673, v674, v675, v676, v677) = (v629, v630, v652, v230, v231);
							break 'b72;
						}
					} else {
						(v673, v674, v675, v676, v677) = (v227, v228, v229, v230, v231);
						break 'b72;
					}
				}
				v678 = fla(cx.fp as u64 + 59652, 8);
				v679 = ld_u32(((cx.fp as u64 + 59652)) as *const u8, iota(0), 8);
				v680 = (((cx.fp as u64 + 59652).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
				v681 = add_r(v225, splat(v680 as u32));
				v682 = fla(cx.fp as u64 + 60164, 8);
				v683 = ld_u32(((cx.fp as u64 + 60164)) as *const u8, iota(0), 8);
				v684 = (((cx.fp as u64 + 60164).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
				v685 = add_r(v226, splat(v684 as u32));
				v686 = v213.wrapping_add(v91);
				if ((v686 < 64u32)) {
					(v213, v214, v215, v216, v217, v218, v219, v220, v221, v222, v223, v224, v225, v226, v227, v228, v229, v230, v231) = (v686, v253, v259, v300, v301, v302, v303, v313, v476, v477, v478, v479, v681, v685, v673, v674, v675, v676, v677);
					continue 'l29;
				} else {
					return;
				}
			}
		}
	}
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i098f00c767462d3d(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v11: i64;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	'b3: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = i473bcbace9c9f4c3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v14 = lda_u32(add64(v12, splat64(4u64 as u64)), v5);
		v16 = ceq_r(v14, splat(0u32 as u32));
		v17 = and_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i3bcacb247f48eeb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, v12, a1);
			(v23, v24) = (v17, v20);
			break 'b3;
		} else {
			(v23, v24) = (v10, splat64(v11 as u64));
			break 'b3;
		}
	}
	'b8: {
		v25 = bic_r(v5, v23);
		v26 = any(&v25);
		if v26 {
			v28 = ief0453d77d9ac769(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, 0u32);
			v29 = i3bcacb247f48eeb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, splat64(v28 as u64), a1);
			v31 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, add64(v12, splat64(8u64 as u64)), a1);
			v33 = lda_u32(add64(v12, splat64(0u64 as u64)), v25);
			v35 = ceq_r(v33, splat(0u32 as u32));
			v36 = and_r(v25, v35);
			v38 = bsl_w(v36, add64(v31, v29), v24);
			v39 = orr_r(v23, v36);
			v40 = bic_r(v25, v39);
			v41 = any(&v40);
			if v41 {
				v47 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v40, add64(v12, splat64(72u64 as u64)), a1);
				v48 = cat_w(v33, R([vdupq_n_u32(0); 1]));
				v52 = add64(v47, and_r(v29, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v48), splat(63))), splat64((1i64 as i64) as u64))));
				v55 = add64(v31, sarv64(v29, and_r(lo::<1, 2>(v48), splat(63))));
				v57 = shlv64(v55, and_r(lo::<1, 2>(cat_w(v33, R([vdupq_n_u32(0); 1]))), splat(63)));
				v61 = bsl_w(v40, orr_r(v57, v52), v38);
				v44 = v61;
				break 'b8;
			} else {
				v44 = v38;
				break 'b8;
			}
		} else {
			v44 = v24;
			break 'b8;
		}
	}
	return v44;
}

/// `order_rank`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09a51b1c25518ec0(cx: Cx) {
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
	id6995bd835d67463(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `xt_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09a80e36369e292b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>) {
	let mut v0: R<1>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	'b3: {
		v0 = k;
		v9 = fla(cx.fp as u64 + 8192, 280);
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a2)[first(&v0)] as u64);
		v21 = eq64(a2, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a3)[first(&v0)] as u64);
		v26 = eq64(a3, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a5)[first(&v0)] as u64);
		v31 = eq64(a5, splat64(v29 as u64));
		v32 = bic_r(v0, v31);
		v33 = orr_r(v28, v32);
		v34 = any(&v33);
		if v34 {
			i5e8bdc134e44fc94(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v0, a0, a1, a2, a3, a4, a5, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			v37 = fla(cx.fp as u64 + 45568, 280);
			cpy(at((cx.fp as u64 + 8192), iota(0), 280), at((cx.fp as u64 + 45568), iota(0), 280), &v0, 280);
			break 'b3;
		} else {
			ibf7bc70efff8024b(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v0, v10, v14, v19, v24, a4, v29, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v41 = fla(cx.fp as u64 + 45568, 280);
			cpy(at((cx.fp as u64 + 8192), iota(0), 280), at((cx.fp as u64 + 45568), iota(0), 280), &v0, 280);
			break 'b3;
		}
	}
	v44 = fla(cx.fp as u64 + 17408, 280);
	cpy(at((cx.fp as u64 + 17408), iota(0), 280), at((cx.fp as u64 + 8192), iota(0), 280), &v0, 280);
	return ;
}

/// `merge_encruns_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09c33839420360d6(cx: Cx) {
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
	i06efc038f942e04c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a15bf55f05272b4(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v13: R<1>;
	let mut v19: i64;
	let mut v23: i64;
	let mut v25: i32;
	let mut v31: u64;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v37: i64;
	let mut v39: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v80: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	'b3: {
		v8 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v19 = 0i64;
		v23 = (((8u32 & ((!3u32)))) as i64);
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v31 = a0.wrapping_add(((((v23.wrapping_add((((v25 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = mul_r(a2, splat(24u32 as u32));
		v34 = add64(splat64(v31 as u64), cat_w(v32, R([vdupq_n_u32(0); 1])));
		v37 = (((16u32 & ((!7u32)))) as i64);
		v39 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v8, v32), 1);
		v45 = add64(v34, cat_w((lo::<1, 2>(add64(splat64(v37 as u64), mul64(sx64(v39), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
		v46 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
		v47 = and_r(a1, splat(4095u32 as u32));
		v49 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v8, v32), 1);
		v51 = ceq_r(v49, splat(1u32 as u32));
		v52 = and_r(v8, v51);
		v53 = any(&v52);
		if v53 {
			v58 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v52, add64(v45, cat_w(mul_r(v46, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
			(v61, v62) = (v52, v58);
			break 'b3;
		} else {
			(v61, v62) = (v13, splat64(v19 as u64));
			break 'b3;
		}
	}
	'b6: {
		v63 = bic_r(v8, v61);
		v64 = any(&v63);
		if v64 {
			v66 = mul_r(splat(2u32 as u32), v46);
			v70 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v63, add64(v45, cat_w(mul_r(v66, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
			v75 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v63, add64(v45, cat_w(mul_r(add_r(v66, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
			v76 = v70;
			v78 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v63, v32), 1);
			v80 = shlv64(v76, and_r(lo::<1, 2>(cat_w(v78, R([vdupq_n_u32(0); 1]))), splat(63)));
			v84 = bsl_w(v63, orr_r(v80, v75), v62);
			v87 = v84;
			break 'b6;
		} else {
			v87 = v62;
			break 'b6;
		}
	}
	return v87;
}

/// `wv_head_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a179e0824528e0c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v79: R<2>;
	let mut v84: R<1>;
	'b4: {
		v0 = k;
		v15 = (l64(a0)[first(&v0)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = (l64(a1)[first(&v0)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v0)] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a3)[first(&v0)] as u64);
		v31 = eq64(a3, splat64(v29 as u64));
		v32 = bic_r(v0, v31);
		v33 = orr_r(v28, v32);
		v34 = (l64(a4)[first(&v0)] as u64);
		v36 = eq64(a4, splat64(v34 as u64));
		v37 = bic_r(v0, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a5)[first(&v0)] as u64);
		v41 = eq64(a5, splat64(v39 as u64));
		v42 = bic_r(v0, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a6)[first(&v0)] as u64);
		v46 = eq64(a6, splat64(v44 as u64));
		v47 = bic_r(v0, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a9)[first(&v0)] as u64);
		v51 = eq64(a9, splat64(v49 as u64));
		v52 = bic_r(v0, v51);
		v53 = orr_r(v48, v52);
		v54 = any(&v53);
		if v54 {
			v59 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
			(v65, v66) = (v0, splat(0u32 as u32));
			'l3: loop {
				v67 = any(&v65);
				if v67 {
					v70 = clt_r(v66, v59);
					v71 = and_r(v65, v70);
					v72 = any(&v71);
					if v72 {
						v77 = add64(a9, mul64(cat_w(v66, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
						v78 = (words1(v66)[first(&v71)] as u32);
						v79 = i4e08d1b324e67c5d(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v71, a0, a1, a2, a3, a4, a5, a6, a7, a8, v78);
						sta_u64(v77, v71, v79);
						if v72 {
							v84 = bsl_r(v71, add_r(v66, splat(1u32 as u32)), v66);
							(v65, v66) = (v71, v84);
							continue 'l3;
						} else {
							v63 = v59;
							break 'b4;
						}
					} else {
						v63 = v59;
						break 'b4;
					}
				} else {
					v63 = v59;
					break 'b4;
				}
			}
		} else {
			v61 = i5e1a32bf7f731b5a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, v19, v24, v29, v34, v39, v44, a7, a8, v49);
			v63 = v61;
			break 'b4;
		}
	}
	return v63;
}

/// `clif_f16_width`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a1cf56700405d1b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: u32;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0)] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v29 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v30 = 4u32.wrapping_mul(a3);
			v32 = and_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((v30 as u32) % 32) as i32))))), splat(15u32 as u32));
			v36 = v32;
			break 'b3;
		} else {
			v34 = ic563ab86ad1ba2d8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, v18, a3);
			v36 = splat(v34 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `merge_places_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a293d8a14a16bdc(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: u64;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v104: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v126: R<2>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v143: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	'b5: {
		v2 = k;
		v14 = (l64(a0)[first(&v2)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v2, v16);
		v18 = (l64(a3)[first(&v2)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = fla(cx.fp as u64 + 7424, 216);
				v26 = fla(cx.fp as u64 + 14336, 216);
				v27 = any(&v17);
				if v27 {
					ia791e621683bb86e(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, a1, a2, false);
					v34 = fla(cx.fp as u64 + 82432, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 82432), iota(0), 216), &v2, 216);
					break 'b6;
				} else {
					i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v14, a1, a2, false);
					v38 = fla(cx.fp as u64 + 82432, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 82432), iota(0), 216), &v2, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
				v42 = fla(cx.fp as u64 + 21248, 64);
				v43 = a1.wrapping_add(4u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v45 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, splat(v44 as u32));
				v46 = fla(cx.fp as u64 + 7636, 216);
				v47 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v48 = fla(cx.fp as u64 + 23296, 64);
				v49 = (l64(v45)[first(&v2)] as u64);
				v51 = eq64(v45, splat64(v49 as u64));
				v52 = bic_r(v2, v51);
				v53 = any(&v52);
				if v53 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v45, v47);
					v56 = fla(cx.fp as u64 + 65536, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 65536), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v49, v47);
					v60 = fla(cx.fp as u64 + 65536, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 65536), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
			v64 = (((v43 as u64)) as *const u32).read_unaligned();
			v65 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, splat(v64 as u32));
			v66 = fla(cx.fp as u64 + 62464, 64);
			cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
			v68 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
			v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v2);
			v72 = cne_r(v70, splat(0u32 as u32));
			v73 = bic_r(v2, v72);
			v74 = any(&v73);
			if v74 {
				'b14: {
					cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v73, 64);
					v77 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
					v79 = lda_u32(add64(v77, splat64(0u64 as u64)), v73);
					v80 = fla(cx.fp as u64 + 25600, 216);
					v81 = (l64(v25)[first(&v73)] as u64);
					v83 = eq64(v25, splat64(v81 as u64));
					v84 = bic_r(v73, v83);
					v85 = any(&v84);
					if v85 {
						icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v25);
						v89 = fla(cx.fp as u64 + 78336, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v73, 216);
						break 'b14;
					} else {
						icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v81);
						v93 = fla(cx.fp as u64 + 78336, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v73, 216);
						break 'b14;
					}
				}
				'b17: {
					v96 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
					v97 = fla(cx.fp as u64 + 32512, 216);
					if v85 {
						icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v25);
						v100 = fla(cx.fp as u64 + 78336, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v73, 216);
						break 'b17;
					} else {
						icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v81);
						v104 = fla(cx.fp as u64 + 78336, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v73, 216);
						break 'b17;
					}
				}
				'b20: {
					v108 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v109 = add_r(v96, v108);
					cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v73, 64);
					v111 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
					v113 = lda_u32(add64(v111, splat64(4u64 as u64)), v73);
					v114 = mul_r(v109, v113);
					v116 = cgt_r(v79, v114);
					v117 = bic_r(v73, v116);
					v118 = bsl_r(v117, v114, v79);
					v119 = fla(cx.fp as u64 + 39424, 216);
					if v85 {
						icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v25);
						v122 = fla(cx.fp as u64 + 78336, 216);
						cpy(at((cx.fp as u64 + 39424), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v73, 216);
						break 'b20;
					} else {
						icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v81);
						v126 = fla(cx.fp as u64 + 78336, 216);
						cpy(at((cx.fp as u64 + 39424), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v73, 216);
						break 'b20;
					}
				}
				'b23: {
					v129 = ld_u32(((cx.fp as u64 + 39424)) as *const u8, iota(0), 216);
					v130 = fla(cx.fp as u64 + 46336, 480);
					v131 = (l64(v65)[first(&v73)] as u64);
					v133 = eq64(v65, splat64(v131 as u64));
					v134 = bic_r(v73, v133);
					v135 = orr_r(v84, v134);
					v136 = any(&v135);
					if v136 {
						i1ded93c931ee16fd(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v25, v65);
						v139 = fla(cx.fp as u64 + 99840, 480);
						cpy(at((cx.fp as u64 + 46336), iota(0), 480), at((cx.fp as u64 + 99840), iota(0), 480), &v73, 480);
						break 'b23;
					} else {
						i73854fd3e995eb4b(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v81, v131);
						v143 = fla(cx.fp as u64 + 99840, 480);
						cpy(at((cx.fp as u64 + 46336), iota(0), 480), at((cx.fp as u64 + 99840), iota(0), 480), &v73, 480);
						break 'b23;
					}
				}
				v147 = ld_u32(((cx.fp as u64 + 46336).wrapping_add(228u64)) as *const u8, iota(0), 480);
				v149 = mul_r(v129, add_r(v147, splat(1u32 as u32)));
				v151 = cgt_r(v118, v149);
				v152 = bic_r(v73, v151);
				v153 = bsl_r(v152, v149, v118);
				v154 = fla(cx.fp as u64 + 7608, 216);
				v155 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 216);
				v156 = iebb2467fc0bafa47(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v155);
				cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v73, 64);
				v158 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
				v160 = lda_u32(add64(v158, splat64(4u64 as u64)), v73);
				v161 = mul_r(v156, v160);
				v163 = cgt_r(v153, v161);
				v164 = bic_r(v73, v163);
				v166 = bsl_r(v73, bsl_r(v164, v161, v153), splat(0u32 as u32));
				v31 = v166;
				break 'b5;
			} else {
				v31 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v29 = id7976817e383be18(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v14, a1, a2, v18, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `wave_head_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a4737b52518fc38(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v14: R<1>;
	let mut v44: u32;
	let mut v60: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v95: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v184: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v218: R<1>;
	let mut v226: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v260: R<1>;
	let mut v268: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v296: R<2>;
	let mut v297: R<1>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: R<2>;
	let mut v302: R<1>;
	let mut v310: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v320: R<1>;
	let mut v321: R<2>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v340: R<2>;
	let mut v341: R<1>;
	let mut v342: R<2>;
	let mut v344: R<1>;
	let mut v352: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v362: R<1>;
	let mut v363: R<2>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v373: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v384: R<2>;
	let mut v386: R<1>;
	let mut v394: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v404: R<1>;
	let mut v405: R<2>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v422: R<2>;
	let mut v423: R<1>;
	let mut v424: R<2>;
	let mut v425: R<1>;
	let mut v426: R<2>;
	let mut v428: R<1>;
	let mut v436: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v446: R<1>;
	let mut v447: R<2>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v466: R<2>;
	let mut v467: R<1>;
	let mut v468: R<2>;
	let mut v470: R<1>;
	v14 = k;
	v44 = 0u32;
	v60 = (l64(a3)[first(&v14)] as u64);
	v62 = eq64(a3, splat64(v60 as u64));
	v63 = bic_r(v14, v62);
	v64 = any(&v63);
	if v64 {
		v66 = (cx.fp as u64 + 7936);
		v67 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v69 = (cx.fp as u64 + 37376);
		{ let f = [(v69 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v67 as u64) as *mut u8, 176); }
		{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v66 as u64) as *mut u8, 176); }
		v72 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, a27);
		v74 = ceq_r(v72, splat(4294967295u32 as u32));
		v75 = and_r(v14, v74);
		v76 = bic_r(v14, v75);
		v77 = any(&v76);
		if v77 {
			'b7: {
				v81 = (words1(v72)[first(&v76)] as u32);
				v82 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v76, a5, a3, v81);
				v84 = lda_u32(add64(a3, splat64(12u64 as u64)), v76);
				v89 = bsl_w(v76, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v72, v84), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v91 = lda_u32(add64(a3, splat64(16u64 as u64)), v76);
				v95 = bsl_w(v76, add64(splat64(a2 as u64), cat_w(mul_r(v72, v91), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v101 = mul64(cat_w(mul_r(v72, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v103 = bsl_w(v76, add64(splat64(a4 as u64), v101), splat64(a4 as u64));
				v105 = bsl_w(v76, add64(splat64(a5 as u64), v101), splat64(a5 as u64));
				v108 = add_r(mul_r(sub_r(splat(a27 as u32), v82), splat(8u32 as u32)), a28);
				v109 = lda_u32(a3, v76);
				v114 = lda_u32(add64(v103, mul64(cat_w(add_r(splat(0u32 as u32), v109), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v76);
				v115 = cge_r(v108, v114);
				v116 = v115;
				v117 = bic_r(v76, v116);
				v118 = any(&v117);
				if v118 {
					v122 = lda_u32(add64(v105, splat64(360u64 as u64)), v117);
					v123 = cne_r(v122, splat(0u32 as u32));
					v124 = v123;
					v125 = bic_r(v117, v124);
					v127 = lda_u32(add64(v105, splat64(364u64 as u64)), v125);
					v130 = bsl_r(v117, orr_r(v123, cne_r(v127, splat(0u32 as u32))), v115);
					v133 = v130;
					break 'b7;
				} else {
					v133 = v115;
					break 'b7;
				}
			}
			v134 = v133;
			v135 = and_r(v76, v134);
			v136 = orr_r(v75, v135);
			v137 = bic_r(v76, v136);
			v138 = any(&v137);
			if v138 {
				'b12: {
					v140 = add64(v95, splat64(20u64 as u64));
					v141 = lda_u32(v140, v137);
					v145 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v141.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v146 = and_r(v137, v145);
					v147 = bic_r(v137, v145);
					v148 = any(&v146);
					if v148 {
						v152 = lda_u32(add64(v89, splat64(20u64 as u64)), v146);
						v153 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v66, v152);
						v155 = lda_u32(add64(v153, splat64(320u64 as u64)), v146);
						v156 = add_r(splat(320u32 as u32), v155);
						v158 = lda_u32(add64(v153, splat64(616u64 as u64)), v146);
						v160 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v156, v158).0[r], vdupq_n_s32(-2))));
						v163 = v160;
						break 'b12;
					} else {
						v163 = splat(v44 as u32);
						break 'b12;
					}
				}
				'b15: {
					v166 = clt_r(v108, bsl_r(v147, splat(0u32 as u32), v163));
					v167 = and_r(v137, v166);
					v168 = any(&v167);
					if v168 {
						v170 = add64(v89, splat64(20u64 as u64));
						v171 = lda_u32(v170, v167);
						v172 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v167, v66, v171);
						v173 = lda_u32(v170, v167);
						v174 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v167, v66, v173);
						v176 = lda_u32(add64(v174, splat64(616u64 as u64)), v167);
						sta_u32(add64(v172, cat_w(add_r(v176, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v167, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v184 = lda_u32(v140, v137);
					v188 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v184.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v189 = and_r(v137, v188);
					v190 = bic_r(v137, v188);
					v191 = any(&v189);
					if v191 {
						v194 = lda_u32(add64(v89, splat64(24u64 as u64)), v189);
						v195 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v189, v66, v194);
						v197 = lda_u32(add64(v195, splat64(320u64 as u64)), v189);
						v198 = add_r(splat(320u32 as u32), v197);
						v200 = lda_u32(add64(v195, splat64(616u64 as u64)), v189);
						v202 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v198, v200).0[r], vdupq_n_s32(-2))));
						v205 = v202;
						break 'b18;
					} else {
						v205 = splat(v44 as u32);
						break 'b18;
					}
				}
				'b21: {
					v208 = clt_r(v108, bsl_r(v190, splat(0u32 as u32), v205));
					v209 = and_r(v137, v208);
					v210 = any(&v209);
					if v210 {
						v212 = add64(v89, splat64(24u64 as u64));
						v213 = lda_u32(v212, v209);
						v214 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v209, v66, v213);
						v215 = lda_u32(v212, v209);
						v216 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v209, v66, v215);
						v218 = lda_u32(add64(v216, splat64(616u64 as u64)), v209);
						sta_u32(add64(v214, cat_w(add_r(v218, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v209, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v226 = lda_u32(v140, v137);
					v230 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v226.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v231 = and_r(v137, v230);
					v232 = bic_r(v137, v230);
					v233 = any(&v231);
					if v233 {
						v236 = lda_u32(add64(v89, splat64(28u64 as u64)), v231);
						v237 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v231, v66, v236);
						v239 = lda_u32(add64(v237, splat64(320u64 as u64)), v231);
						v240 = add_r(splat(320u32 as u32), v239);
						v242 = lda_u32(add64(v237, splat64(616u64 as u64)), v231);
						v244 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v240, v242).0[r], vdupq_n_s32(-2))));
						v247 = v244;
						break 'b24;
					} else {
						v247 = splat(v44 as u32);
						break 'b24;
					}
				}
				'b27: {
					v250 = clt_r(v108, bsl_r(v232, splat(0u32 as u32), v247));
					v251 = and_r(v137, v250);
					v252 = any(&v251);
					if v252 {
						v254 = add64(v89, splat64(28u64 as u64));
						v255 = lda_u32(v254, v251);
						v256 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v251, v66, v255);
						v257 = lda_u32(v254, v251);
						v258 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v251, v66, v257);
						v260 = lda_u32(add64(v258, splat64(616u64 as u64)), v251);
						sta_u32(add64(v256, cat_w(add_r(v260, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v251, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v268 = lda_u32(v140, v137);
					v272 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v268.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v273 = and_r(v137, v272);
					v274 = bic_r(v137, v272);
					v275 = any(&v273);
					if v275 {
						v278 = lda_u32(add64(v89, splat64(32u64 as u64)), v273);
						v279 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v273, v66, v278);
						v281 = lda_u32(add64(v279, splat64(320u64 as u64)), v273);
						v282 = add_r(splat(320u32 as u32), v281);
						v284 = lda_u32(add64(v279, splat64(616u64 as u64)), v273);
						v286 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v282, v284).0[r], vdupq_n_s32(-2))));
						v289 = v286;
						break 'b30;
					} else {
						v289 = splat(v44 as u32);
						break 'b30;
					}
				}
				'b33: {
					v292 = clt_r(v108, bsl_r(v274, splat(0u32 as u32), v289));
					v293 = and_r(v137, v292);
					v294 = any(&v293);
					if v294 {
						v296 = add64(v89, splat64(32u64 as u64));
						v297 = lda_u32(v296, v293);
						v298 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v66, v297);
						v299 = lda_u32(v296, v293);
						v300 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v66, v299);
						v302 = lda_u32(add64(v300, splat64(616u64 as u64)), v293);
						sta_u32(add64(v298, cat_w(add_r(v302, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v293, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v310 = lda_u32(v140, v137);
					v314 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v310.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v315 = and_r(v137, v314);
					v316 = bic_r(v137, v314);
					v317 = any(&v315);
					if v317 {
						v320 = lda_u32(add64(v89, splat64(36u64 as u64)), v315);
						v321 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v315, v66, v320);
						v323 = lda_u32(add64(v321, splat64(320u64 as u64)), v315);
						v324 = add_r(splat(320u32 as u32), v323);
						v326 = lda_u32(add64(v321, splat64(616u64 as u64)), v315);
						v328 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v324, v326).0[r], vdupq_n_s32(-2))));
						v331 = v328;
						break 'b36;
					} else {
						v331 = splat(v44 as u32);
						break 'b36;
					}
				}
				'b39: {
					v334 = clt_r(v108, bsl_r(v316, splat(0u32 as u32), v331));
					v335 = and_r(v137, v334);
					v336 = any(&v335);
					if v336 {
						v338 = add64(v89, splat64(36u64 as u64));
						v339 = lda_u32(v338, v335);
						v340 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v335, v66, v339);
						v341 = lda_u32(v338, v335);
						v342 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v335, v66, v341);
						v344 = lda_u32(add64(v342, splat64(616u64 as u64)), v335);
						sta_u32(add64(v340, cat_w(add_r(v344, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v335, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v352 = lda_u32(v140, v137);
					v356 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v352.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v357 = and_r(v137, v356);
					v358 = bic_r(v137, v356);
					v359 = any(&v357);
					if v359 {
						v362 = lda_u32(add64(v89, splat64(40u64 as u64)), v357);
						v363 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v357, v66, v362);
						v365 = lda_u32(add64(v363, splat64(320u64 as u64)), v357);
						v366 = add_r(splat(320u32 as u32), v365);
						v368 = lda_u32(add64(v363, splat64(616u64 as u64)), v357);
						v370 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v366, v368).0[r], vdupq_n_s32(-2))));
						v373 = v370;
						break 'b42;
					} else {
						v373 = splat(v44 as u32);
						break 'b42;
					}
				}
				'b45: {
					v376 = clt_r(v108, bsl_r(v358, splat(0u32 as u32), v373));
					v377 = and_r(v137, v376);
					v378 = any(&v377);
					if v378 {
						v380 = add64(v89, splat64(40u64 as u64));
						v381 = lda_u32(v380, v377);
						v382 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v377, v66, v381);
						v383 = lda_u32(v380, v377);
						v384 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v377, v66, v383);
						v386 = lda_u32(add64(v384, splat64(616u64 as u64)), v377);
						sta_u32(add64(v382, cat_w(add_r(v386, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v377, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v394 = lda_u32(v140, v137);
					v398 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v394.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v399 = and_r(v137, v398);
					v400 = bic_r(v137, v398);
					v401 = any(&v399);
					if v401 {
						v404 = lda_u32(add64(v89, splat64(44u64 as u64)), v399);
						v405 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v399, v66, v404);
						v407 = lda_u32(add64(v405, splat64(320u64 as u64)), v399);
						v408 = add_r(splat(320u32 as u32), v407);
						v410 = lda_u32(add64(v405, splat64(616u64 as u64)), v399);
						v412 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v408, v410).0[r], vdupq_n_s32(-2))));
						v415 = v412;
						break 'b48;
					} else {
						v415 = splat(v44 as u32);
						break 'b48;
					}
				}
				'b51: {
					v418 = clt_r(v108, bsl_r(v400, splat(0u32 as u32), v415));
					v419 = and_r(v137, v418);
					v420 = any(&v419);
					if v420 {
						v422 = add64(v89, splat64(44u64 as u64));
						v423 = lda_u32(v422, v419);
						v424 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v419, v66, v423);
						v425 = lda_u32(v422, v419);
						v426 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v419, v66, v425);
						v428 = lda_u32(add64(v426, splat64(616u64 as u64)), v419);
						sta_u32(add64(v424, cat_w(add_r(v428, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v419, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v436 = lda_u32(v140, v137);
					v440 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v436.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v441 = and_r(v137, v440);
					v442 = bic_r(v137, v440);
					v443 = any(&v441);
					if v443 {
						v446 = lda_u32(add64(v89, splat64(48u64 as u64)), v441);
						v447 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v441, v66, v446);
						v449 = lda_u32(add64(v447, splat64(320u64 as u64)), v441);
						v450 = add_r(splat(320u32 as u32), v449);
						v452 = lda_u32(add64(v447, splat64(616u64 as u64)), v441);
						v454 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v450, v452).0[r], vdupq_n_s32(-2))));
						v457 = v454;
						break 'b54;
					} else {
						v457 = splat(v44 as u32);
						break 'b54;
					}
				}
				v460 = clt_r(v108, bsl_r(v442, splat(0u32 as u32), v457));
				v461 = and_r(v137, v460);
				v462 = any(&v461);
				if v462 {
					v464 = add64(v89, splat64(48u64 as u64));
					v465 = lda_u32(v464, v461);
					v466 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v461, v66, v465);
					v467 = lda_u32(v464, v461);
					v468 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v461, v66, v467);
					v470 = lda_u32(add64(v468, splat64(616u64 as u64)), v461);
					sta_u32(add64(v466, cat_w(add_r(v470, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v461, splat(0u32 as u32));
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
		ia2e0bbb0de0c06aa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v14, a0, a1, a2, v60, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `cand_id`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a58f49cf08a3b95(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v11: bool;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v29: R<1>;
	let mut v21: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	'b3: {
		v0 = k;
		v5 = 0u32;
		v11 = ((((a1.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v13 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a1 as u64)) as *const u32).read_unaligned();
		if v11 {
			v29 = a2;
			break 'b3;
		} else {
			v21 = v13.wrapping_sub(v15);
			v23 = clt_r(a2, splat(v21 as u32));
			v24 = and_r(v0, v23);
			v25 = add_r(splat(v15 as u32), a2);
			v26 = bic_r(v0, v24);
			v27 = any(&v26);
			if v27 {
				v32 = bsl_r(v26, sub_r(a2, splat(v21 as u32)), a2);
				(v35, v36, v37, v38, v39, v40) = (v26, splat(v17 as u32), v32, splat(v5 as u32), v25, v24);
				'l6: loop {
					'b11: {
						v41 = any(&v35);
						if v41 {
							v46 = cne_r(v36, splat(v18 as u32));
							v49 = and_r(v46, cne_r(v36, splat(4294967295u32 as u32)));
							v50 = and_r(v35, v49);
							v51 = any(&v50);
							if v51 {
								'b14: {
									v54 = fla(cx.fp as u64 + 6912, 80);
									v55 = fla(cx.fp as u64 + 9472, 80);
									i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v50, a0, v36);
									v57 = fla(cx.fp as u64 + 22016, 80);
									cpy(at((cx.fp as u64 + 9472), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v50, 80);
									cpy(at((cx.fp as u64 + 6912), iota(0), 80), at((cx.fp as u64 + 9472), iota(0), 80), &v50, 80);
									v60 = id92c7b386e27ac47(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v50, v54);
									v62 = clt_r(v37, v60);
									v63 = and_r(v50, v62);
									v64 = any(&v63);
									if v64 {
										v67 = i4eeaf5e46843e7bc(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v63, splat64(a0 as u64), v54, v37);
										v69 = clt_r(v67, splat(v15 as u32));
										v70 = and_r(v63, v69);
										v71 = bic_r(v63, v69);
										v73 = bsl_r(v71, splat(4294967295u32 as u32), bsl_r(v70, v67, v38));
										v74 = bsl_r(v63, v73, v39);
										v75 = orr_r(v40, v63);
										(v78, v79, v80) = (v75, v73, v74);
										break 'b14;
									} else {
										(v78, v79, v80) = (v40, v38, v39);
										break 'b14;
									}
								}
								v81 = bic_r(v50, v78);
								v83 = bsl_r(v81, sub_r(v37, v60), v37);
								v84 = fla(cx.fp as u64 + 6964, 80);
								v85 = ld_u32(((cx.fp as u64 + 6964)) as *const u8, iota(0), 80);
								v86 = bsl_r(v81, v85, v36);
								(v35, v36, v37, v38, v39, v40) = (v81, v86, v83, v79, v80, v78);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v43 = bic_r(v26, v40);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v39);
					v29 = v44;
					break 'b3;
				}
			} else {
				v29 = v25;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `wave_gate_gate_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a5ba17c41476b7c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	v6 = k;
	v37 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(add64(v72, splat64(0u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(4u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(8u64 as u64)), v75, splat(0u32 as u32));
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v91 = any(&v87);
					if v91 {
						v96 = lda_u32(add64(a3, splat64(8u64 as u64)), v87);
						v98 = clt_r(v88, v96);
						v99 = and_r(v87, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v106 = mul_r(v88, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v99);
								v117 = cne_r(v116, splat(0u32 as u32));
								v118 = v117;
								v119 = and_r(v99, v118);
								v120 = any(&v119);
								if v120 {
									v124 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v119, v106), 4);
									v125 = cne_r(v124, splat(0u32 as u32));
									v126 = v125;
									v127 = bic_r(v119, v126);
									v129 = ld_u32(base_on(&v127, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v127, v106), 4);
									v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v89);
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 1])), v117);
									(v137, v138) = (v134, v132);
									break 'b17;
								} else {
									(v137, v138) = (v117, v89);
									break 'b17;
								}
							}
							'b20: {
								v139 = v137;
								v140 = and_r(v99, v139);
								v141 = any(&v140);
								if v141 {
									v143 = lda_u32(a3, v140);
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v148 = lda_u32(v147, v140);
									sta_u32(v147, v140, add_r(v148, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v153 = bic_r(v99, v139);
								if v141 {
									v155 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v140, 176);
									v157 = bsl_r(v140, splat(1u32 as u32), v90);
									v160 = v157;
									break 'b23;
								} else {
									v160 = v90;
									break 'b23;
								}
							}
							v161 = bsl_r(v153, splat(0u32 as u32), v160);
							v162 = (l64(v109)[first(&v99)] as u64);
							v163 = (words1(v161)[first(&v99)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
							v165 = bic_r(v99, v57);
							v166 = any(&v165);
							if v166 {
								v169 = bsl_r(v165, add_r(v88, splat(1u32 as u32)), v88);
								(v87, v88, v89, v90) = (v165, v169, v138, v161);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i810b1149cfa344eb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `probe_of_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a7b77b3505e6571(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: R<2>, a5: u32) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 6912, 368);
	v8 = (cx.fp as u64 + 18688);
	i5f2da8883094a88b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
	v10 = (cx.fp as u64 + 60416);
	{ let f = [(v10 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v8 as u64) as *mut u8, 368); }
	cpy(at((cx.fp as u64 + 6912), iota(0), 368), [(v8 as u64); 8], &v0, 368);
	v13 = fla(cx.fp as u64 + 7216, 368);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a5 as u32), |j| (((cx.fp as u64 + 7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 7088, 368);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 7088)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 7208, 368);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 7192, 368);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 7200, 368);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 30720, 368);
	cpy(at((cx.fp as u64 + 30720), iota(0), 368), at((cx.fp as u64 + 6912), iota(0), 368), &v0, 368);
	return ;
}

/// `ch_first2`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a9a59f920572a7a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: i64, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v19: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<1>;
	'b3: {
		v0 = k;
		if ((a1 == 4294967295u32)) {
			v19 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v11 = fla(cx.fp as u64 + 6400, 368);
			v12 = fla(cx.fp as u64 + 18176, 368);
			ibb21ec684afbe7b9(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, a0, a1, 0u32, a2, 1u32, a3);
			v14 = fla(cx.fp as u64 + 61440, 368);
			cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v0, 368);
			cpy(at((cx.fp as u64 + 6400), iota(0), 368), at((cx.fp as u64 + 18176), iota(0), 368), &v0, 368);
			v17 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v11);
			v19 = v17;
			break 'b3;
		}
	}
	return v19;
}

/// `probe_cmp`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a9d0cf23166d823(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v8: u32;
	let mut v14: i32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v52: R<2>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: u32;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v78: R<1>;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v14 = 0i32;
		v16 = (l64(a0)[first(&v1)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = (l64(a1)[first(&v1)] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			(v32, v33, v34, v35, v36, v37) = (v1, splat(0u32 as u32), splat(v8 as u32), splat(v14 as u32), splat(v14 as u32), v6);
			'l3: loop {
				'b9: {
					v38 = any(&v32);
					if v38 {
						v46 = clt_r(v33, a3);
						v47 = and_r(v32, v46);
						v48 = any(&v47);
						if v48 {
							v52 = lda_u64(add64(a0, splat64(280u64 as u64)), v47);
							v58 = bsl_r(v47, and_r((lo::<1, 2>(shrv64(v52, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v33), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v34);
							v59 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v47, a1, a2, v58);
							v60 = (words1(v33)[first(&v47)] as u32);
							v61 = ibaa41308975b1605(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v47, a0, v60);
							v63 = ne64(v59, v61);
							v64 = and_r(v47, v63);
							v66 = lt64s(v59, v61);
							v67 = and_r(v64, v66);
							v68 = bic_r(v64, v66);
							v70 = bsl_r(v68, splat((1i64 as i32) as u32), bsl_r(v67, splat((-1i64 as i32) as u32), v35));
							v71 = bsl_r(v64, v70, v36);
							v72 = orr_r(v37, v64);
							v73 = bic_r(v47, v72);
							v74 = any(&v73);
							if v74 {
								v78 = bsl_r(v73, add_r(v33, splat(1u32 as u32)), v33);
								(v32, v33, v34, v35, v36, v37) = (v73, v78, v58, v70, v71, v72);
								continue 'l3;
							} else {
								(v40, v41) = (v72, v71);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v1, v40);
				v43 = bsl_r(v42, splat((0i64 as i32) as u32), v41);
				v30 = v43;
				break 'b4;
			}
		} else {
			v28 = if2399361b18d2807(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, v20, a2, a3);
			v30 = v28;
			break 'b4;
		}
	}
	return v30;
}

/// `wave_retract_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0aa246c18f6d202e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: u32;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = ib64bd6c0a412a1cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, splat(v150 as u32), v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0aa87c33cb78083c(cx: Cx) {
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
	icc08358ff6576b76(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_of_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0abd3a3e9f6b4494(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u64, a5: u32) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 6912, 368);
	v8 = (cx.fp as u64 + 18688);
	i5f2da8883094a88b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
	v10 = (cx.fp as u64 + 60416);
	{ let f = [(v10 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v8 as u64) as *mut u8, 368); }
	cpy(at((cx.fp as u64 + 6912), iota(0), 368), [(v8 as u64); 8], &v0, 368);
	v13 = fla(cx.fp as u64 + 7216, 368);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a5 as u32), |j| (((cx.fp as u64 + 7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 7088, 368);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 7088)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 7208, 368);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 7192, 368);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a4 as u64), |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 7200, 368);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a4 as u64), |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 30720, 368);
	cpy(at((cx.fp as u64 + 30720), iota(0), 368), at((cx.fp as u64 + 6912), iota(0), 368), &v0, 368);
	return ;
}

