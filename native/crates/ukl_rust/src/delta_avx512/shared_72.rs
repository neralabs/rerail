//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia472e826ef7208bc(cx: Cx) {
	let mut v14: R<1>;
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
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u32;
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
	let mut v307: u64;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v324: u64;
	let mut v325: u64;
	let mut v326: u64;
	let mut v327: R<1>;
	let mut v328: u32;
	let mut v330: u64;
	let mut v331: R<1>;
	let mut v332: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v338: u64;
	let mut v339: u64;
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
		v14 = R([vdupq_n_u32(u32::MAX); 1]);
		v15 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(3) as u64);
		v19 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v48 = R([vdupq_n_u32(0); 1]);
		v49 = (cx.tg as u64 + 0);
		v50 = (cx.tg as u64 + 272);
		v51 = 0u32;
		v63 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v18.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v18 as u64)) as *const u32).read_unaligned();
		if ((v42 != 0)) {
			v69 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v73 = (((v42.wrapping_add((((v43 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v69 >= v73)) {
				return;
			} else {
				v78 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v83 = (((v42.wrapping_add((((v43.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v78 >= v83)) {
					return;
				} else {
					v87 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v92 = (((v42.wrapping_add((((v43.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v14, v15, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41);
	v103 = (cx.fp as u64 + 59904);
	{ let f = [(v103 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v101 as u64) as *mut u8, 176); }
	{ let f = [(v101 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v100 as u64) as *mut u8, 176); }
	v106 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v14, v20, v18, v97);
	if ((v106 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v110 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v14, v20, v18, v106);
			v114 = v16.wrapping_add((((v106.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v117 = v17.wrapping_add(((v106.wrapping_mul(v65) as u64)));
			v123 = ((v106.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v124 = v19.wrapping_add(v123);
			v125 = v20.wrapping_add(v123);
			v126 = v97.wrapping_sub(v110);
			v128 = ceq_r(v98, splat(0u32 as u32));
			v129 = any(&v128);
			if v129 {
				'b17: {
					v131 = v49.wrapping_add(0u64);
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
		v142 = (((v49.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v143 = (v142 != 0u32);
		if v143 {
			return;
		} else {
			v173 = (((v114.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v174 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v14, v100, v173);
			v175 = (cx.fp as u64 + 43008);
			{ let f = [(v100 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v175 as u64) as *mut u8, 176); }
			v177 = (((v117 as u64)) as *const u64).read_unaligned();
			v179 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(49664), ..cx }, v14, v175, ((v177 as u32)));
			v181 = (((v114.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v182 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v14, v100, v181);
			v184 = (((v179.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v185 = (v184 as u32);
			v190 = (((v174.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v185)) as u64))) as u64)) as *const u32).read_unaligned();
			(v192, v193, v194, v195, v196) = (0u32, splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), 4294967295u32);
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
						v225 = bic_r(v14, v224);
						v227 = bsl_r(v225, splat(4294967295u32 as u32), bsl_r(v224, v200, v194));
						v228 = and_r(v98, splat(15));
						v229 = R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vdupq_n_s32(-4))));
						v230 = v99.checked_div(16u32).unwrap_or(0);
						if ((v230 <= 1u32)) {
							v233 = { let v = words1(v227); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
							(v240, v241) = (v233, v195);
							break 'b41;
						} else {
							'b48: {
								v235 = { let v = words1(v227); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v237 = ceq_r(v228, splat(0u32 as u32));
								v238 = any(&v237);
								if v238 {
									{ let i = words1(v229); stj_u32(v237, splat(v235 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b48;
								} else {
									break 'b48;
								}
							}
							v251 = fla(cx.fp as u64 + 45056, 4);
							{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45056)) as *mut u32).add(16 * r), v.0[r]); } }
							(v254, v255, v256) = (v14, v228, v195);
							'l52: loop {
								'b64: {
									v257 = any(&v254);
									if v257 {
										v265 = clt_r(v255, splat(v230 as u32));
										v266 = and_r(v254, v265);
										v267 = any(&v266);
										if v267 {
											v272 = add64(splat64(v49 as u64), mul64(cat_w(v255, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v273 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v266, v255), 4);
											v274 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
											v276 = clt_r(v273, v274);
											v277 = and_r(v266, v276);
											v278 = bic_r(v266, v276);
											v279 = ld_u32(base_on(&v277, 0u64.wrapping_add((v49 as u64))), ix_on(v277, v255), 4);
											v280 = bsl_r(v277, v279, v256);
											v281 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
											v282 = bsl_r(v278, v281, v280);
											{ let i = words1(iota(0)); stj_u32(v266, v282, |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v267 {
												v287 = bsl_r(v266, add_r(v255, splat(16u32 as u32)), v255);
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
								v260 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
								v261 = { let v = words1(v260); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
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
							v297 = bic_r(v14, v296);
							v298 = any(&v297);
							if v298 {
								v305 = fla(cx.fp as u64 + 37376, 4);
								{ let i = words1(iota(0)); stj_u32(v297, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 37376)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v307 = (cx.fp as u64 + 30720);
								v308 = (cx.fp as u64 + 37120);
								v309 = i03be662003ad3eb9(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v297, v100, v114, v117, v196, v307, v308);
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
								v325 = (l64(v310)[first(&v297)] as u64);
								v326 = (l64(v305)[first(&v297)] as u64);
								v327 = ib52a57a0873f2476(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v297, v307, v325, v309, v326);
								v328 = (words1(v327)[first(&v297)] as u32);
								(((v324 as u64)) as *mut u32).write_unaligned(v328);
								v330 = v174.wrapping_add(320u64);
								v331 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37376)) as *const u32).add(16 * r))));
								v332 = (((cx.fp as u64 + 37376).wrapping_add(first(&v297) as u64 * 4)) as *const u32).read_unaligned();
								(((v330 as u64)) as *mut u64).write_unaligned(((v332 as u64)));
								v335 = v174.wrapping_add(332u64);
								v336 = (((v308 as u64)) as *const u32).read_unaligned();
								(((v335 as u64)) as *mut u32).write_unaligned(v336);
								v338 = v174.wrapping_add(344u64);
								v339 = (cx.fp as u64 + 30888);
								v340 = (((v339 as u64)) as *const i64).read_unaligned();
								(((v338 as u64)) as *mut i64).write_unaligned(v340);
								(((v125.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
								v344 = orr_r(v296, v297);
								(v301, v302) = (v48, v344);
								break 'b36;
							} else {
								(v301, v302) = (v297, v296);
								break 'b36;
							}
						} else {
							(v301, v302) = (v14, v48);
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
						(v373, v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390) = (0u32, splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32));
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
														v465 = and_r(v98, splat(15));
														v466 = R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vdupq_n_s32(-4))));
														v467 = v99.checked_div(16u32).unwrap_or(0);
														if ((v467 <= 1u32)) {
															'b107: {
																v470 = fla(cx.fp as u64 + 45056, 4);
																{ let i = words1(iota(0)); stj_u32(v359, splat(0u32 as u32), |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																if v391 {
																	(v474, v475, v476, v477) = (v463, 1u32, v406, v407);
																	'l106: loop {
																		v478 = { let v = words1(v474); let l = words1(splat(v475 as u32)); let b = bits(&v359); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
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
																				if ((v513 < 16u32)) {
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
															v497 = { let v = words1(v496); let l = words1(splat(15u32 as u32)); let b = bits(&v359); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															v498 = bsl_r(v359, v497, v409);
															{ let i = words1(iota(0)); stj_u32(v359, v498, |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v500 = bsl_r(v359, v493, v410);
															v501 = fla(cx.fp as u64 + 44800, 8);
															{ let i = words1(iota(0)); stj_u32(v359, sub_r(v500, v463), |j| (((cx.fp as u64 + 44800)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v504 = fla(cx.fp as u64 + 44804, 8);
															v505 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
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
																			v547 = { let v = words1(v543); let l = words1(splat(v544 as u32)); let b = bits(&v359); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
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
																					if ((v574 < 16u32)) {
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
																	v568 = ceq_r(v465, splat(15u32 as u32));
																	v569 = and_r(v359, v568);
																	v570 = any(&v569);
																	if v570 {
																		v584 = add64(splat64(v49 as u64), mul64(cat_w(v466, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v585 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
																		{ let i = words1(v466); stj_u32(v569, v585, |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		break 'b139;
																	} else {
																		break 'b139;
																	}
																}
																'b167: {
																	if ((v467 <= 16u32)) {
																		'b161: {
																			v593 = clt_r(v465, splat(v467 as u32));
																			v594 = and_r(v359, v593);
																			v595 = bic_r(v359, v593);
																			v599 = ld_u32(base_on(&v594, 0u64.wrapping_add((v49 as u64))), ix_on(v594, v465), 4);
																			v601 = bsl_r(v595, splat(0u32 as u32), bsl_r(v594, v599, v414));
																			if v391 {
																				(v617, v618, v619, v620) = (v601, 1u32, v415, v416);
																				'l160: loop {
																					v621 = { let v = words1(v617); let l = words1(splat(v618 as u32)); let b = bits(&v359); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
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
																							if ((v656 < 16u32)) {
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
																		v643 = { let v = words1(v641); let l = words1(and_r(v466, splat(15u32 as u32))); let b = bits(&v359); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																		v644 = bsl_r(v359, v643, v418);
																		v645 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
																		{ let i = words1(iota(0)); stj_u32(v359, sub_r(add_r(v644, v645), v463), |j| (((cx.fp as u64 + 44800)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v649 = fla(cx.fp as u64 + 44804, 8);
																		v650 = { let v = words1(v639); let l = words1(splat(15u32 as u32)); let b = bits(&v359); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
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
																								v687 = v49.wrapping_add((((v683 as u64)).wrapping_mul(4u64)));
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
																				(((v49.wrapping_add((((v467 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v692);
																				break 'b164;
																			} else {
																				break 'b164;
																			}
																		}
																		v667 = fla(cx.fp as u64 + 44800, 8);
																		v671 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v359, v466), 4);
																		v672 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
																		{ let i = words1(iota(0)); stj_u32(v359, sub_r(add_r(v671, v672), v463), |j| (((cx.fp as u64 + 44800)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v676 = fla(cx.fp as u64 + 44804, 8);
																		v680 = (((v49.wrapping_add((((v467 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
											(v758, v759, v760, v761, v762, v763) = (v393, splat(0u32 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(0u32 as u32));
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
														v788 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v758, v100, v787);
														v789 = lda_u32(v767, v758);
														v790 = (words1(v789)[first(&v758)] as u32);
														v791 = i1efeef4987e0a7c6(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v758, splat64(v788 as u64), v790);
														v792 = bsl_r(v758, v791, v760);
														v794 = v792;
														break 'b95;
													}
												}
												v795 = (words1(v759)[first(&v758)] as u32);
												if any(&v758) { (((v50.wrapping_add((((v795 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned((words1(v794)[last(&v758)] as u32)); }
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
							(v831, v832, v833, v834, v835) = (v359, v98, splat(v51 as u32), splat(v51 as u32), splat(v51 as u32));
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
														v864 = v50.wrapping_add((((v861 as u64)).wrapping_mul(4u64)));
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

/// `rel_end`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia474086ddcad27ba(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

/// `seq_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia48e83ad41d1ca86(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v14: R<2>;
	let mut v15: i64;
	let mut v16: i64;
	let mut v17: i64;
	let mut v20: R<2>;
	'b3: {
		v0 = k;
		v7 = (((a1 as u64)) as *const u32).read_unaligned();
		v9 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v10 = if61c8427bad1fc7a(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2);
		if ((v7 == 0u32)) {
			v14 = i6b9ad4ad1eac0855(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2, ((v9 >= 3u32)));
			v15 = (l64(v10)[first(&v0)] as i64);
			v16 = (l64(v14)[first(&v0)] as i64);
			v17 = i0a434c283a47f86e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, v9, v15, v16);
			v20 = splat64(v17 as u64);
			break 'b3;
		} else {
			v20 = v10;
			break 'b3;
		}
	}
	return v20;
}

/// `sk_group_add_own_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4f94986b6d48aa3(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: u32, a4: u32) {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v21: bool;
	let mut v25: u32;
	v1 = k;
	v8 = (l64(a1)[first(&v1)] as u64);
	v10 = eq64(a1, splat64(v8 as u64));
	v11 = bic_r(v1, v10);
	v12 = any(&v11);
	if v12 {
		if ((a3 < a4)) {
			v18 = a3;
			'l5: loop {
				v19 = i8c1f9041eaaa06fc(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a1, splat(v18 as u32), splat(a2 as u32));
				i0d65f22307b522da(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, v19, 1u64);
				v21 = any(&v1);
				if v21 {
					v25 = v18.wrapping_add(1u32);
					if v21 {
						if ((v25 < a4)) {
							v18 = v25;
							continue 'l5;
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
		i0233f98a28cb8efa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, v8, a2, a3, a4);
		return ;
	}
}

/// `k0_pass_docs_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia55188c3e315bb6c(cx: Cx) {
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
	ifaf5c2df4510a860(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_seed_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia57ee4b6d1f8eab5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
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
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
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
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i54017bdb802c4c31(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `merge_ranges_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia59669cbc629dc3e(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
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
	let mut v95: u64;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v106: u64;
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
					i5f854234a383bb7b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, false);
					v33 = fla(cx.fp as u64 + 58880, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 58880), &v2, 208);
					break 'b6;
				} else {
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v13, a1, a2, false);
					v37 = fla(cx.fp as u64 + 58880, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 58880), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
				v41 = fla(cx.fp as u64 + 20736, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7628, 208);
				v46 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v47 = fla(cx.fp as u64 + 22784, 64);
				v48 = (l64(v44)[first(&v2)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v2, v50);
				v52 = any(&v51);
				if v52 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v44, v46);
					v55 = fla(cx.fp as u64 + 42496, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v2, 64);
					break 'b9;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v48, v46);
					v59 = fla(cx.fp as u64 + 42496, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v2, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
			v63 = (((v42 as u64)) as *const u32).read_unaligned();
			v64 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v63 as u32));
			v65 = fla(cx.fp as u64 + 39424, 64);
			cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v2, 64);
			v67 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v69 = lda_u32(add64(v67, splat64(8u64 as u64)), v2);
			v71 = cne_r(v69, splat(0u32 as u32));
			v72 = bic_r(v2, v71);
			v73 = any(&v72);
			if v73 {
				'b14: {
					v75 = fla(cx.fp as u64 + 39424, 208);
					cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 7424), &v72, 208);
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
						i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v24);
						v91 = fla(cx.fp as u64 + 54784, 216);
						cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 54784), &v72, 216);
						break 'b14;
					} else {
						ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v83);
						v95 = (cx.fp as u64 + 54784);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), [(v95 as u64); 16], &v72, 216);
						break 'b14;
					}
				}
				'b17: {
					v98 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v99 = fla(cx.fp as u64 + 32000, 216);
					if v87 {
						i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v24);
						v102 = fla(cx.fp as u64 + 54784, 216);
						cpyb((cx.fp as u64 + 32000), (cx.fp as u64 + 54784), &v72, 216);
						break 'b17;
					} else {
						ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v83);
						v106 = (cx.fp as u64 + 54784);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), [(v106 as u64); 16], &v72, 216);
						break 'b17;
					}
				}
				v110 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v111 = add_r(v98, v110);
				cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v72, 64);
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
			v28 = id7b5b3db6f8c8e66(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `layer_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5cfdcd4edfabdca(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v21: R<1>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v34: u32;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v75: u64;
	let mut v77: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v88: bool;
	let mut v133: u64;
	let mut v134: bool;
	let mut v137: bool;
	let mut v91: u32;
	let mut v94: u32;
	let mut v140: u64;
	let mut v142: u64;
	let mut v145: u64;
	let mut v96: u64;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v101: u64;
	let mut v102: u32;
	let mut v104: u32;
	let mut v106: u32;
	let mut v147: u64;
	let mut v148: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v153: u32;
	let mut v111: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v162: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v122: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: u64;
	let mut v175: u64;
	v21 = k;
	v29 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
	v30 = (cx.fp as u64 + 6216);
	v31 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
	(((v30 as u64)) as *mut u64).write_unaligned(v31);
	v34 = (((v29.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v34 == 810440018u32)) {
		'b7: {
			v37 = (cx.fp as u64 + 6208);
			(((v37 as u64)) as *mut u8).write_unaligned((true as u8));
			v39 = (cx.fp as u64 + 6144);
			(((v39 as u64)) as *mut u64).write_unaligned(v29);
			v41 = (cx.fp as u64 + 6152);
			(((v41 as u64)) as *mut u64).write_unaligned(v29);
			v43 = (cx.fp as u64 + 6160);
			(((v43 as u64)) as *mut u64).write_unaligned(v29);
			v45 = (cx.fp as u64 + 6196);
			v47 = (((v29.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v48 = (v47 == 809911634u32);
			if v48 {
				v84 = (((v29.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v85 = (v84 > 0u32);
				v88 = v85;
				break 'b7;
			} else {
				v88 = v48;
				break 'b7;
			}
		}
		'b13: {
			if v88 {
				v91 = (((v29.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v94 = v91;
				break 'b13;
			} else {
				v94 = 4294967295u32;
				break 'b13;
			}
		}
		'b19: {
			(((v45 as u64)) as *mut u32).write_unaligned(v94);
			v96 = (cx.fp as u64 + 6188);
			v97 = (((v45 as u64)) as *const u32).read_unaligned();
			v98 = iab10bb0ea032eda4(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, v97);
			v99 = (words1(v98)[first(&v21)] as u32);
			(((v96 as u64)) as *mut u32).write_unaligned(v99);
			v101 = (cx.fp as u64 + 6192);
			v102 = (((v96 as u64)) as *const u32).read_unaligned();
			v104 = (((v29.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v106 = (((v29.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v104 < v106)) {
				v111 = v104;
				break 'b19;
			} else {
				v111 = v106;
				break 'b19;
			}
		}
		(((v101 as u64)) as *mut u32).write_unaligned(v102.wrapping_add(v111));
		v114 = (cx.fp as u64 + 6200);
		v115 = v29.wrapping_add(344u64);
		v116 = (((v115 as u64)) as *const u32).read_unaligned();
		(((v114 as u64)) as *mut u32).write_unaligned(v116);
		v118 = (cx.fp as u64 + 6204);
		v120 = (((v29.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		(((v118 as u64)) as *mut u32).write_unaligned(v120);
		v122 = (cx.fp as u64 + 6168);
		(((v122 as u64)) as *mut u64).write_unaligned(v115.wrapping_add(48u64));
		v125 = (cx.fp as u64 + 6176);
		(((v125 as u64)) as *mut u64).write_unaligned(0u64);
		v127 = (cx.fp as u64 + 6184);
		(((v127 as u64)) as *mut u32).write_unaligned(0u32);
		v129 = (cx.fp as u64 + 8704);
		{ let f = [(v39 as u64); 16]; core::ptr::copy(f[first(&v21)] as *const u8, (v129 as u64) as *mut u8, 80); }
		return ;
	} else {
		'b8: {
			v50 = (cx.fp as u64 + 6208);
			(((v50 as u64)) as *mut u8).write_unaligned((false as u8));
			v52 = (cx.fp as u64 + 6144);
			v54 = (((v29.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			(((v52 as u64)) as *mut u64).write_unaligned(v29.wrapping_add(((v54 as u64))));
			v58 = (cx.fp as u64 + 6152);
			v60 = (((v29.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			(((v58 as u64)) as *mut u64).write_unaligned(v29.wrapping_add(((v60 as u64))));
			v64 = (cx.fp as u64 + 6160);
			v66 = (((v29.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
			(((v64 as u64)) as *mut u64).write_unaligned(v29.wrapping_add(((v66 as u64))));
			v70 = (cx.fp as u64 + 6188);
			v71 = (((v52 as u64)) as *const u64).read_unaligned();
			v73 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			(((v70 as u64)) as *mut u32).write_unaligned(v73);
			v75 = (cx.fp as u64 + 6184);
			v77 = (((v29.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			(((v75 as u64)) as *mut u32).write_unaligned(v77);
			v79 = (cx.fp as u64 + 6176);
			v80 = (((v75 as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v133 = (((v29.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v134 = (v133 != 0u64);
				v137 = v134;
				break 'b8;
			} else {
				v137 = v81;
				break 'b8;
			}
		}
		'b14: {
			if v137 {
				v140 = (((v29.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v142 = v29.wrapping_add(((v140 as u64)));
				v145 = v142;
				break 'b14;
			} else {
				v145 = 0u64;
				break 'b14;
			}
		}
		'b20: {
			(((v79 as u64)) as *mut u64).write_unaligned(v145);
			v147 = (cx.fp as u64 + 6192);
			v148 = i2409ab61d1ea4511(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, v29);
			(((v147 as u64)) as *mut u32).write_unaligned(v148);
			v150 = (cx.fp as u64 + 6196);
			v151 = (((v52 as u64)) as *const u64).read_unaligned();
			v153 = (((v151.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((((v153 & 64u32)) != 0u32)) {
				v157 = (((v52 as u64)) as *const u64).read_unaligned();
				v159 = (((v157.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
				v162 = v159;
				break 'b20;
			} else {
				v162 = 4294967295u32;
				break 'b20;
			}
		}
		(((v150 as u64)) as *mut u32).write_unaligned(v162);
		v164 = (cx.fp as u64 + 6200);
		v165 = v29.wrapping_add(432u64);
		v166 = (((v165 as u64)) as *const u32).read_unaligned();
		(((v164 as u64)) as *mut u32).write_unaligned(v166);
		v168 = (cx.fp as u64 + 6204);
		v170 = (((v29.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		(((v168 as u64)) as *mut u32).write_unaligned(v170);
		v172 = (cx.fp as u64 + 6168);
		(((v172 as u64)) as *mut u64).write_unaligned(v165.wrapping_add(48u64));
		v175 = (cx.fp as u64 + 8704);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v21)] as *const u8, (v175 as u64) as *mut u8, 80); }
		return ;
	}
}

/// `wv_xoutputs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6064dda7f6206f8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64, a4: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v169: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v108: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	'b3: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v36 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v5, a2), 1);
		v37 = ceq_r(v36, splat(1u32 as u32));
		v40 = orr_r(v37, ceq_r(v36, splat(2u32 as u32)));
		v41 = and_r(v5, v40);
		v42 = any(&v41);
		if v42 {
			v44 = i9c3e7c2259f75e32(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v41, a0, a2, false, a3, a4);
			(v47, v48) = (v41, v44);
			break 'b3;
		} else {
			(v47, v48) = (v12, splat(v13 as u32));
			break 'b3;
		}
	}
	'b8: {
		v49 = bic_r(v5, v47);
		v50 = any(&v49);
		if v50 {
			'b9: {
				v53 = ceq_r(v36, splat(7u32 as u32));
				v54 = and_r(v49, v53);
				v55 = bic_r(v49, v53);
				v56 = any(&v54);
				if v56 {
					v61 = i062f8de1cf671474(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v54, a0, a1, a2);
					v62 = v61;
					v63 = bic_r(v54, v62);
					v64 = bsl_r(v63, splat(0u32 as u32), splat(1u32 as u32));
					v67 = v64;
					break 'b9;
				} else {
					v67 = splat(v13 as u32);
					break 'b9;
				}
			}
			'b14: {
				v68 = any(&v55);
				if v68 {
					'b15: {
						v70 = ceq_r(v36, splat(4u32 as u32));
						v71 = v70;
						v72 = and_r(v55, v71);
						v73 = any(&v72);
						if v73 {
							v84 = add_r(a2, splat(12u32 as u32));
							v87 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v72, v84), 1);
							v91 = bsl_r(v72, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32)), v70);
							v94 = v91;
							break 'b15;
						} else {
							v94 = v70;
							break 'b15;
						}
					}
					'b23: {
						v95 = v94;
						v96 = and_r(v55, v95);
						v97 = bic_r(v55, v95);
						v98 = any(&v96);
						if v98 {
							'b24: {
								v100 = iedcf8f3754a07796(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v96, a0, a2, 0u32);
								v101 = ceq_r(v100, R([vdupq_n_u32(0); 1]));
								v102 = v101;
								v103 = and_r(v96, v102);
								v104 = any(&v103);
								if v104 {
									v110 = iedcf8f3754a07796(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v103, a0, a2, 1u32);
									v112 = bsl_r(v103, ceq_r(v110, R([vdupq_n_u32(0); 1])), v101);
									v115 = v112;
									break 'b24;
								} else {
									v115 = v101;
									break 'b24;
								}
							}
							v116 = v115;
							v117 = bic_r(v96, v116);
							v119 = bsl_r(v96, bsl_r(v117, splat(0u32 as u32), splat(1u32 as u32)), v67);
							v107 = v119;
							break 'b23;
						} else {
							v107 = v67;
							break 'b23;
						}
					}
					v108 = any(&v97);
					if v108 {
						'b29: {
							v123 = orr_r(ceq_r(v36, splat(3u32 as u32)), v70);
							v124 = and_r(v97, v123);
							v125 = bic_r(v97, v123);
							v126 = any(&v124);
							if v126 {
								v129 = ie44459f62ca466a0(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v124, a0, a2, true, 0u64, 0u32);
								v130 = cgt_r(v129, splat(0u32 as u32));
								v131 = add_r(a2, splat(12u32 as u32));
								v134 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v124, v131), 1);
								v138 = and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
								v141 = cne_r(and_r(v130, splat(1)), v138);
								v142 = bic_r(v124, v141);
								v144 = bsl_r(v124, bsl_r(v142, splat(0u32 as u32), splat(1u32 as u32)), v107);
								v147 = v144;
								break 'b29;
							} else {
								v147 = v107;
								break 'b29;
							}
						}
						v148 = any(&v125);
						if v148 {
							v150 = add_r(a2, splat(12u32 as u32));
							v153 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v125, v150), 1);
							v154 = and_r(v153, splat(255u32 as u32));
							v156 = i9a4b3c1aab97cccd(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v125, a0, add_r(a2, splat(32u32 as u32)));
							v158 = i9a4b3c1aab97cccd(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v125, a0, add_r(a2, splat(48u32 as u32)));
							v159 = ie13c8f74e202566a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v125, v154, v156, v158);
							v160 = v159;
							v161 = bic_r(v125, v160);
							v163 = bsl_r(v125, bsl_r(v161, splat(0u32 as u32), splat(1u32 as u32)), v147);
							v76 = v163;
							break 'b14;
						} else {
							v76 = v147;
							break 'b14;
						}
					} else {
						v76 = v107;
						break 'b14;
					}
				} else {
					v76 = v67;
					break 'b14;
				}
			}
			'b20: {
				v77 = ceq_r(v76, splat(1u32 as u32));
				v80 = and_r(v77, splat(if ((a3 != 0u64)) { u32::MAX } else { 0 }));
				v81 = and_r(v49, v80);
				v82 = any(&v81);
				if v82 {
					i5e9b37a3da9abf3f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v81, v31, v33, a3, a4, (1i64 as i32), 4294967295u32, 0u32);
					break 'b20;
				} else {
					break 'b20;
				}
			}
			v169 = bsl_r(v49, v76, v48);
			v59 = v169;
			break 'b8;
		} else {
			v59 = v48;
			break 'b8;
		}
	}
	return v59;
}

/// `probe_of2`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia60bf708d1b15692(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>, a4: u32, a5: R<2>) {
	let mut v1: R<1>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	v1 = k;
	v9 = fla(cx.fp as u64 + 6912, 352);
	v10 = (cx.fp as u64 + 18176);
	ibbf0c3036f5b2256(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v1, a0, a1);
	v12 = (cx.fp as u64 + 58368);
	{ let f = [(v12 as u64); 16]; core::ptr::copy(f[first(&v1)] as *const u8, (v10 as u64) as *mut u8, 352); }
	cpy(at((cx.fp as u64 + 6912), iota(0), 352), [(v10 as u64); 16], &v1, 352);
	v15 = fla(cx.fp as u64 + 7212, 352);
	{ let i = words1(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64 + 7212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 7192, 352);
	v18 = (a2 as u64);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(((v18 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 7176, 352);
	{ let i = words1(iota(0)); stj_u64(v1, a3, |j| (((cx.fp as u64 + 7176)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 7184, 352);
	{ let i = words1(iota(0)); stj_u64(v1, a5, |j| (((cx.fp as u64 + 7184)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 29696, 352);
	cpyb((cx.fp as u64 + 29696), (cx.fp as u64 + 6912), &v1, 352);
	return ;
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia662f2caeddb5c7a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = i30c6e2184892dbae(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
				v23 = cne_r(v22, splat(4294967295u32 as u32));
				v24 = v23;
				v25 = and_r(v1, v24);
				v27 = lda_u32(add64(a1, splat64(32u64 as u64)), v25);
				v29 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
				v30 = v29;
				v31 = and_r(v1, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u32(add64(a1, splat64(28u64 as u64)), v31);
					v41 = add_r(mul_r(v39, splat(8u32 as u32)), v22);
					v43 = lda_u32(add64(a0, splat64(324u64 as u64)), v31);
					v49 = lda_u32(add64(a0, cat_w(add_r(add_r(v43, mul_r(splat(128u32 as u32), v41)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v31);
					v51 = bsl_r(v31, cne_r(v49, splat(0u32 as u32)), v29);
					v54 = v51;
					break 'b6;
				} else {
					v54 = v29;
					break 'b6;
				}
			}
			v55 = v54;
			v56 = bic_r(v1, v55);
			v57 = bsl_r(v56, splat(4294967295u32 as u32), v22);
			v36 = v57;
			break 'b5;
		} else {
			v34 = i28f469c7d0362712(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, v15, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `wv_lost`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia67d85df26110645(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v20: u32;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v13.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((v20 as i32)) < (0i64 as i32));
		if v22 {
			v24 = i6925c4e3e2879faa(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
			v25 = ceq_r(v24, splat(4294967295u32 as u32));
			v28 = v25;
			break 'b3;
		} else {
			v28 = splat(if v22 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v28;
}

/// `square_map`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia681036e5752cafd(cx: Cx) {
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
	i9863b814aced7d66(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `text_ascii`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6969a518530c7e2(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: u32;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v24: R<1>;
	let mut v47: R<1>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v6 = 0u32;
	v10 = add_r(a1, splat(a3 as u32));
	v12 = clt_r(v10, splat(a2 as u32));
	v13 = bic_r(v0, v12);
	v14 = bsl_r(v13, splat(a2 as u32), v10);
	(v16, v17, v18, v19) = (v0, a1, splat(v6 as u32), v5);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v14);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v35 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v17), 1);
					v38 = cge_r(v35, splat(128u32 as u32));
					v39 = and_r(v29, v38);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v18);
					v41 = orr_r(v19, v39);
					v42 = bic_r(v29, v41);
					v43 = any(&v42);
					if v43 {
						v47 = bsl_r(v42, add_r(v17, splat(1u32 as u32)), v17);
						(v16, v17, v18, v19) = (v42, v47, v40, v41);
						continue 'l1;
					} else {
						(v22, v23) = (v41, v40);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v0, v22);
		return bsl_r(v24, v14, v23);
	}
}

/// `drop_parts_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6cc6bf53fc8b823(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
									v167 = i0df720facd71704d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i265dbbd3c943dfba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `merge_encwords_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6ec786016f173cc(cx: Cx) {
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
	i9ebad256f426eae0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_source_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6f729cc9bce2e39(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v37: u32;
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
	let mut v154: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<1>;
	v7 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v7, v58);
		v60 = bic_r(v7, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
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
									v154 = mul_r(v85, v153);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(v154, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v158 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v137, 176);
									v161 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v137, v154), 4);
									v162 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v137, v158, v161);
									v164 = lda_u32(add64(v162, splat64(320u64 as u64)), v137);
									v165 = bsl_r(v137, v164, v87);
									v168 = v165;
									break 'b23;
								} else {
									v168 = v87;
									break 'b23;
								}
							}
							v169 = bsl_r(v150, splat(0u32 as u32), v168);
							v170 = (l64(v106)[first(&v96)] as u64);
							v171 = (words1(v169)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v170, a3, v171);
							v173 = bic_r(v96, v59);
							v174 = any(&v173);
							if v174 {
								v177 = bsl_r(v173, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v173, v177, v135, v169);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i7ddb66b3a2c6dcbd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

