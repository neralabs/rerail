//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_pass_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic808f2cf8def8630(cx: Cx) {
	let mut v15: R<1>;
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
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v69: u32;
	let mut v73: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u64;
	let mut v106: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v110: u32;
	let mut v114: u64;
	let mut v117: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u32;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v131: u64;
	let mut v136: u32;
	let mut v137: bool;
	let mut v151: R<1>;
	let mut v148: u32;
	let mut v149: bool;
	let mut v142: u32;
	let mut v143: bool;
	let mut v152: bool;
	let mut v160: R<1>;
	let mut v156: u32;
	let mut v158: R<1>;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: u64;
	let mut v177: u64;
	let mut v179: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u64;
	let mut v185: u32;
	let mut v190: u32;
	let mut v192: u32;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: u32;
	let mut v168: u32;
	let mut v162: i32;
	let mut v164: R<1>;
	let mut v198: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v210: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: u32;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<1>;
	let mut v310: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: R<1>;
	let mut v328: u64;
	let mut v329: R<1>;
	let mut v330: u32;
	let mut v333: u64;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v337: u64;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: i64;
	let mut v344: R<1>;
	let mut v303: bool;
	let mut v233: u32;
	let mut v240: u32;
	let mut v241: R<1>;
	let mut v235: u32;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v292: u32;
	let mut v251: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v351: R<2>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v359: R<1>;
	let mut v373: u32;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v293: u32;
	let mut v257: bool;
	let mut v364: R<1>;
	let mut v391: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v259: R<1>;
	let mut v367: u32;
	let mut v397: bool;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v260: R<1>;
	let mut v261: u32;
	let mut v400: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v287: R<1>;
	let mut v403: R<1>;
	let mut v404: u32;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v772: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v450: R<1>;
	let mut v454: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v751: u32;
	let mut v764: R<2>;
	let mut v767: R<2>;
	let mut v768: R<1>;
	let mut v770: bool;
	let mut v773: R<1>;
	let mut v774: u64;
	let mut v836: bool;
	let mut v463: R<1>;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: u32;
	let mut v780: R<1>;
	let mut v794: R<1>;
	let mut v782: u32;
	let mut v787: u32;
	let mut v788: u64;
	let mut v789: R<1>;
	let mut v790: u32;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: bool;
	let mut v470: R<2>;
	let mut v795: u32;
	let mut v803: u64;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v811: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v474: R<1>;
	let mut v475: u32;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v540: R<2>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v822: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v491: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v501: R<2>;
	let mut v504: R<2>;
	let mut v505: R<1>;
	let mut v506: u32;
	let mut v508: R<2>;
	let mut v543: R<1>;
	let mut v544: u32;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v825: u32;
	let mut v853: u32;
	let mut v854: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v860: R<2>;
	let mut v861: u32;
	let mut v864: u64;
	let mut v865: u32;
	let mut v871: R<1>;
	let mut v872: bool;
	let mut v513: u32;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v560: R<1>;
	let mut v565: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v714: R<1>;
	let mut v718: R<1>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v723: u64;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v731: R<1>;
	let mut v876: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v878: u32;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v883: R<1>;
	let mut v885: R<1>;
	let mut v904: R<1>;
	let mut v574: u32;
	let mut v584: R<2>;
	let mut v585: R<1>;
	let mut v732: R<2>;
	let mut v734: u64;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<1>;
	let mut v738: u32;
	let mut v739: R<1>;
	let mut v890: R<1>;
	let mut v891: bool;
	let mut v743: u32;
	let mut v894: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v599: R<1>;
	let mut v601: R<1>;
	let mut v603: R<1>;
	let mut v604: bool;
	let mut v897: u32;
	let mut v617: R<1>;
	let mut v618: u32;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v634: R<1>;
	let mut v639: R<1>;
	let mut v640: R<2>;
	let mut v641: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v649: R<2>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v692: u32;
	let mut v667: R<2>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v676: R<2>;
	let mut v680: u32;
	let mut v656: u32;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v683: u32;
	let mut v684: u32;
	let mut v687: u64;
	let mut v688: u32;
	let mut v690: u32;
	let mut v703: u32;
	'b5: {
		v15 = R([vdupq_n_u32(u32::MAX); 1]);
		v16 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(3) as u64);
		v20 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v44 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v49 = R([vdupq_n_u32(0); 1]);
		v50 = (cx.tg as u64 + 0);
		v51 = (cx.tg as u64 + 528);
		v52 = 0u32;
		v63 = (((v19.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v19.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((v43 != 0)) {
			v69 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v73 = (((v43.wrapping_add((((v44 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v69 >= v73)) {
				return;
			} else {
				v78 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v83 = (((v43.wrapping_add((((v44.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v78 >= v83)) {
					return;
				} else {
					v87 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v92 = (((v43.wrapping_add((((v44.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v87 >= v92)) {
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
	v97 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v98 = iota(cx.lid0);
	v99 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v100 = (cx.fp as u64 + 16896);
	v101 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v15, v16, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42);
	v103 = (cx.fp as u64 + 59904);
	{ let f = [(v103 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v101 as u64) as *mut u8, 176); }
	{ let f = [(v101 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v100 as u64) as *mut u8, 176); }
	v106 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v15, v21, v19, v97);
	if ((v106 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v110 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v15, v21, v19, v106);
			v114 = v17.wrapping_add((((v106.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v117 = v18.wrapping_add(((v106.wrapping_mul(v65) as u64)));
			v123 = ((v106.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v124 = v20.wrapping_add(v123);
			v125 = v21.wrapping_add(v123);
			v126 = v97.wrapping_sub(v110);
			v128 = ceq_r(v98, splat(0u32 as u32));
			v129 = any(&v128);
			if v129 {
				'b17: {
					v131 = v50.wrapping_add(0u64);
					v136 = (((v124.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v137 = (v126 >= v136);
					if v137 {
						v151 = splat(if v137 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v148 = (((v125.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v149 = (v148 != 0u32);
							if v149 {
								v160 = splat(if v149 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v156 = (((v125.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v158 = bsl_r(v128, splat(if ((v156 != 0u32)) { u32::MAX } else { 0 }), splat(if v149 { u32::MAX } else { 0 }));
								v160 = v158;
								break 'b24;
							}
						}
						v162 = (words1(and_r(v160, splat(1)))[first(&v128)] as i32);
						v164 = bsl_r(v128, splat(if ((v162 != 0)) { u32::MAX } else { 0 }), splat(if v137 { u32::MAX } else { 0 }));
						v151 = v164;
						break 'b17;
					}
				}
				'b26: {
					v152 = (words1(v151)[first(&v128)] != 0);
					if v152 {
						v168 = 1u32;
						break 'b26;
					} else {
						v168 = 0u32;
						break 'b26;
					}
				}
				(((v131 as u64)) as *mut u32).write_unaligned(v168);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v142 = (((v50.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v143 = (v142 != 0u32);
		if v143 {
			return;
		} else {
			v173 = (((v114.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v174 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v15, v100, v173);
			v175 = (cx.fp as u64 + 43008);
			{ let f = [(v100 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v175 as u64) as *mut u8, 176); }
			v177 = (((v117 as u64)) as *const u64).read_unaligned();
			v179 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(49664), ..cx }, v15, v175, ((v177 as u32)));
			v181 = (((v114.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v182 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v15, v100, v181);
			v184 = (((v179.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v185 = (v184 as u32);
			v190 = (((v174.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v185)) as u64))) as u64)) as *const u32).read_unaligned();
			(v192, v193, v194, v195, v196) = (0u32, splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), 4294967295u32);
			'l25: loop {
				v198 = ((v192 < v190));
				if v198 {
					'b33: {
						v200 = add_r(splat(v192 as u32), v98);
						v201 = clt_r(v200, splat(v190 as u32));
						v202 = v201;
						v203 = any(&v202);
						if v203 {
							v210 = bsl_r(v202, splat(400u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(1u32))) as u32), v193);
							v214 = add_r(v210, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v200), splat(0u32 as u32))));
							v217 = ld_u32((0u64.wrapping_add((v174 as u64))) as *const u8, ix_on(v202, v214), 1);
							v219 = bsl_r(v202, ceq_r(v217, splat(4294967295u32 as u32)), v201);
							(v222, v223) = (v219, v210);
							break 'b33;
						} else {
							(v222, v223) = (v201, v193);
							break 'b33;
						}
					}
					'b41: {
						v224 = v222;
						v225 = bic_r(v15, v224);
						v227 = bsl_r(v225, splat(4294967295u32 as u32), bsl_r(v224, v200, v194));
						v228 = and_r(v98, splat(7));
						v229 = R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vdupq_n_s32(-3))));
						v230 = v99.checked_div(8u32).unwrap_or(0);
						if ((v230 <= 1u32)) {
							v233 = { let v = words1(v227); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
							(v240, v241) = (v233, v195);
							break 'b41;
						} else {
							'b48: {
								v235 = { let v = words1(v227); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v237 = ceq_r(v228, splat(0u32 as u32));
								v238 = any(&v237);
								if v238 {
									{ let i = words1(v229); stj_u32(v237, splat(v235 as u32), |j| ((0u64.wrapping_add((v50 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b48;
								} else {
									break 'b48;
								}
							}
							v251 = fla(cx.fp as u64 + 45056, 4);
							{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45056)) as *mut u32).add(8 * r), v.0[r]); } }
							(v254, v255, v256) = (v15, v228, v195);
							'l52: loop {
								'b64: {
									v257 = any(&v254);
									if v257 {
										v265 = clt_r(v255, splat(v230 as u32));
										v266 = and_r(v254, v265);
										v267 = any(&v266);
										if v267 {
											v272 = add64(splat64(v50 as u64), mul64(cat_w(v255, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v273 = ld_u32((0u64.wrapping_add((v50 as u64))) as *const u8, ix_on(v266, v255), 4);
											v274 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(8 * r))));
											v276 = clt_r(v273, v274);
											v277 = and_r(v266, v276);
											v278 = bic_r(v266, v276);
											v279 = ld_u32(base_on(&v277, 0u64.wrapping_add((v50 as u64))), ix_on(v277, v255), 4);
											v280 = bsl_r(v277, v279, v256);
											v281 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(8 * r))));
											v282 = bsl_r(v278, v281, v280);
											{ let i = words1(iota(0)); stj_u32(v266, v282, |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v267 {
												v287 = bsl_r(v266, add_r(v255, splat(8u32 as u32)), v255);
												(v254, v255, v256) = (v266, v287, v282);
												continue 'l52;
											} else {
												v259 = v282;
												break 'b64;
											}
										} else {
											v259 = v256;
											break 'b64;
										}
									} else {
										v259 = v256;
										break 'b64;
									}
								}
								v260 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(8 * r))));
								v261 = { let v = words1(v260); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								(v240, v241) = (v261, v259);
								break 'b41;
							}
						}
					}
					'b51: {
						if ((v240 < v196)) {
							v292 = v240;
							break 'b51;
						} else {
							v292 = v196;
							break 'b51;
						}
					}
					v293 = v192.wrapping_add(v99);
					(v192, v193, v194, v195, v196) = (v293, v223, v227, v241, v292);
					continue 'l25;
				} else {
					'b36: {
						if ((v196 != 4294967295u32)) {
							v296 = cne_r(v98, splat(0u32 as u32));
							v297 = bic_r(v15, v296);
							v298 = any(&v297);
							if v298 {
								v305 = fla(cx.fp as u64 + 37376, 4);
								{ let i = words1(iota(0)); stj_u32(v297, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 37376)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v307 = fla(cx.fp as u64 + 30720, 200);
								v308 = fla(cx.fp as u64 + 37120, 4);
								v309 = ib4f76753762f3924(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v297, splat64(v100 as u64), v114, v117, splat(v196 as u32), v307, v308);
								v310 = fla(cx.fp as u64 + 37888, 136);
								zrob((cx.fp as u64 + 37888), &v297, 136);
								zro(at((cx.fp as u64 + 37888), iota(0), 136), &v297, 32);
								{ let i = words1(iota(0)); stj_u32(v297, splat(0u32 as u32), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v314 = fla(cx.fp as u64 + 37920, 136);
								zro(at((cx.fp as u64 + 37920), iota(0), 136), &v297, 32);
								{ let i = words1(iota(0)); stj_u32(v297, splat(0u32 as u32), |j| (((cx.fp as u64 + 37920)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v317 = fla(cx.fp as u64 + 37952, 136);
								zro(at((cx.fp as u64 + 37952), iota(0), 136), &v297, 64);
								{ let i = words1(iota(0)); stj_u64(v297, splat64(0u64 as u64), |j| (((cx.fp as u64 + 37952)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v320 = fla(cx.fp as u64 + 38016, 136);
								{ let i = words1(iota(0)); stj_u8(v297, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 38016)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v322 = fla(cx.fp as u64 + 38020, 136);
								{ let i = words1(iota(0)); stj_u32(v297, splat((0i64 as i32) as u32), |j| (((cx.fp as u64 + 38020)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v324 = v174.wrapping_add(328u64);
								v325 = (words1(v309)[first(&v297)] as u32);
								v326 = i4ea2e51008dc34c5(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v297, v307, v310, splat(v325 as u32), v305);
								(((v324 as u64)) as *mut u32).write_unaligned((words1(v326)[last(&v297)] as u32));
								v328 = v174.wrapping_add(320u64);
								v329 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37376)) as *const u32).add(8 * r))));
								v330 = (((cx.fp as u64 + 37376).wrapping_add(first(&v297) as u64 * 4)) as *const u32).read_unaligned();
								(((v328 as u64)) as *mut u64).write_unaligned(((v330 as u64)));
								v333 = v174.wrapping_add(332u64);
								v334 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37120)) as *const u32).add(8 * r))));
								v335 = (((cx.fp as u64 + 37120).wrapping_add(first(&v297) as u64 * 4)) as *const u32).read_unaligned();
								(((v333 as u64)) as *mut u32).write_unaligned(v335);
								v337 = v174.wrapping_add(344u64);
								v338 = fla(cx.fp as u64 + 30888, 200);
								v339 = ld_u64(((cx.fp as u64 + 30888)) as *const u8, iota(0), 200);
								v340 = (((cx.fp as u64 + 30888).wrapping_add(first(&v297) as u64 * 200)) as *const i64).read_unaligned();
								(((v337 as u64)) as *mut i64).write_unaligned(v340);
								(((v125.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
								v344 = orr_r(v296, v297);
								(v301, v302) = (v49, v344);
								break 'b36;
							} else {
								(v301, v302) = (v297, v296);
								break 'b36;
							}
						} else {
							(v301, v302) = (v15, v49);
							break 'b36;
						}
					}
					v303 = any(&v301);
					if v303 {
						'b50: {
							if v303 {
								(v349, v350) = (v301, splat(0u32 as u32));
								'l49: loop {
									v351 = fla(cx.fp as u64 + 30720, 32);
									sta_u32(add64(v351, mul64(cat_w(v350, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v349, splat(0u32 as u32));
									v356 = bic_r(v349, v302);
									v357 = any(&v356);
									if v357 {
										v364 = bsl_r(v356, add_r(v350, splat(1u32 as u32)), v350);
										if v357 {
											v367 = (words1(v364)[first(&v356)] as u32);
											if ((v367 < 8u32)) {
												(v349, v350) = (v356, v364);
												continue 'l49;
											} else {
												break 'b50;
											}
										} else {
											break 'b50;
										}
									} else {
										break 'b50;
									}
								}
							} else {
								break 'b50;
							}
						}
						v359 = bic_r(v301, v302);
						(v373, v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390) = (0u32, splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32));
						'l55: loop {
							'b69: {
								v391 = any(&v359);
								if v391 {
									v397 = ((v373 < v190));
									if v397 {
										'b77: {
											v400 = add_r(splat(v373 as u32), v98);
											if v391 {
												(v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420) = (v374, 0u32, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390);
												'l76: loop {
													'b88: {
														v422 = clt_r(v400, splat(v190 as u32));
														v423 = and_r(v359, v422);
														v424 = bic_r(v359, v422);
														v425 = any(&v423);
														if v425 {
															v450 = bsl_r(v423, splat(400u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(1u32))) as u32), v403);
															v454 = add_r(v450, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v400), splat(v404 as u32))));
															v457 = ld_u32((0u64.wrapping_add((v174 as u64))) as *const u8, ix_on(v423, v454), 1);
															v458 = bsl_r(v423, v457, v405);
															(v461, v462) = (v458, v450);
															break 'b88;
														} else {
															(v461, v462) = (v405, v403);
															break 'b88;
														}
													}
													'b110: {
														v463 = bsl_r(v424, splat(0u32 as u32), v461);
														v464 = fla(cx.fp as u64 + 32768, 8);
														v465 = and_r(v98, splat(7));
														v466 = R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vdupq_n_s32(-3))));
														v467 = v99.checked_div(8u32).unwrap_or(0);
														if ((v467 <= 1u32)) {
															'b107: {
																v470 = fla(cx.fp as u64 + 45056, 4);
																{ let i = words1(iota(0)); stj_u32(v359, splat(0u32 as u32), |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																if v391 {
																	(v474, v475, v476, v477) = (v463, 1u32, v406, v407);
																	'l106: loop {
																		v478 = { let v = words1(v474); let l = words1(splat(v475 as u32)); let b = bits(&v359); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v479 = iota(cx.lid0 % 32);
																		v481 = cge_r(v479, splat(v475 as u32));
																		v482 = and_r(v359, v481);
																		v483 = bic_r(v359, v481);
																		v485 = bsl_r(v483, v474, bsl_r(v482, v478, v476));
																		v486 = bsl_r(v359, v485, v477);
																		v488 = cge_r(v465, splat(v475 as u32));
																		v489 = and_r(v359, v488);
																		v491 = bsl_r(v489, add_r(v474, v486), v474);
																		if v391 {
																			v513 = v475.wrapping_shl(1u32 as u32);
																			if v391 {
																				if ((v513 < 8u32)) {
																					(v474, v475, v476, v477) = (v491, v513, v485, v486);
																					continue 'l106;
																				} else {
																					(v493, v494, v495) = (v491, v485, v486);
																					break 'b107;
																				}
																			} else {
																				(v493, v494, v495) = (v491, v485, v486);
																				break 'b107;
																			}
																		} else {
																			(v493, v494, v495) = (v491, v485, v486);
																			break 'b107;
																		}
																	}
																} else {
																	(v493, v494, v495) = (v463, v406, v407);
																	break 'b107;
																}
															}
															v496 = bsl_r(v359, v493, v408);
															v497 = { let v = words1(v496); let l = words1(splat(7u32 as u32)); let b = bits(&v359); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															v498 = bsl_r(v359, v497, v409);
															{ let i = words1(iota(0)); stj_u32(v359, v498, |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v500 = bsl_r(v359, v493, v410);
															v501 = fla(cx.fp as u64 + 44800, 8);
															{ let i = words1(iota(0)); stj_u32(v359, sub_r(v500, v463), |j| (((cx.fp as u64 + 44800)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v504 = fla(cx.fp as u64 + 44804, 8);
															v505 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(8 * r))));
															v506 = (((cx.fp as u64 + 45056).wrapping_add(first(&v359) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stj_u32(v359, splat(v506 as u32), |j| (((cx.fp as u64 + 44804)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v508 = fla(cx.fp as u64 + 46080, 8);
															cpyb((cx.fp as u64 + 46080), (cx.fp as u64 + 44800), &v359, 8);
															(v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534) = (v494, v495, v496, v498, v500, v411, v412, v413, v414, v415, v416, v417, v418, v419);
															break 'b110;
														} else {
															if v391 {
																'b118: {
																	v540 = fla(cx.fp as u64 + 45056, 4);
																	if v391 {
																		(v543, v544, v545, v546) = (v463, 1u32, v411, v412);
																		'l117: loop {
																			v547 = { let v = words1(v543); let l = words1(splat(v544 as u32)); let b = bits(&v359); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																			v548 = iota(cx.lid0 % 32);
																			v550 = cge_r(v548, splat(v544 as u32));
																			v551 = and_r(v359, v550);
																			v552 = bic_r(v359, v550);
																			v554 = bsl_r(v552, v543, bsl_r(v551, v547, v545));
																			v555 = bsl_r(v359, v554, v546);
																			v557 = cge_r(v465, splat(v544 as u32));
																			v558 = and_r(v359, v557);
																			v560 = bsl_r(v558, add_r(v543, v555), v543);
																			if v391 {
																				v574 = v544.wrapping_shl(1u32 as u32);
																				if v391 {
																					if ((v574 < 8u32)) {
																						(v543, v544, v545, v546) = (v560, v574, v554, v555);
																						continue 'l117;
																					} else {
																						(v562, v563, v564) = (v560, v554, v555);
																						break 'b118;
																					}
																				} else {
																					(v562, v563, v564) = (v560, v554, v555);
																					break 'b118;
																				}
																			} else {
																				(v562, v563, v564) = (v560, v554, v555);
																				break 'b118;
																			}
																		}
																	} else {
																		(v562, v563, v564) = (v463, v411, v412);
																		break 'b118;
																	}
																}
																'b139: {
																	v565 = bsl_r(v359, v562, v413);
																	{ let i = words1(iota(0)); stj_u32(v359, v565, |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	v568 = ceq_r(v465, splat(7u32 as u32));
																	v569 = and_r(v359, v568);
																	v570 = any(&v569);
																	if v570 {
																		v584 = add64(splat64(v50 as u64), mul64(cat_w(v466, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v585 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(8 * r))));
																		{ let i = words1(v466); stj_u32(v569, v585, |j| ((0u64.wrapping_add((v50 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		break 'b139;
																	} else {
																		break 'b139;
																	}
																}
																'b167: {
																	if ((v467 <= 8u32)) {
																		'b161: {
																			v593 = clt_r(v465, splat(v467 as u32));
																			v594 = and_r(v359, v593);
																			v595 = bic_r(v359, v593);
																			v599 = ld_u32(base_on(&v594, 0u64.wrapping_add((v50 as u64))), ix_on(v594, v465), 4);
																			v601 = bsl_r(v595, splat(0u32 as u32), bsl_r(v594, v599, v414));
																			if v391 {
																				(v617, v618, v619, v620) = (v601, 1u32, v415, v416);
																				'l160: loop {
																					v621 = { let v = words1(v617); let l = words1(splat(v618 as u32)); let b = bits(&v359); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																					v622 = iota(cx.lid0 % 32);
																					v624 = cge_r(v622, splat(v618 as u32));
																					v625 = and_r(v359, v624);
																					v626 = bic_r(v359, v624);
																					v628 = bsl_r(v626, v617, bsl_r(v625, v621, v619));
																					v629 = bsl_r(v359, v628, v620);
																					v631 = cge_r(v465, splat(v618 as u32));
																					v632 = and_r(v359, v631);
																					v634 = bsl_r(v632, add_r(v617, v629), v617);
																					if v391 {
																						v656 = v618.wrapping_shl(1u32 as u32);
																						if v391 {
																							if ((v656 < 8u32)) {
																								(v617, v618, v619, v620) = (v634, v656, v628, v629);
																								continue 'l160;
																							} else {
																								(v636, v637, v638) = (v634, v628, v629);
																								break 'b161;
																							}
																						} else {
																							(v636, v637, v638) = (v634, v628, v629);
																							break 'b161;
																						}
																					} else {
																						(v636, v637, v638) = (v634, v628, v629);
																						break 'b161;
																					}
																				}
																			} else {
																				(v636, v637, v638) = (v601, v415, v416);
																				break 'b161;
																			}
																		}
																		v639 = bsl_r(v359, v636, v417);
																		v640 = fla(cx.fp as u64 + 44800, 8);
																		v641 = sub_r(v639, v601);
																		v643 = { let v = words1(v641); let l = words1(and_r(v466, splat(7u32 as u32))); let b = bits(&v359); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																		v644 = bsl_r(v359, v643, v418);
																		v645 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(8 * r))));
																		{ let i = words1(iota(0)); stj_u32(v359, sub_r(add_r(v644, v645), v463), |j| (((cx.fp as u64 + 44800)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v649 = fla(cx.fp as u64 + 44804, 8);
																		v650 = { let v = words1(v639); let l = words1(splat(7u32 as u32)); let b = bits(&v359); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																		v651 = bsl_r(v359, v650, v419);
																		{ let i = words1(iota(0)); stj_u32(v359, v651, |j| (((cx.fp as u64 + 44804)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		(v606, v607, v608, v609, v610, v611) = (v601, v637, v638, v639, v644, v651);
																		break 'b167;
																	} else {
																		'b164: {
																			v603 = and_r(v359, v128);
																			v604 = any(&v603);
																			if v604 {
																				'b170: {
																					if v604 {
																						if ((0u32 < v467)) {
																							(v683, v684) = (0u32, 0u32);
																							'l173: loop {
																								v687 = v50.wrapping_add((((v683 as u64)).wrapping_mul(4u64)));
																								v688 = (((v687 as u64)) as *const u32).read_unaligned();
																								(((v687 as u64)) as *mut u32).write_unaligned(v684);
																								v690 = v684.wrapping_add(v688);
																								if v604 {
																									v703 = v683.wrapping_add(1u32);
																									if v604 {
																										if ((v703 < v467)) {
																											(v683, v684) = (v703, v690);
																											continue 'l173;
																										} else {
																											v692 = v690;
																											break 'b170;
																										}
																									} else {
																										v692 = v690;
																										break 'b170;
																									}
																								} else {
																									v692 = v690;
																									break 'b170;
																								}
																							}
																						} else {
																							v692 = 0u32;
																							break 'b170;
																						}
																					} else {
																						v692 = 0u32;
																						break 'b170;
																					}
																				}
																				(((v50.wrapping_add((((v467 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v692);
																				break 'b164;
																			} else {
																				break 'b164;
																			}
																		}
																		v667 = fla(cx.fp as u64 + 44800, 8);
																		v671 = ld_u32((0u64.wrapping_add((v50 as u64))) as *const u8, ix_on(v359, v466), 4);
																		v672 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(8 * r))));
																		{ let i = words1(iota(0)); stj_u32(v359, sub_r(add_r(v671, v672), v463), |j| (((cx.fp as u64 + 44800)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v676 = fla(cx.fp as u64 + 44804, 8);
																		v680 = (((v50.wrapping_add((((v467 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		{ let i = words1(iota(0)); stj_u32(v359, splat(v680 as u32), |j| (((cx.fp as u64 + 44804)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		(v606, v607, v608, v609, v610, v611) = (v414, v415, v416, v417, v418, v419);
																		break 'b167;
																	}
																}
																v613 = fla(cx.fp as u64 + 44800, 8);
																v614 = fla(cx.fp as u64 + 46080, 8);
																cpyb((cx.fp as u64 + 46080), (cx.fp as u64 + 44800), &v359, 8);
																(v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534) = (v406, v407, v408, v409, v410, v563, v564, v565, v606, v607, v608, v609, v610, v611);
																break 'b110;
															} else {
																(v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534) = (v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419);
																break 'b110;
															}
														}
													}
													'b133: {
														v535 = fla(cx.fp as u64 + 46080, 8);
														v536 = fla(cx.fp as u64 + 33024, 8);
														cpyb((cx.fp as u64 + 33024), (cx.fp as u64 + 46080), &v359, 8);
														cpyb((cx.fp as u64 + 32768), (cx.fp as u64 + 33024), &v359, 8);
														if v425 {
															v714 = bsl_r(v423, splat(400u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(1u32))) as u32), v420);
															v718 = add_r(v714, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v400), splat(v404 as u32))));
															v720 = add64(splat64(v174 as u64), cat_w(v718, R([vdupq_n_u32(0); 1])));
															v721 = fla(cx.fp as u64 + 30720, 32);
															v723 = ((v404 as u64)).wrapping_mul(4u64);
															v725 = ld_u32(((cx.fp as u64 + 30720).wrapping_add((v723 as u64))) as *const u8, iota(0), 32);
															v726 = ld_u32(((cx.fp as u64 + 32768)) as *const u8, iota(0), 8);
															{ let i = words1(v718); stj_u32(v423, add_r(v725, v726), |j| ((0u64.wrapping_add((v174 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v731 = v714;
															break 'b133;
														} else {
															v731 = v420;
															break 'b133;
														}
													}
													v732 = fla(cx.fp as u64 + 30720, 32);
													v734 = ((v404 as u64)).wrapping_mul(4u64);
													v735 = add64(v732, splat64(v734 as u64));
													v736 = fla(cx.fp as u64 + 32772, 8);
													v737 = ld_u32(((cx.fp as u64 + 32772)) as *const u8, iota(0), 8);
													v738 = (((cx.fp as u64 + 32772).wrapping_add(first(&v359) as u64 * 8)) as *const u32).read_unaligned();
													v739 = ld_u32(((cx.fp as u64 + 30720).wrapping_add((v734 as u64))) as *const u8, iota(0), 32);
													{ let i = words1(iota(0)); stj_u32(v359, add_r(v739, splat(v738 as u32)), |j| (((cx.fp as u64 + 30720).wrapping_add((v734 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
													if v391 {
														v743 = v404.wrapping_add(1u32);
														if v391 {
															if ((v743 < 8u32)) {
																(v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420) = (v462, v743, v463, v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v731);
																continue 'l76;
															} else {
																(v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443) = (v462, v463, v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v731);
																break 'b77;
															}
														} else {
															(v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443) = (v462, v463, v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v731);
															break 'b77;
														}
													} else {
														(v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443) = (v462, v463, v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v731);
														break 'b77;
													}
												}
											} else {
												(v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443) = (v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390);
												break 'b77;
											}
										}
										if v391 {
											v751 = v373.wrapping_add(v99);
											(v373, v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390) = (v751, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443);
											continue 'l55;
										} else {
											break 'b69;
										}
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							'b80: {
								v393 = and_r(v359, v128);
								v394 = any(&v393);
								if v394 {
									'b86: {
										if v394 {
											(v758, v759, v760, v761, v762, v763) = (v393, splat(0u32 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(0u32 as u32));
											'l85: loop {
												'b95: {
													v764 = fla(cx.fp as u64 + 30720, 32);
													v767 = add64(v764, mul64(cat_w(v759, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v768 = lda_u32(v767, v758);
													v770 = (words1(ceq_r(v768, splat(0u32 as u32)))[first(&v758)] != 0);
													if v770 {
														v780 = bsl_r(v758, splat(0u32 as u32), v760);
														v794 = v780;
														break 'b95;
													} else {
														v782 = (words1(v759)[first(&v758)] as u32);
														v787 = (((base_on(&v758, (v114.wrapping_add((((4u32.wrapping_add(v782) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
														v788 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v758, v100, v787);
														v789 = lda_u32(v767, v758);
														v790 = (words1(v789)[first(&v758)] as u32);
														v791 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v758, splat64(v788 as u64), v790);
														v792 = bsl_r(v758, v791, v760);
														v794 = v792;
														break 'b95;
													}
												}
												v795 = (words1(v759)[first(&v758)] as u32);
												if any(&v758) { (((v51.wrapping_add((((v795 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned((words1(v794)[last(&v758)] as u32)); }
												v803 = v174.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v795)) as u64)));
												v805 = ceq_r(v794, splat(4294967295u32 as u32));
												v806 = and_r(v758, v805);
												v807 = bic_r(v758, v805);
												v808 = bsl_r(v806, splat(4294967295u32 as u32), v761);
												v809 = lda_u32(v767, v807);
												v811 = bsl_r(v807, add_r(v794, v809), v808);
												if any(&v758) { (((v803 as u64)) as *mut u32).write_unaligned((words1(v811)[last(&v758)] as u32)); }
												v813 = bsl_r(v806, splat(0u32 as u32), v762);
												v814 = lda_u32(v767, v807);
												v815 = bsl_r(v807, v814, v813);
												v817 = bsl_r(v758, add_r(v763, v815), v763);
												v818 = bic_r(v758, v302);
												v819 = any(&v818);
												if v819 {
													v822 = bsl_r(v818, add_r(v759, splat(1u32 as u32)), v759);
													if v819 {
														v825 = (words1(v822)[first(&v818)] as u32);
														if ((v825 < 8u32)) {
															(v758, v759, v760, v761, v762, v763) = (v818, v822, v794, v811, v815, v817);
															continue 'l85;
														} else {
															v772 = v817;
															break 'b86;
														}
													} else {
														v772 = v817;
														break 'b86;
													}
												} else {
													v772 = v817;
													break 'b86;
												}
											}
										} else {
											v772 = splat(0u32 as u32);
											break 'b86;
										}
									}
									v773 = bic_r(v393, v302);
									v774 = v174.wrapping_add(336u64);
									if any(&v773) { (((v774 as u64)) as *mut u64).write_unaligned((l64(cat_w(v772, R([vdupq_n_u32(0); 1])))[last(&v773)] as u64)); }
									break 'b80;
								} else {
									break 'b80;
								}
							}
							(v831, v832, v833, v834, v835) = (v359, v98, splat(v52 as u32), splat(v52 as u32), splat(v52 as u32));
							'l87: loop {
								v836 = any(&v831);
								if v836 {
									v839 = clt_r(v832, splat(v190 as u32));
									v840 = and_r(v831, v839);
									v841 = any(&v840);
									if v841 {
										'b114: {
											if v841 {
												(v846, v847, v848, v849, v850) = (v840, v833, splat(0u32 as u32), v834, v835);
												'l113: loop {
													'b134: {
														v853 = 400u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(1u32)));
														v854 = bsl_r(v846, splat(v853 as u32), v847);
														v857 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v832), v848));
														v858 = add_r(v854, v857);
														v860 = add64(splat64(v174 as u64), cat_w(v858, R([vdupq_n_u32(0); 1])));
														v861 = (words1(v848)[first(&v846)] as u32);
														v864 = v51.wrapping_add((((v861 as u64)).wrapping_mul(4u64)));
														v865 = (((base_on(&v846, (v864 as u64)) as u64)) as *const u32).read_unaligned();
														if ((v865 == 4294967295u32)) {
															v876 = bsl_r(v846, splat(4294967295u32 as u32), v849);
															(v887, v888) = (v876, v850);
															break 'b134;
														} else {
															v878 = (((base_on(&v846, (v864 as u64)) as u64)) as *const u32).read_unaligned();
															v879 = bsl_r(v846, splat(v853 as u32), v850);
															v880 = add_r(v879, v857);
															v883 = ld_u32(base_on(&v846, 0u64.wrapping_add((v174 as u64))), ix_on(v846, v880), 1);
															v885 = bsl_r(v846, add_r(splat(v878 as u32), v883), v849);
															(v887, v888) = (v885, v879);
															break 'b134;
														}
													}
													{ let i = words1(v858); stj_u32(v846, v887, |j| ((0u64.wrapping_add((v174 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v890 = bic_r(v846, v302);
													v891 = any(&v890);
													if v891 {
														v894 = bsl_r(v890, add_r(v848, splat(1u32 as u32)), v848);
														if v891 {
															v897 = (words1(v894)[first(&v890)] as u32);
															if ((v897 < 8u32)) {
																(v846, v847, v848, v849, v850) = (v890, v854, v894, v887, v888);
																continue 'l113;
															} else {
																(v868, v869, v870) = (v854, v887, v888);
																break 'b114;
															}
														} else {
															(v868, v869, v870) = (v854, v887, v888);
															break 'b114;
														}
													} else {
														(v868, v869, v870) = (v854, v887, v888);
														break 'b114;
													}
												}
											} else {
												(v868, v869, v870) = (v833, v834, v835);
												break 'b114;
											}
										}
										v871 = bic_r(v840, v302);
										v872 = any(&v871);
										if v872 {
											v904 = bsl_r(v871, add_r(v832, splat(v99 as u32)), v832);
											(v831, v832, v833, v834, v835) = (v871, v904, v868, v869, v870);
											continue 'l87;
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
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `merge_xpasses_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic80ab4638a0f658a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v196: R<1>;
	let mut v173: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: u32;
	v5 = k;
	v34 = R([vdupq_n_u32(0); 1]);
	v36 = 0u32;
	v44 = (l64(a3)[first(&v5)] as u64);
	v46 = eq64(a3, splat64(v44 as u64));
	v47 = bic_r(v5, v46);
	v48 = any(&v47);
	if v48 {
		v50 = (cx.fp as u64 + 7680);
		v51 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v53 = (cx.fp as u64 + 37376);
		{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		v57 = cne_r(a27, splat(0u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			(v66, v67, v68, v69) = (v59, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
			'l5: loop {
				'b10: {
					v70 = any(&v66);
					if v70 {
						v74 = lda_u32(add64(a3, splat64(8u64 as u64)), v66);
						v76 = clt_r(v67, v74);
						v77 = and_r(v66, v76);
						v78 = any(&v77);
						if v78 {
							'b15: {
								v84 = mul_r(v67, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v86 = mul64(cat_w(v84, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v87 = add64(splat64(a4 as u64), v86);
								v88 = add64(splat64(a5 as u64), v86);
								v89 = lda_u32(a3, v77);
								v94 = lda_u32(add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v89), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v77);
								v95 = ceq_r(v94, splat(0u32 as u32));
								v96 = v95;
								v97 = bic_r(v77, v96);
								v98 = any(&v97);
								if v98 {
									v102 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v97, v84), 4);
									v103 = cne_r(v102, splat(0u32 as u32));
									v104 = v103;
									v105 = bic_r(v97, v104);
									v107 = ld_u32(base_on(&v105, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v105, v84), 4);
									v110 = bsl_r(v97, orr_r(v103, cne_r(v107, splat(0u32 as u32))), v95);
									v113 = v110;
									break 'b15;
								} else {
									v113 = v95;
									break 'b15;
								}
							}
							'b18: {
								v114 = v113;
								v115 = and_r(v77, v114);
								v116 = any(&v115);
								if v116 {
									v118 = (l64(v87)[first(&v115)] as u64);
									i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v115, v118, a3, 0u32);
									v122 = v115;
									break 'b18;
								} else {
									v122 = v34;
									break 'b18;
								}
							}
							'b23: {
								v123 = bic_r(v77, v122);
								v124 = bic_r(v123, v58);
								v125 = any(&v124);
								if v125 {
									'b24: {
										v127 = add64(a3, splat64(12u64 as u64));
										v128 = lda_u32(v127, v124);
										v132 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v128), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v133 = add64(a3, splat64(16u64 as u64));
										v134 = lda_u32(v133, v124);
										v137 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v134), R([vdupq_n_u32(0); 1])));
										v138 = (l64(v132)[first(&v124)] as u64);
										v139 = (l64(v137)[first(&v124)] as u64);
										v140 = (l64(v87)[first(&v124)] as u64);
										v141 = (l64(v88)[first(&v124)] as u64);
										v142 = i9563b59f0e69ee86(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, splat64(v50 as u64), v138, v139, a3, v140, v141);
										v143 = lda_u32(a3, v124);
										v147 = add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v143), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v148 = v142;
										v149 = and_r(v124, v148);
										v150 = bic_r(v124, v148);
										v152 = bsl_r(v150, splat(0u32 as u32), bsl_r(v149, splat(1u32 as u32), v68));
										sta_u32(v147, v124, v152);
										v154 = any(&v149);
										if v154 {
											v162 = lda_u32(a3, v149);
											v166 = add64(v87, mul64(cat_w(add_r(splat(160u32 as u32), v162), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v167 = lda_u32(v166, v149);
											sta_u32(v166, v149, add_r(v167, splat(1u32 as u32)));
											break 'b24;
										} else {
											break 'b24;
										}
									}
									'b29: {
										if v154 {
											v173 = lda_u32(v127, v149);
											v177 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v173), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v178 = lda_u32(v133, v149);
											v181 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v178), R([vdupq_n_u32(0); 1])));
											v182 = (l64(v177)[first(&v149)] as u64);
											v183 = (l64(v181)[first(&v149)] as u64);
											v184 = (l64(v87)[first(&v149)] as u64);
											v185 = (l64(v88)[first(&v149)] as u64);
											v186 = icff9dfde47948717(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v149, splat64(v50 as u64), v182, v183, a3, v184, v185);
											v187 = bsl_r(v149, v186, v69);
											v190 = v187;
											break 'b29;
										} else {
											v190 = v69;
											break 'b29;
										}
									}
									v191 = bsl_r(v150, splat(0u32 as u32), v190);
									v192 = (words1(v191)[first(&v124)] as u32);
									i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, v140, a3, v192);
									(v157, v158) = (v152, v191);
									break 'b23;
								} else {
									(v157, v158) = (v68, v69);
									break 'b23;
								}
							}
							v159 = bic_r(v77, v58);
							v160 = any(&v159);
							if v160 {
								v196 = bsl_r(v159, add_r(v67, splat(1u32 as u32)), v67);
								(v66, v67, v68, v69) = (v159, v196, v157, v158);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					} else {
						break 'b10;
					}
				}
				if v60 {
					i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		i83df6fb857aaba2b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v44, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `phase_enckeys`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic80e825b52be1b8a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v7: u32;
	let mut v12: i64;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: i64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v217: u64;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: u64;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v141: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v230: R<2>;
	let mut v234: u64;
	let mut v238: R<2>;
	let mut v239: u64;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<2>;
	let mut v251: u64;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v259: R<1>;
	v3 = k;
	v7 = 0u32;
	v12 = 0i64;
	v23 = (l64(a0)[first(&v3)] as u64);
	v25 = eq64(a0, splat64(v23 as u64));
	v26 = bic_r(v3, v25);
	v27 = any(&v26);
	if v27 {
		'b5: {
			v29 = add64(a0, splat64(332u64 as u64));
			v30 = lda_u32(v29, v3);
			v31 = bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v30); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v32 = lda_u32(v29, v3);
			v34 = and_r(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v32); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(1));
			v35 = lda_u32(v29, v3);
			v37 = R(core::array::from_fn(|r| vshlq_u32(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v35); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])).0[r], vdupq_n_s32(-1))));
			v38 = fla(cx.fp as u64 + 12288, 32);
			v39 = add64(a0, splat64(240u64 as u64));
			v40 = fla(cx.fp as u64 + 13312, 32);
			v41 = (l64(v39)[first(&v3)] as u64);
			v43 = eq64(v39, splat64(v41 as u64));
			v44 = bic_r(v3, v43);
			v45 = any(&v44);
			if v45 {
				icb69d7572a82ac9f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v39, v37, v34);
				v50 = fla(cx.fp as u64 + 26624, 32);
				cpyb((cx.fp as u64 + 13312), (cx.fp as u64 + 26624), &v3, 32);
				break 'b5;
			} else {
				i4ffd8a49b7c823f5(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v41, v37, v34);
				v54 = fla(cx.fp as u64 + 26624, 32);
				cpyb((cx.fp as u64 + 13312), (cx.fp as u64 + 26624), &v3, 32);
				break 'b5;
			}
		}
		cpyb((cx.fp as u64 + 12288), (cx.fp as u64 + 13312), &v3, 32);
		v58 = mul_r(v31, splat(128u32 as u32));
		v59 = fla(cx.fp as u64 + 12308, 32);
		v60 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
		v61 = add_r(v58, splat(128u32 as u32));
		v63 = clt_r(v60, v61);
		v64 = bic_r(v3, v63);
		v65 = bsl_r(v64, v61, v60);
		v67 = cge_r(v58, v65);
		v68 = and_r(v3, v67);
		v69 = bic_r(v3, v68);
		v70 = any(&v69);
		if v70 {
			'b10: {
				v72 = i3823741693e146f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v69, a0, v38, splat(0u32 as u32));
				v73 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
				v75 = i3823741693e146f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v69, a0, v38, sub_r(v73, splat(1u32 as u32)));
				v76 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
				v77 = ieb5cfe92662c9765(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v69, v72, v75, v76);
				v78 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v80 = cgt_r(v58, splat(0u32 as u32));
				v81 = and_r(v69, v80);
				v82 = bic_r(v69, v80);
				v83 = any(&v81);
				if v83 {
					v87 = i3823741693e146f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v81, a0, v38, sub_r(v58, splat(1u32 as u32)));
					v90 = v87;
					break 'b10;
				} else {
					v90 = splat64(v12 as u64);
					break 'b10;
				}
			}
			v91 = bsl_w(v82, splat64((0i64 as i64) as u64), v90);
			v92 = fla(cx.fp as u64 + 16128, 16);
			v93 = fla(cx.fp as u64 + 21504, 16);
			{ let i = words1(iota(0)); stj_u64(v69, splat64(((!0u64)) as u64), |j| (((cx.fp as u64 + 21504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v96 = fla(cx.fp as u64 + 21512, 16);
			{ let i = words1(iota(0)); stj_u64(v69, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 21512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v98 = fla(cx.fp as u64 + 22016, 16);
			cpyb((cx.fp as u64 + 22016), (cx.fp as u64 + 21504), &v69, 16);
			v100 = fla(cx.fp as u64 + 16640, 16);
			cpyb((cx.fp as u64 + 16640), (cx.fp as u64 + 22016), &v69, 16);
			cpyb((cx.fp as u64 + 16128), (cx.fp as u64 + 16640), &v69, 16);
			v103 = fla(cx.fp as u64 + 17152, 16);
			{ let i = words1(iota(0)); stj_u64(v69, splat64(0u64 as u64), |j| (((cx.fp as u64 + 21504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v69, splat64(v78 as u64), |j| (((cx.fp as u64 + 21512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			cpyb((cx.fp as u64 + 22016), (cx.fp as u64 + 21504), &v69, 16);
			v107 = fla(cx.fp as u64 + 17664, 16);
			cpyb((cx.fp as u64 + 17664), (cx.fp as u64 + 22016), &v69, 16);
			cpyb((cx.fp as u64 + 17152), (cx.fp as u64 + 17664), &v69, 16);
			(v111, v112, v113, v114, v115, v116, v117, v118, v119) = (v69, v58, splat64((9223372036854775807i64 as i64) as u64), splat64(v12 as u64), splat64(v78 as u64), splat64(v12 as u64), v91, splat(v7 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v120 = any(&v111);
					if v120 {
						v179 = clt_r(v112, v65);
						v180 = and_r(v111, v179);
						v181 = any(&v180);
						if v181 {
							'b19: {
								v184 = i3823741693e146f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, a0, v38, v112);
								v186 = lt64s(v184, v113);
								v187 = and_r(v180, v186);
								v188 = bic_r(v180, v186);
								v190 = bsl_w(v188, v113, bsl_w(v187, v184, v114));
								v191 = bsl_w(v180, v190, v113);
								v193 = lt64s(v115, v184);
								v194 = and_r(v180, v193);
								v195 = bic_r(v180, v193);
								v197 = bsl_w(v195, v115, bsl_w(v194, v184, v116));
								v198 = bsl_w(v180, v197, v115);
								v199 = ceq_r(v112, splat(0u32 as u32));
								v202 = orr_r(v199, ne64(v184, v117));
								v203 = and_r(v180, v202);
								v204 = bic_r(v180, v202);
								v206 = bsl_r(v204, splat(0u32 as u32), bsl_r(v203, splat(1u32 as u32), v118));
								v208 = bsl_r(v180, add_r(v119, v206), v119);
								v209 = bsl_w(v180, v184, v117);
								v210 = fla(cx.fp as u64 + 18944, 16);
								v211 = fla(cx.fp as u64 + 19456, 16);
								ib324704c23c208c3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, v184, v72, v112, v77);
								v213 = fla(cx.fp as u64 + 26112, 16);
								cpyb((cx.fp as u64 + 19456), (cx.fp as u64 + 26112), &v180, 16);
								cpyb((cx.fp as u64 + 18944), (cx.fp as u64 + 19456), &v180, 16);
								v216 = fla(cx.fp as u64 + 19968, 16);
								v217 = (l64(v92)[first(&v180)] as u64);
								v219 = eq64(v92, splat64(v217 as u64));
								v220 = bic_r(v180, v219);
								v221 = (l64(v210)[first(&v180)] as u64);
								v223 = eq64(v210, splat64(v221 as u64));
								v224 = bic_r(v180, v223);
								v225 = orr_r(v220, v224);
								v226 = any(&v225);
								if v226 {
									i11f0a35fbba01111(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, v92, v210);
									v230 = fla(cx.fp as u64 + 23040, 16);
									cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 23040), &v180, 16);
									break 'b19;
								} else {
									i5a4d1206dad91b8f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, v217, v221);
									v234 = (cx.fp as u64 + 23040);
									cpy(at((cx.fp as u64 + 19968), iota(0), 16), [(v234 as u64); 8], &v180, 16);
									break 'b19;
								}
							}
							'b22: {
								cpyb((cx.fp as u64 + 16128), (cx.fp as u64 + 19968), &v180, 16);
								v238 = fla(cx.fp as u64 + 20480, 16);
								v239 = (l64(v103)[first(&v180)] as u64);
								v241 = eq64(v103, splat64(v239 as u64));
								v242 = bic_r(v180, v241);
								v243 = orr_r(v242, v224);
								v244 = any(&v243);
								if v244 {
									ia787b3a12c616551(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, v103, v210);
									v247 = fla(cx.fp as u64 + 23040, 16);
									cpyb((cx.fp as u64 + 20480), (cx.fp as u64 + 23040), &v180, 16);
									break 'b22;
								} else {
									i9acdb452637fa50b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, v239, v221);
									v251 = (cx.fp as u64 + 23040);
									cpy(at((cx.fp as u64 + 20480), iota(0), 16), [(v251 as u64); 8], &v180, 16);
									break 'b22;
								}
							}
							cpyb((cx.fp as u64 + 17152), (cx.fp as u64 + 20480), &v180, 16);
							v255 = bic_r(v180, v68);
							v256 = any(&v255);
							if v256 {
								v259 = bsl_r(v255, add_r(v112, splat(1u32 as u32)), v112);
								(v111, v112, v113, v114, v115, v116, v117, v118, v119) = (v255, v259, v191, v190, v198, v197, v209, v206, v208);
								continue 'l11;
							} else {
								(v122, v123, v124) = (v191, v198, v208);
								break 'b16;
							}
						} else {
							(v122, v123, v124) = (v113, v115, v119);
							break 'b16;
						}
					} else {
						(v122, v123, v124) = (v113, v115, v119);
						break 'b16;
					}
				}
				v125 = fla(cx.fp as u64 + 21504, 104);
				cpy(at((cx.fp as u64 + 21504), iota(0), 104), l64(v39), &v69, 104);
				v127 = fla(cx.fp as u64 + 21548, 104);
				v128 = ld_u32(((cx.fp as u64 + 21548)) as *const u8, iota(0), 104);
				v130 = add_r(mul_r(splat(2u32 as u32), v37), v34);
				v131 = fla(cx.fp as u64 + 21596, 104);
				v132 = ld_u32(((cx.fp as u64 + 21596)) as *const u8, iota(0), 104);
				v136 = add_r(v128, mul_r(add_r(mul_r(v130, v132), v31), splat(64u32 as u32)));
				v137 = lda_u64(v39, v69);
				sta_u64(add64(v137, cat_w(v136, R([vdupq_n_u32(0); 1]))), v69, v122);
				v141 = lda_u64(v39, v69);
				sta_u64(add64(v141, cat_w(add_r(v136, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v69, v123);
				v146 = lda_u64(v39, v69);
				v149 = add64(v146, cat_w(add_r(v136, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
				v150 = ld_u64(((cx.fp as u64 + 16128)) as *const u8, iota(0), 16);
				sta_u64(v149, v69, v150);
				v152 = lda_u64(v39, v69);
				v155 = add64(v152, cat_w(add_r(v136, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
				v156 = fla(cx.fp as u64 + 16136, 16);
				v157 = ld_u64(((cx.fp as u64 + 16136)) as *const u8, iota(0), 16);
				sta_u64(v155, v69, v157);
				v159 = lda_u64(v39, v69);
				v162 = add64(v159, cat_w(add_r(v136, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
				v163 = ld_u64(((cx.fp as u64 + 17152)) as *const u8, iota(0), 16);
				sta_u64(v162, v69, v163);
				v165 = lda_u64(v39, v69);
				v168 = add64(v165, cat_w(add_r(v136, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
				v169 = fla(cx.fp as u64 + 17160, 16);
				v170 = ld_u64(((cx.fp as u64 + 17160)) as *const u8, iota(0), 16);
				sta_u64(v168, v69, v170);
				v172 = lda_u64(v39, v69);
				sta_u32(add64(v172, cat_w(add_r(v136, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v69, v124);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i2b33c37426046b1e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v23, a1);
		return ;
	}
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

/// `wave_seed_seed_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8342f26131edb51(cx: Cx) {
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
	i2fe241d1a808fe86(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_ours`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic83a5d3c3daa8ab0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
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
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v49: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	'b5: {
		v1 = k;
		v13 = (l64(a0)[first(&v1)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v1)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = add64(a2, splat64(324u64 as u64));
				v30 = lda_u32(v29, v1);
				v37 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v30, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v38 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v37, splat(a4 as u32));
				v39 = (a5 == 6u32);
				if v39 {
					v49 = splat(if v39 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v46 = ibfae45c222d288eb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v38);
					v47 = cne_r(v46, splat(a5 as u32));
					v49 = v47;
					break 'b6;
				}
			}
			'b9: {
				v50 = v49;
				v51 = bic_r(v1, v50);
				v52 = any(&v51);
				if v52 {
					v54 = lda_u32(v29, v51);
					v61 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v54, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v51);
					v62 = ic0cfca115ae16fff(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v51, a0, a1, v61);
					v64 = bsl_r(v51, ceq_r(v62, R([vdupq_n_u32(0); 1])), v49);
					v67 = v64;
					break 'b9;
				} else {
					v67 = v49;
					break 'b9;
				}
			}
			v68 = v67;
			v69 = and_r(v1, v68);
			v70 = bic_r(v1, v69);
			v71 = bsl_r(v70, v38, splat(4294967295u32 as u32));
			v43 = v71;
			break 'b5;
		} else {
			v41 = ie8f2ba6bcec6733b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, v17, v22, a3, a4, a5);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `merge_passes_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8a08abc31cbe018(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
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
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v82: R<1>;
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
					i31e86cff99645ecc(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
					v33 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v3, 208);
					break 'b6;
				} else {
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v13, a1, a2, false);
					v37 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
				v41 = fla(cx.fp as u64 + 20736, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7628, 208);
				v46 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v47 = fla(cx.fp as u64 + 22784, 64);
				v48 = (l64(v44)[first(&v3)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v3, v50);
				v52 = any(&v51);
				if v52 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v44, v46);
					v55 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
					break 'b9;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v48, v46);
					v59 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
			v63 = (((v42 as u64)) as *const u32).read_unaligned();
			v64 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v63 as u32));
			v65 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
			v66 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
			v67 = add64(v65, splat64(12u64 as u64));
			v68 = lda_u32(v67, v3);
			v70 = cge_r(v68, v66);
			v71 = and_r(v3, v70);
			v72 = bic_r(v3, v71);
			v73 = any(&v72);
			if v73 {
				v75 = mul_r(splat(16u32 as u32), v68);
				sta_u32(v67, v72, v75);
				v77 = add64(v65, splat64(16u64 as u64));
				v78 = lda_u32(v77, v72);
				sta_u32(v77, v72, eor_r(v78, splat(1u32 as u32)));
				v82 = bsl_r(v72, clt_r(v75, v66), splat(if false { u32::MAX } else { 0 }));
				v30 = v82;
				break 'b5;
			} else {
				v30 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v28 = ic69613501bbf492b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `k0_pass_place_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8d0ba37f5260261(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v5: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v25: u64;
	let mut v35: u32;
	let mut v33: u32;
	'b3: {
		v5 = k;
		v13 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v13);
		v15 = (((a2 as u64)) as *const u64).read_unaligned();
		v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v5, a0, ((v15 as u32)));
		v19 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v19);
		v22 = (((v17.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		v25 = (((v14.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
		if ((v25 != 18446744073709551615u64)) {
			v35 = 0u32;
			break 'b3;
		} else {
			v33 = (((v14.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `enc_pick`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8d5decd25c695fd(cx: Cx, k: R<1>, a0: R<2>) {
	let mut v4: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	v4 = k;
	v13 = fla(cx.fp as u64 + 0, 248);
	cpy(at((cx.fp as u64 + 0), iota(0), 248), l64(a0), &v4, 248);
	v15 = fla(cx.fp as u64 + 88, 248);
	v16 = cne_r(ld_u8(((cx.fp as u64 + 88)) as *const u8, iota(0), 248), R([vdupq_n_u32(0); 1]));
	v17 = v16;
	v18 = and_r(v4, v17);
	v19 = add64(v13, splat64(96u64 as u64));
	v20 = fla(cx.fp as u64 + 12800, 64);
	cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 0).wrapping_add(96u64), iota(0), 248), &v18, 64);
	v22 = bic_r(v4, v18);
	v23 = any(&v22);
	if v23 {
		'b5: {
			v25 = fla(cx.fp as u64 + 7936, 64);
			v26 = fla(cx.fp as u64 + 84, 248);
			v27 = ld_u32(((cx.fp as u64 + 84)) as *const u8, iota(0), 248);
			v28 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 248);
			v29 = fla(cx.fp as u64 + 15360, 64);
			{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v31 = fla(cx.fp as u64 + 15364, 64);
			{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15364)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v33 = fla(cx.fp as u64 + 15368, 64);
			{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15368)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v35 = fla(cx.fp as u64 + 15372, 64);
			{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15372)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v37 = fla(cx.fp as u64 + 15376, 64);
			{ let i = words1(iota(0)); stj_u32(v22, v27, |j| (((cx.fp as u64 + 15376)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v39 = fla(cx.fp as u64 + 15384, 64);
			{ let i = words1(iota(0)); stj_u64(v22, v28, |j| (((cx.fp as u64 + 15384)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v41 = fla(cx.fp as u64 + 15392, 64);
			{ let i = words1(iota(0)); stj_u64(v22, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 15392)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v43 = fla(cx.fp as u64 + 15400, 64);
			{ let i = words1(iota(0)); stj_u64(v22, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 15400)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v45 = fla(cx.fp as u64 + 15408, 64);
			{ let i = words1(iota(0)); stj_u64(v22, splat64(1u64 as u64), |j| (((cx.fp as u64 + 15408)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v47 = fla(cx.fp as u64 + 15416, 64);
			{ let i = words1(iota(0)); stj_u64(v22, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15416)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v49 = fla(cx.fp as u64 + 17408, 64);
			cpyb((cx.fp as u64 + 17408), (cx.fp as u64 + 15360), &v22, 64);
			v51 = fla(cx.fp as u64 + 9984, 64);
			cpyb((cx.fp as u64 + 9984), (cx.fp as u64 + 17408), &v22, 64);
			cpyb((cx.fp as u64 + 7936), (cx.fp as u64 + 9984), &v22, 64);
			v54 = fla(cx.fp as u64 + 200, 248);
			v55 = ld_u64(((cx.fp as u64 + 200)) as *const u8, iota(0), 248);
			v56 = fla(cx.fp as u64 + 208, 248);
			v57 = ld_u64(((cx.fp as u64 + 208)) as *const u8, iota(0), 248);
			v58 = add64(v55, v57);
			v59 = fla(cx.fp as u64 + 216, 248);
			v60 = ld_u64(((cx.fp as u64 + 216)) as *const u8, iota(0), 248);
			v61 = fla(cx.fp as u64 + 224, 248);
			v62 = ld_u64(((cx.fp as u64 + 224)) as *const u8, iota(0), 248);
			v63 = add64(v60, v62);
			v64 = fla(cx.fp as u64 + 192, 248);
			v65 = ld_u64(((cx.fp as u64 + 192)) as *const u8, iota(0), 248);
			v67 = lt64(v58, v65);
			v68 = bic_r(v22, v67);
			v69 = bsl_w(v68, v65, v58);
			v70 = fla(cx.fp as u64 + 232, 248);
			v71 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
			v73 = lt64(v71, v69);
			v74 = and_r(v22, v73);
			v75 = bic_r(v22, v73);
			v76 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
			v77 = bsl_w(v75, v69, v76);
			v78 = fla(cx.fp as u64 + 240, 248);
			v79 = ld_u64(((cx.fp as u64 + 240)) as *const u8, iota(0), 248);
			v80 = eq64(v79, v63);
			v81 = v80;
			v82 = and_r(v22, v81);
			v83 = ld_u64(((cx.fp as u64 + 240)) as *const u8, iota(0), 248);
			v86 = and_r(v80, lt64(v83, v77));
			v87 = and_r(v22, v86);
			v88 = any(&v87);
			if v88 {
				{ let i = words1(iota(0)); stj_u32(v87, splat(4u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v92 = fla(cx.fp as u64 + 7940, 64);
				v93 = fla(cx.fp as u64 + 168, 248);
				v94 = ld_u32(((cx.fp as u64 + 168)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u32(v87, v94, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v96 = fla(cx.fp as u64 + 7944, 64);
				v97 = fla(cx.fp as u64 + 172, 248);
				v98 = ld_u32(((cx.fp as u64 + 172)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u32(v87, v98, |j| (((cx.fp as u64 + 7944)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v100 = fla(cx.fp as u64 + 7948, 64);
				v101 = ld_u32(((cx.fp as u64 + 84)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u32(v87, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v101, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64 + 7948)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v106 = fla(cx.fp as u64 + 7984, 64);
				v107 = ld_u64(((cx.fp as u64 + 216)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u64(v87, v107, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v109 = fla(cx.fp as u64 + 7992, 64);
				v110 = ld_u64(((cx.fp as u64 + 224)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u64(v87, v110, |j| (((cx.fp as u64 + 7992)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				cpyb((cx.fp as u64 + 12800), (cx.fp as u64 + 7936), &v87, 64);
				v113 = orr_r(v18, v87);
				v116 = v113;
				break 'b5;
			} else {
				v116 = v18;
				break 'b5;
			}
		}
		v117 = bic_r(v22, v116);
		v118 = any(&v117);
		if v118 {
			'b10: {
				v120 = ld_u64(((cx.fp as u64 + 240)) as *const u8, iota(0), 248);
				v122 = eq64(v120, v58);
				v123 = and_r(v117, v122);
				v124 = any(&v123);
				if v124 {
					{ let i = words1(iota(0)); stj_u32(v123, splat(2u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v128 = fla(cx.fp as u64 + 7940, 64);
					v129 = fla(cx.fp as u64 + 160, 248);
					v130 = ld_u32(((cx.fp as u64 + 160)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u32(v123, v130, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v132 = fla(cx.fp as u64 + 7944, 64);
					v133 = fla(cx.fp as u64 + 164, 248);
					v134 = ld_u32(((cx.fp as u64 + 164)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u32(v123, v134, |j| (((cx.fp as u64 + 7944)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v136 = fla(cx.fp as u64 + 7948, 64);
					v137 = fla(cx.fp as u64 + 80, 248);
					v138 = ld_u32(((cx.fp as u64 + 80)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u32(v123, v138, |j| (((cx.fp as u64 + 7948)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v140 = fla(cx.fp as u64 + 7984, 64);
					v141 = ld_u64(((cx.fp as u64 + 200)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u64(v123, v141, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v143 = fla(cx.fp as u64 + 7992, 64);
					v144 = ld_u64(((cx.fp as u64 + 208)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u64(v123, v144, |j| (((cx.fp as u64 + 7992)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					cpyb((cx.fp as u64 + 12800), (cx.fp as u64 + 7936), &v123, 64);
					v147 = orr_r(v116, v123);
					v150 = v147;
					break 'b10;
				} else {
					v150 = v116;
					break 'b10;
				}
			}
			v151 = bic_r(v117, v150);
			v152 = any(&v151);
			if v152 {
				'b15: {
					v154 = ld_u64(((cx.fp as u64 + 240)) as *const u8, iota(0), 248);
					v155 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
					v156 = eq64(v154, v155);
					v157 = v156;
					v158 = and_r(v151, v157);
					v159 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
					v160 = ld_u64(((cx.fp as u64 + 192)) as *const u8, iota(0), 248);
					v163 = and_r(v156, lt64(v159, v160));
					v164 = and_r(v151, v163);
					v165 = any(&v164);
					if v165 {
						{ let i = words1(iota(0)); stj_u32(v164, splat(3u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v169 = fla(cx.fp as u64 + 7940, 64);
						v170 = fla(cx.fp as u64 + 176, 248);
						v171 = ld_u32(((cx.fp as u64 + 176)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u32(v164, v171, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v173 = fla(cx.fp as u64 + 7960, 64);
						v174 = fla(cx.fp as u64 + 24, 248);
						v175 = ld_u64(((cx.fp as u64 + 24)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u64(v164, v175, |j| (((cx.fp as u64 + 7960)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v177 = fla(cx.fp as u64 + 7968, 64);
						v178 = fla(cx.fp as u64 + 32, 248);
						v179 = ld_u64(((cx.fp as u64 + 32)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u64(v164, v179, |j| (((cx.fp as u64 + 7968)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v181 = fla(cx.fp as u64 + 7976, 64);
						v182 = fla(cx.fp as u64 + 184, 248);
						v183 = ld_u64(((cx.fp as u64 + 184)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u64(v164, v183, |j| (((cx.fp as u64 + 7976)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v185 = fla(cx.fp as u64 + 7984, 64);
						v186 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u64(v164, v186, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						cpyb((cx.fp as u64 + 12800), (cx.fp as u64 + 7936), &v164, 64);
						v189 = orr_r(v150, v164);
						v192 = v189;
						break 'b15;
					} else {
						v192 = v150;
						break 'b15;
					}
				}
				v193 = bic_r(v151, v192);
				v194 = any(&v193);
				if v194 {
					{ let i = words1(iota(0)); stj_u32(v193, splat(1u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v197 = fla(cx.fp as u64 + 7940, 64);
					v198 = fla(cx.fp as u64 + 160, 248);
					v199 = ld_u32(((cx.fp as u64 + 160)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u32(v193, v199, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v201 = fla(cx.fp as u64 + 7984, 64);
					v202 = ld_u64(((cx.fp as u64 + 192)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u64(v193, v202, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					cpyb((cx.fp as u64 + 12800), (cx.fp as u64 + 7936), &v193, 64);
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
		return ;
	}
}

