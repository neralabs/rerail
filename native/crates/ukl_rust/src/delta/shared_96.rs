//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_pass_scan`'s chunk of every lane.
pub(super) unsafe fn if077969a7ef15250(cx: Cx) {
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
	let mut v174: R<4>;
	let mut v175: u64;
	let mut v177: u64;
	let mut v179: R<4>;
	let mut v181: u32;
	let mut v182: R<4>;
	let mut v183: u64;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v192: u32;
	let mut v194: u32;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: u32;
	let mut v168: u32;
	let mut v162: i32;
	let mut v164: R<2>;
	let mut v200: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v212: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: u32;
	let mut v307: R<4>;
	let mut v309: R<4>;
	let mut v310: R<4>;
	let mut v311: R<2>;
	let mut v312: R<4>;
	let mut v316: R<4>;
	let mut v319: R<4>;
	let mut v322: R<4>;
	let mut v324: R<4>;
	let mut v326: u64;
	let mut v327: u64;
	let mut v328: u32;
	let mut v329: R<2>;
	let mut v331: u64;
	let mut v332: R<2>;
	let mut v333: u32;
	let mut v336: u64;
	let mut v337: R<2>;
	let mut v338: u32;
	let mut v340: u64;
	let mut v341: R<4>;
	let mut v342: R<4>;
	let mut v343: i64;
	let mut v347: R<2>;
	let mut v305: bool;
	let mut v235: u32;
	let mut v242: u32;
	let mut v243: R<2>;
	let mut v237: u32;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v294: u32;
	let mut v253: R<4>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v354: R<4>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v362: R<2>;
	let mut v376: u32;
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
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v295: u32;
	let mut v259: bool;
	let mut v367: R<2>;
	let mut v394: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v261: R<2>;
	let mut v370: u32;
	let mut v400: bool;
	let mut v274: R<4>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v262: R<2>;
	let mut v263: u32;
	let mut v403: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v289: R<2>;
	let mut v406: R<2>;
	let mut v407: u32;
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
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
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
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v775: R<2>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v453: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v754: u32;
	let mut v767: R<4>;
	let mut v770: R<4>;
	let mut v771: R<2>;
	let mut v773: bool;
	let mut v776: R<2>;
	let mut v777: u64;
	let mut v778: u64;
	let mut v841: bool;
	let mut v466: R<2>;
	let mut v467: R<4>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: u32;
	let mut v784: R<2>;
	let mut v798: R<2>;
	let mut v786: u32;
	let mut v791: u32;
	let mut v792: R<4>;
	let mut v793: R<2>;
	let mut v794: u32;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: bool;
	let mut v473: R<4>;
	let mut v799: u32;
	let mut v804: u64;
	let mut v808: u64;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v816: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: bool;
	let mut v477: R<2>;
	let mut v478: u32;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v543: R<4>;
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
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v827: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v504: R<4>;
	let mut v507: R<4>;
	let mut v508: R<2>;
	let mut v509: u32;
	let mut v511: R<4>;
	let mut v546: R<2>;
	let mut v547: u32;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v538: R<4>;
	let mut v539: R<4>;
	let mut v830: u32;
	let mut v858: u32;
	let mut v859: R<2>;
	let mut v862: R<2>;
	let mut v865: R<4>;
	let mut v866: u32;
	let mut v869: u64;
	let mut v870: u32;
	let mut v876: R<2>;
	let mut v877: bool;
	let mut v516: u32;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v563: R<2>;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: bool;
	let mut v717: R<2>;
	let mut v723: R<4>;
	let mut v724: R<4>;
	let mut v726: u64;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v734: R<2>;
	let mut v881: R<2>;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v883: u32;
	let mut v884: R<2>;
	let mut v888: R<2>;
	let mut v890: R<2>;
	let mut v909: R<2>;
	let mut v577: u32;
	let mut v587: R<4>;
	let mut v588: R<2>;
	let mut v735: R<4>;
	let mut v737: u64;
	let mut v738: R<4>;
	let mut v739: R<4>;
	let mut v740: R<2>;
	let mut v741: u32;
	let mut v742: R<2>;
	let mut v895: R<2>;
	let mut v896: bool;
	let mut v746: u32;
	let mut v899: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v602: R<2>;
	let mut v604: R<2>;
	let mut v606: R<2>;
	let mut v607: bool;
	let mut v902: u32;
	let mut v620: R<2>;
	let mut v621: u32;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v637: R<2>;
	let mut v642: R<2>;
	let mut v643: R<4>;
	let mut v644: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v652: R<4>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v695: u32;
	let mut v670: R<4>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v679: R<4>;
	let mut v683: u32;
	let mut v659: u32;
	let mut v616: R<4>;
	let mut v617: R<4>;
	let mut v686: u32;
	let mut v687: u32;
	let mut v690: u64;
	let mut v691: u32;
	let mut v693: u32;
	let mut v706: u32;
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
			v174 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v15, v100, splat(v173 as u32));
			v175 = (cx.fp as u64 + 43008);
			{ let f = [(v100 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v175 as u64) as *mut u8, 176); }
			v177 = (((v117 as u64)) as *const u64).read_unaligned();
			v179 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(49664), ..cx }, v15, v175, splat(((v177 as u32)) as u32));
			v181 = (((v114.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v182 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v15, v100, splat(v181 as u32));
			v183 = (l64(v179)[first(&v15)] as u64);
			v185 = (((v183.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v186 = (v185 as u32);
			v187 = (l64(v174)[first(&v15)] as u64);
			v192 = (((v187.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v186)) as u64))) as u64)) as *const u32).read_unaligned();
			(v194, v195, v196, v197, v198) = (0u32, splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), 4294967295u32);
			'l25: loop {
				v200 = ((v194 < v192));
				if v200 {
					'b33: {
						v202 = add_r(splat(v194 as u32), v98);
						v203 = clt_r(v202, splat(v192 as u32));
						v204 = v203;
						v205 = any(&v204);
						if v205 {
							v212 = bsl_r(v204, splat(400u32.wrapping_add(4u32.wrapping_mul(v186.wrapping_add(1u32))) as u32), v195);
							v219 = lda_u32(add64(v174, cat_w(add_r(v212, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v202), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v204);
							v221 = bsl_r(v204, ceq_r(v219, splat(4294967295u32 as u32)), v203);
							(v224, v225) = (v221, v212);
							break 'b33;
						} else {
							(v224, v225) = (v203, v195);
							break 'b33;
						}
					}
					'b41: {
						v226 = v224;
						v227 = bic_r(v15, v226);
						v229 = bsl_r(v227, splat(4294967295u32 as u32), bsl_r(v226, v202, v196));
						v230 = and_r(v98, splat(7));
						v231 = R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vdupq_n_s32(-3))));
						v232 = v99.checked_div(8u32).unwrap_or(0);
						if ((v232 <= 1u32)) {
							v235 = { let v = words2(v229); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
							(v242, v243) = (v235, v197);
							break 'b41;
						} else {
							'b48: {
								v237 = { let v = words2(v229); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v239 = ceq_r(v230, splat(0u32 as u32));
								v240 = any(&v239);
								if v240 {
									{ let i = words2(v231); stj_u32(v239, splat(v237 as u32), |j| ((0u64.wrapping_add((v50 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b48;
								} else {
									break 'b48;
								}
							}
							v253 = fla(cx.fp as u64 + 45056, 4);
							{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 45056)) as *mut u32).add(4 * r), v.0[r]); } }
							(v256, v257, v258) = (v15, v230, v197);
							'l52: loop {
								'b64: {
									v259 = any(&v256);
									if v259 {
										v267 = clt_r(v257, splat(v232 as u32));
										v268 = and_r(v256, v267);
										v269 = any(&v268);
										if v269 {
											v274 = add64(splat64(v50 as u64), mul64(cat_w(v257, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v275 = ld_u32((0u64.wrapping_add((v50 as u64))) as *const u8, ix_on(v268, v257), 4);
											v276 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(4 * r))));
											v278 = clt_r(v275, v276);
											v279 = and_r(v268, v278);
											v280 = bic_r(v268, v278);
											v281 = ld_u32(base_on(&v279, 0u64.wrapping_add((v50 as u64))), ix_on(v279, v257), 4);
											v282 = bsl_r(v279, v281, v258);
											v283 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(4 * r))));
											v284 = bsl_r(v280, v283, v282);
											{ let i = words2(iota(0)); stj_u32(v268, v284, |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v269 {
												v289 = bsl_r(v268, add_r(v257, splat(8u32 as u32)), v257);
												(v256, v257, v258) = (v268, v289, v284);
												continue 'l52;
											} else {
												v261 = v284;
												break 'b64;
											}
										} else {
											v261 = v258;
											break 'b64;
										}
									} else {
										v261 = v258;
										break 'b64;
									}
								}
								v262 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(4 * r))));
								v263 = { let v = words2(v262); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								(v242, v243) = (v263, v261);
								break 'b41;
							}
						}
					}
					'b51: {
						if ((v242 < v198)) {
							v294 = v242;
							break 'b51;
						} else {
							v294 = v198;
							break 'b51;
						}
					}
					v295 = v194.wrapping_add(v99);
					(v194, v195, v196, v197, v198) = (v295, v225, v229, v243, v294);
					continue 'l25;
				} else {
					'b36: {
						if ((v198 != 4294967295u32)) {
							v298 = cne_r(v98, splat(0u32 as u32));
							v299 = bic_r(v15, v298);
							v300 = any(&v299);
							if v300 {
								v307 = fla(cx.fp as u64 + 37376, 4);
								{ let i = words2(iota(0)); stj_u32(v299, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 37376)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v309 = fla(cx.fp as u64 + 30720, 200);
								v310 = fla(cx.fp as u64 + 37120, 4);
								v311 = i592591ae49ee4279(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v299, splat64(v100 as u64), v114, v117, splat(v198 as u32), v309, v310);
								v312 = fla(cx.fp as u64 + 37888, 136);
								zro(at((cx.fp as u64 + 37888), iota(0), 136), &v299, 136);
								zro(at((cx.fp as u64 + 37888), iota(0), 136), &v299, 32);
								{ let i = words2(iota(0)); stj_u32(v299, splat(0u32 as u32), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v316 = fla(cx.fp as u64 + 37920, 136);
								zro(at((cx.fp as u64 + 37920), iota(0), 136), &v299, 32);
								{ let i = words2(iota(0)); stj_u32(v299, splat(0u32 as u32), |j| (((cx.fp as u64 + 37920)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v319 = fla(cx.fp as u64 + 37952, 136);
								zro(at((cx.fp as u64 + 37952), iota(0), 136), &v299, 64);
								{ let i = words2(iota(0)); stj_u64(v299, splat64(0u64 as u64), |j| (((cx.fp as u64 + 37952)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v322 = fla(cx.fp as u64 + 38016, 136);
								{ let i = words2(iota(0)); stj_u8(v299, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 38016)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v324 = fla(cx.fp as u64 + 38020, 136);
								{ let i = words2(iota(0)); stj_u32(v299, splat((0i64 as i32) as u32), |j| (((cx.fp as u64 + 38020)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v326 = (l64(v174)[first(&v299)] as u64);
								v327 = v326.wrapping_add(328u64);
								v328 = (words2(v311)[first(&v299)] as u32);
								v329 = id8a55a95780452f2(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v299, v309, v312, splat(v328 as u32), v307);
								(((v327 as u64)) as *mut u32).write_unaligned((words2(v329)[last(&v299)] as u32));
								v331 = v326.wrapping_add(320u64);
								v332 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37376)) as *const u32).add(4 * r))));
								v333 = (((cx.fp as u64 + 37376).wrapping_add(first(&v299) as u64 * 4)) as *const u32).read_unaligned();
								(((v331 as u64)) as *mut u64).write_unaligned(((v333 as u64)));
								v336 = v326.wrapping_add(332u64);
								v337 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37120)) as *const u32).add(4 * r))));
								v338 = (((cx.fp as u64 + 37120).wrapping_add(first(&v299) as u64 * 4)) as *const u32).read_unaligned();
								(((v336 as u64)) as *mut u32).write_unaligned(v338);
								v340 = v326.wrapping_add(344u64);
								v341 = fla(cx.fp as u64 + 30888, 200);
								v342 = ld_u64(((cx.fp as u64 + 30888)) as *const u8, iota(0), 200);
								v343 = (((cx.fp as u64 + 30888).wrapping_add(first(&v299) as u64 * 200)) as *const i64).read_unaligned();
								(((v340 as u64)) as *mut i64).write_unaligned(v343);
								(((v125.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
								v347 = orr_r(v298, v299);
								(v303, v304) = (v49, v347);
								break 'b36;
							} else {
								(v303, v304) = (v299, v298);
								break 'b36;
							}
						} else {
							(v303, v304) = (v15, v49);
							break 'b36;
						}
					}
					v305 = any(&v303);
					if v305 {
						'b50: {
							if v305 {
								(v352, v353) = (v303, splat(0u32 as u32));
								'l49: loop {
									v354 = fla(cx.fp as u64 + 30720, 32);
									sta_u32(add64(v354, mul64(cat_w(v353, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v352, splat(0u32 as u32));
									v359 = bic_r(v352, v304);
									v360 = any(&v359);
									if v360 {
										v367 = bsl_r(v359, add_r(v353, splat(1u32 as u32)), v353);
										if v360 {
											v370 = (words2(v367)[first(&v359)] as u32);
											if ((v370 < 8u32)) {
												(v352, v353) = (v359, v367);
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
						v362 = bic_r(v303, v304);
						(v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393) = (0u32, splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32));
						'l55: loop {
							'b69: {
								v394 = any(&v362);
								if v394 {
									v400 = ((v376 < v192));
									if v400 {
										'b77: {
											v403 = add_r(splat(v376 as u32), v98);
											if v394 {
												(v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421, v422, v423) = (v377, 0u32, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393);
												'l76: loop {
													'b88: {
														v425 = clt_r(v403, splat(v192 as u32));
														v426 = and_r(v362, v425);
														v427 = bic_r(v362, v425);
														v428 = any(&v426);
														if v428 {
															v453 = bsl_r(v426, splat(400u32.wrapping_add(4u32.wrapping_mul(v186.wrapping_add(1u32))) as u32), v406);
															v460 = lda_u32(add64(v174, cat_w(add_r(v453, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v403), splat(v407 as u32)))), R([vdupq_n_u32(0); 2]))), v426);
															v461 = bsl_r(v426, v460, v408);
															(v464, v465) = (v461, v453);
															break 'b88;
														} else {
															(v464, v465) = (v408, v406);
															break 'b88;
														}
													}
													'b110: {
														v466 = bsl_r(v427, splat(0u32 as u32), v464);
														v467 = fla(cx.fp as u64 + 32768, 8);
														v468 = and_r(v98, splat(7));
														v469 = R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vdupq_n_s32(-3))));
														v470 = v99.checked_div(8u32).unwrap_or(0);
														if ((v470 <= 1u32)) {
															'b107: {
																v473 = fla(cx.fp as u64 + 45056, 4);
																{ let i = words2(iota(0)); stj_u32(v362, splat(0u32 as u32), |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																if v394 {
																	(v477, v478, v479, v480) = (v466, 1u32, v409, v410);
																	'l106: loop {
																		v481 = { let v = words2(v477); let l = words2(splat(v478 as u32)); let b = bits(&v362); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
																		v482 = iota(cx.lid0 % 32);
																		v484 = cge_r(v482, splat(v478 as u32));
																		v485 = and_r(v362, v484);
																		v486 = bic_r(v362, v484);
																		v488 = bsl_r(v486, v477, bsl_r(v485, v481, v479));
																		v489 = bsl_r(v362, v488, v480);
																		v491 = cge_r(v468, splat(v478 as u32));
																		v492 = and_r(v362, v491);
																		v494 = bsl_r(v492, add_r(v477, v489), v477);
																		if v394 {
																			v516 = v478.wrapping_shl(1u32 as u32);
																			if v394 {
																				if ((v516 < 8u32)) {
																					(v477, v478, v479, v480) = (v494, v516, v488, v489);
																					continue 'l106;
																				} else {
																					(v496, v497, v498) = (v494, v488, v489);
																					break 'b107;
																				}
																			} else {
																				(v496, v497, v498) = (v494, v488, v489);
																				break 'b107;
																			}
																		} else {
																			(v496, v497, v498) = (v494, v488, v489);
																			break 'b107;
																		}
																	}
																} else {
																	(v496, v497, v498) = (v466, v409, v410);
																	break 'b107;
																}
															}
															v499 = bsl_r(v362, v496, v411);
															v500 = { let v = words2(v499); let l = words2(splat(7u32 as u32)); let b = bits(&v362); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
															v501 = bsl_r(v362, v500, v412);
															{ let i = words2(iota(0)); stj_u32(v362, v501, |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v503 = bsl_r(v362, v496, v413);
															v504 = fla(cx.fp as u64 + 44800, 8);
															{ let i = words2(iota(0)); stj_u32(v362, sub_r(v503, v466), |j| (((cx.fp as u64 + 44800)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v507 = fla(cx.fp as u64 + 44804, 8);
															v508 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(4 * r))));
															v509 = (((cx.fp as u64 + 45056).wrapping_add(first(&v362) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words2(iota(0)); stj_u32(v362, splat(v509 as u32), |j| (((cx.fp as u64 + 44804)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v511 = fla(cx.fp as u64 + 46080, 8);
															cpy(at((cx.fp as u64 + 46080), iota(0), 8), at((cx.fp as u64 + 44800), iota(0), 8), &v362, 8);
															(v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v536, v537) = (v497, v498, v499, v501, v503, v414, v415, v416, v417, v418, v419, v420, v421, v422);
															break 'b110;
														} else {
															if v394 {
																'b118: {
																	v543 = fla(cx.fp as u64 + 45056, 4);
																	if v394 {
																		(v546, v547, v548, v549) = (v466, 1u32, v414, v415);
																		'l117: loop {
																			v550 = { let v = words2(v546); let l = words2(splat(v547 as u32)); let b = bits(&v362); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
																			v551 = iota(cx.lid0 % 32);
																			v553 = cge_r(v551, splat(v547 as u32));
																			v554 = and_r(v362, v553);
																			v555 = bic_r(v362, v553);
																			v557 = bsl_r(v555, v546, bsl_r(v554, v550, v548));
																			v558 = bsl_r(v362, v557, v549);
																			v560 = cge_r(v468, splat(v547 as u32));
																			v561 = and_r(v362, v560);
																			v563 = bsl_r(v561, add_r(v546, v558), v546);
																			if v394 {
																				v577 = v547.wrapping_shl(1u32 as u32);
																				if v394 {
																					if ((v577 < 8u32)) {
																						(v546, v547, v548, v549) = (v563, v577, v557, v558);
																						continue 'l117;
																					} else {
																						(v565, v566, v567) = (v563, v557, v558);
																						break 'b118;
																					}
																				} else {
																					(v565, v566, v567) = (v563, v557, v558);
																					break 'b118;
																				}
																			} else {
																				(v565, v566, v567) = (v563, v557, v558);
																				break 'b118;
																			}
																		}
																	} else {
																		(v565, v566, v567) = (v466, v414, v415);
																		break 'b118;
																	}
																}
																'b139: {
																	v568 = bsl_r(v362, v565, v416);
																	{ let i = words2(iota(0)); stj_u32(v362, v568, |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	v571 = ceq_r(v468, splat(7u32 as u32));
																	v572 = and_r(v362, v571);
																	v573 = any(&v572);
																	if v573 {
																		v587 = add64(splat64(v50 as u64), mul64(cat_w(v469, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																		v588 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(4 * r))));
																		{ let i = words2(v469); stj_u32(v572, v588, |j| ((0u64.wrapping_add((v50 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		break 'b139;
																	} else {
																		break 'b139;
																	}
																}
																'b167: {
																	if ((v470 <= 8u32)) {
																		'b161: {
																			v596 = clt_r(v468, splat(v470 as u32));
																			v597 = and_r(v362, v596);
																			v598 = bic_r(v362, v596);
																			v602 = ld_u32(base_on(&v597, 0u64.wrapping_add((v50 as u64))), ix_on(v597, v468), 4);
																			v604 = bsl_r(v598, splat(0u32 as u32), bsl_r(v597, v602, v417));
																			if v394 {
																				(v620, v621, v622, v623) = (v604, 1u32, v418, v419);
																				'l160: loop {
																					v624 = { let v = words2(v620); let l = words2(splat(v621 as u32)); let b = bits(&v362); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
																					v625 = iota(cx.lid0 % 32);
																					v627 = cge_r(v625, splat(v621 as u32));
																					v628 = and_r(v362, v627);
																					v629 = bic_r(v362, v627);
																					v631 = bsl_r(v629, v620, bsl_r(v628, v624, v622));
																					v632 = bsl_r(v362, v631, v623);
																					v634 = cge_r(v468, splat(v621 as u32));
																					v635 = and_r(v362, v634);
																					v637 = bsl_r(v635, add_r(v620, v632), v620);
																					if v394 {
																						v659 = v621.wrapping_shl(1u32 as u32);
																						if v394 {
																							if ((v659 < 8u32)) {
																								(v620, v621, v622, v623) = (v637, v659, v631, v632);
																								continue 'l160;
																							} else {
																								(v639, v640, v641) = (v637, v631, v632);
																								break 'b161;
																							}
																						} else {
																							(v639, v640, v641) = (v637, v631, v632);
																							break 'b161;
																						}
																					} else {
																						(v639, v640, v641) = (v637, v631, v632);
																						break 'b161;
																					}
																				}
																			} else {
																				(v639, v640, v641) = (v604, v418, v419);
																				break 'b161;
																			}
																		}
																		v642 = bsl_r(v362, v639, v420);
																		v643 = fla(cx.fp as u64 + 44800, 8);
																		v644 = sub_r(v642, v604);
																		v646 = { let v = words2(v644); let l = words2(and_r(v469, splat(7u32 as u32))); let b = bits(&v362); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																		v647 = bsl_r(v362, v646, v421);
																		v648 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(4 * r))));
																		{ let i = words2(iota(0)); stj_u32(v362, sub_r(add_r(v647, v648), v466), |j| (((cx.fp as u64 + 44800)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v652 = fla(cx.fp as u64 + 44804, 8);
																		v653 = { let v = words2(v642); let l = words2(splat(7u32 as u32)); let b = bits(&v362); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																		v654 = bsl_r(v362, v653, v422);
																		{ let i = words2(iota(0)); stj_u32(v362, v654, |j| (((cx.fp as u64 + 44804)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		(v609, v610, v611, v612, v613, v614) = (v604, v640, v641, v642, v647, v654);
																		break 'b167;
																	} else {
																		'b164: {
																			v606 = and_r(v362, v128);
																			v607 = any(&v606);
																			if v607 {
																				'b170: {
																					if v607 {
																						if ((0u32 < v470)) {
																							(v686, v687) = (0u32, 0u32);
																							'l173: loop {
																								v690 = v50.wrapping_add((((v686 as u64)).wrapping_mul(4u64)));
																								v691 = (((v690 as u64)) as *const u32).read_unaligned();
																								(((v690 as u64)) as *mut u32).write_unaligned(v687);
																								v693 = v687.wrapping_add(v691);
																								if v607 {
																									v706 = v686.wrapping_add(1u32);
																									if v607 {
																										if ((v706 < v470)) {
																											(v686, v687) = (v706, v693);
																											continue 'l173;
																										} else {
																											v695 = v693;
																											break 'b170;
																										}
																									} else {
																										v695 = v693;
																										break 'b170;
																									}
																								} else {
																									v695 = v693;
																									break 'b170;
																								}
																							}
																						} else {
																							v695 = 0u32;
																							break 'b170;
																						}
																					} else {
																						v695 = 0u32;
																						break 'b170;
																					}
																				}
																				(((v50.wrapping_add((((v470 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v695);
																				break 'b164;
																			} else {
																				break 'b164;
																			}
																		}
																		v670 = fla(cx.fp as u64 + 44800, 8);
																		v674 = ld_u32((0u64.wrapping_add((v50 as u64))) as *const u8, ix_on(v362, v469), 4);
																		v675 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(4 * r))));
																		{ let i = words2(iota(0)); stj_u32(v362, sub_r(add_r(v674, v675), v466), |j| (((cx.fp as u64 + 44800)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v679 = fla(cx.fp as u64 + 44804, 8);
																		v683 = (((v50.wrapping_add((((v470 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		{ let i = words2(iota(0)); stj_u32(v362, splat(v683 as u32), |j| (((cx.fp as u64 + 44804)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		(v609, v610, v611, v612, v613, v614) = (v417, v418, v419, v420, v421, v422);
																		break 'b167;
																	}
																}
																v616 = fla(cx.fp as u64 + 44800, 8);
																v617 = fla(cx.fp as u64 + 46080, 8);
																cpy(at((cx.fp as u64 + 46080), iota(0), 8), at((cx.fp as u64 + 44800), iota(0), 8), &v362, 8);
																(v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v536, v537) = (v409, v410, v411, v412, v413, v566, v567, v568, v609, v610, v611, v612, v613, v614);
																break 'b110;
															} else {
																(v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v536, v537) = (v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421, v422);
																break 'b110;
															}
														}
													}
													'b133: {
														v538 = fla(cx.fp as u64 + 46080, 8);
														v539 = fla(cx.fp as u64 + 33024, 8);
														cpy(at((cx.fp as u64 + 33024), iota(0), 8), at((cx.fp as u64 + 46080), iota(0), 8), &v362, 8);
														cpy(at((cx.fp as u64 + 32768), iota(0), 8), at((cx.fp as u64 + 33024), iota(0), 8), &v362, 8);
														if v428 {
															v717 = bsl_r(v426, splat(400u32.wrapping_add(4u32.wrapping_mul(v186.wrapping_add(1u32))) as u32), v423);
															v723 = add64(v174, cat_w(add_r(v717, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v403), splat(v407 as u32)))), R([vdupq_n_u32(0); 2])));
															v724 = fla(cx.fp as u64 + 30720, 32);
															v726 = ((v407 as u64)).wrapping_mul(4u64);
															v728 = ld_u32(((cx.fp as u64 + 30720).wrapping_add((v726 as u64))) as *const u8, iota(0), 32);
															v729 = ld_u32(((cx.fp as u64 + 32768)) as *const u8, iota(0), 8);
															sta_u32(v723, v426, add_r(v728, v729));
															v734 = v717;
															break 'b133;
														} else {
															v734 = v423;
															break 'b133;
														}
													}
													v735 = fla(cx.fp as u64 + 30720, 32);
													v737 = ((v407 as u64)).wrapping_mul(4u64);
													v738 = add64(v735, splat64(v737 as u64));
													v739 = fla(cx.fp as u64 + 32772, 8);
													v740 = ld_u32(((cx.fp as u64 + 32772)) as *const u8, iota(0), 8);
													v741 = (((cx.fp as u64 + 32772).wrapping_add(first(&v362) as u64 * 8)) as *const u32).read_unaligned();
													v742 = ld_u32(((cx.fp as u64 + 30720).wrapping_add((v737 as u64))) as *const u8, iota(0), 32);
													{ let i = words2(iota(0)); stj_u32(v362, add_r(v742, splat(v741 as u32)), |j| (((cx.fp as u64 + 30720).wrapping_add((v737 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
													if v394 {
														v746 = v407.wrapping_add(1u32);
														if v394 {
															if ((v746 < 8u32)) {
																(v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421, v422, v423) = (v465, v746, v466, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v536, v537, v734);
																continue 'l76;
															} else {
																(v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444, v445, v446) = (v465, v466, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v536, v537, v734);
																break 'b77;
															}
														} else {
															(v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444, v445, v446) = (v465, v466, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v536, v537, v734);
															break 'b77;
														}
													} else {
														(v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444, v445, v446) = (v465, v466, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v536, v537, v734);
														break 'b77;
													}
												}
											} else {
												(v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444, v445, v446) = (v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393);
												break 'b77;
											}
										}
										if v394 {
											v754 = v376.wrapping_add(v99);
											(v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393) = (v754, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444, v445, v446);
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
								v396 = and_r(v362, v128);
								v397 = any(&v396);
								if v397 {
									'b86: {
										if v397 {
											(v761, v762, v763, v764, v765, v766) = (v396, splat(0u32 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(0u32 as u32));
											'l85: loop {
												'b95: {
													v767 = fla(cx.fp as u64 + 30720, 32);
													v770 = add64(v767, mul64(cat_w(v762, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v771 = lda_u32(v770, v761);
													v773 = (words2(ceq_r(v771, splat(0u32 as u32)))[first(&v761)] != 0);
													if v773 {
														v784 = bsl_r(v761, splat(0u32 as u32), v763);
														v798 = v784;
														break 'b95;
													} else {
														v786 = (words2(v762)[first(&v761)] as u32);
														v791 = (((base_on(&v761, (v114.wrapping_add((((4u32.wrapping_add(v786) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
														v792 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v761, v100, splat(v791 as u32));
														v793 = lda_u32(v770, v761);
														v794 = (words2(v793)[first(&v761)] as u32);
														v795 = iaef0e73fc654889b(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v761, v792, v794);
														v796 = bsl_r(v761, v795, v763);
														v798 = v796;
														break 'b95;
													}
												}
												v799 = (words2(v762)[first(&v761)] as u32);
												if any(&v761) { (((v51.wrapping_add((((v799 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned((words2(v798)[last(&v761)] as u32)); }
												v804 = (l64(v174)[first(&v761)] as u64);
												v808 = v804.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v799)) as u64)));
												v810 = ceq_r(v798, splat(4294967295u32 as u32));
												v811 = and_r(v761, v810);
												v812 = bic_r(v761, v810);
												v813 = bsl_r(v811, splat(4294967295u32 as u32), v764);
												v814 = lda_u32(v770, v812);
												v816 = bsl_r(v812, add_r(v798, v814), v813);
												if any(&v761) { (((v808 as u64)) as *mut u32).write_unaligned((words2(v816)[last(&v761)] as u32)); }
												v818 = bsl_r(v811, splat(0u32 as u32), v765);
												v819 = lda_u32(v770, v812);
												v820 = bsl_r(v812, v819, v818);
												v822 = bsl_r(v761, add_r(v766, v820), v766);
												v823 = bic_r(v761, v304);
												v824 = any(&v823);
												if v824 {
													v827 = bsl_r(v823, add_r(v762, splat(1u32 as u32)), v762);
													if v824 {
														v830 = (words2(v827)[first(&v823)] as u32);
														if ((v830 < 8u32)) {
															(v761, v762, v763, v764, v765, v766) = (v823, v827, v798, v816, v820, v822);
															continue 'l85;
														} else {
															v775 = v822;
															break 'b86;
														}
													} else {
														v775 = v822;
														break 'b86;
													}
												} else {
													v775 = v822;
													break 'b86;
												}
											}
										} else {
											v775 = splat(0u32 as u32);
											break 'b86;
										}
									}
									v776 = bic_r(v396, v304);
									v777 = (l64(v174)[first(&v776)] as u64);
									v778 = v777.wrapping_add(336u64);
									if any(&v776) { (((v778 as u64)) as *mut u64).write_unaligned((l64(cat_w(v775, R([vdupq_n_u32(0); 2])))[last(&v776)] as u64)); }
									break 'b80;
								} else {
									break 'b80;
								}
							}
							(v836, v837, v838, v839, v840) = (v362, v98, splat(v52 as u32), splat(v52 as u32), splat(v52 as u32));
							'l87: loop {
								v841 = any(&v836);
								if v841 {
									v844 = clt_r(v837, splat(v192 as u32));
									v845 = and_r(v836, v844);
									v846 = any(&v845);
									if v846 {
										'b114: {
											if v846 {
												(v851, v852, v853, v854, v855) = (v845, v838, splat(0u32 as u32), v839, v840);
												'l113: loop {
													'b134: {
														v858 = 400u32.wrapping_add(4u32.wrapping_mul(v186.wrapping_add(1u32)));
														v859 = bsl_r(v851, splat(v858 as u32), v852);
														v862 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v837), v853));
														v865 = add64(v174, cat_w(add_r(v859, v862), R([vdupq_n_u32(0); 2])));
														v866 = (words2(v853)[first(&v851)] as u32);
														v869 = v51.wrapping_add((((v866 as u64)).wrapping_mul(4u64)));
														v870 = (((base_on(&v851, (v869 as u64)) as u64)) as *const u32).read_unaligned();
														if ((v870 == 4294967295u32)) {
															v881 = bsl_r(v851, splat(4294967295u32 as u32), v854);
															(v892, v893) = (v881, v855);
															break 'b134;
														} else {
															v883 = (((base_on(&v851, (v869 as u64)) as u64)) as *const u32).read_unaligned();
															v884 = bsl_r(v851, splat(v858 as u32), v855);
															v888 = lda_u32(add64(v174, cat_w(add_r(v884, v862), R([vdupq_n_u32(0); 2]))), v851);
															v890 = bsl_r(v851, add_r(splat(v883 as u32), v888), v854);
															(v892, v893) = (v890, v884);
															break 'b134;
														}
													}
													sta_u32(v865, v851, v892);
													v895 = bic_r(v851, v304);
													v896 = any(&v895);
													if v896 {
														v899 = bsl_r(v895, add_r(v853, splat(1u32 as u32)), v853);
														if v896 {
															v902 = (words2(v899)[first(&v895)] as u32);
															if ((v902 < 8u32)) {
																(v851, v852, v853, v854, v855) = (v895, v859, v899, v892, v893);
																continue 'l113;
															} else {
																(v873, v874, v875) = (v859, v892, v893);
																break 'b114;
															}
														} else {
															(v873, v874, v875) = (v859, v892, v893);
															break 'b114;
														}
													} else {
														(v873, v874, v875) = (v859, v892, v893);
														break 'b114;
													}
												}
											} else {
												(v873, v874, v875) = (v838, v839, v840);
												break 'b114;
											}
										}
										v876 = bic_r(v845, v304);
										v877 = any(&v876);
										if v877 {
											v909 = bsl_r(v876, add_r(v837, splat(v99 as u32)), v837);
											(v836, v837, v838, v839, v840) = (v876, v909, v873, v874, v875);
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

/// `order_fences_items`'s chunk of every lane.
pub(super) unsafe fn if0b874db0c86b52d(cx: Cx) {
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
	let mut v64: R<2>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i596b474c9b0845d7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_xoutputs`, called.
pub(super) unsafe fn if0bb0be4ee35f146(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v5: R<2>;
	let mut v11: R<2>;
	let mut v13: u32;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v98: R<4>;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v184: R<4>;
	let mut v186: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v190: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v123: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v150: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v166: R<4>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<4>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	'b5: {
		v5 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v28 = (l64(a0)[first(&v5)] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v5, v30);
		v32 = (l64(a1)[first(&v5)] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v5, v34);
		v36 = orr_r(v31, v35);
		v37 = (l64(a3)[first(&v5)] as u64);
		v39 = eq64(a3, splat64(v37 as u64));
		v40 = bic_r(v5, v39);
		v41 = orr_r(v36, v40);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v44 = add64(a0, splat64(176u64 as u64));
				v45 = lda_u64(v44, v5);
				v48 = lda_u32(add64(v45, cat_w(a2, R([vdupq_n_u32(0); 2]))), v5);
				v49 = ceq_r(v48, splat(1u32 as u32));
				v52 = orr_r(v49, ceq_r(v48, splat(2u32 as u32)));
				v53 = and_r(v5, v52);
				v54 = any(&v53);
				if v54 {
					v60 = ibc65fa518a7bffb3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v53, a0, a2, false, a3, a4);
					(v63, v64) = (v53, v60);
					break 'b6;
				} else {
					(v63, v64) = (v11, splat(v13 as u32));
					break 'b6;
				}
			}
			v65 = bic_r(v5, v63);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v69 = ceq_r(v48, splat(7u32 as u32));
					v70 = and_r(v65, v69);
					v71 = bic_r(v65, v69);
					v72 = any(&v70);
					if v72 {
						v75 = i7da1c567e4cd605b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v70, a0, a1, a2);
						v76 = v75;
						v77 = bic_r(v70, v76);
						v78 = bsl_r(v77, splat(0u32 as u32), splat(1u32 as u32));
						v81 = v78;
						break 'b11;
					} else {
						v81 = splat(v13 as u32);
						break 'b11;
					}
				}
				'b16: {
					v82 = any(&v71);
					if v82 {
						'b17: {
							v84 = ceq_r(v48, splat(4u32 as u32));
							v85 = v84;
							v86 = and_r(v71, v85);
							v87 = any(&v86);
							if v87 {
								v98 = lda_u64(v44, v86);
								v102 = lda_u32(add64(v98, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
								v106 = bsl_r(v86, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v102.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32)), v84);
								v109 = v106;
								break 'b17;
							} else {
								v109 = v84;
								break 'b17;
							}
						}
						'b25: {
							v110 = v109;
							v111 = and_r(v71, v110);
							v112 = bic_r(v71, v110);
							v113 = any(&v111);
							if v113 {
								'b26: {
									v115 = i69f5401e43883e81(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v111, a0, a2, 0u32);
									v116 = ceq_r(v115, R([vdupq_n_u32(0); 2]));
									v117 = v116;
									v118 = and_r(v111, v117);
									v119 = any(&v118);
									if v119 {
										v125 = i69f5401e43883e81(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v118, a0, a2, 1u32);
										v127 = bsl_r(v118, ceq_r(v125, R([vdupq_n_u32(0); 2])), v116);
										v130 = v127;
										break 'b26;
									} else {
										v130 = v116;
										break 'b26;
									}
								}
								v131 = v130;
								v132 = bic_r(v111, v131);
								v134 = bsl_r(v111, bsl_r(v132, splat(0u32 as u32), splat(1u32 as u32)), v81);
								v122 = v134;
								break 'b25;
							} else {
								v122 = v81;
								break 'b25;
							}
						}
						v123 = any(&v112);
						if v123 {
							'b31: {
								v138 = orr_r(ceq_r(v48, splat(3u32 as u32)), v84);
								v139 = and_r(v112, v138);
								v140 = bic_r(v112, v138);
								v141 = any(&v139);
								if v141 {
									v144 = ibc65fa518a7bffb3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v139, a0, a2, true, splat64(0u64 as u64), splat(0u32 as u32));
									v145 = cgt_r(v144, splat(0u32 as u32));
									v146 = lda_u64(v44, v139);
									v150 = lda_u32(add64(v146, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v139);
									v154 = and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v150.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
									v157 = cne_r(and_r(v145, splat(1)), v154);
									v158 = bic_r(v139, v157);
									v160 = bsl_r(v139, bsl_r(v158, splat(0u32 as u32), splat(1u32 as u32)), v122);
									v163 = v160;
									break 'b31;
								} else {
									v163 = v122;
									break 'b31;
								}
							}
							v164 = any(&v140);
							if v164 {
								v166 = lda_u64(v44, v140);
								v170 = lda_u32(add64(v166, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v140);
								v171 = and_r(v170, splat(255u32 as u32));
								v173 = i2e596a72603b7143(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v140, a0, add_r(a2, splat(32u32 as u32)));
								v175 = i2e596a72603b7143(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v140, a0, add_r(a2, splat(48u32 as u32)));
								v176 = i666126ce3a9f4857(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v140, v171, v173, v175);
								v177 = v176;
								v178 = bic_r(v140, v177);
								v180 = bsl_r(v140, bsl_r(v178, splat(0u32 as u32), splat(1u32 as u32)), v163);
								v90 = v180;
								break 'b16;
							} else {
								v90 = v163;
								break 'b16;
							}
						} else {
							v90 = v122;
							break 'b16;
						}
					} else {
						v90 = v81;
						break 'b16;
					}
				}
				'b22: {
					v91 = ceq_r(v90, splat(1u32 as u32));
					v94 = and_r(v91, ne64(a3, splat64(0u64 as u64)));
					v95 = and_r(v65, v94);
					v96 = any(&v95);
					if v96 {
						v184 = lda_u64(add64(a0, splat64(192u64 as u64)), v95);
						v186 = lda_u32(add64(a0, splat64(200u64 as u64)), v95);
						id224f8a7cf1374fe(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v95, v184, v186, a3, a4, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
						break 'b22;
					} else {
						break 'b22;
					}
				}
				v190 = bsl_r(v65, v90, v64);
				v58 = v190;
				break 'b5;
			} else {
				v58 = v64;
				break 'b5;
			}
		} else {
			v56 = i5c132fe6453b44d4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v28, v32, a2, v37, a4);
			v58 = v56;
			break 'b5;
		}
	}
	return v58;
}

/// `fx_own`, called.
pub(super) unsafe fn if0cc618b24a73e89(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v33: R<2>;
	'b3: {
		v0 = k;
		v7 = 0u32;
		v11 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32))));
		v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v19 = cne_r(v18, splat(4294967295u32 as u32));
		v20 = v19;
		v21 = and_r(v0, v20);
		v25 = and_r(v19, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-3)))), splat(v11 as u32)));
		v26 = and_r(v0, v25);
		v27 = bic_r(v0, v25);
		v28 = any(&v26);
		if v28 {
			v30 = and_r(v18, splat(7));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(v7 as u32);
			break 'b3;
		}
	}
	return bsl_r(v27, splat(4294967295u32 as u32), v33);
}

/// `rl_head`, called.
pub(super) unsafe fn if0ea3b71e3914ba4(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = (l64(a0)[first(&v0)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = ceq_r(a2, splat(0u32 as u32));
				v24 = orr_r(v21, ceq_r(a2, splat(4u32 as u32)));
				v25 = and_r(v0, v24);
				v26 = any(&v25);
				if v26 {
					v38 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v25);
					(v41, v42) = (v25, v38);
					break 'b6;
				} else {
					(v41, v42) = (v5, splat(v11 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v0, v41);
			v44 = any(&v43);
			if v44 {
				'b11: {
					v47 = ceq_r(a2, splat(1u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v58 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v48);
						v59 = bsl_r(v48, v58, v42);
						v60 = orr_r(v41, v48);
						(v63, v64) = (v60, v59);
						break 'b11;
					} else {
						(v63, v64) = (v41, v42);
						break 'b11;
					}
				}
				v65 = bic_r(v43, v63);
				v66 = any(&v65);
				if v66 {
					'b16: {
						v69 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v70 = and_r(v65, v69);
						v71 = bic_r(v65, v69);
						v72 = any(&v70);
						if v72 {
							v81 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v70);
							v84 = v81;
							break 'b16;
						} else {
							v84 = splat(v11 as u32);
							break 'b16;
						}
					}
					'b19: {
						v85 = any(&v71);
						if v85 {
							v93 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v71);
							v94 = bsl_r(v71, v93, v84);
							v97 = v94;
							break 'b19;
						} else {
							v97 = v84;
							break 'b19;
						}
					}
					v98 = bsl_r(v65, v97, v64);
					v30 = v98;
					break 'b5;
				} else {
					v30 = v64;
					break 'b5;
				}
			} else {
				v30 = v42;
				break 'b5;
			}
		} else {
			v28 = i621eb1366089a0b3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, a3);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `consolidate_enc_items_n`, called.
pub(super) unsafe fn if113aca9ffa5bf30(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v15: R<4>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v33: R<4>;
	let mut v37: u32;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: u32;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	'b3: {
		v3 = k;
		v9 = fla(cx.fp as u64 + 7424, 208);
		v10 = fla(cx.fp as u64 + 14080, 208);
		i4dd245772bbb2899(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
		v12 = fla(cx.fp as u64 + 51712, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v3, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v3, 208);
		v15 = fla(cx.fp as u64 + 20736, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v17 as u32));
		v19 = fla(cx.fp as u64 + 7628, 208);
		v20 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v21 = fla(cx.fp as u64 + 22784, 64);
		v22 = (l64(v18)[first(&v3)] as u64);
		v24 = eq64(v18, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v18, v20);
			v29 = fla(cx.fp as u64 + 35328, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v22, v20);
			v33 = fla(cx.fp as u64 + 35328, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v3, 64);
		v37 = (((v16 as u64)) as *const u32).read_unaligned();
		v38 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v37 as u32));
		v39 = fla(cx.fp as u64 + 25088, 104);
		v41 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v42 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v41 as u32));
		v43 = fla(cx.fp as u64 + 32256, 64);
		cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
		v45 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v47 = lda_u32(add64(v45, splat64(4u64 as u64)), v3);
		v48 = fla(cx.fp as u64 + 28416, 104);
		v49 = (l64(v42)[first(&v3)] as u64);
		v51 = eq64(v42, splat64(v49 as u64));
		v52 = bic_r(v3, v51);
		v53 = (l64(v9)[first(&v3)] as u64);
		v55 = eq64(v9, splat64(v53 as u64));
		v56 = bic_r(v3, v55);
		v57 = orr_r(v52, v56);
		v58 = any(&v57);
		if v58 {
			i2028ebf8e384ae26(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v42, v9, v47);
			v61 = fla(cx.fp as u64 + 57856, 104);
			cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v3, 104);
			break 'b6;
		} else {
			i1d6e6aca1fe97a2f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v49, v53, v47);
			v65 = fla(cx.fp as u64 + 57856, 104);
			cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v3, 104);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 25088), iota(0), 104), at((cx.fp as u64 + 28416), iota(0), 104), &v3, 104);
	cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
	v70 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
	v72 = lda_u32(add64(v70, splat64(8u64 as u64)), v3);
	v74 = cne_r(v72, splat(0u32 as u32));
	v75 = bic_r(v3, v74);
	v76 = fla(cx.fp as u64 + 25188, 104);
	v77 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
	v78 = fla(cx.fp as u64 + 25176, 104);
	v79 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
	return bsl_r(v75, mul_r(v77, v79), splat(0u32 as u32));
}

/// `room_of_room_of_items_inner`, called.
pub(super) unsafe fn if14305b6b6a98d79(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words2(v136)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_head_col`, called.
pub(super) unsafe fn if17f520cbbb49b4f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v18: i64;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v96: R<4>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v104: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: u64;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v132: R<4>;
	let mut v136: R<4>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	'b5: {
		v1 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v18 = 0i64;
		v21 = (l64(a0)[first(&v1)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = (l64(a1)[first(&v1)] as u64);
		v27 = eq64(a1, splat64(v25 as u64));
		v28 = bic_r(v1, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a2)[first(&v1)] as u64);
		v32 = eq64(a2, splat64(v30 as u64));
		v33 = bic_r(v1, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a3)[first(&v1)] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v1, v37);
		v39 = orr_r(v34, v38);
		v40 = (l64(a4)[first(&v1)] as u64);
		v42 = eq64(a4, splat64(v40 as u64));
		v43 = bic_r(v1, v42);
		v44 = orr_r(v39, v43);
		v45 = (l64(a5)[first(&v1)] as u64);
		v47 = eq64(a5, splat64(v45 as u64));
		v48 = bic_r(v1, v47);
		v49 = orr_r(v44, v48);
		v50 = (l64(a6)[first(&v1)] as u64);
		v52 = eq64(a6, splat64(v50 as u64));
		v53 = bic_r(v1, v52);
		v54 = orr_r(v49, v53);
		v55 = any(&v54);
		if v55 {
			'b6: {
				v57 = add64(a6, splat64(324u64 as u64));
				v58 = lda_u32(v57, v1);
				v65 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v58, a7), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
				v66 = i99fc047ee9f0c104(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v1, a1, v65);
				v68 = cne_r(v66, splat(0u32 as u32));
				v69 = and_r(v1, v68);
				v70 = any(&v69);
				if v70 {
					v76 = fla(cx.fp as u64 + 37376, 256);
					cpy(at((cx.fp as u64 + 37376), iota(0), 256), l64(a0), &v69, 176);
					v78 = fla(cx.fp as u64 + 37552, 256);
					{ let i = words2(iota(0)); stj_u64(v69, a1, |j| (((cx.fp as u64 + 37552)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v80 = fla(cx.fp as u64 + 37560, 256);
					{ let i = words2(iota(0)); stj_u64(v69, a4, |j| (((cx.fp as u64 + 37560)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v82 = fla(cx.fp as u64 + 37568, 256);
					{ let i = words2(iota(0)); stj_u64(v69, a6, |j| (((cx.fp as u64 + 37568)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v84 = fla(cx.fp as u64 + 37576, 256);
					{ let i = words2(iota(0)); stj_u32(v69, a7, |j| (((cx.fp as u64 + 37576)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					cpy(at((cx.fp as u64 + 37376).wrapping_add(208u64), iota(0), 256), l64(a5), &v69, 48);
					v88 = fla(cx.fp as u64 + 45568, 256);
					cpy(at((cx.fp as u64 + 45568), iota(0), 256), at((cx.fp as u64 + 37376), iota(0), 256), &v69, 256);
					v90 = fla(cx.fp as u64 + 9216, 256);
					cpy(at((cx.fp as u64 + 9216), iota(0), 256), at((cx.fp as u64 + 45568), iota(0), 256), &v69, 256);
					v96 = i2e596a72603b7143(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v69, v90, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
					(v99, v100) = (v69, v96);
					break 'b6;
				} else {
					(v99, v100) = (v12, splat64(v18 as u64));
					break 'b6;
				}
			}
			v101 = bic_r(v1, v99);
			v102 = any(&v101);
			if v102 {
				'b11: {
					v104 = lda_u32(v57, v101);
					v111 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v104, a7), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v101);
					v112 = fla(cx.fp as u64 + 17664, 168);
					v113 = fla(cx.fp as u64 + 23040, 168);
					v114 = (l64(a0)[first(&v101)] as u64);
					v116 = eq64(a0, splat64(v114 as u64));
					v117 = bic_r(v101, v116);
					v118 = (l64(a2)[first(&v101)] as u64);
					v120 = eq64(a2, splat64(v118 as u64));
					v121 = bic_r(v101, v120);
					v122 = orr_r(v117, v121);
					v123 = (l64(a3)[first(&v101)] as u64);
					v125 = eq64(a3, splat64(v123 as u64));
					v126 = bic_r(v101, v125);
					v127 = orr_r(v122, v126);
					v128 = any(&v127);
					if v128 {
						i54f397e69fb4c523(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v101, a0, a2, v111, a3);
						v132 = fla(cx.fp as u64 + 40960, 168);
						cpy(at((cx.fp as u64 + 23040), iota(0), 168), at((cx.fp as u64 + 40960), iota(0), 168), &v101, 168);
						break 'b11;
					} else {
						i85579f9cc6cc950d(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v101, v114, v118, v111, v123);
						v136 = fla(cx.fp as u64 + 40960, 168);
						cpy(at((cx.fp as u64 + 23040), iota(0), 168), at((cx.fp as u64 + 40960), iota(0), 168), &v101, 168);
						break 'b11;
					}
				}
				cpy(at((cx.fp as u64 + 17664), iota(0), 168), at((cx.fp as u64 + 23040), iota(0), 168), &v101, 168);
				v146 = lda_u64(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v111), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v101);
				v147 = v146;
				v152 = if759828690790dfd(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v101, a1, v112, v147, a6, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
				v153 = bsl_w(v101, v152, v100);
				v74 = v153;
				break 'b5;
			} else {
				v74 = v100;
				break 'b5;
			}
		} else {
			v72 = i876640cf8f1c3abd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v21, v25, v30, v35, v40, v45, v50, a7, a8, a9);
			v74 = v72;
			break 'b5;
		}
	}
	return v74;
}

/// `k0_pass_stmts_items_n`, called.
pub(super) unsafe fn if19e46239e487d81(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v28: u64;
	let mut v30: R<4>;
	let mut v32: u32;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v45: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v47: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	'b4: {
		v4 = k;
		v14 = (l64(a0)[first(&v4)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = (l64(a3)[first(&v4)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v26 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v27 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, splat(v26 as u32));
			v28 = (((a2 as u64)) as *const u64).read_unaligned();
			v30 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v4, a0, splat(((v28 as u32)) as u32));
			v32 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v33 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, splat(v32 as u32));
			v35 = lda_u64(add64(v30, splat64(328u64 as u64)), v4);
			v36 = lo::<2, 4>(v35);
			(v42, v43, v44) = (v4, splat(0u32 as u32), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v45 = any(&v42);
					if v45 {
						v55 = clt_r(v43, v36);
						v56 = and_r(v42, v55);
						v57 = any(&v56);
						if v57 {
							v64 = lda_u32(add64(v27, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v43)), R([vdupq_n_u32(0); 2]))), v56);
							v66 = bsl_r(v56, add_r(v44, v64), v44);
							if v57 {
								v70 = bsl_r(v56, add_r(v43, splat(1u32 as u32)), v43);
								(v42, v43, v44) = (v56, v70, v66);
								continue 'l3;
							} else {
								v47 = v66;
								break 'b9;
							}
						} else {
							v47 = v44;
							break 'b9;
						}
					} else {
						v47 = v44;
						break 'b9;
					}
				}
				sta_u32(add64(v27, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v36)), R([vdupq_n_u32(0); 2]))), v4, v47);
				v40 = v36;
				break 'b4;
			}
		} else {
			v38 = ia9a19ff192e8c793(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2, v18, a4, a5);
			v40 = v38;
			break 'b4;
		}
	}
	return v40;
}

/// `change_rows_clear_items`'s chunk of every lane.
pub(super) unsafe fn if219f18e1e71f7f1(cx: Cx) {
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
	let mut v64: R<2>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	ib98b452773cdb4b2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_rowsout_inner`, called.
pub(super) unsafe fn if236054792e7349c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v84: R<4>;
	let mut v90: R<4>;
	let mut v92: R<4>;
	let mut v94: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: R<4>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: u64;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v152: R<4>;
	let mut v156: R<4>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v168: R<4>;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v172: u64;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: u64;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v184: R<4>;
	let mut v188: R<4>;
	let mut v193: R<4>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v205: R<4>;
	let mut v206: bool;
	let mut v209: R<4>;
	let mut v213: R<4>;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v220: R<4>;
	let mut v224: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v231: R<4>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v240: R<4>;
	let mut v241: u64;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: u64;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v265: R<4>;
	let mut v269: R<4>;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v255: R<2>;
	let mut v257: R<4>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v291: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v294: R<4>;
	let mut v295: u64;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: u64;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v308: R<4>;
	let mut v312: R<4>;
	v6 = k;
	v49 = (l64(a3)[first(&v6)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 105984);
		{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v6, v63);
		v65 = bic_r(v6, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words2(v61)[first(&v65)] as u32);
				v71 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v65, a5, a3, v70);
				v73 = lda_u32(add64(a3, splat64(12u64 as u64)), v65);
				v78 = bsl_w(v65, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v61, v73), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v80 = lda_u32(add64(a3, splat64(16u64 as u64)), v65);
				v84 = bsl_w(v65, add64(splat64(a2 as u64), cat_w(mul_r(v61, v80), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v90 = mul64(cat_w(mul_r(v61, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v92 = bsl_w(v65, add64(splat64(a4 as u64), v90), splat64(a4 as u64));
				v94 = bsl_w(v65, add64(splat64(a5 as u64), v90), splat64(a5 as u64));
				v97 = add_r(mul_r(sub_r(splat(a27 as u32), v71), splat(8u32 as u32)), a28);
				v98 = lda_u32(a3, v65);
				v103 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v98), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v65);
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
					i4dd245772bbb2899(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v55, v131, v132, true);
					v134 = fla(cx.fp as u64 + 108544, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 108544), iota(0), 208), &v126, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v126, 208);
					v137 = fla(cx.fp as u64 + 33280, 64);
					v138 = add64(v78, splat64(4u64 as u64));
					v139 = lda_u32(v138, v126);
					v140 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v55, v139);
					v141 = fla(cx.fp as u64 + 20172, 208);
					v142 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v143 = fla(cx.fp as u64 + 35328, 64);
					v144 = (l64(v140)[first(&v126)] as u64);
					v146 = eq64(v140, splat64(v144 as u64));
					v147 = bic_r(v126, v146);
					v148 = any(&v147);
					if v148 {
						ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v140, v142);
						v152 = fla(cx.fp as u64 + 92160, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 92160), iota(0), 64), &v126, 64);
						break 'b12;
					} else {
						i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v144, v142);
						v156 = fla(cx.fp as u64 + 92160, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 92160), iota(0), 64), &v126, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v126, 64);
					v160 = lda_u32(v138, v126);
					v161 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v55, v160);
					v162 = fla(cx.fp as u64 + 37632, 104);
					v164 = lda_u32(add64(v78, splat64(12u64 as u64)), v126);
					v165 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v55, v164);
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
						i2028ebf8e384ae26(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v165, v129, v170);
						v184 = fla(cx.fp as u64 + 114688, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 114688), iota(0), 104), &v126, 104);
						break 'b15;
					} else {
						i1d6e6aca1fe97a2f(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v172, v176, v170);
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
						ic005333e8e6441c6(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v198, v129, v137, v97);
						ic5765ded895d3e97(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v198, v129, v137, v97);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v205 = fla(cx.fp as u64 + 44288, 216);
					v206 = any(&v179);
					if v206 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v129);
						v209 = fla(cx.fp as u64 + 104448, 216);
						cpy(at((cx.fp as u64 + 44288), iota(0), 216), at((cx.fp as u64 + 104448), iota(0), 216), &v126, 216);
						break 'b21;
					} else {
						i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v176);
						v213 = fla(cx.fp as u64 + 104448, 216);
						cpy(at((cx.fp as u64 + 44288), iota(0), 216), at((cx.fp as u64 + 104448), iota(0), 216), &v126, 216);
						break 'b21;
					}
				}
				'b24: {
					v216 = ld_u32(((cx.fp as u64 + 44288)) as *const u8, iota(0), 216);
					v217 = fla(cx.fp as u64 + 51200, 216);
					if v206 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v129);
						v220 = fla(cx.fp as u64 + 104448, 216);
						cpy(at((cx.fp as u64 + 51200), iota(0), 216), at((cx.fp as u64 + 104448), iota(0), 216), &v126, 216);
						break 'b24;
					} else {
						i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v176);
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
								if46ed5f0e2adeca3(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v237, v129, v161);
								v265 = fla(cx.fp as u64 + 125952, 472);
								cpy(at((cx.fp as u64 + 58112), iota(0), 472), at((cx.fp as u64 + 125952), iota(0), 472), &v237, 472);
								break 'b30;
							} else {
								idd525446a970c8c7(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v237, v241, v245);
								v269 = fla(cx.fp as u64 + 125952, 472);
								cpy(at((cx.fp as u64 + 58112), iota(0), 472), at((cx.fp as u64 + 125952), iota(0), 472), &v237, 472);
								break 'b30;
							}
						}
						i0c1e1ceb8bb6133d(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v237, v161, v162, v240, v97);
						break 'b29;
					} else {
						break 'b29;
					}
				}
				v253 = fla(cx.fp as u64 + 20152, 208);
				v254 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 208);
				v255 = i7df0cbc09f811e47(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v126, v254);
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
								if46ed5f0e2adeca3(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v281, v129, v161);
								v308 = fla(cx.fp as u64 + 125952, 472);
								cpy(at((cx.fp as u64 + 73216), iota(0), 472), at((cx.fp as u64 + 125952), iota(0), 472), &v281, 472);
								break 'b41;
							} else {
								idd525446a970c8c7(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v281, v295, v299);
								v312 = fla(cx.fp as u64 + 125952, 472);
								cpy(at((cx.fp as u64 + 73216), iota(0), 472), at((cx.fp as u64 + 125952), iota(0), 472), &v281, 472);
								break 'b41;
							}
						}
						i8280797dceb16902(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v281, v129, v161, v294, v97);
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
		i3f7066006e0367c4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_head_claim`'s chunk of every lane.
pub(super) unsafe fn if24022cee665e0dc(cx: Cx) {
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
	ia9336a354d592923(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f16_end`, called.
pub(super) unsafe fn if24b690cb3415d7c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v40: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0)] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i4270810d6c3bbd22(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v25 = i198caf73f3b85e51(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v27 = clt_r(v25, v24);
			v28 = bic_r(v0, v27);
			v29 = bsl_r(v28, v25, v24);
			v34 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v36 = clt_r(v29, v34);
			v37 = bic_r(v0, v36);
			v38 = bsl_r(v37, v34, v29);
			v42 = v38;
			break 'b3;
		} else {
			v40 = iebc4ef7037816b04(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v42 = v40;
			break 'b3;
		}
	}
	return v42;
}

/// `wave_seed_seed_items_n`, called.
pub(super) unsafe fn if2576f84145a662b(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: u32;
	let mut v25: R<4>;
	let mut v27: u32;
	let mut v28: R<4>;
	let mut v30: u32;
	let mut v31: R<4>;
	let mut v33: u32;
	let mut v34: R<4>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u32;
	let mut v45: u32;
	let mut v43: u32;
	'b3: {
		v3 = k;
		v12 = (l64(a0)[first(&v3)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = (l64(a3)[first(&v3)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v24 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v25 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, splat(v24 as u32));
			v27 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v28 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, splat(v27 as u32));
			v30 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v31 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, splat(v30 as u32));
			v33 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v34 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, splat(v33 as u32));
			v36 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v37 = (l64(v25)[first(&v3)] as u64);
			v38 = (l64(v28)[first(&v3)] as u64);
			v39 = (l64(v31)[first(&v3)] as u64);
			v40 = (l64(v34)[first(&v3)] as u64);
			v41 = i09604e20e3a09635(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, v37, v38, v39, v40, v36);
			v45 = v41;
			break 'b3;
		} else {
			v43 = ie05c6e32336fbe18(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, v16, a4, a5);
			v45 = v43;
			break 'b3;
		}
	}
	return v45;
}

/// `atoms_place`, called.
pub(super) unsafe fn if2618747ca36af16(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u64) {
	let mut v3: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v63: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v77: R<2>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v53: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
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
		v29 = lda_u32(add64(v26, cat_w(v22, R([vdupq_n_u32(0); 2]))), v3);
		v32 = add_r(v25, mul_r(v29, splat((8i64 as i32) as u32)));
		v33 = lda_u64(a0, v3);
		v34 = lda_u32(v20, v3);
		v38 = lda_u32(add64(v33, cat_w(add_r(v34, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		v40 = and_r(splat(((a2 as u32)) as u32), v38);
		(v44, v45) = (v3, v40);
		'l3: loop {
			'b8: {
				v46 = any(&v44);
				if v46 {
					v63 = lda_u64(a0, v44);
					v68 = lda_u32(add64(v63, cat_w(add_r(v32, mul_r(splat(8u32 as u32), v45)), R([vdupq_n_u32(0); 2]))), v44);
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
			v53 = add64(v48, cat_w(add_r(v50, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
			sta_u32(v53, v3, splat(((a2.wrapping_shr(32u64 as u32) as u32)) as u32));
			v57 = lda_u64(a0, v3);
			v59 = add64(v57, cat_w(v50, R([vdupq_n_u32(0); 2])));
			sta_u32(v59, v3, splat(a1.wrapping_add(1u32) as u32));
			return ;
		}
	} else {
		i74ce8092a08f4584(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v14, a1, a2);
		return ;
	}
}

