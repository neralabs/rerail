//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_open`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i847fc04ba1d5914d(cx: Cx) {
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
	let mut v41: u64;
	let mut v42: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v58: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v95: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: u64;
	let mut v125: u32;
	let mut v126: bool;
	let mut v140: R<1>;
	let mut v137: u32;
	let mut v138: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v141: bool;
	let mut v149: R<1>;
	let mut v145: u32;
	let mut v147: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: u64;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v157: u32;
	let mut v151: i32;
	let mut v153: R<1>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v190: u32;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: u64;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v198: u32;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v201: u32;
	let mut v204: u32;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: u32;
	let mut v228: u32;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: u32;
	let mut v229: R<2>;
	let mut v230: u64;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v233: u32;
	let mut v234: R<1>;
	let mut v235: u32;
	let mut v240: R<2>;
	let mut v245: R<1>;
	let mut v246: u32;
	let mut v247: R<1>;
	let mut v243: R<2>;
	let mut v285: R<1>;
	let mut v286: u32;
	let mut v287: R<1>;
	let mut v426: u32;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: u32;
	let mut v450: u32;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: u32;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: u32;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v438: R<1>;
	let mut v440: R<2>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: u32;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v263: R<1>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v270: u32;
	let mut v272: R<2>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v458: R<2>;
	let mut v463: R<1>;
	let mut v464: u32;
	let mut v465: R<1>;
	let mut v461: R<2>;
	let mut v503: R<1>;
	let mut v504: u32;
	let mut v505: R<1>;
	let mut v644: R<2>;
	let mut v645: u64;
	let mut v646: R<1>;
	let mut v647: u32;
	let mut v648: R<1>;
	let mut v649: u32;
	let mut v655: R<2>;
	let mut v656: u64;
	let mut v657: R<1>;
	let mut v658: u32;
	let mut v659: R<1>;
	let mut v660: u32;
	let mut v666: R<2>;
	let mut v667: u64;
	let mut v670: R<2>;
	let mut v671: u64;
	let mut v674: R<2>;
	let mut v675: u64;
	let mut v676: R<2>;
	let mut v677: R<1>;
	let mut v678: u32;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v283: bool;
	let mut v310: R<2>;
	let mut v311: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: u32;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v517: u32;
	let mut v412: R<1>;
	let mut v481: R<1>;
	let mut v483: R<2>;
	let mut v486: R<2>;
	let mut v487: R<1>;
	let mut v488: u32;
	let mut v490: R<2>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v523: R<1>;
	let mut v524: bool;
	let mut v688: R<2>;
	let mut v689: u64;
	let mut v691: u32;
	let mut v693: R<1>;
	let mut v696: R<1>;
	let mut v417: R<2>;
	let mut v418: R<1>;
	let mut v419: u32;
	let mut v420: u32;
	let mut v421: u32;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v336: R<1>;
	let mut v337: u32;
	let mut v338: R<1>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v501: bool;
	let mut v528: R<2>;
	let mut v529: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: bool;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v349: u32;
	let mut v630: R<1>;
	let mut v701: R<2>;
	let mut v703: u32;
	let mut v704: R<2>;
	let mut v706: R<2>;
	let mut v707: u64;
	let mut v709: u32;
	let mut v710: R<2>;
	let mut v711: u64;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: u64;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: bool;
	let mut v353: R<2>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v361: R<2>;
	let mut v362: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v393: u32;
	let mut v368: R<2>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v377: R<2>;
	let mut v381: u32;
	let mut v635: R<2>;
	let mut v636: R<1>;
	let mut v637: u32;
	let mut v638: u32;
	let mut v639: u32;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v542: R<1>;
	let mut v544: R<1>;
	let mut v554: R<1>;
	let mut v555: u32;
	let mut v556: R<1>;
	let mut v724: R<2>;
	let mut v728: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v384: u32;
	let mut v385: u32;
	let mut v557: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v566: R<1>;
	let mut v567: u32;
	let mut v732: u64;
	let mut v734: u64;
	let mut v735: u32;
	let mut v736: bool;
	let mut v388: u64;
	let mut v389: u32;
	let mut v391: u32;
	let mut v571: R<2>;
	let mut v572: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v579: R<2>;
	let mut v580: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v611: u32;
	let mut v586: R<2>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v595: R<2>;
	let mut v599: u32;
	let mut v744: R<1>;
	let mut v740: u32;
	let mut v742: R<1>;
	let mut v404: u32;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v602: u32;
	let mut v603: u32;
	let mut v746: i32;
	let mut v606: u64;
	let mut v607: u32;
	let mut v609: u32;
	let mut v750: R<2>;
	let mut v751: bool;
	let mut v622: u32;
	let mut v758: R<2>;
	let mut v762: R<2>;
	let mut v754: u32;
	let mut v755: bool;
	let mut v773: R<1>;
	let mut v769: u32;
	let mut v771: R<1>;
	let mut v775: i32;
	let mut v779: R<2>;
	let mut v780: bool;
	let mut v784: R<2>;
	let mut v788: R<2>;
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
		v41 = (cx.tg as u64 + 0);
		v42 = 0u32;
		v52 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v54 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v58 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v62 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v58 >= v62)) {
				return;
			} else {
				v67 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v72 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v67 >= v72)) {
					return;
				} else {
					v76 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v81 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v76 >= v81)) {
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
	v86 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v87 = iota(cx.lid0);
	v88 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v89 = (cx.fp as u64 + 16896);
	v90 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v92 = (cx.fp as u64 + 101376);
	{ let f = [(v92 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v90 as u64) as *mut u8, 176); }
	{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v89 as u64) as *mut u8, 176); }
	v95 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v14, v12, v86);
	if ((v95 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v99 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v14, v12, v95);
			v103 = v10.wrapping_add((((v95.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v106 = v11.wrapping_add(((v95.wrapping_mul(v54) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = v13.wrapping_add(v112);
			v114 = v14.wrapping_add(v112);
			v115 = v86.wrapping_sub(v99);
			v117 = ceq_r(v87, splat(0u32 as u32));
			v118 = any(&v117);
			if v118 {
				'b17: {
					v120 = v41.wrapping_add(0u64);
					v125 = (((v113.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v126 = (v115 >= v125);
					if v126 {
						v140 = splat(if v126 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v137 = (((v114.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v138 = (v137 != 0u32);
							if v138 {
								v149 = splat(if v138 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v145 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v117, splat(if ((v145 != 0u32)) { u32::MAX } else { 0 }), splat(if v138 { u32::MAX } else { 0 }));
								v149 = v147;
								break 'b24;
							}
						}
						v151 = (words1(and_r(v149, splat(1)))[first(&v117)] as i32);
						v153 = bsl_r(v117, splat(if ((v151 != 0)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
						v140 = v153;
						break 'b17;
					}
				}
				'b27: {
					v141 = (words1(v140)[first(&v117)] != 0);
					if v141 {
						v157 = 1u32;
						break 'b27;
					} else {
						v157 = 0u32;
						break 'b27;
					}
				}
				(((v120 as u64)) as *mut u32).write_unaligned(v157);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v131 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v132 = (v131 != 0u32);
		if v132 {
			return;
		} else {
			'b28: {
				v161 = fla(cx.fp as u64 + 29184, 208);
				v162 = fla(cx.fp as u64 + 35840, 208);
				i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v89, v103, v106, true);
				v164 = fla(cx.fp as u64 + 103936, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 103936), iota(0), 208), &v8, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v8, 208);
				v167 = fla(cx.fp as u64 + 42496, 64);
				v168 = v103.wrapping_add(4u64);
				v169 = (((v168 as u64)) as *const u32).read_unaligned();
				v170 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v89, splat(v169 as u32));
				v171 = fla(cx.fp as u64 + 29388, 208);
				v172 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v173 = (((cx.fp as u64 + 29388).wrapping_add(first(&v8) as u64 * 208)) as *const u32).read_unaligned();
				v174 = fla(cx.fp as u64 + 44544, 64);
				v175 = (l64(v170)[first(&v8)] as u64);
				v177 = eq64(v170, splat64(v175 as u64));
				v178 = bic_r(v8, v177);
				v179 = any(&v178);
				if v179 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v170, splat(v173 as u32));
					v182 = fla(cx.fp as u64 + 87552, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 87552), iota(0), 64), &v8, 64);
					break 'b28;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v175, splat(v173 as u32));
					v186 = fla(cx.fp as u64 + 87552, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 87552), iota(0), 64), &v8, 64);
					break 'b28;
				}
			}
			'b32: {
				cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v8, 64);
				v190 = (((v168 as u64)) as *const u32).read_unaligned();
				v191 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v89, splat(v190 as u32));
				v192 = fla(cx.fp as u64 + 84480, 64);
				cpy(at((cx.fp as u64 + 84480), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v8, 64);
				v194 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
				v195 = (((cx.fp as u64 + 84480).wrapping_add(first(&v8) as u64 * 64)) as *const u64).read_unaligned();
				v196 = fla(cx.fp as u64 + 84508, 64);
				v197 = ld_u32(((cx.fp as u64 + 84508)) as *const u8, iota(0), 64);
				v198 = (((cx.fp as u64 + 84508).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				v199 = fla(cx.fp as u64 + 84492, 64);
				v200 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
				v201 = (((cx.fp as u64 + 84492).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v201)) {
					(v204, v205, v206, v207, v208, v209, v210) = (0u32, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), 0u32);
					'l31: loop {
						'b49: {
							v211 = add_r(splat(v204 as u32), v87);
							v213 = clt_r(v211, splat(v201 as u32));
							v214 = bic_r(v8, v213);
							v216 = add_r(splat(v198 as u32), mul_r(splat(4u32 as u32), v211));
							v218 = add64(splat64(v195 as u64), cat_w(v216, R([vdupq_n_u32(0); 1])));
							v219 = ld_u32(base_on(&v213, 0u64.wrapping_add((v195 as u64))), ix_on(v213, v216), 1);
							v221 = bsl_r(v214, splat(0u32 as u32), bsl_r(v213, v219, v205));
							v222 = fla(cx.fp as u64 + 91136, 8);
							v223 = and_r(v87, splat(7));
							v224 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-3))));
							v225 = v88.checked_div(8u32).unwrap_or(0);
							if ((v225 <= 1u32)) {
								v240 = fla(cx.fp as u64 + 94208, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(8 * r), v.0[r]); } }
								(v245, v246, v247) = (v221, 1u32, v206);
								'l37: loop {
									v248 = { let v = words1(v245); let l = words1(splat(v246 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v249 = iota(cx.lid0 % 32);
									v251 = cge_r(v249, splat(v246 as u32));
									v252 = bic_r(v8, v251);
									v254 = bsl_r(v252, v245, bsl_r(v251, v248, v247));
									v256 = cge_r(v223, splat(v246 as u32));
									v258 = bsl_r(v256, add_r(v245, v254), v245);
									v259 = v246.wrapping_shl(1u32 as u32);
									if ((v259 < 8u32)) {
										(v245, v246, v247) = (v258, v259, v254);
										continue 'l37;
									} else {
										v263 = { let v = words1(v258); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v263; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(8 * r), v.0[r]); } }
										v265 = fla(cx.fp as u64 + 93952, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v258, v221), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v268 = fla(cx.fp as u64 + 93956, 8);
										v269 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
										v270 = (((cx.fp as u64 + 94208).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v270 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v272 = fla(cx.fp as u64 + 95232, 8);
										cpy(at((cx.fp as u64 + 95232), iota(0), 8), at((cx.fp as u64 + 93952), iota(0), 8), &v8, 8);
										(v275, v276, v277, v278) = (v254, v207, v208, v209);
										break 'b49;
									}
								}
							} else {
								v243 = fla(cx.fp as u64 + 94208, 4);
								(v285, v286, v287) = (v221, 1u32, v207);
								'l38: loop {
									v288 = { let v = words1(v285); let l = words1(splat(v286 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v289 = iota(cx.lid0 % 32);
									v291 = cge_r(v289, splat(v286 as u32));
									v292 = bic_r(v8, v291);
									v294 = bsl_r(v292, v285, bsl_r(v291, v288, v287));
									v296 = cge_r(v223, splat(v286 as u32));
									v298 = bsl_r(v296, add_r(v285, v294), v285);
									v299 = v286.wrapping_shl(1u32 as u32);
									if ((v299 < 8u32)) {
										(v285, v286, v287) = (v298, v299, v294);
										continue 'l38;
									} else {
										'b57: {
											{ let v: R<1> = v298; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(8 * r), v.0[r]); } }
											v305 = ceq_r(v223, splat(7u32 as u32));
											v306 = any(&v305);
											if v306 {
												v310 = add64(splat64(v41 as u64), mul64(cat_w(v224, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v311 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
												{ let i = words1(v224); stj_u32(v305, v311, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b91: {
											if ((v225 <= 8u32)) {
												v319 = clt_r(v223, splat(v225 as u32));
												v320 = bic_r(v8, v319);
												v324 = ld_u32(base_on(&v319, 0u64.wrapping_add((v41 as u64))), ix_on(v319, v223), 4);
												v326 = bsl_r(v320, splat(0u32 as u32), bsl_r(v319, v324, v208));
												(v336, v337, v338) = (v326, 1u32, v209);
												'l73: loop {
													v339 = { let v = words1(v336); let l = words1(splat(v337 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v341 = cge_r(v289, splat(v337 as u32));
													v342 = bic_r(v8, v341);
													v344 = bsl_r(v342, v336, bsl_r(v341, v339, v338));
													v346 = cge_r(v223, splat(v337 as u32));
													v348 = bsl_r(v346, add_r(v336, v344), v336);
													v349 = v337.wrapping_shl(1u32 as u32);
													if ((v349 < 8u32)) {
														(v336, v337, v338) = (v348, v349, v344);
														continue 'l73;
													} else {
														v353 = fla(cx.fp as u64 + 93952, 8);
														v354 = sub_r(v348, v326);
														v356 = { let v = words1(v354); let l = words1(and_r(v224, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v357 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v356, v357), v221), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v361 = fla(cx.fp as u64 + 93956, 8);
														v362 = { let v = words1(v348); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v362, |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v329, v330) = (v326, v344);
														break 'b91;
													}
												}
											} else {
												'b85: {
													if v118 {
														'b94: {
															if v118 {
																if ((0u32 < v225)) {
																	(v384, v385) = (0u32, 0u32);
																	'l101: loop {
																		v388 = v41.wrapping_add((((v384 as u64)).wrapping_mul(4u64)));
																		v389 = (((v388 as u64)) as *const u32).read_unaligned();
																		(((v388 as u64)) as *mut u32).write_unaligned(v385);
																		v391 = v385.wrapping_add(v389);
																		if v118 {
																			v404 = v384.wrapping_add(1u32);
																			if v118 {
																				if ((v404 < v225)) {
																					(v384, v385) = (v404, v391);
																					continue 'l101;
																				} else {
																					v393 = v391;
																					break 'b94;
																				}
																			} else {
																				v393 = v391;
																				break 'b94;
																			}
																		} else {
																			v393 = v391;
																			break 'b94;
																		}
																	}
																} else {
																	v393 = 0u32;
																	break 'b94;
																}
															} else {
																v393 = 0u32;
																break 'b94;
															}
														}
														(((v41.wrapping_add((((v225 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v393);
														break 'b85;
													} else {
														break 'b85;
													}
												}
												v368 = fla(cx.fp as u64 + 93952, 8);
												v372 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v224, 4);
												v373 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v372, v373), v221), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v377 = fla(cx.fp as u64 + 93956, 8);
												v381 = (((v41.wrapping_add((((v225 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v381 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v329, v330) = (v208, v209);
												break 'b91;
											}
										}
										v332 = fla(cx.fp as u64 + 93952, 8);
										v333 = fla(cx.fp as u64 + 95232, 8);
										cpy(at((cx.fp as u64 + 95232), iota(0), 8), at((cx.fp as u64 + 93952), iota(0), 8), &v8, 8);
										(v275, v276, v277, v278) = (v206, v294, v329, v330);
										break 'b49;
									}
								}
							}
						}
						'b64: {
							v279 = fla(cx.fp as u64 + 95232, 8);
							v280 = fla(cx.fp as u64 + 91392, 8);
							cpy(at((cx.fp as u64 + 91392), iota(0), 8), at((cx.fp as u64 + 95232), iota(0), 8), &v8, 8);
							cpy(at((cx.fp as u64 + 91136), iota(0), 8), at((cx.fp as u64 + 91392), iota(0), 8), &v8, 8);
							v283 = any(&v213);
							if v283 {
								v412 = ld_u32(((cx.fp as u64 + 91136)) as *const u8, iota(0), 8);
								{ let i = words1(v216); stj_u32(v213, add_r(splat(v210 as u32), v412), |j| ((0u64.wrapping_add((v195 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b64;
							} else {
								break 'b64;
							}
						}
						v417 = fla(cx.fp as u64 + 91140, 8);
						v418 = ld_u32(((cx.fp as u64 + 91140)) as *const u8, iota(0), 8);
						v419 = (((cx.fp as u64 + 91140).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
						v420 = v210.wrapping_add(v419);
						v421 = v204.wrapping_add(v88);
						if ((v421 < v201)) {
							(v204, v205, v206, v207, v208, v209, v210) = (v421, v221, v275, v276, v277, v278, v420);
							continue 'l31;
						} else {
							v228 = v420;
							break 'b32;
						}
					}
				} else {
					v228 = 0u32;
					break 'b32;
				}
			}
			'b40: {
				v229 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
				v230 = (((cx.fp as u64 + 84480).wrapping_add(first(&v8) as u64 * 64)) as *const u64).read_unaligned();
				v231 = fla(cx.fp as u64 + 84512, 64);
				v232 = ld_u32(((cx.fp as u64 + 84512)) as *const u8, iota(0), 64);
				v233 = (((cx.fp as u64 + 84512).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				v234 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
				v235 = (((cx.fp as u64 + 84492).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v235)) {
					(v426, v427, v428, v429, v430, v431, v432) = (0u32, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), 0u32);
					'l39: loop {
						'b67: {
							v433 = add_r(splat(v426 as u32), v87);
							v435 = clt_r(v433, splat(v235 as u32));
							v436 = bic_r(v8, v435);
							v438 = add_r(splat(v233 as u32), mul_r(splat(4u32 as u32), v433));
							v440 = add64(splat64(v230 as u64), cat_w(v438, R([vdupq_n_u32(0); 1])));
							v441 = ld_u32(base_on(&v435, 0u64.wrapping_add((v230 as u64))), ix_on(v435, v438), 1);
							v443 = bsl_r(v436, splat(0u32 as u32), bsl_r(v435, v441, v427));
							v444 = fla(cx.fp as u64 + 91136, 8);
							v445 = and_r(v87, splat(7));
							v446 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-3))));
							v447 = v88.checked_div(8u32).unwrap_or(0);
							if ((v447 <= 1u32)) {
								v458 = fla(cx.fp as u64 + 94208, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(8 * r), v.0[r]); } }
								(v463, v464, v465) = (v443, 1u32, v428);
								'l52: loop {
									v466 = { let v = words1(v463); let l = words1(splat(v464 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v467 = iota(cx.lid0 % 32);
									v469 = cge_r(v467, splat(v464 as u32));
									v470 = bic_r(v8, v469);
									v472 = bsl_r(v470, v463, bsl_r(v469, v466, v465));
									v474 = cge_r(v445, splat(v464 as u32));
									v476 = bsl_r(v474, add_r(v463, v472), v463);
									v477 = v464.wrapping_shl(1u32 as u32);
									if ((v477 < 8u32)) {
										(v463, v464, v465) = (v476, v477, v472);
										continue 'l52;
									} else {
										v481 = { let v = words1(v476); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v481; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(8 * r), v.0[r]); } }
										v483 = fla(cx.fp as u64 + 93952, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v476, v443), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v486 = fla(cx.fp as u64 + 93956, 8);
										v487 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
										v488 = (((cx.fp as u64 + 94208).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v488 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v490 = fla(cx.fp as u64 + 95232, 8);
										cpy(at((cx.fp as u64 + 95232), iota(0), 8), at((cx.fp as u64 + 93952), iota(0), 8), &v8, 8);
										(v493, v494, v495, v496) = (v472, v429, v430, v431);
										break 'b67;
									}
								}
							} else {
								v461 = fla(cx.fp as u64 + 94208, 4);
								(v503, v504, v505) = (v443, 1u32, v429);
								'l53: loop {
									v506 = { let v = words1(v503); let l = words1(splat(v504 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v507 = iota(cx.lid0 % 32);
									v509 = cge_r(v507, splat(v504 as u32));
									v510 = bic_r(v8, v509);
									v512 = bsl_r(v510, v503, bsl_r(v509, v506, v505));
									v514 = cge_r(v445, splat(v504 as u32));
									v516 = bsl_r(v514, add_r(v503, v512), v503);
									v517 = v504.wrapping_shl(1u32 as u32);
									if ((v517 < 8u32)) {
										(v503, v504, v505) = (v516, v517, v512);
										continue 'l53;
									} else {
										'b78: {
											{ let v: R<1> = v516; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(8 * r), v.0[r]); } }
											v523 = ceq_r(v445, splat(7u32 as u32));
											v524 = any(&v523);
											if v524 {
												v528 = add64(splat64(v41 as u64), mul64(cat_w(v446, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v529 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
												{ let i = words1(v446); stj_u32(v523, v529, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b78;
											} else {
												break 'b78;
											}
										}
										'b111: {
											if ((v447 <= 8u32)) {
												v537 = clt_r(v445, splat(v447 as u32));
												v538 = bic_r(v8, v537);
												v542 = ld_u32(base_on(&v537, 0u64.wrapping_add((v41 as u64))), ix_on(v537, v445), 4);
												v544 = bsl_r(v538, splat(0u32 as u32), bsl_r(v537, v542, v430));
												(v554, v555, v556) = (v544, 1u32, v431);
												'l97: loop {
													v557 = { let v = words1(v554); let l = words1(splat(v555 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v559 = cge_r(v507, splat(v555 as u32));
													v560 = bic_r(v8, v559);
													v562 = bsl_r(v560, v554, bsl_r(v559, v557, v556));
													v564 = cge_r(v445, splat(v555 as u32));
													v566 = bsl_r(v564, add_r(v554, v562), v554);
													v567 = v555.wrapping_shl(1u32 as u32);
													if ((v567 < 8u32)) {
														(v554, v555, v556) = (v566, v567, v562);
														continue 'l97;
													} else {
														v571 = fla(cx.fp as u64 + 93952, 8);
														v572 = sub_r(v566, v544);
														v574 = { let v = words1(v572); let l = words1(and_r(v446, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v575 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v574, v575), v443), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v579 = fla(cx.fp as u64 + 93956, 8);
														v580 = { let v = words1(v566); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v580, |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v547, v548) = (v544, v562);
														break 'b111;
													}
												}
											} else {
												'b106: {
													if v118 {
														'b114: {
															if v118 {
																if ((0u32 < v447)) {
																	(v602, v603) = (0u32, 0u32);
																	'l118: loop {
																		v606 = v41.wrapping_add((((v602 as u64)).wrapping_mul(4u64)));
																		v607 = (((v606 as u64)) as *const u32).read_unaligned();
																		(((v606 as u64)) as *mut u32).write_unaligned(v603);
																		v609 = v603.wrapping_add(v607);
																		if v118 {
																			v622 = v602.wrapping_add(1u32);
																			if v118 {
																				if ((v622 < v447)) {
																					(v602, v603) = (v622, v609);
																					continue 'l118;
																				} else {
																					v611 = v609;
																					break 'b114;
																				}
																			} else {
																				v611 = v609;
																				break 'b114;
																			}
																		} else {
																			v611 = v609;
																			break 'b114;
																		}
																	}
																} else {
																	v611 = 0u32;
																	break 'b114;
																}
															} else {
																v611 = 0u32;
																break 'b114;
															}
														}
														(((v41.wrapping_add((((v447 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v611);
														break 'b106;
													} else {
														break 'b106;
													}
												}
												v586 = fla(cx.fp as u64 + 93952, 8);
												v590 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v446, 4);
												v591 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v590, v591), v443), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v595 = fla(cx.fp as u64 + 93956, 8);
												v599 = (((v41.wrapping_add((((v447 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v599 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v547, v548) = (v430, v431);
												break 'b111;
											}
										}
										v550 = fla(cx.fp as u64 + 93952, 8);
										v551 = fla(cx.fp as u64 + 95232, 8);
										cpy(at((cx.fp as u64 + 95232), iota(0), 8), at((cx.fp as u64 + 93952), iota(0), 8), &v8, 8);
										(v493, v494, v495, v496) = (v428, v512, v547, v548);
										break 'b67;
									}
								}
							}
						}
						'b86: {
							v497 = fla(cx.fp as u64 + 95232, 8);
							v498 = fla(cx.fp as u64 + 91392, 8);
							cpy(at((cx.fp as u64 + 91392), iota(0), 8), at((cx.fp as u64 + 95232), iota(0), 8), &v8, 8);
							cpy(at((cx.fp as u64 + 91136), iota(0), 8), at((cx.fp as u64 + 91392), iota(0), 8), &v8, 8);
							v501 = any(&v435);
							if v501 {
								v630 = ld_u32(((cx.fp as u64 + 91136)) as *const u8, iota(0), 8);
								{ let i = words1(v438); stj_u32(v435, add_r(splat(v432 as u32), v630), |j| ((0u64.wrapping_add((v230 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b86;
							} else {
								break 'b86;
							}
						}
						v635 = fla(cx.fp as u64 + 91140, 8);
						v636 = ld_u32(((cx.fp as u64 + 91140)) as *const u8, iota(0), 8);
						v637 = (((cx.fp as u64 + 91140).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
						v638 = v432.wrapping_add(v637);
						v639 = v426.wrapping_add(v88);
						if ((v639 < v235)) {
							(v426, v427, v428, v429, v430, v431, v432) = (v639, v443, v493, v494, v495, v496, v638);
							continue 'l39;
						} else {
							v450 = v638;
							break 'b40;
						}
					}
				} else {
					v450 = 0u32;
					break 'b40;
				}
			}
			'b54: {
				v451 = cne_r(v87, splat(0u32 as u32));
				v452 = v451;
				v453 = bic_r(v8, v452);
				v454 = any(&v453);
				if v454 {
					v644 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v645 = (((cx.fp as u64 + 84480).wrapping_add(first(&v453) as u64 * 64)) as *const u64).read_unaligned();
					v646 = ld_u32(((cx.fp as u64 + 84508)) as *const u8, iota(0), 64);
					v647 = (((cx.fp as u64 + 84508).wrapping_add(first(&v453) as u64 * 64)) as *const u32).read_unaligned();
					v648 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
					v649 = (((cx.fp as u64 + 84492).wrapping_add(first(&v453) as u64 * 64)) as *const u32).read_unaligned();
					(((v645.wrapping_add(((v647.wrapping_add(4u32.wrapping_mul(v649)) as u64))) as u64)) as *mut u32).write_unaligned(v228);
					v655 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v656 = (((cx.fp as u64 + 84480).wrapping_add(first(&v453) as u64 * 64)) as *const u64).read_unaligned();
					v657 = ld_u32(((cx.fp as u64 + 84512)) as *const u8, iota(0), 64);
					v658 = (((cx.fp as u64 + 84512).wrapping_add(first(&v453) as u64 * 64)) as *const u32).read_unaligned();
					v659 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
					v660 = (((cx.fp as u64 + 84492).wrapping_add(first(&v453) as u64 * 64)) as *const u32).read_unaligned();
					(((v656.wrapping_add(((v658.wrapping_add(4u32.wrapping_mul(v660)) as u64))) as u64)) as *mut u32).write_unaligned(v450);
					v666 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v667 = (((cx.fp as u64 + 84480).wrapping_add(first(&v453) as u64 * 64)) as *const u64).read_unaligned();
					(((v667.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v228);
					v670 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v671 = (((cx.fp as u64 + 84480).wrapping_add(first(&v453) as u64 * 64)) as *const u64).read_unaligned();
					(((v671.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v450);
					v674 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v675 = (((cx.fp as u64 + 84480).wrapping_add(first(&v453) as u64 * 64)) as *const u64).read_unaligned();
					v676 = fla(cx.fp as u64 + 84528, 64);
					v677 = ld_u32(((cx.fp as u64 + 84528)) as *const u8, iota(0), 64);
					v678 = (((cx.fp as u64 + 84528).wrapping_add(first(&v453) as u64 * 64)) as *const u32).read_unaligned();
					(((v675.wrapping_add(((v678.wrapping_add(4u32.wrapping_mul(v228)) as u64))) as u64)) as *mut u32).write_unaligned(v450);
					break 'b54;
				} else {
					break 'b54;
				}
			}
			'b70: {
				if v454 {
					cpy(at((cx.fp as u64 + 84480), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v453, 64);
					v688 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v689 = (((cx.fp as u64 + 84480).wrapping_add(first(&v453) as u64 * 64)) as *const u64).read_unaligned();
					v691 = (((v689.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v693 = bsl_r(v453, splat(if ((v691 != 0u32)) { u32::MAX } else { 0 }), v451);
					v696 = v693;
					break 'b70;
				} else {
					v696 = v451;
					break 'b70;
				}
			}
			v697 = v696;
			v698 = bic_r(v8, v697);
			v699 = any(&v698);
			if v699 {
				'b100: {
					v701 = fla(cx.fp as u64 + 46848, 104);
					v703 = (((v103.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v704 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v698, v89, splat(v703 as u32));
					cpy(at((cx.fp as u64 + 84480), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v698, 64);
					v706 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v707 = (((cx.fp as u64 + 84480).wrapping_add(first(&v698) as u64 * 64)) as *const u64).read_unaligned();
					v709 = (((v707.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v710 = fla(cx.fp as u64 + 50176, 104);
					v711 = (l64(v704)[first(&v698)] as u64);
					v713 = eq64(v704, splat64(v711 as u64));
					v714 = bic_r(v698, v713);
					v715 = (l64(v161)[first(&v698)] as u64);
					v717 = eq64(v161, splat64(v715 as u64));
					v718 = bic_r(v698, v717);
					v719 = orr_r(v714, v718);
					v720 = any(&v719);
					if v720 {
						iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v698, v704, v161, splat(v709 as u32));
						v724 = fla(cx.fp as u64 + 110080, 104);
						cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 110080), iota(0), 104), &v698, 104);
						break 'b100;
					} else {
						i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v698, v711, v715, splat(v709 as u32));
						v728 = fla(cx.fp as u64 + 110080, 104);
						cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 110080), iota(0), 104), &v698, 104);
						break 'b100;
					}
				}
				'b115: {
					cpy(at((cx.fp as u64 + 46848), iota(0), 104), at((cx.fp as u64 + 50176), iota(0), 104), &v698, 104);
					v732 = (l64(v191)[first(&v698)] as u64);
					i122a8681f01eb79b(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v698, v161, v167, v732, v701, 3u32, v114);
					v734 = v114.wrapping_add(360u64);
					v735 = (((v734 as u64)) as *const u32).read_unaligned();
					v736 = (v735 != 0u32);
					if v736 {
						v744 = splat(if v736 { u32::MAX } else { 0 });
						break 'b115;
					} else {
						v740 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v742 = bsl_r(v698, splat(if ((v740 != 0u32)) { u32::MAX } else { 0 }), splat(if v736 { u32::MAX } else { 0 }));
						v744 = v742;
						break 'b115;
					}
				}
				'b127: {
					v746 = (words1(and_r(v744, splat(1)))[first(&v698)] as i32);
					if ((!((v746 != 0)))) {
						'b130: {
							v750 = fla(cx.fp as u64 + 53504, 472);
							v751 = any(&v718);
							if v751 {
								i2a72fc2b1353a24a(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v698, v161, splat64(v732 as u64));
								v758 = fla(cx.fp as u64 + 121344, 472);
								cpy(at((cx.fp as u64 + 53504), iota(0), 472), at((cx.fp as u64 + 121344), iota(0), 472), &v698, 472);
								break 'b130;
							} else {
								i268835568741cfbf(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v698, v715, v732);
								v762 = fla(cx.fp as u64 + 121344, 472);
								cpy(at((cx.fp as u64 + 53504), iota(0), 472), at((cx.fp as u64 + 121344), iota(0), 472), &v698, 472);
								break 'b130;
							}
						}
						i4eb1c24a125183fa(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v698, v732, v750, v114);
						break 'b127;
					} else {
						break 'b127;
					}
				}
				'b135: {
					v754 = (((v734 as u64)) as *const u32).read_unaligned();
					v755 = (v754 != 0u32);
					if v755 {
						v773 = splat(if v755 { u32::MAX } else { 0 });
						break 'b135;
					} else {
						v769 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v771 = bsl_r(v698, splat(if ((v769 != 0u32)) { u32::MAX } else { 0 }), splat(if v755 { u32::MAX } else { 0 }));
						v773 = v771;
						break 'b135;
					}
				}
				v775 = (words1(and_r(v773, splat(1)))[first(&v698)] as i32);
				if ((!((v775 != 0)))) {
					'b140: {
						v779 = fla(cx.fp as u64 + 68608, 472);
						v780 = any(&v718);
						if v780 {
							i2a72fc2b1353a24a(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v698, v161, splat64(v732 as u64));
							v784 = fla(cx.fp as u64 + 121344, 472);
							cpy(at((cx.fp as u64 + 68608), iota(0), 472), at((cx.fp as u64 + 121344), iota(0), 472), &v698, 472);
							break 'b140;
						} else {
							i268835568741cfbf(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v698, v715, v732);
							v788 = fla(cx.fp as u64 + 121344, 472);
							cpy(at((cx.fp as u64 + 68608), iota(0), 472), at((cx.fp as u64 + 121344), iota(0), 472), &v698, 472);
							break 'b140;
						}
					}
					i270e20a5dfaa04b9(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v698, v161, v732, v779, v114);
					return;
				} else {
					return;
				}
			} else {
				return;
			}
		}
	}
}

/// `src_written`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84b53317617d931f(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v33: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v35: R<1>;
	let mut v51: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v68: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v72: R<1>;
	let mut v79: bool;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v81: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v83: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v106: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	'b4: {
		v6 = k;
		v9 = 0u32;
		v18 = (l64(a0)[first(&v6)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v6, v20);
		v22 = any(&v21);
		if v22 {
			(v29, v30, v31, v32) = (v6, splat(0u32 as u32), splat(v9 as u32), splat(if true { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v33 = any(&v29);
					if v33 {
						v41 = add64(a0, splat64(184u64 as u64));
						v42 = lda_u64(v41, v29);
						v44 = lda_u32(add64(v42, splat64(24u64 as u64)), v29);
						v46 = clt_r(v30, v44);
						v47 = and_r(v29, v46);
						v48 = any(&v47);
						if v48 {
							v51 = lda_u64(v41, v47);
							v56 = lda_u32(add64(v51, cat_w(add_r(splat(64u32 as u32), mul_r(v30, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v47);
							v57 = bsl_r(v47, v56, v31);
							v58 = ceq_r(v57, splat(8u32 as u32));
							v60 = orr_r(v58, ceq_r(v57, splat(16u32 as u32)));
							v62 = orr_r(v60, ceq_r(v57, splat(32u32 as u32)));
							v68 = bsl_r(v47, and_r(v32, orr_r(v62, ceq_r(and_r(v57, splat(((!6u32)) as u32)), splat(1u32 as u32)))), v32);
							if v48 {
								v72 = bsl_r(v47, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32) = (v47, v72, v57, v68);
								continue 'l3;
							} else {
								v35 = v68;
								break 'b9;
							}
						} else {
							v35 = v32;
							break 'b9;
						}
					} else {
						v35 = v32;
						break 'b9;
					}
				}
				v36 = add64(a0, splat64(184u64 as u64));
				v37 = lda_u64(v36, v6);
				v39 = lda_u32(add64(v37, splat64(12u64 as u64)), v6);
				(v75, v76, v77, v78) = (v6, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), splat(v9 as u32));
				'l12: loop {
					'b17: {
						v79 = any(&v75);
						if v79 {
							v92 = lda_u64(v36, v75);
							v94 = lda_u32(add64(v92, splat64(24u64 as u64)), v75);
							v96 = clt_r(v76, v94);
							v97 = and_r(v75, v96);
							v98 = any(&v97);
							if v98 {
								'b22: {
									v101 = v77;
									v102 = bic_r(v97, v101);
									v103 = any(&v102);
									if v103 {
										v106 = lda_u64(v36, v102);
										v111 = lda_u32(add64(v106, cat_w(add_r(splat(64u32 as u32), mul_r(v76, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v102);
										v112 = bsl_r(v102, v111, v78);
										v114 = bsl_r(v102, ceq_r(v112, splat(32u32 as u32)), v77);
										(v117, v118) = (v114, v112);
										break 'b22;
									} else {
										(v117, v118) = (v77, v78);
										break 'b22;
									}
								}
								v119 = bsl_r(v97, v117, v77);
								if v98 {
									v122 = bsl_r(v97, add_r(v76, splat(1u32 as u32)), v76);
									(v75, v76, v77, v78) = (v97, v122, v119, v118);
									continue 'l12;
								} else {
									v81 = v119;
									break 'b17;
								}
							} else {
								v81 = v77;
								break 'b17;
							}
						} else {
							v81 = v77;
							break 'b17;
						}
					}
					v83 = and_r(v35, cle_r(v39, splat(3u32 as u32)));
					v87 = and_r(v83, ceq_r(and_r(ceq_r(v39, splat(2u32 as u32)), v81), R([vdupq_n_u32(0); 1])));
					v88 = v87;
					v89 = and_r(v6, v88);
					v90 = any(&v89);
					if v90 {
						v125 = lda_u64(v36, v89);
						v127 = lda_u32(add64(v125, splat64(0u64 as u64)), v89);
						v129 = bsl_r(v89, cle_r(v127, splat(16u32 as u32)), v87);
						v27 = v129;
						break 'b4;
					} else {
						v27 = v87;
						break 'b4;
					}
				}
			}
		} else {
			v25 = i116016eac934e015(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v18);
			v27 = splat(if v25 { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v27;
}

/// `consolidate_sort_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84bc086aa974cd0b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = id992a532c279f1dd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `consolidate_enc`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84c06398e5f024a3(cx: Cx) {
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
	i2a9ac2b2491402fe(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_join_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84d2cedf211282e1(cx: Cx) {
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
	i994afb9e2a42ac0d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encplan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84ffee2dfcd83711(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i0693fa096d68dfcd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i3eb414132d7ef110(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `one_level`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85033425d70ec76e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v15: bool;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v73: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v67: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v106: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v99: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v138: R<1>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v147: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v150: R<1>;
	let mut v156: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v169: R<2>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v175: bool;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v177: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v221: R<1>;
	v3 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v15 = false;
	v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v21 = (((a1 as u64)) as *const u64).read_unaligned();
	v23 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v27 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v31 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v32 = v31.wrapping_sub(1u32);
	v34 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), a2));
	v37 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v3, v34), 1);
	v38 = add_r(a2, splat(1u32 as u32));
	v39 = ie1dc3c2f69d2760f(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v3, v20, splat(v32 as u32));
	(v41, v42) = (v3, a2);
	'l1: loop {
		'b6: {
			v43 = any(&v41);
			if v43 {
				'b7: {
					v45 = cgt_r(v42, splat(0u32 as u32));
					v46 = v45;
					v47 = and_r(v41, v46);
					v48 = any(&v47);
					if v48 {
						v53 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), sub_r(v42, splat(1u32 as u32))));
						v56 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v47, v53), 1);
						v57 = ie17d9ce03ec97fe1(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v47, a0, v39, splat(v32 as u32), v56, v37);
						v58 = bsl_r(v47, v57, v45);
						v61 = v58;
						break 'b7;
					} else {
						v61 = v45;
						break 'b7;
					}
				}
				v62 = v61;
				v63 = and_r(v41, v62);
				v64 = any(&v63);
				if v64 {
					v67 = bsl_r(v63, sub_r(v42, splat(1u32 as u32)), v42);
					(v41, v42) = (v63, v67);
					continue 'l1;
				} else {
					(v70, v71, v72) = (v3, v38, splat(v10 as u32));
					break 'b6;
				}
			} else {
				(v70, v71, v72) = (v3, v38, splat(v10 as u32));
				break 'b6;
			}
		}
		'l6: loop {
			'b14: {
				v73 = any(&v70);
				if v73 {
					'b15: {
						v76 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v77 = bsl_r(v70, splat(v76 as u32), v72);
						v78 = clt_r(v71, v77);
						v79 = v78;
						v80 = and_r(v70, v79);
						v81 = any(&v80);
						if v81 {
							v85 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), v71));
							v88 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v80, v85), 1);
							v89 = ie17d9ce03ec97fe1(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v80, a0, v39, splat(v32 as u32), v88, v37);
							v90 = bsl_r(v80, v89, v78);
							v93 = v90;
							break 'b15;
						} else {
							v93 = v78;
							break 'b15;
						}
					}
					v94 = v93;
					v95 = and_r(v70, v94);
					v96 = any(&v95);
					if v96 {
						v99 = bsl_r(v95, add_r(v71, splat(1u32 as u32)), v71);
						(v70, v71, v72) = (v95, v99, v77);
						continue 'l6;
					} else {
						(v102, v103, v104, v105) = (v3, v42, splat(if v15 { u32::MAX } else { 0 }), v7);
						break 'b14;
					}
				} else {
					(v102, v103, v104, v105) = (v3, v42, splat(if v15 { u32::MAX } else { 0 }), v7);
					break 'b14;
				}
			}
			'l14: loop {
				'b22: {
					v106 = any(&v102);
					if v106 {
						v114 = clt_r(v103, v71);
						v115 = and_r(v102, v114);
						v116 = any(&v115);
						if v116 {
							v119 = cne_r(v103, a2);
							v120 = v119;
							v121 = and_r(v115, v120);
							v123 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v103));
							v126 = ld_u32(base_on(&v121, 0u64.wrapping_add((v21 as u64))), ix_on(v121, v123), 1);
							v129 = and_r(v119, ceq_r(v126, splat(1u32 as u32)));
							v130 = and_r(v115, v129);
							v131 = bsl_r(v130, splat(if false { u32::MAX } else { 0 }), v104);
							v132 = orr_r(v105, v130);
							v133 = bic_r(v115, v132);
							v134 = any(&v133);
							if v134 {
								v138 = bsl_r(v133, add_r(v103, splat(1u32 as u32)), v103);
								(v102, v103, v104, v105) = (v133, v138, v131, v132);
								continue 'l14;
							} else {
								(v108, v109) = (v132, v131);
								break 'b22;
							}
						} else {
							(v108, v109) = (v105, v104);
							break 'b22;
						}
					} else {
						(v108, v109) = (v105, v104);
						break 'b22;
					}
				}
				'b28: {
					v110 = bic_r(v3, v108);
					v111 = any(&v110);
					if v111 {
						v141 = fla(cx.fp as u64 + 10240, 352);
						v142 = fla(cx.fp as u64 + 21504, 352);
						i7cf8fca7551ddb1a(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v110, a0, splat(v27 as u32), v29, v37, v39, splat(v32 as u32));
						v144 = fla(cx.fp as u64 + 64000, 352);
						cpy(at((cx.fp as u64 + 21504), iota(0), 352), at((cx.fp as u64 + 64000), iota(0), 352), &v110, 352);
						cpy(at((cx.fp as u64 + 10240), iota(0), 352), at((cx.fp as u64 + 21504), iota(0), 352), &v110, 352);
						v147 = idec78b0c4bfa0e25(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v110, v141);
						(v152, v153, v154, v155) = (v110, v147, v108, v109);
						'l27: loop {
							'b33: {
								v156 = any(&v152);
								if v156 {
									v164 = cne_r(v153, splat(4294967295u32 as u32));
									v165 = and_r(v152, v164);
									v166 = any(&v165);
									if v166 {
										v169 = ib30af4d3981d3da9(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v165, a0, splat(v27 as u32), v153, splat(v32 as u32));
										(v172, v173, v174) = (v165, v42, splat(if false { u32::MAX } else { 0 }));
										'l34: loop {
											'b39: {
												v175 = any(&v172);
												if v175 {
													v187 = clt_r(v173, v71);
													v190 = and_r(v187, ceq_r(v174, R([vdupq_n_u32(0); 1])));
													v191 = and_r(v172, v190);
													v192 = any(&v191);
													if v192 {
														'b44: {
															v195 = mul_r(splat(4u32 as u32), v173);
															v196 = add_r(splat(v25 as u32), v195);
															v199 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v191, v196), 1);
															v200 = cne_r(v199, splat(1u32 as u32));
															v201 = v200;
															v202 = and_r(v191, v201);
															v203 = any(&v202);
															if v203 {
																v206 = add_r(splat(v23 as u32), v195);
																v209 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v202, v206), 1);
																v210 = i9e3a6944c109d3c7(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v202, a0, v209, splat(v32 as u32));
																v212 = bsl_r(v202, eq64(v210, v169), v200);
																v215 = v212;
																break 'b44;
															} else {
																v215 = v200;
																break 'b44;
															}
														}
														v216 = bsl_r(v191, v215, v174);
														v217 = bic_r(v191, v154);
														v218 = any(&v217);
														if v218 {
															v221 = bsl_r(v217, add_r(v173, splat(1u32 as u32)), v173);
															(v172, v173, v174) = (v217, v221, v216);
															continue 'l34;
														} else {
															v177 = v216;
															break 'b39;
														}
													} else {
														v177 = v174;
														break 'b39;
													}
												} else {
													v177 = v174;
													break 'b39;
												}
											}
											v178 = bic_r(v165, v154);
											v180 = ceq_r(v177, R([vdupq_n_u32(0); 1]));
											v181 = and_r(v178, v180);
											v182 = bsl_r(v181, splat(if false { u32::MAX } else { 0 }), v155);
											v183 = orr_r(v154, v181);
											v184 = bic_r(v165, v183);
											v185 = any(&v184);
											if v185 {
												v224 = idec78b0c4bfa0e25(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v184, v141);
												v225 = bsl_r(v184, v224, v153);
												(v152, v153, v154, v155) = (v184, v225, v183, v182);
												continue 'l27;
											} else {
												(v158, v159) = (v183, v182);
												break 'b33;
											}
										}
									} else {
										(v158, v159) = (v154, v155);
										break 'b33;
									}
								} else {
									(v158, v159) = (v154, v155);
									break 'b33;
								}
							}
							v160 = bic_r(v110, v158);
							v161 = bsl_r(v160, splat(if true { u32::MAX } else { 0 }), v159);
							v150 = v161;
							break 'b28;
						}
					} else {
						v150 = v109;
						break 'b28;
					}
				}
				return v150;
			}
		}
	}
}

/// `wave_head_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i850d78e2ceca80f6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v138: u32;
	let mut v142: R<1>;
	let mut v150: u32;
	let mut v145: u32;
	let mut v152: u32;
	let mut v153: R<2>;
	let mut v154: u32;
	let mut v157: R<2>;
	let mut v158: u32;
	let mut v159: R<2>;
	let mut v163: R<1>;
	let mut v166: u64;
	let mut v167: u32;
	let mut v168: R<2>;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: u64;
	let mut v175: u64;
	let mut v188: u64;
	let mut v189: u32;
	let mut v190: R<2>;
	let mut v192: R<1>;
	let mut v194: u32;
	let mut v198: R<1>;
	let mut v180: u32;
	let mut v206: u32;
	let mut v201: u32;
	let mut v208: u32;
	let mut v209: R<2>;
	let mut v210: u32;
	let mut v213: R<2>;
	let mut v214: u32;
	let mut v215: R<2>;
	let mut v219: R<1>;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: R<2>;
	let mut v225: u64;
	let mut v226: u32;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v230: u64;
	let mut v231: u64;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v248: R<1>;
	let mut v250: u32;
	let mut v254: R<1>;
	let mut v236: u32;
	let mut v262: u32;
	let mut v257: u32;
	let mut v264: u32;
	let mut v265: R<2>;
	let mut v266: u32;
	let mut v269: R<2>;
	let mut v270: u32;
	let mut v271: R<2>;
	let mut v275: R<1>;
	let mut v278: u64;
	let mut v279: u32;
	let mut v280: R<2>;
	let mut v281: u64;
	let mut v282: u32;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v286: u64;
	let mut v287: u64;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: R<2>;
	let mut v304: R<1>;
	let mut v306: u32;
	let mut v310: R<1>;
	let mut v292: u32;
	let mut v318: u32;
	let mut v313: u32;
	let mut v320: u32;
	let mut v321: R<2>;
	let mut v322: u32;
	let mut v325: R<2>;
	let mut v326: u32;
	let mut v327: R<2>;
	let mut v331: R<1>;
	let mut v334: u64;
	let mut v335: u32;
	let mut v336: R<2>;
	let mut v337: u64;
	let mut v338: u32;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v342: u64;
	let mut v343: u64;
	let mut v356: u64;
	let mut v357: u32;
	let mut v358: R<2>;
	let mut v360: R<1>;
	let mut v362: u32;
	let mut v366: R<1>;
	let mut v348: u32;
	let mut v374: u32;
	let mut v369: u32;
	let mut v376: u32;
	let mut v377: R<2>;
	let mut v378: u32;
	let mut v381: R<2>;
	let mut v382: u32;
	let mut v383: R<2>;
	let mut v387: R<1>;
	let mut v390: u64;
	let mut v391: u32;
	let mut v392: R<2>;
	let mut v393: u64;
	let mut v394: u32;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v398: u64;
	let mut v399: u64;
	let mut v412: u64;
	let mut v413: u32;
	let mut v414: R<2>;
	let mut v416: R<1>;
	let mut v418: u32;
	let mut v422: R<1>;
	let mut v404: u32;
	let mut v430: u32;
	let mut v425: u32;
	let mut v432: u32;
	let mut v433: R<2>;
	let mut v434: u32;
	let mut v437: R<2>;
	let mut v438: u32;
	let mut v439: R<2>;
	let mut v443: R<1>;
	let mut v446: u64;
	let mut v447: u32;
	let mut v448: R<2>;
	let mut v449: u64;
	let mut v450: u32;
	let mut v451: R<2>;
	let mut v453: R<2>;
	let mut v454: u64;
	let mut v455: u64;
	let mut v468: u64;
	let mut v469: u32;
	let mut v470: R<2>;
	let mut v472: R<1>;
	let mut v474: u32;
	let mut v478: R<1>;
	let mut v460: u32;
	let mut v486: u32;
	let mut v481: u32;
	let mut v488: u32;
	let mut v489: R<2>;
	let mut v490: u32;
	let mut v493: R<2>;
	let mut v494: u32;
	let mut v495: R<2>;
	let mut v499: R<1>;
	let mut v502: u64;
	let mut v503: u32;
	let mut v504: R<2>;
	let mut v505: u64;
	let mut v506: u32;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v510: u64;
	let mut v511: u64;
	let mut v524: u64;
	let mut v525: u32;
	let mut v526: R<2>;
	let mut v528: R<1>;
	let mut v530: u32;
	let mut v534: R<1>;
	let mut v516: u32;
	let mut v537: u32;
	let mut v539: u32;
	let mut v540: R<2>;
	let mut v541: u32;
	let mut v544: R<2>;
	let mut v545: u32;
	let mut v546: R<2>;
	let mut v550: R<1>;
	let mut v553: u64;
	let mut v554: u32;
	let mut v555: R<2>;
	let mut v556: u64;
	let mut v557: u32;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v561: u64;
	let mut v562: u64;
	let mut v567: u32;
	v13 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64 + 7936);
	v67 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64 + 37888);
	{ let f = [(v69 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v67 as u64) as *mut u8, 176); }
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v66 as u64) as *mut u8, 176); }
	v72 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v13, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v106 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 != 0u32);
					if v107 {
						v122 = splat(if v107 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v120 = bsl_r(v102, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
						v122 = v120;
						break 'b8;
					}
				}
				v123 = bsl_r(v102, v122, v100);
				v110 = v123;
				break 'b7;
			} else {
				v110 = v100;
				break 'b7;
			}
		}
		v111 = v110;
		v112 = and_r(v13, v111);
		v113 = bic_r(v13, v112);
		v114 = any(&v113);
		if v114 {
			'b15: {
				v125 = v83.wrapping_add(16u64);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v126.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b17: {
						v132 = v80.wrapping_add(52u64);
						v133 = (((v132 as u64)) as *const u32).read_unaligned();
						v134 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v133 as u32));
						v136 = lda_u32(add64(v134, splat64(324u64 as u64)), v113);
						v138 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v142 = add_r(v136, splat(128u32.wrapping_mul(v138.wrapping_mul(8u32).wrapping_add(0u32)) as u32));
						if v114 {
							v150 = 0u32;
							'l16: loop {
								v152 = (((v80.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v153 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v152 as u32));
								v154 = 4u32.wrapping_mul(v150);
								v157 = add64(v153, splat64(((344u32.wrapping_add(v154) as u64)) as u64));
								v158 = (((v132 as u64)) as *const u32).read_unaligned();
								v159 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v158 as u32));
								v163 = lda_u32(add64(v159, cat_w(add_r(v142, splat(v154 as u32)), R([vdupq_n_u32(0); 1]))), v113);
								sta_u32(v157, v113, v163);
								if v114 {
									v180 = v150.wrapping_add(1u32);
									if v114 {
										if ((v180 < 32u32)) {
											v150 = v180;
											continue 'l16;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					}
					v166 = v80.wrapping_add(20u64);
					v167 = (((v166 as u64)) as *const u32).read_unaligned();
					v168 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v167 as u32));
					v169 = (((v66 as u64)) as *const u64).read_unaligned();
					v170 = (((v166 as u64)) as *const u32).read_unaligned();
					v171 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v169, splat(v170 as u32));
					v173 = lda_u64(add64(v171, splat64(24u64 as u64)), v113);
					v174 = (l64(v168)[first(&v113)] as u64);
					v175 = (l64(v173)[first(&v113)] as u64);
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v174, v175);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b24: {
				v145 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v145.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					'b28: {
						v188 = v80.wrapping_add(52u64);
						v189 = (((v188 as u64)) as *const u32).read_unaligned();
						v190 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v189 as u32));
						v192 = lda_u32(add64(v190, splat64(324u64 as u64)), v113);
						v194 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v198 = add_r(v192, splat(128u32.wrapping_mul(v194.wrapping_mul(8u32).wrapping_add(1u32)) as u32));
						if v114 {
							v206 = 0u32;
							'l27: loop {
								v208 = (((v80.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v209 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v208 as u32));
								v210 = 4u32.wrapping_mul(v206);
								v213 = add64(v209, splat64(((344u32.wrapping_add(v210) as u64)) as u64));
								v214 = (((v188 as u64)) as *const u32).read_unaligned();
								v215 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v214 as u32));
								v219 = lda_u32(add64(v215, cat_w(add_r(v198, splat(v210 as u32)), R([vdupq_n_u32(0); 1]))), v113);
								sta_u32(v213, v113, v219);
								if v114 {
									v236 = v206.wrapping_add(1u32);
									if v114 {
										if ((v236 < 32u32)) {
											v206 = v236;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					v222 = v80.wrapping_add(24u64);
					v223 = (((v222 as u64)) as *const u32).read_unaligned();
					v224 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v223 as u32));
					v225 = (((v66 as u64)) as *const u64).read_unaligned();
					v226 = (((v222 as u64)) as *const u32).read_unaligned();
					v227 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v225, splat(v226 as u32));
					v229 = lda_u64(add64(v227, splat64(24u64 as u64)), v113);
					v230 = (l64(v224)[first(&v113)] as u64);
					v231 = (l64(v229)[first(&v113)] as u64);
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v230, v231);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b37: {
				v201 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v201.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					'b41: {
						v244 = v80.wrapping_add(52u64);
						v245 = (((v244 as u64)) as *const u32).read_unaligned();
						v246 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v245 as u32));
						v248 = lda_u32(add64(v246, splat64(324u64 as u64)), v113);
						v250 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v254 = add_r(v248, splat(128u32.wrapping_mul(v250.wrapping_mul(8u32).wrapping_add(2u32)) as u32));
						if v114 {
							v262 = 0u32;
							'l40: loop {
								v264 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v265 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v264 as u32));
								v266 = 4u32.wrapping_mul(v262);
								v269 = add64(v265, splat64(((344u32.wrapping_add(v266) as u64)) as u64));
								v270 = (((v244 as u64)) as *const u32).read_unaligned();
								v271 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v270 as u32));
								v275 = lda_u32(add64(v271, cat_w(add_r(v254, splat(v266 as u32)), R([vdupq_n_u32(0); 1]))), v113);
								sta_u32(v269, v113, v275);
								if v114 {
									v292 = v262.wrapping_add(1u32);
									if v114 {
										if ((v292 < 32u32)) {
											v262 = v292;
											continue 'l40;
										} else {
											break 'b41;
										}
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
						} else {
							break 'b41;
						}
					}
					v278 = v80.wrapping_add(28u64);
					v279 = (((v278 as u64)) as *const u32).read_unaligned();
					v280 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v279 as u32));
					v281 = (((v66 as u64)) as *const u64).read_unaligned();
					v282 = (((v278 as u64)) as *const u32).read_unaligned();
					v283 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v281, splat(v282 as u32));
					v285 = lda_u64(add64(v283, splat64(24u64 as u64)), v113);
					v286 = (l64(v280)[first(&v113)] as u64);
					v287 = (l64(v285)[first(&v113)] as u64);
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v286, v287);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b50: {
				v257 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v257.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					'b54: {
						v300 = v80.wrapping_add(52u64);
						v301 = (((v300 as u64)) as *const u32).read_unaligned();
						v302 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v301 as u32));
						v304 = lda_u32(add64(v302, splat64(324u64 as u64)), v113);
						v306 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v310 = add_r(v304, splat(128u32.wrapping_mul(v306.wrapping_mul(8u32).wrapping_add(3u32)) as u32));
						if v114 {
							v318 = 0u32;
							'l53: loop {
								v320 = (((v80.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v321 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v320 as u32));
								v322 = 4u32.wrapping_mul(v318);
								v325 = add64(v321, splat64(((344u32.wrapping_add(v322) as u64)) as u64));
								v326 = (((v300 as u64)) as *const u32).read_unaligned();
								v327 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v326 as u32));
								v331 = lda_u32(add64(v327, cat_w(add_r(v310, splat(v322 as u32)), R([vdupq_n_u32(0); 1]))), v113);
								sta_u32(v325, v113, v331);
								if v114 {
									v348 = v318.wrapping_add(1u32);
									if v114 {
										if ((v348 < 32u32)) {
											v318 = v348;
											continue 'l53;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
						} else {
							break 'b54;
						}
					}
					v334 = v80.wrapping_add(32u64);
					v335 = (((v334 as u64)) as *const u32).read_unaligned();
					v336 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v335 as u32));
					v337 = (((v66 as u64)) as *const u64).read_unaligned();
					v338 = (((v334 as u64)) as *const u32).read_unaligned();
					v339 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v337, splat(v338 as u32));
					v341 = lda_u64(add64(v339, splat64(24u64 as u64)), v113);
					v342 = (l64(v336)[first(&v113)] as u64);
					v343 = (l64(v341)[first(&v113)] as u64);
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v342, v343);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			'b63: {
				v313 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v313.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					'b67: {
						v356 = v80.wrapping_add(52u64);
						v357 = (((v356 as u64)) as *const u32).read_unaligned();
						v358 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v357 as u32));
						v360 = lda_u32(add64(v358, splat64(324u64 as u64)), v113);
						v362 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v366 = add_r(v360, splat(128u32.wrapping_mul(v362.wrapping_mul(8u32).wrapping_add(4u32)) as u32));
						if v114 {
							v374 = 0u32;
							'l66: loop {
								v376 = (((v80.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v377 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v376 as u32));
								v378 = 4u32.wrapping_mul(v374);
								v381 = add64(v377, splat64(((344u32.wrapping_add(v378) as u64)) as u64));
								v382 = (((v356 as u64)) as *const u32).read_unaligned();
								v383 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v382 as u32));
								v387 = lda_u32(add64(v383, cat_w(add_r(v366, splat(v378 as u32)), R([vdupq_n_u32(0); 1]))), v113);
								sta_u32(v381, v113, v387);
								if v114 {
									v404 = v374.wrapping_add(1u32);
									if v114 {
										if ((v404 < 32u32)) {
											v374 = v404;
											continue 'l66;
										} else {
											break 'b67;
										}
									} else {
										break 'b67;
									}
								} else {
									break 'b67;
								}
							}
						} else {
							break 'b67;
						}
					}
					v390 = v80.wrapping_add(36u64);
					v391 = (((v390 as u64)) as *const u32).read_unaligned();
					v392 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v391 as u32));
					v393 = (((v66 as u64)) as *const u64).read_unaligned();
					v394 = (((v390 as u64)) as *const u32).read_unaligned();
					v395 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v393, splat(v394 as u32));
					v397 = lda_u64(add64(v395, splat64(24u64 as u64)), v113);
					v398 = (l64(v392)[first(&v113)] as u64);
					v399 = (l64(v397)[first(&v113)] as u64);
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v398, v399);
					break 'b63;
				} else {
					break 'b63;
				}
			}
			'b76: {
				v369 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v369.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					'b80: {
						v412 = v80.wrapping_add(52u64);
						v413 = (((v412 as u64)) as *const u32).read_unaligned();
						v414 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v413 as u32));
						v416 = lda_u32(add64(v414, splat64(324u64 as u64)), v113);
						v418 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v422 = add_r(v416, splat(128u32.wrapping_mul(v418.wrapping_mul(8u32).wrapping_add(5u32)) as u32));
						if v114 {
							v430 = 0u32;
							'l79: loop {
								v432 = (((v80.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v433 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v432 as u32));
								v434 = 4u32.wrapping_mul(v430);
								v437 = add64(v433, splat64(((344u32.wrapping_add(v434) as u64)) as u64));
								v438 = (((v412 as u64)) as *const u32).read_unaligned();
								v439 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v438 as u32));
								v443 = lda_u32(add64(v439, cat_w(add_r(v422, splat(v434 as u32)), R([vdupq_n_u32(0); 1]))), v113);
								sta_u32(v437, v113, v443);
								if v114 {
									v460 = v430.wrapping_add(1u32);
									if v114 {
										if ((v460 < 32u32)) {
											v430 = v460;
											continue 'l79;
										} else {
											break 'b80;
										}
									} else {
										break 'b80;
									}
								} else {
									break 'b80;
								}
							}
						} else {
							break 'b80;
						}
					}
					v446 = v80.wrapping_add(40u64);
					v447 = (((v446 as u64)) as *const u32).read_unaligned();
					v448 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v447 as u32));
					v449 = (((v66 as u64)) as *const u64).read_unaligned();
					v450 = (((v446 as u64)) as *const u32).read_unaligned();
					v451 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v449, splat(v450 as u32));
					v453 = lda_u64(add64(v451, splat64(24u64 as u64)), v113);
					v454 = (l64(v448)[first(&v113)] as u64);
					v455 = (l64(v453)[first(&v113)] as u64);
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v454, v455);
					break 'b76;
				} else {
					break 'b76;
				}
			}
			'b89: {
				v425 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v425.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					'b93: {
						v468 = v80.wrapping_add(52u64);
						v469 = (((v468 as u64)) as *const u32).read_unaligned();
						v470 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v469 as u32));
						v472 = lda_u32(add64(v470, splat64(324u64 as u64)), v113);
						v474 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v478 = add_r(v472, splat(128u32.wrapping_mul(v474.wrapping_mul(8u32).wrapping_add(6u32)) as u32));
						if v114 {
							v486 = 0u32;
							'l92: loop {
								v488 = (((v80.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v489 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v488 as u32));
								v490 = 4u32.wrapping_mul(v486);
								v493 = add64(v489, splat64(((344u32.wrapping_add(v490) as u64)) as u64));
								v494 = (((v468 as u64)) as *const u32).read_unaligned();
								v495 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v494 as u32));
								v499 = lda_u32(add64(v495, cat_w(add_r(v478, splat(v490 as u32)), R([vdupq_n_u32(0); 1]))), v113);
								sta_u32(v493, v113, v499);
								if v114 {
									v516 = v486.wrapping_add(1u32);
									if v114 {
										if ((v516 < 32u32)) {
											v486 = v516;
											continue 'l92;
										} else {
											break 'b93;
										}
									} else {
										break 'b93;
									}
								} else {
									break 'b93;
								}
							}
						} else {
							break 'b93;
						}
					}
					v502 = v80.wrapping_add(44u64);
					v503 = (((v502 as u64)) as *const u32).read_unaligned();
					v504 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v503 as u32));
					v505 = (((v66 as u64)) as *const u64).read_unaligned();
					v506 = (((v502 as u64)) as *const u32).read_unaligned();
					v507 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v505, splat(v506 as u32));
					v509 = lda_u64(add64(v507, splat64(24u64 as u64)), v113);
					v510 = (l64(v504)[first(&v113)] as u64);
					v511 = (l64(v509)[first(&v113)] as u64);
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v510, v511);
					break 'b89;
				} else {
					break 'b89;
				}
			}
			v481 = (((v125 as u64)) as *const u32).read_unaligned();
			if ((((v481.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				'b105: {
					v524 = v80.wrapping_add(52u64);
					v525 = (((v524 as u64)) as *const u32).read_unaligned();
					v526 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v525 as u32));
					v528 = lda_u32(add64(v526, splat64(324u64 as u64)), v113);
					v530 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v534 = add_r(v528, splat(128u32.wrapping_mul(v530.wrapping_mul(8u32).wrapping_add(7u32)) as u32));
					if v114 {
						v537 = 0u32;
						'l104: loop {
							v539 = (((v80.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v540 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v539 as u32));
							v541 = 4u32.wrapping_mul(v537);
							v544 = add64(v540, splat64(((344u32.wrapping_add(v541) as u64)) as u64));
							v545 = (((v524 as u64)) as *const u32).read_unaligned();
							v546 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v545 as u32));
							v550 = lda_u32(add64(v546, cat_w(add_r(v534, splat(v541 as u32)), R([vdupq_n_u32(0); 1]))), v113);
							sta_u32(v544, v113, v550);
							if v114 {
								v567 = v537.wrapping_add(1u32);
								if v114 {
									if ((v567 < 32u32)) {
										v537 = v567;
										continue 'l104;
									} else {
										break 'b105;
									}
								} else {
									break 'b105;
								}
							} else {
								break 'b105;
							}
						}
					} else {
						break 'b105;
					}
				}
				v553 = v80.wrapping_add(48u64);
				v554 = (((v553 as u64)) as *const u32).read_unaligned();
				v555 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, splat(v554 as u32));
				v556 = (((v66 as u64)) as *const u64).read_unaligned();
				v557 = (((v553 as u64)) as *const u32).read_unaligned();
				v558 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v556, splat(v557 as u32));
				v560 = lda_u64(add64(v558, splat64(24u64 as u64)), v113);
				v561 = (l64(v555)[first(&v113)] as u64);
				v562 = (l64(v560)[first(&v113)] as u64);
				id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v561, v562);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85158259b2135f5e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v78: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u64;
	v5 = k;
	v43 = (l64(a3)[first(&v5)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v5, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words1(v55)[first(&v59)] as u32);
				v65 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(8u32 as u32)), a28);
				v92 = lda_u32(a3, v59);
				v97 = lda_u32(add64(v86, mul64(cat_w(add_r(splat(0u32 as u32), v92), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v59);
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
				v124 = lda_u32(add64(v72, splat64(4u64 as u64)), v120);
				v125 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v49, v124);
				v126 = add64(v78, splat64(8u64 as u64));
				v127 = (l64(v125)[first(&v120)] as u64);
				v128 = (l64(v126)[first(&v120)] as u64);
				ibc866401c427deab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v127, v128, 1u32);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i74e1b870ad7c40db(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

