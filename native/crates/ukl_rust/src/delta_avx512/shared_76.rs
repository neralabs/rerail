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
pub(super) unsafe fn ibfa92459271c346c(cx: Cx) {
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
	let mut v174: R<2>;
	let mut v175: u64;
	let mut v177: u64;
	let mut v179: R<2>;
	let mut v181: u32;
	let mut v182: R<2>;
	let mut v183: u64;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v192: u32;
	let mut v194: u32;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: u32;
	let mut v168: u32;
	let mut v162: i32;
	let mut v164: R<1>;
	let mut v200: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v212: R<1>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: u32;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<1>;
	let mut v312: R<2>;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v326: u64;
	let mut v327: u64;
	let mut v328: u32;
	let mut v329: R<1>;
	let mut v331: u64;
	let mut v332: R<1>;
	let mut v333: u32;
	let mut v336: u64;
	let mut v337: R<1>;
	let mut v338: u32;
	let mut v340: u64;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: i64;
	let mut v347: R<1>;
	let mut v305: bool;
	let mut v235: u32;
	let mut v242: u32;
	let mut v243: R<1>;
	let mut v237: u32;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v294: u32;
	let mut v253: R<2>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v354: R<2>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v362: R<1>;
	let mut v376: u32;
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
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v295: u32;
	let mut v259: bool;
	let mut v367: R<1>;
	let mut v394: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v261: R<1>;
	let mut v370: u32;
	let mut v400: bool;
	let mut v274: R<2>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v262: R<1>;
	let mut v263: u32;
	let mut v403: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v289: R<1>;
	let mut v406: R<1>;
	let mut v407: u32;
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
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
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
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v775: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v453: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v754: u32;
	let mut v767: R<2>;
	let mut v770: R<2>;
	let mut v771: R<1>;
	let mut v773: bool;
	let mut v776: R<1>;
	let mut v777: u64;
	let mut v778: u64;
	let mut v841: bool;
	let mut v466: R<1>;
	let mut v467: R<2>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: u32;
	let mut v784: R<1>;
	let mut v798: R<1>;
	let mut v786: u32;
	let mut v791: u32;
	let mut v792: R<2>;
	let mut v793: R<1>;
	let mut v794: u32;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: bool;
	let mut v473: R<2>;
	let mut v799: u32;
	let mut v804: u64;
	let mut v808: u64;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v816: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: bool;
	let mut v477: R<1>;
	let mut v478: u32;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v543: R<2>;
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
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v827: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v494: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<2>;
	let mut v507: R<2>;
	let mut v508: R<1>;
	let mut v509: u32;
	let mut v511: R<2>;
	let mut v546: R<1>;
	let mut v547: u32;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v830: u32;
	let mut v858: u32;
	let mut v859: R<1>;
	let mut v862: R<1>;
	let mut v865: R<2>;
	let mut v866: u32;
	let mut v869: u64;
	let mut v870: u32;
	let mut v876: R<1>;
	let mut v877: bool;
	let mut v516: u32;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v563: R<1>;
	let mut v568: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: bool;
	let mut v717: R<1>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v726: u64;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v734: R<1>;
	let mut v881: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v883: u32;
	let mut v884: R<1>;
	let mut v888: R<1>;
	let mut v890: R<1>;
	let mut v909: R<1>;
	let mut v577: u32;
	let mut v587: R<2>;
	let mut v588: R<1>;
	let mut v735: R<2>;
	let mut v737: u64;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<1>;
	let mut v741: u32;
	let mut v742: R<1>;
	let mut v895: R<1>;
	let mut v896: bool;
	let mut v746: u32;
	let mut v899: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v602: R<1>;
	let mut v604: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v902: u32;
	let mut v620: R<1>;
	let mut v621: u32;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v637: R<1>;
	let mut v642: R<1>;
	let mut v643: R<2>;
	let mut v644: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v652: R<2>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v695: u32;
	let mut v670: R<2>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v679: R<2>;
	let mut v683: u32;
	let mut v659: u32;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v686: u32;
	let mut v687: u32;
	let mut v690: u64;
	let mut v691: u32;
	let mut v693: u32;
	let mut v706: u32;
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
			v174 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v14, v100, splat(v173 as u32));
			v175 = (cx.fp as u64 + 43008);
			{ let f = [(v100 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v175 as u64) as *mut u8, 176); }
			v177 = (((v117 as u64)) as *const u64).read_unaligned();
			v179 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(49664), ..cx }, v14, v175, splat(((v177 as u32)) as u32));
			v181 = (((v114.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v182 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v14, v100, splat(v181 as u32));
			v183 = (l64(v179)[first(&v14)] as u64);
			v185 = (((v183.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v186 = (v185 as u32);
			v187 = (l64(v174)[first(&v14)] as u64);
			v192 = (((v187.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v186)) as u64))) as u64)) as *const u32).read_unaligned();
			(v194, v195, v196, v197, v198) = (0u32, splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), 4294967295u32);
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
							v219 = lda_u32(add64(v174, cat_w(add_r(v212, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v202), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v204);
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
						v227 = bic_r(v14, v226);
						v229 = bsl_r(v227, splat(4294967295u32 as u32), bsl_r(v226, v202, v196));
						v230 = and_r(v98, splat(15));
						v231 = R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vdupq_n_s32(-4))));
						v232 = v99.checked_div(16u32).unwrap_or(0);
						if ((v232 <= 1u32)) {
							v235 = { let v = words1(v229); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
							(v242, v243) = (v235, v197);
							break 'b41;
						} else {
							'b48: {
								v237 = { let v = words1(v229); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v239 = ceq_r(v230, splat(0u32 as u32));
								v240 = any(&v239);
								if v240 {
									{ let i = words1(v231); stj_u32(v239, splat(v237 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b48;
								} else {
									break 'b48;
								}
							}
							v253 = fla(cx.fp as u64 + 45056, 4);
							{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45056)) as *mut u32).add(16 * r), v.0[r]); } }
							(v256, v257, v258) = (v14, v230, v197);
							'l52: loop {
								'b64: {
									v259 = any(&v256);
									if v259 {
										v267 = clt_r(v257, splat(v232 as u32));
										v268 = and_r(v256, v267);
										v269 = any(&v268);
										if v269 {
											v274 = add64(splat64(v49 as u64), mul64(cat_w(v257, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v275 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v268, v257), 4);
											v276 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
											v278 = clt_r(v275, v276);
											v279 = and_r(v268, v278);
											v280 = bic_r(v268, v278);
											v281 = ld_u32(base_on(&v279, 0u64.wrapping_add((v49 as u64))), ix_on(v279, v257), 4);
											v282 = bsl_r(v279, v281, v258);
											v283 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
											v284 = bsl_r(v280, v283, v282);
											{ let i = words1(iota(0)); stj_u32(v268, v284, |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v269 {
												v289 = bsl_r(v268, add_r(v257, splat(16u32 as u32)), v257);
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
								v262 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
								v263 = { let v = words1(v262); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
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
							v299 = bic_r(v14, v298);
							v300 = any(&v299);
							if v300 {
								v307 = fla(cx.fp as u64 + 37376, 4);
								{ let i = words1(iota(0)); stj_u32(v299, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 37376)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v309 = fla(cx.fp as u64 + 30720, 200);
								v310 = fla(cx.fp as u64 + 37120, 4);
								v311 = iab320b453f7aa905(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v299, splat64(v100 as u64), v114, v117, splat(v198 as u32), v309, v310);
								v312 = fla(cx.fp as u64 + 37888, 136);
								zro(at((cx.fp as u64 + 37888), iota(0), 136), &v299, 136);
								zro(at((cx.fp as u64 + 37888), iota(0), 136), &v299, 32);
								{ let i = words1(iota(0)); stj_u32(v299, splat(0u32 as u32), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v316 = fla(cx.fp as u64 + 37920, 136);
								zro(at((cx.fp as u64 + 37920), iota(0), 136), &v299, 32);
								{ let i = words1(iota(0)); stj_u32(v299, splat(0u32 as u32), |j| (((cx.fp as u64 + 37920)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v319 = fla(cx.fp as u64 + 37952, 136);
								zro(at((cx.fp as u64 + 37952), iota(0), 136), &v299, 64);
								{ let i = words1(iota(0)); stj_u64(v299, splat64(0u64 as u64), |j| (((cx.fp as u64 + 37952)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v322 = fla(cx.fp as u64 + 38016, 136);
								{ let i = words1(iota(0)); stj_u8(v299, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 38016)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v324 = fla(cx.fp as u64 + 38020, 136);
								{ let i = words1(iota(0)); stj_u32(v299, splat((0i64 as i32) as u32), |j| (((cx.fp as u64 + 38020)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v326 = (l64(v174)[first(&v299)] as u64);
								v327 = v326.wrapping_add(328u64);
								v328 = (words1(v311)[first(&v299)] as u32);
								v329 = i33ac7b06f1bccb04(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v299, v309, v312, splat(v328 as u32), v307);
								(((v327 as u64)) as *mut u32).write_unaligned((words1(v329)[last(&v299)] as u32));
								v331 = v326.wrapping_add(320u64);
								v332 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37376)) as *const u32).add(16 * r))));
								v333 = (((cx.fp as u64 + 37376).wrapping_add(first(&v299) as u64 * 4)) as *const u32).read_unaligned();
								(((v331 as u64)) as *mut u64).write_unaligned(((v333 as u64)));
								v336 = v326.wrapping_add(332u64);
								v337 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37120)) as *const u32).add(16 * r))));
								v338 = (((cx.fp as u64 + 37120).wrapping_add(first(&v299) as u64 * 4)) as *const u32).read_unaligned();
								(((v336 as u64)) as *mut u32).write_unaligned(v338);
								v340 = v326.wrapping_add(344u64);
								v341 = fla(cx.fp as u64 + 30888, 200);
								v342 = ld_u64(((cx.fp as u64 + 30888)) as *const u8, iota(0), 200);
								v343 = (((cx.fp as u64 + 30888).wrapping_add(first(&v299) as u64 * 200)) as *const i64).read_unaligned();
								(((v340 as u64)) as *mut i64).write_unaligned(v343);
								(((v125.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
								v347 = orr_r(v298, v299);
								(v303, v304) = (v48, v347);
								break 'b36;
							} else {
								(v303, v304) = (v299, v298);
								break 'b36;
							}
						} else {
							(v303, v304) = (v14, v48);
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
									sta_u32(add64(v354, mul64(cat_w(v353, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v352, splat(0u32 as u32));
									v359 = bic_r(v352, v304);
									v360 = any(&v359);
									if v360 {
										v367 = bsl_r(v359, add_r(v353, splat(1u32 as u32)), v353);
										if v360 {
											v370 = (words1(v367)[first(&v359)] as u32);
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
						(v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393) = (0u32, splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32));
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
															v460 = lda_u32(add64(v174, cat_w(add_r(v453, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v403), splat(v407 as u32)))), R([vdupq_n_u32(0); 1]))), v426);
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
														v468 = and_r(v98, splat(15));
														v469 = R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vdupq_n_s32(-4))));
														v470 = v99.checked_div(16u32).unwrap_or(0);
														if ((v470 <= 1u32)) {
															'b107: {
																v473 = fla(cx.fp as u64 + 45056, 4);
																{ let i = words1(iota(0)); stj_u32(v362, splat(0u32 as u32), |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																if v394 {
																	(v477, v478, v479, v480) = (v466, 1u32, v409, v410);
																	'l106: loop {
																		v481 = { let v = words1(v477); let l = words1(splat(v478 as u32)); let b = bits(&v362); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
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
																				if ((v516 < 16u32)) {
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
															v500 = { let v = words1(v499); let l = words1(splat(15u32 as u32)); let b = bits(&v362); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															v501 = bsl_r(v362, v500, v412);
															{ let i = words1(iota(0)); stj_u32(v362, v501, |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v503 = bsl_r(v362, v496, v413);
															v504 = fla(cx.fp as u64 + 44800, 8);
															{ let i = words1(iota(0)); stj_u32(v362, sub_r(v503, v466), |j| (((cx.fp as u64 + 44800)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v507 = fla(cx.fp as u64 + 44804, 8);
															v508 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
															v509 = (((cx.fp as u64 + 45056).wrapping_add(first(&v362) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stj_u32(v362, splat(v509 as u32), |j| (((cx.fp as u64 + 44804)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
																			v550 = { let v = words1(v546); let l = words1(splat(v547 as u32)); let b = bits(&v362); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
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
																					if ((v577 < 16u32)) {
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
																	{ let i = words1(iota(0)); stj_u32(v362, v568, |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	v571 = ceq_r(v468, splat(15u32 as u32));
																	v572 = and_r(v362, v571);
																	v573 = any(&v572);
																	if v573 {
																		v587 = add64(splat64(v49 as u64), mul64(cat_w(v469, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v588 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
																		{ let i = words1(v469); stj_u32(v572, v588, |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		break 'b139;
																	} else {
																		break 'b139;
																	}
																}
																'b167: {
																	if ((v470 <= 16u32)) {
																		'b161: {
																			v596 = clt_r(v468, splat(v470 as u32));
																			v597 = and_r(v362, v596);
																			v598 = bic_r(v362, v596);
																			v602 = ld_u32(base_on(&v597, 0u64.wrapping_add((v49 as u64))), ix_on(v597, v468), 4);
																			v604 = bsl_r(v598, splat(0u32 as u32), bsl_r(v597, v602, v417));
																			if v394 {
																				(v620, v621, v622, v623) = (v604, 1u32, v418, v419);
																				'l160: loop {
																					v624 = { let v = words1(v620); let l = words1(splat(v621 as u32)); let b = bits(&v362); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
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
																							if ((v659 < 16u32)) {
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
																		v646 = { let v = words1(v644); let l = words1(and_r(v469, splat(15u32 as u32))); let b = bits(&v362); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																		v647 = bsl_r(v362, v646, v421);
																		v648 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
																		{ let i = words1(iota(0)); stj_u32(v362, sub_r(add_r(v647, v648), v466), |j| (((cx.fp as u64 + 44800)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v652 = fla(cx.fp as u64 + 44804, 8);
																		v653 = { let v = words1(v642); let l = words1(splat(15u32 as u32)); let b = bits(&v362); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																		v654 = bsl_r(v362, v653, v422);
																		{ let i = words1(iota(0)); stj_u32(v362, v654, |j| (((cx.fp as u64 + 44804)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
																								v690 = v49.wrapping_add((((v686 as u64)).wrapping_mul(4u64)));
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
																				(((v49.wrapping_add((((v470 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v695);
																				break 'b164;
																			} else {
																				break 'b164;
																			}
																		}
																		v670 = fla(cx.fp as u64 + 44800, 8);
																		v674 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v362, v469), 4);
																		v675 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
																		{ let i = words1(iota(0)); stj_u32(v362, sub_r(add_r(v674, v675), v466), |j| (((cx.fp as u64 + 44800)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v679 = fla(cx.fp as u64 + 44804, 8);
																		v683 = (((v49.wrapping_add((((v470 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		{ let i = words1(iota(0)); stj_u32(v362, splat(v683 as u32), |j| (((cx.fp as u64 + 44804)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
															v723 = add64(v174, cat_w(add_r(v717, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v403), splat(v407 as u32)))), R([vdupq_n_u32(0); 1])));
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
													{ let i = words1(iota(0)); stj_u32(v362, add_r(v742, splat(v741 as u32)), |j| (((cx.fp as u64 + 30720).wrapping_add((v737 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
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
											(v761, v762, v763, v764, v765, v766) = (v396, splat(0u32 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(0u32 as u32));
											'l85: loop {
												'b95: {
													v767 = fla(cx.fp as u64 + 30720, 32);
													v770 = add64(v767, mul64(cat_w(v762, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v771 = lda_u32(v770, v761);
													v773 = (words1(ceq_r(v771, splat(0u32 as u32)))[first(&v761)] != 0);
													if v773 {
														v784 = bsl_r(v761, splat(0u32 as u32), v763);
														v798 = v784;
														break 'b95;
													} else {
														v786 = (words1(v762)[first(&v761)] as u32);
														v791 = (((base_on(&v761, (v114.wrapping_add((((4u32.wrapping_add(v786) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
														v792 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v761, v100, splat(v791 as u32));
														v793 = lda_u32(v770, v761);
														v794 = (words1(v793)[first(&v761)] as u32);
														v795 = i1efeef4987e0a7c6(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v761, v792, v794);
														v796 = bsl_r(v761, v795, v763);
														v798 = v796;
														break 'b95;
													}
												}
												v799 = (words1(v762)[first(&v761)] as u32);
												if any(&v761) { (((v50.wrapping_add((((v799 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned((words1(v798)[last(&v761)] as u32)); }
												v804 = (l64(v174)[first(&v761)] as u64);
												v808 = v804.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v799)) as u64)));
												v810 = ceq_r(v798, splat(4294967295u32 as u32));
												v811 = and_r(v761, v810);
												v812 = bic_r(v761, v810);
												v813 = bsl_r(v811, splat(4294967295u32 as u32), v764);
												v814 = lda_u32(v770, v812);
												v816 = bsl_r(v812, add_r(v798, v814), v813);
												if any(&v761) { (((v808 as u64)) as *mut u32).write_unaligned((words1(v816)[last(&v761)] as u32)); }
												v818 = bsl_r(v811, splat(0u32 as u32), v765);
												v819 = lda_u32(v770, v812);
												v820 = bsl_r(v812, v819, v818);
												v822 = bsl_r(v761, add_r(v766, v820), v766);
												v823 = bic_r(v761, v304);
												v824 = any(&v823);
												if v824 {
													v827 = bsl_r(v823, add_r(v762, splat(1u32 as u32)), v762);
													if v824 {
														v830 = (words1(v827)[first(&v823)] as u32);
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
									if any(&v776) { (((v778 as u64)) as *mut u64).write_unaligned((l64(cat_w(v775, R([vdupq_n_u32(0); 1])))[last(&v776)] as u64)); }
									break 'b80;
								} else {
									break 'b80;
								}
							}
							(v836, v837, v838, v839, v840) = (v362, v98, splat(v51 as u32), splat(v51 as u32), splat(v51 as u32));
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
														v865 = add64(v174, cat_w(add_r(v859, v862), R([vdupq_n_u32(0); 1])));
														v866 = (words1(v853)[first(&v851)] as u32);
														v869 = v50.wrapping_add((((v866 as u64)).wrapping_mul(4u64)));
														v870 = (((base_on(&v851, (v869 as u64)) as u64)) as *const u32).read_unaligned();
														if ((v870 == 4294967295u32)) {
															v881 = bsl_r(v851, splat(4294967295u32 as u32), v854);
															(v892, v893) = (v881, v855);
															break 'b134;
														} else {
															v883 = (((base_on(&v851, (v869 as u64)) as u64)) as *const u32).read_unaligned();
															v884 = bsl_r(v851, splat(v858 as u32), v855);
															v888 = lda_u32(add64(v174, cat_w(add_r(v884, v862), R([vdupq_n_u32(0); 1]))), v851);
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
															v902 = (words1(v899)[first(&v895)] as u32);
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

/// `order_passes_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfdf0980cd34a156(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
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
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v65: R<1>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a3)[first(&v1)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 144);
				v24 = fla(cx.fp as u64 + 12032, 144);
				v25 = any(&v15);
				if v25 {
					i9bfb1e890177562c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, a1, a2);
					v32 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v1, 144);
					break 'b6;
				} else {
					ic38ba8e2810aca40(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v12, a1, a2);
					v36 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v1, 144);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 7424), iota(0), 144), at((cx.fp as u64 + 12032), iota(0), 144), &v1, 144);
			v41 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v42 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, splat(v41 as u32));
			v43 = fla(cx.fp as u64 + 7552, 144);
			v44 = ld_u32(((cx.fp as u64 + 7552)) as *const u8, iota(0), 144);
			v45 = fla(cx.fp as u64 + 7532, 144);
			v46 = ld_u32(((cx.fp as u64 + 7532)) as *const u8, iota(0), 144);
			v48 = add64(v42, cat_w(v44, R([vdupq_n_u32(0); 1])));
			v49 = lda_u32(v48, v1);
			v51 = cge_r(v49, v46);
			v52 = and_r(v1, v51);
			v53 = bic_r(v1, v52);
			v54 = any(&v53);
			if v54 {
				v56 = mul_r(splat(16u32 as u32), v49);
				sta_u32(v48, v53, v56);
				v60 = add64(v42, cat_w(add_r(v44, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
				v61 = lda_u32(v60, v53);
				sta_u32(v60, v53, eor_r(v61, splat(1u32 as u32)));
				v65 = bsl_r(v53, clt_r(v56, v46), splat(if false { u32::MAX } else { 0 }));
				v29 = v65;
				break 'b5;
			} else {
				v29 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v27 = ibf0a8546b215b795(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `named_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfef888c660b2ab5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v48: u32;
	let mut v49: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v50: bool;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: u64;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v89: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v97: R<1>;
	let mut v99: u32;
	'b4: {
		v0 = k;
		v14 = (l64(a0)[first(&v0)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0)] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = (l64(a3)[first(&v0)] as u64);
		v25 = eq64(a3, splat64(v23 as u64));
		v26 = bic_r(v0, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			v30 = fla(cx.fp as u64 + 7424, 12);
			zro(at((cx.fp as u64 + 7424), iota(0), 12), &v0, 12);
			v33 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
			{ let i = words1(iota(0)); stj_u32(v0, v33, |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v35 = fla(cx.fp as u64 + 7428, 12);
			v37 = lda_u32(add64(a1, splat64(28u64 as u64)), v0);
			{ let i = words1(iota(0)); stj_u32(v0, v37, |j| (((cx.fp as u64 + 7428)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v39 = fla(cx.fp as u64 + 7432, 12);
			v41 = lda_u32(add64(a1, splat64(32u64 as u64)), v0);
			{ let i = words1(iota(0)); stj_u32(v0, v41, |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			(v48, v49) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b8: {
					v50 = any(&v0);
					if v50 {
						v52 = 0u32;
						'l7: loop {
							v53 = fla(cx.fp as u64 + 8448, 32);
							v55 = ((v52 as u64)).wrapping_mul(8u64);
							v56 = add64(v53, splat64(v55 as u64));
							v57 = lda_u64(a1, v0);
							v58 = lo::<1, 2>(v57);
							v60 = ((v48 as u64)).wrapping_mul(4u64);
							v62 = ld_u32(((cx.fp as u64 + 7424).wrapping_add((v60 as u64))) as *const u8, iota(0), 12);
							v64 = ia80ed9764a92c818(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, a0, v58, a2, add_r(v62, splat(v52 as u32)));
							{ let i = words1(iota(0)); stj_u64(v0, v64, |j| (((cx.fp as u64 + 8448).wrapping_add((v55 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
							if v50 {
								v79 = v52.wrapping_add(1u32);
								if v50 {
									if ((v79 < 4u32)) {
										v52 = v79;
										continue 'l7;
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
					} else {
						break 'b8;
					}
				}
				'b15: {
					v68 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
					v69 = lo::<1, 2>(v68);
					v70 = fla(cx.fp as u64 + 8448, 32);
					v71 = fla(cx.fp as u64 + 9472, 12);
					v72 = iee3cfd1babcfb04d(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, a0, v69, v70, v71);
					v73 = v72;
					v74 = and_r(v0, v73);
					v75 = any(&v74);
					if v75 {
						v89 = bsl_r(v74, orr_r(v49, splat(1u32.wrapping_shl(v48 as u32) as u32)), v49);
						v92 = add64(a3, splat64((((v48 as u64)).wrapping_mul(4u64)) as u64));
						v93 = ld_u32(((cx.fp as u64 + 9472)) as *const u8, iota(0), 12);
						sta_u32(v92, v74, v93);
						v97 = v89;
						break 'b15;
					} else {
						v97 = v49;
						break 'b15;
					}
				}
				if v50 {
					v99 = v48.wrapping_add(1u32);
					if v50 {
						if ((v99 < 3u32)) {
							(v48, v49) = (v99, v97);
							continue 'l3;
						} else {
							v46 = v97;
							break 'b4;
						}
					} else {
						v46 = v97;
						break 'b4;
					}
				} else {
					v46 = v97;
					break 'b4;
				}
			}
		} else {
			v44 = if4a47353804bc1de(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, a2, v23);
			v46 = v44;
			break 'b4;
		}
	}
	return v46;
}

/// `merge_places`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibffa92a2386aec50(cx: Cx) {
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
	i4856dd5f0dafc2e0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_stats`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic07ce4fa11ef46a0(cx: Cx) {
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
	let mut v55: i64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v67: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v104: u32;
	let mut v85: u32;
	let mut v90: u32;
	let mut v108: u32;
	let mut v112: u64;
	let mut v115: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: u64;
	let mut v134: u32;
	let mut v135: bool;
	let mut v149: R<1>;
	let mut v146: u32;
	let mut v147: bool;
	let mut v140: u32;
	let mut v141: bool;
	let mut v150: bool;
	let mut v158: R<1>;
	let mut v154: u32;
	let mut v156: R<1>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: u64;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v166: u32;
	let mut v160: i32;
	let mut v162: R<1>;
	let mut v190: R<2>;
	let mut v194: R<2>;
	let mut v198: u32;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: u64;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v222: R<2>;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v231: u64;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v275: R<2>;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v301: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: i64;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v332: R<2>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v384: R<2>;
	let mut v385: u32;
	let mut v386: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v387: R<1>;
	let mut v388: u32;
	let mut v389: R<1>;
	let mut v392: R<1>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v403: R<2>;
	let mut v404: u32;
	let mut v354: bool;
	let mut v408: bool;
	let mut v357: R<1>;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v415: R<2>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v478: R<2>;
	let mut v479: u32;
	let mut v480: R<2>;
	let mut v419: R<1>;
	let mut v422: R<2>;
	let mut v425: R<1>;
	let mut v428: R<2>;
	let mut v381: R<1>;
	let mut v481: R<1>;
	let mut v482: u32;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v497: R<2>;
	let mut v498: u32;
	let mut v436: u32;
	let mut v438: u64;
	let mut v440: u32;
	let mut v442: u64;
	let mut v445: u64;
	let mut v446: u32;
	let mut v465: u64;
	let mut v508: R<2>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v447: u32;
	let mut v452: u32;
	let mut v454: u64;
	let mut v458: u32;
	let mut v460: u64;
	let mut v461: i64;
	let mut v509: R<2>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v515: R<1>;
	let mut v518: R<2>;
	let mut v521: R<1>;
	let mut v524: R<2>;
	let mut v470: u64;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<1>;
	let mut v577: u32;
	let mut v582: R<2>;
	let mut v583: R<1>;
	let mut v532: u32;
	let mut v534: u64;
	let mut v536: u32;
	let mut v538: u64;
	let mut v471: u32;
	let mut v541: u64;
	let mut v542: u32;
	let mut v561: u64;
	let mut v543: u32;
	let mut v548: u32;
	let mut v550: u64;
	let mut v554: u32;
	let mut v556: u64;
	let mut v557: i64;
	let mut v566: u64;
	let mut v567: u32;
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
		v43 = (cx.tg as u64 + 272);
		v44 = 0u32;
		v55 = 0i64;
		v58 = 0u64;
		v61 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v67 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v71 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v67 >= v71)) {
				return;
			} else {
				v76 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v81 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v76 >= v81)) {
					return;
				} else {
					v85 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v90 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v85 >= v90)) {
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
	v95 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v96 = iota(cx.lid0);
	v97 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v98 = (cx.fp as u64 + 16896);
	v99 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v101 = (cx.fp as u64 + 79872);
	{ let f = [(v101 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v99 as u64) as *mut u8, 176); }
	{ let f = [(v99 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v98 as u64) as *mut u8, 176); }
	v104 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v15, v13, v95);
	if ((v104 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v108 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v15, v13, v104);
			v112 = v11.wrapping_add((((v104.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v115 = v12.wrapping_add(((v104.wrapping_mul(v63) as u64)));
			v121 = ((v104.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v122 = v14.wrapping_add(v121);
			v123 = v15.wrapping_add(v121);
			v124 = v95.wrapping_sub(v108);
			v126 = ceq_r(v96, splat(0u32 as u32));
			v127 = any(&v126);
			if v127 {
				'b17: {
					v129 = v42.wrapping_add(0u64);
					v134 = (((v122.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v135 = (v124 >= v134);
					if v135 {
						v149 = splat(if v135 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v146 = (((v123.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v147 = (v146 != 0u32);
							if v147 {
								v158 = splat(if v147 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v154 = (((v123.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v156 = bsl_r(v126, splat(if ((v154 != 0u32)) { u32::MAX } else { 0 }), splat(if v147 { u32::MAX } else { 0 }));
								v158 = v156;
								break 'b24;
							}
						}
						v160 = (words1(and_r(v158, splat(1)))[first(&v126)] as i32);
						v162 = bsl_r(v126, splat(if ((v160 != 0)) { u32::MAX } else { 0 }), splat(if v135 { u32::MAX } else { 0 }));
						v149 = v162;
						break 'b17;
					}
				}
				'b27: {
					v150 = (words1(v149)[first(&v126)] != 0);
					if v150 {
						v166 = 1u32;
						break 'b27;
					} else {
						v166 = 0u32;
						break 'b27;
					}
				}
				(((v129 as u64)) as *mut u32).write_unaligned(v166);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v140 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v141 = (v140 != 0u32);
		if v141 {
			return;
		} else {
			'b28: {
				v170 = fla(cx.fp as u64 + 29184, 208);
				v171 = fla(cx.fp as u64 + 35840, 208);
				i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v98, v112, v115, false);
				v173 = fla(cx.fp as u64 + 82432, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 82432), iota(0), 208), &v9, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v9, 208);
				v176 = fla(cx.fp as u64 + 42496, 64);
				v177 = v112.wrapping_add(4u64);
				v178 = (((v177 as u64)) as *const u32).read_unaligned();
				v179 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v98, splat(v178 as u32));
				v180 = fla(cx.fp as u64 + 29388, 208);
				v181 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v182 = fla(cx.fp as u64 + 44544, 64);
				v183 = (l64(v179)[first(&v9)] as u64);
				v185 = eq64(v179, splat64(v183 as u64));
				v186 = bic_r(v9, v185);
				v187 = any(&v186);
				if v187 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v179, v181);
					v190 = fla(cx.fp as u64 + 66048, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 66048), iota(0), 64), &v9, 64);
					break 'b28;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v183, v181);
					v194 = fla(cx.fp as u64 + 66048, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 66048), iota(0), 64), &v9, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v9, 64);
				v198 = (((v177 as u64)) as *const u32).read_unaligned();
				v199 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v98, splat(v198 as u32));
				v200 = fla(cx.fp as u64 + 46848, 104);
				v202 = (((v112.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v203 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v98, splat(v202 as u32));
				v204 = fla(cx.fp as u64 + 62976, 64);
				cpy(at((cx.fp as u64 + 62976), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v9, 64);
				v206 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 64);
				v208 = lda_u32(add64(v206, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
				v209 = fla(cx.fp as u64 + 50176, 104);
				v210 = (l64(v203)[first(&v9)] as u64);
				v212 = eq64(v203, splat64(v210 as u64));
				v213 = bic_r(v9, v212);
				v214 = (l64(v170)[first(&v9)] as u64);
				v216 = eq64(v170, splat64(v214 as u64));
				v217 = bic_r(v9, v216);
				v218 = orr_r(v213, v217);
				v219 = any(&v218);
				if v219 {
					iea75c9095b1e2fb3(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v203, v170, v208);
					v222 = fla(cx.fp as u64 + 88576, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 88576), iota(0), 104), &v9, 104);
					break 'b31;
				} else {
					ic23d58b507615ccd(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v210, v214, v208);
					v226 = fla(cx.fp as u64 + 88576, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 88576), iota(0), 104), &v9, 104);
					break 'b31;
				}
			}
			'b34: {
				cpy(at((cx.fp as u64 + 46848), iota(0), 104), at((cx.fp as u64 + 50176), iota(0), 104), &v9, 104);
				v230 = fla(cx.fp as u64 + 53504, 280);
				v231 = (l64(v199)[first(&v9)] as u64);
				v233 = eq64(v199, splat64(v231 as u64));
				v234 = bic_r(v9, v233);
				v235 = orr_r(v217, v234);
				v236 = any(&v235);
				if v236 {
					ica496d2d0a534d4b(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v170, v199);
					v239 = fla(cx.fp as u64 + 87040, 280);
					cpy(at((cx.fp as u64 + 53504), iota(0), 280), at((cx.fp as u64 + 87040), iota(0), 280), &v9, 280);
					break 'b34;
				} else {
					i59f3395b3e642d83(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v214, v231);
					v243 = fla(cx.fp as u64 + 87040, 280);
					cpy(at((cx.fp as u64 + 53504), iota(0), 280), at((cx.fp as u64 + 87040), iota(0), 280), &v9, 280);
					break 'b34;
				}
			}
			v246 = fla(cx.fp as u64 + 63232, 104);
			cpy(at((cx.fp as u64 + 63232), iota(0), 104), at((cx.fp as u64 + 46848), iota(0), 104), &v9, 104);
			v248 = fla(cx.fp as u64 + 66560, 280);
			cpy(at((cx.fp as u64 + 66560), iota(0), 280), at((cx.fp as u64 + 53504), iota(0), 280), &v9, 280);
			(v251, v252, v253) = (v9, splat(v124 as u32), splat(0u32 as u32));
			'l35: loop {
				'b40: {
					v254 = any(&v251);
					if v254 {
						v269 = add64(v248, splat64(12u64 as u64));
						v271 = mul64(cat_w(v253, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v272 = add64(v269, v271);
						v273 = lda_u32(v272, v251);
						v275 = add64(add64(v248, splat64(24u64 as u64)), v271);
						v276 = lda_u32(v275, v251);
						v279 = cge_r(v252, mul_r(v273, v276));
						v280 = and_r(v251, v279);
						v281 = any(&v280);
						if v281 {
							v284 = lda_u32(v272, v280);
							v285 = lda_u32(v275, v280);
							v288 = bsl_r(v280, sub_r(v252, mul_r(v284, v285)), v252);
							v290 = bsl_r(v280, add_r(v253, splat(1u32 as u32)), v253);
							(v251, v252, v253) = (v280, v288, v290);
							continue 'l35;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				}
				'b43: {
					v256 = add64(v248, splat64(24u64 as u64));
					v258 = mul64(cat_w(v253, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
					v259 = add64(v256, v258);
					v260 = lda_u32(v259, R([vdupq_n_u32(u32::MAX); 1]));
					v261 = { let w0 = words1(v252); let w1 = words1(v260); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v262 = lda_u32(v259, R([vdupq_n_u32(u32::MAX); 1]));
					v263 = { let w0 = words1(v252); let w1 = words1(v262); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v265 = ceq_r(v253, splat(0u32 as u32));
					v266 = bic_r(v9, v265);
					v267 = any(&v265);
					if v267 {
						v294 = ie726af1051036fdd(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v265, add64(v248, splat64(40u64 as u64)));
						v297 = v294;
						break 'b43;
					} else {
						v297 = splat(v44 as u32);
						break 'b43;
					}
				}
				'b46: {
					v298 = any(&v266);
					if v298 {
						v301 = lda_u32(add64(v248, v258), v266);
						v306 = lda_u32(add64(v199, cat_w(add_r(add_r(v301, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v266);
						v307 = bsl_r(v266, v306, v297);
						v310 = v307;
						break 'b46;
					} else {
						v310 = v297;
						break 'b46;
					}
				}
				v312 = mul_r(add_r(v263, splat(1u32 as u32)), splat(1024u32 as u32));
				v314 = clt_r(v312, v310);
				v315 = bic_r(v9, v314);
				v316 = bsl_r(v315, v310, v312);
				v317 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v319 = add_r(mul_r(v263, splat(1024u32 as u32)), v96);
				(v321, v322, v323, v324, v325, v326, v327) = (v9, v319, splat64(v55 as u64), splat64((9223372036854775807i64 as i64) as u64), splat64(v55 as u64), splat64(v317 as u64), splat64(v55 as u64));
				'l47: loop {
					'b52: {
						v328 = any(&v321);
						if v328 {
							v338 = clt_r(v322, v316);
							v339 = and_r(v321, v338);
							v340 = any(&v339);
							if v340 {
								'b56: {
									v343 = and_r(v339, v265);
									v344 = bic_r(v339, v265);
									v345 = any(&v343);
									if v345 {
										v349 = ic6a531a2cb1ea7cf(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v343, add64(v248, splat64(40u64 as u64)), v322, v261);
										v350 = bsl_w(v343, v349, v323);
										v353 = v350;
										break 'b56;
									} else {
										v353 = v323;
										break 'b56;
									}
								}
								'b63: {
									v354 = any(&v344);
									if v354 {
										v357 = lda_u32(add64(v248, v258), v344);
										v359 = i12f46a0b3b36863d(Cx { fp: cx.fp.wrapping_add(81408), ..cx }, v344, v199, add_r(v357, splat(40u32 as u32)), v322, v261);
										v361 = bsl_w(v344, v359, v353);
										v364 = v361;
										break 'b63;
									} else {
										v364 = v353;
										break 'b63;
									}
								}
								v366 = lt64s(v364, v324);
								v367 = and_r(v339, v366);
								v368 = bic_r(v339, v366);
								v370 = bsl_w(v368, v324, bsl_w(v367, v364, v325));
								v371 = bsl_w(v339, v370, v324);
								v373 = lt64s(v326, v364);
								v374 = and_r(v339, v373);
								v375 = bic_r(v339, v373);
								v377 = bsl_w(v375, v326, bsl_w(v374, v364, v327));
								v378 = bsl_w(v339, v377, v326);
								if v340 {
									v381 = bsl_r(v339, add_r(v322, splat(v97 as u32)), v322);
									(v321, v322, v323, v324, v325, v326, v327) = (v339, v381, v364, v371, v370, v378, v377);
									continue 'l47;
								} else {
									(v330, v331) = (v371, v378);
									break 'b52;
								}
							} else {
								(v330, v331) = (v324, v326);
								break 'b52;
							}
						} else {
							(v330, v331) = (v324, v326);
							break 'b52;
						}
					}
					v332 = v330;
					v333 = and_r(v96, splat(15));
					v334 = R(core::array::from_fn(|r| vshlq_u32(v96.0[r], vdupq_n_s32(-4))));
					v335 = v97.checked_div(16u32).unwrap_or(0);
					(v384, v385, v386) = (v332, 1u32, splat64(v58 as u64));
					'l55: loop {
						v387 = lo::<1, 2>(v384);
						v388 = (v385 & 15u32);
						v389 = { let v = words1(v387); let l = words1(splat(v388 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v392 = { let v = words1((lo::<1, 2>(shr64(v384, (32u64 as u32) % 64)))); let l = words1(splat(v388 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v394 = shl64(cat_w(v392, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
						v396 = orr_r(v394, cat_w(v389, R([vdupq_n_u32(0); 1])));
						v397 = v384;
						v400 = lt64s(v397, v396);
						v401 = bic_r(v9, v400);
						v403 = bsl_w(v401, v396, bsl_w(v400, v384, v386));
						v404 = v385.wrapping_shl(1u32 as u32);
						if ((v404 < 16u32)) {
							(v384, v385, v386) = (v403, v404, v403);
							continue 'l55;
						} else {
							'b64: {
								v408 = (v335 <= 1u32);
								if v408 {
									v415 = v403;
									break 'b64;
								} else {
									'b70: {
										v412 = ceq_r(v333, splat(0u32 as u32));
										v413 = any(&v412);
										if v413 {
											v419 = mul_r(splat(2u32 as u32), v334);
											v422 = add64(splat64(v43 as u64), mul64(cat_w(v419, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											{ let i = words1(v419); stj_u32(v412, (lo::<1, 2>(v403)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v425 = add_r(v419, splat(1u32 as u32));
											v428 = add64(splat64(v43 as u64), mul64(cat_w(v425, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											{ let i = words1(v425); stj_u32(v412, (lo::<1, 2>(shr64(v403, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b70;
										} else {
											break 'b70;
										}
									}
									'b78: {
										v436 = (((v43.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
										v438 = ((v436 as u64)).wrapping_shl(32u64 as u32);
										v440 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
										v442 = (v438 | ((v440 as u64)));
										if ((1u32 < v335)) {
											(v445, v446) = (v442, 1u32);
											'l77: loop {
												'b87: {
													v447 = 2u32.wrapping_mul(v446);
													v452 = (((v43.wrapping_add((((v447.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v454 = ((v452 as u64)).wrapping_shl(32u64 as u32);
													v458 = (((v43.wrapping_add((((v447 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v460 = (v454 | ((v458 as u64)));
													v461 = (v445 as i64);
													if ((v461 < ((v460 as i64)))) {
														v470 = v445;
														break 'b87;
													} else {
														v470 = v460;
														break 'b87;
													}
												}
												v471 = v446.wrapping_add(1u32);
												if ((v471 < v335)) {
													(v445, v446) = (v470, v471);
													continue 'l77;
												} else {
													v465 = v470;
													break 'b78;
												}
											}
										} else {
											v465 = v442;
											break 'b78;
										}
									}
									v415 = splat64(v465 as u64);
									break 'b64;
								}
							}
							v416 = v415;
							v417 = v331;
							(v478, v479, v480) = (v417, 1u32, splat64(v58 as u64));
							'l69: loop {
								v481 = lo::<1, 2>(v478);
								v482 = (v479 & 15u32);
								v483 = { let v = words1(v481); let l = words1(splat(v482 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								v486 = { let v = words1((lo::<1, 2>(shr64(v478, (32u64 as u32) % 64)))); let l = words1(splat(v482 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								v488 = shl64(cat_w(v486, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
								v490 = orr_r(v488, cat_w(v483, R([vdupq_n_u32(0); 1])));
								v491 = v478;
								v494 = lt64s(v491, v490);
								v495 = bic_r(v9, v494);
								v497 = bsl_w(v495, v478, bsl_w(v494, v490, v480));
								v498 = v479.wrapping_shl(1u32 as u32);
								if ((v498 < 16u32)) {
									(v478, v479, v480) = (v497, v498, v497);
									continue 'l69;
								} else {
									'b79: {
										if v408 {
											v508 = v497;
											break 'b79;
										} else {
											'b86: {
												v505 = ceq_r(v333, splat(0u32 as u32));
												v506 = any(&v505);
												if v506 {
													v515 = mul_r(splat(2u32 as u32), v334);
													v518 = add64(splat64(v43 as u64), mul64(cat_w(v515, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													{ let i = words1(v515); stj_u32(v505, (lo::<1, 2>(v497)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v521 = add_r(v515, splat(1u32 as u32));
													v524 = add64(splat64(v43 as u64), mul64(cat_w(v521, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													{ let i = words1(v521); stj_u32(v505, (lo::<1, 2>(shr64(v497, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b86;
												} else {
													break 'b86;
												}
											}
											'b93: {
												v532 = (((v43.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v534 = ((v532 as u64)).wrapping_shl(32u64 as u32);
												v536 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v538 = (v534 | ((v536 as u64)));
												if ((1u32 < v335)) {
													(v541, v542) = (v538, 1u32);
													'l92: loop {
														'b96: {
															v543 = 2u32.wrapping_mul(v542);
															v548 = (((v43.wrapping_add((((v543.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v550 = ((v548 as u64)).wrapping_shl(32u64 as u32);
															v554 = (((v43.wrapping_add((((v543 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v556 = (v550 | ((v554 as u64)));
															v557 = (v541 as i64);
															if ((v557 < ((v556 as i64)))) {
																v566 = v556;
																break 'b96;
															} else {
																v566 = v541;
																break 'b96;
															}
														}
														v567 = v542.wrapping_add(1u32);
														if ((v567 < v335)) {
															(v541, v542) = (v566, v567);
															continue 'l92;
														} else {
															v561 = v566;
															break 'b93;
														}
													}
												} else {
													v561 = v538;
													break 'b93;
												}
											}
											v508 = splat64(v561 as u64);
											break 'b79;
										}
									}
									v509 = v508;
									v511 = cne_r(v96, splat(0u32 as u32));
									v512 = bic_r(v9, v511);
									v513 = any(&v512);
									if v513 {
										v574 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v575 = fla(cx.fp as u64 + 63248, 104);
										v576 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										v577 = 16u32.wrapping_mul(v124);
										sta_u64(add64(v574, cat_w(add_r(v576, splat(v577 as u32)), R([vdupq_n_u32(0); 1]))), v512, v416);
										v582 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v583 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										sta_u64(add64(v582, cat_w(add_r(add_r(v583, splat(v577 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v512, v509);
										return;
									} else {
										return;
									}
								}
							}
						}
					}
				}
			}
		}
	}
}

/// `change_rows_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic09415f19010f496(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v80: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: u64;
	let mut v143: u64;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: u64;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: u64;
	let mut v153: u64;
	v6 = k;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7936);
		v52 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v57 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
		v59 = ceq_r(v57, splat(4294967295u32 as u32));
		v60 = and_r(v6, v59);
		v61 = bic_r(v6, v60);
		v62 = any(&v61);
		if v62 {
			'b7: {
				v66 = (words1(v57)[first(&v61)] as u32);
				v67 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3, v66);
				v69 = lda_u32(add64(a3, splat64(12u64 as u64)), v61);
				v74 = bsl_w(v61, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v57, v69), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v76 = lda_u32(add64(a3, splat64(16u64 as u64)), v61);
				v80 = bsl_w(v61, add64(splat64(a2 as u64), cat_w(mul_r(v57, v76), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v86 = mul64(cat_w(mul_r(v57, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v88 = bsl_w(v61, add64(splat64(a4 as u64), v86), splat64(a4 as u64));
				v90 = bsl_w(v61, add64(splat64(a5 as u64), v86), splat64(a5 as u64));
				v93 = add_r(mul_r(sub_r(splat(a27 as u32), v67), splat(16u32 as u32)), a28);
				v94 = lda_u32(a3, v61);
				v99 = lda_u32(add64(v88, mul64(cat_w(add_r(splat(0u32 as u32), v94), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v61);
				v100 = cge_r(v93, v99);
				v101 = v100;
				v102 = bic_r(v61, v101);
				v103 = any(&v102);
				if v103 {
					v107 = lda_u32(add64(v90, splat64(360u64 as u64)), v102);
					v108 = cne_r(v107, splat(0u32 as u32));
					v109 = v108;
					v110 = bic_r(v102, v109);
					v112 = lda_u32(add64(v90, splat64(364u64 as u64)), v110);
					v115 = bsl_r(v102, orr_r(v108, cne_r(v112, splat(0u32 as u32))), v100);
					v118 = v115;
					break 'b7;
				} else {
					v118 = v100;
					break 'b7;
				}
			}
			v119 = v118;
			v120 = and_r(v61, v119);
			v121 = orr_r(v60, v120);
			v122 = bic_r(v61, v121);
			v123 = any(&v122);
			if v123 {
				v126 = lda_u32(add64(v80, splat64(56u64 as u64)), v122);
				v130 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v126.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
				v131 = and_r(v122, v130);
				v132 = any(&v131);
				if v132 {
					v135 = add64(v74, splat64(4u64 as u64));
					v136 = lda_u32(v135, v131);
					v137 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v131, v51, v136);
					v139 = lda_u64(add64(v80, splat64(8u64 as u64)), v131);
					v141 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v131, v51, (lo::<1, 2>(v139)));
					v142 = (l64(v137)[first(&v131)] as u64);
					v143 = (l64(v141)[first(&v131)] as u64);
					ide32142bb6bfe12b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v131, v142, v143);
					v145 = lda_u32(v135, v131);
					v146 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v131, v51, v145);
					v147 = (((v51 as u64)) as *const u64).read_unaligned();
					v148 = lda_u32(v135, v131);
					v149 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v131, v147, v148);
					v151 = lda_u64(add64(v149, splat64(24u64 as u64)), v131);
					v152 = (l64(v146)[first(&v131)] as u64);
					v153 = (l64(v151)[first(&v131)] as u64);
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v131, v152, v153);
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
		icd165a030380db5d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_place_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0e63fc504d0be1d(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = (l64(a3)[first(&v2)] as u64);
		v17 = eq64(a3, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = fla(cx.fp as u64 + 7424, 208);
				v23 = fla(cx.fp as u64 + 14080, 208);
				v24 = any(&v14);
				if v24 {
					i6daeba1c0a4be76b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, true);
					v31 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v11, a1, a2, true);
					v35 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v39 = fla(cx.fp as u64 + 20736, 64);
				v40 = a1.wrapping_add(4u64);
				v41 = (((v40 as u64)) as *const u32).read_unaligned();
				v42 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, splat(v41 as u32));
				v43 = fla(cx.fp as u64 + 7628, 208);
				v44 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v45 = fla(cx.fp as u64 + 22784, 64);
				v46 = (l64(v42)[first(&v2)] as u64);
				v48 = eq64(v42, splat64(v46 as u64));
				v49 = bic_r(v2, v48);
				v50 = any(&v49);
				if v50 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v42, v44);
					v53 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v46, v44);
					v57 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
			v61 = (((v40 as u64)) as *const u32).read_unaligned();
			v62 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, splat(v61 as u32));
			v63 = fla(cx.fp as u64 + 25600, 64);
			cpy(at((cx.fp as u64 + 25600), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
			v65 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
			v67 = lda_u32(add64(v65, splat64(8u64 as u64)), v2);
			v69 = cne_r(v67, splat(0u32 as u32));
			v70 = bic_r(v2, v69);
			v71 = fla(cx.fp as u64 + 20748, 64);
			v72 = ld_u32(((cx.fp as u64 + 20748)) as *const u8, iota(0), 64);
			v73 = bsl_r(v70, v72, splat(0u32 as u32));
			v28 = v73;
			break 'b5;
		} else {
			v26 = i2c4bca9c26ed7170(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2, v15, a4, a5);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `ch_kf`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic14b71609b8cce63(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v35: u32;
	let mut v33: u32;
	let mut v37: u64;
	let mut v43: u32;
	let mut v41: u32;
	let mut v45: u64;
	let mut v51: u32;
	let mut v49: u32;
	let mut v53: u64;
	let mut v59: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v67: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v75: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v83: u32;
	let mut v81: u32;
	let mut v85: u64;
	let mut v91: u32;
	let mut v89: u32;
	let mut v93: u64;
	'b3: {
		v0 = k;
		v12 = (((a1 as u64)) as *const u64).read_unaligned();
		v14 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v27 = (cx.fp as u64 + 7680);
		{ let f = [(a0 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v27 as u64) as *mut u8, 176); }
		v29 = (cx.fp as u64 + 7856);
		if ((v12 == 18446744073709551615u64)) {
			v35 = 4294967295u32;
			break 'b3;
		} else {
			v33 = (v12 as u32);
			v35 = v33;
			break 'b3;
		}
	}
	'b6: {
		(((v29 as u64)) as *mut u32).write_unaligned(v35);
		v37 = (cx.fp as u64 + 7860);
		if ((v14 == 18446744073709551615u64)) {
			v43 = 4294967295u32;
			break 'b6;
		} else {
			v41 = (v14 as u32);
			v43 = v41;
			break 'b6;
		}
	}
	'b9: {
		(((v37 as u64)) as *mut u32).write_unaligned(v43);
		v45 = (cx.fp as u64 + 7864);
		if ((v16 == 18446744073709551615u64)) {
			v51 = 4294967295u32;
			break 'b9;
		} else {
			v49 = (v16 as u32);
			v51 = v49;
			break 'b9;
		}
	}
	'b12: {
		(((v45 as u64)) as *mut u32).write_unaligned(v51);
		v53 = (cx.fp as u64 + 7868);
		if ((v18 == 18446744073709551615u64)) {
			v59 = 4294967295u32;
			break 'b12;
		} else {
			v57 = (v18 as u32);
			v59 = v57;
			break 'b12;
		}
	}
	'b15: {
		(((v53 as u64)) as *mut u32).write_unaligned(v59);
		v61 = (cx.fp as u64 + 7872);
		if ((v20 == 18446744073709551615u64)) {
			v67 = 4294967295u32;
			break 'b15;
		} else {
			v65 = (v20 as u32);
			v67 = v65;
			break 'b15;
		}
	}
	'b18: {
		(((v61 as u64)) as *mut u32).write_unaligned(v67);
		v69 = (cx.fp as u64 + 7876);
		if ((v22 == 18446744073709551615u64)) {
			v75 = 4294967295u32;
			break 'b18;
		} else {
			v73 = (v22 as u32);
			v75 = v73;
			break 'b18;
		}
	}
	'b21: {
		(((v69 as u64)) as *mut u32).write_unaligned(v75);
		v77 = (cx.fp as u64 + 7880);
		if ((v24 == 18446744073709551615u64)) {
			v83 = 4294967295u32;
			break 'b21;
		} else {
			v81 = (v24 as u32);
			v83 = v81;
			break 'b21;
		}
	}
	'b24: {
		(((v77 as u64)) as *mut u32).write_unaligned(v83);
		v85 = (cx.fp as u64 + 7884);
		if ((v26 == 18446744073709551615u64)) {
			v91 = 4294967295u32;
			break 'b24;
		} else {
			v89 = (v26 as u32);
			v91 = v89;
			break 'b24;
		}
	}
	(((v85 as u64)) as *mut u32).write_unaligned(v91);
	v93 = (cx.fp as u64 + 14336);
	{ let f = [(v27 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v93 as u64) as *mut u8, 208); }
	return ;
}

/// `consolidate_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic14ea4cdc3a4bb66(cx: Cx) {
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
	i4e132ae0ceabb498(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `text_ok`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic177ae9a000cb395(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v29: bool;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v9 = false;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v16 = fla(cx.fp as u64 + 768, 4);
			v18 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			{ let i = words1(iota(0)); stj_u32(v2, v18, |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v25, v26, v27, v28) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				'b9: {
					v29 = any(&v25);
					if v29 {
						v34 = fla(cx.fp as u64 + 1024, 4);
						v35 = i1efe81e1f0e076b1(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v25, a0, v16, v34);
						v36 = bsl_r(v25, v35, v26);
						v38 = cne_r(v35, splat(0u32 as u32));
						v39 = and_r(v25, v38);
						v40 = any(&v39);
						if v40 {
							v44 = ceq_r(v36, splat(4294967295u32 as u32));
							v45 = and_r(v39, v44);
							v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v27);
							v47 = orr_r(v28, v45);
							v48 = bic_r(v39, v47);
							(v25, v26, v27, v28) = (v48, v36, v46, v47);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v31 = bic_r(v2, v28);
				v32 = bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v27);
				v23 = v32;
				break 'b4;
			}
		} else {
			v21 = i7bab1fee3b06aec3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `anti_rows_anti_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic188ccef55593d04(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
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
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ix_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic18e96fb0b877668(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v36: R<1>;
	'b3: {
		v2 = k;
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v21 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
			v22 = add_r(v21, splat(112u32 as u32));
			v25 = cat_w(and_r(v22, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v28 = lda_u32(add64(a0, cat_w(v22, R([vdupq_n_u32(0); 1]))), v2);
			v32 = lo::<1, 2>(add64(v25, mul64(sx64(v28), splat64((8i64 as i64) as u64))));
			v34 = add_r(v32, mul_r(a2, splat(120u32 as u32)));
			v38 = v34;
			break 'b3;
		} else {
			v36 = i021c0209f99900d3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, v13, a2);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

