//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i814b392573d95940(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v26: R<1>;
	let mut v57: R<1>;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v100: u64;
	let mut v103: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: R<1>;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: u32;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v142: R<1>;
	let mut v138: u32;
	let mut v140: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v143: R<1>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v154: R<2>;
	let mut v158: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: R<1>;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u32;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v242: bool;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v228: u32;
	let mut v229: bool;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v218: R<1>;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v300: bool;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v275: u32;
	let mut v276: u32;
	let mut v277: bool;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v356: bool;
	let mut v286: R<1>;
	let mut v328: u32;
	let mut v329: u32;
	let mut v330: bool;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v397: bool;
	let mut v295: R<1>;
	let mut v339: R<1>;
	let mut v341: R<2>;
	let mut v342: R<1>;
	let mut v377: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v412: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v351: R<1>;
	let mut v387: R<1>;
	let mut v432: u32;
	let mut v433: u32;
	let mut v434: bool;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v574: R<1>;
	let mut v576: R<1>;
	let mut v578: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v452: bool;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v594: bool;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v570: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: bool;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v462: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v610: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v621: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: bool;
	let mut v492: R<1>;
	let mut v495: R<1>;
	let mut v629: R<1>;
	let mut v630: R<2>;
	let mut v631: R<1>;
	let mut v632: R<2>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: R<2>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v969: u64;
	let mut v970: u32;
	let mut v971: u32;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v999: bool;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: bool;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v660: u32;
	let mut v661: u32;
	let mut v662: bool;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v1010: u64;
	let mut v1012: u32;
	let mut v1016: R<1>;
	let mut v1017: R<1>;
	let mut v1018: bool;
	let mut v535: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: bool;
	let mut v549: R<1>;
	let mut v531: R<1>;
	let mut v532: bool;
	let mut v684: bool;
	let mut v672: R<1>;
	let mut v673: bool;
	let mut v1020: u64;
	let mut v555: u32;
	let mut v556: u32;
	let mut v557: u32;
	let mut v558: bool;
	let mut v559: R<1>;
	let mut v562: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v553: R<1>;
	let mut v566: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: bool;
	let mut v966: R<1>;
	let mut v563: R<1>;
	let mut v692: R<1>;
	let mut v694: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v706: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v720: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v725: R<1>;
	let mut v729: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: bool;
	let mut v739: R<1>;
	let mut v741: R<2>;
	let mut v742: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v758: bool;
	let mut v752: R<1>;
	let mut v753: bool;
	let mut v786: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: bool;
	let mut v760: R<1>;
	let mut v962: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v799: R<1>;
	let mut v802: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: bool;
	let mut v761: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v774: R<2>;
	let mut v775: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: bool;
	let mut v813: R<1>;
	let mut v817: R<1>;
	let mut v819: R<1>;
	let mut v825: R<1>;
	let mut v826: bool;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: bool;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v841: R<1>;
	let mut v843: R<1>;
	let mut v849: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v850: bool;
	let mut v926: bool;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v855: bool;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: bool;
	let mut v928: R<1>;
	let mut v858: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: bool;
	let mut v869: R<1>;
	let mut v936: R<1>;
	let mut v939: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: bool;
	let mut v875: u32;
	let mut v876: u32;
	let mut v877: u32;
	let mut v878: bool;
	let mut v879: R<1>;
	let mut v882: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: bool;
	let mut v950: R<1>;
	let mut v953: R<1>;
	let mut v955: R<2>;
	let mut v956: R<1>;
	let mut v883: R<1>;
	let mut v886: R<1>;
	let mut v888: R<1>;
	let mut v894: R<1>;
	let mut v895: bool;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: bool;
	let mut v903: R<1>;
	let mut v905: R<1>;
	let mut v911: R<1>;
	let mut v912: bool;
	let mut v915: R<1>;
	let mut v917: R<1>;
	v26 = k;
	v57 = R([vdupq_n_u32(0); 1]);
	v82 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3 as u64)) as *const u32).read_unaligned();
	v86 = (cx.fp as u64 + 7936);
	v87 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v89 = (cx.fp as u64 + 60928);
	{ let f = [(v89 as u64); 16]; core::ptr::copy(f[first(&v26)] as *const u8, (v87 as u64) as *mut u8, 176); }
	{ let f = [(v87 as u64); 16]; core::ptr::copy(f[first(&v26)] as *const u8, (v86 as u64) as *mut u8, 176); }
	v92 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a5, a3, a27);
	if ((v92 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v96 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a5, a3, v92);
			v100 = a1.wrapping_add((((v92.wrapping_mul(v82) as u64)).wrapping_mul(4u64)));
			v103 = a2.wrapping_add(((v92.wrapping_mul(v84) as u64)));
			v109 = ((v92.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v110 = a4.wrapping_add(v109);
			v111 = a5.wrapping_add(v109);
			v114 = add_r(splat(a27.wrapping_sub(v96).wrapping_mul(16u32) as u32), a28);
			v119 = (((v110.wrapping_add((((0u32.wrapping_add(v85) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v114, splat(v119 as u32));
			v121 = v120;
			v122 = bic_r(v26, v121);
			v123 = any(&v122);
			if v123 {
				'b8: {
					v126 = (((v111.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v127 = (v126 != 0u32);
					if v127 {
						v142 = splat(if v127 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v138 = (((v111.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v140 = bsl_r(v122, splat(if ((v138 != 0u32)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
						v142 = v140;
						break 'b8;
					}
				}
				v143 = bsl_r(v122, v142, v120);
				v130 = v143;
				break 'b7;
			} else {
				v130 = v120;
				break 'b7;
			}
		}
		v131 = v130;
		v132 = and_r(v26, v131);
		v133 = bic_r(v26, v132);
		v134 = any(&v133);
		if v134 {
			'b13: {
				v145 = fla(cx.fp as u64 + 19968, 216);
				v146 = fla(cx.fp as u64 + 26880, 216);
				v148 = splat(if ((v103 == v103)) { u32::MAX } else { 0 });
				v149 = bic_r(v133, v148);
				v150 = any(&v149);
				if v150 {
					i2e6f59fb60e74fe9(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v133, splat64(v86 as u64), splat64(v103 as u64));
					v154 = fla(cx.fp as u64 + 58880, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v133, 216);
					break 'b13;
				} else {
					i63b75410a61f6d71(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v133, v86, v103);
					v158 = (cx.fp as u64 + 58880);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), [(v158 as u64); 16], &v133, 216);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v133, 216);
			v163 = (((v100.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v164 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v133, v86, v163);
			v165 = i6ed8b831ea27ba2c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v133, splat64(v86 as u64), splat64(v103 as u64));
			v167 = (((v164.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v168 = v164.wrapping_add(504u64);
			v169 = (((v168 as u64)) as *const u32).read_unaligned();
			(v171, v172) = (v133, splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v173 = any(&v171);
					if v173 {
						v176 = clt_r(v172, v165);
						v177 = and_r(v171, v176);
						v178 = any(&v177);
						if v178 {
							'b26: {
								v182 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v172));
								v185 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v177, v182), 1);
								v186 = add_r(v182, splat(4u32 as u32));
								v189 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v177, v186), 1);
								v190 = add_r(v182, splat(12u32 as u32));
								v193 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v177, v190), 1);
								v194 = ceq_r(v193, splat(0u32 as u32));
								v197 = and_r(v194, cgt_r(v189, splat(0u32 as u32)));
								v198 = and_r(v177, v197);
								v199 = any(&v198);
								if v199 {
									'b30: {
										v203 = add_r(splat(v167 as u32), mul_r(splat(4u32 as u32), v185));
										v206 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v198, v203), 1);
										v207 = add_r(v206, splat(20u32 as u32));
										v210 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v198, v207), 1);
										v211 = cne_r(v210, splat(0u32 as u32));
										v212 = v211;
										v213 = and_r(v198, v212);
										v214 = any(&v213);
										if v214 {
											v228 = (words1(v206)[first(&v213)] as u32);
											v229 = i7db1a49186c12eb7(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v213, v164, v228);
											v230 = bsl_r(v213, splat(if v229 { u32::MAX } else { 0 }), v211);
											v233 = v230;
											break 'b30;
										} else {
											v233 = v211;
											break 'b30;
										}
									}
									v234 = bsl_r(v198, v233, splat(if false { u32::MAX } else { 0 }));
									v217 = v234;
									break 'b26;
								} else {
									v217 = splat(if false { u32::MAX } else { 0 });
									break 'b26;
								}
							}
							v218 = add_r(v182, splat(8u32 as u32));
							v220 = add64(splat64(v164 as u64), cat_w(v218, R([vdupq_n_u32(0); 1])));
							v221 = v217;
							v222 = bic_r(v177, v221);
							{ let i = words1(v218); stj_u32(v177, bsl_r(v222, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v225 = bic_r(v177, v132);
							v226 = any(&v225);
							if v226 {
								v237 = bsl_r(v225, add_r(v172, splat(1u32 as u32)), v172);
								(v171, v172) = (v225, v237);
								continue 'l14;
							} else {
								(v240, v241) = (v133, splat(0u32 as u32));
								break 'b19;
							}
						} else {
							(v240, v241) = (v133, splat(0u32 as u32));
							break 'b19;
						}
					} else {
						(v240, v241) = (v133, splat(0u32 as u32));
						break 'b19;
					}
				}
				'l19: loop {
					'b29: {
						v242 = any(&v240);
						if v242 {
							v245 = clt_r(v241, v165);
							v246 = and_r(v240, v245);
							v247 = any(&v246);
							if v247 {
								'b37: {
									v251 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v241));
									v252 = add_r(v251, splat(8u32 as u32));
									v254 = add64(splat64(v164 as u64), cat_w(v252, R([vdupq_n_u32(0); 1])));
									v255 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v246, v252), 1);
									v257 = cne_r(and_r(v255, splat(1u32 as u32)), splat(0u32 as u32));
									v258 = v257;
									v259 = and_r(v246, v258);
									v260 = any(&v259);
									if v260 {
										v265 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v259, v251), 1);
										v267 = add_r(splat(v167 as u32), mul_r(splat(4u32 as u32), v265));
										v270 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v259, v267), 1);
										v271 = add_r(v270, splat(8u32 as u32));
										v274 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v259, v271), 1);
										v275 = (words1(v165)[first(&v259)] as u32);
										v276 = (words1(v274)[first(&v259)] as u32);
										v277 = i5681da0be10e99cc(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v259, v164, v275, v167, v276, v276);
										v278 = bsl_r(v259, splat(if v277 { u32::MAX } else { 0 }), v257);
										v281 = v278;
										break 'b37;
									} else {
										v281 = v257;
										break 'b37;
									}
								}
								'b47: {
									v282 = v281;
									v283 = and_r(v246, v282);
									v284 = any(&v283);
									if v284 {
										v286 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v283, v252), 1);
										{ let i = words1(v252); stj_u32(v283, orr_r(v286, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b47;
									} else {
										break 'b47;
									}
								}
								v291 = bic_r(v246, v132);
								v292 = any(&v291);
								if v292 {
									v295 = bsl_r(v291, add_r(v241, splat(1u32 as u32)), v241);
									(v240, v241) = (v291, v295);
									continue 'l19;
								} else {
									(v298, v299) = (v133, splat(0u32 as u32));
									break 'b29;
								}
							} else {
								(v298, v299) = (v133, splat(0u32 as u32));
								break 'b29;
							}
						} else {
							(v298, v299) = (v133, splat(0u32 as u32));
							break 'b29;
						}
					}
					'l29: loop {
						'b40: {
							v300 = any(&v298);
							if v300 {
								v303 = clt_r(v299, v165);
								v304 = and_r(v298, v303);
								v305 = any(&v304);
								if v305 {
									'b48: {
										v309 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v299));
										v310 = add_r(v309, splat(12u32 as u32));
										v313 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v304, v310), 1);
										v314 = ceq_r(v313, splat(0u32 as u32));
										v315 = v314;
										v316 = and_r(v304, v315);
										v317 = add_r(v309, splat(4u32 as u32));
										v320 = ld_u32(base_on(&v316, 0u64.wrapping_add((v164 as u64))), ix_on(v316, v317), 1);
										v322 = and_r(v314, cgt_r(v320, splat(0u32 as u32)));
										v323 = v322;
										v324 = and_r(v304, v323);
										v325 = any(&v324);
										if v325 {
											v328 = (words1(v165)[first(&v324)] as u32);
											v329 = (words1(v299)[first(&v324)] as u32);
											v330 = i9409bfc0ec25e47f(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v324, v164, v328, v167, v329);
											v331 = bsl_r(v324, splat(if v330 { u32::MAX } else { 0 }), v322);
											v334 = v331;
											break 'b48;
										} else {
											v334 = v322;
											break 'b48;
										}
									}
									'b60: {
										v335 = v334;
										v336 = and_r(v304, v335);
										v337 = any(&v336);
										if v337 {
											v339 = add_r(v309, splat(8u32 as u32));
											v341 = add64(splat64(v164 as u64), cat_w(v339, R([vdupq_n_u32(0); 1])));
											v342 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v336, v339), 1);
											{ let i = words1(v339); stj_u32(v336, orr_r(v342, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b60;
										} else {
											break 'b60;
										}
									}
									v347 = bic_r(v304, v132);
									v348 = any(&v347);
									if v348 {
										v351 = bsl_r(v347, add_r(v299, splat(1u32 as u32)), v299);
										(v298, v299) = (v347, v351);
										continue 'l29;
									} else {
										(v354, v355) = (v133, splat(0u32 as u32));
										break 'b40;
									}
								} else {
									(v354, v355) = (v133, splat(0u32 as u32));
									break 'b40;
								}
							} else {
								(v354, v355) = (v133, splat(0u32 as u32));
								break 'b40;
							}
						}
						'l40: loop {
							'b51: {
								v356 = any(&v354);
								if v356 {
									v359 = clt_r(v355, v165);
									v360 = and_r(v354, v359);
									v361 = any(&v360);
									if v361 {
										'b61: {
											v365 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v355));
											v366 = add_r(v365, splat(8u32 as u32));
											v369 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v360, v366), 1);
											v372 = cne_r(and_r(v369, splat(8u32 as u32)), splat(0u32 as u32));
											v373 = and_r(v360, v372);
											v374 = any(&v373);
											if v374 {
												v377 = add_r(v365, splat(12u32 as u32));
												{ let i = words1(v377); stj_u32(v373, splat(9u32 as u32), |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b61;
											} else {
												break 'b61;
											}
										}
										v383 = bic_r(v360, v132);
										v384 = any(&v383);
										if v384 {
											v387 = bsl_r(v383, add_r(v355, splat(1u32 as u32)), v355);
											(v354, v355) = (v383, v387);
											continue 'l40;
										} else {
											(v390, v391, v392, v393, v394, v395, v396) = (v133, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b51;
										}
									} else {
										(v390, v391, v392, v393, v394, v395, v396) = (v133, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b51;
									}
								} else {
									(v390, v391, v392, v393, v394, v395, v396) = (v133, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
									break 'b51;
								}
							}
							'l51: loop {
								'b64: {
									v397 = any(&v390);
									if v397 {
										v406 = clt_r(v391, v165);
										v407 = and_r(v390, v406);
										v408 = any(&v407);
										if v408 {
											'b74: {
												v412 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v391));
												v415 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v407, v412), 1);
												v416 = add_r(v412, splat(4u32 as u32));
												v419 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v407, v416), 1);
												v420 = add_r(v412, splat(12u32 as u32));
												v423 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v407, v420), 1);
												v425 = cne_r(v423, splat(0u32 as u32));
												v426 = and_r(v407, v425);
												v427 = bic_r(v407, v426);
												v428 = bic_r(v427, v132);
												v429 = any(&v428);
												if v429 {
													v432 = (words1(v165)[first(&v428)] as u32);
													v433 = (words1(v391)[first(&v428)] as u32);
													v434 = i4f6fbe47bd1ea936(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v428, v164, v432, v167, v433);
													(v445, v446, v447, v448, v449, v450, v451) = (v428, splat(0u32 as u32), v392, v393, v394, v395, v396);
													'l73: loop {
														v452 = any(&v445);
														if v452 {
															v455 = clt_r(v446, v419);
															v456 = and_r(v445, v455);
															v457 = any(&v456);
															if v457 {
																'b93: {
																	v462 = add_r(splat(v167 as u32), mul_r(splat(4u32 as u32), add_r(v415, v446)));
																	v465 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v456, v462), 1);
																	v466 = add_r(v465, splat(20u32 as u32));
																	v469 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v456, v466), 1);
																	v471 = ceq_r(v469, splat(0u32 as u32));
																	v472 = and_r(v456, v471);
																	v473 = bic_r(v456, v472);
																	v475 = ceq_r(v469, splat(2u32 as u32));
																	v476 = and_r(v473, v475);
																	v477 = bsl_r(v476, splat(3u32 as u32), splat(0u32 as u32));
																	v478 = orr_r(v472, v476);
																	v479 = bic_r(v473, v478);
																	v480 = add_r(v465, splat(16u32 as u32));
																	v483 = ld_u32(base_on(&v479, 0u64.wrapping_add((v164 as u64))), ix_on(v479, v480), 1);
																	v485 = ceq_r(v483, splat(4294967295u32 as u32));
																	v486 = bic_r(v479, v485);
																	v488 = bsl_r(v479, bsl_r(v486, splat(2u32 as u32), splat(1u32 as u32)), v477);
																	if v434 {
																		v492 = bsl_r(v456, ceq_r(v488, splat(3u32 as u32)), splat(if v434 { u32::MAX } else { 0 }));
																		v495 = v492;
																		break 'b93;
																	} else {
																		v495 = splat(if v434 { u32::MAX } else { 0 });
																		break 'b93;
																	}
																}
																'b104: {
																	v496 = v495;
																	v497 = and_r(v456, v496);
																	v498 = bic_r(v456, v497);
																	v499 = bic_r(v498, v132);
																	v500 = any(&v499);
																	if v500 {
																		'b111: {
																			v503 = ceq_r(v488, splat(0u32 as u32));
																			v504 = and_r(v499, v503);
																			v505 = bic_r(v499, v503);
																			v507 = bsl_r(v504, add_r(v447, splat(1u32 as u32)), v447);
																			v509 = ceq_r(v488, splat(1u32 as u32));
																			v510 = and_r(v505, v509);
																			v511 = bic_r(v505, v509);
																			v513 = bsl_r(v510, add_r(v448, splat(1u32 as u32)), v448);
																			v514 = ceq_r(v488, splat(2u32 as u32));
																			v515 = v514;
																			v516 = and_r(v511, v515);
																			v517 = bic_r(v511, v515);
																			v519 = bsl_r(v516, add_r(v449, splat(1u32 as u32)), v449);
																			v521 = bsl_r(v517, add_r(v450, splat(1u32 as u32)), v450);
																			v522 = and_r(v499, v515);
																			v523 = any(&v522);
																			if v523 {
																				'b118: {
																					v535 = add_r(add_r(v465, splat(48u32 as u32)), splat(4u32 as u32));
																					v538 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v522, v535), 1);
																					v539 = add_r(v465, splat(8u32 as u32));
																					v542 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v522, v539), 1);
																					v543 = ceq_r(v538, v542);
																					v544 = v543;
																					v545 = bic_r(v522, v544);
																					v546 = any(&v545);
																					if v546 {
																						v555 = (words1(v165)[first(&v545)] as u32);
																						v556 = (words1(v538)[first(&v545)] as u32);
																						v557 = (words1(v542)[first(&v545)] as u32);
																						v558 = i5681da0be10e99cc(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v545, v164, v555, v167, v556, v557);
																						v559 = bsl_r(v545, splat(if v558 { u32::MAX } else { 0 }), v543);
																						v562 = v559;
																						break 'b118;
																					} else {
																						v562 = v543;
																						break 'b118;
																					}
																				}
																				v563 = bsl_r(v522, v562, v514);
																				v549 = v563;
																				break 'b111;
																			} else {
																				v549 = v514;
																				break 'b111;
																			}
																		}
																		v550 = v549;
																		v551 = and_r(v499, v550);
																		v553 = bsl_r(v551, add_r(v451, splat(1u32 as u32)), v451);
																		(v526, v527, v528, v529, v530) = (v507, v513, v519, v521, v553);
																		break 'b104;
																	} else {
																		(v526, v527, v528, v529, v530) = (v447, v448, v449, v450, v451);
																		break 'b104;
																	}
																}
																v531 = bic_r(v456, v132);
																v532 = any(&v531);
																if v532 {
																	v566 = bsl_r(v531, add_r(v446, splat(1u32 as u32)), v446);
																	(v445, v446, v447, v448, v449, v450, v451) = (v531, v566, v526, v527, v528, v529, v530);
																	continue 'l73;
																} else {
																	(v437, v438, v439, v440, v441) = (v526, v527, v528, v529, v530);
																	break 'b74;
																}
															} else {
																(v437, v438, v439, v440, v441) = (v447, v448, v449, v450, v451);
																break 'b74;
															}
														} else {
															(v437, v438, v439, v440, v441) = (v447, v448, v449, v450, v451);
															break 'b74;
														}
													}
												} else {
													(v437, v438, v439, v440, v441) = (v392, v393, v394, v395, v396);
													break 'b74;
												}
											}
											v442 = bic_r(v407, v132);
											v443 = any(&v442);
											if v443 {
												v570 = bsl_r(v442, add_r(v391, splat(1u32 as u32)), v391);
												(v390, v391, v392, v393, v394, v395, v396) = (v442, v570, v437, v438, v439, v440, v441);
												continue 'l51;
											} else {
												(v399, v400, v401, v402, v403) = (v437, v438, v439, v441, v440);
												break 'b64;
											}
										} else {
											(v399, v400, v401, v402, v403) = (v392, v393, v394, v396, v395);
											break 'b64;
										}
									} else {
										(v399, v400, v401, v402, v403) = (v392, v393, v394, v396, v395);
										break 'b64;
									}
								}
								if v134 {
									v574 = add_r(splat(v169 as u32), mul_r(splat(4u32 as u32), v399));
									v576 = add_r(v574, mul_r(splat(4u32 as u32), v400));
									v578 = add_r(v576, mul_r(splat(4u32 as u32), v401));
									(v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593) = (v133, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v402, splat(0u32 as u32));
									'l75: loop {
										'b86: {
											v594 = any(&v581);
											if v594 {
												v604 = clt_r(v582, v165);
												v605 = and_r(v581, v604);
												v606 = any(&v605);
												if v606 {
													'b94: {
														v610 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v582));
														v613 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v605, v610), 1);
														v614 = add_r(v610, splat(4u32 as u32));
														v617 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v605, v614), 1);
														v618 = add_r(v610, splat(12u32 as u32));
														v621 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v605, v618), 1);
														v623 = cne_r(v621, splat(0u32 as u32));
														v624 = and_r(v605, v623);
														v625 = any(&v624);
														if v625 {
															v629 = bsl_r(v624, add_r(v583, splat(1u32 as u32)), v583);
															v630 = fla(cx.fp as u64 + 20144, 216);
															v631 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 216);
															v632 = iddcd5f090e1d6b17(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v624, v86, v631, v582, 0u32);
															v633 = lo::<1, 2>(v632);
															v634 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 216);
															v635 = iddcd5f090e1d6b17(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v624, v86, v634, v582, 1u32);
															v636 = lo::<1, 2>(v635);
															v637 = ceq_r(v584, splat(0u32 as u32));
															v639 = orr_r(v637, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v633.0[r]), vreinterpretq_s32_u32(v585.0[r])))));
															v640 = ceq_r(v633, v585);
															v644 = orr_r(v639, and_r(v640, clt_r(v636, v586)));
															v645 = and_r(v624, v644);
															v646 = bsl_r(v645, v633, v585);
															v647 = bsl_r(v645, v636, v586);
															v648 = bsl_r(v645, v621, v584);
															(v651, v652, v653, v654, v655) = (v624, v629, v648, v646, v647);
															break 'b94;
														} else {
															(v651, v652, v653, v654, v655) = (v57, v583, v584, v585, v586);
															break 'b94;
														}
													}
													'b106: {
														v656 = bic_r(v605, v651);
														v657 = bic_r(v656, v132);
														v658 = any(&v657);
														if v658 {
															v660 = (words1(v165)[first(&v657)] as u32);
															v661 = (words1(v582)[first(&v657)] as u32);
															v662 = i4f6fbe47bd1ea936(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v657, v164, v660, v167, v661);
															(v675, v676, v677, v678, v679, v680, v681, v682, v683) = (v657, splat(0u32 as u32), v587, v588, v589, v590, v591, v592, v593);
															'l105: loop {
																v684 = any(&v675);
																if v684 {
																	v687 = clt_r(v676, v617);
																	v688 = and_r(v675, v687);
																	v689 = any(&v688);
																	if v689 {
																		'b123: {
																			v692 = add_r(v613, v676);
																			v694 = add_r(splat(v167 as u32), mul_r(splat(4u32 as u32), v692));
																			v697 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v688, v694), 1);
																			v698 = add_r(v697, splat(24u32 as u32));
																			v701 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v688, v698), 1);
																			v702 = add_r(v697, splat(48u32 as u32));
																			v703 = add_r(v697, splat(20u32 as u32));
																			v706 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v688, v703), 1);
																			v708 = ceq_r(v706, splat(0u32 as u32));
																			v709 = and_r(v688, v708);
																			v710 = bic_r(v688, v709);
																			v712 = ceq_r(v706, splat(2u32 as u32));
																			v713 = and_r(v710, v712);
																			v714 = bsl_r(v713, splat(3u32 as u32), splat(0u32 as u32));
																			v715 = orr_r(v709, v713);
																			v716 = bic_r(v710, v715);
																			v717 = add_r(v697, splat(16u32 as u32));
																			v720 = ld_u32(base_on(&v716, 0u64.wrapping_add((v164 as u64))), ix_on(v716, v717), 1);
																			v722 = ceq_r(v720, splat(4294967295u32 as u32));
																			v723 = bic_r(v716, v722);
																			v725 = bsl_r(v716, bsl_r(v723, splat(2u32 as u32), splat(1u32 as u32)), v714);
																			if v662 {
																				v729 = bsl_r(v688, ceq_r(v725, splat(3u32 as u32)), splat(if v662 { u32::MAX } else { 0 }));
																				v732 = v729;
																				break 'b123;
																			} else {
																				v732 = splat(if v662 { u32::MAX } else { 0 });
																				break 'b123;
																			}
																		}
																		'b127: {
																			v733 = v732;
																			v734 = and_r(v688, v733);
																			v735 = bic_r(v688, v734);
																			v736 = bic_r(v735, v132);
																			v737 = any(&v736);
																			if v737 {
																				v739 = add_r(v697, splat(8u32 as u32));
																				v741 = add64(splat64(v164 as u64), cat_w(v739, R([vdupq_n_u32(0); 1])));
																				v742 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v736, v739), 1);
																				(v755, v756, v757) = (v736, splat(0u32 as u32), splat(4294967295u32 as u32));
																				'l126: loop {
																					'b134: {
																						v758 = any(&v755);
																						if v758 {
																							v786 = clt_r(v756, splat(8u32 as u32));
																							v789 = and_r(v786, ceq_r(v757, splat(4294967295u32 as u32)));
																							v790 = and_r(v755, v789);
																							v791 = any(&v790);
																							if v791 {
																								v794 = cne_r(v742, splat(0u32 as u32));
																								v795 = v794;
																								v796 = and_r(v790, v795);
																								v799 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v756)));
																								v802 = ld_u32(base_on(&v796, 0u64.wrapping_add((v164 as u64))), ix_on(v796, v799), 1);
																								v805 = and_r(v794, ceq_r(v802, v742));
																								v806 = and_r(v790, v805);
																								v807 = bsl_r(v806, v756, v757);
																								v808 = bic_r(v790, v132);
																								v809 = any(&v808);
																								if v809 {
																									v813 = bsl_r(v808, add_r(v756, splat(1u32 as u32)), v756);
																									(v755, v756, v757) = (v808, v813, v807);
																									continue 'l126;
																								} else {
																									v760 = v807;
																									break 'b134;
																								}
																							} else {
																								v760 = v757;
																								break 'b134;
																							}
																						} else {
																							v760 = v757;
																							break 'b134;
																						}
																					}
																					'b139: {
																						v761 = add_r(v697, splat(44u32 as u32));
																						{ let i = words1(v761); stj_u32(v736, v760, |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v765 = ceq_r(v760, splat(4294967295u32 as u32));
																						v766 = ceq_r(v725, splat(0u32 as u32));
																						v768 = and_r(v765, v766);
																						v769 = and_r(v736, v768);
																						v771 = bsl_r(v769, add_r(v677, splat(1u32 as u32)), v677);
																						v772 = add_r(v697, splat(28u32 as u32));
																						v774 = add64(splat64(v164 as u64), cat_w(v772, R([vdupq_n_u32(0); 1])));
																						v775 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v736, v772), 1);
																						v777 = cgt_r(v775, v678);
																						v778 = and_r(v736, v777);
																						v779 = ld_u32(base_on(&v778, 0u64.wrapping_add((v164 as u64))), ix_on(v778, v772), 1);
																						v780 = bsl_r(v778, v779, v678);
																						v781 = v766;
																						v782 = and_r(v736, v781);
																						v783 = bic_r(v736, v781);
																						v784 = any(&v782);
																						if v784 {
																							v817 = bsl_r(v782, add_r(v679, splat(1u32 as u32)), v679);
																							v819 = add_r(splat(v169 as u32), mul_r(splat(4u32 as u32), v679));
																							{ let i = words1(v819); stj_u32(v782, v692, |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v825 = v817;
																							break 'b139;
																						} else {
																							v825 = v679;
																							break 'b139;
																						}
																					}
																					'b144: {
																						v826 = any(&v783);
																						if v826 {
																							'b145: {
																								v829 = ceq_r(v725, splat(1u32 as u32));
																								v830 = and_r(v783, v829);
																								v831 = bic_r(v783, v829);
																								v832 = any(&v830);
																								if v832 {
																									v841 = bsl_r(v830, add_r(v680, splat(1u32 as u32)), v680);
																									v843 = add_r(v574, mul_r(splat(4u32 as u32), v680));
																									{ let i = words1(v843); stj_u32(v830, v692, |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									v849 = v841;
																									break 'b145;
																								} else {
																									v849 = v680;
																									break 'b145;
																								}
																							}
																							v850 = any(&v831);
																							if v850 {
																								'b158: {
																									v852 = ceq_r(v725, splat(2u32 as u32));
																									v853 = v852;
																									v854 = and_r(v831, v853);
																									v855 = any(&v854);
																									if v855 {
																										'b163: {
																											v858 = add_r(v702, splat(4u32 as u32));
																											v861 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v854, v858), 1);
																											v862 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v854, v739), 1);
																											v863 = ceq_r(v861, v862);
																											v864 = v863;
																											v865 = bic_r(v854, v864);
																											v866 = any(&v865);
																											if v866 {
																												v875 = (words1(v165)[first(&v865)] as u32);
																												v876 = (words1(v861)[first(&v865)] as u32);
																												v877 = (words1(v862)[first(&v865)] as u32);
																												v878 = i5681da0be10e99cc(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v865, v164, v875, v167, v876, v877);
																												v879 = bsl_r(v865, splat(if v878 { u32::MAX } else { 0 }), v863);
																												v882 = v879;
																												break 'b163;
																											} else {
																												v882 = v863;
																												break 'b163;
																											}
																										}
																										v883 = bsl_r(v854, v882, v852);
																										v869 = v883;
																										break 'b158;
																									} else {
																										v869 = v852;
																										break 'b158;
																									}
																								}
																								'b166: {
																									v870 = v869;
																									v871 = and_r(v831, v870);
																									v872 = bic_r(v831, v870);
																									v873 = any(&v871);
																									if v873 {
																										v886 = bsl_r(v871, add_r(v681, splat(1u32 as u32)), v681);
																										v888 = add_r(v576, mul_r(splat(4u32 as u32), v681));
																										{ let i = words1(v888); stj_u32(v871, v692, |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v894 = v886;
																										break 'b166;
																									} else {
																										v894 = v681;
																										break 'b166;
																									}
																								}
																								v895 = any(&v872);
																								if v895 {
																									'b171: {
																										v897 = and_r(v872, v853);
																										v898 = bic_r(v872, v853);
																										v899 = any(&v897);
																										if v899 {
																											v903 = bsl_r(v897, add_r(v682, splat(1u32 as u32)), v682);
																											v905 = add_r(v576, mul_r(splat(4u32 as u32), v682));
																											{ let i = words1(v905); stj_u32(v897, v692, |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v911 = v903;
																											break 'b171;
																										} else {
																											v911 = v682;
																											break 'b171;
																										}
																									}
																									v912 = any(&v898);
																									if v912 {
																										v915 = bsl_r(v898, add_r(v683, splat(1u32 as u32)), v683);
																										v917 = add_r(v578, mul_r(splat(4u32 as u32), v683));
																										{ let i = words1(v917); stj_u32(v898, v692, |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v835, v836, v837, v838) = (v849, v894, v911, v915);
																										break 'b144;
																									} else {
																										(v835, v836, v837, v838) = (v849, v894, v911, v683);
																										break 'b144;
																									}
																								} else {
																									(v835, v836, v837, v838) = (v849, v894, v682, v683);
																									break 'b144;
																								}
																							} else {
																								(v835, v836, v837, v838) = (v849, v681, v682, v683);
																								break 'b144;
																							}
																						} else {
																							(v835, v836, v837, v838) = (v680, v681, v682, v683);
																							break 'b144;
																						}
																					}
																					(v923, v924, v925) = (v736, splat(0u32 as u32), v702);
																					'l146: loop {
																						'b155: {
																							v926 = any(&v923);
																							if v926 {
																								v931 = clt_r(v924, v701);
																								v932 = and_r(v923, v931);
																								v933 = any(&v932);
																								if v933 {
																									v936 = add_r(v925, splat(8u32 as u32));
																									v939 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v932, v936), 1);
																									v944 = bsl_r(v932, add_r(v925, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v939)))), v925);
																									v945 = bic_r(v932, v132);
																									v946 = any(&v945);
																									if v946 {
																										v950 = bsl_r(v945, add_r(v924, splat(1u32 as u32)), v924);
																										(v923, v924, v925) = (v945, v950, v944);
																										continue 'l146;
																									} else {
																										v928 = v944;
																										break 'b155;
																									}
																								} else {
																									v928 = v925;
																									break 'b155;
																								}
																							} else {
																								v928 = v925;
																								break 'b155;
																							}
																						}
																						if v662 {
																							v953 = add_r(v928, splat(12u32 as u32));
																							v955 = add64(splat64(v164 as u64), cat_w(v953, R([vdupq_n_u32(0); 1])));
																							v956 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v736, v953), 1);
																							{ let i = words1(v953); stj_u32(v736, orr_r(v956, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v745, v746, v747, v748, v749, v750, v751) = (v771, v780, v825, v835, v836, v837, v838);
																							break 'b127;
																						} else {
																							(v745, v746, v747, v748, v749, v750, v751) = (v771, v780, v825, v835, v836, v837, v838);
																							break 'b127;
																						}
																					}
																				}
																			} else {
																				(v745, v746, v747, v748, v749, v750, v751) = (v677, v678, v679, v680, v681, v682, v683);
																				break 'b127;
																			}
																		}
																		v752 = bic_r(v688, v132);
																		v753 = any(&v752);
																		if v753 {
																			v962 = bsl_r(v752, add_r(v676, splat(1u32 as u32)), v676);
																			(v675, v676, v677, v678, v679, v680, v681, v682, v683) = (v752, v962, v745, v746, v747, v748, v749, v750, v751);
																			continue 'l105;
																		} else {
																			(v665, v666, v667, v668, v669, v670, v671) = (v745, v746, v747, v748, v749, v750, v751);
																			break 'b106;
																		}
																	} else {
																		(v665, v666, v667, v668, v669, v670, v671) = (v677, v678, v679, v680, v681, v682, v683);
																		break 'b106;
																	}
																} else {
																	(v665, v666, v667, v668, v669, v670, v671) = (v677, v678, v679, v680, v681, v682, v683);
																	break 'b106;
																}
															}
														} else {
															(v665, v666, v667, v668, v669, v670, v671) = (v587, v588, v589, v590, v591, v592, v593);
															break 'b106;
														}
													}
													v672 = bic_r(v605, v132);
													v673 = any(&v672);
													if v673 {
														v966 = bsl_r(v672, add_r(v582, splat(1u32 as u32)), v582);
														(v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593) = (v672, v966, v652, v653, v654, v655, v665, v666, v667, v668, v669, v670, v671);
														continue 'l75;
													} else {
														(v596, v597, v598, v599, v600, v601) = (v652, v666, v665, v653, v654, v655);
														break 'b86;
													}
												} else {
													(v596, v597, v598, v599, v600, v601) = (v583, v588, v587, v584, v585, v586);
													break 'b86;
												}
											} else {
												(v596, v597, v598, v599, v600, v601) = (v583, v588, v587, v584, v585, v586);
												break 'b86;
											}
										}
										if v134 {
											'b101: {
												v969 = v164.wrapping_add(476u64);
												v970 = (words1(v165)[first(&v133)] as u32);
												v971 = ib2a77883cb064055(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v133, v164, v970);
												(((v969 as u64)) as *mut u32).write_unaligned(v971);
												(((v164.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v596)[last(&v133)] as u32));
												(((v164.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v597)[last(&v133)] as u32));
												(((v164.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v399)[last(&v133)] as u32));
												(((v168 as u64)) as *mut u32).write_unaligned(v169);
												(((v164.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v400)[last(&v133)] as u32));
												(((v164.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v574)[last(&v133)] as u32));
												(((v164.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v401)[last(&v133)] as u32));
												(((v164.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v576)[last(&v133)] as u32));
												(((v164.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v403)[last(&v133)] as u32));
												(((v164.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v578)[last(&v133)] as u32));
												(((v164.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v598)[last(&v133)] as u32));
												(((v164.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v402)[last(&v133)] as u32));
												v997 = cne_r(v599, splat(0u32 as u32));
												v998 = and_r(v133, v997);
												v999 = any(&v998);
												if v999 {
													(((v164.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v599)[last(&v998)] as u32));
													(((v164.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v600)[last(&v998)] as i32));
													(((v164.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v601)[last(&v998)] as u32));
													break 'b101;
												} else {
													break 'b101;
												}
											}
											v1010 = v111.wrapping_add(412u64);
											v1012 = (((v164.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
											(((v1010 as u64)) as *mut u32).write_unaligned(v1012.wrapping_sub(320u32));
											v1016 = cne_r(v596, splat(0u32 as u32));
											v1017 = and_r(v133, v1016);
											v1018 = any(&v1017);
											if v1018 {
												v1020 = v111.wrapping_add(360u64);
												(((v1020 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v599))[last(&v1017)] as u32));
												return ;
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
						}
					}
				}
			}
		} else {
			return ;
		}
	}
}

