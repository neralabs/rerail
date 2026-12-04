//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_place`'s chunk of every lane.
pub(super) unsafe fn i6622520cb13c3cd1(cx: Cx) {
	let mut v8: R<2>;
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
	let mut v90: R<2>;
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
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: u64;
	let mut v128: u32;
	let mut v129: bool;
	let mut v143: R<2>;
	let mut v140: u32;
	let mut v141: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v144: bool;
	let mut v152: R<2>;
	let mut v148: u32;
	let mut v150: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v167: R<4>;
	let mut v170: R<4>;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v160: u32;
	let mut v154: i32;
	let mut v156: R<2>;
	let mut v183: R<4>;
	let mut v187: R<4>;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v200: u32;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v211: R<2>;
	let mut v213: u32;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v254: R<4>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: u32;
	let mut v263: bool;
	let mut v265: R<4>;
	let mut v270: R<2>;
	let mut v271: u32;
	let mut v272: R<2>;
	let mut v268: R<4>;
	let mut v315: R<2>;
	let mut v316: u32;
	let mut v317: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: u32;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v329: u32;
	let mut v288: R<2>;
	let mut v290: R<4>;
	let mut v293: R<4>;
	let mut v294: R<2>;
	let mut v295: u32;
	let mut v297: R<4>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v308: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v340: R<4>;
	let mut v341: R<2>;
	let mut v442: R<4>;
	let mut v447: R<2>;
	let mut v448: u32;
	let mut v449: R<2>;
	let mut v445: R<4>;
	let mut v485: R<2>;
	let mut v486: u32;
	let mut v487: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v458: R<2>;
	let mut v460: R<2>;
	let mut v461: u32;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v499: u32;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v366: R<2>;
	let mut v367: u32;
	let mut v368: R<2>;
	let mut v465: R<2>;
	let mut v467: R<4>;
	let mut v470: R<4>;
	let mut v471: R<2>;
	let mut v472: u32;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v378: R<2>;
	let mut v379: u32;
	let mut v480: R<4>;
	let mut v483: bool;
	let mut v510: R<4>;
	let mut v511: R<2>;
	let mut v383: R<4>;
	let mut v384: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v391: R<4>;
	let mut v392: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v423: u32;
	let mut v398: R<4>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v407: R<4>;
	let mut v411: u32;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<4>;
	let mut v616: R<4>;
	let mut v617: R<4>;
	let mut v618: R<2>;
	let mut v619: u32;
	let mut v620: R<4>;
	let mut v621: R<2>;
	let mut v623: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v634: R<2>;
	let mut v635: R<4>;
	let mut v636: R<4>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v643: R<4>;
	let mut v644: R<4>;
	let mut v645: R<2>;
	let mut v648: R<4>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v652: R<2>;
	let mut v654: R<4>;
	let mut v655: R<4>;
	let mut v656: R<2>;
	let mut v661: R<4>;
	let mut v662: R<4>;
	let mut v664: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: bool;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v362: R<4>;
	let mut v363: R<4>;
	let mut v414: u32;
	let mut v415: u32;
	let mut v689: R<4>;
	let mut v690: R<4>;
	let mut v691: R<2>;
	let mut v678: R<4>;
	let mut v679: R<2>;
	let mut v680: u32;
	let mut v681: R<2>;
	let mut v682: R<4>;
	let mut v683: R<2>;
	let mut v684: u32;
	let mut v685: R<2>;
	let mut v686: u32;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v524: R<2>;
	let mut v526: R<2>;
	let mut v535: R<2>;
	let mut v536: u32;
	let mut v537: R<2>;
	let mut v418: u64;
	let mut v419: u32;
	let mut v421: u32;
	let mut v699: bool;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v547: R<2>;
	let mut v548: u32;
	let mut v434: u32;
	let mut v701: R<2>;
	let mut v702: bool;
	let mut v552: R<4>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v560: R<4>;
	let mut v561: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v592: u32;
	let mut v567: R<4>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v576: R<4>;
	let mut v580: u32;
	let mut v705: R<4>;
	let mut v707: R<4>;
	let mut v708: R<4>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v532: R<4>;
	let mut v583: u32;
	let mut v584: u32;
	let mut v717: bool;
	let mut v587: u64;
	let mut v588: u32;
	let mut v590: u32;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: bool;
	let mut v603: u32;
	let mut v726: u64;
	let mut v728: R<2>;
	let mut v729: u32;
	let mut v730: R<4>;
	let mut v731: R<2>;
	let mut v733: R<2>;
	let mut v737: R<2>;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 2]);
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v95 = (cx.fp as u64 + 65024);
	{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v93 as u64) as *mut u8, 176); }
	{ let f = [(v93 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v92 as u64) as *mut u8, 176); }
	v98 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v14, v12, v89);
	if ((v98 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v102 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v14, v12, v98);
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
						v154 = (words2(and_r(v152, splat(1)))[first(&v120)] as i32);
						v156 = bsl_r(v120, splat(if ((v154 != 0)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v143 = v156;
						break 'b17;
					}
				}
				'b27: {
					v144 = (words2(v143)[first(&v120)] != 0);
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
				ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v92, v106, v109, false);
				v167 = fla(cx.fp as u64 + 68096, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 68096), iota(0), 216), &v8, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v8, 216);
				v170 = fla(cx.fp as u64 + 43008, 64);
				v171 = v106.wrapping_add(4u64);
				v172 = (((v171 as u64)) as *const u32).read_unaligned();
				v173 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v92, v172);
				v174 = fla(cx.fp as u64 + 29396, 216);
				v175 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v176 = fla(cx.fp as u64 + 45056, 64);
				v178 = splat(if ((v173 == v173)) { u32::MAX } else { 0 });
				v179 = bic_r(v8, v178);
				v180 = any(&v179);
				if v180 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, splat64(v173 as u64), v175);
					v183 = fla(cx.fp as u64 + 51200, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 51200), iota(0), 64), &v8, 64);
					break 'b28;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v173, v175);
					v187 = fla(cx.fp as u64 + 51200, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 51200), iota(0), 64), &v8, 64);
					break 'b28;
				}
			}
			cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v8, 64);
			v191 = (((v171 as u64)) as *const u32).read_unaligned();
			v192 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v92, v191);
			v193 = fla(cx.fp as u64 + 48128, 216);
			cpy(at((cx.fp as u64 + 48128), iota(0), 216), at((cx.fp as u64 + 29184), iota(0), 216), &v8, 216);
			v195 = fla(cx.fp as u64 + 55040, 64);
			cpy(at((cx.fp as u64 + 55040), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v8, 64);
			v197 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
			v198 = fla(cx.fp as u64 + 55068, 64);
			v199 = ld_u32(((cx.fp as u64 + 55068)) as *const u8, iota(0), 64);
			v200 = 4u32.wrapping_mul(v118);
			v204 = lda_u32(add64(v197, cat_w(add_r(v199, splat(v200 as u32)), R([vdupq_n_u32(0); 2]))), R([vdupq_n_u32(u32::MAX); 2]));
			v205 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
			v206 = fla(cx.fp as u64 + 55072, 64);
			v207 = ld_u32(((cx.fp as u64 + 55072)) as *const u8, iota(0), 64);
			v211 = lda_u32(add64(v205, cat_w(add_r(v207, splat(v200 as u32)), R([vdupq_n_u32(0); 2]))), R([vdupq_n_u32(u32::MAX); 2]));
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
					v251 = lda_u32(add64(v244, cat_w(add_r(v246, v247), R([vdupq_n_u32(0); 2]))), v242);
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
						{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
						(v270, v271, v272) = (v259, 1u32, v216);
						'l32: loop {
							v273 = { let v = words2(v270); let l = words2(splat(v271 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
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
								v288 = { let v = words2(v283); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								{ let v: R<2> = v288; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
								v290 = fla(cx.fp as u64 + 64256, 8);
								{ let i = words2(iota(0)); stjf_u32(sub_r(v283, v259), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v293 = fla(cx.fp as u64 + 64260, 8);
								v294 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
								v295 = (((cx.fp as u64 + 64512).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words2(iota(0)); stjf_u32(splat(v295 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
							v318 = { let v = words2(v315); let l = words2(splat(v316 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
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
									{ let v: R<2> = v328; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
									v335 = ceq_r(v260, splat(7u32 as u32));
									v336 = any(&v335);
									if v336 {
										v340 = add64(splat64(v42 as u64), mul64(cat_w(v261, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v341 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
										{ let i = words2(v261); stj_u32(v335, v341, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
											v369 = { let v = words2(v366); let l = words2(splat(v367 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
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
												v386 = { let v = words2(v384); let l = words2(and_r(v261, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												v387 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v386, v387), v259), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v391 = fla(cx.fp as u64 + 64260, 8);
												v392 = { let v = words2(v378); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												{ let i = words2(iota(0)); stjf_u32(v392, |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
										v403 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
										{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v402, v403), v259), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v407 = fla(cx.fp as u64 + 64260, 8);
										v411 = (((v42.wrapping_add((((v262 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v411 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
						{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
						(v447, v448, v449) = (v313, 1u32, v221);
						'l44: loop {
							v450 = { let v = words2(v447); let l = words2(splat(v448 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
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
								v465 = { let v = words2(v460); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								{ let v: R<2> = v465; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
								v467 = fla(cx.fp as u64 + 64256, 8);
								{ let i = words2(iota(0)); stjf_u32(sub_r(v460, v313), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v470 = fla(cx.fp as u64 + 64260, 8);
								v471 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
								v472 = (((cx.fp as u64 + 64512).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words2(iota(0)); stjf_u32(splat(v472 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v8, 8);
								(v476, v477, v478, v479) = (v456, v222, v223, v224);
								break 'b55;
							}
						}
					} else {
						v445 = fla(cx.fp as u64 + 64512, 4);
						(v485, v486, v487) = (v313, 1u32, v222);
						'l45: loop {
							v488 = { let v = words2(v485); let l = words2(splat(v486 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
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
									{ let v: R<2> = v498; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
									v505 = ceq_r(v260, splat(7u32 as u32));
									v506 = any(&v505);
									if v506 {
										v510 = add64(splat64(v42 as u64), mul64(cat_w(v261, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v511 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
										{ let i = words2(v261); stj_u32(v505, v511, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
											v538 = { let v = words2(v535); let l = words2(splat(v536 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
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
												v555 = { let v = words2(v553); let l = words2(and_r(v261, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												v556 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v555, v556), v313), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v560 = fla(cx.fp as u64 + 64260, 8);
												v561 = { let v = words2(v547); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												{ let i = words2(iota(0)); stjf_u32(v561, |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
										v572 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
										{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v571, v572), v313), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v576 = fla(cx.fp as u64 + 64260, 8);
										v580 = (((v42.wrapping_add((((v262 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v580 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
							v634 = lda_u32(add64(v615, cat_w(add_r(v630, v247), R([vdupq_n_u32(0); 2]))), v256);
							v635 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v636 = fla(cx.fp as u64 + 55076, 64);
							v637 = ld_u32(((cx.fp as u64 + 55076)) as *const u8, iota(0), 64);
							v638 = mul_r(splat(4u32 as u32), v612);
							sta_u32(add64(v635, cat_w(add_r(v637, v638), R([vdupq_n_u32(0); 2]))), v256, v634);
							v643 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v644 = fla(cx.fp as u64 + 55080, 64);
							v645 = ld_u32(((cx.fp as u64 + 55080)) as *const u8, iota(0), 64);
							v648 = add64(v643, cat_w(add_r(v645, v638), R([vdupq_n_u32(0); 2])));
							v649 = and_r(v256, v310);
							v650 = bic_r(v256, v310);
							v652 = bsl_r(v650, splat(4294967295u32 as u32), bsl_r(v649, splat(1u32 as u32), v229));
							sta_u32(v648, v256, v652);
							v654 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v655 = fla(cx.fp as u64 + 55088, 64);
							v656 = ld_u32(((cx.fp as u64 + 55088)) as *const u8, iota(0), 64);
							sta_u32(add64(v654, cat_w(add_r(v656, v638), R([vdupq_n_u32(0); 2]))), v256, v614);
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
								sta_u32(add64(v689, cat_w(add_r(v691, mul_r(splat(4u32 as u32), v614)), R([vdupq_n_u32(0); 2]))), v668, v634);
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
											v729 = (words2(v715)[first(&v721)] as u32);
											v730 = ice3e2252cffdc5ee(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v721, v193, v634, splat(v729 as u32));
											v731 = add_r(v728, splat(40u32 as u32));
											v733 = i6586bd1b54651b82(Cx { fp: cx.fp.wrapping_add(64512), ..cx }, v721, splat64(v192 as u64), v731, v614, v729, v730);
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

/// `merge_enckeys_inner`, called.
pub(super) unsafe fn i662a5d65df882fcf(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v78: R<4>;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: R<4>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: u64;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v146: R<4>;
	let mut v150: R<4>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v178: R<4>;
	let mut v182: R<4>;
	let mut v186: R<4>;
	let mut v187: u64;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: u64;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: u64;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v205: R<4>;
	let mut v209: R<4>;
	v6 = k;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 73728);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v6, v57);
		v59 = bic_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words2(v55)[first(&v59)] as u32);
				v65 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(8u32 as u32)), a28);
				v92 = lda_u32(a3, v59);
				v97 = lda_u32(add64(v86, mul64(cat_w(add_r(splat(0u32 as u32), v92), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v59);
				v98 = cge_r(v91, v97);
				v99 = v98;
				v100 = bic_r(v59, v99);
				v101 = any(&v100);
				if v101 {
					v105 = lda_u32(add64(v88, splat64(360u64 as u64)), v100);
					v106 = cne_r(v105, splat(0u32 as u32));
					v107 = v106;
					v108 = bic_r(v100, v107);
					v110 = lda_u32(add64(v88, splat64(364u64 as u64)), v108);
					v113 = bsl_r(v100, orr_r(v106, cne_r(v110, splat(0u32 as u32))), v98);
					v116 = v113;
					break 'b7;
				} else {
					v116 = v98;
					break 'b7;
				}
			}
			v117 = v116;
			v118 = and_r(v59, v117);
			v119 = orr_r(v58, v118);
			v120 = bic_r(v59, v119);
			v121 = any(&v120);
			if v121 {
				'b12: {
					v123 = fla(cx.fp as u64 + 19968, 216);
					v124 = fla(cx.fp as u64 + 26880, 216);
					v125 = (l64(v72)[first(&v120)] as u64);
					v126 = (l64(v78)[first(&v120)] as u64);
					ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v49, v125, v126, false);
					v128 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v120, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v120, 216);
					v131 = fla(cx.fp as u64 + 33792, 64);
					v132 = add64(v72, splat64(4u64 as u64));
					v133 = lda_u32(v132, v120);
					v134 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v49, v133);
					v135 = fla(cx.fp as u64 + 20180, 216);
					v136 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v137 = fla(cx.fp as u64 + 35840, 64);
					v138 = (l64(v134)[first(&v120)] as u64);
					v140 = eq64(v134, splat64(v138 as u64));
					v141 = bic_r(v120, v140);
					v142 = any(&v141);
					if v142 {
						ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v134, v136);
						v146 = fla(cx.fp as u64 + 59904, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v120, 64);
						break 'b12;
					} else {
						i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v138, v136);
						v150 = fla(cx.fp as u64 + 59904, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v120, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v120, 64);
					v154 = lda_u32(v132, v120);
					v155 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v49, v154);
					v156 = fla(cx.fp as u64 + 38144, 104);
					v158 = lda_u32(add64(v72, splat64(8u64 as u64)), v120);
					v159 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v49, v158);
					v160 = fla(cx.fp as u64 + 56832, 64);
					cpy(at((cx.fp as u64 + 56832), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v120, 64);
					v162 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 64);
					v164 = lda_u32(add64(v162, splat64(4u64 as u64)), v120);
					v165 = fla(cx.fp as u64 + 41472, 104);
					v166 = (l64(v159)[first(&v120)] as u64);
					v168 = eq64(v159, splat64(v166 as u64));
					v169 = bic_r(v120, v168);
					v170 = (l64(v123)[first(&v120)] as u64);
					v172 = eq64(v123, splat64(v170 as u64));
					v173 = bic_r(v120, v172);
					v174 = orr_r(v169, v173);
					v175 = any(&v174);
					if v175 {
						i8e00af3957d9e6cb(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v159, v123, v164);
						v178 = fla(cx.fp as u64 + 82944, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v120, 104);
						break 'b15;
					} else {
						ic0b26129d5253967(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v166, v170, v164);
						v182 = fla(cx.fp as u64 + 82944, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v120, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v120, 104);
					v186 = fla(cx.fp as u64 + 44800, 360);
					v187 = (l64(v131)[first(&v120)] as u64);
					v189 = eq64(v131, splat64(v187 as u64));
					v190 = bic_r(v120, v189);
					v191 = orr_r(v173, v190);
					v192 = (l64(v155)[first(&v120)] as u64);
					v194 = eq64(v155, splat64(v192 as u64));
					v195 = bic_r(v120, v194);
					v196 = orr_r(v191, v195);
					v197 = (l64(v156)[first(&v120)] as u64);
					v199 = eq64(v156, splat64(v197 as u64));
					v200 = bic_r(v120, v199);
					v201 = orr_r(v196, v200);
					v202 = any(&v201);
					if v202 {
						i31a07c89d030b6c1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v123, v131, v155, v156);
						v205 = fla(cx.fp as u64 + 89088, 360);
						cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v120, 360);
						break 'b18;
					} else {
						id6fb7d4026ccd2f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v170, v187, v192, v197);
						v209 = fla(cx.fp as u64 + 89088, 360);
						cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v120, 360);
						break 'b18;
					}
				}
				ia5587ec39c0565a7(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v186, v91);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		icda51f406ab919ae(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `po_walk`, called.
pub(super) unsafe fn i66456ca2dda781c3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: bool, a8: u64) -> R<2> {
	let mut v7: R<2>;
	let mut v18: u32;
	let mut v20: u64;
	let mut v25: R<2>;
	let mut v36: bool;
	let mut v37: i32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v51: u64;
	let mut v49: u64;
	let mut v55: u32;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v61: u32;
	let mut v67: bool;
	let mut v101: bool;
	let mut v69: u32;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v126: bool;
	let mut v708: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v147: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v717: u32;
	let mut v718: R<2>;
	let mut v715: R<2>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v289: R<2>;
	let mut v290: R<4>;
	let mut v291: R<2>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<4>;
	let mut v298: R<4>;
	let mut v299: R<4>;
	let mut v300: R<4>;
	let mut v301: R<2>;
	let mut v302: R<4>;
	let mut v303: R<4>;
	let mut v304: R<4>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<4>;
	let mut v719: u64;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: bool;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v310: R<4>;
	let mut v312: R<4>;
	let mut v314: R<4>;
	let mut v316: R<4>;
	let mut v318: R<4>;
	let mut v320: R<4>;
	let mut v322: R<4>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v308: R<2>;
	let mut v729: u32;
	let mut v730: R<2>;
	let mut v732: R<4>;
	let mut v736: R<2>;
	let mut v739: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v279: R<2>;
	let mut v329: bool;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v196: R<4>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v331: R<2>;
	let mut v741: u32;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<4>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v386: R<4>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v233: R<4>;
	let mut v235: R<4>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v243: R<4>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v354: R<2>;
	let mut v387: bool;
	let mut v244: R<4>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v398: R<4>;
	let mut v399: R<4>;
	let mut v246: u32;
	let mut v247: R<2>;
	let mut v249: R<4>;
	let mut v250: R<4>;
	let mut v251: R<2>;
	let mut v254: u32;
	let mut v256: R<2>;
	let mut v258: R<4>;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<4>;
	let mut v268: R<2>;
	let mut v272: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: u32;
	let mut v414: R<2>;
	let mut v417: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: bool;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v275: R<4>;
	let mut v276: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v437: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: bool;
	let mut v371: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v632: R<4>;
	let mut v633: R<4>;
	let mut v634: R<4>;
	let mut v635: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v642: R<4>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: bool;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: bool;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<4>;
	let mut v456: R<4>;
	let mut v457: R<4>;
	let mut v458: R<4>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v653: R<4>;
	let mut v655: R<4>;
	let mut v657: R<4>;
	let mut v658: R<4>;
	let mut v661: R<4>;
	let mut v662: R<4>;
	let mut v663: R<4>;
	let mut v462: R<2>;
	let mut v464: R<2>;
	let mut v467: R<2>;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v664: R<4>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: bool;
	let mut v614: R<2>;
	let mut v666: u32;
	let mut v667: R<2>;
	let mut v669: R<4>;
	let mut v670: R<2>;
	let mut v673: u32;
	let mut v675: R<2>;
	let mut v677: R<4>;
	let mut v678: R<4>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<4>;
	let mut v686: R<2>;
	let mut v688: u32;
	let mut v689: R<2>;
	let mut v691: R<4>;
	let mut v696: R<2>;
	let mut v475: R<4>;
	let mut v476: R<4>;
	let mut v478: R<4>;
	let mut v481: R<4>;
	let mut v482: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v698: R<4>;
	let mut v700: R<4>;
	let mut v702: R<4>;
	let mut v704: R<2>;
	let mut v493: R<4>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: bool;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: bool;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<4>;
	let mut v516: R<4>;
	let mut v517: R<4>;
	let mut v518: R<4>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v531: R<2>;
	let mut v532: R<4>;
	let mut v533: R<4>;
	let mut v534: R<4>;
	let mut v535: R<4>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: bool;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v545: R<2>;
	let mut v546: R<4>;
	let mut v547: R<4>;
	let mut v548: R<4>;
	let mut v549: R<4>;
	let mut v536: R<2>;
	let mut v590: R<2>;
	let mut v591: R<4>;
	let mut v593: R<4>;
	let mut v594: R<4>;
	let mut v596: R<4>;
	let mut v597: R<4>;
	let mut v599: R<4>;
	let mut v600: R<4>;
	let mut v602: R<4>;
	let mut v603: R<4>;
	let mut v605: R<4>;
	let mut v606: R<2>;
	let mut v608: R<2>;
	let mut v610: R<2>;
	let mut v553: R<4>;
	let mut v555: R<4>;
	let mut v556: R<4>;
	let mut v557: R<4>;
	let mut v558: R<4>;
	let mut v559: R<4>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v565: R<4>;
	let mut v566: R<4>;
	let mut v568: R<4>;
	let mut v569: R<4>;
	let mut v570: R<4>;
	let mut v571: R<4>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v577: R<4>;
	let mut v578: R<4>;
	let mut v580: R<2>;
	let mut v583: R<2>;
	let mut v584: R<4>;
	let mut v585: R<4>;
	let mut v586: R<4>;
	let mut v587: R<4>;
	let mut v551: R<2>;
	let mut v588: R<2>;
	'b3: {
		v7 = k;
		v18 = 0u32;
		v20 = 0u64;
		v25 = R([vdupq_n_u32(0); 2]);
		v36 = false;
		v37 = 0i32;
		v39 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if ((v41 == 64u32)) {
			v51 = 18446744073709551615u64;
			break 'b3;
		} else {
			v49 = 1u64.wrapping_shl(((v41 as u64)) as u32).wrapping_sub(1u64);
			v51 = v49;
			break 'b3;
		}
	}
	'b7: {
		if a7 {
			v55 = 0u32;
			'l6: loop {
				(((a6.wrapping_add(((v39.wrapping_add(88u32).wrapping_add(v55) as u64))) as u64)) as *mut u8).write_unaligned(0u8);
				v61 = v39.wrapping_add(152u32);
				(((a6.wrapping_add(((v61.wrapping_add(4u32.wrapping_mul(v55)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v67 = any(&v7);
				if v67 {
					v69 = v55.wrapping_add(1u32);
					if v67 {
						if ((v69 < 64u32)) {
							v55 = v69;
							continue 'l6;
						} else {
							(v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100) = (v7, a2, v25, splat(if v36 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(v18 as u32), splat(v18 as u32), splat(v37 as u32), splat(v37 as u32), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(0u32 as u32), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(v18 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b7;
						}
					} else {
						(v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100) = (v7, a2, v25, splat(if v36 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(v18 as u32), splat(v18 as u32), splat(v37 as u32), splat(v37 as u32), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(0u32 as u32), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(v18 as u32), splat(0u32 as u32), splat64(0u64 as u64));
						break 'b7;
					}
				} else {
					(v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100) = (v7, a2, v25, splat(if v36 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(v18 as u32), splat(v18 as u32), splat(v37 as u32), splat(v37 as u32), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(0u32 as u32), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(v18 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b7;
				}
			}
		} else {
			(v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100) = (v7, a2, v25, splat(if v36 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(v18 as u32), splat(v18 as u32), splat(v37 as u32), splat(v37 as u32), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(0u32 as u32), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(v18 as u32), splat(0u32 as u32), splat64(0u64 as u64));
			break 'b7;
		}
	}
	'l7: loop {
		'b16: {
			v101 = any(&v77);
			if v101 {
				v107 = ne64(v78, splat64(v51 as u64));
				v108 = and_r(v77, v107);
				v109 = any(&v108);
				if v109 {
					(v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125) = (v108, splat(0u32 as u32), v78, v79, v80, v81, v82, v83, v84, v85, v86, splat(if false { u32::MAX } else { 0 }));
					'l19: loop {
						'b29: {
							v126 = any(&v114);
							if v126 {
								v142 = clt_r(v115, splat(v41 as u32));
								v143 = and_r(v114, v142);
								v144 = any(&v143);
								if v144 {
									'b40: {
										v147 = cat_w(v115, R([vdupq_n_u32(0); 2]));
										v151 = ne64(and_r(shrv64(v116, and_r(lo::<2, 4>(v147), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
										v152 = and_r(v143, v151);
										v153 = bic_r(v143, v152);
										v154 = bic_r(v153, v117);
										v155 = any(&v154);
										if v155 {
											'b46: {
												v158 = fla(cx.fp as u64 + 13056, 4);
												v159 = i1ca1b02693fdaf28(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v154, splat64(a0 as u64), splat64(a1 as u64), v115, v116, v158);
												v160 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 13056)) as *const u32).add(4 * r))));
												v161 = ceq_r(v160, splat(0u32 as u32));
												v162 = v161;
												v163 = bic_r(v154, v162);
												v164 = any(&v163);
												if v164 {
													v180 = i361a6bbf9309eb03(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v163, a0, a1, v115, v116);
													v182 = bsl_r(v163, ceq_r(v180, R([vdupq_n_u32(0); 2])), v161);
													v185 = v182;
													break 'b46;
												} else {
													v185 = v161;
													break 'b46;
												}
											}
											v186 = v185;
											v187 = and_r(v154, v186);
											v188 = orr_r(v152, v187);
											v189 = bic_r(v154, v188);
											v190 = bic_r(v189, v117);
											v191 = any(&v190);
											if v191 {
												v193 = fla(cx.fp as u64 + 13312, 48);
												v194 = fla(cx.fp as u64 + 14848, 48);
												iad0e1d58b0d6ca4d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v190, a0, a1, v115, v116);
												v196 = fla(cx.fp as u64 + 34304, 48);
												cpy(at((cx.fp as u64 + 14848), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v190, 48);
												cpy(at((cx.fp as u64 + 13312), iota(0), 48), at((cx.fp as u64 + 14848), iota(0), 48), &v190, 48);
												v199 = fla(cx.fp as u64 + 13356, 48);
												v200 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
												v202 = ceq_r(v200, splat(0u32 as u32));
												v203 = and_r(v190, v202);
												v204 = bsl_r(v203, splat(if false { u32::MAX } else { 0 }), v118);
												v205 = orr_r(v117, v203);
												v206 = bic_r(v190, v188);
												v207 = bic_r(v206, v205);
												v208 = any(&v207);
												if v208 {
													'b71: {
														v211 = ib9460a7fe8cb13d3(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v207, v193, v119, v120);
														v212 = bsl_w(v207, v211, v119);
														v213 = fla(cx.fp as u64 + 13320, 48);
														v214 = ld_u64(((cx.fp as u64 + 13320)) as *const u8, iota(0), 48);
														v215 = ge64(splat64(4294967295u64 as u64), v120);
														v218 = and_r(v215, ge64(splat64(4294967295u64 as u64), v214));
														v219 = and_r(v207, v218);
														v222 = bsl_w(v219, shr64(mul64(v120, v214), (16u64 as u32) % 64), v121);
														v223 = bic_r(v207, v188);
														v224 = bic_r(v223, v219);
														v225 = any(&v224);
														if v225 {
															v229 = ge64(v120, v214);
															v230 = and_r(v224, v229);
															v231 = bic_r(v224, v229);
															v233 = bsl_w(v231, v214, bsl_w(v230, v120, v122));
															v235 = bsl_w(v231, v120, bsl_w(v230, v214, v123));
															v237 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v224, shr64(v233, (16u64 as u32) % 64), v235);
															v238 = bsl_w(v224, v237, v222);
															(v241, v242, v243) = (v238, v233, v235);
															break 'b71;
														} else {
															(v241, v242, v243) = (v222, v122, v123);
															break 'b71;
														}
													}
													'b82: {
														v244 = bsl_w(v207, v241, v120);
														if a7 {
															v246 = v39.wrapping_add(88u32);
															v247 = add_r(splat(v246 as u32), v115);
															v249 = add64(splat64(a6 as u64), cat_w(v247, R([vdupq_n_u32(0); 2])));
															v250 = fla(cx.fp as u64 + 13352, 48);
															v251 = ld_u32(((cx.fp as u64 + 13352)) as *const u8, iota(0), 48);
															{ let i = words2(v247); stj_u8(v207, and_r(v251, splat(0xff)), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v254 = v39.wrapping_add(152u32);
															v256 = add_r(splat(v254 as u32), mul_r(splat(4u32 as u32), v115));
															v258 = add64(splat64(a6 as u64), cat_w(v256, R([vdupq_n_u32(0); 2])));
															v259 = fla(cx.fp as u64 + 13336, 48);
															v260 = ld_u64(((cx.fp as u64 + 13336)) as *const u8, iota(0), 48);
															v262 = lt64(splat64(4294967295u64 as u64), v260);
															v263 = and_r(v207, v262);
															v264 = bic_r(v207, v262);
															v265 = bsl_r(v263, splat(4294967295u32 as u32), v124);
															v266 = ld_u64(((cx.fp as u64 + 13336)) as *const u8, iota(0), 48);
															v268 = bsl_r(v264, (lo::<2, 4>(v266)), v265);
															{ let i = words2(v256); stj_u32(v207, v268, |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v272 = v268;
															break 'b82;
														} else {
															v272 = v124;
															break 'b82;
														}
													}
													v275 = bsl_w(v207, orr_r(v116, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v147), splat(63)))), v116);
													v276 = bsl_r(v207, splat(if true { u32::MAX } else { 0 }), v125);
													(v167, v168, v169, v170, v171, v172, v173, v174, v175, v176) = (v205, v275, v204, v212, v244, v241, v242, v243, v272, v276);
													break 'b40;
												} else {
													(v167, v168, v169, v170, v171, v172, v173, v174, v175, v176) = (v205, v116, v204, v119, v120, v121, v122, v123, v124, v125);
													break 'b40;
												}
											} else {
												(v167, v168, v169, v170, v171, v172, v173, v174, v175, v176) = (v117, v116, v118, v119, v120, v121, v122, v123, v124, v125);
												break 'b40;
											}
										} else {
											(v167, v168, v169, v170, v171, v172, v173, v174, v175, v176) = (v117, v116, v118, v119, v120, v121, v122, v123, v124, v125);
											break 'b40;
										}
									}
									v177 = bic_r(v143, v167);
									v178 = any(&v177);
									if v178 {
										v279 = bsl_r(v177, add_r(v115, splat(1u32 as u32)), v115);
										(v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125) = (v177, v279, v168, v167, v169, v170, v171, v172, v173, v174, v175, v176);
										continue 'l19;
									} else {
										(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (v167, v176, v168, v169, v170, v171, v172, v173, v174, v175);
										break 'b29;
									}
								} else {
									(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (v117, v125, v116, v118, v119, v120, v121, v122, v123, v124);
									break 'b29;
								}
							} else {
								(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (v117, v125, v116, v118, v119, v120, v121, v122, v123, v124);
								break 'b29;
							}
						}
						'b43: {
							v138 = bic_r(v108, v128);
							v139 = any(&v138);
							if v139 {
								v282 = v129;
								v283 = and_r(v138, v282);
								v284 = bic_r(v138, v283);
								v285 = bic_r(v284, v128);
								v286 = any(&v285);
								if v286 {
									v310 = fla(cx.fp as u64 + 13056, 48);
									{ let i = words2(iota(0)); stj_u64(v285, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v312 = fla(cx.fp as u64 + 13064, 48);
									{ let i = words2(iota(0)); stj_u64(v285, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v314 = fla(cx.fp as u64 + 13072, 48);
									{ let i = words2(iota(0)); stj_u64(v285, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v316 = fla(cx.fp as u64 + 13080, 48);
									{ let i = words2(iota(0)); stj_u64(v285, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v318 = fla(cx.fp as u64 + 13088, 48);
									{ let i = words2(iota(0)); stj_u64(v285, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v320 = fla(cx.fp as u64 + 13096, 48);
									{ let i = words2(iota(0)); stj_u32(v285, splat(0u32 as u32), |j| (((cx.fp as u64 + 13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v322 = fla(cx.fp as u64 + 13100, 48);
									{ let i = words2(iota(0)); stj_u32(v285, splat(0u32 as u32), |j| (((cx.fp as u64 + 13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									(v326, v327, v328) = (v285, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
									'l49: loop {
										'b61: {
											v329 = any(&v326);
											if v329 {
												v333 = clt_r(v327, splat(v41 as u32));
												v336 = and_r(v333, ceq_r(v328, R([vdupq_n_u32(0); 2])));
												v337 = and_r(v326, v336);
												v338 = any(&v337);
												if v338 {
													'b72: {
														v344 = eq64(and_r(shrv64(v130, and_r(lo::<2, 4>(cat_w(v327, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
														v345 = v344;
														v346 = and_r(v337, v345);
														v347 = any(&v346);
														if v347 {
															v350 = i1c39a3355055effe(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v346, a0, a1, v327);
															v351 = bsl_r(v346, v350, v344);
															v354 = v351;
															break 'b72;
														} else {
															v354 = v344;
															break 'b72;
														}
													}
													'b83: {
														v355 = v354;
														v356 = and_r(v337, v355);
														v357 = any(&v356);
														if v357 {
															v359 = i361a6bbf9309eb03(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v356, a0, a1, v327, v130);
															v360 = bsl_r(v356, v359, v354);
															v363 = v360;
															break 'b83;
														} else {
															v363 = v354;
															break 'b83;
														}
													}
													v364 = v363;
													v365 = and_r(v337, v364);
													v366 = bsl_r(v365, splat(if true { u32::MAX } else { 0 }), v328);
													v367 = bic_r(v337, v128);
													v368 = any(&v367);
													if v368 {
														v371 = bsl_r(v367, add_r(v327, splat(1u32 as u32)), v327);
														(v326, v327, v328) = (v367, v371, v366);
														continue 'l49;
													} else {
														v331 = v366;
														break 'b61;
													}
												} else {
													v331 = v328;
													break 'b61;
												}
											} else {
												v331 = v328;
												break 'b61;
											}
										}
										(v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386) = (v285, splat(0u32 as u32), v87, v128, v131, splat(4294967295u32 as u32), v88, v89, splat(if false { u32::MAX } else { 0 }), v90, v91, v92, v93);
										'l68: loop {
											'b81: {
												v387 = any(&v374);
												if v387 {
													v404 = clt_r(v375, splat(64u32 as u32));
													v405 = and_r(v374, v404);
													v406 = any(&v405);
													if v406 {
														'b90: {
															v410 = ceq_r(a3, splat(2u32 as u32));
															v411 = and_r(v405, v410);
															v412 = bic_r(v405, v410);
															v413 = v39.wrapping_add(24u32);
															v414 = add_r(splat(v413 as u32), v375);
															v417 = ld_u8(base_on(&v411, 0u64.wrapping_add((v43 as u64))), ix_on(v411, v414), 1);
															v420 = bsl_r(v412, v375, bsl_r(v411, v417, v376));
															v421 = cge_r(v420, splat(v41 as u32));
															v426 = orr_r(v421, ne64(and_r(shrv64(v130, and_r(lo::<2, 4>(cat_w(v420, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
															v427 = v426;
															v428 = bic_r(v405, v427);
															v429 = any(&v428);
															if v429 {
																v432 = i1c39a3355055effe(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v428, a0, a1, v420);
																v434 = bsl_r(v428, ceq_r(v432, R([vdupq_n_u32(0); 2])), v426);
																v437 = v434;
																break 'b90;
															} else {
																v437 = v426;
																break 'b90;
															}
														}
														'b99: {
															v438 = v437;
															v439 = and_r(v405, v438);
															v440 = bic_r(v405, v439);
															v441 = bic_r(v440, v377);
															v442 = any(&v441);
															if v442 {
																'b101: {
																	v444 = v331;
																	v445 = and_r(v441, v444);
																	v446 = any(&v445);
																	if v446 {
																		v462 = i361a6bbf9309eb03(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v445, a0, a1, v420, v130);
																		v464 = bsl_r(v445, ceq_r(v462, R([vdupq_n_u32(0); 2])), v331);
																		v467 = v464;
																		break 'b101;
																	} else {
																		v467 = v331;
																		break 'b101;
																	}
																}
																v468 = v467;
																v469 = and_r(v441, v468);
																v470 = orr_r(v439, v469);
																v471 = bic_r(v441, v470);
																v472 = bic_r(v471, v377);
																v473 = any(&v472);
																if v473 {
																	v475 = fla(cx.fp as u64 + 15616, 48);
																	v476 = fla(cx.fp as u64 + 17152, 48);
																	iad0e1d58b0d6ca4d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v472, a0, a1, v420, v130);
																	v478 = fla(cx.fp as u64 + 34304, 48);
																	cpy(at((cx.fp as u64 + 17152), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v472, 48);
																	cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 17152), iota(0), 48), &v472, 48);
																	v481 = fla(cx.fp as u64 + 15660, 48);
																	v482 = ld_u32(((cx.fp as u64 + 15660)) as *const u8, iota(0), 48);
																	v484 = ceq_r(v482, splat(0u32 as u32));
																	v485 = and_r(v472, v484);
																	v486 = bsl_r(v485, splat(if false { u32::MAX } else { 0 }), v378);
																	v487 = orr_r(v377, v485);
																	v488 = bic_r(v472, v470);
																	v489 = bic_r(v488, v487);
																	v490 = any(&v489);
																	if v490 {
																		'b115: {
																			v493 = fla(cx.fp as u64 + 18688, 4);
																			v494 = i1ca1b02693fdaf28(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v489, splat64(a0 as u64), splat64(a1 as u64), v420, v130, v493);
																			v495 = cne_r(v494, splat(0u32 as u32));
																			v496 = and_r(v495, splat(1));
																			v498 = ceq_r(v379, splat(4294967295u32 as u32));
																			v499 = and_r(v489, v498);
																			v500 = bic_r(v489, v498);
																			v501 = bsl_r(v499, splat((1i64 as i32) as u32), v380);
																			v502 = any(&v500);
																			if v502 {
																				'b118: {
																					v506 = cne_r(a3, splat(1u32 as u32));
																					v507 = and_r(v500, v506);
																					v508 = bic_r(v500, v506);
																					v509 = bsl_r(v507, splat((0i64 as i32) as u32), v381);
																					v510 = any(&v508);
																					if v510 {
																						'b123: {
																							v525 = and_r(v495, ceq_r(v382, R([vdupq_n_u32(0); 2])));
																							v526 = v525;
																							v527 = bic_r(v508, v526);
																							v528 = any(&v527);
																							if v528 {
																								'b124: {
																									v539 = ceq_r(v496, and_r(v382, splat(1)));
																									v540 = v539;
																									v541 = and_r(v527, v540);
																									v542 = any(&v541);
																									if v542 {
																										v553 = fla(cx.fp as u64 + 19968, 48);
																										cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 15616), iota(0), 48), &v541, 48);
																										v555 = ld_u64(((cx.fp as u64 + 19968)) as *const u8, iota(0), 48);
																										v556 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v541, v555, 65536u64);
																										v557 = fla(cx.fp as u64 + 19976, 48);
																										v558 = ld_u64(((cx.fp as u64 + 19976)) as *const u8, iota(0), 48);
																										v559 = add64(v556, v558);
																										v561 = lt64(v559, v556);
																										v562 = and_r(v541, v561);
																										v563 = bic_r(v541, v561);
																										v565 = bsl_w(v563, v559, bsl_w(v562, splat64(18446744073709551615u64 as u64), v383));
																										v566 = bsl_w(v541, v565, v384);
																										cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 13056), iota(0), 48), &v541, 48);
																										v568 = ld_u64(((cx.fp as u64 + 19968)) as *const u8, iota(0), 48);
																										v569 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v541, v568, 65536u64);
																										v570 = ld_u64(((cx.fp as u64 + 19976)) as *const u8, iota(0), 48);
																										v571 = add64(v569, v570);
																										v573 = lt64(v571, v569);
																										v574 = and_r(v541, v573);
																										v575 = bic_r(v541, v573);
																										v577 = bsl_w(v575, v571, bsl_w(v574, splat64(18446744073709551615u64 as u64), v385));
																										v578 = bsl_w(v541, v577, v386);
																										v580 = bsl_r(v541, lt64(v566, v578), v539);
																										(v583, v584, v585, v586, v587) = (v580, v565, v566, v577, v578);
																										break 'b124;
																									} else {
																										(v583, v584, v585, v586, v587) = (v539, v383, v384, v385, v386);
																										break 'b124;
																									}
																								}
																								v588 = bsl_r(v527, v583, v525);
																								(v545, v546, v547, v548, v549) = (v588, v584, v585, v586, v587);
																								break 'b123;
																							} else {
																								(v545, v546, v547, v548, v549) = (v525, v383, v384, v385, v386);
																								break 'b123;
																							}
																						}
																						v551 = bsl_r(v508, and_r(v545, splat(1)), v509);
																						(v531, v532, v533, v534, v535) = (v551, v546, v547, v548, v549);
																						break 'b118;
																					} else {
																						(v531, v532, v533, v534, v535) = (v509, v383, v384, v385, v386);
																						break 'b118;
																					}
																				}
																				v536 = bsl_r(v500, v531, v501);
																				(v513, v514, v515, v516, v517, v518) = (v536, v531, v532, v533, v534, v535);
																				break 'b115;
																			} else {
																				(v513, v514, v515, v516, v517, v518) = (v501, v381, v383, v384, v385, v386);
																				break 'b115;
																			}
																		}
																		v520 = cne_r(v513, R([vdupq_n_u32(0); 2]));
																		v521 = and_r(v489, v520);
																		v522 = any(&v521);
																		if v522 {
																			v590 = bsl_r(v521, v420, v379);
																			v591 = ld_u64(((cx.fp as u64 + 15616)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u64(v521, v591, |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v593 = fla(cx.fp as u64 + 15624, 48);
																			v594 = ld_u64(((cx.fp as u64 + 15624)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u64(v521, v594, |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v596 = fla(cx.fp as u64 + 15632, 48);
																			v597 = ld_u64(((cx.fp as u64 + 15632)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u64(v521, v597, |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v599 = fla(cx.fp as u64 + 15640, 48);
																			v600 = ld_u64(((cx.fp as u64 + 15640)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u64(v521, v600, |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v602 = fla(cx.fp as u64 + 15648, 48);
																			v603 = ld_u64(((cx.fp as u64 + 15648)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u64(v521, v603, |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v605 = fla(cx.fp as u64 + 15656, 48);
																			v606 = ld_u32(((cx.fp as u64 + 15656)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u32(v521, v606, |j| (((cx.fp as u64 + 13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v608 = ld_u32(((cx.fp as u64 + 15660)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u32(v521, v608, |j| (((cx.fp as u64 + 13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v610 = bsl_r(v521, v495, v382);
																			(v449, v450, v451, v452, v453, v454, v455, v456, v457, v458) = (v487, v486, v590, v513, v514, v610, v515, v516, v517, v518);
																			break 'b99;
																		} else {
																			(v449, v450, v451, v452, v453, v454, v455, v456, v457, v458) = (v487, v486, v379, v513, v514, v382, v515, v516, v517, v518);
																			break 'b99;
																		}
																	} else {
																		(v449, v450, v451, v452, v453, v454, v455, v456, v457, v458) = (v487, v486, v379, v380, v381, v382, v383, v384, v385, v386);
																		break 'b99;
																	}
																} else {
																	(v449, v450, v451, v452, v453, v454, v455, v456, v457, v458) = (v377, v378, v379, v380, v381, v382, v383, v384, v385, v386);
																	break 'b99;
																}
															} else {
																(v449, v450, v451, v452, v453, v454, v455, v456, v457, v458) = (v377, v378, v379, v380, v381, v382, v383, v384, v385, v386);
																break 'b99;
															}
														}
														v459 = bic_r(v405, v449);
														v460 = any(&v459);
														if v460 {
															v614 = bsl_r(v459, add_r(v375, splat(1u32 as u32)), v375);
															(v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386) = (v459, v614, v420, v449, v450, v451, v452, v453, v454, v455, v456, v457, v458);
															continue 'l68;
														} else {
															(v389, v390, v391, v392, v393, v394, v395, v396, v397, v398, v399) = (v449, v451, v450, v454, v420, v452, v453, v455, v456, v457, v458);
															break 'b81;
														}
													} else {
														(v389, v390, v391, v392, v393, v394, v395, v396, v397, v398, v399) = (v377, v379, v378, v382, v376, v380, v381, v383, v384, v385, v386);
														break 'b81;
													}
												} else {
													(v389, v390, v391, v392, v393, v394, v395, v396, v397, v398, v399) = (v377, v379, v378, v382, v376, v380, v381, v383, v384, v385, v386);
													break 'b81;
												}
											}
											v400 = bic_r(v285, v389);
											v401 = any(&v400);
											if v401 {
												v618 = ceq_r(v390, splat(4294967295u32 as u32));
												v619 = and_r(v400, v618);
												v620 = bsl_r(v619, splat(if false { u32::MAX } else { 0 }), v391);
												v621 = orr_r(v389, v619);
												v622 = bic_r(v400, v283);
												v623 = bic_r(v622, v621);
												v624 = any(&v623);
												if v624 {
													'b100: {
														v628 = ceq_r(v392, R([vdupq_n_u32(0); 2]));
														v629 = and_r(v623, v628);
														v631 = bsl_r(v629, add_r(v94, splat(1u32 as u32)), v94);
														v632 = ib9460a7fe8cb13d3(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v623, v310, v132, v133);
														v633 = bsl_w(v623, v632, v132);
														v634 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 48);
														v635 = ge64(splat64(4294967295u64 as u64), v133);
														v638 = and_r(v635, ge64(splat64(4294967295u64 as u64), v634));
														v639 = and_r(v623, v638);
														v642 = bsl_w(v639, shr64(mul64(v133, v634), (16u64 as u32) % 64), v95);
														v643 = bic_r(v623, v283);
														v644 = bic_r(v643, v639);
														v645 = any(&v644);
														if v645 {
															v649 = ge64(v133, v634);
															v650 = and_r(v644, v649);
															v651 = bic_r(v644, v649);
															v653 = bsl_w(v651, v634, bsl_w(v650, v133, v96));
															v655 = bsl_w(v651, v133, bsl_w(v650, v634, v97));
															v657 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v644, shr64(v653, (16u64 as u32) % 64), v655);
															v658 = bsl_w(v644, v657, v642);
															(v661, v662, v663) = (v658, v653, v655);
															break 'b100;
														} else {
															(v661, v662, v663) = (v642, v96, v97);
															break 'b100;
														}
													}
													'b108: {
														v664 = bsl_w(v623, v661, v133);
														if a7 {
															v666 = v39.wrapping_add(88u32);
															v667 = add_r(splat(v666 as u32), v390);
															v669 = add64(splat64(a6 as u64), cat_w(v667, R([vdupq_n_u32(0); 2])));
															v670 = ld_u32(((cx.fp as u64 + 13096)) as *const u8, iota(0), 48);
															{ let i = words2(v667); stj_u8(v623, and_r(v670, splat(0xff)), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v673 = v39.wrapping_add(152u32);
															v675 = add_r(splat(v673 as u32), mul_r(splat(4u32 as u32), v390));
															v677 = add64(splat64(a6 as u64), cat_w(v675, R([vdupq_n_u32(0); 2])));
															v678 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 48);
															v680 = lt64(splat64(4294967295u64 as u64), v678);
															v681 = and_r(v623, v680);
															v682 = bic_r(v623, v680);
															v683 = bsl_r(v681, splat(4294967295u32 as u32), v98);
															v684 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 48);
															v686 = bsl_r(v682, (lo::<2, 4>(v684)), v683);
															{ let i = words2(v675); stj_u32(v623, v686, |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v688 = v39.wrapping_add(24u32);
															v689 = add_r(splat(v688 as u32), v99);
															v691 = add64(splat64(a6 as u64), cat_w(v689, R([vdupq_n_u32(0); 2])));
															{ let i = words2(v689); stj_u8(v623, and_r(v390, splat(0xff)), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v696 = v686;
															break 'b108;
														} else {
															v696 = v98;
															break 'b108;
														}
													}
													v698 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v390, R([vdupq_n_u32(0); 2]))), splat(63)));
													v700 = bsl_w(v623, orr_r(v100, v698), v100);
													v702 = bsl_w(v623, orr_r(v130, v698), v130);
													v704 = bsl_r(v623, add_r(v99, splat(1u32 as u32)), v99);
													(v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307) = (v621, v702, v620, v633, v664, v393, v394, v395, v396, v397, v398, v399, v631, v661, v662, v663, v696, v704, v700);
													break 'b43;
												} else {
													(v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307) = (v621, v130, v620, v132, v133, v393, v394, v395, v396, v397, v398, v399, v94, v95, v96, v97, v98, v99, v100);
													break 'b43;
												}
											} else {
												(v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307) = (v389, v130, v391, v132, v133, v393, v394, v395, v396, v397, v398, v399, v94, v95, v96, v97, v98, v99, v100);
												break 'b43;
											}
										}
									}
								} else {
									(v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307) = (v128, v130, v131, v132, v133, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100);
									break 'b43;
								}
							} else {
								(v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307) = (v128, v130, v131, v132, v133, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100);
								break 'b43;
							}
						}
						v308 = bic_r(v108, v289);
						(v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100) = (v308, v290, v289, v291, v292, v293, v134, v135, v136, v137, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307);
						continue 'l7;
					}
				} else {
					break 'b16;
				}
			} else {
				break 'b16;
			}
		}
		'b26: {
			v103 = bic_r(v7, v79);
			v104 = any(&v103);
			if v104 {
				'b32: {
					if a7 {
						if v104 {
							(v717, v718) = (0u32, v99);
							'l37: loop {
								'b50: {
									v719 = (v717 as u64);
									v723 = eq64(and_r(shr64(v100, (v719 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v724 = and_r(v103, v723);
									v725 = any(&v724);
									if v725 {
										v729 = v39.wrapping_add(24u32);
										v730 = add_r(splat(v729 as u32), v718);
										v732 = add64(splat64(a6 as u64), cat_w(v730, R([vdupq_n_u32(0); 2])));
										{ let i = words2(v730); stj_u8(v724, splat(((v717 as u8)) as u32), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v736 = bsl_r(v724, add_r(v718, splat(1u32 as u32)), v718);
										v739 = v736;
										break 'b50;
									} else {
										v739 = v718;
										break 'b50;
									}
								}
								if v104 {
									v741 = v717.wrapping_add(1u32);
									if v104 {
										if ((v741 < 64u32)) {
											(v717, v718) = (v741, v739);
											continue 'l37;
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
					} else {
						break 'b32;
					}
				}
				(((a4 as u64)) as *mut u64).write_unaligned((l64(v81)[last(&v103)] as u64));
				(((a5 as u64)) as *mut u32).write_unaligned((words2(v94)[last(&v103)] as u32));
				(((a8 as u64)) as *mut u32).write_unaligned((words2(v99)[last(&v103)] as u32));
				v715 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), v80);
				v708 = v715;
				break 'b26;
			} else {
				v708 = v80;
				break 'b26;
			}
		}
		return v708;
	}
}

/// `layer_kills_n`, called.
pub(super) unsafe fn i664a999e4de13eee(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	'b5: {
		v1 = k;
		v6 = (l64(a0)[first(&v1)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
			v14 = v13;
			v15 = bic_r(v1, v14);
			v16 = any(&v15);
			if v16 {
				v22 = add64(a0, splat64(16u64 as u64));
				v23 = lda_u64(v22, v15);
				v24 = i219cdbd088e2bff7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v15, v23);
				v25 = lda_u64(v22, v15);
				v27 = lda_u32(add64(v25, splat64(8u64 as u64)), v15);
				v29 = bsl_r(v15, sub_r(v24, v27), splat(0u32 as u32));
				v20 = v29;
				break 'b5;
			} else {
				v20 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v18 = i29b7045ec04d71fe(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v6);
			v20 = splat(v18 as u32);
			break 'b5;
		}
	}
	return v20;
}

/// `wv_compare`, called.
pub(super) unsafe fn i666126ce3a9f4857(cx: Cx, k: R<2>, a0: R<2>, a1: R<4>, a2: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v10 = ceq_r(a0, splat(0u32 as u32));
		v11 = and_r(v0, v10);
		v12 = eq64(a1, a2);
		v13 = bic_r(v0, v11);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a0, splat(1u32 as u32));
			v18 = and_r(v13, v17);
			v20 = bsl_r(v18, ne64(a1, a2), v12);
			v21 = orr_r(v11, v18);
			v22 = bic_r(v13, v21);
			v23 = any(&v22);
			if v23 {
				v29 = ceq_r(a0, splat(2u32 as u32));
				v30 = and_r(v22, v29);
				v32 = bsl_r(v30, lt64s(a1, a2), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v22, v33);
				v36 = ceq_r(a0, splat(3u32 as u32));
				v37 = and_r(v34, v36);
				v39 = bsl_r(v37, ge64s(a2, a1), v32);
				v40 = orr_r(v33, v37);
				v41 = bic_r(v34, v40);
				v43 = ceq_r(a0, splat(4u32 as u32));
				v44 = and_r(v41, v43);
				v46 = bsl_r(v44, lt64s(a2, a1), v39);
				v47 = orr_r(v40, v44);
				v48 = bic_r(v41, v47);
				v50 = bsl_r(v48, ge64s(a1, a2), v46);
				v26 = v50;
				break 'b5;
			} else {
				v26 = v20;
				break 'b5;
			}
		} else {
			v26 = v12;
			break 'b5;
		}
	}
	return v26;
}

/// `po_line`, called.
pub(super) unsafe fn i669331cbeeaca045(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<2>, a6: u64) {
	let mut v8: R<2>;
	let mut v17: u32;
	let mut v26: R<2>;
	let mut v42: u32;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v99: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v139: R<4>;
	let mut v151: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v158: R<2>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v164: R<2>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v278: bool;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v280: R<2>;
	let mut v196: u32;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v281: R<2>;
	let mut v283: R<4>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v197: bool;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v325: R<2>;
	let mut v226: R<4>;
	let mut v228: R<4>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v258: R<2>;
	let mut v259: R<4>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	'b3: {
		v8 = k;
		v17 = 0u32;
		v26 = R([vdupq_n_u32(0); 2]);
		v42 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v44 = add_r(splat(v42 as u32), mul_r(splat(4u32 as u32), a5));
		v47 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v44), 1);
		v49 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a5));
		v50 = add_r(v47, splat(16u32 as u32));
		v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v50), 1);
		v54 = add_r(v47, splat(20u32 as u32));
		v57 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v54), 1);
		v58 = add_r(v47, splat(36u32 as u32));
		v61 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v58), 1);
		v62 = add_r(v47, splat(40u32 as u32));
		v65 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v62), 1);
		v66 = add_r(v49, splat(416u32 as u32));
		v68 = add64(splat64(a2 as u64), cat_w(v66, R([vdupq_n_u32(0); 2])));
		v69 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v8, v66), 1);
		{ let i = words2(v66); stj_u32(v8, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v71 = ceq_r(v57, splat(0u32 as u32));
		v72 = v71;
		v73 = bic_r(v8, v72);
		v76 = add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v61)), splat(12u32 as u32));
		v79 = ld_u32(base_on(&v73, 0u64.wrapping_add((a1 as u64))), ix_on(v73, v76), 1);
		v82 = orr_r(v71, cne_r(v79, splat(0u32 as u32)));
		v83 = and_r(v8, v82);
		v84 = any(&v83);
		if v84 {
			v86 = add_r(v49, splat(16u32 as u32));
			{ let i = words2(v86); stj_u32(v83, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v92 = v83;
			break 'b3;
		} else {
			v92 = v26;
			break 'b3;
		}
	}
	v93 = bic_r(v8, v92);
	v94 = any(&v93);
	if v94 {
		'b8: {
			v96 = fla(cx.fp as u64 + 10240, 64);
			v97 = fla(cx.fp as u64 + 12288, 64);
			ia7ea4818c84da078(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, a0, a1, a3, a2, a5, v47);
			v99 = fla(cx.fp as u64 + 31232, 64);
			cpy(at((cx.fp as u64 + 12288), iota(0), 64), at((cx.fp as u64 + 31232), iota(0), 64), &v93, 64);
			cpy(at((cx.fp as u64 + 10240), iota(0), 64), at((cx.fp as u64 + 12288), iota(0), 64), &v93, 64);
			v103 = ceq_r(v53, splat(4294967295u32 as u32));
			v104 = bic_r(v93, v103);
			v107 = bsl_w(v104, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v53, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64));
			v108 = add_r(v49, splat(420u32 as u32));
			v111 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v93, v108), 1);
			v112 = cat_w(v111, R([vdupq_n_u32(0); 2]));
			v114 = eq64(v112, splat64(0u64 as u64));
			v115 = and_r(v93, v114);
			v116 = bsl_w(v115, splat64(1u64 as u64), v112);
			v117 = fla(cx.fp as u64 + 14848, 8);
			{ let i = words2(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64 + 14848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v119 = fla(cx.fp as u64 + 15104, 8);
			{ let i = words2(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v121 = fla(cx.fp as u64 + 15360, 8);
			{ let i = words2(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v123 = fla(cx.fp as u64 + 15616, 8);
			{ let i = words2(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v125 = fla(cx.fp as u64 + 16128, 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64 + 16128)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v127 = fla(cx.fp as u64 + 16384, 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64 + 16384)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v129 = fla(cx.fp as u64 + 16640, 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64 + 16640)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v131 = fla(cx.fp as u64 + 16896, 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64 + 16896)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v133 = fla(cx.fp as u64 + 17152, 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64 + 17152)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v135 = fla(cx.fp as u64 + 17408, 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64 + 17408)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v137 = fla(cx.fp as u64 + 17664, 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64 + 17664)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v139 = fla(cx.fp as u64 + 17920, 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64 + 17920)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			if ((a6 != 0u64)) {
				ie3a99a40cc19eb4f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, a2, v49, a6, a5);
				v151 = splat(4u32 as u32);
				break 'b8;
			} else {
				'b12: {
					v146 = i5a0eab3655b1187f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, splat64(a0 as u64), v96, v107, splat(0u32 as u32), v119, v133, splat64(a2 as u64), false, v127);
					v147 = v146;
					v148 = and_r(v93, v147);
					v149 = any(&v148);
					if v149 {
						v179 = i5a0eab3655b1187f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v148, splat64(a0 as u64), v96, v107, splat(1u32 as u32), v121, v135, splat64(a2 as u64), false, v129);
						v180 = bsl_r(v148, v179, v146);
						v183 = v180;
						break 'b12;
					} else {
						v183 = v146;
						break 'b12;
					}
				}
				'b20: {
					v184 = ceq_r(v146, R([vdupq_n_u32(0); 2]));
					v187 = orr_r(v184, ceq_r(v183, R([vdupq_n_u32(0); 2])));
					v188 = and_r(v93, v187);
					v189 = bic_r(v93, v187);
					v190 = any(&v188);
					if v190 {
						ibfa429f3e0cb4575(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v188, a2, v49);
						{ let i = words2(iota(0)); stj_u64(v188, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v196 = 3u32;
						break 'b20;
					} else {
						v196 = v17;
						break 'b20;
					}
				}
				v197 = any(&v189);
				if v197 {
					'b30: {
						v199 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 17408)) as *const u32).add(4 * r))));
						v200 = ld64n((cx.fp as u64 + 15360) as u64);
						v201 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 17152)) as *const u32).add(4 * r))));
						v202 = ld64n((cx.fp as u64 + 15104) as u64);
						v203 = clt_r(v199, v201);
						v204 = ceq_r(v199, v201);
						v208 = orr_r(v203, and_r(v204, lt64(v200, v202)));
						v209 = bic_r(v189, v208);
						v210 = bsl_r(v209, splat(0u32 as u32), splat(1u32 as u32));
						v211 = and_r(v189, v208);
						v212 = ld64n((cx.fp as u64 + 15360) as u64);
						v213 = ld64n((cx.fp as u64 + 15104) as u64);
						v214 = bsl_w(v209, v213, v212);
						v215 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 17408)) as *const u32).add(4 * r))));
						v216 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 17152)) as *const u32).add(4 * r))));
						v217 = bsl_r(v209, v216, v215);
						v219 = bsl_r(v189, bsl_r(v209, splat(1u32 as u32), splat(2u32 as u32)), splat(v196 as u32));
						v220 = ceq_r(v69, splat(2u32 as u32));
						v221 = v220;
						v222 = bic_r(v189, v221);
						v223 = any(&v222);
						if v223 {
							v226 = ld64n((cx.fp as u64 + 15360) as u64);
							v228 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v222, shr64(v226, (16u64 as u32) % 64), v116);
							v230 = bsl_r(v222, ge64(v228, splat64(250u64 as u64)), v220);
							v233 = v230;
							break 'b30;
						} else {
							v233 = v220;
							break 'b30;
						}
					}
					'b33: {
						v234 = v233;
						v235 = and_r(v189, v234);
						v236 = any(&v235);
						if v236 {
							v240 = i937274700004d0bb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v235, splat64(a0 as u64), v96, v107, splat64(a4 as u64), add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)), splat64(a2 as u64));
							v241 = bsl_r(v235, v240, v233);
							v244 = v241;
							break 'b33;
						} else {
							v244 = v233;
							break 'b33;
						}
					}
					'b36: {
						v245 = v244;
						v246 = and_r(v189, v245);
						v247 = any(&v246);
						if v247 {
							v249 = i5a0eab3655b1187f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v246, splat64(a0 as u64), v96, v107, splat(2u32 as u32), v123, v137, splat64(a2 as u64), false, v131);
							v250 = bsl_r(v246, v249, v244);
							v253 = v250;
							break 'b36;
						} else {
							v253 = v244;
							break 'b36;
						}
					}
					'b39: {
						v254 = v253;
						v255 = and_r(v189, v254);
						v256 = any(&v255);
						if v256 {
							v258 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 17664)) as *const u32).add(4 * r))));
							v259 = ld64n((cx.fp as u64 + 15616) as u64);
							v260 = clt_r(v258, v217);
							v261 = ceq_r(v258, v217);
							v265 = bsl_r(v255, orr_r(v260, and_r(v261, lt64(v259, v214))), v253);
							v268 = v265;
							break 'b39;
						} else {
							v268 = v253;
							break 'b39;
						}
					}
					v269 = v268;
					v270 = and_r(v189, v269);
					v271 = bsl_r(v270, splat(2u32 as u32), v210);
					v272 = bsl_r(v270, splat(5u32 as u32), v219);
					v273 = i5a0eab3655b1187f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v189, splat64(a0 as u64), v96, v107, v271, v117, v139, splat64(a2 as u64), true, v125);
					v151 = v272;
					break 'b8;
				} else {
					v151 = splat(v196 as u32);
					break 'b8;
				}
			}
		}
		v152 = add_r(v49, splat(0u32 as u32));
		v154 = add64(splat64(a2 as u64), cat_w(v152, R([vdupq_n_u32(0); 2])));
		v155 = ld64n((cx.fp as u64 + 14848) as u64);
		{ let i = words2(v152); stj_u64(v93, shr64(v155, (16u64 as u32) % 64), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v158 = add_r(v49, splat(8u32 as u32));
		v160 = add64(splat64(a2 as u64), cat_w(v158, R([vdupq_n_u32(0); 2])));
		v161 = ld64n((cx.fp as u64 + 15104) as u64);
		{ let i = words2(v158); stj_u64(v93, shr64(v161, (16u64 as u32) % 64), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v164 = add_r(v49, splat(16u32 as u32));
		v166 = add64(splat64(a2 as u64), cat_w(v164, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v164); stj_u32(v93, v151, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v168 = add_r(v49, splat(20u32 as u32));
		v170 = add64(splat64(a2 as u64), cat_w(v168, R([vdupq_n_u32(0); 2])));
		v171 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 16128)) as *const u32).add(4 * r))));
		{ let i = words2(v168); stj_u32(v93, v171, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v173 = add_r(v47, splat(44u32 as u32));
		v175 = add64(splat64(a1 as u64), cat_w(v173, R([vdupq_n_u32(0); 2])));
		v176 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v173), 1);
		v177 = add_r(v47, splat(48u32 as u32));
		(v275, v276, v277) = (v93, splat(0u32 as u32), v177);
		'l11: loop {
			'b19: {
				v278 = any(&v275);
				if v278 {
					v293 = add_r(v47, splat(24u32 as u32));
					v296 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v275, v293), 1);
					v298 = clt_r(v276, v296);
					v299 = and_r(v275, v298);
					v300 = any(&v299);
					if v300 {
						v303 = add_r(v277, splat(8u32 as u32));
						v306 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v299, v303), 1);
						v311 = bsl_r(v299, add_r(v277, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v306)))), v277);
						v312 = bic_r(v299, v92);
						v313 = any(&v312);
						if v313 {
							v317 = bsl_r(v312, add_r(v276, splat(1u32 as u32)), v276);
							(v275, v276, v277) = (v312, v317, v311);
							continue 'l11;
						} else {
							v280 = v311;
							break 'b19;
						}
					} else {
						v280 = v277;
						break 'b19;
					}
				} else {
					v280 = v277;
					break 'b19;
				}
			}
			'b27: {
				v281 = add_r(v280, splat(12u32 as u32));
				v283 = add64(splat64(a1 as u64), cat_w(v281, R([vdupq_n_u32(0); 2])));
				v284 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v281), 1);
				v285 = and_r(v284, splat(16777216u32 as u32));
				v286 = add_r(v49, splat(24u32 as u32));
				v287 = ide08ce5bd85f148d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, a0, a1, v61, v65, v47, a2, v286, true);
				v289 = cne_r(v287, splat(0u32 as u32));
				v290 = and_r(v93, v289);
				v291 = any(&v290);
				if v291 {
					v320 = ide08ce5bd85f148d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v290, a0, a1, v61, v65, v47, a2, v286, false);
					{ let i = words2(v164); stj_u32(v290, splat(3u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b27;
				} else {
					break 'b27;
				}
			}
			{ let i = words2(v173); stj_u32(v93, v176, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v325 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v281), 1);
			{ let i = words2(v281); stj_u32(v93, orr_r(v325, v285), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	} else {
		return ;
	}
}

