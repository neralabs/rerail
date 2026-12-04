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
pub(super) unsafe fn ic5ee161f3f594589(cx: Cx) {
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
								v258 = ibc7b1f50e81f26c1(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v250, splat64(v173 as u64), v178, splat64(v169 as u64), v238, v255, v257, splat64(0u64 as u64), splat(0u32 as u32));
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
										v582 = ibc7b1f50e81f26c1(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v573, splat64(v173 as u64), v178, splat64(v169 as u64), v570, v579, v581, splat64(0u64 as u64), splat(0u32 as u32));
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
										v848 = ibc7b1f50e81f26c1(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v667, splat64(v173 as u64), v178, splat64(v169 as u64), v570, v842, v844, splat64(v172 as u64), add_r(splat(v845 as u32), v846));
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

/// `consolidate_xpasses_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5f0070fdf0ef20b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v150: R<1>;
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
								v150 = i30e60be88da45eed(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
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

/// `semi_change_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic606f28af09d40b6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v36: R<1>;
	let mut v75: u64;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v110: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v173: u64;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v178: R<1>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v183: u64;
	let mut v187: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v220: R<1>;
	let mut v221: R<2>;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v228: R<1>;
	let mut v229: R<2>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v248: R<1>;
	let mut v249: R<2>;
	let mut v252: R<1>;
	let mut v253: R<2>;
	let mut v256: R<1>;
	let mut v257: R<2>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v264: R<1>;
	let mut v265: R<2>;
	let mut v268: R<1>;
	let mut v269: R<2>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v288: R<1>;
	let mut v289: R<2>;
	let mut v292: R<1>;
	let mut v293: R<2>;
	let mut v296: R<1>;
	let mut v297: R<2>;
	let mut v300: R<1>;
	let mut v301: R<2>;
	let mut v304: R<1>;
	let mut v305: R<2>;
	let mut v308: R<1>;
	let mut v309: R<2>;
	let mut v312: R<1>;
	let mut v313: R<2>;
	let mut v316: R<1>;
	let mut v317: R<2>;
	let mut v320: R<1>;
	let mut v321: R<2>;
	let mut v324: R<1>;
	let mut v325: R<2>;
	let mut v326: u64;
	let mut v327: R<1>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v331: u64;
	let mut v332: u64;
	v36 = k;
	v75 = (l64(a3)[first(&v36)] as u64);
	v77 = eq64(a3, splat64(v75 as u64));
	v78 = bic_r(v36, v77);
	v79 = any(&v78);
	if v79 {
		v81 = (cx.fp as u64 + 7936);
		v82 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v84 = (cx.fp as u64 + 37376);
		{ let f = [(v84 as u64); 8]; core::ptr::copy(f[first(&v36)] as *const u8, (v82 as u64) as *mut u8, 176); }
		{ let f = [(v82 as u64); 8]; core::ptr::copy(f[first(&v36)] as *const u8, (v81 as u64) as *mut u8, 176); }
		v87 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
		v89 = ceq_r(v87, splat(4294967295u32 as u32));
		v90 = and_r(v36, v89);
		v91 = bic_r(v36, v90);
		v92 = any(&v91);
		if v92 {
			'b7: {
				v96 = (words1(v87)[first(&v91)] as u32);
				v97 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v91, a5, a3, v96);
				v99 = lda_u32(add64(a3, splat64(12u64 as u64)), v91);
				v104 = bsl_w(v91, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v87, v99), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v106 = lda_u32(add64(a3, splat64(16u64 as u64)), v91);
				v110 = bsl_w(v91, add64(splat64(a2 as u64), cat_w(mul_r(v87, v106), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v116 = mul64(cat_w(mul_r(v87, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v118 = bsl_w(v91, add64(splat64(a4 as u64), v116), splat64(a4 as u64));
				v120 = bsl_w(v91, add64(splat64(a5 as u64), v116), splat64(a5 as u64));
				v123 = add_r(mul_r(sub_r(splat(a27 as u32), v97), splat(8u32 as u32)), a28);
				v124 = lda_u32(a3, v91);
				v129 = lda_u32(add64(v118, mul64(cat_w(add_r(splat(0u32 as u32), v124), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v91);
				v130 = cge_r(v123, v129);
				v131 = v130;
				v132 = bic_r(v91, v131);
				v133 = any(&v132);
				if v133 {
					v137 = lda_u32(add64(v120, splat64(360u64 as u64)), v132);
					v138 = cne_r(v137, splat(0u32 as u32));
					v139 = v138;
					v140 = bic_r(v132, v139);
					v142 = lda_u32(add64(v120, splat64(364u64 as u64)), v140);
					v145 = bsl_r(v132, orr_r(v138, cne_r(v142, splat(0u32 as u32))), v130);
					v148 = v145;
					break 'b7;
				} else {
					v148 = v130;
					break 'b7;
				}
			}
			v149 = v148;
			v150 = and_r(v91, v149);
			v151 = orr_r(v90, v150);
			v152 = bic_r(v91, v151);
			v153 = any(&v152);
			if v153 {
				'b12: {
					v155 = add64(v110, splat64(56u64 as u64));
					v156 = lda_u32(v155, v152);
					v160 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v156.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v161 = and_r(v152, v160);
					v162 = any(&v161);
					if v162 {
						v165 = add64(v104, splat64(8u64 as u64));
						v166 = lda_u32(v165, v161);
						v167 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v81, v166);
						v169 = lda_u64(add64(v110, splat64(8u64 as u64)), v161);
						v171 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v81, (lo::<1, 2>(v169)));
						v172 = (l64(v167)[first(&v161)] as u64);
						v173 = (l64(v171)[first(&v161)] as u64);
						ice7e62389eb2b8cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v172, v173);
						v175 = lda_u32(v165, v161);
						v176 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v81, v175);
						v177 = (((v81 as u64)) as *const u64).read_unaligned();
						v178 = lda_u32(v165, v161);
						v179 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v177, v178);
						v181 = lda_u64(add64(v179, splat64(24u64 as u64)), v161);
						v182 = (l64(v176)[first(&v161)] as u64);
						v183 = (l64(v181)[first(&v161)] as u64);
						id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v182, v183);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v187 = lda_u32(v155, v152);
				v191 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v187.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
				v192 = and_r(v152, v191);
				v193 = any(&v192);
				if v193 {
					v195 = add64(v104, splat64(16u64 as u64));
					v196 = lda_u32(v195, v192);
					v197 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v196);
					sta_u32(add64(v197, splat64(344u64 as u64)), v192, splat(1u32 as u32));
					v200 = lda_u32(v195, v192);
					v201 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v200);
					sta_u32(add64(v201, splat64(348u64 as u64)), v192, splat(0u32 as u32));
					v204 = lda_u32(v195, v192);
					v205 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v204);
					sta_u32(add64(v205, splat64(352u64 as u64)), v192, splat(0u32 as u32));
					v208 = lda_u32(v195, v192);
					v209 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v208);
					sta_u32(add64(v209, splat64(356u64 as u64)), v192, splat(0u32 as u32));
					v212 = lda_u32(v195, v192);
					v213 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v212);
					sta_u32(add64(v213, splat64(360u64 as u64)), v192, splat(0u32 as u32));
					v216 = lda_u32(v195, v192);
					v217 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v216);
					sta_u32(add64(v217, splat64(364u64 as u64)), v192, splat(0u32 as u32));
					v220 = lda_u32(v195, v192);
					v221 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v220);
					sta_u32(add64(v221, splat64(368u64 as u64)), v192, splat(0u32 as u32));
					v224 = lda_u32(v195, v192);
					v225 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v224);
					sta_u32(add64(v225, splat64(372u64 as u64)), v192, splat(0u32 as u32));
					v228 = lda_u32(v195, v192);
					v229 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v228);
					sta_u32(add64(v229, splat64(376u64 as u64)), v192, splat(0u32 as u32));
					v232 = lda_u32(v195, v192);
					v233 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v232);
					sta_u32(add64(v233, splat64(380u64 as u64)), v192, splat(0u32 as u32));
					v236 = lda_u32(v195, v192);
					v237 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v236);
					sta_u32(add64(v237, splat64(384u64 as u64)), v192, splat(0u32 as u32));
					v240 = lda_u32(v195, v192);
					v241 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v240);
					sta_u32(add64(v241, splat64(388u64 as u64)), v192, splat(0u32 as u32));
					v244 = lda_u32(v195, v192);
					v245 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v244);
					sta_u32(add64(v245, splat64(392u64 as u64)), v192, splat(0u32 as u32));
					v248 = lda_u32(v195, v192);
					v249 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v248);
					sta_u32(add64(v249, splat64(396u64 as u64)), v192, splat(0u32 as u32));
					v252 = lda_u32(v195, v192);
					v253 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v252);
					sta_u32(add64(v253, splat64(400u64 as u64)), v192, splat(0u32 as u32));
					v256 = lda_u32(v195, v192);
					v257 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v256);
					sta_u32(add64(v257, splat64(404u64 as u64)), v192, splat(0u32 as u32));
					v260 = lda_u32(v195, v192);
					v261 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v260);
					sta_u32(add64(v261, splat64(408u64 as u64)), v192, splat(0u32 as u32));
					v264 = lda_u32(v195, v192);
					v265 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v264);
					sta_u32(add64(v265, splat64(412u64 as u64)), v192, splat(0u32 as u32));
					v268 = lda_u32(v195, v192);
					v269 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v268);
					sta_u32(add64(v269, splat64(416u64 as u64)), v192, splat(0u32 as u32));
					v272 = lda_u32(v195, v192);
					v273 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v272);
					sta_u32(add64(v273, splat64(420u64 as u64)), v192, splat(0u32 as u32));
					v276 = lda_u32(v195, v192);
					v277 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v276);
					sta_u32(add64(v277, splat64(424u64 as u64)), v192, splat(0u32 as u32));
					v280 = lda_u32(v195, v192);
					v281 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v280);
					sta_u32(add64(v281, splat64(428u64 as u64)), v192, splat(0u32 as u32));
					v284 = lda_u32(v195, v192);
					v285 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v284);
					sta_u32(add64(v285, splat64(432u64 as u64)), v192, splat(0u32 as u32));
					v288 = lda_u32(v195, v192);
					v289 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v288);
					sta_u32(add64(v289, splat64(436u64 as u64)), v192, splat(0u32 as u32));
					v292 = lda_u32(v195, v192);
					v293 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v292);
					sta_u32(add64(v293, splat64(440u64 as u64)), v192, splat(0u32 as u32));
					v296 = lda_u32(v195, v192);
					v297 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v296);
					sta_u32(add64(v297, splat64(444u64 as u64)), v192, splat(0u32 as u32));
					v300 = lda_u32(v195, v192);
					v301 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v300);
					sta_u32(add64(v301, splat64(448u64 as u64)), v192, splat(0u32 as u32));
					v304 = lda_u32(v195, v192);
					v305 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v304);
					sta_u32(add64(v305, splat64(452u64 as u64)), v192, splat(0u32 as u32));
					v308 = lda_u32(v195, v192);
					v309 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v308);
					sta_u32(add64(v309, splat64(456u64 as u64)), v192, splat(0u32 as u32));
					v312 = lda_u32(v195, v192);
					v313 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v312);
					sta_u32(add64(v313, splat64(460u64 as u64)), v192, splat(0u32 as u32));
					v316 = lda_u32(v195, v192);
					v317 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v316);
					sta_u32(add64(v317, splat64(464u64 as u64)), v192, splat(0u32 as u32));
					v320 = lda_u32(v195, v192);
					v321 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v320);
					sta_u32(add64(v321, splat64(468u64 as u64)), v192, splat(0u32 as u32));
					v324 = lda_u32(v195, v192);
					v325 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v324);
					v326 = (((v81 as u64)) as *const u64).read_unaligned();
					v327 = lda_u32(v195, v192);
					v328 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v326, v327);
					v330 = lda_u64(add64(v328, splat64(24u64 as u64)), v192);
					v331 = (l64(v325)[first(&v192)] as u64);
					v332 = (l64(v330)[first(&v192)] as u64);
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v331, v332);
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
		icca69f06f1bffd08(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v36, a0, a1, a2, v75, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_filter_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic63cacc1ffcd59bb(cx: Cx) {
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
	ia1fc79cb85535037(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `cache_commit_commit_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6548c6429a6e54f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		i51021fcc54ae6a8c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_xown`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic654c8ab24229f92(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v16 = add_r(a1, splat(4u32 as u32));
		v19 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v16), 1);
		v20 = i64cda75132e2cb7e(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v13, v19);
		v21 = ceq_r(v20, splat(4294967295u32 as u32));
		v22 = v21;
		v23 = bic_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v26 = add_r(a1, splat(12u32 as u32));
			v29 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v23, v26), 1);
			v33 = bsl_r(v23, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32)), v21);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v21;
			break 'b3;
		}
	}
	'b6: {
		v37 = v36;
		v38 = bic_r(v0, v37);
		v39 = any(&v38);
		if v39 {
			v42 = i8c6ce3088f4cca0c(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v38, v13, a0.wrapping_add(208u64), v20);
			v44 = bsl_r(v38, cne_r(v42, splat(4294967295u32 as u32)), v36);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v36;
			break 'b6;
		}
	}
	return v47;
}

