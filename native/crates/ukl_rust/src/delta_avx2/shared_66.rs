//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba1858497d369ad3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v89 = (cx.fp as u64 + 60928);
	{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v26)] as *const u8, (v87 as u64) as *mut u8, 176); }
	{ let f = [(v87 as u64); 8]; core::ptr::copy(f[first(&v26)] as *const u8, (v86 as u64) as *mut u8, 176); }
	v92 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a5, a3, a27);
	if ((v92 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v96 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a5, a3, v92);
			v100 = a1.wrapping_add((((v92.wrapping_mul(v82) as u64)).wrapping_mul(4u64)));
			v103 = a2.wrapping_add(((v92.wrapping_mul(v84) as u64)));
			v109 = ((v92.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v110 = a4.wrapping_add(v109);
			v111 = a5.wrapping_add(v109);
			v114 = add_r(splat(a27.wrapping_sub(v96).wrapping_mul(8u32) as u32), a28);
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
					i862537cc68cb9a89(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v133, splat64(v86 as u64), splat64(v103 as u64));
					v154 = fla(cx.fp as u64 + 58880, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v133, 216);
					break 'b13;
				} else {
					i79d6097bbbc7b6ed(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v133, v86, v103);
					v158 = (cx.fp as u64 + 58880);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), [(v158 as u64); 8], &v133, 216);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v133, 216);
			v163 = (((v100.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v164 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v133, v86, v163);
			v165 = i7717fe593564ab3d(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v133, splat64(v86 as u64), splat64(v103 as u64));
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
											v229 = ia42fbeb918715b69(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v213, v164, v228);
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
										v277 = i5e39576231ecf18b(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v259, v164, v275, v167, v276, v276);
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
											v330 = idbe6c59cf0513012(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v324, v164, v328, v167, v329);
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
													v434 = i8ad14344721c53d8(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v428, v164, v432, v167, v433);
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
																						v558 = i5e39576231ecf18b(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v545, v164, v555, v167, v556, v557);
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
															v632 = i8460bc86b7be3116(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v624, v86, v631, v582, 0u32);
															v633 = lo::<1, 2>(v632);
															v634 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 216);
															v635 = i8460bc86b7be3116(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v624, v86, v634, v582, 1u32);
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
															v662 = i8ad14344721c53d8(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v657, v164, v660, v167, v661);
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
																												v878 = i5e39576231ecf18b(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v865, v164, v875, v167, v876, v877);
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
												v971 = i3892f047d6696c6c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v133, v164, v970);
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

/// `state_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba5d80a6beaf10c5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = i4ccf8c8b0ad39194(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
			v12 = cne_r(v11, splat(4294967295u32 as u32));
			v13 = v12;
			v14 = and_r(v0, v13);
			v15 = any(&v14);
			if v15 {
				'b8: {
					v21 = fla(cx.fp as u64 + 6400, 80);
					v22 = (l64(a0)[first(&v14)] as u64);
					v24 = eq64(a0, splat64(v22 as u64));
					v25 = bic_r(v14, v24);
					v26 = any(&v25);
					if v26 {
						i58938a7268705b63(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v14, a0, v11);
						v30 = fla(cx.fp as u64 + 18432, 80);
						cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v14, 80);
						break 'b8;
					} else {
						if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v14, v22, v11);
						v34 = fla(cx.fp as u64 + 18432, 80);
						cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v14, 80);
						break 'b8;
					}
				}
				v37 = i216721c8296e93f3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v14, a0, a1, v11, v21, a2);
				v38 = bsl_r(v14, v37, v12);
				v19 = v38;
				break 'b5;
			} else {
				v19 = v12;
				break 'b5;
			}
		} else {
			v17 = i6949ac66d7995fa7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1, a2);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `wv_counts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba672cfd7923794f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	'b3: {
		v1 = k;
		v15 = ic824691183a8075a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, v29, a4);
			v34 = (((a0.wrapping_add(((v30.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v38 = bsl_r(v18, splat(if ((!((((v34 & 16777216u32)) != 0u32)))) { u32::MAX } else { 0 }), v16);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v16;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32))));
			v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v44, v50), 1);
			v54 = bsl_r(v44, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `consolidate_ranks_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba7e1a527e8d0c99(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v71: R<2>;
	let mut v75: R<2>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v86: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 216);
		v11 = fla(cx.fp as u64 + 14336, 216);
		if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 59904, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v16 = fla(cx.fp as u64 + 21248, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7636, 216);
		v21 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v22 = fla(cx.fp as u64 + 23296, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, v37);
		v39 = fla(cx.fp as u64 + 39936, 64);
		cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
		v41 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
		v43 = lda_u32(add64(v41, splat64(8u64 as u64)), v3);
		v45 = cne_r(v43, splat(0u32 as u32));
		v46 = bic_r(v3, v45);
		v47 = any(&v46);
		if v47 {
			'b9: {
				v49 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
				v51 = lda_u32(add64(v49, splat64(20u64 as u64)), v46);
				cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v46, 64);
				v53 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
				v55 = lda_u32(add64(v53, splat64(0u64 as u64)), v46);
				v57 = cgt_r(v51, v55);
				v58 = bic_r(v46, v57);
				v59 = bsl_r(v58, v55, v51);
				v60 = fla(cx.fp as u64 + 25600, 216);
				v61 = (l64(v10)[first(&v46)] as u64);
				v63 = eq64(v10, splat64(v61 as u64));
				v64 = bic_r(v46, v63);
				v65 = any(&v64);
				if v65 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v46, v10);
					v71 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v46, 216);
					break 'b9;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v46, v61);
					v75 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v46, 216);
					break 'b9;
				}
			}
			'b12: {
				v78 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
				v79 = fla(cx.fp as u64 + 32512, 216);
				if v65 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v46, v10);
					v82 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v46, 216);
					break 'b12;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v46, v61);
					v86 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v46, 216);
					break 'b12;
				}
			}
			v90 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v91 = add_r(v78, v90);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v46, 64);
			v93 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v95 = lda_u32(add64(v93, splat64(4u64 as u64)), v46);
			v96 = mul_r(v91, v95);
			v98 = cgt_r(v59, v96);
			v99 = bic_r(v46, v98);
			v101 = bsl_r(v46, bsl_r(v99, v96, v59), splat(0u32 as u32));
			v68 = v101;
			break 'b8;
		} else {
			v68 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v68;
}