/// `enc_sample`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i814f19c6ed3ce74e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v2: R<1>;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: u64;
	let mut v36: R<2>;
	let mut v37: i64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: R<2>;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: bool;
	let mut v73: R<2>;
	let mut v96: u32;
	let mut v97: u32;
	let mut v98: bool;
	let mut v103: u32;
	let mut v229: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v82: u64;
	let mut v83: u32;
	let mut v84: u64;
	let mut v85: u32;
	let mut v91: u32;
	let mut v93: u32;
	let mut v110: u32;
	let mut v113: i64;
	let mut v117: i64;
	let mut v118: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v128: i64;
	let mut v130: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v140: i64;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v164: u64;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: R<2>;
	let mut v175: u64;
	let mut v179: R<2>;
	let mut v180: u64;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v191: u64;
	let mut v198: u32;
	let mut v199: u32;
	let mut v200: R<1>;
	let mut v203: u64;
	let mut v204: u64;
	let mut v207: u64;
	let mut v211: u64;
	let mut v212: R<2>;
	let mut v216: u32;
	let mut v219: u32;
	let mut v224: u32;
	'b4: {
		v2 = k;
		v27 = a0.wrapping_add(248u64);
		v28 = (((v27 as u64)) as *const u64).read_unaligned();
		v29 = fla(cx.fp as u64 + 12800, 88);
		v30 = (cx.fp as u64 + 15616);
		i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v28, a4);
		v32 = (cx.fp as u64 + 29696);
		{ let f = [(v32 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v30 as u64) as *mut u8, 88); }
		cpy(at((cx.fp as u64 + 12800), iota(0), 88), [(v30 as u64); 16], &v2, 88);
		{ let i = words1(iota(0)); stj_u64(v2, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v36 = fla(cx.fp as u64 + 12808, 88);
		v37 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words1(iota(0)); stj_u64(v2, splat64(v37 as u64), |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v39 = fla(cx.fp as u64 + 12816, 88);
		v40 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
		{ let i = words1(iota(0)); stj_u64(v2, v40, |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v42 = add64(v29, splat64(40u64 as u64));
		v43 = (cx.fp as u64 + 26112);
		(((v43 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v46 = (cx.fp as u64 + 26120);
		(((v46 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v48 = (cx.fp as u64 + 26624);
		{ let f = [(v43 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v48 as u64) as *mut u8, 16); }
		v50 = (cx.fp as u64 + 18432);
		{ let f = [(v48 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v50 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), [(v50 as u64); 16], &v2, 16);
		v53 = add64(v29, splat64(56u64 as u64));
		(((v43 as u64)) as *mut u64).write_unaligned(0u64);
		(((v46 as u64)) as *mut i64).write_unaligned(v37);
		{ let f = [(v43 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v48 as u64) as *mut u8, 16); }
		v57 = (cx.fp as u64 + 18944);
		{ let f = [(v48 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v57 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), [(v57 as u64); 16], &v2, 16);
		v60 = fla(cx.fp as u64 + 12872, 88);
		{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v62 = fla(cx.fp as u64 + 12880, 88);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v64 = fla(cx.fp as u64 + 12884, 88);
		v65 = i61b9292c24b590ec(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a3);
		{ let i = words1(iota(0)); stj_u32(v2, splat(v65 as u32), |j| (((cx.fp as u64 + 12884)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		if ((0u32 < a3)) {
			v69 = 0u32;
			'l3: loop {
				'b9: {
					v70 = v69.checked_div(128u32).unwrap_or(0);
					v71 = any(&v2);
					if v71 {
						'b10: {
							v96 = v70.wrapping_mul(128u32);
							v97 = v69.wrapping_add(256u32);
							v98 = (v97 < a3);
							if v98 {
								v103 = v97;
								break 'b10;
							} else {
								v103 = a3;
								break 'b10;
							}
						}
						if ((v96 < v103)) {
							v79 = v70;
							'l17: loop {
								'b22: {
									v80 = (cx.fp as u64 + 26112);
									{ let f = [(v27 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v80 as u64) as *mut u8, 104); }
									v82 = (cx.fp as u64 + 26148);
									v83 = (((v82 as u64)) as *const u32).read_unaligned();
									v84 = (cx.fp as u64 + 26200);
									v85 = (((v84 as u64)) as *const u32).read_unaligned();
									v91 = v83.wrapping_add(a1.wrapping_mul(v85).wrapping_add(v79).wrapping_mul(6u32).wrapping_add(a2).wrapping_mul(64u32));
									v93 = a3.wrapping_sub(v79.wrapping_mul(128u32));
									if ((128u32 < v93)) {
										v110 = 128u32;
										break 'b22;
									} else {
										v110 = v93;
										break 'b22;
									}
								}
								'b25: {
									v113 = (((v28.wrapping_add(((v91 as u64))) as u64)) as *const i64).read_unaligned();
									v117 = (((v28.wrapping_add(((v91.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
									v118 = (cx.fp as u64 + 20992);
									v122 = (((v28.wrapping_add(((v91.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
									(((v118 as u64)) as *mut u64).write_unaligned(v122);
									v124 = (cx.fp as u64 + 21000);
									v128 = (((v28.wrapping_add(((v91.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
									(((v124 as u64)) as *mut i64).write_unaligned(v128);
									v130 = (cx.fp as u64 + 21504);
									v134 = (((v28.wrapping_add(((v91.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
									(((v130 as u64)) as *mut u64).write_unaligned(v134);
									v136 = (cx.fp as u64 + 21512);
									v140 = (((v28.wrapping_add(((v91.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
									(((v136 as u64)) as *mut i64).write_unaligned(v140);
									v142 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
									v144 = lt64s(splat64(v113 as u64), v142);
									v145 = bic_r(v2, v144);
									v146 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
									{ let i = words1(iota(0)); stj_u64(v2, bsl_w(v145, v146, splat64(v113 as u64)), |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v149 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
									v151 = lt64s(v149, splat64(v117 as u64));
									v152 = bic_r(v2, v151);
									v153 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
									{ let i = words1(iota(0)); stj_u64(v2, bsl_w(v152, v153, splat64(v117 as u64)), |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v156 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
									v158 = lt64s(v156, splat64(v113 as u64));
									v159 = bic_r(v2, v158);
									v160 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
									{ let i = words1(iota(0)); stj_u64(v2, bsl_w(v159, v160, splat64(v113 as u64)), |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v163 = fla(cx.fp as u64 + 22016, 16);
									v164 = (l64(v42)[first(&v2)] as u64);
									v166 = eq64(v42, splat64(v164 as u64));
									v167 = bic_r(v2, v166);
									v168 = any(&v167);
									if v168 {
										ic86306dd1ba6441f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v42, splat64(v118 as u64));
										v171 = fla(cx.fp as u64 + 27648, 16);
										cpy(at((cx.fp as u64 + 22016), iota(0), 16), at((cx.fp as u64 + 27648), iota(0), 16), &v2, 16);
										break 'b25;
									} else {
										i47ec761f83fdb7d4(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v164, v118);
										v175 = (cx.fp as u64 + 27648);
										cpy(at((cx.fp as u64 + 22016), iota(0), 16), [(v175 as u64); 16], &v2, 16);
										break 'b25;
									}
								}
								'b28: {
									cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64 + 22016), iota(0), 16), &v2, 16);
									v179 = fla(cx.fp as u64 + 22528, 16);
									v180 = (l64(v53)[first(&v2)] as u64);
									v182 = eq64(v53, splat64(v180 as u64));
									v183 = bic_r(v2, v182);
									v184 = any(&v183);
									if v184 {
										i0f127fdee437cd2b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v53, splat64(v130 as u64));
										v187 = fla(cx.fp as u64 + 27648, 16);
										cpy(at((cx.fp as u64 + 22528), iota(0), 16), at((cx.fp as u64 + 27648), iota(0), 16), &v2, 16);
										break 'b28;
									} else {
										iad5ca5f26ffb3204(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v180, v130);
										v191 = (cx.fp as u64 + 27648);
										cpy(at((cx.fp as u64 + 22528), iota(0), 16), [(v191 as u64); 16], &v2, 16);
										break 'b28;
									}
								}
								cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64 + 22528), iota(0), 16), &v2, 16);
								v198 = (((v28.wrapping_add(((v91.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
								v199 = (v198 & 65535u32);
								v200 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
								{ let i = words1(iota(0)); stj_u32(v2, add_r(v200, splat(v199 as u32)), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
								v203 = (v110 as u64);
								v204 = (v117 as u64);
								v207 = (v204.wrapping_sub(((v113 as u64))).leading_zeros() as u64);
								v211 = v203.wrapping_mul(((64u32.wrapping_sub(((v207 as u32))) as u64)));
								v212 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
								{ let i = words1(iota(0)); stj_u64(v2, add64(v212, splat64(v211 as u64)), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
								if v71 {
									v216 = v79.wrapping_add(1u32);
									if v71 {
										'b35: {
											v219 = v216.wrapping_mul(128u32);
											if v98 {
												v224 = v97;
												break 'b35;
											} else {
												v224 = a3;
												break 'b35;
											}
										}
										if ((v219 < v224)) {
											v79 = v216;
											continue 'l17;
										} else {
											break 'b9;
										}
									} else {
										break 'b9;
									}
								} else {
									break 'b9;
								}
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				if v71 {
					v229 = v69.wrapping_add(2048u32);
					if v71 {
						if ((v229 < a3)) {
							v69 = v229;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v73 = fla(cx.fp as u64 + 23040, 88);
	cpy(at((cx.fp as u64 + 23040), iota(0), 88), at((cx.fp as u64 + 12800), iota(0), 88), &v2, 88);
	return ;
}

/// `text_hex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8161bbe5cdebe789(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v11: R<1>;
	let mut v13: u32;
	let mut v22: u8;
	let mut v30: u32;
	let mut v27: u32;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v42: u64;
	let mut v50: R<1>;
	let mut v51: u64;
	let mut v52: u32;
	let mut v45: u8;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: R<1>;
	let mut v55: u32;
	let mut v64: u32;
	let mut v61: u32;
	let mut v67: u32;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v79: R<1>;
	let mut v80: u32;
	let mut v81: u64;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v90: u32;
	'b5: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		if ((a1 < a2)) {
			v22 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
			if ((((v22 as i32)) == (43i64 as i32))) {
				v27 = a1.wrapping_add(1u32);
				v30 = v27;
				break 'b5;
			} else {
				v30 = a1;
				break 'b5;
			}
		} else {
			v30 = a1;
			break 'b5;
		}
	}
	'b8: {
		if ((v30 == a2)) {
			v36 = 4294967295u32;
			break 'b8;
		} else {
			'b12: {
				if ((v30 < a2)) {
					(v38, v39, v40, v41, v42) = (v4, v30, v13, v11, 0u64);
					'l11: loop {
						'b15: {
							v45 = (((base_on(&v38, (a0.wrapping_add(((v39 as u64))) as u64)) as u64)) as *const u8).read_unaligned();
							v46 = (v45 as u32);
							v47 = v46.wrapping_sub(48u32);
							if ((v47 < 10u32)) {
								v64 = v47;
								break 'b15;
							} else {
								v61 = ((v46 | 32u32)).wrapping_sub(97u32);
								if ((v61 < 6u32)) {
									v67 = v61.wrapping_add(10u32);
									v64 = v67;
									break 'b15;
								} else {
									v64 = 16u32;
									break 'b15;
								}
							}
						}
						'b20: {
							if ((v64 == 16u32)) {
								v70 = if any(&v38) { 4294967295u32 } else { v40 };
								v71 = orr_r(v41, v38);
								(v79, v80, v81) = (v71, v70, v42);
								break 'b20;
							} else {
								v73 = v42.wrapping_mul(16u64);
								v76 = if any(&v38) { v73.wrapping_add(((v64 as u64))) } else { v42 };
								if ((v76 > 4294967295u64)) {
									v85 = if any(&v38) { 4294967295u32 } else { v40 };
									v86 = orr_r(v41, v38);
									(v79, v80, v81) = (v86, v85, v76);
									break 'b20;
								} else {
									(v79, v80, v81) = (v41, v40, v76);
									break 'b20;
								}
							}
						}
						v82 = bic_r(v38, v79);
						v83 = any(&v82);
						if v83 {
							v90 = if any(&v82) { v39.wrapping_add(1u32) } else { v39 };
							if v83 {
								if ((v90 < a2)) {
									(v38, v39, v40, v41, v42) = (v82, v90, v80, v79, v81);
									continue 'l11;
								} else {
									(v50, v51, v52) = (v79, v81, v80);
									break 'b12;
								}
							} else {
								(v50, v51, v52) = (v79, v81, v80);
								break 'b12;
							}
						} else {
							(v50, v51, v52) = (v79, v81, v80);
							break 'b12;
						}
					}
				} else {
					(v50, v51, v52) = (v11, 0u64, v13);
					break 'b12;
				}
			}
			v53 = bic_r(v4, v50);
			v55 = if any(&v53) { ((v51 as u32)) } else { v52 };
			v36 = v55;
			break 'b8;
		}
	}
	return v36;
}

/// `seq_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8170c066dd7211b0(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) {
	let mut v0: R<1>;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v33: u32;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v54: u32;
	let mut v57: u64;
	let mut v65: u64;
	let mut v67: u64;
	'b3: {
		v0 = k;
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		v28 = (cx.fp as u64 + 3840);
		if ((a2 == 0u32)) {
			v33 = 3u32;
			break 'b3;
		} else {
			v33 = 4u32;
			break 'b3;
		}
	}
	(((v28 as u64)) as *mut u32).write_unaligned(v33);
	v35 = (cx.fp as u64 + 3844);
	(((v35 as u64)) as *mut u32).write_unaligned(a1);
	v37 = (cx.fp as u64 + 3848);
	(((v37 as u64)) as *mut u32).write_unaligned(a2);
	v39 = (cx.fp as u64 + 3852);
	(((v39 as u64)) as *mut u32).write_unaligned(a1);
	v41 = (cx.fp as u64 + 3856);
	(((v41 as u64)) as *mut u32).write_unaligned(0u32);
	v43 = (cx.fp as u64 + 3860);
	v54 = (((v17.wrapping_add(((v21.wrapping_add(v19.wrapping_add(a1).wrapping_mul(v23).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v43 as u64)) as *mut u32).write_unaligned(v54.wrapping_add(a2));
	v57 = (cx.fp as u64 + 3864);
	(((v57 as u64)) as *mut u32).write_unaligned(v25.wrapping_add(2u32.wrapping_mul(a1).wrapping_add(a2).wrapping_mul(v27).wrapping_add(0u32).wrapping_mul(64u32)));
	v65 = (cx.fp as u64 + 3868);
	(((v65 as u64)) as *mut u32).write_unaligned(64u32);
	v67 = (cx.fp as u64 + 5120);
	{ let f = [(v28 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v67 as u64) as *mut u8, 32); }
	return ;
}

/// `clif_f16_columns`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81945b3ffeb5400f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v12: u32;
	v0 = k;
	v12 = (((a1.wrapping_add((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v12;
}

/// `xt_of`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81f4a9d36bcc26ba(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: u64) {
	let mut v0: R<1>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	v0 = k;
	v9 = fla(cx.fp as u64 + 8192, 280);
	ie787daee6d4403e1(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v0, a0, a1, a2, a3, a4, a5, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
	v11 = fla(cx.fp as u64 + 45568, 280);
	cpy(at((cx.fp as u64 + 8192), iota(0), 280), at((cx.fp as u64 + 45568), iota(0), 280), &v0, 280);
	v13 = fla(cx.fp as u64 + 17408, 280);
	cpy(at((cx.fp as u64 + 17408), iota(0), 280), at((cx.fp as u64 + 8192), iota(0), 280), &v0, 280);
	return ;
}

/// `drop_parts_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i821a7f1f28c5c4d0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 37376);
	{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v113 = (((v70.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words1(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_xbound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8243ef8f425486d7(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v74: bool;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v168: R<2>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: u64;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v274: R<2>;
	let mut v278: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: u64;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v198: R<2>;
	let mut v202: R<2>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v331: R<2>;
	let mut v332: u64;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v340: R<2>;
	let mut v344: R<2>;
	let mut v352: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v358: bool;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: u64;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v360: R<1>;
	let mut v378: R<2>;
	let mut v382: R<2>;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v389: R<2>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	'b5: {
		v1 = k;
		v12 = 0u32;
		v24 = (l64(a0)[first(&v1)] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = add64(a0, splat64(184u64 as u64));
			v31 = lda_u64(v30, v1);
			v32 = add64(a0, splat64(176u64 as u64));
			v33 = lda_u64(v32, v1);
			v37 = lda_u32(add64(v33, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v38 = ie60b68e2575bb58b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v1, v31, v37);
			v39 = lda_u64(v32, v1);
			v41 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
			v43 = lda_u32(add64(v39, v41), v1);
			v45 = and_r(R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v47 = ceq_r(v38, splat(4294967295u32 as u32));
			v48 = and_r(v1, v47);
			v49 = bic_r(v1, v48);
			v50 = any(&v49);
			if v50 {
				'b10: {
					v57 = ceq_r(v45, splat(2u32 as u32));
					v58 = and_r(v49, v57);
					v59 = bic_r(v49, v57);
					v60 = any(&v58);
					if v60 {
						'b11: {
							v63 = lda_u64(v30, v58);
							v64 = add64(a0, splat64(208u64 as u64));
							v65 = ib9ff90ecd59a6e97(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v58, v63, v64, v38);
							v67 = cne_r(v65, splat(4294967295u32 as u32));
							v68 = and_r(v58, v67);
							v69 = any(&v68);
							if v69 {
								v76 = fla(cx.fp as u64 + 35840, 48);
								cpy(at((cx.fp as u64 + 35840), iota(0), 48), l64(v64), &v68, 48);
								v78 = fla(cx.fp as u64 + 35848, 48);
								v79 = ld_u64(((cx.fp as u64 + 35848)) as *const u8, iota(0), 48);
								v84 = lda_u32(add64(v79, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v65)), R([vdupq_n_u32(0); 1]))), v68);
								v85 = i23b8d26362f67cda(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v68, v64, v65);
								v87 = clt_r(v84, v85);
								v88 = bic_r(v68, v87);
								v91 = bsl_r(v68, bsl_r(v88, splat(0u32 as u32), sub_r(v85, v84)), splat(0u32 as u32));
								v92 = orr_r(v48, v68);
								(v95, v96) = (v92, v91);
								break 'b11;
							} else {
								(v95, v96) = (v48, splat(0u32 as u32));
								break 'b11;
							}
						}
						v97 = bic_r(v58, v95);
						v98 = any(&v97);
						if v98 {
							v100 = fla(cx.fp as u64 + 35840, 48);
							cpy(at((cx.fp as u64 + 35840), iota(0), 48), l64(v64), &v97, 48);
							v102 = fla(cx.fp as u64 + 35872, 48);
							v103 = ld_u32(((cx.fp as u64 + 35872)) as *const u8, iota(0), 48);
							v104 = cle_r(v103, splat(1u32 as u32));
							v105 = v104;
							v106 = bic_r(v97, v105);
							v107 = fla(cx.fp as u64 + 35876, 48);
							v108 = ld_u32(((cx.fp as u64 + 35876)) as *const u8, iota(0), 48);
							v112 = ceq_r(orr_r(v104, ceq_r(v108, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
							v113 = and_r(v97, v112);
							v114 = bsl_r(v113, splat(0u32 as u32), v96);
							v115 = orr_r(v95, v113);
							(v72, v73) = (v114, v115);
							break 'b10;
						} else {
							(v72, v73) = (v96, v95);
							break 'b10;
						}
					} else {
						(v72, v73) = (splat(0u32 as u32), v48);
						break 'b10;
					}
				}
				'b18: {
					v74 = any(&v59);
					if v74 {
						'b19: {
							v118 = add64(a0, splat64(192u64 as u64));
							v119 = lda_u64(v118, v59);
							v120 = lda_u64(v118, v59);
							v122 = lda_u32(add64(a0, splat64(200u64 as u64)), v59);
							v124 = lda_u32(add64(v120, splat64(324u64 as u64)), v59);
							v131 = lda_u32(add64(v119, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v124, v122), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v59);
							v133 = i52d1e92cd3421eb6(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v59, a0, v38, v45, v131);
							v134 = lda_u64(v30, v59);
							v136 = iec458e9151cd08c6(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v59, v134, add64(a0, splat64(208u64 as u64)), v38);
							v138 = cne_r(v136, splat(4294967295u32 as u32));
							v139 = and_r(v59, v138);
							v140 = bic_r(v59, v138);
							v141 = any(&v139);
							if v141 {
								v149 = i6bfa0083cbc56494(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v139, a0, a1, v136);
								v152 = v149;
								break 'b19;
							} else {
								v152 = splat(v12 as u32);
								break 'b19;
							}
						}
						v153 = bsl_r(v140, splat(0u32 as u32), v152);
						v155 = ceq_r(v133, splat(4294967295u32 as u32));
						v156 = and_r(v59, v155);
						v157 = bsl_r(v156, v153, v72);
						v158 = orr_r(v73, v156);
						v159 = bic_r(v59, v158);
						v160 = any(&v159);
						if v160 {
							'b31: {
								v162 = ceq_r(v45, splat(4u32 as u32));
								v163 = v162;
								v164 = and_r(v159, v163);
								v165 = any(&v164);
								if v165 {
									v168 = lda_u64(v30, v164);
									v175 = lda_u32(add64(v168, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v38), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v164);
									v177 = bsl_r(v164, ceq_r(v175, splat(4294967295u32 as u32)), v162);
									v180 = v177;
									break 'b31;
								} else {
									v180 = v162;
									break 'b31;
								}
							}
							v181 = v180;
							v182 = and_r(v159, v181);
							v183 = bsl_r(v182, splat(0u32 as u32), v157);
							v184 = orr_r(v158, v182);
							v185 = bic_r(v159, v184);
							v186 = any(&v185);
							if v186 {
								'b44: {
									v188 = fla(cx.fp as u64 + 10496, 368);
									v189 = fla(cx.fp as u64 + 22272, 368);
									v190 = (l64(a0)[first(&v185)] as u64);
									v192 = eq64(a0, splat64(v190 as u64));
									v193 = bic_r(v185, v192);
									v194 = any(&v193);
									if v194 {
										i8603e9ba6286fe03(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, a0, a1, v38, v133);
										v198 = fla(cx.fp as u64 + 70656, 368);
										cpy(at((cx.fp as u64 + 22272), iota(0), 368), at((cx.fp as u64 + 70656), iota(0), 368), &v185, 368);
										break 'b44;
									} else {
										ibd4e19bb254bc060(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, v190, a1, v38, v133);
										v202 = fla(cx.fp as u64 + 70656, 368);
										cpy(at((cx.fp as u64 + 22272), iota(0), 368), at((cx.fp as u64 + 70656), iota(0), 368), &v185, 368);
										break 'b44;
									}
								}
								cpy(at((cx.fp as u64 + 10496), iota(0), 368), at((cx.fp as u64 + 22272), iota(0), 368), &v185, 368);
								i72a523f69dd97823(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, a0, v188, v38, v136);
								v207 = iec64450d7147b357(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, v188);
								v209 = bsl_r(v185, add_r(v207, v153), v183);
								v210 = orr_r(v184, v185);
								(v144, v145) = (v210, v209);
								break 'b18;
							} else {
								(v144, v145) = (v184, v183);
								break 'b18;
							}
						} else {
							(v144, v145) = (v158, v157);
							break 'b18;
						}
					} else {
						(v144, v145) = (v73, v72);
						break 'b18;
					}
				}
				v146 = bic_r(v49, v144);
				v147 = any(&v146);
				if v147 {
					'b30: {
						v212 = lda_u64(v30, v146);
						v213 = mul_r(splat(8u32 as u32), v38);
						v219 = lda_u32(add64(v212, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v213, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v146);
						v220 = lda_u64(v30, v146);
						v226 = lda_u32(add64(v220, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v213, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v146);
						v227 = i7c1b6a5b56905bc6(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, a0, v219);
						v228 = lda_u64(v32, v146);
						v230 = lda_u32(add64(v228, v41), v146);
						v234 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v230.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
						v235 = bic_r(v146, v234);
						v236 = bsl_r(v235, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
						v237 = id70b0ac3d0243ca2(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, a0);
						v238 = add64(a0, splat64(208u64 as u64));
						v239 = i70e0705646897fe5(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, v238, v236, v237);
						v241 = i70e0705646897fe5(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, v238, sub_r(R([vdupq_n_u32(0); 1]), v236), v237);
						v243 = ceq_r(v226, splat(4294967295u32 as u32));
						v244 = and_r(v146, v243);
						v245 = any(&v244);
						if v245 {
							v248 = ceq_r(v219, splat(4294967295u32 as u32));
							v251 = orr_r(v248, ceq_r(v241, R([vdupq_n_u32(0); 1])));
							v252 = and_r(v244, v251);
							v253 = bsl_r(v252, splat(0u32 as u32), v145);
							v254 = orr_r(v144, v252);
							v255 = bic_r(v244, v254);
							v256 = any(&v255);
							if v256 {
								'b38: {
									v264 = fla(cx.fp as u64 + 11520, 368);
									v265 = fla(cx.fp as u64 + 23296, 368);
									v266 = (l64(a0)[first(&v255)] as u64);
									v268 = eq64(a0, splat64(v266 as u64));
									v269 = bic_r(v255, v268);
									v270 = any(&v269);
									if v270 {
										i0fd7b0dc4b7c3014(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v255, a0, v219);
										v274 = fla(cx.fp as u64 + 53760, 368);
										cpy(at((cx.fp as u64 + 23296), iota(0), 368), at((cx.fp as u64 + 53760), iota(0), 368), &v255, 368);
										break 'b38;
									} else {
										i3c5fed7401b6b61e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v255, v266, v219);
										v278 = fla(cx.fp as u64 + 53760, 368);
										cpy(at((cx.fp as u64 + 23296), iota(0), 368), at((cx.fp as u64 + 53760), iota(0), 368), &v255, 368);
										break 'b38;
									}
								}
								cpy(at((cx.fp as u64 + 11520), iota(0), 368), at((cx.fp as u64 + 23296), iota(0), 368), &v255, 368);
								v282 = iec64450d7147b357(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v255, v264);
								v283 = bsl_r(v255, v282, v253);
								v284 = orr_r(v254, v255);
								(v259, v260) = (v284, v283);
								break 'b30;
							} else {
								(v259, v260) = (v254, v253);
								break 'b30;
							}
						} else {
							(v259, v260) = (v144, v145);
							break 'b30;
						}
					}
					v261 = bic_r(v146, v259);
					v262 = any(&v261);
					if v262 {
						'b43: {
							v286 = v239;
							v287 = and_r(v261, v286);
							v288 = bic_r(v261, v286);
							v289 = any(&v287);
							if v289 {
								v292 = i7c1b6a5b56905bc6(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v287, a0, v226);
								v293 = sub_r(v292, v227);
								v296 = v293;
								break 'b43;
							} else {
								v296 = splat(v12 as u32);
								break 'b43;
							}
						}
						v297 = bsl_r(v288, splat(0u32 as u32), v296);
						v298 = ceq_r(v219, splat(4294967295u32 as u32));
						v301 = orr_r(v298, ceq_r(v241, R([vdupq_n_u32(0); 1])));
						v302 = and_r(v261, v301);
						v303 = bsl_r(v302, v297, v260);
						v304 = orr_r(v259, v302);
						v305 = bic_r(v261, v304);
						v306 = any(&v305);
						if v306 {
							(v310, v311) = (v305, v226);
							'l47: loop {
								'b52: {
									v312 = any(&v310);
									if v312 {
										v323 = cne_r(v311, splat(4294967295u32 as u32));
										v326 = and_r(v323, cne_r(v311, v219));
										v327 = and_r(v310, v326);
										v328 = any(&v327);
										if v328 {
											'b57: {
												v331 = fla(cx.fp as u64 + 12032, 80);
												v332 = (l64(a0)[first(&v327)] as u64);
												v334 = eq64(a0, splat64(v332 as u64));
												v335 = bic_r(v327, v334);
												v336 = any(&v335);
												if v336 {
													id71e5632ebc0cf52(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v327, a0, v311);
													v340 = fla(cx.fp as u64 + 44544, 80);
													cpy(at((cx.fp as u64 + 12032), iota(0), 80), at((cx.fp as u64 + 44544), iota(0), 80), &v327, 80);
													break 'b57;
												} else {
													ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v327, v332, v311);
													v344 = fla(cx.fp as u64 + 44544, 80);
													cpy(at((cx.fp as u64 + 12032), iota(0), 80), at((cx.fp as u64 + 44544), iota(0), 80), &v327, 80);
													break 'b57;
												}
											}
											v348 = ld_u32(((cx.fp as u64 + 12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
											v349 = bsl_r(v327, v348, v311);
											v350 = bic_r(v327, v304);
											(v310, v311) = (v350, v349);
											continue 'l47;
										} else {
											break 'b52;
										}
									} else {
										break 'b52;
									}
								}
								v315 = cne_r(v311, v219);
								v316 = and_r(v305, v315);
								v318 = bsl_r(v316, add_r(v297, v227), v303);
								v319 = orr_r(v304, v316);
								v320 = bic_r(v305, v319);
								v321 = any(&v320);
								if v321 {
									v352 = bsl_r(v320, v226, v311);
									(v355, v356, v357) = (v320, v352, v297);
									'l58: loop {
										'b63: {
											v358 = any(&v355);
											if v358 {
												v363 = cne_r(v356, v219);
												v364 = and_r(v355, v363);
												v365 = any(&v364);
												if v365 {
													'b66: {
														v368 = fla(cx.fp as u64 + 12032, 80);
														v369 = fla(cx.fp as u64 + 14592, 80);
														v370 = (l64(a0)[first(&v364)] as u64);
														v372 = eq64(a0, splat64(v370 as u64));
														v373 = bic_r(v364, v372);
														v374 = any(&v373);
														if v374 {
															id71e5632ebc0cf52(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v364, a0, v356);
															v378 = fla(cx.fp as u64 + 44544, 80);
															cpy(at((cx.fp as u64 + 14592), iota(0), 80), at((cx.fp as u64 + 44544), iota(0), 80), &v364, 80);
															break 'b66;
														} else {
															ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v364, v370, v356);
															v382 = fla(cx.fp as u64 + 44544, 80);
															cpy(at((cx.fp as u64 + 14592), iota(0), 80), at((cx.fp as u64 + 44544), iota(0), 80), &v364, 80);
															break 'b66;
														}
													}
													cpy(at((cx.fp as u64 + 12032), iota(0), 80), at((cx.fp as u64 + 14592), iota(0), 80), &v364, 80);
													v386 = if7c1dd5b07e0a47f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v364, v368);
													v388 = bsl_r(v364, add_r(v357, v386), v357);
													v389 = fla(cx.fp as u64 + 12084, 80);
													v390 = ld_u32(((cx.fp as u64 + 12084)) as *const u8, iota(0), 80);
													v391 = bsl_r(v364, v390, v356);
													v392 = bic_r(v364, v319);
													(v355, v356, v357) = (v392, v391, v388);
													continue 'l58;
												} else {
													break 'b63;
												}
											} else {
												break 'b63;
											}
										}
										v360 = bsl_r(v320, v357, v318);
										v54 = v360;
										break 'b5;
									}
								} else {
									v54 = v318;
									break 'b5;
								}
							}
						} else {
							v54 = v303;
							break 'b5;
						}
					} else {
						v54 = v260;
						break 'b5;
					}
				} else {
					v54 = v145;
					break 'b5;
				}
			} else {
				v54 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v52 = i9dd2241d2247c908(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v24, a1);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `rr_string`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82bd54ccaa5a87e2(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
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
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v68: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v89: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = (l64(a2)[first(&v2)] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = fla(cx.fp as u64 + 768, 24);
				v23 = fla(cx.fp as u64 + 1536, 24);
				v24 = any(&v14);
				if v24 {
					i6153cf91e08f0f32(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1);
					v31 = fla(cx.fp as u64 + 5120, 24);
					cpy(at((cx.fp as u64 + 1536), iota(0), 24), at((cx.fp as u64 + 5120), iota(0), 24), &v2, 24);
					break 'b6;
				} else {
					i840fc2dd7384d439(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v11, a1);
					v35 = fla(cx.fp as u64 + 5120, 24);
					cpy(at((cx.fp as u64 + 1536), iota(0), 24), at((cx.fp as u64 + 5120), iota(0), 24), &v2, 24);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 768), iota(0), 24), at((cx.fp as u64 + 1536), iota(0), 24), &v2, 24);
			v39 = i6c61d9f18087fd13(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, a1);
			v41 = cne_r(and_r(v39, splat(65535u32 as u32)), splat(46u32 as u32));
			v42 = v41;
			v43 = bic_r(v2, v42);
			v44 = fla(cx.fp as u64 + 780, 24);
			v45 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
			v46 = fla(cx.fp as u64 + 776, 24);
			v47 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
			v50 = orr_r(v41, clt_r(sub_r(v45, v47), splat(2u32 as u32)));
			v51 = v50;
			v52 = bic_r(v2, v51);
			v53 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
			v54 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
			v57 = lda_u8(add64(v53, cat_w(v54, R([vdupq_n_u32(0); 1]))), v52);
			v60 = orr_r(v50, cne_r(v57, splat((34i64 as i32) as u32)));
			v61 = v60;
			v62 = bic_r(v2, v61);
			v63 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
			v64 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
			v68 = lda_u8(add64(v63, cat_w(sub_r(v64, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))), v62);
			v72 = orr_r(v60, cne_r(v68, splat((34i64 as i32) as u32)));
			v73 = and_r(v2, v72);
			v74 = bic_r(v2, v73);
			v75 = any(&v74);
			if v75 {
				v77 = fla(cx.fp as u64 + 2304, 24);
				zro(at((cx.fp as u64 + 2304), iota(0), 24), &v74, 24);
				v79 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
				{ let i = words1(iota(0)); stj_u64(v74, v79, |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v81 = fla(cx.fp as u64 + 2312, 24);
				v82 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
				{ let i = words1(iota(0)); stj_u32(v74, add_r(v82, splat(1u32 as u32)), |j| (((cx.fp as u64 + 2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v85 = fla(cx.fp as u64 + 2316, 24);
				v86 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
				{ let i = words1(iota(0)); stj_u32(v74, sub_r(v86, splat(1u32 as u32)), |j| (((cx.fp as u64 + 2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v89 = fla(cx.fp as u64 + 2320, 24);
				{ let i = words1(iota(0)); stj_u8(v74, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				cpy(l64(a2), at((cx.fp as u64 + 2304), iota(0), 24), &v74, 24);
				v92 = i63011b5f03bd4b77(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v74, v77);
				v93 = bsl_r(v74, v92, splat(if false { u32::MAX } else { 0 }));
				v28 = v93;
				break 'b5;
			} else {
				v28 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v26 = i9e279f173987b8a3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, v15);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `merge_sketch_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82d97ee4db372c8a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	'b3: {
		v3 = k;
		v9 = fla(cx.fp as u64 + 7424, 216);
		v10 = fla(cx.fp as u64 + 14336, 216);
		if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 46080, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v15 = fla(cx.fp as u64 + 21248, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v17);
		v19 = fla(cx.fp as u64 + 7636, 216);
		v20 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v21 = fla(cx.fp as u64 + 23296, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v3, v23);
		v25 = any(&v24);
		if v25 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, v18, v20);
			v32 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
		v36 = (((v16 as u64)) as *const u32).read_unaligned();
		v37 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v36);
		v38 = fla(cx.fp as u64 + 26112, 64);
		cpy(at((cx.fp as u64 + 26112), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
		v40 = ld_u64(((cx.fp as u64 + 26112)) as *const u8, iota(0), 64);
		v42 = lda_u32(add64(v40, splat64(8u64 as u64)), v3);
		v44 = cne_r(v42, splat(0u32 as u32));
		v45 = bic_r(v3, v44);
		v46 = any(&v45);
		if v46 {
			v48 = fla(cx.fp as u64 + 26112, 216);
			cpy(at((cx.fp as u64 + 26112), iota(0), 216), at((cx.fp as u64 + 7424), iota(0), 216), &v45, 216);
			v50 = fla(cx.fp as u64 + 26296, 216);
			v51 = ld_u64(((cx.fp as u64 + 26296)) as *const u8, iota(0), 216);
			v53 = lda_u32(add64(v51, splat64(0u64 as u64)), v45);
			v54 = bsl_r(v45, v53, splat(0u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `wv_ours`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82fa3afbb2048890(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: u32;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v47: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: u32;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	'b5: {
		v1 = k;
		v13 = a2.wrapping_add(324u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v14 as u32), a3), splat(0u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v18), 1);
		v23 = ceq_r(v21, splat(4294967295u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = (((v13 as u64)) as *const u32).read_unaligned();
				v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v28 as u32), a3), splat(0u32 as u32))));
				v35 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v25, v32), 1);
				v36 = i8e3211e560709fda(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, v35, a4);
				v37 = (a5 == 6u32);
				if v37 {
					v47 = splat(if v37 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v43 = i5b43cad45b912764(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, v36);
					v45 = bsl_r(v25, cne_r(v43, splat(a5 as u32)), splat(if v37 { u32::MAX } else { 0 }));
					v47 = v45;
					break 'b6;
				}
			}
			'b9: {
				v48 = v47;
				v49 = bic_r(v25, v48);
				v50 = any(&v49);
				if v50 {
					v52 = (((v13 as u64)) as *const u32).read_unaligned();
					v56 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v52 as u32), a3), splat(0u32 as u32))));
					v59 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v49, v56), 1);
					v60 = idd0228e56226f6a4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v49, a0, a1, v59);
					v62 = bsl_r(v49, ceq_r(v60, R([vdupq_n_u32(0); 1])), v47);
					v65 = v62;
					break 'b9;
				} else {
					v65 = v47;
					break 'b9;
				}
			}
			v66 = v65;
			v67 = and_r(v25, v66);
			v68 = orr_r(v24, v67);
			v69 = bic_r(v25, v68);
			v70 = bsl_r(v69, v36, splat(4294967295u32 as u32));
			v40 = v70;
			break 'b5;
		} else {
			v40 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v40;
}

/// `wv_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83877de8aae354ca(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v19: u32;
	let mut v25: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v42: bool;
	let mut v40: bool;
	let mut v49: u32;
	let mut v46: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v74: R<1>;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v78: bool;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v110: u32;
	let mut v121: u32;
	let mut v135: u32;
	let mut v133: u32;
	let mut v147: u32;
	let mut v138: u32;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v25 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v25.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v33 = ie44c73a2d1fb6cbc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v32, a4);
		v35 = a0.wrapping_add(((v33 as u64)));
		v36 = (((v35 as u64)) as *const u32).read_unaligned();
		v37 = (v36 == 6u32);
		if v37 {
			v42 = v37;
			break 'b3;
		} else {
			v40 = (v36 == 8u32);
			v42 = v40;
			break 'b3;
		}
	}
	'b6: {
		if ((!v42)) {
			v49 = 4294967295u32;
			break 'b6;
		} else {
			v46 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((v46 == 8u32)) {
				v49 = 4294967294u32;
				break 'b6;
			} else {
				'b11: {
					v52 = i6fc1892b4b70f4cf(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v32);
					if ((v52 == 0u32)) {
						v56 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
						v61 = (((a0.wrapping_add(((v56.wrapping_add(4u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
						v65 = (((a0.wrapping_add(((v61.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
						(v74, v75, v76, v77) = (v2, v65, v19, 4294967295u32);
						break 'b11;
					} else {
						v70 = (((a0.wrapping_add(((v33.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v71 = i0130cf6b9bd99b69(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v70);
						if ((v71 == 4294967295u32)) {
							(v74, v75, v76, v77) = (v10, v19, 4294967293u32, v71);
							break 'b11;
						} else {
							v86 = a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v71).wrapping_add(4u32))) as u64)));
							v87 = (((v86 as u64)) as *const u32).read_unaligned();
							if ((v87 == 4294967295u32)) {
								(v74, v75, v76, v77) = (v10, v19, 4294967293u32, v71);
								break 'b11;
							} else {
								v91 = (((v86 as u64)) as *const u32).read_unaligned();
								(v74, v75, v76, v77) = (v2, v91, v19, v71);
								break 'b11;
							}
						}
					}
				}
				v78 = any(&v74);
				if v78 {
					'b20: {
						if ((v75 == 4294967295u32)) {
							break 'b20;
						} else {
							if ((v75.checked_div(8u32).unwrap_or(0) != a5)) {
								break 'b20;
							} else {
								if v78 {
									'b29: {
										if ((v77 != 4294967295u32)) {
											v110 = (((a0.wrapping_add(((v33.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											if ((((v110 & 16777216u32)) != 0u32)) {
												'b34: {
													v121 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v77).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v121 == 4294967295u32)) {
														v135 = 4294967295u32;
														break 'b34;
													} else {
														v133 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v121).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v135 = v133;
														break 'b34;
													}
												}
												'b37: {
													if ((v135 == 4294967295u32)) {
														break 'b37;
													} else {
														if ((v135.checked_div(8u32).unwrap_or(0) != a5)) {
															break 'b37;
														} else {
															break 'b29;
														}
													}
												}
												v138 = if any(&v74) { 4294967292u32 } else { v76 };
												v49 = v138;
												break 'b6;
											} else {
												break 'b29;
											}
										} else {
											break 'b29;
										}
									}
									if v78 {
										v147 = if any(&v74) { v75.checked_rem(8u32).unwrap_or(0) } else { v76 };
										v49 = v147;
										break 'b6;
									} else {
										v49 = v76;
										break 'b6;
									}
								} else {
									v49 = v76;
									break 'b6;
								}
							}
						}
					}
					v96 = if any(&v74) { 4294967295u32 } else { v76 };
					v49 = v96;
					break 'b6;
				} else {
					v49 = v76;
					break 'b6;
				}
			}
		}
	}
	return v49;
}