/// `state_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic65a6fb839111955(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = i97f0109775b14b74(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v0, 80);
	v10 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, splat(a2 as u32), splat(a3 as u32));
	return v10;
}

/// `merge_seal_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic65aff9b3f46cfae(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v166: u64;
	let mut v168: u64;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v182: u64;
	let mut v183: R<2>;
	let mut v185: R<1>;
	v9 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 55808);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v9, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v9, v97);
		v99 = bic_r(v9, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla(cx.fp as u64 + 19968, 216);
				v112 = fla(cx.fp as u64 + 26880, 216);
				i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, v52, v66, v69, false);
				v114 = fla(cx.fp as u64 + 58880, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v99, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v99, 216);
				v117 = fla(cx.fp as u64 + 33792, 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, v52, v119);
				v121 = fla(cx.fp as u64 + 20180, 216);
				v122 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v123 = fla(cx.fp as u64 + 35840, 64);
				v125 = splat(if ((v120 == v120)) { u32::MAX } else { 0 });
				v126 = bic_r(v99, v125);
				v127 = any(&v126);
				if v127 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, splat64(v120 as u64), v122);
					v131 = fla(cx.fp as u64 + 41984, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v99, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, v120, v122);
					v135 = fla(cx.fp as u64 + 41984, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v99, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v99, 64);
				v139 = (((v118 as u64)) as *const u32).read_unaligned();
				v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, v52, v139);
				v141 = fla(cx.fp as u64 + 38912, 64);
				cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v143 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(8u64 as u64)), v99);
				v148 = ceq_r(cne_r(v145, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
				v149 = and_r(v99, v148);
				v150 = any(&v149);
				if v150 {
					i4e43d0c6c95e244e(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v149, v111, v140);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				idd3f8919454098ab(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, v111, v117, v140, 0u64);
				cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v157 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
				v159 = lda_u32(add64(v157, splat64(8u64 as u64)), v99);
				v162 = ceq_r(cne_r(v159, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
				v163 = and_r(v99, v162);
				v164 = any(&v163);
				if v164 {
					v166 = v77.wrapping_add(372u64);
					v168 = (((v140.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
					(((v166 as u64)) as *mut u32).write_unaligned(((v168 as u32)));
					break 'b19;
				} else {
					break 'b19;
				}
			}
			cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
			v174 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
			v176 = lda_u32(add64(v174, splat64(8u64 as u64)), v99);
			v178 = cne_r(v176, splat(0u32 as u32));
			v179 = and_r(v99, v178);
			v180 = any(&v179);
			if v180 {
				v182 = v77.wrapping_add(360u64);
				v183 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
				v185 = lda_u32(add64(v183, splat64(8u64 as u64)), v179);
				(((v182 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v185))[last(&v179)] as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `order_rank_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6a17c0869c41526(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	v0 = k;
	v6 = fla(cx.fp as u64 + 7424, 144);
	v7 = fla(cx.fp as u64 + 12032, 144);
	i775841d21b379631(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
	v9 = fla(cx.fp as u64 + 31744, 144);
	cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
	cpy(at((cx.fp as u64 + 7424), iota(0), 144), at((cx.fp as u64 + 12032), iota(0), 144), &v0, 144);
	v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v14 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v13);
	v15 = fla(cx.fp as u64 + 7560, 144);
	v16 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
	v17 = v16;
	v18 = bic_r(v0, v17);
	v19 = fla(cx.fp as u64 + 7532, 144);
	v20 = ld_u32(((cx.fp as u64 + 7532)) as *const u8, iota(0), 144);
	return bsl_r(v18, v20, splat(0u32 as u32));
}

/// `wv_xemit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7091ad1c0178732(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a4)[first(&v1)] as u64);
		v20 = eq64(a4, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v26 = ne64(a4, splat64(0u64 as u64));
				v27 = and_r(v1, v26);
				v28 = any(&v27);
				if v28 {
					v35 = lda_u64(add64(a0, splat64(192u64 as u64)), v27);
					v37 = lda_u32(add64(a0, splat64(200u64 as u64)), v27);
					v38 = add_r(a5, a6);
					v40 = lda_u64(add64(a0, splat64(176u64 as u64)), v27);
					v44 = lda_u32(add64(v40, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v27);
					ic81e8a3c5c8199a4(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v27, v35, v37, a4, v38, a3, v44, a2);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v48 = add_r(a6, splat(1u32 as u32));
			v32 = v48;
			break 'b5;
		} else {
			v30 = if2bf76b654d3116e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, a1, a2, a3, v18, a5, a6);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `wave_gate_pick_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic71547d7a67bcb2a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: bool;
	let mut v26: bool;
	let mut v31: bool;
	let mut v29: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v40: bool;
	let mut v43: u32;
	let mut v46: u32;
	'b3: {
		v4 = k;
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v13);
		v15 = (((a2 as u64)) as *const u32).read_unaligned();
		v17 = (((v14.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 0u32);
		if v18 {
			v21 = (((v14.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v22 = (v21 == 0u32);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v18;
			break 'b3;
		}
	}
	'b6: {
		v26 = (v15 == 3u32);
		if v26 {
			v31 = v26;
			break 'b6;
		} else {
			v29 = (v15 == 4u32);
			if v29 {
				v34 = (((v14.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v35 = (v34 != 0u32);
				v31 = v35;
				break 'b6;
			} else {
				v31 = v29;
				break 'b6;
			}
		}
	}
	'b11: {
		if v25 {
			v40 = v31;
			break 'b11;
		} else {
			v40 = v25;
			break 'b11;
		}
	}
	'b14: {
		if v40 {
			v43 = (((v14.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v46 = v43;
			break 'b14;
		} else {
			v46 = 0u32;
			break 'b14;
		}
	}
	return v46;
}

/// `clif_rows_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7230175c2079769(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v33: R<1>;
	'b3: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v18 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v19 = add_r(a1, splat(24u32 as u32));
			v22 = lda_u32(add64(a0, cat_w(v19, R([vdupq_n_u32(0); 1]))), v1);
			v24 = v22;
			v26 = and_r(v19, splat(((18446744073709551608u64 as u32)) as u32));
			v28 = add_r(v26, mul_r(v24, splat(8u32 as u32)));
			v31 = id5bdd3a5f0dd8bc6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v28, splat(a3.wrapping_mul(776u32) as u32)), v18, a2);
			v35 = v31;
			break 'b3;
		} else {
			v33 = ib4f229a510a30cc4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, a3);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `k0_index_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7497ffbf0aea4ac(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v5: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: u64;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	'b3: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v5 = 0u32;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	v23 = (((v11 as u64)) as *const u64).read_unaligned();
	v25 = ((v23 as u32)).wrapping_add(32u32);
	v26 = (cx.fp as u64 + 1024);
	core::ptr::write_bytes((v26 as u64) as *mut u8, 0, 16);
	(((v26 as u64)) as *mut u32).write_unaligned(0u32);
	v29 = (cx.fp as u64 + 1028);
	(((v29 as u64)) as *mut u32).write_unaligned(0u32);
	v31 = (cx.fp as u64 + 1032);
	(((v31 as u64)) as *mut u32).write_unaligned(0u32);
	v33 = (cx.fp as u64 + 1036);
	(((v33 as u64)) as *mut u32).write_unaligned(0u32);
	v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a1), 1);
	v38 = i981ce767e04151ca(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v37, 0u32, v26);
	v39 = v22.wrapping_sub(1u32);
	v40 = and_r(v38, splat(v39 as u32));
	(v42, v43, v44, v45) = (v1, v40, splat(v5 as u32), v4);
	'l4: loop {
		v47 = a0.wrapping_add(((v25 as u64)));
		v48 = mul_r(splat(4u32 as u32), v43);
		v51 = { let a = at(0u64.wrapping_add((v47 as u64)), v48, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(a1); let b = bits(&v42); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
		v52 = bsl_r(v42, v51, v44);
		v54 = ceq_r(v52, splat(0u32 as u32));
		v55 = and_r(v42, v54);
		v56 = orr_r(v45, v55);
		v57 = bic_r(v42, v56);
		v58 = any(&v57);
		if v58 {
			v62 = bsl_r(v57, and_r(add_r(v43, splat(1u32 as u32)), splat(v39 as u32)), v43);
			if v58 {
				(v42, v43, v44, v45) = (v57, v62, v52, v56);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `cache_commit_commit`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7625d012216707e(cx: Cx) {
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
	icb302fd8bdde0218(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ix_place_pass`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic80bc83b68ca70c3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) {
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
	v29 = i577fb4e426ec72c1(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(v25, mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 1])));
	v35 = add_r(v19, mul_r(splat(4u32 as u32), a7));
	v38 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	{ let i = words1(v31); stj_u32(v0, v38, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `wv_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic81e8a3c5c8199a4(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v57: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v104: R<1>;
	v2 = k;
	v10 = 0u32;
	v18 = (l64(a0)[first(&v2)] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v2, v20);
	v22 = (l64(a2)[first(&v2)] as u64);
	v24 = eq64(a2, splat64(v22 as u64));
	v25 = bic_r(v2, v24);
	v26 = orr_r(v21, v25);
	v27 = any(&v26);
	if v27 {
		v29 = add64(a0, splat64(324u64 as u64));
		v30 = lda_u32(v29, v2);
		v32 = lda_u32(add64(a2, splat64(324u64 as u64)), v2);
		v36 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v32, a3), splat(0u32 as u32))));
		(v40, v41, v42, v43, v44) = (v2, splat(0u32 as u32), splat(v10 as u32), splat(v10 as u32), splat(v10 as u32));
		'l3: loop {
			'b8: {
				v45 = any(&v40);
				if v45 {
					v68 = clt_r(v41, v30);
					v69 = and_r(v40, v68);
					v70 = any(&v69);
					if v70 {
						'b13: {
							v76 = add64(a2, cat_w(add_r(v36, mul_r(splat(4u32 as u32), v41)), R([vdupq_n_u32(0); 1])));
							v78 = ceq_r(v41, splat(3u32 as u32));
							v79 = and_r(v69, v78);
							v80 = bic_r(v69, v78);
							v81 = bsl_r(v79, splat(0u32 as u32), v42);
							v82 = any(&v80);
							if v82 {
								v85 = lda_u32(v29, v80);
								v86 = bsl_r(v80, v85, v43);
								v91 = bsl_r(v80, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v86, a1), v41))), v44);
								v94 = lda_u32(add64(a0, cat_w(v91, R([vdupq_n_u32(0); 1]))), v80);
								v95 = bsl_r(v80, v94, v81);
								(v98, v99, v100) = (v95, v86, v91);
								break 'b13;
							} else {
								(v98, v99, v100) = (v81, v43, v44);
								break 'b13;
							}
						}
						sta_u32(v76, v69, v98);
						if v70 {
							v104 = bsl_r(v69, add_r(v41, splat(1u32 as u32)), v41);
							(v40, v41, v42, v43, v44) = (v69, v104, v98, v99, v100);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v49 = add64(a2, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
			v50 = lda_u32(v29, v2);
			v57 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v50, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
			sta_u32(v49, v2, mul_r(v57, a4));
			v63 = cne_r(a5, splat(4294967295u32 as u32));
			v64 = and_r(v2, v63);
			v65 = any(&v64);
			if v65 {
				sta_u32(add64(a2, cat_w(add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5))), R([vdupq_n_u32(0); 1]))), v64, a6);
				return ;
			} else {
				return ;
			}
		}
	} else {
		ief4f0b6d3379ca5e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, v22, a3, a4, a5, a6);
		return ;
	}
}