/// `packed_perm`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba8ab1eae14dbad9(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: i64;
	let mut v24: R<1>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v70: R<1>;
	'b4: {
		v5 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v13 = 0u64;
		v14 = (l64(a0)[first(&v5)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v22 = (((40u32 & ((!7u32)))) as i64);
			v24 = lda_u32(add64(a0, splat64(40u64 as u64)), v5);
			v30 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v22 as u64), mul64(sx64(v24), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v32 = lda_u32(add64(a0, splat64(12u64 as u64)), v5);
			(v38, v39, v40, v41) = (v5, splat(0u32 as u32), splat64(v13 as u64), v8);
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(v39, v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v57 = add64(v30, cat_w(mul_r(v39, splat(200u32 as u32)), R([vdupq_n_u32(0); 1])));
							v59 = lda_u32(add64(v57, splat64(0u64 as u64)), v51);
							v61 = ceq_r(v59, a1);
							v62 = and_r(v51, v61);
							v63 = bsl_w(v62, v57, v40);
							v64 = orr_r(v41, v62);
							v65 = bic_r(v51, v64);
							v66 = any(&v65);
							if v66 {
								v70 = bsl_r(v65, add_r(v39, splat(1u32 as u32)), v39);
								(v38, v39, v40, v41) = (v65, v70, v63, v64);
								continue 'l3;
							} else {
								(v44, v45) = (v64, v63);
								break 'b9;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b9;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b9;
					}
				}
				v46 = bic_r(v5, v44);
				v47 = bsl_w(v46, splat64(0u64 as u64), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = ie73f3728a01d3c26(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v14, a1);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `change_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba932d012c5f4a31(cx: Cx) {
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
	ia3dea5640f89ee58(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibaa41308975b1605(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: i64;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v38: R<2>;
	let mut v36: R<2>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v72: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	'b5: {
		v2 = k;
		v15 = (l64(a0)[first(&v2)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = add64(a0, splat64(176u64 as u64));
				v22 = lda_u64(v21, v2);
				v24 = eq64(v22, splat64(0u64 as u64));
				v25 = and_r(v2, v24);
				if ((a1 == 0u32)) {
					v33 = lda_u64(add64(a0, splat64(264u64 as u64)), v25);
					v38 = v33;
					break 'b6;
				} else {
					v36 = lda_u64(add64(a0, splat64(272u64 as u64)), v25);
					v38 = v36;
					break 'b6;
				}
			}
			v39 = bic_r(v2, v25);
			v40 = any(&v39);
			if v40 {
				'b11: {
					v42 = add64(a0, splat64(300u64 as u64));
					v43 = lda_u32(v42, v39);
					v45 = cne_r(v43, splat(4294967295u32 as u32));
					v46 = and_r(v39, v45);
					v47 = any(&v46);
					if v47 {
						v50 = lda_u64(v21, v46);
						v51 = lda_u32(v42, v46);
						v56 = lda_u64(add64(v50, cat_w(add_r(v51, splat(8u32.wrapping_mul(a1) as u32)), R([vdupq_n_u32(0); 1]))), v46);
						v57 = bsl_w(v46, v56, v38);
						v58 = orr_r(v25, v46);
						(v61, v62) = (v58, v57);
						break 'b11;
					} else {
						(v61, v62) = (v25, v38);
						break 'b11;
					}
				}
				v63 = bic_r(v39, v61);
				v64 = any(&v63);
				if v64 {
					v66 = lda_u64(v21, v63);
					v68 = lda_u32(add64(a0, splat64(296u64 as u64)), v63);
					v70 = lda_u64(add64(a0, splat64(288u64 as u64)), v63);
					v72 = (4u32.wrapping_mul(a1) as u64);
					v76 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v63, v66, v68, and_r((lo::<1, 2>(shr64(v70, (v72 as u32) % 64))), splat(15u32 as u32)));
					v77 = bsl_w(v63, v76, v62);
					v30 = v77;
					break 'b5;
				} else {
					v30 = v62;
					break 'b5;
				}
			} else {
				v30 = v38;
				break 'b5;
			}
		} else {
			v28 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v15, a1);
			v30 = splat64(v28 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `consolidate_pscan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibab887d82e0d7a7e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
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
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i2587c83eea499376(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibab88b2b1613812a(cx: Cx) {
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
	i82ef5bfaee95296a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `plan_order_order_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibab9246bb7b2df63(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v11: R<1>;
	let mut v49: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v90: u32;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v114: u32;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v129: R<1>;
	let mut v125: u32;
	let mut v127: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: u32;
	let mut v142: R<1>;
	let mut v147: u64;
	let mut v150: u64;
	let mut v151: R<2>;
	let mut v154: u64;
	let mut v158: R<1>;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v160: u32;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v177: u32;
	v11 = k;
	v49 = 0u32;
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64 + 7680);
	v58 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64 + 37376);
	{ let f = [(v60 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v58 as u64) as *mut u8, 176); }
	{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v57 as u64) as *mut u8, 176); }
	v64 = cne_r(a27, splat(0u32 as u32));
	v65 = and_r(v11, v64);
	v66 = bic_r(v11, v65);
	v67 = any(&v66);
	if v67 {
		'b7: {
			if ((v50 == 0u32)) {
				v72 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v57 as u64); 8], &v66, 176);
				v74 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v72);
				v76 = ne64(v74, splat64(0u64 as u64));
				v77 = and_r(v66, v76);
				v78 = any(&v77);
				if v78 {
					sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
					sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
					sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v67 {
				if ((0u32 < v52)) {
					v90 = 0u32;
					'l13: loop {
						'b18: {
							v96 = ((v90.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v97 = a4.wrapping_add(v96);
							v98 = a5.wrapping_add(v96);
							v103 = (((v97.wrapping_add((((32u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v104 = (v103 != 0u32);
							if v104 {
								'b19: {
									v114 = (((v98.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v115 = (v114 != 0u32);
									if v115 {
										v129 = splat(if v115 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v125 = (((v98.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v127 = bsl_r(v66, splat(if ((v125 != 0u32)) { u32::MAX } else { 0 }), splat(if v115 { u32::MAX } else { 0 }));
										v129 = v127;
										break 'b19;
									}
								}
								v131 = bsl_r(v66, ceq_r(v129, R([vdupq_n_u32(0); 1])), splat(if v104 { u32::MAX } else { 0 }));
								v118 = v131;
								break 'b18;
							} else {
								v118 = splat(if v104 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v119 = v118;
							v120 = and_r(v66, v119);
							v121 = any(&v120);
							if v121 {
								v136 = v97.wrapping_add((((160u32.wrapping_add(v50) as u64)).wrapping_mul(4u64)));
								v137 = (((v136 as u64)) as *const u32).read_unaligned();
								(((v136 as u64)) as *mut u32).write_unaligned(v137.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v142 = bic_r(v66, v119);
							if v121 {
								v147 = a1.wrapping_add((((v90.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
								v150 = a2.wrapping_add(((v90.wrapping_mul(v56) as u64)));
								v151 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v57 as u64); 8], &v120, 176);
								v154 = (((v150.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
								if ((v154 != 0u64)) {
									v164 = (((v147.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
									v165 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v120, v151, splat(v164 as u32));
									v167 = lda_u32(add64(v165, splat64(320u64 as u64)), v120);
									v158 = v167;
									break 'b27;
								} else {
									if v121 {
										v171 = (((v147.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
										v172 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v120, v151, splat(v171 as u32));
										v174 = lda_u32(add64(v172, splat64(452u64 as u64)), v120);
										v158 = v174;
										break 'b27;
									} else {
										v158 = splat(v49 as u32);
										break 'b27;
									}
								}
							} else {
								v158 = splat(v49 as u32);
								break 'b27;
							}
						}
						v160 = (words1(bsl_r(v142, splat(0u32 as u32), v158))[first(&v66)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v66, v97, a3, v160);
						if v67 {
							v177 = v90.wrapping_add(1u32);
							if v67 {
								if ((v177 < v52)) {
									v90 = v177;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v66, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_counts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibaf8291a6c1f4d9e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	'b5: {
		v1 = k;
		v15 = (l64(a0)[first(&v1)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v1)] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = i564a118471375f25(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
				v32 = ceq_r(v31, splat(4294967295u32 as u32));
				v33 = v32;
				v34 = bic_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					v42 = lda_u32(add64(a2, splat64(324u64 as u64)), v34);
					v49 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v42, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v34);
					v50 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, v49, splat(a4 as u32));
					v54 = lda_u32(add64(a0, cat_w(add_r(v50, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v34);
					v58 = bsl_r(v34, ceq_r(cne_r(and_r(v54, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), v32);
					v61 = v58;
					break 'b6;
				} else {
					v61 = v32;
					break 'b6;
				}
			}
			v62 = v61;
			v63 = and_r(v1, v62);
			v64 = bic_r(v1, v63);
			v65 = any(&v64);
			if v65 {
				v73 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v31), splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v64);
				v74 = bsl_r(v64, v73, splat(4294967295u32 as u32));
				v39 = v74;
				break 'b5;
			} else {
				v39 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v37 = ic827bb72e975fea6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, v24, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wv_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibafaaae5abfab76a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v39: bool;
	let mut v42: bool;
	let mut v25: u32;
	let mut v26: u32;
	let mut v37: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: bool;
	let mut v46: u32;
	let mut v49: bool;
	let mut v52: bool;
	let mut v55: bool;
	'b3: {
		v2 = k;
		v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(((v17.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = v17.wrapping_add(48u32);
		v23 = (0u32 < a2);
		if v23 {
			v39 = (0u32 < v21);
			v42 = v39;
			break 'b3;
		} else {
			v42 = v23;
			break 'b3;
		}
	}
	'b7: {
		if v42 {
			(v25, v26) = (v22, 0u32);
			'l6: loop {
				v30 = (((a0.wrapping_add(((v25.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v34 = v25.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v30))));
				v35 = any(&v2);
				if v35 {
					v46 = v26.wrapping_add(1u32);
					if v35 {
						'b14: {
							v49 = (v46 < a2);
							if v49 {
								v52 = (v46 < v21);
								v55 = v52;
								break 'b14;
							} else {
								v55 = v49;
								break 'b14;
							}
						}
						if v55 {
							(v25, v26) = (v34, v46);
							continue 'l6;
						} else {
							v37 = v34;
							break 'b7;
						}
					} else {
						v37 = v34;
						break 'b7;
					}
				} else {
					v37 = v34;
					break 'b7;
				}
			}
		} else {
			v37 = v22;
			break 'b7;
		}
	}
	return v37;
}

/// `anti_rows_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb1e4f2af8ade6f0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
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
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i43ad1967d3bca6fd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `probe_of2`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb21ec684afbe7b9(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i64, a4: u32, a5: R<2>) {
	let mut v1: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	v1 = k;
	v9 = fla(cx.fp as u64 + 6912, 368);
	v10 = fla(cx.fp as u64 + 18688, 368);
	ife05b11b020a3d47(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, splat(a1 as u32));
	v12 = fla(cx.fp as u64 + 60416, 368);
	cpy(at((cx.fp as u64 + 18688), iota(0), 368), at((cx.fp as u64 + 60416), iota(0), 368), &v1, 368);
	cpy(at((cx.fp as u64 + 6912), iota(0), 368), at((cx.fp as u64 + 18688), iota(0), 368), &v1, 368);
	v15 = fla(cx.fp as u64 + 7216, 368);
	{ let i = words1(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64 + 7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 7192, 368);
	v18 = (a2 as u64);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(((v18 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 7176, 368);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(a3 as u64), |j| (((cx.fp as u64 + 7176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 7184, 368);
	{ let i = words1(iota(0)); stj_u64(v1, a5, |j| (((cx.fp as u64 + 7184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 30720, 368);
	cpy(at((cx.fp as u64 + 30720), iota(0), 368), at((cx.fp as u64 + 6912), iota(0), 368), &v1, 368);
	return ;
}

/// `intern_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbb5313c108b545c(cx: Cx) {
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
	i79f486f021c16ff6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_next_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbdf3c4857678059(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v27: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v15 == 4294967295u32)) {
			v27 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v19 = fla(cx.fp as u64 + 8960, 368);
			v20 = fla(cx.fp as u64 + 20736, 368);
			i97d0d46151edf6b7(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, a0, v15, 0u32, a1, 1u32, a2);
			v22 = fla(cx.fp as u64 + 64512, 368);
			cpy(at((cx.fp as u64 + 20736), iota(0), 368), at((cx.fp as u64 + 64512), iota(0), 368), &v1, 368);
			cpy(at((cx.fp as u64 + 8960), iota(0), 368), at((cx.fp as u64 + 20736), iota(0), 368), &v1, 368);
			v25 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, v19);
			(v29, v30, v31, v32, v33) = (v1, v25, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v34 = any(&v29);
				if v34 {
					v37 = cne_r(v30, splat(4294967295u32 as u32));
					v38 = and_r(v29, v37);
					v39 = any(&v38);
					if v39 {
						'b11: {
							v42 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, a0, v15, v30, 2u32);
							v43 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, a0, v15, v30, 3u32);
							v44 = (!a3);
							if v44 {
								v47 = lt64s(a4, v42);
								v48 = eq64(a4, v42);
								v53 = bsl_r(v38, ceq_r(orr_r(v47, and_r(v48, lt64s(a5, v43))), R([vdupq_n_u32(0); 1])), splat(if v44 { u32::MAX } else { 0 }));
								v56 = v53;
								break 'b11;
							} else {
								v56 = splat(if v44 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v57 = v56;
							v58 = and_r(v38, v57);
							v59 = bic_r(v38, v58);
							v60 = any(&v59);
							if v60 {
								'b17: {
									v62 = ceq_r(v31, splat(4294967295u32 as u32));
									v63 = v62;
									v64 = bic_r(v59, v63);
									v65 = any(&v64);
									if v65 {
										v72 = lt64s(v42, v32);
										v73 = eq64(v42, v32);
										v77 = bsl_r(v64, orr_r(v72, and_r(v73, lt64s(v43, v33))), v62);
										v80 = v77;
										break 'b17;
									} else {
										v80 = v62;
										break 'b17;
									}
								}
								v81 = v80;
								v82 = and_r(v59, v81);
								v83 = bsl_r(v82, v30, v31);
								v84 = bsl_w(v82, v42, v32);
								v85 = bsl_w(v82, v43, v33);
								(v68, v69, v70) = (v83, v84, v85);
								break 'b16;
							} else {
								(v68, v69, v70) = (v31, v32, v33);
								break 'b16;
							}
						}
						if v39 {
							v87 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, v19);
							v88 = bsl_r(v38, v87, v30);
							(v29, v30, v31, v32, v33) = (v38, v88, v68, v69, v70);
							continue 'l4;
						} else {
							v27 = v68;
							break 'b3;
						}
					} else {
						v27 = v31;
						break 'b3;
					}
				} else {
					v27 = v31;
					break 'b3;
				}
			}
		}
	}
	return v27;
}

/// `merge_enc_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc21d3dc1537824c(cx: Cx) {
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
	i01b302a2bb2f7435(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_stmts_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcbc37eff03c994a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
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
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i85eb4c1bf2c7f1cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcd0b037eb796f30(cx: Cx, k: R<1>, a0: u64, a1: u64) -> u64 {
	let mut v2: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v23: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v26: u64;
	let mut v28: u64;
	'b6: {
		'b5: {
			v2 = k;
			v7 = a0.wrapping_shr(32u64 as u32);
			v8 = (a0 & 4294967295u64);
			v9 = a1.wrapping_shr(32u64 as u32);
			v10 = (a1 & 4294967295u64);
			if ((v7 != 0u64)) {
				if ((v9 != 0u64)) {
					v23 = 18446744073709551615u64;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		v18 = v7.wrapping_mul(v10);
		v20 = v18.wrapping_add(v8.wrapping_mul(v9));
		if ((v20 > 4294967295u64)) {
			v23 = 18446744073709551615u64;
			break 'b6;
		} else {
			v26 = v8.wrapping_mul(v10);
			v28 = v26.wrapping_add(v20.wrapping_shl(32u64 as u32));
			if ((v28 < v26)) {
				v23 = 18446744073709551615u64;
				break 'b6;
			} else {
				v23 = v28;
				break 'b6;
			}
		}
	}
	return v23;
}

