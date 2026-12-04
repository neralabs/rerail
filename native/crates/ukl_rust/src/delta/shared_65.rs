//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_pass_scan`'s chunk of every lane.
pub(super) unsafe fn i9b1561aa8c5403e7(cx: Cx) {
	let mut v15: R<2>;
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
	let mut v49: R<2>;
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
	let mut v98: R<2>;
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
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v131: u64;
	let mut v136: u32;
	let mut v137: bool;
	let mut v151: R<2>;
	let mut v148: u32;
	let mut v149: bool;
	let mut v142: u32;
	let mut v143: bool;
	let mut v152: bool;
	let mut v160: R<2>;
	let mut v156: u32;
	let mut v158: R<2>;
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
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: u32;
	let mut v168: u32;
	let mut v162: i32;
	let mut v164: R<2>;
	let mut v198: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v210: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: u32;
	let mut v305: R<4>;
	let mut v307: R<4>;
	let mut v308: R<4>;
	let mut v309: R<2>;
	let mut v310: R<4>;
	let mut v314: R<4>;
	let mut v317: R<4>;
	let mut v320: R<4>;
	let mut v322: R<4>;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: R<2>;
	let mut v328: u64;
	let mut v329: R<2>;
	let mut v330: u32;
	let mut v333: u64;
	let mut v334: R<2>;
	let mut v335: u32;
	let mut v337: u64;
	let mut v338: R<4>;
	let mut v339: R<4>;
	let mut v340: i64;
	let mut v344: R<2>;
	let mut v303: bool;
	let mut v233: u32;
	let mut v240: u32;
	let mut v241: R<2>;
	let mut v235: u32;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v292: u32;
	let mut v251: R<4>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v351: R<4>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v359: R<2>;
	let mut v373: u32;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v293: u32;
	let mut v257: bool;
	let mut v364: R<2>;
	let mut v391: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v259: R<2>;
	let mut v367: u32;
	let mut v397: bool;
	let mut v272: R<4>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v260: R<2>;
	let mut v261: u32;
	let mut v400: R<2>;
	let mut v393: R<2>;
	let mut v394: bool;
	let mut v287: R<2>;
	let mut v403: R<2>;
	let mut v404: u32;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v772: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v450: R<2>;
	let mut v454: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v751: u32;
	let mut v764: R<4>;
	let mut v767: R<4>;
	let mut v768: R<2>;
	let mut v770: bool;
	let mut v773: R<2>;
	let mut v774: u64;
	let mut v836: bool;
	let mut v463: R<2>;
	let mut v464: R<4>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: u32;
	let mut v780: R<2>;
	let mut v794: R<2>;
	let mut v782: u32;
	let mut v787: u32;
	let mut v788: u64;
	let mut v789: R<2>;
	let mut v790: u32;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: bool;
	let mut v470: R<4>;
	let mut v795: u32;
	let mut v803: u64;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v811: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: bool;
	let mut v474: R<2>;
	let mut v475: u32;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v540: R<4>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v822: R<2>;
	let mut v846: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v491: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v500: R<2>;
	let mut v501: R<4>;
	let mut v504: R<4>;
	let mut v505: R<2>;
	let mut v506: u32;
	let mut v508: R<4>;
	let mut v543: R<2>;
	let mut v544: u32;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v535: R<4>;
	let mut v536: R<4>;
	let mut v825: u32;
	let mut v853: u32;
	let mut v854: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v860: R<4>;
	let mut v861: u32;
	let mut v864: u64;
	let mut v865: u32;
	let mut v871: R<2>;
	let mut v872: bool;
	let mut v513: u32;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v565: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: bool;
	let mut v714: R<2>;
	let mut v718: R<2>;
	let mut v720: R<4>;
	let mut v721: R<4>;
	let mut v723: u64;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v731: R<2>;
	let mut v876: R<2>;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v878: u32;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v883: R<2>;
	let mut v885: R<2>;
	let mut v904: R<2>;
	let mut v574: u32;
	let mut v584: R<4>;
	let mut v585: R<2>;
	let mut v732: R<4>;
	let mut v734: u64;
	let mut v735: R<4>;
	let mut v736: R<4>;
	let mut v737: R<2>;
	let mut v738: u32;
	let mut v739: R<2>;
	let mut v890: R<2>;
	let mut v891: bool;
	let mut v743: u32;
	let mut v894: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v599: R<2>;
	let mut v601: R<2>;
	let mut v603: R<2>;
	let mut v604: bool;
	let mut v897: u32;
	let mut v617: R<2>;
	let mut v618: u32;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v634: R<2>;
	let mut v639: R<2>;
	let mut v640: R<4>;
	let mut v641: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v649: R<4>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v692: u32;
	let mut v667: R<4>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v676: R<4>;
	let mut v680: u32;
	let mut v656: u32;
	let mut v613: R<4>;
	let mut v614: R<4>;
	let mut v683: u32;
	let mut v684: u32;
	let mut v687: u64;
	let mut v688: u32;
	let mut v690: u32;
	let mut v703: u32;
	'b5: {
		v15 = R([vdupq_n_u32(u32::MAX); 2]);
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
		v49 = R([vdupq_n_u32(0); 2]);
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v15, v16, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42);
	v103 = (cx.fp as u64 + 59904);
	{ let f = [(v103 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v101 as u64) as *mut u8, 176); }
	{ let f = [(v101 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v100 as u64) as *mut u8, 176); }
	v106 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v15, v21, v19, v97);
	if ((v106 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v110 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v15, v21, v19, v106);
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
						v162 = (words2(and_r(v160, splat(1)))[first(&v128)] as i32);
						v164 = bsl_r(v128, splat(if ((v162 != 0)) { u32::MAX } else { 0 }), splat(if v137 { u32::MAX } else { 0 }));
						v151 = v164;
						break 'b17;
					}
				}
				'b26: {
					v152 = (words2(v151)[first(&v128)] != 0);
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
			v174 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v15, v100, v173);
			v175 = (cx.fp as u64 + 43008);
			{ let f = [(v100 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v175 as u64) as *mut u8, 176); }
			v177 = (((v117 as u64)) as *const u64).read_unaligned();
			v179 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(49664), ..cx }, v15, v175, ((v177 as u32)));
			v181 = (((v114.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v182 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v15, v100, v181);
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
							v233 = { let v = words2(v227); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
							(v240, v241) = (v233, v195);
							break 'b41;
						} else {
							'b48: {
								v235 = { let v = words2(v227); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v237 = ceq_r(v228, splat(0u32 as u32));
								v238 = any(&v237);
								if v238 {
									{ let i = words2(v229); stj_u32(v237, splat(v235 as u32), |j| ((0u64.wrapping_add((v50 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b48;
								} else {
									break 'b48;
								}
							}
							v251 = fla(cx.fp as u64 + 45056, 4);
							{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 45056)) as *mut u32).add(4 * r), v.0[r]); } }
							(v254, v255, v256) = (v15, v228, v195);
							'l52: loop {
								'b64: {
									v257 = any(&v254);
									if v257 {
										v265 = clt_r(v255, splat(v230 as u32));
										v266 = and_r(v254, v265);
										v267 = any(&v266);
										if v267 {
											v272 = add64(splat64(v50 as u64), mul64(cat_w(v255, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v273 = ld_u32((0u64.wrapping_add((v50 as u64))) as *const u8, ix_on(v266, v255), 4);
											v274 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(4 * r))));
											v276 = clt_r(v273, v274);
											v277 = and_r(v266, v276);
											v278 = bic_r(v266, v276);
											v279 = ld_u32(base_on(&v277, 0u64.wrapping_add((v50 as u64))), ix_on(v277, v255), 4);
											v280 = bsl_r(v277, v279, v256);
											v281 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(4 * r))));
											v282 = bsl_r(v278, v281, v280);
											{ let i = words2(iota(0)); stj_u32(v266, v282, |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
								v260 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(4 * r))));
								v261 = { let v = words2(v260); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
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
								{ let i = words2(iota(0)); stj_u32(v297, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 37376)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v307 = fla(cx.fp as u64 + 30720, 200);
								v308 = fla(cx.fp as u64 + 37120, 4);
								v309 = i44e6bd5ff5f70e9b(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v297, splat64(v100 as u64), v114, v117, splat(v196 as u32), v307, v308);
								v310 = fla(cx.fp as u64 + 37888, 136);
								zrob((cx.fp as u64 + 37888), &v297, 136);
								zro(at((cx.fp as u64 + 37888), iota(0), 136), &v297, 32);
								{ let i = words2(iota(0)); stj_u32(v297, splat(0u32 as u32), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v314 = fla(cx.fp as u64 + 37920, 136);
								zro(at((cx.fp as u64 + 37920), iota(0), 136), &v297, 32);
								{ let i = words2(iota(0)); stj_u32(v297, splat(0u32 as u32), |j| (((cx.fp as u64 + 37920)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v317 = fla(cx.fp as u64 + 37952, 136);
								zro(at((cx.fp as u64 + 37952), iota(0), 136), &v297, 64);
								{ let i = words2(iota(0)); stj_u64(v297, splat64(0u64 as u64), |j| (((cx.fp as u64 + 37952)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v320 = fla(cx.fp as u64 + 38016, 136);
								{ let i = words2(iota(0)); stj_u8(v297, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 38016)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v322 = fla(cx.fp as u64 + 38020, 136);
								{ let i = words2(iota(0)); stj_u32(v297, splat((0i64 as i32) as u32), |j| (((cx.fp as u64 + 38020)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v324 = v174.wrapping_add(328u64);
								v325 = (words2(v309)[first(&v297)] as u32);
								v326 = ic4008ce31d0edc27(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v297, v307, v310, splat(v325 as u32), v305);
								(((v324 as u64)) as *mut u32).write_unaligned((words2(v326)[last(&v297)] as u32));
								v328 = v174.wrapping_add(320u64);
								v329 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37376)) as *const u32).add(4 * r))));
								v330 = (((cx.fp as u64 + 37376).wrapping_add(first(&v297) as u64 * 4)) as *const u32).read_unaligned();
								(((v328 as u64)) as *mut u64).write_unaligned(((v330 as u64)));
								v333 = v174.wrapping_add(332u64);
								v334 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37120)) as *const u32).add(4 * r))));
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
									sta_u32(add64(v351, mul64(cat_w(v350, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v349, splat(0u32 as u32));
									v356 = bic_r(v349, v302);
									v357 = any(&v356);
									if v357 {
										v364 = bsl_r(v356, add_r(v350, splat(1u32 as u32)), v350);
										if v357 {
											v367 = (words2(v364)[first(&v356)] as u32);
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
																{ let i = words2(iota(0)); stj_u32(v359, splat(0u32 as u32), |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																if v391 {
																	(v474, v475, v476, v477) = (v463, 1u32, v406, v407);
																	'l106: loop {
																		v478 = { let v = words2(v474); let l = words2(splat(v475 as u32)); let b = bits(&v359); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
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
															v497 = { let v = words2(v496); let l = words2(splat(7u32 as u32)); let b = bits(&v359); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
															v498 = bsl_r(v359, v497, v409);
															{ let i = words2(iota(0)); stj_u32(v359, v498, |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v500 = bsl_r(v359, v493, v410);
															v501 = fla(cx.fp as u64 + 44800, 8);
															{ let i = words2(iota(0)); stj_u32(v359, sub_r(v500, v463), |j| (((cx.fp as u64 + 44800)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v504 = fla(cx.fp as u64 + 44804, 8);
															v505 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(4 * r))));
															v506 = (((cx.fp as u64 + 45056).wrapping_add(first(&v359) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words2(iota(0)); stj_u32(v359, splat(v506 as u32), |j| (((cx.fp as u64 + 44804)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
																			v547 = { let v = words2(v543); let l = words2(splat(v544 as u32)); let b = bits(&v359); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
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
																	{ let i = words2(iota(0)); stj_u32(v359, v565, |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	v568 = ceq_r(v465, splat(7u32 as u32));
																	v569 = and_r(v359, v568);
																	v570 = any(&v569);
																	if v570 {
																		v584 = add64(splat64(v50 as u64), mul64(cat_w(v466, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																		v585 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(4 * r))));
																		{ let i = words2(v466); stj_u32(v569, v585, |j| ((0u64.wrapping_add((v50 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
																					v621 = { let v = words2(v617); let l = words2(splat(v618 as u32)); let b = bits(&v359); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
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
																		v643 = { let v = words2(v641); let l = words2(and_r(v466, splat(7u32 as u32))); let b = bits(&v359); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																		v644 = bsl_r(v359, v643, v418);
																		v645 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(4 * r))));
																		{ let i = words2(iota(0)); stj_u32(v359, sub_r(add_r(v644, v645), v463), |j| (((cx.fp as u64 + 44800)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v649 = fla(cx.fp as u64 + 44804, 8);
																		v650 = { let v = words2(v639); let l = words2(splat(7u32 as u32)); let b = bits(&v359); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																		v651 = bsl_r(v359, v650, v419);
																		{ let i = words2(iota(0)); stj_u32(v359, v651, |j| (((cx.fp as u64 + 44804)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
																		v672 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(4 * r))));
																		{ let i = words2(iota(0)); stj_u32(v359, sub_r(add_r(v671, v672), v463), |j| (((cx.fp as u64 + 44800)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v676 = fla(cx.fp as u64 + 44804, 8);
																		v680 = (((v50.wrapping_add((((v467 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		{ let i = words2(iota(0)); stj_u32(v359, splat(v680 as u32), |j| (((cx.fp as u64 + 44804)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
															v720 = add64(splat64(v174 as u64), cat_w(v718, R([vdupq_n_u32(0); 2])));
															v721 = fla(cx.fp as u64 + 30720, 32);
															v723 = ((v404 as u64)).wrapping_mul(4u64);
															v725 = ld_u32(((cx.fp as u64 + 30720).wrapping_add((v723 as u64))) as *const u8, iota(0), 32);
															v726 = ld_u32(((cx.fp as u64 + 32768)) as *const u8, iota(0), 8);
															{ let i = words2(v718); stj_u32(v423, add_r(v725, v726), |j| ((0u64.wrapping_add((v174 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
													{ let i = words2(iota(0)); stj_u32(v359, add_r(v739, splat(v738 as u32)), |j| (((cx.fp as u64 + 30720).wrapping_add((v734 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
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
													v767 = add64(v764, mul64(cat_w(v759, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v768 = lda_u32(v767, v758);
													v770 = (words2(ceq_r(v768, splat(0u32 as u32)))[first(&v758)] != 0);
													if v770 {
														v780 = bsl_r(v758, splat(0u32 as u32), v760);
														v794 = v780;
														break 'b95;
													} else {
														v782 = (words2(v759)[first(&v758)] as u32);
														v787 = (((base_on(&v758, (v114.wrapping_add((((4u32.wrapping_add(v782) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
														v788 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v758, v100, v787);
														v789 = lda_u32(v767, v758);
														v790 = (words2(v789)[first(&v758)] as u32);
														v791 = iaef0e73fc654889b(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v758, splat64(v788 as u64), v790);
														v792 = bsl_r(v758, v791, v760);
														v794 = v792;
														break 'b95;
													}
												}
												v795 = (words2(v759)[first(&v758)] as u32);
												if any(&v758) { (((v51.wrapping_add((((v795 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned((words2(v794)[last(&v758)] as u32)); }
												v803 = v174.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v795)) as u64)));
												v805 = ceq_r(v794, splat(4294967295u32 as u32));
												v806 = and_r(v758, v805);
												v807 = bic_r(v758, v805);
												v808 = bsl_r(v806, splat(4294967295u32 as u32), v761);
												v809 = lda_u32(v767, v807);
												v811 = bsl_r(v807, add_r(v794, v809), v808);
												if any(&v758) { (((v803 as u64)) as *mut u32).write_unaligned((words2(v811)[last(&v758)] as u32)); }
												v813 = bsl_r(v806, splat(0u32 as u32), v762);
												v814 = lda_u32(v767, v807);
												v815 = bsl_r(v807, v814, v813);
												v817 = bsl_r(v758, add_r(v763, v815), v763);
												v818 = bic_r(v758, v302);
												v819 = any(&v818);
												if v819 {
													v822 = bsl_r(v818, add_r(v759, splat(1u32 as u32)), v759);
													if v819 {
														v825 = (words2(v822)[first(&v818)] as u32);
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
									if any(&v773) { (((v774 as u64)) as *mut u64).write_unaligned((l64(cat_w(v772, R([vdupq_n_u32(0); 2])))[last(&v773)] as u64)); }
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
														v860 = add64(splat64(v174 as u64), cat_w(v858, R([vdupq_n_u32(0); 2])));
														v861 = (words2(v848)[first(&v846)] as u32);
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
													{ let i = words2(v858); stj_u32(v846, v887, |j| ((0u64.wrapping_add((v174 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v890 = bic_r(v846, v302);
													v891 = any(&v890);
													if v891 {
														v894 = bsl_r(v890, add_r(v848, splat(1u32 as u32)), v848);
														if v891 {
															v897 = (words2(v894)[first(&v890)] as u32);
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

/// `wave_gate_lowest_items_n`, called.
pub(super) unsafe fn i9b365b0ba5040b82(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: u32;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: u32;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	'b5: {
		v4 = k;
		v16 = 0u32;
		v17 = (l64(a0)[first(&v4)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = (l64(a3)[first(&v4)] as u64);
		v23 = eq64(a3, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v30 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, splat(v29 as u32));
				v32 = lda_u32(add64(v30, splat64(352u64 as u64)), v4);
				v33 = cne_r(v32, splat(0u32 as u32));
				v34 = v33;
				v35 = and_r(v4, v34);
				v37 = lda_u32(add64(v30, splat64(356u64 as u64)), v35);
				v39 = and_r(v33, ceq_r(v37, splat(0u32 as u32)));
				v40 = v39;
				v41 = and_r(v4, v40);
				v43 = lda_u32(add64(v30, splat64(364u64 as u64)), v41);
				v45 = and_r(v39, ceq_r(v43, splat(1u32 as u32)));
				v47 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v48 = (v47 == 4u32);
				if v48 {
					v56 = v45;
					break 'b6;
				} else {
					v56 = splat(if v48 { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			'b9: {
				v57 = v56;
				v58 = and_r(v4, v57);
				v59 = bic_r(v4, v57);
				v60 = any(&v58);
				if v60 {
					v63 = lda_u32(add64(v30, splat64(320u64 as u64)), v58);
					v66 = v63;
					break 'b9;
				} else {
					v66 = splat(v16 as u32);
					break 'b9;
				}
			}
			v67 = bsl_r(v59, splat(0u32 as u32), v66);
			v52 = v67;
			break 'b5;
		} else {
			v50 = ib8bd6781c9813a82(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v17, a1, a2, v21, a4, a5);
			v52 = splat(v50 as u32);
			break 'b5;
		}
	}
	return v52;
}

/// `house_hash_inner`, called.
pub(super) unsafe fn i9b5266a18fe210fc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v96: R<4>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v141: R<4>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<4>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v175: R<4>;
	let mut v177: R<4>;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v183: R<4>;
	let mut v185: R<4>;
	let mut v187: R<4>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v208: u32;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v215: R<2>;
	let mut v218: u32;
	let mut v223: u32;
	let mut v225: R<2>;
	let mut v230: R<4>;
	let mut v232: u64;
	let mut v234: R<2>;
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
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v70 = (cx.fp as u64 + 40448);
		{ let f = [(v70 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v68 as u64) as *mut u8, 176); }
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v67 as u64) as *mut u8, 176); }
		v73 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, a27);
		v75 = ceq_r(v73, splat(4294967295u32 as u32));
		v76 = and_r(v7, v75);
		v77 = bic_r(v7, v76);
		v78 = any(&v77);
		if v78 {
			'b7: {
				v82 = (words2(v73)[first(&v77)] as u32);
				v83 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v77, a5, a3, v82);
				v85 = lda_u32(add64(a3, splat64(12u64 as u64)), v77);
				v90 = bsl_w(v77, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v73, v85), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v92 = lda_u32(add64(a3, splat64(16u64 as u64)), v77);
				v96 = bsl_w(v77, add64(splat64(a2 as u64), cat_w(mul_r(v73, v92), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v102 = mul64(cat_w(mul_r(v73, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v104 = bsl_w(v77, add64(splat64(a4 as u64), v102), splat64(a4 as u64));
				v106 = bsl_w(v77, add64(splat64(a5 as u64), v102), splat64(a5 as u64));
				v109 = add_r(mul_r(sub_r(splat(a27 as u32), v83), splat(8u32 as u32)), a28);
				v110 = lda_u32(a3, v77);
				v115 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(0u32 as u32), v110), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v77);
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
				v145 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v138, v141, v144);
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
					v165 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v148, v109, splat(0u32 as u32));
					v167 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v67, (lo::<2, 4>(v165)));
					v168 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v148, v109, splat(1u32 as u32));
					v169 = lo::<2, 4>(v168);
					v170 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v148, v109, splat(2u32 as u32));
					v171 = lo::<2, 4>(v170);
					v172 = fla(cx.fp as u64 + 20992, 32);
					zrob((cx.fp as u64 + 20992), &v161, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(1779033703u32 as u32), |j| (((cx.fp as u64 + 20992)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v175 = fla(cx.fp as u64 + 20996, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(3144134277u32 as u32), |j| (((cx.fp as u64 + 20996)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v177 = fla(cx.fp as u64 + 21000, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(1013904242u32 as u32), |j| (((cx.fp as u64 + 21000)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v179 = fla(cx.fp as u64 + 21004, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(2773480762u32 as u32), |j| (((cx.fp as u64 + 21004)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v181 = fla(cx.fp as u64 + 21008, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(1359893119u32 as u32), |j| (((cx.fp as u64 + 21008)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v183 = fla(cx.fp as u64 + 21012, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(2600822924u32 as u32), |j| (((cx.fp as u64 + 21012)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v185 = fla(cx.fp as u64 + 21016, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(528734635u32 as u32), |j| (((cx.fp as u64 + 21016)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v187 = fla(cx.fp as u64 + 21020, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(1541459225u32 as u32), |j| (((cx.fp as u64 + 21020)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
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
									v208 = (words2(v195)[first(&v204)] as u32);
									i483c67b270f6ccc2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v204, v172, v167, v169, v171, v208);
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
						v200 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v67, v199);
						if v162 {
							v218 = 0u32;
							'l22: loop {
								'b26: {
									if v162 {
										v223 = 0u32;
										'l25: loop {
											v225 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v109));
											v230 = add64(v200, cat_w(add_r(add_r(v225, splat(4u32.wrapping_mul(v218) as u32)), splat(v223 as u32)), R([vdupq_n_u32(0); 2])));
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
		icb7b5731d5375f67(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v61, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `killed_above`, called.
pub(super) unsafe fn i9b61de9d23ac3ab2(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v62: R<2>;
	'b5: {
		v2 = k;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v18 = add64(a0, mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64)));
			v19 = ifc3c82953617171d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v18, a3);
			v21 = ceq_r(v19, R([vdupq_n_u32(0); 2]));
			v22 = and_r(v2, v21);
			v23 = bic_r(v2, v22);
			v24 = any(&v23);
			if v24 {
				(v32, v33, v34, v35) = (v23, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), v22);
				'l6: loop {
					'b11: {
						v36 = any(&v32);
						if v36 {
							v44 = clt_r(v33, a1);
							v45 = and_r(v32, v44);
							v46 = any(&v45);
							if v46 {
								v52 = ia18dbe080f13f699(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v45, add64(a0, mul64(cat_w(v33, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64))), v18, a2, a3);
								v53 = v52;
								v54 = and_r(v45, v53);
								v55 = bsl_r(v54, splat(if true { u32::MAX } else { 0 }), v34);
								v56 = orr_r(v35, v54);
								v57 = bic_r(v45, v56);
								v58 = any(&v57);
								if v58 {
									v62 = bsl_r(v57, add_r(v33, splat(1u32 as u32)), v33);
									(v32, v33, v34, v35) = (v57, v62, v55, v56);
									continue 'l6;
								} else {
									(v38, v39) = (v56, v55);
									break 'b11;
								}
							} else {
								(v38, v39) = (v35, v34);
								break 'b11;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b11;
						}
					}
					v40 = bic_r(v23, v38);
					v41 = bsl_r(v40, splat(if false { u32::MAX } else { 0 }), v39);
					v28 = v41;
					break 'b5;
				}
			} else {
				v28 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v26 = ia43d4b4c5f8a7977(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, a1, a2, a3);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `semi_key`, called.
pub(super) unsafe fn i9b6ee1ab223fc948(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	'b3: {
		v2 = k;
		v11 = i324a68f33ba30157(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v2, a0, a1, a2, true, a3, a4);
		v12 = v11;
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = i324a68f33ba30157(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v14, a0, a1, a2, false, a3, a4);
			v18 = v17;
			v19 = bic_r(v14, v18);
			v21 = bsl_r(v14, bsl_r(v19, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
			v24 = v21;
			break 'b3;
		} else {
			v24 = splat((1i64 as i32) as u32);
			break 'b3;
		}
	}
	return v24;
}

/// `text_byte`, called.
pub(super) unsafe fn i9b6fde6d183dd00c(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v2: R<2>;
	let mut v9: i32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: i32;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v66: R<2>;
	'b5: {
		v0 = k;
		v2 = R([vdupq_n_u32(0); 2]);
		v9 = 0i32;
		v15 = (l64(a0)[first(&v0)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = add64(a0, splat64(36u64 as u64));
				v22 = lda_u32(v21, v0);
				v23 = add64(a0, splat64(32u64 as u64));
				v24 = lda_u32(v23, v0);
				v26 = ceq_r(v22, v24);
				v27 = and_r(v0, v26);
				v28 = any(&v27);
				if v28 {
					v34 = add64(a0, splat64(24u64 as u64));
					v36 = ifdf8edc913ba02d7(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v27, a0, v34, add64(a0, splat64(28u64 as u64)));
					sta_u32(v23, v27, v36);
					sta_u32(v21, v27, splat(0u32 as u32));
					v39 = lda_u32(v23, v27);
					v41 = ceq_r(v39, splat(0u32 as u32));
					v42 = and_r(v27, v41);
					v43 = bic_r(v27, v42);
					v44 = lda_u32(v23, v43);
					v46 = ceq_r(v44, splat(4294967295u32 as u32));
					v47 = and_r(v43, v46);
					v48 = bsl_r(v47, splat((-2i64 as i32) as u32), splat((-1i64 as i32) as u32));
					v49 = orr_r(v42, v47);
					(v52, v53) = (v49, v48);
					break 'b6;
				} else {
					(v52, v53) = (v2, splat(v9 as u32));
					break 'b6;
				}
			}
			v54 = bic_r(v0, v52);
			v55 = any(&v54);
			if v55 {
				v58 = lda_u32(add64(a0, splat64(28u64 as u64)), v54);
				v59 = lda_u32(v21, v54);
				sta_u32(v21, v54, add_r(v59, splat(1u32 as u32)));
				v66 = bsl_r(v54, and_r(R(core::array::from_fn(|r| vshlq_u32(v58.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v59).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), v53);
				v32 = v66;
				break 'b5;
			} else {
				v32 = v53;
				break 'b5;
			}
		} else {
			v30 = i344064bf6dedf0fd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15);
			v32 = splat(v30 as u32);
			break 'b5;
		}
	}
	return v32;
}

/// `row_is`, called.
pub(super) unsafe fn i9ba2a36c9ea7802c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v26: R<2>;
	let mut v47: R<2>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v12 = false;
	v14 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v16 = (((v14.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	(v18, v19, v20, v21) = (v3, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v30 = clt_r(v19, splat(v16 as u32));
				v31 = and_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i981c8ff89e08eace(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v31, a1, a2, v19);
					v36 = i5c355b2ceb0541f1(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v31, a0, a3, v19);
					v38 = ne64(v35, v36);
					v39 = and_r(v31, v38);
					v40 = bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v20);
					v41 = orr_r(v21, v39);
					v42 = bic_r(v31, v41);
					v43 = any(&v42);
					if v43 {
						v47 = bsl_r(v42, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20, v21) = (v42, v47, v40, v41);
						continue 'l1;
					} else {
						(v24, v25) = (v41, v40);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v3, v24);
		return bsl_r(v26, splat(if true { u32::MAX } else { 0 }), v25);
	}
}

/// `consolidate_rowsout_inner`, called.
pub(super) unsafe fn i9bb1e520c4267643(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<2>;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v110: R<2>;
	let mut v106: u32;
	let mut v108: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v111: R<2>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v119: R<4>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v133: R<4>;
	let mut v137: R<4>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<4>;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: u64;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<4>;
	let mut v168: R<4>;
	let mut v173: R<4>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v185: R<4>;
	let mut v186: bool;
	let mut v189: R<4>;
	let mut v193: u64;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v200: R<4>;
	let mut v204: u64;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v211: R<4>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v220: R<4>;
	let mut v221: u64;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v244: R<4>;
	let mut v248: u64;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v234: R<2>;
	let mut v236: R<4>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v270: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v273: R<4>;
	let mut v274: u64;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v286: R<4>;
	let mut v290: u64;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64 + 7936);
	v55 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64 + 105984);
	{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v55 as u64) as *mut u8, 176); }
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v54 as u64) as *mut u8, 176); }
	v60 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v6, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v94 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v95 = (v94 != 0u32);
					if v95 {
						v110 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v106 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v108 = bsl_r(v90, splat(if ((v106 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
						v110 = v108;
						break 'b8;
					}
				}
				v111 = bsl_r(v90, v110, v88);
				v98 = v111;
				break 'b7;
			} else {
				v98 = v88;
				break 'b7;
			}
		}
		v99 = v98;
		v100 = and_r(v6, v99);
		v101 = bic_r(v6, v100);
		v102 = any(&v101);
		if v102 {
			'b13: {
				v113 = fla(cx.fp as u64 + 19968, 208);
				v114 = fla(cx.fp as u64 + 26624, 208);
				ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v68, v71, true);
				v116 = fla(cx.fp as u64 + 108544, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 108544), &v101, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v101, 208);
				v119 = fla(cx.fp as u64 + 33280, 64);
				v120 = v68.wrapping_add(4u64);
				v121 = (((v120 as u64)) as *const u32).read_unaligned();
				v122 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v121);
				v123 = fla(cx.fp as u64 + 20172, 208);
				v124 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v125 = fla(cx.fp as u64 + 35328, 64);
				v127 = splat(if ((v122 == v122)) { u32::MAX } else { 0 });
				v128 = bic_r(v101, v127);
				v129 = any(&v128);
				if v129 {
					ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, splat64(v122 as u64), v124);
					v133 = fla(cx.fp as u64 + 92160, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 92160), &v101, 64);
					break 'b13;
				} else {
					ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v122, v124);
					v137 = fla(cx.fp as u64 + 92160, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 92160), &v101, 64);
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v101, 64);
				v141 = (((v120 as u64)) as *const u32).read_unaligned();
				v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v141);
				v143 = fla(cx.fp as u64 + 37632, 104);
				v145 = (((v68.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v146 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v145);
				v147 = fla(cx.fp as u64 + 89088, 64);
				cpyb((cx.fp as u64 + 89088), (cx.fp as u64 + 33280), &v101, 64);
				v149 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
				v151 = lda_u32(add64(v149, splat64(4u64 as u64)), v101);
				v152 = fla(cx.fp as u64 + 40960, 104);
				v154 = splat(if ((v146 == v146)) { u32::MAX } else { 0 });
				v155 = bic_r(v101, v154);
				v156 = (l64(v113)[first(&v101)] as u64);
				v158 = eq64(v113, splat64(v156 as u64));
				v159 = bic_r(v101, v158);
				v160 = orr_r(v155, v159);
				v161 = any(&v160);
				if v161 {
					i6f1a1859c848851d(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, splat64(v146 as u64), v113, v151);
					v164 = fla(cx.fp as u64 + 114688, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 114688), &v101, 104);
					break 'b16;
				} else {
					i06ae8b7b2a5408dd(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v146, v156, v151);
					v168 = fla(cx.fp as u64 + 114688, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 114688), &v101, 104);
					break 'b16;
				}
			}
			'b19: {
				cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v101, 104);
				cpyb((cx.fp as u64 + 89088), (cx.fp as u64 + 33280), &v101, 64);
				v173 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
				v175 = lda_u32(add64(v173, splat64(0u64 as u64)), v101);
				v177 = clt_r(v82, v175);
				v178 = and_r(v101, v177);
				v179 = any(&v178);
				if v179 {
					i8f2d79e11c5448bf(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v178, v113, v119, v82);
					i3dc3212fafba4a74(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v178, v113, v119, v82);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v185 = fla(cx.fp as u64 + 44288, 216);
				v186 = any(&v159);
				if v186 {
					i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v113);
					v189 = fla(cx.fp as u64 + 104448, 216);
					cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 104448), &v101, 216);
					break 'b22;
				} else {
					i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v156);
					v193 = (cx.fp as u64 + 104448);
					cpy(at((cx.fp as u64 + 44288), iota(0), 216), [(v193 as u64); 8], &v101, 216);
					break 'b22;
				}
			}
			'b25: {
				v196 = ld_u32(((cx.fp as u64 + 44288)) as *const u8, iota(0), 216);
				v197 = fla(cx.fp as u64 + 51200, 216);
				if v186 {
					i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v113);
					v200 = fla(cx.fp as u64 + 104448, 216);
					cpyb((cx.fp as u64 + 51200), (cx.fp as u64 + 104448), &v101, 216);
					break 'b25;
				} else {
					i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v156);
					v204 = (cx.fp as u64 + 104448);
					cpy(at((cx.fp as u64 + 51200), iota(0), 216), [(v204 as u64); 8], &v101, 216);
					break 'b25;
				}
			}
			'b30: {
				v208 = ld_u32(((cx.fp as u64 + 51200).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v209 = add_r(v196, v208);
				cpyb((cx.fp as u64 + 89088), (cx.fp as u64 + 33280), &v101, 64);
				v211 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
				v213 = lda_u32(add64(v211, splat64(4u64 as u64)), v101);
				v216 = clt_r(v82, mul_r(v209, v213));
				v217 = and_r(v101, v216);
				v218 = any(&v217);
				if v218 {
					'b31: {
						v220 = fla(cx.fp as u64 + 58112, 472);
						v221 = (l64(v113)[first(&v217)] as u64);
						v223 = eq64(v113, splat64(v221 as u64));
						v224 = bic_r(v217, v223);
						v226 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
						v227 = bic_r(v217, v226);
						v228 = orr_r(v224, v227);
						v229 = any(&v228);
						if v229 {
							i9cbbdd235a09c338(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v217, v113, splat64(v142 as u64));
							v244 = fla(cx.fp as u64 + 125952, 472);
							cpyb((cx.fp as u64 + 58112), (cx.fp as u64 + 125952), &v217, 472);
							break 'b31;
						} else {
							i63804ae9a36c95cb(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v217, v221, v142);
							v248 = (cx.fp as u64 + 125952);
							cpy(at((cx.fp as u64 + 58112), iota(0), 472), [(v248 as u64); 8], &v217, 472);
							break 'b31;
						}
					}
					ic77f48bf0da70aa9(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v217, splat64(v142 as u64), v143, v220, v82);
					break 'b30;
				} else {
					break 'b30;
				}
			}
			v232 = fla(cx.fp as u64 + 20152, 208);
			v233 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 208);
			v234 = i7df0cbc09f811e47(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v233);
			cpyb((cx.fp as u64 + 89088), (cx.fp as u64 + 33280), &v101, 64);
			v236 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
			v238 = lda_u32(add64(v236, splat64(4u64 as u64)), v101);
			v241 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v238, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v253, v254) = (v101, splat(1u32 as u32));
			'l32: loop {
				'b37: {
					v255 = any(&v253);
					if v255 {
						v264 = clt_r(v254, v241);
						v265 = and_r(v253, v264);
						v266 = any(&v265);
						if v266 {
							v270 = bsl_r(v265, mul_r(v254, splat(2u32 as u32)), v254);
							(v253, v254) = (v265, v270);
							continue 'l32;
						} else {
							break 'b37;
						}
					} else {
						break 'b37;
					}
				}
				v259 = clt_r(v82, mul_r(v234, v254));
				v260 = and_r(v101, v259);
				v261 = any(&v260);
				if v261 {
					'b42: {
						v273 = fla(cx.fp as u64 + 73216, 472);
						v274 = (l64(v113)[first(&v260)] as u64);
						v276 = eq64(v113, splat64(v274 as u64));
						v277 = bic_r(v260, v276);
						v279 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
						v280 = bic_r(v260, v279);
						v281 = orr_r(v277, v280);
						v282 = any(&v281);
						if v282 {
							i9cbbdd235a09c338(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v260, v113, splat64(v142 as u64));
							v286 = fla(cx.fp as u64 + 125952, 472);
							cpyb((cx.fp as u64 + 73216), (cx.fp as u64 + 125952), &v260, 472);
							break 'b42;
						} else {
							i63804ae9a36c95cb(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v260, v274, v142);
							v290 = (cx.fp as u64 + 125952);
							cpy(at((cx.fp as u64 + 73216), iota(0), 472), [(v290 as u64); 8], &v260, 472);
							break 'b42;
						}
					}
					ic2b834cd4ae07f41(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v260, v113, splat64(v142 as u64), v273, v82);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	}
}

/// `sk_remove_rows`, called.
pub(super) unsafe fn i9bbe086586e3f11c(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v22: u32;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v29: bool;
	let mut v33: u32;
	v1 = k;
	v12 = (l64(a1)[first(&v1)] as u64);
	v14 = eq64(a1, splat64(v12 as u64));
	v15 = bic_r(v1, v14);
	v16 = any(&v15);
	if v16 {
		if ((a6 < a7)) {
			v22 = a6;
			'l5: loop {
				v24 = i1873844df6cacb3c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, splat64(a3 as u64), splat(a4.wrapping_add(40u32) as u32), splat(v22 as u32), splat(1u32 as u32));
				v27 = i1d4b877d2f22e132(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a1, splat(a2 as u32), (lo::<2, 4>(v24)), splat(a5 as u32));
				i930a3cf9add95bf9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v27, 1u64);
				v29 = any(&v1);
				if v29 {
					v33 = v22.wrapping_add(1u32);
					if v29 {
						if ((v33 < a7)) {
							v22 = v33;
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
		ic4fd804b2847182f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, v12, a2, a3, a4, a5, a6, a7);
		return ;
	}
}

/// `semi_change_header`'s chunk of every lane.
pub(super) unsafe fn i9bceb73527574df9(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i6133db56c08ecc8d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `kept_of`, called.
pub(super) unsafe fn i9c23b099692ce684(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<4>, a5: i32, a6: u64, a7: u32, a8: u64, a9: u32, a10: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v22: u32;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v36: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v55: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v61: u32;
	let mut v66: R<2>;
	let mut v68: u64;
	let mut v69: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v96: R<2>;
	let mut v103: R<2>;
	let mut v82: u32;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = fla(cx.fp as u64 + 8192, 352);
	v24 = fla(cx.fp as u64 + 19456, 352);
	i4ed09a5e4418fb86(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v22, a2, a4);
	v26 = fla(cx.fp as u64 + 61440, 352);
	cpyb((cx.fp as u64 + 19456), (cx.fp as u64 + 61440), &v2, 352);
	cpyb((cx.fp as u64 + 8192), (cx.fp as u64 + 19456), &v2, 352);
	v29 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v23);
	(v31, v32, v33) = (v2, v29, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v34 = any(&v31);
			if v34 {
				v39 = cne_r(v32, splat(4294967295u32 as u32));
				v40 = and_r(v31, v39);
				v41 = any(&v40);
				if v41 {
					'b11: {
						v44 = ib1ba133f341c01bf(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v40, a0, a1, v32);
						v46 = ceq_r(v44, R([vdupq_n_u32(0); 2]));
						v47 = and_r(v40, v46);
						v48 = bic_r(v40, v47);
						v49 = any(&v48);
						if v49 {
							'b14: {
								if ((a6 != 0u64)) {
									'b19: {
										if v49 {
											if ((0u32 < a3)) {
												v61 = 0u32;
												'l22: loop {
													v62 = add_r(splat(a7 as u32), v33);
													v63 = ifef6999b6163784d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v48, a0, v22, v32, v61);
													i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v48, splat64(a6 as u64), v62, splat(v61 as u32), v63);
													if v49 {
														v82 = v61.wrapping_add(1u32);
														if v49 {
															if ((v82 < a3)) {
																v61 = v82;
																continue 'l22;
															} else {
																break 'b19;
															}
														} else {
															break 'b19;
														}
													} else {
														break 'b19;
													}
												}
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v66 = add_r(splat(a7 as u32), v33);
									v68 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v69 = mul_r(splat(4u32 as u32), v66);
									{ let i = words2(v69); stj_u32(v48, splat(a5 as u32), |j| ((0u64.wrapping_add((v68 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v48, splat64(a6 as u64), v66, splat(a5 as u32));
									break 'b14;
								} else {
									break 'b14;
								}
							}
							'b25: {
								if ((a8 != 0u64)) {
									if ((((a5 as u32)) == a10)) {
										v96 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(a9 as u32), v33)));
										{ let i = words2(v96); stj_u64(v48, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b25;
									} else {
										break 'b25;
									}
								} else {
									break 'b25;
								}
							}
							v103 = bsl_r(v48, add_r(v33, splat(1u32 as u32)), v33);
							v55 = v103;
							break 'b11;
						} else {
							v55 = v33;
							break 'b11;
						}
					}
					if v41 {
						v105 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v40, v23);
						v106 = bsl_r(v40, v105, v32);
						(v31, v32, v33) = (v40, v106, v55);
						continue 'l1;
					} else {
						v36 = v55;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		return v36;
	}
}

/// `src_rank`, called.
pub(super) unsafe fn i9c2cc3724ae18a52(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v24: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	v1 = k;
	v7 = 0u32;
	v11 = and_r(a2, splat(((!63u32)) as u32));
	v12 = add_r(v11, splat(64u32 as u32));
	v14 = clt_r(v12, a1);
	v15 = bic_r(v1, v14);
	v16 = bsl_r(v15, a1, v12);
	(v18, v19, v20, v21) = (v1, v11, splat(v7 as u32), v11);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v27 = clt_r(v19, v16);
				v28 = and_r(v18, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v19, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = i451dc0b07a5fbda4(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v34, a0, v19, a2);
							v39 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v38.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v40 = ceq_r(v38, splat((0i64 as i32) as u32));
							v44 = bsl_r(v34, orr_r(v39, and_r(v40, clt_r(v19, a2))), v32);
							v47 = v44;
							break 'b9;
						} else {
							v47 = v32;
							break 'b9;
						}
					}
					v48 = v47;
					v49 = and_r(v28, v48);
					v50 = bic_r(v28, v48);
					v52 = bsl_r(v50, splat(0u32 as u32), bsl_r(v49, splat(1u32 as u32), v20));
					v54 = bsl_r(v28, add_r(v21, v52), v21);
					if v29 {
						v57 = bsl_r(v28, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20, v21) = (v28, v57, v52, v54);
						continue 'l1;
					} else {
						v24 = v54;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

/// `ow_hash`, called.
pub(super) unsafe fn i9c3488f9b2ea7fdb(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<4>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v16: R<4>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v35: R<2>;
	v0 = k;
	v9 = (((a0 as u64)) as *const u64).read_unaligned();
	(v11, v12, v13) = (v0, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v19 = clt_r(v12, a3);
				v20 = and_r(v11, v19);
				v21 = any(&v20);
				if v21 {
					v27 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v20, v12), 4);
					v28 = ib059ae6d5f8a0975(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v20, a0, a1, v27);
					v30 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v20, v9, 0u32, v13, v28);
					v31 = bsl_w(v20, v30, v13);
					if v21 {
						v35 = bsl_r(v20, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v20, v35, v31);
						continue 'l1;
					} else {
						v16 = v31;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		return v16;
	}
}

/// `consolidate_count_items_inner`, called.
pub(super) unsafe fn i9c6c60b41290f7bd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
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
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v96);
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
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 2])), v114);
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
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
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
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 2])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i24aa22d6df2db3a0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							v174 = (words2(v172)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i6ea100f95d2c704b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `consolidate_encwords_inner`, called.
pub(super) unsafe fn i9c7dccd45a4c7897(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v77: R<4>;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: R<4>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: u64;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v145: R<4>;
	let mut v149: R<4>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<4>;
	let mut v165: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: u64;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v177: R<4>;
	let mut v181: R<4>;
	let mut v185: R<4>;
	let mut v186: u64;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: u64;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: u64;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v204: R<4>;
	let mut v208: u64;
	v5 = k;
	v42 = (l64(a3)[first(&v5)] as u64);
	v44 = eq64(a3, splat64(v42 as u64));
	v45 = bic_r(v5, v44);
	v46 = any(&v45);
	if v46 {
		v48 = (cx.fp as u64 + 7936);
		v49 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v51 = (cx.fp as u64 + 73216);
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
		v54 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v5, v56);
		v58 = bic_r(v5, v57);
		v59 = any(&v58);
		if v59 {
			'b7: {
				v63 = (words2(v54)[first(&v58)] as u32);
				v64 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v58, a5, a3, v63);
				v66 = lda_u32(add64(a3, splat64(12u64 as u64)), v58);
				v71 = bsl_w(v58, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v54, v66), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v73 = lda_u32(add64(a3, splat64(16u64 as u64)), v58);
				v77 = bsl_w(v58, add64(splat64(a2 as u64), cat_w(mul_r(v54, v73), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v83 = mul64(cat_w(mul_r(v54, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v85 = bsl_w(v58, add64(splat64(a4 as u64), v83), splat64(a4 as u64));
				v87 = bsl_w(v58, add64(splat64(a5 as u64), v83), splat64(a5 as u64));
				v90 = add_r(mul_r(sub_r(splat(a27 as u32), v64), splat(8u32 as u32)), a28);
				v91 = lda_u32(a3, v58);
				v96 = lda_u32(add64(v85, mul64(cat_w(add_r(splat(0u32 as u32), v91), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v58);
				v97 = cge_r(v90, v96);
				v98 = v97;
				v99 = bic_r(v58, v98);
				v100 = any(&v99);
				if v100 {
					v104 = lda_u32(add64(v87, splat64(360u64 as u64)), v99);
					v105 = cne_r(v104, splat(0u32 as u32));
					v106 = v105;
					v107 = bic_r(v99, v106);
					v109 = lda_u32(add64(v87, splat64(364u64 as u64)), v107);
					v112 = bsl_r(v99, orr_r(v105, cne_r(v109, splat(0u32 as u32))), v97);
					v115 = v112;
					break 'b7;
				} else {
					v115 = v97;
					break 'b7;
				}
			}
			v116 = v115;
			v117 = and_r(v58, v116);
			v118 = orr_r(v57, v117);
			v119 = bic_r(v58, v118);
			v120 = any(&v119);
			if v120 {
				'b12: {
					v122 = fla(cx.fp as u64 + 19968, 208);
					v123 = fla(cx.fp as u64 + 26624, 208);
					v124 = (l64(v71)[first(&v119)] as u64);
					v125 = (l64(v77)[first(&v119)] as u64);
					ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v124, v125, true);
					v127 = fla(cx.fp as u64 + 75776, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 75776), &v119, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v119, 208);
					v130 = fla(cx.fp as u64 + 33280, 64);
					v131 = add64(v71, splat64(4u64 as u64));
					v132 = lda_u32(v131, v119);
					v133 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v132);
					v134 = fla(cx.fp as u64 + 20172, 208);
					v135 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v136 = fla(cx.fp as u64 + 35328, 64);
					v137 = (l64(v133)[first(&v119)] as u64);
					v139 = eq64(v133, splat64(v137 as u64));
					v140 = bic_r(v119, v139);
					v141 = any(&v140);
					if v141 {
						ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v133, v135);
						v145 = fla(cx.fp as u64 + 59392, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v119, 64);
						break 'b12;
					} else {
						ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v137, v135);
						v149 = fla(cx.fp as u64 + 59392, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v119, 64);
						break 'b12;
					}
				}
				'b15: {
					cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v119, 64);
					v153 = lda_u32(v131, v119);
					v154 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v153);
					v155 = fla(cx.fp as u64 + 37632, 104);
					v157 = lda_u32(add64(v71, splat64(12u64 as u64)), v119);
					v158 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v157);
					v159 = fla(cx.fp as u64 + 56320, 64);
					cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 33280), &v119, 64);
					v161 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
					v163 = lda_u32(add64(v161, splat64(4u64 as u64)), v119);
					v164 = fla(cx.fp as u64 + 40960, 104);
					v165 = (l64(v158)[first(&v119)] as u64);
					v167 = eq64(v158, splat64(v165 as u64));
					v168 = bic_r(v119, v167);
					v169 = (l64(v122)[first(&v119)] as u64);
					v171 = eq64(v122, splat64(v169 as u64));
					v172 = bic_r(v119, v171);
					v173 = orr_r(v168, v172);
					v174 = any(&v173);
					if v174 {
						i6f1a1859c848851d(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v158, v122, v163);
						v177 = fla(cx.fp as u64 + 81920, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v119, 104);
						break 'b15;
					} else {
						i06ae8b7b2a5408dd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v165, v169, v163);
						v181 = fla(cx.fp as u64 + 81920, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v119, 104);
						break 'b15;
					}
				}
				'b18: {
					cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v119, 104);
					v185 = fla(cx.fp as u64 + 44288, 352);
					v186 = (l64(v130)[first(&v119)] as u64);
					v188 = eq64(v130, splat64(v186 as u64));
					v189 = bic_r(v119, v188);
					v190 = orr_r(v172, v189);
					v191 = (l64(v154)[first(&v119)] as u64);
					v193 = eq64(v154, splat64(v191 as u64));
					v194 = bic_r(v119, v193);
					v195 = orr_r(v190, v194);
					v196 = (l64(v155)[first(&v119)] as u64);
					v198 = eq64(v155, splat64(v196 as u64));
					v199 = bic_r(v119, v198);
					v200 = orr_r(v195, v199);
					v201 = any(&v200);
					if v201 {
						i71eac554bf0876c4(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v122, v130, v154, v155);
						v204 = fla(cx.fp as u64 + 87552, 352);
						cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 87552), &v119, 352);
						break 'b18;
					} else {
						ie6c9d16879960e3a(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v169, v186, v191, v196);
						v208 = (cx.fp as u64 + 87552);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v208 as u64); 8], &v119, 352);
						break 'b18;
					}
				}
				i16142526ce81f84f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v185, v154, v90);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		ibee83e7b3e84b02b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v42, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wv_known_mask`, called.
pub(super) unsafe fn i9caaa728acf14ccb(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: u32;
	let mut v10: bool;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v28: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v63: R<2>;
	'b4: {
		v0 = k;
		v4 = 0u32;
		v10 = false;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26, v27) = (v0, splat(0u32 as u32), splat(v4 as u32), splat(v4 as u32), splat(if v10 { u32::MAX } else { 0 }), splat(0u32 as u32));
			'l3: loop {
				v28 = any(&v22);
				if v28 {
					v33 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v22);
					v34 = bsl_r(v22, v33, v24);
					v36 = clt_r(v23, v34);
					v37 = and_r(v22, v36);
					v38 = any(&v37);
					if v38 {
						v45 = bsl_r(v37, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v23)))), v25);
						v48 = lda_u32(add64(a0, cat_w(v45, R([vdupq_n_u32(0); 2]))), v37);
						v49 = ceq_r(v48, splat(2u32 as u32));
						v51 = orr_r(v49, ceq_r(v48, splat(4u32 as u32)));
						v54 = bsl_r(v37, orr_r(v51, ceq_r(v48, splat(5u32 as u32))), v26);
						v55 = v54;
						v56 = and_r(v37, v55);
						v59 = bsl_r(v56, orr_r(v27, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31))))))), v27);
						if v38 {
							v63 = bsl_r(v37, add_r(v23, splat(1u32 as u32)), v23);
							(v22, v23, v24, v25, v26, v27) = (v37, v63, v34, v45, v54, v59);
							continue 'l3;
						} else {
							v20 = v59;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v18 = i265f997f70e6a56f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `k0_nodes`, called.
pub(super) unsafe fn i9cb1736a1eabcfef(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v1, a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

