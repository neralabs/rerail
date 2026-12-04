//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_place`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e8573bd1f939b93(cx: Cx) {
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
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v160: u32;
	let mut v154: i32;
	let mut v156: R<1>;
	let mut v184: R<2>;
	let mut v188: R<2>;
	let mut v192: u32;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v201: u32;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<1>;
	let mut v212: R<1>;
	let mut v214: u32;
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
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: u32;
	let mut v264: bool;
	let mut v266: R<2>;
	let mut v271: R<1>;
	let mut v272: u32;
	let mut v273: R<1>;
	let mut v269: R<2>;
	let mut v316: R<1>;
	let mut v317: u32;
	let mut v318: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: u32;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v330: u32;
	let mut v289: R<1>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v295: R<1>;
	let mut v296: u32;
	let mut v298: R<2>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v341: R<2>;
	let mut v342: R<1>;
	let mut v443: R<2>;
	let mut v448: R<1>;
	let mut v449: u32;
	let mut v450: R<1>;
	let mut v446: R<2>;
	let mut v486: R<1>;
	let mut v487: u32;
	let mut v488: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v459: R<1>;
	let mut v461: R<1>;
	let mut v462: u32;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v499: R<1>;
	let mut v500: u32;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v367: R<1>;
	let mut v368: u32;
	let mut v369: R<1>;
	let mut v466: R<1>;
	let mut v468: R<2>;
	let mut v471: R<2>;
	let mut v472: R<1>;
	let mut v473: u32;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v506: R<1>;
	let mut v507: bool;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v375: R<1>;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v380: u32;
	let mut v481: R<2>;
	let mut v484: bool;
	let mut v511: R<2>;
	let mut v512: R<1>;
	let mut v384: R<2>;
	let mut v385: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v392: R<2>;
	let mut v393: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v424: u32;
	let mut v399: R<2>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v408: R<2>;
	let mut v412: u32;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<1>;
	let mut v620: u32;
	let mut v621: R<2>;
	let mut v622: R<1>;
	let mut v624: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v635: R<1>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<1>;
	let mut v649: R<2>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v653: R<1>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<1>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v665: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: bool;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v415: u32;
	let mut v416: u32;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<1>;
	let mut v679: R<2>;
	let mut v680: R<1>;
	let mut v681: u32;
	let mut v682: R<1>;
	let mut v683: R<2>;
	let mut v684: R<1>;
	let mut v685: u32;
	let mut v686: R<1>;
	let mut v687: u32;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v525: R<1>;
	let mut v527: R<1>;
	let mut v536: R<1>;
	let mut v537: u32;
	let mut v538: R<1>;
	let mut v419: u64;
	let mut v420: u32;
	let mut v422: u32;
	let mut v700: bool;
	let mut v539: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v544: R<1>;
	let mut v546: R<1>;
	let mut v548: R<1>;
	let mut v549: u32;
	let mut v435: u32;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v553: R<2>;
	let mut v554: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v561: R<2>;
	let mut v562: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v593: u32;
	let mut v568: R<2>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v577: R<2>;
	let mut v581: u32;
	let mut v706: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v533: R<2>;
	let mut v584: u32;
	let mut v585: u32;
	let mut v718: bool;
	let mut v588: u64;
	let mut v589: u32;
	let mut v591: u32;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: bool;
	let mut v604: u32;
	let mut v727: R<2>;
	let mut v729: R<1>;
	let mut v730: u32;
	let mut v731: R<2>;
	let mut v732: R<1>;
	let mut v734: R<1>;
	let mut v738: R<1>;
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v95 = (cx.fp as u64 + 64512);
	{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v93 as u64) as *mut u8, 176); }
	{ let f = [(v93 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v92 as u64) as *mut u8, 176); }
	v98 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v8, v14, v12, v89);
	if ((v98 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v102 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v8, v14, v12, v98);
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
				v164 = fla(cx.fp as u64 + 29184, 208);
				v165 = fla(cx.fp as u64 + 35840, 208);
				i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v8, v92, v106, v109, false);
				v167 = fla(cx.fp as u64 + 67072, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 67072), iota(0), 208), &v8, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v8, 208);
				v170 = fla(cx.fp as u64 + 42496, 64);
				v171 = v106.wrapping_add(4u64);
				v172 = (((v171 as u64)) as *const u32).read_unaligned();
				v173 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v8, v92, splat(v172 as u32));
				v174 = fla(cx.fp as u64 + 29388, 208);
				v175 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v176 = fla(cx.fp as u64 + 44544, 64);
				v177 = (l64(v173)[first(&v8)] as u64);
				v179 = eq64(v173, splat64(v177 as u64));
				v180 = bic_r(v8, v179);
				v181 = any(&v180);
				if v181 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v8, v173, v175);
					v184 = fla(cx.fp as u64 + 50688, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 50688), iota(0), 64), &v8, 64);
					break 'b28;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v8, v177, v175);
					v188 = fla(cx.fp as u64 + 50688, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 50688), iota(0), 64), &v8, 64);
					break 'b28;
				}
			}
			cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v8, 64);
			v192 = (((v171 as u64)) as *const u32).read_unaligned();
			v193 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v8, v92, splat(v192 as u32));
			v194 = fla(cx.fp as u64 + 47616, 208);
			cpy(at((cx.fp as u64 + 47616), iota(0), 208), at((cx.fp as u64 + 29184), iota(0), 208), &v8, 208);
			v196 = fla(cx.fp as u64 + 54272, 64);
			cpy(at((cx.fp as u64 + 54272), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v8, 64);
			v198 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
			v199 = fla(cx.fp as u64 + 54300, 64);
			v200 = ld_u32(((cx.fp as u64 + 54300)) as *const u8, iota(0), 64);
			v201 = 4u32.wrapping_mul(v118);
			v205 = lda_u32(add64(v198, cat_w(add_r(v200, splat(v201 as u32)), R([vdupq_n_u32(0); 1]))), R([vdupq_n_u32(u32::MAX); 1]));
			v206 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
			v207 = fla(cx.fp as u64 + 54304, 64);
			v208 = ld_u32(((cx.fp as u64 + 54304)) as *const u8, iota(0), 64);
			v212 = lda_u32(add64(v206, cat_w(add_r(v208, splat(v201 as u32)), R([vdupq_n_u32(0); 1]))), R([vdupq_n_u32(u32::MAX); 1]));
			(v214, v215, v216, v217, v218, v219, v220, v221, v222, v223, v224, v225, v226, v227, v228, v229, v230, v231, v232) = (0u32, splat(v53 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), v205, v212, splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32));
			'l29: loop {
				'b38: {
					v235 = add_r(splat(v118.wrapping_mul(64u32).wrapping_add(v214) as u32), v90);
					v237 = clt_r(add_r(splat(v214 as u32), v90), splat(64u32 as u32));
					v238 = v237;
					v239 = fla(cx.fp as u64 + 47820, 208);
					v240 = ld_u32(((cx.fp as u64 + 47820)) as *const u8, iota(0), 208);
					v243 = and_r(v237, clt_r(v235, v240));
					v244 = bic_r(v8, v243);
					v245 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
					v246 = fla(cx.fp as u64 + 54296, 64);
					v247 = ld_u32(((cx.fp as u64 + 54296)) as *const u8, iota(0), 64);
					v248 = mul_r(splat(4u32 as u32), v235);
					v252 = lda_u32(add64(v245, cat_w(add_r(v247, v248), R([vdupq_n_u32(0); 1]))), v243);
					v254 = bsl_r(v244, splat((0i64 as i32) as u32), bsl_r(v243, v252, v215));
					v255 = fla(cx.fp as u64 + 58880, 8);
					v257 = cne_r(v254, splat((0i64 as i32) as u32));
					v258 = bic_r(v8, v257);
					v260 = bsl_r(v258, splat(0u32 as u32), bsl_r(v257, splat(1u32 as u32), v216));
					v261 = and_r(v90, splat(7));
					v262 = R(core::array::from_fn(|r| vshlq_u32(v90.0[r], vdupq_n_s32(-3))));
					v263 = v91.checked_div(8u32).unwrap_or(0);
					v264 = (v263 <= 1u32);
					if v264 {
						v266 = fla(cx.fp as u64 + 64000, 4);
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(8 * r), v.0[r]); } }
						(v271, v272, v273) = (v260, 1u32, v217);
						'l32: loop {
							v274 = { let v = words1(v271); let l = words1(splat(v272 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v275 = iota(cx.lid0 % 32);
							v277 = cge_r(v275, splat(v272 as u32));
							v278 = bic_r(v8, v277);
							v280 = bsl_r(v278, v271, bsl_r(v277, v274, v273));
							v282 = cge_r(v261, splat(v272 as u32));
							v284 = bsl_r(v282, add_r(v271, v280), v271);
							v285 = v272.wrapping_shl(1u32 as u32);
							if ((v285 < 8u32)) {
								(v271, v272, v273) = (v284, v285, v280);
								continue 'l32;
							} else {
								v289 = { let v = words1(v284); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v289; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(8 * r), v.0[r]); } }
								v291 = fla(cx.fp as u64 + 63744, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v284, v260), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v294 = fla(cx.fp as u64 + 63748, 8);
								v295 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(8 * r))));
								v296 = (((cx.fp as u64 + 64000).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v296 as u32), |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v298 = fla(cx.fp as u64 + 65024, 8);
								cpy(at((cx.fp as u64 + 65024), iota(0), 8), at((cx.fp as u64 + 63744), iota(0), 8), &v8, 8);
								(v301, v302, v303, v304) = (v280, v218, v219, v220);
								break 'b38;
							}
						}
					} else {
						v269 = fla(cx.fp as u64 + 64000, 4);
						(v316, v317, v318) = (v260, 1u32, v218);
						'l33: loop {
							v319 = { let v = words1(v316); let l = words1(splat(v317 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v320 = iota(cx.lid0 % 32);
							v322 = cge_r(v320, splat(v317 as u32));
							v323 = bic_r(v8, v322);
							v325 = bsl_r(v323, v316, bsl_r(v322, v319, v318));
							v327 = cge_r(v261, splat(v317 as u32));
							v329 = bsl_r(v327, add_r(v316, v325), v316);
							v330 = v317.wrapping_shl(1u32 as u32);
							if ((v330 < 8u32)) {
								(v316, v317, v318) = (v329, v330, v325);
								continue 'l33;
							} else {
								'b43: {
									{ let v: R<1> = v329; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(8 * r), v.0[r]); } }
									v336 = ceq_r(v261, splat(7u32 as u32));
									v337 = any(&v336);
									if v337 {
										v341 = add64(splat64(v42 as u64), mul64(cat_w(v262, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v342 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(8 * r))));
										{ let i = words1(v262); stj_u32(v336, v342, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b43;
									} else {
										break 'b43;
									}
								}
								'b66: {
									if ((v263 <= 8u32)) {
										v350 = clt_r(v261, splat(v263 as u32));
										v351 = bic_r(v8, v350);
										v355 = ld_u32(base_on(&v350, 0u64.wrapping_add((v42 as u64))), ix_on(v350, v261), 4);
										v357 = bsl_r(v351, splat(0u32 as u32), bsl_r(v350, v355, v219));
										(v367, v368, v369) = (v357, 1u32, v220);
										'l52: loop {
											v370 = { let v = words1(v367); let l = words1(splat(v368 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v372 = cge_r(v320, splat(v368 as u32));
											v373 = bic_r(v8, v372);
											v375 = bsl_r(v373, v367, bsl_r(v372, v370, v369));
											v377 = cge_r(v261, splat(v368 as u32));
											v379 = bsl_r(v377, add_r(v367, v375), v367);
											v380 = v368.wrapping_shl(1u32 as u32);
											if ((v380 < 8u32)) {
												(v367, v368, v369) = (v379, v380, v375);
												continue 'l52;
											} else {
												v384 = fla(cx.fp as u64 + 63744, 8);
												v385 = sub_r(v379, v357);
												v387 = { let v = words1(v385); let l = words1(and_r(v262, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												v388 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v387, v388), v260), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v392 = fla(cx.fp as u64 + 63748, 8);
												v393 = { let v = words1(v379); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												{ let i = words1(iota(0)); stjf_u32(v393, |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v360, v361) = (v357, v375);
												break 'b66;
											}
										}
									} else {
										'b62: {
											if v121 {
												'b69: {
													if v121 {
														if ((0u32 < v263)) {
															(v415, v416) = (0u32, 0u32);
															'l75: loop {
																v419 = v42.wrapping_add((((v415 as u64)).wrapping_mul(4u64)));
																v420 = (((v419 as u64)) as *const u32).read_unaligned();
																(((v419 as u64)) as *mut u32).write_unaligned(v416);
																v422 = v416.wrapping_add(v420);
																if v121 {
																	v435 = v415.wrapping_add(1u32);
																	if v121 {
																		if ((v435 < v263)) {
																			(v415, v416) = (v435, v422);
																			continue 'l75;
																		} else {
																			v424 = v422;
																			break 'b69;
																		}
																	} else {
																		v424 = v422;
																		break 'b69;
																	}
																} else {
																	v424 = v422;
																	break 'b69;
																}
															}
														} else {
															v424 = 0u32;
															break 'b69;
														}
													} else {
														v424 = 0u32;
														break 'b69;
													}
												}
												(((v42.wrapping_add((((v263 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v424);
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v399 = fla(cx.fp as u64 + 63744, 8);
										v403 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v262, 4);
										v404 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(8 * r))));
										{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v403, v404), v260), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v408 = fla(cx.fp as u64 + 63748, 8);
										v412 = (((v42.wrapping_add((((v263 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v412 as u32), |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										(v360, v361) = (v219, v220);
										break 'b66;
									}
								}
								v363 = fla(cx.fp as u64 + 63744, 8);
								v364 = fla(cx.fp as u64 + 65024, 8);
								cpy(at((cx.fp as u64 + 65024), iota(0), 8), at((cx.fp as u64 + 63744), iota(0), 8), &v8, 8);
								(v301, v302, v303, v304) = (v217, v325, v360, v361);
								break 'b38;
							}
						}
					}
				}
				'b55: {
					v305 = fla(cx.fp as u64 + 65024, 8);
					v306 = fla(cx.fp as u64 + 59136, 8);
					cpy(at((cx.fp as u64 + 59136), iota(0), 8), at((cx.fp as u64 + 65024), iota(0), 8), &v8, 8);
					cpy(at((cx.fp as u64 + 58880), iota(0), 8), at((cx.fp as u64 + 59136), iota(0), 8), &v8, 8);
					v309 = fla(cx.fp as u64 + 59392, 8);
					v310 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v254.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v311 = v310;
					v312 = bic_r(v8, v311);
					v314 = bsl_r(v312, splat(0u32 as u32), bsl_r(v311, splat(1u32 as u32), v221));
					if v264 {
						v443 = fla(cx.fp as u64 + 64000, 4);
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(8 * r), v.0[r]); } }
						(v448, v449, v450) = (v314, 1u32, v222);
						'l44: loop {
							v451 = { let v = words1(v448); let l = words1(splat(v449 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v452 = iota(cx.lid0 % 32);
							v454 = cge_r(v452, splat(v449 as u32));
							v455 = bic_r(v8, v454);
							v457 = bsl_r(v455, v448, bsl_r(v454, v451, v450));
							v459 = cge_r(v261, splat(v449 as u32));
							v461 = bsl_r(v459, add_r(v448, v457), v448);
							v462 = v449.wrapping_shl(1u32 as u32);
							if ((v462 < 8u32)) {
								(v448, v449, v450) = (v461, v462, v457);
								continue 'l44;
							} else {
								v466 = { let v = words1(v461); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v466; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(8 * r), v.0[r]); } }
								v468 = fla(cx.fp as u64 + 63744, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v461, v314), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v471 = fla(cx.fp as u64 + 63748, 8);
								v472 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(8 * r))));
								v473 = (((cx.fp as u64 + 64000).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v473 as u32), |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								cpy(at((cx.fp as u64 + 65024), iota(0), 8), at((cx.fp as u64 + 63744), iota(0), 8), &v8, 8);
								(v477, v478, v479, v480) = (v457, v223, v224, v225);
								break 'b55;
							}
						}
					} else {
						v446 = fla(cx.fp as u64 + 64000, 4);
						(v486, v487, v488) = (v314, 1u32, v223);
						'l45: loop {
							v489 = { let v = words1(v486); let l = words1(splat(v487 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v490 = iota(cx.lid0 % 32);
							v492 = cge_r(v490, splat(v487 as u32));
							v493 = bic_r(v8, v492);
							v495 = bsl_r(v493, v486, bsl_r(v492, v489, v488));
							v497 = cge_r(v261, splat(v487 as u32));
							v499 = bsl_r(v497, add_r(v486, v495), v486);
							v500 = v487.wrapping_shl(1u32 as u32);
							if ((v500 < 8u32)) {
								(v486, v487, v488) = (v499, v500, v495);
								continue 'l45;
							} else {
								'b65: {
									{ let v: R<1> = v499; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(8 * r), v.0[r]); } }
									v506 = ceq_r(v261, splat(7u32 as u32));
									v507 = any(&v506);
									if v507 {
										v511 = add64(splat64(v42 as u64), mul64(cat_w(v262, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v512 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(8 * r))));
										{ let i = words1(v262); stj_u32(v506, v512, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								'b95: {
									if ((v263 <= 8u32)) {
										v520 = clt_r(v261, splat(v263 as u32));
										v521 = bic_r(v8, v520);
										v525 = ld_u32(base_on(&v520, 0u64.wrapping_add((v42 as u64))), ix_on(v520, v261), 4);
										v527 = bsl_r(v521, splat(0u32 as u32), bsl_r(v520, v525, v224));
										(v536, v537, v538) = (v527, 1u32, v225);
										'l79: loop {
											v539 = { let v = words1(v536); let l = words1(splat(v537 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v541 = cge_r(v490, splat(v537 as u32));
											v542 = bic_r(v8, v541);
											v544 = bsl_r(v542, v536, bsl_r(v541, v539, v538));
											v546 = cge_r(v261, splat(v537 as u32));
											v548 = bsl_r(v546, add_r(v536, v544), v536);
											v549 = v537.wrapping_shl(1u32 as u32);
											if ((v549 < 8u32)) {
												(v536, v537, v538) = (v548, v549, v544);
												continue 'l79;
											} else {
												v553 = fla(cx.fp as u64 + 63744, 8);
												v554 = sub_r(v548, v527);
												v556 = { let v = words1(v554); let l = words1(and_r(v262, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												v557 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v556, v557), v314), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v561 = fla(cx.fp as u64 + 63748, 8);
												v562 = { let v = words1(v548); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												{ let i = words1(iota(0)); stjf_u32(v562, |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v530, v531) = (v527, v544);
												break 'b95;
											}
										}
									} else {
										'b90: {
											if v121 {
												'b98: {
													if v121 {
														if ((0u32 < v263)) {
															(v584, v585) = (0u32, 0u32);
															'l102: loop {
																v588 = v42.wrapping_add((((v584 as u64)).wrapping_mul(4u64)));
																v589 = (((v588 as u64)) as *const u32).read_unaligned();
																(((v588 as u64)) as *mut u32).write_unaligned(v585);
																v591 = v585.wrapping_add(v589);
																if v121 {
																	v604 = v584.wrapping_add(1u32);
																	if v121 {
																		if ((v604 < v263)) {
																			(v584, v585) = (v604, v591);
																			continue 'l102;
																		} else {
																			v593 = v591;
																			break 'b98;
																		}
																	} else {
																		v593 = v591;
																		break 'b98;
																	}
																} else {
																	v593 = v591;
																	break 'b98;
																}
															}
														} else {
															v593 = 0u32;
															break 'b98;
														}
													} else {
														v593 = 0u32;
														break 'b98;
													}
												}
												(((v42.wrapping_add((((v263 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v593);
												break 'b90;
											} else {
												break 'b90;
											}
										}
										v568 = fla(cx.fp as u64 + 63744, 8);
										v572 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v262, 4);
										v573 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(8 * r))));
										{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v572, v573), v314), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v577 = fla(cx.fp as u64 + 63748, 8);
										v581 = (((v42.wrapping_add((((v263 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v581 as u32), |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										(v530, v531) = (v224, v225);
										break 'b95;
									}
								}
								v533 = fla(cx.fp as u64 + 63744, 8);
								cpy(at((cx.fp as u64 + 65024), iota(0), 8), at((cx.fp as u64 + 63744), iota(0), 8), &v8, 8);
								(v477, v478, v479, v480) = (v222, v495, v530, v531);
								break 'b55;
							}
						}
					}
				}
				'b72: {
					v481 = fla(cx.fp as u64 + 59648, 8);
					cpy(at((cx.fp as u64 + 59648), iota(0), 8), at((cx.fp as u64 + 65024), iota(0), 8), &v8, 8);
					cpy(at((cx.fp as u64 + 59392), iota(0), 8), at((cx.fp as u64 + 59648), iota(0), 8), &v8, 8);
					v484 = any(&v257);
					if v484 {
						'b76: {
							v612 = ld_u32(((cx.fp as u64 + 58880)) as *const u8, iota(0), 8);
							v613 = add_r(v226, v612);
							v614 = ld_u32(((cx.fp as u64 + 59392)) as *const u8, iota(0), 8);
							v615 = add_r(v227, v614);
							v616 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v617 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v618 = fla(cx.fp as u64 + 54288, 64);
							v619 = ld_u32(((cx.fp as u64 + 54288)) as *const u8, iota(0), 64);
							v620 = (((cx.fp as u64 + 54288).wrapping_add(first(&v257) as u64 * 64)) as *const u32).read_unaligned();
							v621 = fla(cx.fp as u64 + 54292, 64);
							v622 = ld_u32(((cx.fp as u64 + 54292)) as *const u8, iota(0), 64);
							v624 = lda_u32(add64(v617, splat64(16u64 as u64)), v257);
							v626 = cne_r(v624, splat(0u32 as u32));
							v627 = and_r(v257, v626);
							v628 = bic_r(v257, v626);
							v630 = bsl_r(v628, splat(v620 as u32), bsl_r(v627, v622, v228));
							v631 = bsl_r(v257, v630, v229);
							v635 = lda_u32(add64(v616, cat_w(add_r(v631, v248), R([vdupq_n_u32(0); 1]))), v257);
							v636 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v637 = fla(cx.fp as u64 + 54308, 64);
							v638 = ld_u32(((cx.fp as u64 + 54308)) as *const u8, iota(0), 64);
							v639 = mul_r(splat(4u32 as u32), v613);
							sta_u32(add64(v636, cat_w(add_r(v638, v639), R([vdupq_n_u32(0); 1]))), v257, v635);
							v644 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v645 = fla(cx.fp as u64 + 54312, 64);
							v646 = ld_u32(((cx.fp as u64 + 54312)) as *const u8, iota(0), 64);
							v649 = add64(v644, cat_w(add_r(v646, v639), R([vdupq_n_u32(0); 1])));
							v650 = and_r(v257, v311);
							v651 = bic_r(v257, v311);
							v653 = bsl_r(v651, splat(4294967295u32 as u32), bsl_r(v650, splat(1u32 as u32), v230));
							sta_u32(v649, v257, v653);
							v655 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v656 = fla(cx.fp as u64 + 54320, 64);
							v657 = ld_u32(((cx.fp as u64 + 54320)) as *const u8, iota(0), 64);
							sta_u32(add64(v655, cat_w(add_r(v657, v639), R([vdupq_n_u32(0); 1]))), v257, v615);
							v662 = fla(cx.fp as u64 + 47800, 208);
							v663 = ld_u64(((cx.fp as u64 + 47800)) as *const u8, iota(0), 208);
							v665 = lda_u32(add64(v663, splat64(12u64 as u64)), v650);
							v668 = and_r(v310, cne_r(v665, splat(0u32 as u32)));
							v669 = and_r(v257, v668);
							v670 = bic_r(v257, v668);
							v671 = any(&v669);
							if v671 {
								v690 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
								v691 = fla(cx.fp as u64 + 54332, 64);
								v692 = ld_u32(((cx.fp as u64 + 54332)) as *const u8, iota(0), 64);
								sta_u32(add64(v690, cat_w(add_r(v692, mul_r(splat(4u32 as u32), v615)), R([vdupq_n_u32(0); 1]))), v669, v635);
								break 'b76;
							} else {
								break 'b76;
							}
						}
						v700 = any(&v670);
						if v700 {
							v702 = and_r(v670, v311);
							v703 = any(&v702);
							if v703 {
								v706 = fla(cx.fp as u64 + 61952, 208);
								cpy(at((cx.fp as u64 + 61952), iota(0), 208), at((cx.fp as u64 + 47616), iota(0), 208), &v702, 208);
								v708 = fla(cx.fp as u64 + 62136, 208);
								v709 = ld_u64(((cx.fp as u64 + 62136)) as *const u8, iota(0), 208);
								v711 = lda_u32(add64(v709, splat64(0u64 as u64)), v702);
								v712 = bsl_r(v702, v711, v231);
								(v715, v716, v717) = (v702, splat(0u32 as u32), v232);
								'l101: loop {
									v718 = any(&v715);
									if v718 {
										v721 = clt_r(v716, v712);
										v722 = and_r(v715, v721);
										v723 = any(&v722);
										if v723 {
											v727 = lda_u64(add64(v193, splat64(336u64 as u64)), v722);
											v729 = bsl_r(v722, (lo::<1, 2>(v727)), v717);
											v730 = (words1(v716)[first(&v722)] as u32);
											v731 = i76515e301d66c686(Cx { fp: cx.fp.wrapping_add(61952), ..cx }, v722, v194, v635, splat(v730 as u32));
											v732 = add_r(v729, splat(40u32 as u32));
											v734 = i0d8180343098f7c9(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v722, v193, v732, v615, v730, v731);
											if v723 {
												v738 = bsl_r(v722, add_r(v716, splat(1u32 as u32)), v716);
												(v715, v716, v717) = (v722, v738, v729);
												continue 'l101;
											} else {
												(v674, v675, v676, v677, v678) = (v630, v631, v653, v712, v729);
												break 'b72;
											}
										} else {
											(v674, v675, v676, v677, v678) = (v630, v631, v653, v712, v717);
											break 'b72;
										}
									} else {
										(v674, v675, v676, v677, v678) = (v630, v631, v653, v712, v717);
										break 'b72;
									}
								}
							} else {
								(v674, v675, v676, v677, v678) = (v630, v631, v653, v231, v232);
								break 'b72;
							}
						} else {
							(v674, v675, v676, v677, v678) = (v630, v631, v653, v231, v232);
							break 'b72;
						}
					} else {
						(v674, v675, v676, v677, v678) = (v228, v229, v230, v231, v232);
						break 'b72;
					}
				}
				v679 = fla(cx.fp as u64 + 58884, 8);
				v680 = ld_u32(((cx.fp as u64 + 58884)) as *const u8, iota(0), 8);
				v681 = (((cx.fp as u64 + 58884).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
				v682 = add_r(v226, splat(v681 as u32));
				v683 = fla(cx.fp as u64 + 59396, 8);
				v684 = ld_u32(((cx.fp as u64 + 59396)) as *const u8, iota(0), 8);
				v685 = (((cx.fp as u64 + 59396).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
				v686 = add_r(v227, splat(v685 as u32));
				v687 = v214.wrapping_add(v91);
				if ((v687 < 64u32)) {
					(v214, v215, v216, v217, v218, v219, v220, v221, v222, v223, v224, v225, v226, v227, v228, v229, v230, v231, v232) = (v687, v254, v260, v301, v302, v303, v304, v314, v477, v478, v479, v480, v682, v686, v674, v675, v676, v677, v678);
					continue 'l29;
				} else {
					return;
				}
			}
		}
	}
}

/// `wave_filter_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ea56372688fa5e8(cx: Cx) {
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
	i7e79dc343366f293(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_kill`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0eb0ac21e02703e0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	v2 = k;
	v18 = (l64(a0)[first(&v2)] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v2, v20);
	v22 = (l64(a1)[first(&v2)] as u64);
	v24 = eq64(a1, splat64(v22 as u64));
	v25 = bic_r(v2, v24);
	v26 = orr_r(v21, v25);
	v27 = any(&v26);
	if v27 {
		'b5: {
			v29 = lda_u64(a1, v2);
			v31 = lda_u32(add64(a1, splat64(36u64 as u64)), v2);
			v32 = mul_r(splat(4u32 as u32), a2);
			v36 = lda_u32(add64(v29, cat_w(add_r(v31, v32), R([vdupq_n_u32(0); 1]))), v2);
			v38 = lda_u32(add64(a0, splat64(200u64 as u64)), v2);
			v39 = (words1(v38)[first(&v2)] as u32);
			v40 = i622c02621a74d68a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, v39, v36);
			v41 = lda_u64(a1, v2);
			v43 = lda_u32(add64(a1, splat64(40u64 as u64)), v2);
			v47 = lda_u32(add64(v41, cat_w(add_r(v43, v32), R([vdupq_n_u32(0); 1]))), v2);
			v48 = cne_r(v47, splat(1u32 as u32));
			v51 = and_r(v48, ceq_r(v40, splat(4294967295u32 as u32)));
			v52 = and_r(v2, v51);
			v53 = any(&v52);
			if v53 {
				v57 = lda_u64(a1, v52);
				{ let a = l64(add64(v57, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(2u32 as u32)); let b = bits(&v52); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			v62 = ceq_r(v48, R([vdupq_n_u32(0); 1]));
			v65 = and_r(v62, cne_r(v40, splat(4294967295u32 as u32)));
			v66 = and_r(v2, v65);
			v67 = any(&v66);
			if v67 {
				v69 = lda_u64(a1, v66);
				{ let a = l64(add64(v69, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v66); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				break 'b8;
			} else {
				break 'b8;
			}
		}
		'b11: {
			v74 = v62;
			v75 = and_r(v2, v74);
			v77 = lda_u64(add64(a0, splat64(176u64 as u64)), v75);
			v79 = and_r(v62, ne64(v77, splat64(0u64 as u64)));
			v80 = v79;
			v81 = and_r(v2, v80);
			v83 = lda_u64(add64(a0, splat64(184u64 as u64)), v81);
			v85 = lda_u32(add64(v83, splat64(8u64 as u64)), v81);
			v87 = and_r(v79, cne_r(v85, splat(0u32 as u32)));
			v88 = v87;
			v89 = and_r(v2, v88);
			v90 = any(&v89);
			if v90 {
				v92 = i8e89f83a43156002(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v89, a0, a1, a2);
				v94 = bsl_r(v89, ceq_r(v92, R([vdupq_n_u32(0); 1])), v87);
				v97 = v94;
				break 'b11;
			} else {
				v97 = v87;
				break 'b11;
			}
		}
		'b14: {
			v98 = v97;
			v99 = and_r(v2, v98);
			v100 = any(&v99);
			if v100 {
				v102 = lda_u64(a1, v99);
				{ let a = l64(add64(v102, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v99); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				break 'b14;
			} else {
				break 'b14;
			}
		}
		v107 = lda_u64(a1, v2);
		v109 = lda_u32(add64(a1, splat64(44u64 as u64)), v2);
		v112 = add64(v107, cat_w(add_r(v109, v32), R([vdupq_n_u32(0); 1])));
		v113 = v48;
		v114 = bic_r(v2, v113);
		sta_u32(v112, v2, bsl_r(v114, splat(4294967295u32 as u32), v40));
		return ;
	} else {
		i1915da15176c0237(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, v22, a2);
		return ;
	}
}

/// `clif_rows_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ef08973f976084a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v46: bool;
	let mut v56: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	'b5: {
		v3 = k;
		v12 = add_r(a1, splat(4u32 as u32));
		v15 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v12), 1);
		v16 = add_r(a1, splat(20u32 as u32));
		v19 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v16), 1);
		v21 = and_r(clt_r(a2, v15), splat(1));
		v28 = cne_r(and_r(and_r(v21, and_r(clt_r(splat(a3 as u32), v19), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
		v29 = and_r(v3, v28);
		v30 = bic_r(v3, v28);
		v31 = any(&v29);
		if v31 {
			'b6: {
				v33 = ib4f229a510a30cc4(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, a0, a1, a2, a3);
				v34 = bsl_r(v29, v33, splat(0u32 as u32));
				v35 = i93e654400e83ef09(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, a0, a1, a3);
				v39 = cne_r(and_r(ceq_r(v35, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v40 = and_r(v29, v39);
				v41 = bic_r(v29, v39);
				v42 = any(&v40);
				if v42 {
					v48 = lo::<1, 2>(a4);
					v49 = cat_w(v34, R([vdupq_n_u32(0); 1]));
					ie0fe530915cb73a6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v40, a0, v49, cat_w(v48, R([vdupq_n_u32(0); 1])));
					v52 = bsl_r(v40, splat(1u32 as u32), splat(0u32 as u32));
					v55 = v52;
					break 'b6;
				} else {
					v55 = splat(0u32 as u32);
					break 'b6;
				}
			}
			'b12: {
				v56 = any(&v41);
				if v56 {
					ia60904daa27aeb85(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v41, a0, cat_w(v34, R([vdupq_n_u32(0); 1])), a4);
					v60 = bsl_r(v41, splat(1u32 as u32), v55);
					v63 = v60;
					break 'b12;
				} else {
					v63 = v55;
					break 'b12;
				}
			}
			v64 = bsl_r(v29, v63, splat(0u32 as u32));
			v45 = v64;
			break 'b5;
		} else {
			v45 = splat(0u32 as u32);
			break 'b5;
		}
	}
	'b11: {
		v46 = any(&v30);
		if v46 {
			v68 = i5bbf7ee7d3712829(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v30, a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), 1u32);
			v69 = bsl_r(v30, splat(0u32 as u32), v45);
			v72 = v69;
			break 'b11;
		} else {
			v72 = v45;
			break 'b11;
		}
	}
	return v72;
}

/// `merge_segments_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f12d204994ed971(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 55296);
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v53);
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
				i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v61, v64, false);
				v109 = fla(cx.fp as u64 + 57856, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 57856), iota(0), 208), &v94, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v94, 208);
				v112 = fla(cx.fp as u64 + 33280, 64);
				v113 = v61.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, splat(v114 as u32));
				v116 = fla(cx.fp as u64 + 20172, 208);
				v117 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v118 = fla(cx.fp as u64 + 35328, 64);
				v119 = (l64(v115)[first(&v94)] as u64);
				v121 = eq64(v115, splat64(v119 as u64));
				v122 = bic_r(v94, v121);
				v123 = any(&v122);
				if v123 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v115, v117);
					v127 = fla(cx.fp as u64 + 41472, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 41472), iota(0), 64), &v94, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v119, v117);
					v131 = fla(cx.fp as u64 + 41472, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 41472), iota(0), 64), &v94, 64);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v94, 64);
			v135 = (((v113 as u64)) as *const u32).read_unaligned();
			v136 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, splat(v135 as u32));
			ic18bdde2c311609e(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v106, v112, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `drop_parts_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f476e4214676611(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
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
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = ib66ce543853914af(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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

/// `merge_ranges_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f7ce61ee9fcafbd(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: u64;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a3)[first(&v2)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = fla(cx.fp as u64 + 7424, 208);
				v25 = fla(cx.fp as u64 + 14080, 208);
				v26 = any(&v16);
				if v26 {
					i4c302e6cdbd9fd37(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, false);
					v33 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v13, a1, a2, false);
					v37 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v41 = fla(cx.fp as u64 + 20736, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7628, 208);
				v46 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v47 = fla(cx.fp as u64 + 22784, 64);
				v48 = (l64(v44)[first(&v2)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v2, v50);
				v52 = any(&v51);
				if v52 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v44, v46);
					v55 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v48, v46);
					v59 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
			v63 = (((v42 as u64)) as *const u32).read_unaligned();
			v64 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v63 as u32));
			v65 = fla(cx.fp as u64 + 39424, 64);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
			v67 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v69 = lda_u32(add64(v67, splat64(8u64 as u64)), v2);
			v71 = cne_r(v69, splat(0u32 as u32));
			v72 = bic_r(v2, v71);
			v73 = any(&v72);
			if v73 {
				'b14: {
					v75 = fla(cx.fp as u64 + 39424, 208);
					cpy(at((cx.fp as u64 + 39424), iota(0), 208), at((cx.fp as u64 + 7424), iota(0), 208), &v72, 208);
					v77 = fla(cx.fp as u64 + 39608, 208);
					v78 = ld_u64(((cx.fp as u64 + 39608)) as *const u8, iota(0), 208);
					v80 = lda_u32(add64(v78, splat64(0u64 as u64)), v72);
					v81 = add_r(v80, splat(8u32 as u32));
					v82 = fla(cx.fp as u64 + 25088, 216);
					v83 = (l64(v24)[first(&v72)] as u64);
					v85 = eq64(v24, splat64(v83 as u64));
					v86 = bic_r(v72, v85);
					v87 = any(&v86);
					if v87 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v24);
						v91 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v72, 216);
						break 'b14;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v83);
						v95 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v72, 216);
						break 'b14;
					}
				}
				'b17: {
					v98 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v99 = fla(cx.fp as u64 + 32000, 216);
					if v87 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v24);
						v102 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v72, 216);
						break 'b17;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v83);
						v106 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v72, 216);
						break 'b17;
					}
				}
				v110 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v111 = add_r(v98, v110);
				cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v72, 64);
				v113 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v115 = lda_u32(add64(v113, splat64(4u64 as u64)), v72);
				v116 = mul_r(v111, v115);
				v118 = cgt_r(v81, v116);
				v119 = bic_r(v72, v118);
				v121 = bsl_r(v72, bsl_r(v119, v116, v81), splat(0u32 as u32));
				v30 = v121;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = i2b03ca423197278d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `consolidate_enc_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fd5722cb0f2d450(cx: Cx) {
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
	i71d54b63953d4990(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fe660e174367771(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<1>;
	let mut v18: u32;
	let mut v22: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v119: R<2>;
	'b4: {
		v3 = k;
		v10 = 0u32;
		v13 = R([vdupq_n_u32(0); 1]);
		v18 = (a4 as u32);
		v22 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v22 != 0u64)) as i32)) != (0i64 as i32))) {
			(v38, v39, v40, v41, v42, v43, v44, v45) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(v10 as u32), splat(v10 as u32), splat(0u32 as u32), splat(0u32 as u32), v13);
			'l3: loop {
				'b7: {
					v46 = add_r(v39, splat(8u32 as u32));
					v49 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v46), 1);
					v50 = add_r(v39, splat(144u32 as u32));
					v53 = ld_u64(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v50), 1);
					v54 = bsl_w(v38, v53, v40);
					v56 = and_r(clt_r(a2, v49), splat(1));
					v63 = cne_r(and_r(and_r(v56, and_r(ne64(v54, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v64 = and_r(v38, v63);
					v65 = bic_r(v38, v63);
					v66 = any(&v64);
					if v66 {
						v68 = add_r(v39, splat(4u32 as u32));
						v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v68), 1);
						v74 = cne_r(and_r(v71, splat(64u32 as u32)), splat(0u32 as u32));
						v75 = and_r(v64, v74);
						v76 = bic_r(v64, v74);
						v78 = bsl_r(v76, v39, bsl_r(v75, splat(v18 as u32), v41));
						v80 = add_r(v78, (lo::<1, 2>(v54)));
						v81 = add_r(v39, splat(152u32 as u32));
						v84 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v81), 1);
						v85 = add_r(v39, splat(160u32 as u32));
						v88 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v85), 1);
						v90 = and_r(ne64(v84, splat64(0u64 as u64)), splat(1));
						v94 = and_r(and_r(v90, and_r(clt_r(a2, v88), splat(1))), splat(0xff));
						v96 = add_r(v39, (lo::<1, 2>(v84)));
						v99 = cne_r(v94, splat((0i64 as i32) as u32));
						v100 = and_r(v64, v99);
						v101 = bic_r(v64, v99);
						v103 = bsl_r(v101, v80, bsl_r(v100, v96, v42));
						v104 = bsl_r(v64, v103, v39);
						(v107, v108, v109) = (v104, v78, v103);
						break 'b7;
					} else {
						(v107, v108, v109) = (v39, v41, v42);
						break 'b7;
					}
				}
				v110 = bsl_r(v65, v107, v43);
				v111 = bsl_r(v65, v49, v44);
				v112 = orr_r(v45, v65);
				v113 = bic_r(v38, v112);
				v114 = any(&v113);
				if v114 {
					(v38, v39, v40, v41, v42, v43, v44, v45) = (v113, v107, v54, v108, v109, v110, v111, v112);
					continue 'l3;
				} else {
					v117 = sub_r(a2, v111);
					v119 = ic2892f349fd69630(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, add_r(v110, splat(40u32 as u32)), v117, a3);
					v36 = v119;
					break 'b4;
				}
			}
		} else {
			v31 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = sub_r(a2, splat(v31 as u32));
			v34 = ic2892f349fd69630(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, splat(a1.wrapping_add(40u32) as u32), v32, a3);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `wv_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ff94832e40a6a22(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v10: i64;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v60: R<1>;
	let mut v65: R<2>;
	'b5: {
		v1 = k;
		v10 = 0i64;
		v13 = (l64(a0)[first(&v1)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a3)[first(&v1)] as u64);
		v24 = eq64(a3, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v31 = lda_u32(add64(a0, cat_w(a5, R([vdupq_n_u32(0); 1]))), v1);
				v33 = ceq_r(v31, splat(2u32 as u32));
				v34 = and_r(v1, v33);
				v35 = bic_r(v1, v33);
				v36 = any(&v34);
				if v36 {
					v45 = lda_u32(add64(a0, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v34);
					v46 = ie9fa30d2e1007dc2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, a1, a2, a3, a4, v45);
					v49 = v46;
					break 'b6;
				} else {
					v49 = splat64(v10 as u64);
					break 'b6;
				}
			}
			v50 = any(&v35);
			if v50 {
				v55 = lda_u32(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v35);
				v56 = cat_w(v55, R([vdupq_n_u32(0); 1]));
				v60 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v35);
				v65 = bsl_w(v35, orr_r(v56, shl64(cat_w(v60, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v49);
				v40 = v65;
				break 'b5;
			} else {
				v40 = v49;
				break 'b5;
			}
		} else {
			v38 = if6a37cb3f02866cb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, v17, a2, v22, a4, a5);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `k0_pass_place_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i100059430571f910(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v5: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	'b5: {
		v5 = k;
		v15 = (l64(a0)[first(&v5)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v5, v17);
		v19 = (l64(a3)[first(&v5)] as u64);
		v21 = eq64(a3, splat64(v19 as u64));
		v22 = bic_r(v5, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			v27 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v28 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, splat(v27 as u32));
			v29 = (((a2 as u64)) as *const u64).read_unaligned();
			v31 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v5, a0, splat(((v29 as u32)) as u32));
			v33 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v34 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, splat(v33 as u32));
			v36 = lda_u64(add64(v31, splat64(328u64 as u64)), v5);
			v37 = lo::<1, 2>(v36);
			v39 = lda_u64(add64(v28, splat64(320u64 as u64)), v5);
			v41 = ne64(v39, splat64(18446744073709551615u64 as u64));
			v42 = bic_r(v5, v41);
			v43 = any(&v42);
			if v43 {
				v53 = lda_u32(add64(v28, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v37)), R([vdupq_n_u32(0); 1]))), v42);
				v54 = bsl_r(v42, v53, splat(0u32 as u32));
				v47 = v54;
				break 'b5;
			} else {
				v47 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v45 = i20f7c8327be34948(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v15, a1, a2, v19, a4, a5);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `shape_ix_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1049c0cb73743ca5(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: u32;
	let mut v27: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v29: u32;
	let mut v31: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v50: R<1>;
	let mut v56: R<1>;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a2)[first(&v0)] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v23 = 64u32.wrapping_add(a1.wrapping_mul(16u32));
			v27 = lda_u32(add64(a0, splat64(((v23.wrapping_add(4u32) as u64)) as u64)), v0);
			(v33, v34) = (v0, splat(0u32 as u32));
			'l3: loop {
				v35 = any(&v33);
				if v35 {
					v38 = clt_r(v34, v27);
					v39 = and_r(v33, v38);
					v40 = any(&v39);
					if v40 {
						v45 = add64(a2, mul64(cat_w(v34, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						v50 = lda_u8(add64(a0, cat_w(add_r(splat(v23.wrapping_add(8u32) as u32), v34), R([vdupq_n_u32(0); 1]))), v39);
						sta_u32(v45, v39, v50);
						if v40 {
							v56 = bsl_r(v39, add_r(v34, splat(1u32 as u32)), v34);
							(v33, v34) = (v39, v56);
							continue 'l3;
						} else {
							v31 = v27;
							break 'b4;
						}
					} else {
						v31 = v27;
						break 'b4;
					}
				} else {
					v31 = v27;
					break 'b4;
				}
			}
		} else {
			v29 = iea442454eaee5492(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, v15);
			v31 = splat(v29 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `consolidate_encwords`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1061337f463f4195(cx: Cx) {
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
	iaf667aa8362bfc64(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_source_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i106f28e3fded25ca(cx: Cx) {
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
	ifb25172f8c77e4b2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_semi_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10a8ee52fcf14849(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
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
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
		i2753dc19847efe6e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_head_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10acf41bda6b159c(cx: Cx) {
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
	ifbeb7ee8fbeabc66(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10cd748f4dedb862(cx: Cx) {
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
	i15b4f6815c226652(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `runs_claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11564c02fe6f01e1(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	'b5: {
		v3 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v9 = (l64(a0)[first(&v3)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v3, v11);
		v13 = any(&v12);
		if v13 {
			'b6: {
				v16 = lda_u32(add64(a0, splat64(332u64 as u64)), v3);
				v18 = { let a = l64(add64(a0, splat64(336u64 as u64))); let xs = words1(splat(a1 as u32)); let ys = [0; 8]; let b = bits(&v3); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v19 = add_r(v18, splat(a1 as u32));
				v21 = cgt_r(v19, v16);
				v22 = and_r(v3, v21);
				v23 = any(&v22);
				if v23 {
					v29 = add64(a0, splat64(340u64 as u64));
					v31 = cgt_r(v18, v16);
					v32 = bic_r(v22, v31);
					{ let a = l64(v29); let xs = words1(sub_r(v19, bsl_r(v32, v16, v18))); let ys = [0; 8]; let b = bits(&v22); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					(v38, v39) = (v22, 4294967295u32);
					break 'b6;
				} else {
					(v38, v39) = (v6, v7);
					break 'b6;
				}
			}
			v40 = bic_r(v3, v38);
			v41 = bsl_r(v40, v18, splat(v39 as u32));
			v27 = v41;
			break 'b5;
		} else {
			v25 = i409b5f9c9863f9d1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v9, a1);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `src_written`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i116016eac934e015(cx: Cx, k: R<1>, a0: u64) -> bool {
	let mut v6: R<1>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v31: bool;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v39: bool;
	let mut v42: bool;
	let mut v69: bool;
	let mut v70: u32;
	let mut v72: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v43: bool;
	let mut v60: u32;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v96: bool;
	let mut v99: bool;
	let mut v53: bool;
	let mut v51: bool;
	let mut v63: u32;
	let mut v85: bool;
	let mut v87: u32;
	let mut v101: bool;
	let mut v104: bool;
	let mut v58: bool;
	let mut v90: u32;
	let mut v108: bool;
	let mut v109: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: bool;
	'b4: {
		v6 = k;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = v18.wrapping_add(24u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v20)) {
			(v23, v24) = (0u32, true);
			'l3: loop {
				'b11: {
					v29 = (((v18.wrapping_add(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if v24 {
						'b14: {
							v39 = (v29 == 8u32);
							if v39 {
								v48 = v39;
								break 'b14;
							} else {
								v46 = (v29 == 16u32);
								v48 = v46;
								break 'b14;
							}
						}
						'b27: {
							if v48 {
								v53 = v48;
								break 'b27;
							} else {
								v51 = (v29 == 32u32);
								v53 = v51;
								break 'b27;
							}
						}
						if v53 {
							v42 = v53;
							break 'b11;
						} else {
							v58 = (((v29 & ((!6u32)))) == 1u32);
							v42 = v58;
							break 'b11;
						}
					} else {
						v42 = v24;
						break 'b11;
					}
				}
				v43 = any(&v6);
				if v43 {
					v60 = v23.wrapping_add(1u32);
					if v43 {
						v63 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v60 < v63)) {
							(v23, v24) = (v60, v42);
							continue 'l3;
						} else {
							v31 = v42;
							break 'b4;
						}
					} else {
						v31 = v42;
						break 'b4;
					}
				} else {
					v31 = v42;
					break 'b4;
				}
			}
		} else {
			v31 = true;
			break 'b4;
		}
	}
	'b13: {
		v33 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v34)) {
			(v69, v70) = (false, 0u32);
			'l12: loop {
				'b25: {
					if v69 {
						v84 = v69;
						break 'b25;
					} else {
						v81 = (((v18.wrapping_add(((64u32.wrapping_add(v70.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
						v82 = (v81 == 32u32);
						v84 = v82;
						break 'b25;
					}
				}
				v85 = any(&v6);
				if v85 {
					v87 = v70.wrapping_add(1u32);
					if v85 {
						v90 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v87 < v90)) {
							(v69, v70) = (v84, v87);
							continue 'l12;
						} else {
							v72 = v84;
							break 'b13;
						}
					} else {
						v72 = v84;
						break 'b13;
					}
				} else {
					v72 = v84;
					break 'b13;
				}
			}
		} else {
			v72 = false;
			break 'b13;
		}
	}
	'b26: {
		if v31 {
			v96 = (v33 <= 3u32);
			v99 = v96;
			break 'b26;
		} else {
			v99 = v31;
			break 'b26;
		}
	}
	'b40: {
		if v99 {
			'b43: {
				v101 = (v33 == 2u32);
				if v101 {
					v108 = v72;
					break 'b43;
				} else {
					v108 = v101;
					break 'b43;
				}
			}
			v109 = (!v108);
			v104 = v109;
			break 'b40;
		} else {
			v104 = v99;
			break 'b40;
		}
	}
	'b46: {
		if v104 {
			v112 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v113 = (v112 <= 16u32);
			v116 = v113;
			break 'b46;
		} else {
			v116 = v104;
			break 'b46;
		}
	}
	return v116;
}

/// `consolidate_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i117e4bd1150f70b5(cx: Cx) {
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
	ibb140b32d1f7fdc7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

