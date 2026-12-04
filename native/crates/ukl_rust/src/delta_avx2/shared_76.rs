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
pub(super) unsafe fn ibd8b0f1b4157daaa(cx: Cx) {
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
	let mut v314: R<1>;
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
					v209 = i1e2404172a9550a6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v9, v173, v178);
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
							v228 = i874292a212f6b08b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v221, splat64(v173 as u64), v178, v215, splat64(v169 as u64), v226, v227, splat64(0u64 as u64), splat(0u32 as u32));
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
								v258 = i18b1aaa25e562d23(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v250, splat64(v173 as u64), v178, splat64(v169 as u64), v238, v255, v257, splat64(0u64 as u64), splat(0u32 as u32));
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
							v314 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v117, splat64(v172 as u64), v274);
							(((v313 as u64)) as *mut u32).write_unaligned((words1(v314)[last(&v117)] as u32));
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
										v342 = i874292a212f6b08b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v333, splat64(v173 as u64), v178, v331, splat64(v169 as u64), v340, v341, splat64(0u64 as u64), splat(0u32 as u32));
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
												cpy(at((cx.fp as u64 + 45568), iota(0), 8), at((cx.fp as u64 + 44288), iota(0), 8), &v9, 8);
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
												cpy(at((cx.fp as u64 + 45568), iota(0), 8), at((cx.fp as u64 + 44288), iota(0), 8), &v9, 8);
												(v385, v386, v387, v388) = (v326, v408, v443, v444);
												break 'b94;
											}
										}
									}
								}
								'b109: {
									v389 = fla(cx.fp as u64 + 45568, 8);
									v390 = fla(cx.fp as u64 + 41472, 8);
									cpy(at((cx.fp as u64 + 41472), iota(0), 8), at((cx.fp as u64 + 45568), iota(0), 8), &v9, 8);
									cpy(at((cx.fp as u64 + 41216), iota(0), 8), at((cx.fp as u64 + 41472), iota(0), 8), &v9, 8);
									v393 = cne_r(v347, splat(0u32 as u32));
									v396 = and_r(v393, splat(if ((v320 != 4294967295u32)) { u32::MAX } else { 0 }));
									v397 = any(&v396);
									if v397 {
										v526 = (cx.fp as u64 + 36368);
										v527 = (((v526 as u64)) as *const u32).read_unaligned();
										v528 = (((v179 as u64)) as *const u32).read_unaligned();
										v529 = v320.wrapping_add(v330);
										v530 = ld_u32(((cx.fp as u64 + 41216)) as *const u8, iota(0), 8);
										v532 = i874292a212f6b08b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v396, splat64(v173 as u64), v178, v331, splat64(v169 as u64), v527, v528, splat64(v172 as u64), add_r(splat(v529 as u32), v530));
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
										v582 = i18b1aaa25e562d23(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v573, splat64(v173 as u64), v178, splat64(v169 as u64), v570, v579, v581, splat64(0u64 as u64), splat(0u32 as u32));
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
										cpy(at((cx.fp as u64 + 45568), iota(0), 8), at((cx.fp as u64 + 44288), iota(0), 8), &v566, 8);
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
											cpy(at((cx.fp as u64 + 45568), iota(0), 8), at((cx.fp as u64 + 44288), iota(0), 8), &v566, 8);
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
									cpy(at((cx.fp as u64 + 41472), iota(0), 8), at((cx.fp as u64 + 45568), iota(0), 8), &v566, 8);
									cpy(at((cx.fp as u64 + 41216), iota(0), 8), at((cx.fp as u64 + 41472), iota(0), 8), &v566, 8);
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
										v848 = i18b1aaa25e562d23(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v667, splat64(v173 as u64), v178, splat64(v169 as u64), v570, v842, v844, splat64(v172 as u64), add_r(splat(v845 as u32), v846));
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

