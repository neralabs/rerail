//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `anti_rows_anti`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37a3dde552811e4d(cx: Cx) {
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
	let mut v161: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: u64;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v175: u64;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u32;
	let mut v157: u32;
	let mut v151: i32;
	let mut v153: R<1>;
	let mut v193: u32;
	let mut v185: u32;
	let mut v187: u32;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: u32;
	let mut v194: u64;
	let mut v195: u32;
	let mut v196: bool;
	let mut v202: bool;
	let mut v199: u32;
	let mut v200: bool;
	let mut v204: bool;
	let mut v207: bool;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v225: u64;
	let mut v226: u32;
	let mut v227: u32;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v240: bool;
	let mut v234: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v242: R<1>;
	let mut v254: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: u32;
	let mut v246: bool;
	let mut v264: R<1>;
	let mut v267: u32;
	let mut v274: u32;
	let mut v269: u32;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v313: u64;
	let mut v314: u32;
	let mut v283: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v320: u32;
	let mut v321: u32;
	let mut v288: bool;
	let mut v324: u32;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: u32;
	let mut v544: R<1>;
	let mut v545: u32;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: u32;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v331: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v562: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v290: R<1>;
	let mut v291: u32;
	let mut v339: u64;
	let mut v340: u32;
	let mut v341: u32;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: bool;
	let mut v310: R<1>;
	let mut v347: R<1>;
	let mut v348: R<2>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: bool;
	let mut v350: R<2>;
	let mut v355: R<1>;
	let mut v356: u32;
	let mut v357: R<1>;
	let mut v353: R<2>;
	let mut v399: R<1>;
	let mut v400: u32;
	let mut v401: R<1>;
	let mut v578: u64;
	let mut v579: u32;
	let mut v580: u64;
	let mut v581: u32;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v586: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v369: u32;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v413: u32;
	let mut v587: R<1>;
	let mut v588: R<2>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: u32;
	let mut v373: R<1>;
	let mut v375: R<2>;
	let mut v378: R<2>;
	let mut v379: R<1>;
	let mut v380: u32;
	let mut v382: R<2>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v594: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v424: R<2>;
	let mut v425: R<1>;
	let mut v598: R<1>;
	let mut v599: u32;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v670: R<2>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v526: u64;
	let mut v527: u32;
	let mut v528: u32;
	let mut v529: u32;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v615: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v624: R<1>;
	let mut v625: R<2>;
	let mut v628: R<2>;
	let mut v629: R<1>;
	let mut v630: u32;
	let mut v632: R<2>;
	let mut v673: R<1>;
	let mut v674: u32;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v663: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v535: R<2>;
	let mut v536: R<1>;
	let mut v537: u32;
	let mut v538: u32;
	let mut v539: u32;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v438: R<1>;
	let mut v440: R<1>;
	let mut v450: R<1>;
	let mut v451: u32;
	let mut v452: R<1>;
	let mut v637: u32;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v690: R<1>;
	let mut v695: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: bool;
	let mut v841: u64;
	let mut v842: u32;
	let mut v843: u64;
	let mut v844: u32;
	let mut v845: u32;
	let mut v846: R<1>;
	let mut v848: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v458: R<1>;
	let mut v460: R<1>;
	let mut v462: R<1>;
	let mut v463: u32;
	let mut v704: u32;
	let mut v714: R<2>;
	let mut v715: R<1>;
	let mut v851: R<2>;
	let mut v852: R<1>;
	let mut v853: u32;
	let mut v855: u32;
	let mut v467: R<2>;
	let mut v468: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v475: R<2>;
	let mut v476: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v507: u32;
	let mut v482: R<2>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v491: R<2>;
	let mut v495: u32;
	let mut v858: u32;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v498: u32;
	let mut v499: u32;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v729: R<1>;
	let mut v731: R<1>;
	let mut v733: R<1>;
	let mut v734: bool;
	let mut v502: u64;
	let mut v503: u32;
	let mut v505: u32;
	let mut v747: R<1>;
	let mut v748: u32;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v518: u32;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v764: R<1>;
	let mut v769: R<1>;
	let mut v770: R<2>;
	let mut v771: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v779: R<2>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v822: u32;
	let mut v797: R<2>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v806: R<2>;
	let mut v810: u32;
	let mut v786: u32;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v813: u32;
	let mut v814: u32;
	let mut v817: u64;
	let mut v818: u32;
	let mut v820: u32;
	let mut v833: u32;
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
		v52 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v54 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v58 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v62 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v58 >= v62)) {
				return;
			} else {
				v67 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v72 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v67 >= v72)) {
					return;
				} else {
					v76 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v81 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v92 = (cx.fp as u64 + 47616);
	{ let f = [(v92 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v90 as u64) as *mut u8, 176); }
	{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v89 as u64) as *mut u8, 176); }
	v95 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v9, v15, v13, v86);
	if ((v95 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v99 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v9, v15, v13, v95);
			v103 = v11.wrapping_add((((v95.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v106 = v12.wrapping_add(((v95.wrapping_mul(v54) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = v14.wrapping_add(v112);
			v114 = v15.wrapping_add(v112);
			v115 = v86.wrapping_sub(v99);
			v117 = ceq_r(v87, splat(0u32 as u32));
			v118 = any(&v117);
			if v118 {
				'b17: {
					v120 = v42.wrapping_add(0u64);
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
		v131 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v132 = (v131 != 0u32);
		if v132 {
			return;
		} else {
			'b28: {
				v161 = (cx.fp as u64 + 29184);
				{ let f = [(v106 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v161 as u64) as *mut u8, 32); }
				v164 = (((v103.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v165 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v9, v89, v164);
				v166 = (cx.fp as u64 + 29192);
				v167 = (((v166 as u64)) as *const u64).read_unaligned();
				v169 = v165.wrapping_add(((v167 as u64)));
				v171 = (((v103.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v172 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v9, v89, v171);
				v173 = (cx.fp as u64 + 30720);
				{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v173 as u64) as *mut u8, 176); }
				v175 = (cx.fp as u64 + 36352);
				{ let f = [(v161 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v175 as u64) as *mut u8, 32); }
				v177 = (((v175 as u64)) as *const u64).read_unaligned();
				v178 = (v177 as u32);
				v179 = (cx.fp as u64 + 36380);
				v180 = (((v179 as u64)) as *const u32).read_unaligned();
				if ((v180 != 0u32)) {
					v193 = 0u32;
					break 'b28;
				} else {
					v185 = (((v169.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
					v187 = (((v169.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
					v189 = splat(if ((v185 < v187)) { u32::MAX } else { 0 });
					v190 = bic_r(v9, v189);
					v191 = if any(&v190) { v187 } else { v185 };
					v193 = v191;
					break 'b28;
				}
			}
			'b31: {
				v194 = (cx.fp as u64 + 36376);
				v195 = (((v194 as u64)) as *const u32).read_unaligned();
				v196 = (v195 != 0u32);
				if v196 {
					v202 = v196;
					break 'b31;
				} else {
					v199 = (((v179 as u64)) as *const u32).read_unaligned();
					v200 = (v199 != 0u32);
					v202 = v200;
					break 'b31;
				}
			}
			'b34: {
				if v202 {
					v204 = (v178 != 4294967295u32);
					v207 = v204;
					break 'b34;
				} else {
					v207 = v202;
					break 'b34;
				}
			}
			'b37: {
				if v207 {
					v209 = ibb1daf915411af83(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v9, v173, v178);
					v212 = v209;
					break 'b37;
				} else {
					v212 = splat(0u32 as u32);
					break 'b37;
				}
			}
			(v214, v215, v216) = (v9, v87, splat(0u32 as u32));
			'l38: loop {
				'b43: {
					v217 = any(&v214);
					if v217 {
						v220 = clt_r(v215, v212);
						v221 = and_r(v214, v220);
						v222 = any(&v221);
						if v222 {
							v225 = (cx.fp as u64 + 36368);
							v226 = (((v225 as u64)) as *const u32).read_unaligned();
							v227 = (((v179 as u64)) as *const u32).read_unaligned();
							v228 = i9c4ef5f409bed639(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v221, splat64(v173 as u64), v178, v215, splat64(v169 as u64), v226, v227, splat64(0u64 as u64), splat(0u32 as u32));
							v230 = bsl_r(v221, add_r(v216, v228), v216);
							if v222 {
								v234 = bsl_r(v221, add_r(v215, splat(v88 as u32)), v215);
								(v214, v215, v216) = (v221, v234, v230);
								continue 'l38;
							} else {
								(v237, v238, v239) = (v9, v87, v230);
								break 'b43;
							}
						} else {
							(v237, v238, v239) = (v9, v87, v216);
							break 'b43;
						}
					} else {
						(v237, v238, v239) = (v9, v87, v216);
						break 'b43;
					}
				}
				'l43: loop {
					'b50: {
						v240 = any(&v237);
						if v240 {
							v249 = clt_r(v238, splat(v193 as u32));
							v250 = and_r(v237, v249);
							v251 = any(&v250);
							if v251 {
								v254 = (cx.fp as u64 + 36368);
								v255 = (((v254 as u64)) as *const u32).read_unaligned();
								v256 = (cx.fp as u64 + 36372);
								v257 = (((v256 as u64)) as *const u32).read_unaligned();
								v258 = i462ae3d891b175e8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v250, splat64(v173 as u64), v178, splat64(v169 as u64), v238, v255, v257, splat64(0u64 as u64), splat(0u32 as u32));
								v260 = bsl_r(v250, add_r(v239, v258), v239);
								if v251 {
									v264 = bsl_r(v250, add_r(v238, splat(v88 as u32)), v238);
									(v237, v238, v239) = (v250, v264, v260);
									continue 'l43;
								} else {
									v242 = v260;
									break 'b50;
								}
							} else {
								v242 = v239;
								break 'b50;
							}
						} else {
							v242 = v239;
							break 'b50;
						}
					}
					'b55: {
						v243 = and_r(v87, splat(7));
						v244 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-3))));
						v245 = v88.checked_div(8u32).unwrap_or(0);
						v246 = (v245 <= 1u32);
						if v246 {
							v267 = { let v = words1(v242); let b = bits(&v9); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v274 = v267;
							break 'b55;
						} else {
							'b60: {
								v269 = { let v = words1(v242); let b = bits(&v9); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v271 = ceq_r(v243, splat(0u32 as u32));
								v272 = any(&v271);
								if v272 {
									{ let i = words1(v244); stj_u32(v271, splat(v269 as u32), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b60;
								} else {
									break 'b60;
								}
							}
							v283 = fla(cx.fp as u64 + 44544, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(8 * r), v.0[r]); } }
							(v286, v287) = (v9, v243);
							'l62: loop {
								'b71: {
									v288 = any(&v286);
									if v288 {
										v295 = clt_r(v287, splat(v245 as u32));
										v296 = and_r(v286, v295);
										v297 = any(&v296);
										if v297 {
											v303 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, ix_on(v296, v287), 4);
											v304 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(8 * r))));
											{ let i = words1(iota(0)); stj_u32(v296, add_r(v304, v303), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v297 {
												v310 = bsl_r(v296, add_r(v287, splat(8u32 as u32)), v287);
												(v286, v287) = (v296, v310);
												continue 'l62;
											} else {
												break 'b71;
											}
										} else {
											break 'b71;
										}
									} else {
										break 'b71;
									}
								}
								v290 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(8 * r))));
								v291 = { let v = words1(v290); let b = bits(&v9); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v274 = v291;
								break 'b55;
							}
						}
					}
					'b61: {
						if v118 {
							v313 = v43.wrapping_add(0u64);
							v314 = iaf569c2999d30aa2(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v117, v172, v274);
							(((v313 as u64)) as *mut u32).write_unaligned(v314);
							break 'b61;
						} else {
							break 'b61;
						}
					}
					'b68: {
						v320 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v321 = (words1(v212)[first(&v9)] as u32);
						if ((0u32 < v321)) {
							(v324, v325, v326, v327, v328, v329, v330) = (0u32, splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), 0u32);
							'l67: loop {
								'b78: {
									v331 = add_r(splat(v324 as u32), v87);
									v333 = clt_r(v331, v212);
									v334 = bic_r(v9, v333);
									v335 = any(&v333);
									if v335 {
										v339 = (cx.fp as u64 + 36368);
										v340 = (((v339 as u64)) as *const u32).read_unaligned();
										v341 = (((v179 as u64)) as *const u32).read_unaligned();
										v342 = i9c4ef5f409bed639(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v333, splat64(v173 as u64), v178, v331, splat64(v169 as u64), v340, v341, splat64(0u64 as u64), splat(0u32 as u32));
										v343 = bsl_r(v333, v342, v325);
										v346 = v343;
										break 'b78;
									} else {
										v346 = v325;
										break 'b78;
									}
								}
								'b94: {
									v347 = bsl_r(v334, splat(0u32 as u32), v346);
									v348 = fla(cx.fp as u64 + 41216, 8);
									if v246 {
										v350 = fla(cx.fp as u64 + 44544, 4);
										{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(8 * r), v.0[r]); } }
										(v355, v356, v357) = (v347, 1u32, v326);
										'l85: loop {
											v358 = { let v = words1(v355); let l = words1(splat(v356 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v359 = iota(cx.lid0 % 32);
											v361 = cge_r(v359, splat(v356 as u32));
											v362 = bic_r(v9, v361);
											v364 = bsl_r(v362, v355, bsl_r(v361, v358, v357));
											v366 = cge_r(v243, splat(v356 as u32));
											v368 = bsl_r(v366, add_r(v355, v364), v355);
											v369 = v356.wrapping_shl(1u32 as u32);
											if ((v369 < 8u32)) {
												(v355, v356, v357) = (v368, v369, v364);
												continue 'l85;
											} else {
												v373 = { let v = words1(v368); let l = words1(splat(7u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												{ let v: R<1> = v373; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(8 * r), v.0[r]); } }
												v375 = fla(cx.fp as u64 + 44288, 8);
												{ let i = words1(iota(0)); stjf_u32(sub_r(v368, v347), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v378 = fla(cx.fp as u64 + 44292, 8);
												v379 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(8 * r))));
												v380 = (((cx.fp as u64 + 44544).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v380 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v382 = fla(cx.fp as u64 + 45568, 8);
												cpyb((cx.fp as u64 + 45568), (cx.fp as u64 + 44288), &v9, 8);
												(v385, v386, v387, v388) = (v364, v327, v328, v329);
												break 'b94;
											}
										}
									} else {
										v353 = fla(cx.fp as u64 + 44544, 4);
										(v399, v400, v401) = (v347, 1u32, v327);
										'l86: loop {
											v402 = { let v = words1(v399); let l = words1(splat(v400 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v403 = iota(cx.lid0 % 32);
											v405 = cge_r(v403, splat(v400 as u32));
											v406 = bic_r(v9, v405);
											v408 = bsl_r(v406, v399, bsl_r(v405, v402, v401));
											v410 = cge_r(v243, splat(v400 as u32));
											v412 = bsl_r(v410, add_r(v399, v408), v399);
											v413 = v400.wrapping_shl(1u32 as u32);
											if ((v413 < 8u32)) {
												(v399, v400, v401) = (v412, v413, v408);
												continue 'l86;
											} else {
												'b103: {
													{ let v: R<1> = v412; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(8 * r), v.0[r]); } }
													v419 = ceq_r(v243, splat(7u32 as u32));
													v420 = any(&v419);
													if v420 {
														v424 = add64(splat64(v42 as u64), mul64(cat_w(v244, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v425 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(8 * r))));
														{ let i = words1(v244); stj_u32(v419, v425, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b103;
													} else {
														break 'b103;
													}
												}
												'b142: {
													if ((v245 <= 8u32)) {
														v433 = clt_r(v243, splat(v245 as u32));
														v434 = bic_r(v9, v433);
														v438 = ld_u32(base_on(&v433, 0u64.wrapping_add((v42 as u64))), ix_on(v433, v243), 4);
														v440 = bsl_r(v434, splat(0u32 as u32), bsl_r(v433, v438, v328));
														(v450, v451, v452) = (v440, 1u32, v329);
														'l120: loop {
															v453 = { let v = words1(v450); let l = words1(splat(v451 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															v455 = cge_r(v403, splat(v451 as u32));
															v456 = bic_r(v9, v455);
															v458 = bsl_r(v456, v450, bsl_r(v455, v453, v452));
															v460 = cge_r(v243, splat(v451 as u32));
															v462 = bsl_r(v460, add_r(v450, v458), v450);
															v463 = v451.wrapping_shl(1u32 as u32);
															if ((v463 < 8u32)) {
																(v450, v451, v452) = (v462, v463, v458);
																continue 'l120;
															} else {
																v467 = fla(cx.fp as u64 + 44288, 8);
																v468 = sub_r(v462, v440);
																v470 = { let v = words1(v468); let l = words1(and_r(v244, splat(7u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v471 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v470, v471), v347), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v475 = fla(cx.fp as u64 + 44292, 8);
																v476 = { let v = words1(v462); let l = words1(splat(7u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v476, |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v443, v444) = (v440, v458);
																break 'b142;
															}
														}
													} else {
														'b134: {
															if v118 {
																'b145: {
																	if v118 {
																		if ((0u32 < v245)) {
																			(v498, v499) = (0u32, 0u32);
																			'l150: loop {
																				v502 = v42.wrapping_add((((v498 as u64)).wrapping_mul(4u64)));
																				v503 = (((v502 as u64)) as *const u32).read_unaligned();
																				(((v502 as u64)) as *mut u32).write_unaligned(v499);
																				v505 = v499.wrapping_add(v503);
																				if v118 {
																					v518 = v498.wrapping_add(1u32);
																					if v118 {
																						if ((v518 < v245)) {
																							(v498, v499) = (v518, v505);
																							continue 'l150;
																						} else {
																							v507 = v505;
																							break 'b145;
																						}
																					} else {
																						v507 = v505;
																						break 'b145;
																					}
																				} else {
																					v507 = v505;
																					break 'b145;
																				}
																			}
																		} else {
																			v507 = 0u32;
																			break 'b145;
																		}
																	} else {
																		v507 = 0u32;
																		break 'b145;
																	}
																}
																(((v42.wrapping_add((((v245 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v507);
																break 'b134;
															} else {
																break 'b134;
															}
														}
														v482 = fla(cx.fp as u64 + 44288, 8);
														v486 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v244, 4);
														v487 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v486, v487), v347), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v491 = fla(cx.fp as u64 + 44292, 8);
														v495 = (((v42.wrapping_add((((v245 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v495 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v443, v444) = (v328, v329);
														break 'b142;
													}
												}
												v446 = fla(cx.fp as u64 + 44288, 8);
												v447 = fla(cx.fp as u64 + 45568, 8);
												cpyb((cx.fp as u64 + 45568), (cx.fp as u64 + 44288), &v9, 8);
												(v385, v386, v387, v388) = (v326, v408, v443, v444);
												break 'b94;
											}
										}
									}
								}
								'b109: {
									v389 = fla(cx.fp as u64 + 45568, 8);
									v390 = fla(cx.fp as u64 + 41472, 8);
									cpyb((cx.fp as u64 + 41472), (cx.fp as u64 + 45568), &v9, 8);
									cpyb((cx.fp as u64 + 41216), (cx.fp as u64 + 41472), &v9, 8);
									v393 = cne_r(v347, splat(0u32 as u32));
									v396 = and_r(v393, splat(if ((v320 != 4294967295u32)) { u32::MAX } else { 0 }));
									v397 = any(&v396);
									if v397 {
										v526 = (cx.fp as u64 + 36368);
										v527 = (((v526 as u64)) as *const u32).read_unaligned();
										v528 = (((v179 as u64)) as *const u32).read_unaligned();
										v529 = v320.wrapping_add(v330);
										v530 = ld_u32(((cx.fp as u64 + 41216)) as *const u8, iota(0), 8);
										v532 = i9c4ef5f409bed639(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v396, splat64(v173 as u64), v178, v331, splat64(v169 as u64), v527, v528, splat64(v172 as u64), add_r(splat(v529 as u32), v530));
										break 'b109;
									} else {
										break 'b109;
									}
								}
								v535 = fla(cx.fp as u64 + 41220, 8);
								v536 = ld_u32(((cx.fp as u64 + 41220)) as *const u8, iota(0), 8);
								v537 = (((cx.fp as u64 + 41220).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
								v538 = v330.wrapping_add(v537);
								v539 = v324.wrapping_add(v88);
								if ((v539 < v321)) {
									(v324, v325, v326, v327, v328, v329, v330) = (v539, v347, v385, v386, v387, v388, v538);
									continue 'l67;
								} else {
									(v544, v545, v546, v547, v548, v549, v550, v551, v552, v553, v554, v555, v556, v557, v558, v559, v560, v561) = (v9, 0u32, splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), v538);
									break 'b68;
								}
							}
						} else {
							(v544, v545, v546, v547, v548, v549, v550, v551, v552, v553, v554, v555, v556, v557, v558, v559, v560, v561) = (v9, 0u32, splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), 0u32);
							break 'b68;
						}
					}
					'l68: loop {
						v562 = any(&v544);
						if v562 {
							v565 = splat(if ((v545 < v193)) { u32::MAX } else { 0 });
							v566 = and_r(v544, v565);
							v567 = any(&v566);
							if v567 {
								'b87: {
									v570 = add_r(splat(v545 as u32), v87);
									v572 = clt_r(v570, splat(v193 as u32));
									v573 = and_r(v566, v572);
									v574 = bic_r(v566, v572);
									v575 = any(&v573);
									if v575 {
										v578 = (cx.fp as u64 + 36368);
										v579 = (((v578 as u64)) as *const u32).read_unaligned();
										v580 = (cx.fp as u64 + 36372);
										v581 = (((v580 as u64)) as *const u32).read_unaligned();
										v582 = i462ae3d891b175e8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v573, splat64(v173 as u64), v178, splat64(v169 as u64), v570, v579, v581, splat64(0u64 as u64), splat(0u32 as u32));
										v583 = bsl_r(v573, v582, v546);
										v586 = v583;
										break 'b87;
									} else {
										v586 = v546;
										break 'b87;
									}
								}
								'b108: {
									v587 = bsl_r(v574, splat(0u32 as u32), v586);
									v588 = fla(cx.fp as u64 + 41216, 8);
									v589 = and_r(v87, splat(7));
									v590 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-3))));
									v591 = v88.checked_div(8u32).unwrap_or(0);
									if ((v591 <= 1u32)) {
										'b105: {
											v594 = fla(cx.fp as u64 + 44544, 4);
											{ let i = words1(iota(0)); stj_u32(v566, splat(0u32 as u32), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v567 {
												(v598, v599, v600, v601) = (v587, 1u32, v547, v548);
												'l104: loop {
													v602 = { let v = words1(v598); let l = words1(splat(v599 as u32)); let b = bits(&v566); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v603 = iota(cx.lid0 % 32);
													v605 = cge_r(v603, splat(v599 as u32));
													v606 = and_r(v566, v605);
													v607 = bic_r(v566, v605);
													v609 = bsl_r(v607, v598, bsl_r(v606, v602, v600));
													v610 = bsl_r(v566, v609, v601);
													v612 = cge_r(v589, splat(v599 as u32));
													v613 = and_r(v566, v612);
													v615 = bsl_r(v613, add_r(v598, v610), v598);
													if v567 {
														v637 = v599.wrapping_shl(1u32 as u32);
														if v567 {
															if ((v637 < 8u32)) {
																(v598, v599, v600, v601) = (v615, v637, v609, v610);
																continue 'l104;
															} else {
																(v617, v618, v619) = (v615, v609, v610);
																break 'b105;
															}
														} else {
															(v617, v618, v619) = (v615, v609, v610);
															break 'b105;
														}
													} else {
														(v617, v618, v619) = (v615, v609, v610);
														break 'b105;
													}
												}
											} else {
												(v617, v618, v619) = (v587, v547, v548);
												break 'b105;
											}
										}
										v620 = bsl_r(v566, v617, v549);
										v621 = { let v = words1(v620); let l = words1(splat(7u32 as u32)); let b = bits(&v566); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										v622 = bsl_r(v566, v621, v550);
										{ let i = words1(iota(0)); stj_u32(v566, v622, |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v624 = bsl_r(v566, v617, v551);
										v625 = fla(cx.fp as u64 + 44288, 8);
										{ let i = words1(iota(0)); stj_u32(v566, sub_r(v624, v587), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v628 = fla(cx.fp as u64 + 44292, 8);
										v629 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(8 * r))));
										v630 = (((cx.fp as u64 + 44544).wrapping_add(first(&v566) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stj_u32(v566, splat(v630 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v632 = fla(cx.fp as u64 + 45568, 8);
										cpyb((cx.fp as u64 + 45568), (cx.fp as u64 + 44288), &v566, 8);
										(v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658) = (v618, v619, v620, v622, v624, v552, v553, v554, v555, v556, v557, v558, v559, v560);
										break 'b108;
									} else {
										if v567 {
											'b115: {
												v670 = fla(cx.fp as u64 + 44544, 4);
												if v567 {
													(v673, v674, v675, v676) = (v587, 1u32, v552, v553);
													'l114: loop {
														v677 = { let v = words1(v673); let l = words1(splat(v674 as u32)); let b = bits(&v566); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v678 = iota(cx.lid0 % 32);
														v680 = cge_r(v678, splat(v674 as u32));
														v681 = and_r(v566, v680);
														v682 = bic_r(v566, v680);
														v684 = bsl_r(v682, v673, bsl_r(v681, v677, v675));
														v685 = bsl_r(v566, v684, v676);
														v687 = cge_r(v589, splat(v674 as u32));
														v688 = and_r(v566, v687);
														v690 = bsl_r(v688, add_r(v673, v685), v673);
														if v567 {
															v704 = v674.wrapping_shl(1u32 as u32);
															if v567 {
																if ((v704 < 8u32)) {
																	(v673, v674, v675, v676) = (v690, v704, v684, v685);
																	continue 'l114;
																} else {
																	(v692, v693, v694) = (v690, v684, v685);
																	break 'b115;
																}
															} else {
																(v692, v693, v694) = (v690, v684, v685);
																break 'b115;
															}
														} else {
															(v692, v693, v694) = (v690, v684, v685);
															break 'b115;
														}
													}
												} else {
													(v692, v693, v694) = (v587, v552, v553);
													break 'b115;
												}
											}
											'b139: {
												v695 = bsl_r(v566, v692, v554);
												{ let i = words1(iota(0)); stj_u32(v566, v695, |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v698 = ceq_r(v589, splat(7u32 as u32));
												v699 = and_r(v566, v698);
												v700 = any(&v699);
												if v700 {
													v714 = add64(splat64(v42 as u64), mul64(cat_w(v590, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v715 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(8 * r))));
													{ let i = words1(v590); stj_u32(v699, v715, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b139;
												} else {
													break 'b139;
												}
											}
											'b166: {
												if ((v591 <= 8u32)) {
													'b158: {
														v723 = clt_r(v589, splat(v591 as u32));
														v724 = and_r(v566, v723);
														v725 = bic_r(v566, v723);
														v729 = ld_u32(base_on(&v724, 0u64.wrapping_add((v42 as u64))), ix_on(v724, v589), 4);
														v731 = bsl_r(v725, splat(0u32 as u32), bsl_r(v724, v729, v555));
														if v567 {
															(v747, v748, v749, v750) = (v731, 1u32, v556, v557);
															'l157: loop {
																v751 = { let v = words1(v747); let l = words1(splat(v748 as u32)); let b = bits(&v566); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v752 = iota(cx.lid0 % 32);
																v754 = cge_r(v752, splat(v748 as u32));
																v755 = and_r(v566, v754);
																v756 = bic_r(v566, v754);
																v758 = bsl_r(v756, v747, bsl_r(v755, v751, v749));
																v759 = bsl_r(v566, v758, v750);
																v761 = cge_r(v589, splat(v748 as u32));
																v762 = and_r(v566, v761);
																v764 = bsl_r(v762, add_r(v747, v759), v747);
																if v567 {
																	v786 = v748.wrapping_shl(1u32 as u32);
																	if v567 {
																		if ((v786 < 8u32)) {
																			(v747, v748, v749, v750) = (v764, v786, v758, v759);
																			continue 'l157;
																		} else {
																			(v766, v767, v768) = (v764, v758, v759);
																			break 'b158;
																		}
																	} else {
																		(v766, v767, v768) = (v764, v758, v759);
																		break 'b158;
																	}
																} else {
																	(v766, v767, v768) = (v764, v758, v759);
																	break 'b158;
																}
															}
														} else {
															(v766, v767, v768) = (v731, v556, v557);
															break 'b158;
														}
													}
													v769 = bsl_r(v566, v766, v558);
													v770 = fla(cx.fp as u64 + 44288, 8);
													v771 = sub_r(v769, v731);
													v773 = { let v = words1(v771); let l = words1(and_r(v590, splat(7u32 as u32))); let b = bits(&v566); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v774 = bsl_r(v566, v773, v559);
													v775 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(8 * r))));
													{ let i = words1(iota(0)); stj_u32(v566, sub_r(add_r(v774, v775), v587), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v779 = fla(cx.fp as u64 + 44292, 8);
													v780 = { let v = words1(v769); let l = words1(splat(7u32 as u32)); let b = bits(&v566); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v781 = bsl_r(v566, v780, v560);
													{ let i = words1(iota(0)); stj_u32(v566, v781, |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v736, v737, v738, v739, v740, v741) = (v731, v767, v768, v769, v774, v781);
													break 'b166;
												} else {
													'b161: {
														v733 = and_r(v566, v117);
														v734 = any(&v733);
														if v734 {
															'b169: {
																if v734 {
																	if ((0u32 < v591)) {
																		(v813, v814) = (0u32, 0u32);
																		'l174: loop {
																			v817 = v42.wrapping_add((((v813 as u64)).wrapping_mul(4u64)));
																			v818 = (((v817 as u64)) as *const u32).read_unaligned();
																			(((v817 as u64)) as *mut u32).write_unaligned(v814);
																			v820 = v814.wrapping_add(v818);
																			if v734 {
																				v833 = v813.wrapping_add(1u32);
																				if v734 {
																					if ((v833 < v591)) {
																						(v813, v814) = (v833, v820);
																						continue 'l174;
																					} else {
																						v822 = v820;
																						break 'b169;
																					}
																				} else {
																					v822 = v820;
																					break 'b169;
																				}
																			} else {
																				v822 = v820;
																				break 'b169;
																			}
																		}
																	} else {
																		v822 = 0u32;
																		break 'b169;
																	}
																} else {
																	v822 = 0u32;
																	break 'b169;
																}
															}
															(((v42.wrapping_add((((v591 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v822);
															break 'b161;
														} else {
															break 'b161;
														}
													}
													v797 = fla(cx.fp as u64 + 44288, 8);
													v801 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, ix_on(v566, v590), 4);
													v802 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(8 * r))));
													{ let i = words1(iota(0)); stj_u32(v566, sub_r(add_r(v801, v802), v587), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v806 = fla(cx.fp as u64 + 44292, 8);
													v810 = (((v42.wrapping_add((((v591 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stj_u32(v566, splat(v810 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v736, v737, v738, v739, v740, v741) = (v555, v556, v557, v558, v559, v560);
													break 'b166;
												}
											}
											v743 = fla(cx.fp as u64 + 44288, 8);
											v744 = fla(cx.fp as u64 + 45568, 8);
											cpyb((cx.fp as u64 + 45568), (cx.fp as u64 + 44288), &v566, 8);
											(v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658) = (v547, v548, v549, v550, v551, v693, v694, v695, v736, v737, v738, v739, v740, v741);
											break 'b108;
										} else {
											(v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658) = (v547, v548, v549, v550, v551, v552, v553, v554, v555, v556, v557, v558, v559, v560);
											break 'b108;
										}
									}
								}
								'b129: {
									v659 = fla(cx.fp as u64 + 45568, 8);
									v660 = fla(cx.fp as u64 + 41472, 8);
									cpyb((cx.fp as u64 + 41472), (cx.fp as u64 + 45568), &v566, 8);
									cpyb((cx.fp as u64 + 41216), (cx.fp as u64 + 41472), &v566, 8);
									v663 = cne_r(v587, splat(0u32 as u32));
									v666 = and_r(v663, splat(if ((v320 != 4294967295u32)) { u32::MAX } else { 0 }));
									v667 = and_r(v566, v666);
									v668 = any(&v667);
									if v668 {
										v841 = (cx.fp as u64 + 36368);
										v842 = (((v841 as u64)) as *const u32).read_unaligned();
										v843 = (cx.fp as u64 + 36372);
										v844 = (((v843 as u64)) as *const u32).read_unaligned();
										v845 = v320.wrapping_add(v561);
										v846 = ld_u32(((cx.fp as u64 + 41216)) as *const u8, iota(0), 8);
										v848 = i462ae3d891b175e8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v667, splat64(v173 as u64), v178, splat64(v169 as u64), v570, v842, v844, splat64(v172 as u64), add_r(splat(v845 as u32), v846));
										break 'b129;
									} else {
										break 'b129;
									}
								}
								v851 = fla(cx.fp as u64 + 41220, 8);
								v852 = ld_u32(((cx.fp as u64 + 41220)) as *const u8, iota(0), 8);
								v853 = (((cx.fp as u64 + 41220).wrapping_add(first(&v566) as u64 * 8)) as *const u32).read_unaligned();
								v855 = if any(&v566) { v561.wrapping_add(v853) } else { v561 };
								if v567 {
									v858 = if any(&v566) { v545.wrapping_add(v88) } else { v545 };
									(v544, v545, v546, v547, v548, v549, v550, v551, v552, v553, v554, v555, v556, v557, v558, v559, v560, v561) = (v566, v858, v587, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v855);
									continue 'l68;
								} else {
									return;
								}
							} else {
								return;
							}
						} else {
							return;
						}
					}
				}
			}
		}
	}
}

/// `merge_ranks_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37ea00009cef7412(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: u64;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v224: R<2>;
	let mut v228: u64;
	let mut v231: R<1>;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v239: u64;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v246: R<2>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v259: u64;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v271: R<2>;
	let mut v275: u64;
	let mut v278: R<2>;
	let mut v279: u64;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: u64;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v292: R<2>;
	let mut v296: u64;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v303: R<2>;
	let mut v307: u64;
	let mut v310: R<1>;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v318: u64;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v325: R<2>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	v7 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7936);
	v52 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 114176);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v57 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			'b13: {
				v110 = fla(cx.fp as u64 + 19968, 208);
				v111 = fla(cx.fp as u64 + 26624, 208);
				ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v65, v68, false);
				v113 = fla(cx.fp as u64 + 116736, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 116736), &v98, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v98, 208);
				v116 = fla(cx.fp as u64 + 33280, 64);
				v117 = v65.wrapping_add(4u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v118);
				v120 = fla(cx.fp as u64 + 20172, 208);
				v121 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v122 = fla(cx.fp as u64 + 35328, 64);
				v124 = splat(if ((v119 == v119)) { u32::MAX } else { 0 });
				v125 = bic_r(v98, v124);
				v126 = any(&v125);
				if v126 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, splat64(v119 as u64), v121);
					v130 = fla(cx.fp as u64 + 100352, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 100352), &v98, 64);
					break 'b13;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v119, v121);
					v134 = fla(cx.fp as u64 + 100352, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 100352), &v98, 64);
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v98, 64);
				v138 = (((v117 as u64)) as *const u32).read_unaligned();
				v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v138);
				v140 = fla(cx.fp as u64 + 37632, 104);
				v142 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v143 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v142);
				v144 = fla(cx.fp as u64 + 97280, 64);
				cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v98, 64);
				v146 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
				v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v98);
				v149 = fla(cx.fp as u64 + 40960, 104);
				v151 = splat(if ((v143 == v143)) { u32::MAX } else { 0 });
				v152 = bic_r(v98, v151);
				v153 = (l64(v110)[first(&v98)] as u64);
				v155 = eq64(v110, splat64(v153 as u64));
				v156 = bic_r(v98, v155);
				v157 = orr_r(v152, v156);
				v158 = any(&v157);
				if v158 {
					i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, splat64(v143 as u64), v110, v148);
					v161 = fla(cx.fp as u64 + 122880, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 122880), &v98, 104);
					break 'b16;
				} else {
					ia22fdb83c28ecf2c(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v143, v153, v148);
					v165 = fla(cx.fp as u64 + 122880, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 122880), &v98, 104);
					break 'b16;
				}
			}
			'b19: {
				cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v98, 104);
				v169 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v171 = lda_u32(add64(v169, splat64(20u64 as u64)), v98);
				v173 = clt_r(v79, v171);
				v174 = and_r(v98, v173);
				v175 = any(&v174);
				if v175 {
					iaac6a2b9ca9d93e2(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v174, v110, v116, v140, splat64(v139 as u64), v79);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v98, 64);
				v181 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
				v183 = lda_u32(add64(v181, splat64(0u64 as u64)), v98);
				v185 = clt_r(v79, v183);
				v186 = and_r(v98, v185);
				v187 = any(&v186);
				if v187 {
					v189 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v190 = fla(cx.fp as u64 + 33296, 64);
					v191 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
					cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v186, 64);
					v193 = fla(cx.fp as u64 + 99328, 16);
					v194 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u64(v186, v194, |j| (((cx.fp as u64 + 99328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v196 = fla(cx.fp as u64 + 99336, 16);
					v197 = fla(cx.fp as u64 + 97304, 64);
					v198 = ld_u32(((cx.fp as u64 + 97304)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v186, v198, |j| (((cx.fp as u64 + 99336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v200 = fla(cx.fp as u64 + 99340, 16);
					v201 = fla(cx.fp as u64 + 97324, 64);
					v202 = ld_u32(((cx.fp as u64 + 97324)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v186, v202, |j| (((cx.fp as u64 + 99340)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v204 = fla(cx.fp as u64 + 99840, 16);
					cpyb((cx.fp as u64 + 99840), (cx.fp as u64 + 99328), &v186, 16);
					v206 = fla(cx.fp as u64 + 44288, 16);
					cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 99840), &v186, 16);
					cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v186, 64);
					v209 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
					v211 = lda_u32(add64(v209, splat64(0u64 as u64)), v186);
					v212 = if1af48f5f9aa59e4(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v186, v206, v211, v79);
					sta_u32(add64(v189, cat_w(add_r(v191, mul_r(splat(4u32 as u32), v212)), R([vdupq_n_u32(0); 1]))), v186, v79);
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v220 = fla(cx.fp as u64 + 44800, 216);
				v221 = any(&v156);
				if v221 {
					i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v110);
					v224 = fla(cx.fp as u64 + 112640, 216);
					cpyb((cx.fp as u64 + 44800), (cx.fp as u64 + 112640), &v98, 216);
					break 'b25;
				} else {
					i694b21298f970716(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v153);
					v228 = (cx.fp as u64 + 112640);
					cpy(at((cx.fp as u64 + 44800), iota(0), 216), [(v228 as u64); 8], &v98, 216);
					break 'b25;
				}
			}
			'b28: {
				v231 = ld_u32(((cx.fp as u64 + 44800)) as *const u8, iota(0), 216);
				v232 = fla(cx.fp as u64 + 51712, 216);
				if v221 {
					i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v110);
					v235 = fla(cx.fp as u64 + 112640, 216);
					cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 112640), &v98, 216);
					break 'b28;
				} else {
					i694b21298f970716(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v153);
					v239 = (cx.fp as u64 + 112640);
					cpy(at((cx.fp as u64 + 51712), iota(0), 216), [(v239 as u64); 8], &v98, 216);
					break 'b28;
				}
			}
			v243 = ld_u32(((cx.fp as u64 + 51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v244 = add_r(v231, v243);
			cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v98, 64);
			v246 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
			v248 = lda_u32(add64(v246, splat64(4u64 as u64)), v98);
			v251 = clt_r(v79, mul_r(v244, v248));
			v252 = and_r(v98, v251);
			v253 = any(&v252);
			if v253 {
				'b33: {
					v255 = ld_u64(((cx.fp as u64 + 37632)) as *const u8, iota(0), 104);
					v256 = fla(cx.fp as u64 + 37656, 104);
					v257 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
					v258 = fla(cx.fp as u64 + 67584, 472);
					v259 = (l64(v110)[first(&v252)] as u64);
					v261 = eq64(v110, splat64(v259 as u64));
					v262 = bic_r(v252, v261);
					v264 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
					v265 = bic_r(v252, v264);
					v266 = orr_r(v262, v265);
					v267 = any(&v266);
					if v267 {
						ib365c7fda7ae73f9(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v110, splat64(v139 as u64));
						v271 = fla(cx.fp as u64 + 134144, 472);
						cpyb((cx.fp as u64 + 67584), (cx.fp as u64 + 134144), &v252, 472);
						break 'b33;
					} else {
						i00874f75a00f437f(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v259, v139);
						v275 = (cx.fp as u64 + 134144);
						cpy(at((cx.fp as u64 + 67584), iota(0), 472), [(v275 as u64); 8], &v252, 472);
						break 'b33;
					}
				}
				'b36: {
					v278 = fla(cx.fp as u64 + 58624, 280);
					v279 = (l64(v140)[first(&v252)] as u64);
					v281 = eq64(v140, splat64(v279 as u64));
					v282 = bic_r(v252, v281);
					v283 = (l64(v258)[first(&v252)] as u64);
					v285 = eq64(v258, splat64(v283 as u64));
					v286 = bic_r(v252, v285);
					v287 = orr_r(v282, v286);
					v288 = orr_r(v287, v265);
					v289 = any(&v288);
					if v289 {
						i214585e2925614e6(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v140, v258, splat64(v139 as u64));
						v292 = fla(cx.fp as u64 + 124928, 280);
						cpyb((cx.fp as u64 + 58624), (cx.fp as u64 + 124928), &v252, 280);
						break 'b36;
					} else {
						i06edbab8576ada63(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v279, v283, v139);
						v296 = (cx.fp as u64 + 124928);
						cpy(at((cx.fp as u64 + 58624), iota(0), 280), [(v296 as u64); 8], &v252, 280);
						break 'b36;
					}
				}
				'b39: {
					v299 = fla(cx.fp as u64 + 82688, 216);
					v300 = any(&v262);
					if v300 {
						i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v110);
						v303 = fla(cx.fp as u64 + 112640, 216);
						cpyb((cx.fp as u64 + 82688), (cx.fp as u64 + 112640), &v252, 216);
						break 'b39;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v259);
						v307 = (cx.fp as u64 + 112640);
						cpy(at((cx.fp as u64 + 82688), iota(0), 216), [(v307 as u64); 8], &v252, 216);
						break 'b39;
					}
				}
				'b42: {
					v310 = ld_u32(((cx.fp as u64 + 82688)) as *const u8, iota(0), 216);
					v311 = fla(cx.fp as u64 + 89600, 216);
					if v300 {
						i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v110);
						v314 = fla(cx.fp as u64 + 112640, 216);
						cpyb((cx.fp as u64 + 89600), (cx.fp as u64 + 112640), &v252, 216);
						break 'b42;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v259);
						v318 = (cx.fp as u64 + 112640);
						cpy(at((cx.fp as u64 + 89600), iota(0), 216), [(v318 as u64); 8], &v252, 216);
						break 'b42;
					}
				}
				v322 = ld_u32(((cx.fp as u64 + 89600).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v323 = add_r(v310, v322);
				cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v252, 64);
				v325 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
				v327 = lda_u32(add64(v325, splat64(4u64 as u64)), v252);
				v329 = i5ffaf53df9868f45(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v278, mul_r(v323, v327), v79);
				sta_u32(add64(v255, cat_w(add_r(v257, mul_r(splat(4u32 as u32), v329)), R([vdupq_n_u32(0); 1]))), v252, v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ix_place_pass`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37ffaf20a2b26385(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v25: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = a4;
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = a4;
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = i4d3e773b1a25e83b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(v25, mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 1])));
	v35 = add_r(v19, mul_r(splat(4u32 as u32), a7));
	v38 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	{ let i = words1(v31); stj_u32(v0, v38, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `k0_pass_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i382011145fb59c51(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v145: u32;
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
								v145 = ib50105b7c0541076(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, splat(v145 as u32), v82);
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

/// `seq_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3823741693e146f3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v4: i64;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	'b5: {
		v0 = k;
		v4 = 0i64;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v19 = i0224838abe71ac04(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2);
				v20 = lda_u32(a1, v0);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v0, v22);
				v24 = bic_r(v0, v22);
				v25 = any(&v23);
				if v25 {
					v31 = add64(a1, splat64(8u64 as u64));
					v32 = lda_u32(v31, v23);
					v33 = lda_u32(v31, v23);
					v35 = i4d7344374e638775(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v23, a0, a1, a2, cge_r(v33, splat(3u32 as u32)));
					v36 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v23, v32, v19, v35);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat64(v4 as u64);
					break 'b6;
				}
			}
			v40 = bsl_w(v24, v19, v39);
			v29 = v40;
			break 'b5;
		} else {
			v27 = i0de71dc42637e0c1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `atoms_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3854d65e70047397(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u64) {
	let mut v3: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v63: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v77: R<1>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	v3 = k;
	v14 = (l64(a0)[first(&v3)] as u64);
	v16 = eq64(a0, splat64(v14 as u64));
	v17 = bic_r(v3, v16);
	v18 = any(&v17);
	if v18 {
		v20 = add64(a0, splat64(8u64 as u64));
		v21 = lda_u32(v20, v3);
		v22 = add_r(v21, splat(80u32 as u32));
		v25 = and_r(v22, splat(((!7u32)) as u32));
		v26 = lda_u64(a0, v3);
		v29 = lda_u32(add64(v26, cat_w(v22, R([vdupq_n_u32(0); 1]))), v3);
		v32 = add_r(v25, mul_r(v29, splat((8i64 as i32) as u32)));
		v33 = lda_u64(a0, v3);
		v34 = lda_u32(v20, v3);
		v38 = lda_u32(add64(v33, cat_w(add_r(v34, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
		v40 = and_r(splat(((a2 as u32)) as u32), v38);
		(v44, v45) = (v3, v40);
		'l3: loop {
			'b8: {
				v46 = any(&v44);
				if v46 {
					v63 = lda_u64(a0, v44);
					v68 = lda_u32(add64(v63, cat_w(add_r(v32, mul_r(splat(8u32 as u32), v45)), R([vdupq_n_u32(0); 1]))), v44);
					v70 = cne_r(v68, splat(0u32 as u32));
					v71 = and_r(v44, v70);
					v72 = any(&v71);
					if v72 {
						v77 = bsl_r(v71, and_r(add_r(v45, splat(1u32 as u32)), v38), v45);
						(v44, v45) = (v71, v77);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v48 = lda_u64(a0, v3);
			v50 = add_r(v32, mul_r(splat(8u32 as u32), v45));
			v53 = add64(v48, cat_w(add_r(v50, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
			sta_u32(v53, v3, splat(((a2.wrapping_shr(32u64 as u32) as u32)) as u32));
			v57 = lda_u64(a0, v3);
			v59 = add64(v57, cat_w(v50, R([vdupq_n_u32(0); 1])));
			sta_u32(v59, v3, splat(a1.wrapping_add(1u32) as u32));
			return ;
		}
	} else {
		i7e7b7de815b010fd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v14, a1, a2);
		return ;
	}
}

/// `delta_batch_in_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i385786506e80a326(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v6: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v34: bool;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v56: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v105: u32;
	let mut v88: u64;
	let mut v93: u32;
	let mut v97: u32;
	v6 = k;
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0 as u64)) as *const u32).read_unaligned();
	v23 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v27 = cne_r(a3, splat(0u32 as u32));
	v28 = and_r(v6, v27);
	v29 = bic_r(v6, v28);
	v30 = any(&v29);
	if v30 {
		'b5: {
			v33 = (((a2.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v34 = (v33 != 0u32);
			if v34 {
				(((a2.wrapping_add((((8u32.wrapping_add(v20) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
				break 'b5;
			} else {
				v43 = a2.wrapping_add(8u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				(((v43 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
				break 'b5;
			}
		}
		if v30 {
			if ((0u32 < v21)) {
				v49 = 0u32;
				'l10: loop {
					'b13: {
						v56 = a1.wrapping_add((((v49.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						if v34 {
							(((v56.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
							break 'b13;
						} else {
							break 'b13;
						}
					}
					'b18: {
						if v30 {
							if ((0u32 < v23)) {
								v69 = 0u32;
								'l19: loop {
									'b26: {
										v76 = (((a2.wrapping_add((((v25.wrapping_add(v49.wrapping_mul(v23)).wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v76 != 4294967295u32)) {
											v88 = v56.wrapping_add((((60u32.wrapping_add(v69) as u64)).wrapping_mul(4u64)));
											v93 = (((a2.wrapping_add((((72u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v88 as u64)) as *mut u32).write_unaligned(v93);
											break 'b26;
										} else {
											break 'b26;
										}
									}
									if v30 {
										v97 = v69.wrapping_add(1u32);
										if v30 {
											if ((v97 < v23)) {
												v69 = v97;
												continue 'l19;
											} else {
												break 'b18;
											}
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					if v30 {
						v105 = v49.wrapping_add(1u32);
						if v30 {
							if ((v105 < v21)) {
								v49 = v105;
								continue 'l10;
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
			return ;
		}
	} else {
		return ;
	}
}

/// `names_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3862ef4cfea542b4(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v47: R<1>;
	'b5: {
		v0 = k;
		v8 = ia53a539db4d0c20a(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla(cx.fp as u64 + 768, 56);
		v11 = fla(cx.fp as u64 + 2560, 24);
		ife65c97724990058(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
		v13 = fla(cx.fp as u64 + 7168, 24);
		cpyb((cx.fp as u64 + 2560), (cx.fp as u64 + 7168), &v0, 24);
		cpy(at((cx.fp as u64 + 768), iota(0), 56), at((cx.fp as u64 + 2560), iota(0), 24), &v0, 24);
		v16 = fla(cx.fp as u64 + 817, 56);
		v17 = ceq_r(v9, splat(41u32 as u32));
		{ let i = words1(iota(0)); stj_u8(v0, and_r(orr_r(v17, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64 + 817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v21 = fla(cx.fp as u64 + 816, 56);
		v22 = cne_r(ld_u8(((cx.fp as u64 + 817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
		v23 = v22;
		v24 = bic_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = cge_r(v9, splat(51u32 as u32));
				v28 = v27;
				v29 = and_r(v24, v28);
				v30 = any(&v29);
				if v30 {
					v42 = ie1d56940850b9238(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v29, a0, a1);
					v43 = bsl_r(v29, v42, v27);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v27;
					break 'b6;
				}
			}
			v47 = bsl_r(v24, v46, v22);
			v33 = v47;
			break 'b5;
		} else {
			v33 = v22;
			break 'b5;
		}
	}
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v33, splat(1)), |j| (((cx.fp as u64 + 816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 818, 56);
	v37 = i836f3cdae4da1170(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, splat64(a0 as u64), a1, add64(v10, splat64(24u64 as u64)));
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v37, splat(1)), |j| (((cx.fp as u64 + 818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 3584, 56);
	cpyb((cx.fp as u64 + 3584), (cx.fp as u64 + 768), &v0, 56);
	return ;
}

/// `delta_batch_in`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38799e6de8c5698a(cx: Cx) {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<1>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i385786506e80a326(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, v2, v3, v4, v40);
	return;
}

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i387b2168e08410a1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v165: u32;
	let mut v166: R<1>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v208: u32;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v219: u32;
	let mut v214: u32;
	let mut v215: u64;
	let mut v217: u32;
	let mut v204: R<1>;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v225: u32;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v252: u32;
	let mut v253: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v282: u64;
	let mut v283: u32;
	let mut v284: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v367: u64;
	let mut v368: R<2>;
	let mut v369: u64;
	let mut v372: u64;
	let mut v373: R<2>;
	let mut v374: u64;
	let mut v318: u32;
	let mut v319: R<1>;
	let mut v324: R<1>;
	let mut v326: R<2>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v337: bool;
	let mut v356: R<1>;
	let mut v339: u32;
	let mut v340: R<1>;
	let mut v345: R<1>;
	let mut v347: R<2>;
	let mut v352: R<1>;
	v13 = k;
	v43 = 0u32;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 41984);
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v13, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v13, v109);
		v111 = bic_r(v13, v110);
		v112 = any(&v111);
		if v112 {
			v124 = cne_r(v92, splat(0u32 as u32));
			v125 = and_r(v111, v124);
			v126 = orr_r(v110, v125);
			v127 = bic_r(v111, v126);
			v128 = any(&v127);
			if v128 {
				v132 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v133 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v132);
				v135 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v135);
				v138 = (((v136.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v140 = (((v133.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v141 = 4u32.wrapping_add(v140);
				v142 = (((v81 as u64)) as *const u32).read_unaligned();
				(v145, v146, v147, v148, v149, v150, v151) = (v127, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v152 = any(&v145);
						if v152 {
							v159 = clt_r(v146, splat(v138 as u32));
							v160 = and_r(v145, v159);
							v161 = any(&v160);
							if v161 {
								'b23: {
									v165 = (((v136.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v166 = bsl_r(v160, splat(v165 as u32), v147);
									v171 = bsl_r(v160, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v166, v146), splat(3u32 as u32)))), v148);
									v174 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v160, v171), 1);
									v177 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v174.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
									v178 = and_r(v160, v177);
									v179 = bic_r(v160, v178);
									v180 = bic_r(v179, v126);
									v181 = any(&v180);
									if v181 {
										v184 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v180, splat64(v133 as u64), splat64(v136 as u64), v146, v142);
										v185 = v184;
										v186 = and_r(v180, v185);
										v187 = bic_r(v180, v185);
										v188 = and_r(v174, splat(268435455u32 as u32));
										v190 = bsl_r(v186, add_r(v149, v188), v149);
										v192 = bsl_r(v187, add_r(v150, v188), v150);
										v194 = bsl_r(v187, add_r(v151, splat(1u32 as u32)), v151);
										(v197, v198, v199) = (v190, v192, v194);
										break 'b23;
									} else {
										(v197, v198, v199) = (v149, v150, v151);
										break 'b23;
									}
								}
								v200 = bic_r(v160, v126);
								v201 = any(&v200);
								if v201 {
									v204 = bsl_r(v200, add_r(v146, splat(1u32 as u32)), v146);
									(v145, v146, v147, v148, v149, v150, v151) = (v200, v204, v166, v171, v197, v198, v199);
									continue 'l13;
								} else {
									(v154, v155, v156) = (v198, v197, v199);
									break 'b18;
								}
							} else {
								(v154, v155, v156) = (v150, v149, v151);
								break 'b18;
							}
						} else {
							(v154, v155, v156) = (v150, v149, v151);
							break 'b18;
						}
					}
					if v128 {
						'b28: {
							v208 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v208 != 0u32)) {
								v219 = 0u32;
								break 'b28;
							} else {
								v214 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v215 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v214);
								v217 = (((v215.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v219 = v217;
								break 'b28;
							}
						}
						v220 = v78.wrapping_add(28u64);
						v221 = (((v220 as u64)) as *const u32).read_unaligned();
						v222 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v221);
						v224 = (((v222.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v225 = 4u32.wrapping_mul(v141);
						v230 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v89, 4u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v225 as u32), add_r(splat(v219 as u32), v154))), R([vdupq_n_u32(0); 1])));
						v232 = ceq_r(v230, R([vdupq_n_u32(0); 1]));
						v233 = and_r(v127, v232);
						v234 = orr_r(v126, v233);
						v235 = bic_r(v127, v234);
						v236 = any(&v235);
						if v236 {
							v242 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v235, v89, 7u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v225 as u32), add_r(splat(v224 as u32), v155))), R([vdupq_n_u32(0); 1])));
							v244 = ceq_r(v242, R([vdupq_n_u32(0); 1]));
							v245 = and_r(v235, v244);
							v246 = orr_r(v234, v245);
							v247 = bic_r(v235, v246);
							v248 = any(&v247);
							if v248 {
								v252 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v253 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v247, v64, v252);
								v254 = (((v220 as u64)) as *const u32).read_unaligned();
								v255 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v247, v64, v254);
								v257 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v258 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v247, v64, v257);
								(v261, v262, v263, v264, v265, v266, v267, v268, v269, v270) = (v247, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v224 as u32), splat(v43 as u32), splat(v43 as u32), splat(v219 as u32));
								'l33: loop {
									'b38: {
										v271 = any(&v261);
										if v271 {
											v277 = clt_r(v262, splat(v138 as u32));
											v278 = and_r(v261, v277);
											v279 = any(&v278);
											if v279 {
												'b45: {
													v282 = v136.wrapping_add(324u64);
													v283 = (((v282 as u64)) as *const u32).read_unaligned();
													v284 = bsl_r(v278, splat(v283 as u32), v263);
													v289 = bsl_r(v278, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v284, v262), splat(3u32 as u32)))), v264);
													v292 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v278, v289), 1);
													v295 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v292.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
													v296 = and_r(v278, v295);
													v297 = bic_r(v278, v296);
													v298 = bic_r(v297, v246);
													v299 = any(&v298);
													if v299 {
														'b46: {
															v302 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v298, splat64(v133 as u64), splat64(v136 as u64), v262, v142);
															v303 = v302;
															v304 = and_r(v298, v303);
															v305 = bic_r(v298, v303);
															v306 = any(&v304);
															if v306 {
																v318 = (((v282 as u64)) as *const u32).read_unaligned();
																v319 = bsl_r(v304, splat(v318 as u32), v265);
																v324 = bsl_r(v304, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v319, v262), splat(3u32 as u32)))), v266);
																v326 = add64(splat64(v136 as u64), cat_w(v324, R([vdupq_n_u32(0); 1])));
																{ let i = words1(v324); stj_u32(v304, orr_r(splat(536870912u32 as u32), v267), |j| ((0u64.wrapping_add((v136 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v331 = bsl_r(v304, add_r(v267, and_r(v292, splat(268435455u32 as u32))), v267);
																(v334, v335, v336) = (v319, v324, v331);
																break 'b46;
															} else {
																(v334, v335, v336) = (v265, v266, v267);
																break 'b46;
															}
														}
														v337 = any(&v305);
														if v337 {
															v339 = (((v282 as u64)) as *const u32).read_unaligned();
															v340 = bsl_r(v305, splat(v339 as u32), v268);
															v345 = bsl_r(v305, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v340, v262), splat(3u32 as u32)))), v269);
															v347 = add64(splat64(v136 as u64), cat_w(v345, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v345); stj_u32(v305, orr_r(splat(536870912u32 as u32), v270), |j| ((0u64.wrapping_add((v136 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v352 = bsl_r(v305, add_r(v270, and_r(v292, splat(268435455u32 as u32))), v270);
															(v309, v310, v311, v312, v313, v314) = (v334, v335, v336, v340, v345, v352);
															break 'b45;
														} else {
															(v309, v310, v311, v312, v313, v314) = (v334, v335, v336, v268, v269, v270);
															break 'b45;
														}
													} else {
														(v309, v310, v311, v312, v313, v314) = (v265, v266, v267, v268, v269, v270);
														break 'b45;
													}
												}
												v315 = bic_r(v278, v246);
												v316 = any(&v315);
												if v316 {
													v356 = bsl_r(v315, add_r(v262, splat(1u32 as u32)), v262);
													(v261, v262, v263, v264, v265, v266, v267, v268, v269, v270) = (v315, v356, v284, v289, v309, v310, v311, v312, v313, v314);
													continue 'l33;
												} else {
													(v273, v274) = (v314, v311);
													break 'b38;
												}
											} else {
												(v273, v274) = (v270, v267);
												break 'b38;
											}
										} else {
											(v273, v274) = (v270, v267);
											break 'b38;
										}
									}
									if v248 {
										(((v253.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v273)[last(&v247)] as u32));
										(((v253.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v141);
										(((v255.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v274)[last(&v247)] as u32));
										(((v255.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v141);
										v367 = v258.wrapping_add(336u64);
										v368 = cat_w(v156, R([vdupq_n_u32(0); 1]));
										v369 = (((v367 as u64)) as *const u64).read_unaligned();
										(((v367 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v369 as u64), v368))[last(&v247)] as u64));
										v372 = v258.wrapping_add(328u64);
										v373 = cat_w(v154, R([vdupq_n_u32(0); 1]));
										v374 = (((v372 as u64)) as *const u64).read_unaligned();
										(((v372 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v374 as u64), v373))[last(&v247)] as u64));
										return ;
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

/// `house_hash_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i388d4dd05abd6fd2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v61: u64;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v96: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v141: R<2>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v208: u32;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v215: R<1>;
	let mut v218: u32;
	let mut v223: u32;
	let mut v225: R<1>;
	let mut v230: R<2>;
	let mut v232: u64;
	let mut v234: R<1>;
	let mut v236: u32;
	let mut v243: u32;
	let mut v251: u32;
	v7 = k;
	v61 = (l64(a3)[first(&v7)] as u64);
	v63 = eq64(a3, splat64(v61 as u64));
	v64 = bic_r(v7, v63);
	v65 = any(&v64);
	if v65 {
		v67 = (cx.fp as u64 + 7936);
		v68 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v70 = (cx.fp as u64 + 40448);
		{ let f = [(v70 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v68 as u64) as *mut u8, 176); }
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v67 as u64) as *mut u8, 176); }
		v73 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, a27);
		v75 = ceq_r(v73, splat(4294967295u32 as u32));
		v76 = and_r(v7, v75);
		v77 = bic_r(v7, v76);
		v78 = any(&v77);
		if v78 {
			'b7: {
				v82 = (words1(v73)[first(&v77)] as u32);
				v83 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v77, a5, a3, v82);
				v85 = lda_u32(add64(a3, splat64(12u64 as u64)), v77);
				v90 = bsl_w(v77, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v73, v85), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v92 = lda_u32(add64(a3, splat64(16u64 as u64)), v77);
				v96 = bsl_w(v77, add64(splat64(a2 as u64), cat_w(mul_r(v73, v92), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v102 = mul64(cat_w(mul_r(v73, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v104 = bsl_w(v77, add64(splat64(a4 as u64), v102), splat64(a4 as u64));
				v106 = bsl_w(v77, add64(splat64(a5 as u64), v102), splat64(a5 as u64));
				v109 = add_r(mul_r(sub_r(splat(a27 as u32), v83), splat(8u32 as u32)), a28);
				v110 = lda_u32(a3, v77);
				v115 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(0u32 as u32), v110), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v77);
				v116 = cge_r(v109, v115);
				v117 = v116;
				v118 = bic_r(v77, v117);
				v119 = any(&v118);
				if v119 {
					v123 = lda_u32(add64(v106, splat64(360u64 as u64)), v118);
					v124 = cne_r(v123, splat(0u32 as u32));
					v125 = v124;
					v126 = bic_r(v118, v125);
					v128 = lda_u32(add64(v106, splat64(364u64 as u64)), v126);
					v131 = bsl_r(v118, orr_r(v124, cne_r(v128, splat(0u32 as u32))), v116);
					v134 = v131;
					break 'b7;
				} else {
					v134 = v116;
					break 'b7;
				}
			}
			v135 = v134;
			v136 = and_r(v77, v135);
			v137 = orr_r(v76, v136);
			v138 = bic_r(v77, v137);
			v139 = any(&v138);
			if v139 {
				v141 = fla(cx.fp as u64 + 23808, 176);
				cpy(at((cx.fp as u64 + 23808), iota(0), 176), [(v67 as u64); 8], &v138, 176);
				v144 = lda_u32(add64(v90, splat64(0u64 as u64)), v138);
				v145 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v138, v141, v144);
				v146 = lda_u64(v96, v138);
				v148 = add64(v145, v146);
				v150 = lda_u32(add64(v148, splat64(336u64 as u64)), v138);
				v152 = lda_u32(add64(v148, splat64(332u64 as u64)), v138);
				v154 = clt_r(v150, v152);
				v155 = bic_r(v138, v154);
				v158 = cge_r(v109, bsl_r(v155, v152, v150));
				v159 = and_r(v138, v158);
				v160 = orr_r(v137, v159);
				v161 = bic_r(v138, v160);
				v162 = any(&v161);
				if v162 {
					v165 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v148, v109, splat(0u32 as u32));
					v167 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v67, (lo::<1, 2>(v165)));
					v168 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v148, v109, splat(1u32 as u32));
					v169 = lo::<1, 2>(v168);
					v170 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v148, v109, splat(2u32 as u32));
					v171 = lo::<1, 2>(v170);
					v172 = fla(cx.fp as u64 + 20992, 32);
					zrob((cx.fp as u64 + 20992), &v161, 32);
					{ let i = words1(iota(0)); stj_u32(v161, splat(1779033703u32 as u32), |j| (((cx.fp as u64 + 20992)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v175 = fla(cx.fp as u64 + 20996, 32);
					{ let i = words1(iota(0)); stj_u32(v161, splat(3144134277u32 as u32), |j| (((cx.fp as u64 + 20996)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v177 = fla(cx.fp as u64 + 21000, 32);
					{ let i = words1(iota(0)); stj_u32(v161, splat(1013904242u32 as u32), |j| (((cx.fp as u64 + 21000)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v179 = fla(cx.fp as u64 + 21004, 32);
					{ let i = words1(iota(0)); stj_u32(v161, splat(2773480762u32 as u32), |j| (((cx.fp as u64 + 21004)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v181 = fla(cx.fp as u64 + 21008, 32);
					{ let i = words1(iota(0)); stj_u32(v161, splat(1359893119u32 as u32), |j| (((cx.fp as u64 + 21008)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v183 = fla(cx.fp as u64 + 21012, 32);
					{ let i = words1(iota(0)); stj_u32(v161, splat(2600822924u32 as u32), |j| (((cx.fp as u64 + 21012)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v185 = fla(cx.fp as u64 + 21016, 32);
					{ let i = words1(iota(0)); stj_u32(v161, splat(528734635u32 as u32), |j| (((cx.fp as u64 + 21016)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v187 = fla(cx.fp as u64 + 21020, 32);
					{ let i = words1(iota(0)); stj_u32(v161, splat(1541459225u32 as u32), |j| (((cx.fp as u64 + 21020)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v191 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(v171, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
					(v194, v195) = (v161, splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v196 = any(&v194);
							if v196 {
								v203 = clt_r(v195, v191);
								v204 = and_r(v194, v203);
								v205 = any(&v204);
								if v205 {
									v208 = (words1(v195)[first(&v204)] as u32);
									ie36f2924ec5805dd(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v204, v172, v167, v169, v171, v208);
									v210 = bic_r(v204, v160);
									v211 = any(&v210);
									if v211 {
										v215 = bsl_r(v210, add_r(v195, splat(1u32 as u32)), v195);
										(v194, v195) = (v210, v215);
										continue 'l12;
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
						v199 = lda_u32(add64(v90, splat64(12u64 as u64)), v161);
						v200 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v67, v199);
						if v162 {
							v218 = 0u32;
							'l22: loop {
								'b26: {
									if v162 {
										v223 = 0u32;
										'l25: loop {
											v225 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v109));
											v230 = add64(v200, cat_w(add_r(add_r(v225, splat(4u32.wrapping_mul(v218) as u32)), splat(v223 as u32)), R([vdupq_n_u32(0); 1])));
											v232 = ((v218 as u64)).wrapping_mul(4u64);
											v234 = ld_u32(((cx.fp as u64 + 20992).wrapping_add((v232 as u64))) as *const u8, iota(0), 32);
											v236 = 24u32.wrapping_sub(8u32.wrapping_mul(v223));
											sta_u8(v230, v161, and_r(R(core::array::from_fn(|r| vshlq_u32(v234.0[r], vdupq_n_s32(-(((v236 as u32) % 32) as i32))))), splat(0xff)));
											if v162 {
												v243 = v223.wrapping_add(1u32);
												if v162 {
													if ((v243 < 4u32)) {
														v223 = v243;
														continue 'l25;
													} else {
														break 'b26;
													}
												} else {
													break 'b26;
												}
											} else {
												break 'b26;
											}
										}
									} else {
										break 'b26;
									}
								}
								if v162 {
									v251 = v218.wrapping_add(1u32);
									if v162 {
										if ((v251 < 8u32)) {
											v218 = v251;
											continue 'l22;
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
		i8bb86d2e4efd2081(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v61, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_encplan_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i390d702bb1cb3fc5(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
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
	let mut v104: R<1>;
	let mut v105: R<1>;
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
					i31e86cff99645ecc(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
					break 'b6;
				} else {
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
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
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v43, v45);
					v54 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
					break 'b9;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v47, v45);
					v58 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
				v62 = (((v41 as u64)) as *const u32).read_unaligned();
				v63 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v62 as u32));
				v64 = fla(cx.fp as u64 + 25088, 104);
				v66 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v66 as u32));
				v68 = fla(cx.fp as u64 + 32256, 64);
				cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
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
					i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v67, v23, v72);
					v86 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
					break 'b12;
				} else {
					ia22fdb83c28ecf2c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v74, v78, v72);
					v90 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
					break 'b12;
				}
			}
			cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v2, 104);
			cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
			v95 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(8u64 as u64)), v2);
			v99 = cne_r(v97, splat(0u32 as u32));
			v100 = bic_r(v2, v99);
			v101 = fla(cx.fp as u64 + 25188, 104);
			v102 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
			v104 = cne_r(v102, splat(0u32 as u32));
			v105 = bic_r(v100, v104);
			v107 = bsl_r(v100, bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
			v29 = v107;
			break 'b5;
		} else {
			v27 = iff4680d46b422e8f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