/// `consolidate_ranks_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdd425bae5347d49(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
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
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: u64;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	'b5: {
		v3 = k;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a3)[first(&v3)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = fla(cx.fp as u64 + 7424, 208);
				v25 = fla(cx.fp as u64 + 14080, 208);
				v26 = any(&v16);
				if v26 {
					i4c302e6cdbd9fd37(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, a1, a2, true);
					v33 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v3, 208);
					break 'b6;
				} else {
					i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v13, a1, a2, true);
					v37 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v3, 208);
				v41 = fla(cx.fp as u64 + 20736, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7628, 208);
				v46 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v47 = fla(cx.fp as u64 + 22784, 64);
				v48 = (l64(v44)[first(&v3)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v3, v50);
				v52 = any(&v51);
				if v52 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v44, v46);
					v55 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v3, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v48, v46);
					v59 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v3, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v3, 64);
			v63 = (((v42 as u64)) as *const u32).read_unaligned();
			v64 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, splat(v63 as u32));
			v65 = fla(cx.fp as u64 + 39424, 64);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
			v67 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v69 = lda_u32(add64(v67, splat64(8u64 as u64)), v3);
			v71 = cne_r(v69, splat(0u32 as u32));
			v72 = bic_r(v3, v71);
			v73 = any(&v72);
			if v73 {
				'b14: {
					v75 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					v77 = lda_u32(add64(v75, splat64(20u64 as u64)), v72);
					cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v72, 64);
					v79 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
					v81 = lda_u32(add64(v79, splat64(0u64 as u64)), v72);
					v83 = cgt_r(v77, v81);
					v84 = bic_r(v72, v83);
					v85 = bsl_r(v84, v81, v77);
					v86 = fla(cx.fp as u64 + 25088, 216);
					v87 = (l64(v24)[first(&v72)] as u64);
					v89 = eq64(v24, splat64(v87 as u64));
					v90 = bic_r(v72, v89);
					v91 = any(&v90);
					if v91 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v24);
						v95 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v72, 216);
						break 'b14;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v87);
						v99 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v72, 216);
						break 'b14;
					}
				}
				'b17: {
					v102 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v103 = fla(cx.fp as u64 + 32000, 216);
					if v91 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v24);
						v106 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v72, 216);
						break 'b17;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v87);
						v110 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v72, 216);
						break 'b17;
					}
				}
				v114 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v115 = add_r(v102, v114);
				cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v72, 64);
				v117 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v119 = lda_u32(add64(v117, splat64(4u64 as u64)), v72);
				v120 = mul_r(v115, v119);
				v122 = cgt_r(v85, v120);
				v123 = bic_r(v72, v122);
				v125 = bsl_r(v72, bsl_r(v123, v120, v85), splat(0u32 as u32));
				v30 = v125;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = i7603ea226153215a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `same_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdd5b3f36c57022a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v23: R<1>;
	let mut v49: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, splat(0u32 as u32), splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(v16, splat(a2 as u32));
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v36 = and_r((lo::<1, 2>(shrv64(splat64(a1 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v16), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32));
					v37 = ib781d73966044e85(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a3, v36);
					v38 = ib781d73966044e85(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a4, v36);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v49 = bsl_r(v44, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18) = (v44, v49, v42, v43);
						continue 'l1;
					} else {
						(v21, v22) = (v43, v42);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v22);
	}
}

/// `ix_rank`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibde4347001097472(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b4: {
		v1 = k;
		v7 = 0u32;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v16 = and_r(a2, splat(((!63u32)) as u32));
			v17 = add_r(v16, splat(64u32 as u32));
			v19 = clt_r(v17, a1);
			v20 = bic_r(v1, v19);
			v21 = bsl_r(v20, a1, v17);
			(v27, v28, v29, v30) = (v1, v16, splat(v7 as u32), v16);
			'l3: loop {
				v31 = any(&v27);
				if v31 {
					v34 = clt_r(v28, v21);
					v35 = and_r(v27, v34);
					v36 = any(&v35);
					if v36 {
						'b11: {
							v39 = cne_r(v28, a2);
							v40 = v39;
							v41 = and_r(v35, v40);
							v42 = any(&v41);
							if v42 {
								v45 = ie57bfc6324bf8498(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v41, a0, v28, a2);
								v46 = bsl_r(v41, v45, v39);
								v49 = v46;
								break 'b11;
							} else {
								v49 = v39;
								break 'b11;
							}
						}
						v50 = v49;
						v51 = and_r(v35, v50);
						v52 = bic_r(v35, v50);
						v54 = bsl_r(v52, splat(0u32 as u32), bsl_r(v51, splat(1u32 as u32), v29));
						v56 = bsl_r(v35, add_r(v30, v54), v30);
						if v36 {
							v59 = bsl_r(v35, add_r(v28, splat(1u32 as u32)), v28);
							(v27, v28, v29, v30) = (v35, v59, v54, v56);
							continue 'l3;
						} else {
							v25 = v56;
							break 'b4;
						}
					} else {
						v25 = v30;
						break 'b4;
					}
				} else {
					v25 = v30;
					break 'b4;
				}
			}
		} else {
			v23 = ib7688aed4422310f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `consolidate_rowsout_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibde903b758b0d67b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v84: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v144: u64;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: u64;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<2>;
	let mut v188: R<2>;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v240: R<2>;
	let mut v241: u64;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: u64;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v265: R<2>;
	let mut v269: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v257: R<2>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v291: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v294: R<2>;
	let mut v295: u64;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: u64;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v308: R<2>;
	let mut v312: R<2>;
	v6 = k;
	v49 = (l64(a3)[first(&v6)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 105984);
		{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v6, v63);
		v65 = bic_r(v6, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words1(v61)[first(&v65)] as u32);
				v71 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v65, a5, a3, v70);
				v73 = lda_u32(add64(a3, splat64(12u64 as u64)), v65);
				v78 = bsl_w(v65, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v61, v73), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v80 = lda_u32(add64(a3, splat64(16u64 as u64)), v65);
				v84 = bsl_w(v65, add64(splat64(a2 as u64), cat_w(mul_r(v61, v80), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v90 = mul64(cat_w(mul_r(v61, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v92 = bsl_w(v65, add64(splat64(a4 as u64), v90), splat64(a4 as u64));
				v94 = bsl_w(v65, add64(splat64(a5 as u64), v90), splat64(a5 as u64));
				v97 = add_r(mul_r(sub_r(splat(a27 as u32), v71), splat(8u32 as u32)), a28);
				v98 = lda_u32(a3, v65);
				v103 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v98), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v65);
				v104 = cge_r(v97, v103);
				v105 = v104;
				v106 = bic_r(v65, v105);
				v107 = any(&v106);
				if v107 {
					v111 = lda_u32(add64(v94, splat64(360u64 as u64)), v106);
					v112 = cne_r(v111, splat(0u32 as u32));
					v113 = v112;
					v114 = bic_r(v106, v113);
					v116 = lda_u32(add64(v94, splat64(364u64 as u64)), v114);
					v119 = bsl_r(v106, orr_r(v112, cne_r(v116, splat(0u32 as u32))), v104);
					v122 = v119;
					break 'b7;
				} else {
					v122 = v104;
					break 'b7;
				}
			}
			v123 = v122;
			v124 = and_r(v65, v123);
			v125 = orr_r(v64, v124);
			v126 = bic_r(v65, v125);
			v127 = any(&v126);
			if v127 {
				'b12: {
					v129 = fla(cx.fp as u64 + 19968, 208);
					v130 = fla(cx.fp as u64 + 26624, 208);
					v131 = (l64(v78)[first(&v126)] as u64);
					v132 = (l64(v84)[first(&v126)] as u64);
					i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v55, v131, v132, true);
					v134 = fla(cx.fp as u64 + 108544, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 108544), iota(0), 208), &v126, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v126, 208);
					v137 = fla(cx.fp as u64 + 33280, 64);
					v138 = add64(v78, splat64(4u64 as u64));
					v139 = lda_u32(v138, v126);
					v140 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v55, v139);
					v141 = fla(cx.fp as u64 + 20172, 208);
					v142 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v143 = fla(cx.fp as u64 + 35328, 64);
					v144 = (l64(v140)[first(&v126)] as u64);
					v146 = eq64(v140, splat64(v144 as u64));
					v147 = bic_r(v126, v146);
					v148 = any(&v147);
					if v148 {
						iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v140, v142);
						v152 = fla(cx.fp as u64 + 92160, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 92160), iota(0), 64), &v126, 64);
						break 'b12;
					} else {
						i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v144, v142);
						v156 = fla(cx.fp as u64 + 92160, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 92160), iota(0), 64), &v126, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v126, 64);
					v160 = lda_u32(v138, v126);
					v161 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v55, v160);
					v162 = fla(cx.fp as u64 + 37632, 104);
					v164 = lda_u32(add64(v78, splat64(12u64 as u64)), v126);
					v165 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v55, v164);
					v166 = fla(cx.fp as u64 + 89088, 64);
					cpy(at((cx.fp as u64 + 89088), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v126, 64);
					v168 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
					v170 = lda_u32(add64(v168, splat64(4u64 as u64)), v126);
					v171 = fla(cx.fp as u64 + 40960, 104);
					v172 = (l64(v165)[first(&v126)] as u64);
					v174 = eq64(v165, splat64(v172 as u64));
					v175 = bic_r(v126, v174);
					v176 = (l64(v129)[first(&v126)] as u64);
					v178 = eq64(v129, splat64(v176 as u64));
					v179 = bic_r(v126, v178);
					v180 = orr_r(v175, v179);
					v181 = any(&v180);
					if v181 {
						iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v165, v129, v170);
						v184 = fla(cx.fp as u64 + 114688, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 114688), iota(0), 104), &v126, 104);
						break 'b15;
					} else {
						i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v172, v176, v170);
						v188 = fla(cx.fp as u64 + 114688, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 114688), iota(0), 104), &v126, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v126, 104);
					cpy(at((cx.fp as u64 + 89088), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v126, 64);
					v193 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
					v195 = lda_u32(add64(v193, splat64(0u64 as u64)), v126);
					v197 = clt_r(v97, v195);
					v198 = and_r(v126, v197);
					v199 = any(&v198);
					if v199 {
						i25093d0b0d35ef79(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v198, v129, v137, v97);
						i67297b3e02480939(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v198, v129, v137, v97);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v205 = fla(cx.fp as u64 + 44288, 216);
					v206 = any(&v179);
					if v206 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v129);
						v209 = fla(cx.fp as u64 + 104448, 216);
						cpy(at((cx.fp as u64 + 44288), iota(0), 216), at((cx.fp as u64 + 104448), iota(0), 216), &v126, 216);
						break 'b21;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v176);
						v213 = fla(cx.fp as u64 + 104448, 216);
						cpy(at((cx.fp as u64 + 44288), iota(0), 216), at((cx.fp as u64 + 104448), iota(0), 216), &v126, 216);
						break 'b21;
					}
				}
				'b24: {
					v216 = ld_u32(((cx.fp as u64 + 44288)) as *const u8, iota(0), 216);
					v217 = fla(cx.fp as u64 + 51200, 216);
					if v206 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v129);
						v220 = fla(cx.fp as u64 + 104448, 216);
						cpy(at((cx.fp as u64 + 51200), iota(0), 216), at((cx.fp as u64 + 104448), iota(0), 216), &v126, 216);
						break 'b24;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v176);
						v224 = fla(cx.fp as u64 + 104448, 216);
						cpy(at((cx.fp as u64 + 51200), iota(0), 216), at((cx.fp as u64 + 104448), iota(0), 216), &v126, 216);
						break 'b24;
					}
				}
				'b29: {
					v228 = ld_u32(((cx.fp as u64 + 51200).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v229 = add_r(v216, v228);
					cpy(at((cx.fp as u64 + 89088), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v126, 64);
					v231 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
					v233 = lda_u32(add64(v231, splat64(4u64 as u64)), v126);
					v236 = clt_r(v97, mul_r(v229, v233));
					v237 = and_r(v126, v236);
					v238 = any(&v237);
					if v238 {
						'b30: {
							v240 = fla(cx.fp as u64 + 58112, 472);
							v241 = (l64(v129)[first(&v237)] as u64);
							v243 = eq64(v129, splat64(v241 as u64));
							v244 = bic_r(v237, v243);
							v245 = (l64(v161)[first(&v237)] as u64);
							v247 = eq64(v161, splat64(v245 as u64));
							v248 = bic_r(v237, v247);
							v249 = orr_r(v244, v248);
							v250 = any(&v249);
							if v250 {
								i841e7dde3674aa8f(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v237, v129, v161);
								v265 = fla(cx.fp as u64 + 125952, 472);
								cpy(at((cx.fp as u64 + 58112), iota(0), 472), at((cx.fp as u64 + 125952), iota(0), 472), &v237, 472);
								break 'b30;
							} else {
								ia31f438979078db6(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v237, v241, v245);
								v269 = fla(cx.fp as u64 + 125952, 472);
								cpy(at((cx.fp as u64 + 58112), iota(0), 472), at((cx.fp as u64 + 125952), iota(0), 472), &v237, 472);
								break 'b30;
							}
						}
						i486d6d66ed5177bc(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v237, v161, v162, v240, v97);
						break 'b29;
					} else {
						break 'b29;
					}
				}
				v253 = fla(cx.fp as u64 + 20152, 208);
				v254 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 208);
				v255 = iebb2467fc0bafa47(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v254);
				cpy(at((cx.fp as u64 + 89088), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v126, 64);
				v257 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
				v259 = lda_u32(add64(v257, splat64(4u64 as u64)), v126);
				v262 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v259, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v274, v275) = (v126, splat(1u32 as u32));
				'l31: loop {
					'b36: {
						v276 = any(&v274);
						if v276 {
							v285 = clt_r(v275, v262);
							v286 = and_r(v274, v285);
							v287 = any(&v286);
							if v287 {
								v291 = bsl_r(v286, mul_r(v275, splat(2u32 as u32)), v275);
								(v274, v275) = (v286, v291);
								continue 'l31;
							} else {
								break 'b36;
							}
						} else {
							break 'b36;
						}
					}
					v280 = clt_r(v97, mul_r(v255, v275));
					v281 = and_r(v126, v280);
					v282 = any(&v281);
					if v282 {
						'b41: {
							v294 = fla(cx.fp as u64 + 73216, 472);
							v295 = (l64(v129)[first(&v281)] as u64);
							v297 = eq64(v129, splat64(v295 as u64));
							v298 = bic_r(v281, v297);
							v299 = (l64(v161)[first(&v281)] as u64);
							v301 = eq64(v161, splat64(v299 as u64));
							v302 = bic_r(v281, v301);
							v303 = orr_r(v298, v302);
							v304 = any(&v303);
							if v304 {
								i841e7dde3674aa8f(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v281, v129, v161);
								v308 = fla(cx.fp as u64 + 125952, 472);
								cpy(at((cx.fp as u64 + 73216), iota(0), 472), at((cx.fp as u64 + 125952), iota(0), 472), &v281, 472);
								break 'b41;
							} else {
								ia31f438979078db6(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v281, v295, v299);
								v312 = fla(cx.fp as u64 + 125952, 472);
								cpy(at((cx.fp as u64 + 73216), iota(0), 472), at((cx.fp as u64 + 125952), iota(0), 472), &v281, 472);
								break 'b41;
							}
						}
						i73ada1ac712e10e4(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v281, v129, v161, v294, v97);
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
		i2b2c59fb4a57885a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_encruns_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdfa7bb40345965a(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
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
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	'b5: {
		v3 = k;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a3)[first(&v3)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = fla(cx.fp as u64 + 7424, 208);
				v25 = fla(cx.fp as u64 + 14080, 208);
				v26 = any(&v16);
				if v26 {
					i4c302e6cdbd9fd37(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
					v33 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v3, 208);
					break 'b6;
				} else {
					i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v13, a1, a2, true);
					v37 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v3, 208);
				v41 = fla(cx.fp as u64 + 20736, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7628, 208);
				v46 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v47 = fla(cx.fp as u64 + 22784, 64);
				v48 = (l64(v44)[first(&v3)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v3, v50);
				v52 = any(&v51);
				if v52 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v44, v46);
					v55 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v3, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v48, v46);
					v59 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v3, 64);
					break 'b9;
				}
			}
			'b12: {
				cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v3, 64);
				v63 = (((v42 as u64)) as *const u32).read_unaligned();
				v64 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v63 as u32));
				v65 = fla(cx.fp as u64 + 25088, 104);
				v67 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v68 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v67 as u32));
				v69 = fla(cx.fp as u64 + 32256, 64);
				cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
				v71 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v73 = lda_u32(add64(v71, splat64(4u64 as u64)), v3);
				v74 = fla(cx.fp as u64 + 28416, 104);
				v75 = (l64(v68)[first(&v3)] as u64);
				v77 = eq64(v68, splat64(v75 as u64));
				v78 = bic_r(v3, v77);
				v79 = (l64(v24)[first(&v3)] as u64);
				v81 = eq64(v24, splat64(v79 as u64));
				v82 = bic_r(v3, v81);
				v83 = orr_r(v78, v82);
				v84 = any(&v83);
				if v84 {
					iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v68, v24, v73);
					v87 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v3, 104);
					break 'b12;
				} else {
					i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v75, v79, v73);
					v91 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v3, 104);
					break 'b12;
				}
			}
			cpy(at((cx.fp as u64 + 25088), iota(0), 104), at((cx.fp as u64 + 28416), iota(0), 104), &v3, 104);
			cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
			v96 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v98 = lda_u32(add64(v96, splat64(8u64 as u64)), v3);
			v100 = cne_r(v98, splat(0u32 as u32));
			v101 = bic_r(v3, v100);
			v102 = any(&v101);
			if v102 {
				v104 = fla(cx.fp as u64 + 25168, 104);
				v105 = ld_u32(((cx.fp as u64 + 25168)) as *const u8, iota(0), 104);
				v106 = fla(cx.fp as u64 + 25176, 104);
				v107 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
				v109 = cgt_r(v107, splat(1u32 as u32));
				v110 = and_r(v101, v109);
				v111 = bic_r(v101, v109);
				v112 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
				v115 = bsl_r(v101, mul_r(v105, bsl_r(v111, splat(1u32 as u32), v112)), splat(0u32 as u32));
				v30 = v115;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = ieda281eaf1994d79(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `anti_rows_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe0f2eea8eaf7f53(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v38: u32;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v84: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	v8 = k;
	v38 = 0u32;
	v49 = (l64(a3)[first(&v8)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v8, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 37376);
		{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v8, v63);
		v65 = bic_r(v8, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words1(v61)[first(&v65)] as u32);
				v71 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a5, a3, v70);
				v73 = lda_u32(add64(a3, splat64(12u64 as u64)), v65);
				v78 = bsl_w(v65, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v61, v73), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v80 = lda_u32(add64(a3, splat64(16u64 as u64)), v65);
				v84 = bsl_w(v65, add64(splat64(a2 as u64), cat_w(mul_r(v61, v80), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v90 = mul64(cat_w(mul_r(v61, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v92 = bsl_w(v65, add64(splat64(a4 as u64), v90), splat64(a4 as u64));
				v94 = bsl_w(v65, add64(splat64(a5 as u64), v90), splat64(a5 as u64));
				v97 = add_r(mul_r(sub_r(splat(a27 as u32), v71), splat(8u32 as u32)), a28);
				v98 = lda_u32(a3, v65);
				v103 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v98), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v65);
				v104 = cge_r(v97, v103);
				v105 = v104;
				v106 = bic_r(v65, v105);
				v107 = any(&v106);
				if v107 {
					v111 = lda_u32(add64(v94, splat64(360u64 as u64)), v106);
					v112 = cne_r(v111, splat(0u32 as u32));
					v113 = v112;
					v114 = bic_r(v106, v113);
					v116 = lda_u32(add64(v94, splat64(364u64 as u64)), v114);
					v119 = bsl_r(v106, orr_r(v112, cne_r(v116, splat(0u32 as u32))), v104);
					v122 = v119;
					break 'b7;
				} else {
					v122 = v104;
					break 'b7;
				}
			}
			v123 = v122;
			v124 = and_r(v65, v123);
			v125 = orr_r(v64, v124);
			v126 = bic_r(v65, v125);
			v127 = any(&v126);
			if v127 {
				'b12: {
					v130 = lda_u32(add64(v84, splat64(36u64 as u64)), v126);
					v134 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v130.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v135 = and_r(v126, v134);
					v136 = bic_r(v126, v134);
					v137 = any(&v135);
					if v137 {
						v141 = lda_u32(add64(v78, splat64(8u64 as u64)), v135);
						v142 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v55, v141);
						v144 = lda_u32(add64(v142, splat64(320u64 as u64)), v135);
						v145 = add_r(splat(320u32 as u32), v144);
						v147 = lda_u32(add64(v142, splat64(616u64 as u64)), v135);
						v149 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v145, v147).0[r], vdupq_n_s32(-2))));
						v152 = v149;
						break 'b12;
					} else {
						v152 = splat(v38 as u32);
						break 'b12;
					}
				}
				v155 = clt_r(v97, bsl_r(v136, splat(0u32 as u32), v152));
				v156 = and_r(v126, v155);
				v157 = any(&v156);
				if v157 {
					v159 = add64(v78, splat64(8u64 as u64));
					v160 = lda_u32(v159, v156);
					v161 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v160);
					v162 = lda_u32(v159, v156);
					v163 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v162);
					v165 = lda_u32(add64(v163, splat64(616u64 as u64)), v156);
					sta_u32(add64(v161, cat_w(add_r(v165, mul_r(splat(4u32 as u32), v97)), R([vdupq_n_u32(0); 1]))), v156, splat(0u32 as u32));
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
		i3daee7e58f67408b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_head_settle_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe157be29426e71f(cx: Cx) {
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
	ica1cf136afd560c1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `text_utf8`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe3d04c85a3142ad(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v12: u32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v52: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v105: R<1>;
	let mut v111: R<1>;
	'b5: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v22 = (l64(a1)[first(&v6)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v6, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = clt_r(a0, splat(128u32 as u32));
				v30 = and_r(v6, v29);
				v31 = any(&v30);
				if v31 {
					sta_u32(a1, v30, a0);
					(v40, v41) = (v30, 1u32);
					break 'b6;
				} else {
					(v40, v41) = (v9, v12);
					break 'b6;
				}
			}
			v42 = bic_r(v6, v40);
			v43 = any(&v42);
			if v43 {
				'b11: {
					v46 = clt_r(a0, splat(2048u32 as u32));
					v47 = and_r(v42, v46);
					v48 = any(&v47);
					if v48 {
						v52 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
						sta_u32(a1, v47, orr_r(v52, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
						v58 = bsl_r(v47, splat(2u32 as u32), splat(v41 as u32));
						v59 = orr_r(v40, v47);
						(v62, v63) = (v59, v58);
						break 'b11;
					} else {
						(v62, v63) = (v40, splat(v41 as u32));
						break 'b11;
					}
				}
				v64 = bic_r(v42, v62);
				v65 = any(&v64);
				if v65 {
					'b16: {
						v68 = clt_r(a0, splat(65536u32 as u32));
						v69 = and_r(v64, v68);
						v70 = any(&v69);
						if v70 {
							v74 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
							v79 = orr_r(v74, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
							sta_u32(a1, v69, orr_r(v79, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
							v85 = bsl_r(v69, splat(3u32 as u32), v63);
							v86 = orr_r(v62, v69);
							(v89, v90) = (v86, v85);
							break 'b16;
						} else {
							(v89, v90) = (v62, v63);
							break 'b16;
						}
					}
					v91 = bic_r(v64, v89);
					v92 = any(&v91);
					if v92 {
						v95 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
						v100 = orr_r(v95, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v105 = orr_r(v100, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						sta_u32(a1, v91, orr_r(v105, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))));
						v111 = bsl_r(v91, splat(4u32 as u32), v90);
						v35 = v111;
						break 'b5;
					} else {
						v35 = v90;
						break 'b5;
					}
				} else {
					v35 = v63;
					break 'b5;
				}
			} else {
				v35 = splat(v41 as u32);
				break 'b5;
			}
		} else {
			v33 = i932933706886ed91(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, v22);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `ch_counted`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe48561a3e8105a2(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v13: bool;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: bool;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v42: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v50: bool;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v61: bool;
	let mut v52: u32;
	let mut v56: u32;
	let mut v57: bool;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v80: u32;
	let mut v82: bool;
	let mut v85: bool;
	let mut v86: bool;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: bool;
	let mut v72: u32;
	let mut v73: bool;
	let mut v92: u32;
	let mut v97: u32;
	let mut v101: u32;
	let mut v102: u32;
	let mut v105: u32;
	let mut v110: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v119: bool;
	let mut v144: u32;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u32;
	let mut v130: bool;
	let mut v131: R<1>;
	let mut v134: u32;
	let mut v135: u32;
	let mut v140: bool;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v14 = 0u32;
		v19 = 1200u32.wrapping_add(16u32.wrapping_mul(a3));
		v23 = (((a0.wrapping_add(((v19.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (v23 == 0u32);
		if v24 {
			v29 = (((a0.wrapping_add(((v19.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = (v29 > 0u32);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v24;
			break 'b3;
		}
	}
	'b6: {
		if ((!v33)) {
			v39 = false;
			break 'b6;
		} else {
			'b10: {
				if ((0u32 < a1)) {
					(v41, v42, v43, v44, v45, v46, v47, v48, v49, v50) = (v2, 0u32, v13, v14, v14, v14, v13, v7, v14, false);
					'l9: loop {
						'b13: {
							v52 = 1200u32.wrapping_add(16u32.wrapping_mul(v42));
							v56 = (((base_on(&v41, (a0.wrapping_add(((v52.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v57 = (v56 == 0u32);
							if v57 {
								v80 = (((base_on(&v41, (a0.wrapping_add(((v52.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v82 = if any(&v41) { ((v80 > 0u32)) } else { v57 };
								v85 = v82;
								break 'b13;
							} else {
								v85 = v57;
								break 'b13;
							}
						}
						'b16: {
							v86 = if any(&v41) { v85 } else { v43 };
							if ((!v86)) {
								(v67, v68, v69, v70, v71, v72, v73) = (v48, v44, v45, v46, v47, v49, v50);
								break 'b16;
							} else {
								v92 = (((base_on(&v41, (a0.wrapping_add(((v52 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v97 = (((base_on(&v41, (a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v92)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v101 = (((base_on(&v41, (a0.wrapping_add(((v97.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v102 = if any(&v41) { v101 } else { v44 };
								v105 = (((base_on(&v41, (a0.wrapping_add(((v19 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v110 = (((base_on(&v41, (a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v105)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v114 = (((base_on(&v41, (a0.wrapping_add(((v110.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v115 = if any(&v41) { v114 } else { v45 };
								if ((v102 != v115)) {
									(v67, v68, v69, v70, v71, v72, v73) = (v48, v102, v115, v46, v47, v49, v50);
									break 'b16;
								} else {
									v119 = any(&v41);
									if v119 {
										v123 = a0.wrapping_add(((v52.wrapping_add(8u32) as u64)));
										v124 = (((v123 as u64)) as *const u32).read_unaligned();
										v125 = if any(&v41) { v124 } else { v46 };
										if ((((v125 & 2u32)) != 0u32)) {
											v130 = if any(&v41) { false } else { v47 };
											v131 = orr_r(v48, v41);
											(v67, v68, v69, v70, v71, v72, v73) = (v131, v102, v115, v125, v130, v49, v50);
											break 'b16;
										} else {
											if v119 {
												v134 = (((v123 as u64)) as *const u32).read_unaligned();
												v135 = if any(&v41) { v134 } else { v49 };
												if ((((v135 & 1u32)) != 0u32)) {
													v140 = if any(&v41) { true } else { v50 };
													(v67, v68, v69, v70, v71, v72, v73) = (v48, v102, v115, v125, v47, v135, v140);
													break 'b16;
												} else {
													(v67, v68, v69, v70, v71, v72, v73) = (v48, v102, v115, v125, v47, v135, v50);
													break 'b16;
												}
											} else {
												(v67, v68, v69, v70, v71, v72, v73) = (v48, v102, v115, v125, v47, v49, v50);
												break 'b16;
											}
										}
									} else {
										(v67, v68, v69, v70, v71, v72, v73) = (v48, v102, v115, v46, v47, v49, v50);
										break 'b16;
									}
								}
							}
						}
						v74 = bic_r(v41, v67);
						v75 = any(&v74);
						if v75 {
							v144 = if any(&v74) { v42.wrapping_add(1u32) } else { v42 };
							if v75 {
								if ((v144 < a1)) {
									(v41, v42, v43, v44, v45, v46, v47, v48, v49, v50) = (v74, v144, v86, v68, v69, v70, v71, v67, v72, v73);
									continue 'l9;
								} else {
									(v59, v60, v61) = (v67, v73, v71);
									break 'b10;
								}
							} else {
								(v59, v60, v61) = (v67, v73, v71);
								break 'b10;
							}
						} else {
							(v59, v60, v61) = (v67, v73, v71);
							break 'b10;
						}
					}
				} else {
					(v59, v60, v61) = (v7, false, v13);
					break 'b10;
				}
			}
			v62 = bic_r(v2, v59);
			v63 = if any(&v62) { v60 } else { v61 };
			v39 = v63;
			break 'b6;
		}
	}
	return v39;
}

/// `sk_page_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe5ead1ef1e16d5a(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v4: R<1>;
	let mut v16: u64;
	let mut v17: i64;
	let mut v18: R<2>;
	let mut v19: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: u64;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: u64;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: u64;
	let mut v74: u64;
	v4 = k;
	v16 = a0.wrapping_add(24u64);
	v17 = (((v16 as u64)) as *const i64).read_unaligned();
	v18 = sub64(a1, splat64(v17 as u64));
	v19 = (((v16 as u64)) as *const i64).read_unaligned();
	v20 = ge64s(a1, splat64(v19 as u64));
	v22 = and_r(v20, ge64s(v18, splat64((0i64 as i64) as u64)));
	v25 = and_r(v22, lt64s(v18, splat64((4096i64 as i64) as u64)));
	v26 = bic_r(v4, v25);
	v28 = bsl_r(v26, splat(4294967295u32 as u32), (lo::<1, 2>(v18)));
	v30 = ceq_r(v28, splat(4294967295u32 as u32));
	v31 = and_r(v4, v30);
	v32 = bic_r(v4, v31);
	v33 = any(&v32);
	if v33 {
		v35 = a0.wrapping_add(2384u64);
		v38 = add64(splat64(v35 as u64), mul64(cat_w(v28, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v39 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v32, v28), 4);
		v40 = cat_w(v39, R([vdupq_n_u32(0); 1]));
		v42 = lt64(splat64(a2 as u64), v40);
		v43 = bic_r(v32, v42);
		v45 = bsl_w(v32, bsl_w(v43, v40, splat64(a2 as u64)), splat64(a2 as u64));
		v47 = eq64(v45, splat64(0u64 as u64));
		v48 = and_r(v32, v47);
		v49 = orr_r(v31, v48);
		v50 = bic_r(v32, v49);
		v51 = any(&v50);
		if v51 {
			v54 = a0.wrapping_add(40u64);
			v56 = mul64(mul64(splat64(2u64 as u64), v40), v45);
			v58 = sub64(v56, mul64(v45, v45));
			v59 = (((v54 as u64)) as *const u64).read_unaligned();
			(((v54 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v59 as u64), v58))[last(&v50)] as u64));
			v62 = lo::<1, 2>(v45);
			v63 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v50, v28), 4);
			{ let i = words1(v28); stj_u32(v50, sub_r(v63, v62), |j| ((0u64.wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v66 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v50, v28), 4);
			v68 = ceq_r(v66, splat(0u32 as u32));
			v69 = and_r(v50, v68);
			v70 = any(&v69);
			if v70 {
				v73 = a0.wrapping_add(32u64);
				v74 = (((v73 as u64)) as *const u64).read_unaligned();
				(((v73 as u64)) as *mut u64).write_unaligned(v74.wrapping_sub(1u64));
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
}

/// `consolidate_passes_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe838ab87de66681(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = i4188875dc1b6a34e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `uglycl_gate_run_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibeb42811a0fc8e87(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		i6a6c7e6c75f89822(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

