//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
pub(super) unsafe fn i26fbd8847e9ed14e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v26: R<2>;
	let mut v57: R<2>;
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
	let mut v114: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: u32;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v142: R<2>;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v143: R<2>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v154: R<4>;
	let mut v158: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u32;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v242: bool;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v217: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v228: u32;
	let mut v229: bool;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v254: R<4>;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v300: bool;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: u32;
	let mut v276: u32;
	let mut v277: bool;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v356: bool;
	let mut v286: R<2>;
	let mut v328: u32;
	let mut v329: u32;
	let mut v330: bool;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v369: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: bool;
	let mut v397: bool;
	let mut v295: R<2>;
	let mut v339: R<2>;
	let mut v341: R<4>;
	let mut v342: R<2>;
	let mut v377: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: bool;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v347: R<2>;
	let mut v348: bool;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v412: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: bool;
	let mut v351: R<2>;
	let mut v387: R<2>;
	let mut v432: u32;
	let mut v433: u32;
	let mut v434: bool;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v574: R<2>;
	let mut v576: R<2>;
	let mut v578: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v452: bool;
	let mut v442: R<2>;
	let mut v443: bool;
	let mut v594: bool;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: bool;
	let mut v570: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: bool;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v462: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v483: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v488: R<2>;
	let mut v610: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v621: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: bool;
	let mut v492: R<2>;
	let mut v495: R<2>;
	let mut v629: R<2>;
	let mut v630: R<4>;
	let mut v631: R<2>;
	let mut v632: R<4>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: R<4>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v969: u64;
	let mut v970: u32;
	let mut v971: u32;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v999: bool;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v519: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v660: u32;
	let mut v661: u32;
	let mut v662: bool;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v1010: u64;
	let mut v1012: u32;
	let mut v1016: R<2>;
	let mut v1017: R<2>;
	let mut v1018: bool;
	let mut v535: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: bool;
	let mut v549: R<2>;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v684: bool;
	let mut v672: R<2>;
	let mut v673: bool;
	let mut v1020: u64;
	let mut v555: u32;
	let mut v556: u32;
	let mut v557: u32;
	let mut v558: bool;
	let mut v559: R<2>;
	let mut v562: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v553: R<2>;
	let mut v566: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: bool;
	let mut v966: R<2>;
	let mut v563: R<2>;
	let mut v692: R<2>;
	let mut v694: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v706: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v720: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v725: R<2>;
	let mut v729: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: bool;
	let mut v739: R<2>;
	let mut v741: R<4>;
	let mut v742: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v758: bool;
	let mut v752: R<2>;
	let mut v753: bool;
	let mut v786: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: bool;
	let mut v760: R<2>;
	let mut v962: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v799: R<2>;
	let mut v802: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: bool;
	let mut v761: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v774: R<4>;
	let mut v775: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: bool;
	let mut v813: R<2>;
	let mut v817: R<2>;
	let mut v819: R<2>;
	let mut v825: R<2>;
	let mut v826: bool;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: bool;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v841: R<2>;
	let mut v843: R<2>;
	let mut v849: R<2>;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v850: bool;
	let mut v926: bool;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v855: bool;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v933: bool;
	let mut v928: R<2>;
	let mut v858: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: bool;
	let mut v869: R<2>;
	let mut v936: R<2>;
	let mut v939: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v946: bool;
	let mut v875: u32;
	let mut v876: u32;
	let mut v877: u32;
	let mut v878: bool;
	let mut v879: R<2>;
	let mut v882: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v873: bool;
	let mut v950: R<2>;
	let mut v953: R<2>;
	let mut v955: R<4>;
	let mut v956: R<2>;
	let mut v883: R<2>;
	let mut v886: R<2>;
	let mut v888: R<2>;
	let mut v894: R<2>;
	let mut v895: bool;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v899: bool;
	let mut v903: R<2>;
	let mut v905: R<2>;
	let mut v911: R<2>;
	let mut v912: bool;
	let mut v915: R<2>;
	let mut v917: R<2>;
	v26 = k;
	v57 = R([vdupq_n_u32(0); 2]);
	v82 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3 as u64)) as *const u32).read_unaligned();
	v86 = (cx.fp as u64 + 7936);
	v87 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v89 = (cx.fp as u64 + 60928);
	{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v26)] as *const u8, (v87 as u64) as *mut u8, 176); }
	{ let f = [(v87 as u64); 8]; core::ptr::copy(f[first(&v26)] as *const u8, (v86 as u64) as *mut u8, 176); }
	v92 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a5, a3, a27);
	if ((v92 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v96 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a5, a3, v92);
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
					icc1c96fb7c114f1a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v133, splat64(v86 as u64), splat64(v103 as u64));
					v154 = fla(cx.fp as u64 + 58880, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v133, 216);
					break 'b13;
				} else {
					i74f2f68da8a17572(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v133, v86, v103);
					v158 = (cx.fp as u64 + 58880);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), [(v158 as u64); 8], &v133, 216);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v133, 216);
			v163 = (((v100.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v164 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v133, v86, v163);
			v165 = ifb6f68c0ab1eb5c6(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v133, splat64(v86 as u64), splat64(v103 as u64));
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
											v228 = (words2(v206)[first(&v213)] as u32);
											v229 = i3ede2ae22d452afb(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v213, v164, v228);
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
							v220 = add64(splat64(v164 as u64), cat_w(v218, R([vdupq_n_u32(0); 2])));
							v221 = v217;
							v222 = bic_r(v177, v221);
							{ let i = words2(v218); stj_u32(v177, bsl_r(v222, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
									v254 = add64(splat64(v164 as u64), cat_w(v252, R([vdupq_n_u32(0); 2])));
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
										v275 = (words2(v165)[first(&v259)] as u32);
										v276 = (words2(v274)[first(&v259)] as u32);
										v277 = i02ef27b2b66b08ef(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v259, v164, v275, v167, v276, v276);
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
										{ let i = words2(v252); stj_u32(v283, orr_r(v286, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
											v328 = (words2(v165)[first(&v324)] as u32);
											v329 = (words2(v299)[first(&v324)] as u32);
											v330 = ibc0a4330e1f8b526(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v324, v164, v328, v167, v329);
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
											v341 = add64(splat64(v164 as u64), cat_w(v339, R([vdupq_n_u32(0); 2])));
											v342 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v336, v339), 1);
											{ let i = words2(v339); stj_u32(v336, orr_r(v342, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
												{ let i = words2(v377); stj_u32(v373, splat(9u32 as u32), |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
													v432 = (words2(v165)[first(&v428)] as u32);
													v433 = (words2(v391)[first(&v428)] as u32);
													v434 = i485da5934c6bed52(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v428, v164, v432, v167, v433);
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
																						v555 = (words2(v165)[first(&v545)] as u32);
																						v556 = (words2(v538)[first(&v545)] as u32);
																						v557 = (words2(v542)[first(&v545)] as u32);
																						v558 = i02ef27b2b66b08ef(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v545, v164, v555, v167, v556, v557);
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
															v632 = ida4e112f6bbe8273(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v624, v86, v631, v582, 0u32);
															v633 = lo::<2, 4>(v632);
															v634 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 216);
															v635 = ida4e112f6bbe8273(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v624, v86, v634, v582, 1u32);
															v636 = lo::<2, 4>(v635);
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
															v660 = (words2(v165)[first(&v657)] as u32);
															v661 = (words2(v582)[first(&v657)] as u32);
															v662 = i485da5934c6bed52(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v657, v164, v660, v167, v661);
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
																				v741 = add64(splat64(v164 as u64), cat_w(v739, R([vdupq_n_u32(0); 2])));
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
																						{ let i = words2(v761); stj_u32(v736, v760, |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v765 = ceq_r(v760, splat(4294967295u32 as u32));
																						v766 = ceq_r(v725, splat(0u32 as u32));
																						v768 = and_r(v765, v766);
																						v769 = and_r(v736, v768);
																						v771 = bsl_r(v769, add_r(v677, splat(1u32 as u32)), v677);
																						v772 = add_r(v697, splat(28u32 as u32));
																						v774 = add64(splat64(v164 as u64), cat_w(v772, R([vdupq_n_u32(0); 2])));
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
																							{ let i = words2(v819); stj_u32(v782, v692, |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																									{ let i = words2(v843); stj_u32(v830, v692, |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																												v875 = (words2(v165)[first(&v865)] as u32);
																												v876 = (words2(v861)[first(&v865)] as u32);
																												v877 = (words2(v862)[first(&v865)] as u32);
																												v878 = i02ef27b2b66b08ef(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v865, v164, v875, v167, v876, v877);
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
																										{ let i = words2(v888); stj_u32(v871, v692, |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																											{ let i = words2(v905); stj_u32(v897, v692, |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																										{ let i = words2(v917); stj_u32(v898, v692, |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																							v955 = add64(splat64(v164 as u64), cat_w(v953, R([vdupq_n_u32(0); 2])));
																							v956 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v736, v953), 1);
																							{ let i = words2(v953); stj_u32(v736, orr_r(v956, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
												v970 = (words2(v165)[first(&v133)] as u32);
												v971 = id3b0b5b4c9834422(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v133, v164, v970);
												(((v969 as u64)) as *mut u32).write_unaligned(v971);
												(((v164.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v596)[last(&v133)] as u32));
												(((v164.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v597)[last(&v133)] as u32));
												(((v164.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v399)[last(&v133)] as u32));
												(((v168 as u64)) as *mut u32).write_unaligned(v169);
												(((v164.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v400)[last(&v133)] as u32));
												(((v164.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v574)[last(&v133)] as u32));
												(((v164.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v401)[last(&v133)] as u32));
												(((v164.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v576)[last(&v133)] as u32));
												(((v164.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v403)[last(&v133)] as u32));
												(((v164.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v578)[last(&v133)] as u32));
												(((v164.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v598)[last(&v133)] as u32));
												(((v164.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v402)[last(&v133)] as u32));
												v997 = cne_r(v599, splat(0u32 as u32));
												v998 = and_r(v133, v997);
												v999 = any(&v998);
												if v999 {
													(((v164.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v599)[last(&v998)] as u32));
													(((v164.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v600)[last(&v998)] as i32));
													(((v164.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v601)[last(&v998)] as u32));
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
												(((v1020 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v599))[last(&v1017)] as u32));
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

/// `cache_index_room`, called.
pub(super) unsafe fn i275aaaae5514b05e(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v39: u32;
	let mut v37: u32;
	let mut v45: u32;
	let mut v49: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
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
	'b6: {
		v23 = 2u32.wrapping_mul(v22);
		v25 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v28 = 2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32)));
		v29 = (((v11 as u64)) as *const u64).read_unaligned();
		v30 = (v29 as u32);
		if ((v30 == 0u32)) {
			v39 = 0u32;
			break 'b6;
		} else {
			v37 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v37;
			break 'b6;
		}
	}
	'b11: {
		if ((v28 > v39)) {
			'b12: {
				if ((v23 > 16u32)) {
					v49 = v23;
					break 'b12;
				} else {
					v49 = 16u32;
					break 'b12;
				}
			}
			v51 = 32u32.wrapping_add(4u32.wrapping_mul(v49));
			v45 = v51;
			break 'b11;
		} else {
			v45 = 0u32;
			break 'b11;
		}
	}
	return v45;
}

/// `clif_col_at`, called.
pub(super) unsafe fn i2766760ec2d9aa66(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v21: u64;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	v3 = k;
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
	v19 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v21 = (((a2 & 63u32)) as u64);
	v23 = add64(shr64(v19, (v21 as u32) % 64), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v24)));
	v32 = sub64(v19, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v21 as u32) % 64));
	v33 = add_r(splat(a2 as u32), v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<2, 4>(shrv64(v32, and_r(lo::<2, 4>(cat_w(v36, R([vdupq_n_u32(0); 2]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<2, 4>(v32)), v49);
	v54 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}

/// `layer_of`, called.
pub(super) unsafe fn i276fe50ab8498d9e(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v21: R<2>;
	let mut v29: u64;
	let mut v30: R<4>;
	let mut v31: u64;
	let mut v34: u32;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: u64;
	let mut v58: R<4>;
	let mut v60: u64;
	let mut v64: R<4>;
	let mut v66: u64;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v75: R<4>;
	let mut v77: u32;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: u64;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v99: R<4>;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: R<4>;
	let mut v119: u32;
	let mut v121: R<4>;
	let mut v124: R<4>;
	let mut v128: u32;
	let mut v129: bool;
	let mut v132: bool;
	let mut v135: u32;
	let mut v138: u32;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v147: u32;
	let mut v149: u32;
	let mut v154: u32;
	let mut v157: R<4>;
	let mut v158: u64;
	let mut v159: u32;
	let mut v161: R<4>;
	let mut v163: u32;
	let mut v165: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	v21 = k;
	v29 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
	v30 = fla(cx.fp as u64 + 6216, 80);
	v31 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
	{ let i = words2(iota(0)); stj_u64(v21, splat64(v31 as u64), |j| (((cx.fp as u64 + 6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
	v34 = (((v29.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v34 == 810440018u32)) {
		'b5: {
			v37 = fla(cx.fp as u64 + 6208, 80);
			{ let i = words2(iota(0)); stj_u8(v21, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v39 = fla(cx.fp as u64 + 6144, 80);
			{ let i = words2(iota(0)); stj_u64(v21, splat64(v29 as u64), |j| (((cx.fp as u64 + 6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v41 = fla(cx.fp as u64 + 6152, 80);
			{ let i = words2(iota(0)); stj_u64(v21, splat64(v29 as u64), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla(cx.fp as u64 + 6160, 80);
			{ let i = words2(iota(0)); stj_u64(v21, splat64(v29 as u64), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla(cx.fp as u64 + 6196, 80);
			v47 = (((v29.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v48 = (v47 == 809911634u32);
			if v48 {
				v128 = (((v29.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v129 = (v128 > 0u32);
				v132 = v129;
				break 'b5;
			} else {
				v132 = v48;
				break 'b5;
			}
		}
		'b8: {
			if v132 {
				v135 = (((v29.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v138 = v135;
				break 'b8;
			} else {
				v138 = 4294967295u32;
				break 'b8;
			}
		}
		'b11: {
			{ let i = words2(iota(0)); stj_u32(v21, splat(v138 as u32), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v140 = fla(cx.fp as u64 + 6188, 80);
			v141 = ld_u32(((cx.fp as u64 + 6196)) as *const u8, iota(0), 80);
			v142 = i9db47c377e116315(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, v141);
			{ let i = words2(iota(0)); stj_u32(v21, v142, |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v144 = fla(cx.fp as u64 + 6192, 80);
			v145 = ld_u32(((cx.fp as u64 + 6188)) as *const u8, iota(0), 80);
			v147 = (((v29.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v149 = (((v29.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v147 < v149)) {
				v154 = v147;
				break 'b11;
			} else {
				v154 = v149;
				break 'b11;
			}
		}
		{ let i = words2(iota(0)); stj_u32(v21, add_r(v145, splat(v154 as u32)), |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v157 = fla(cx.fp as u64 + 6200, 80);
		v158 = v29.wrapping_add(344u64);
		v159 = (((v158 as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v21, splat(v159 as u32), |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v161 = fla(cx.fp as u64 + 6204, 80);
		v163 = (((v29.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v21, splat(v163 as u32), |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v165 = fla(cx.fp as u64 + 6168, 80);
		{ let i = words2(iota(0)); stj_u64(v21, splat64(v158.wrapping_add(48u64) as u64), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla(cx.fp as u64 + 6176, 80);
		{ let i = words2(iota(0)); stj_u64(v21, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v170 = fla(cx.fp as u64 + 6184, 80);
		{ let i = words2(iota(0)); stj_u32(v21, splat(0u32 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla(cx.fp as u64 + 8704, 80);
		cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 6144), iota(0), 80), &v21, 80);
		return ;
	} else {
		v50 = fla(cx.fp as u64 + 6208, 80);
		{ let i = words2(iota(0)); stj_u8(v21, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v52 = fla(cx.fp as u64 + 6144, 80);
		v54 = (((v29.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		{ let i = words2(iota(0)); stj_u64(v21, splat64(v29.wrapping_add(((v54 as u64))) as u64), |j| (((cx.fp as u64 + 6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v58 = fla(cx.fp as u64 + 6152, 80);
		v60 = (((v29.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
		{ let i = words2(iota(0)); stj_u64(v21, splat64(v29.wrapping_add(((v60 as u64))) as u64), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v64 = fla(cx.fp as u64 + 6160, 80);
		v66 = (((v29.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		{ let i = words2(iota(0)); stj_u64(v21, splat64(v29.wrapping_add(((v66 as u64))) as u64), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v70 = fla(cx.fp as u64 + 6188, 80);
		v71 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v73 = lda_u32(add64(v71, splat64(8u64 as u64)), v21);
		{ let i = words2(iota(0)); stj_u32(v21, v73, |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v75 = fla(cx.fp as u64 + 6184, 80);
		v77 = (((v29.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v21, splat(v77 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v79 = fla(cx.fp as u64 + 6176, 80);
		v80 = ld_u32(((cx.fp as u64 + 6184)) as *const u8, iota(0), 80);
		v81 = cne_r(v80, splat(0u32 as u32));
		v82 = v81;
		v83 = and_r(v21, v82);
		v84 = v29.wrapping_add(392u64);
		v85 = (((base_on(&v83, (v84 as u64)) as u64)) as *const u64).read_unaligned();
		v88 = and_r(v81, splat(if ((v85 != 0u64)) { u32::MAX } else { 0 }));
		v89 = and_r(v21, v88);
		v90 = bic_r(v21, v88);
		v91 = (((base_on(&v89, (v84 as u64)) as u64)) as *const u64).read_unaligned();
		{ let i = words2(iota(0)); stj_u64(v21, bsl_w(v90, splat64(0u64 as u64), splat64(v29.wrapping_add(((v91 as u64))) as u64)), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v96 = fla(cx.fp as u64 + 6192, 80);
		v97 = iac627d3a4786591f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, splat64(v29 as u64));
		{ let i = words2(iota(0)); stj_u32(v21, v97, |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v99 = fla(cx.fp as u64 + 6196, 80);
		v100 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v102 = lda_u32(add64(v100, splat64(4u64 as u64)), v21);
		v105 = cne_r(and_r(v102, splat(64u32 as u32)), splat(0u32 as u32));
		v106 = and_r(v21, v105);
		v107 = bic_r(v21, v105);
		v108 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v110 = lda_u32(add64(v108, splat64(208u64 as u64)), v106);
		{ let i = words2(iota(0)); stj_u32(v21, bsl_r(v107, splat(4294967295u32 as u32), v110), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla(cx.fp as u64 + 6200, 80);
		v114 = v29.wrapping_add(432u64);
		v115 = (((v114 as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v21, splat(v115 as u32), |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v117 = fla(cx.fp as u64 + 6204, 80);
		v119 = (((v29.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v21, splat(v119 as u32), |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v121 = fla(cx.fp as u64 + 6168, 80);
		{ let i = words2(iota(0)); stj_u64(v21, splat64(v114.wrapping_add(48u64) as u64), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v124 = fla(cx.fp as u64 + 8704, 80);
		cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 6144), iota(0), 80), &v21, 80);
		return ;
	}
}

/// `named_row`, called.
pub(super) unsafe fn i277be7181d01920e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: u32;
	let mut v36: R<4>;
	let mut v38: u64;
	let mut v39: R<4>;
	let mut v40: u32;
	let mut v44: u32;
	let mut v46: R<4>;
	let mut v49: u32;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v59: u32;
	let mut v69: R<2>;
	let mut v72: u64;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v79: u32;
	v0 = k;
	v15 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v19 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v20 = (((a1 as u64)) as *const u64).read_unaligned();
	v22 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v23 = (cx.fp as u64 + 7424);
	core::ptr::write_bytes((v23 as u64) as *mut u8, 0, 12);
	(((v23 as u64)) as *mut u32).write_unaligned(v15);
	v26 = (cx.fp as u64 + 7428);
	(((v26 as u64)) as *mut u32).write_unaligned(v17);
	v28 = (cx.fp as u64 + 7432);
	(((v28 as u64)) as *mut u32).write_unaligned(v19);
	(v31, v32) = (0u32, splat(0u32 as u32));
	'l1: loop {
		'b5: {
			v33 = any(&v0);
			if v33 {
				v35 = 0u32;
				'l4: loop {
					v36 = fla(cx.fp as u64 + 8448, 32);
					v38 = ((v35 as u64)).wrapping_mul(8u64);
					v39 = add64(v36, splat64(v38 as u64));
					v40 = (v20 as u32);
					v44 = (((v23.wrapping_add((((v31 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v46 = i5c76404f53f9ad08(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, a0, splat(v40 as u32), a2, splat(v44.wrapping_add(v35) as u32));
					{ let i = words2(iota(0)); stj_u64(v0, v46, |j| (((cx.fp as u64 + 8448).wrapping_add((v38 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					if v33 {
						v59 = v35.wrapping_add(1u32);
						if v33 {
							if ((v59 < 4u32)) {
								v35 = v59;
								continue 'l4;
							} else {
								break 'b5;
							}
						} else {
							break 'b5;
						}
					} else {
						break 'b5;
					}
				}
			} else {
				break 'b5;
			}
		}
		'b12: {
			v49 = (v22 as u32);
			v50 = fla(cx.fp as u64 + 8448, 32);
			v51 = fla(cx.fp as u64 + 9472, 12);
			v52 = i2ba83dc55036c5a7(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, splat64(a0 as u64), splat(v49 as u32), v50, v51);
			v53 = v52;
			v54 = and_r(v0, v53);
			v55 = any(&v54);
			if v55 {
				v69 = bsl_r(v54, orr_r(v32, splat(1u32.wrapping_shl(v31 as u32) as u32)), v32);
				v72 = a3.wrapping_add((((v31 as u64)).wrapping_mul(4u64)));
				v73 = ld_u32(((cx.fp as u64 + 9472)) as *const u8, iota(0), 12);
				(((v72 as u64)) as *mut u32).write_unaligned((words2(v73)[last(&v54)] as u32));
				v77 = v69;
				break 'b12;
			} else {
				v77 = v32;
				break 'b12;
			}
		}
		if v33 {
			v79 = v31.wrapping_add(1u32);
			if v33 {
				if ((v79 < 3u32)) {
					(v31, v32) = (v79, v77);
					continue 'l1;
				} else {
					return v77;
				}
			} else {
				return v77;
			}
		} else {
			return v77;
		}
	}
}

/// `uglycl_gate_run`'s chunk of every lane.
pub(super) unsafe fn i278ac8f5a83213e5(cx: Cx) {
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
	i28d531f737b9b909(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `rl_cell`, called.
pub(super) unsafe fn i27b38611dbea3e94(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v10: i64;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v51: u32;
	let mut v52: R<4>;
	let mut v54: u64;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v97: R<4>;
	'b5: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = (l64(a0)[first(&v1)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = i23e58c204f74e21a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
				v33 = cne_r(v31, splat(4294967295u32 as u32));
				v34 = and_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					v41 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v34, a0, a3, a4, v31);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v8, splat64(v10 as u64));
					break 'b6;
				}
			}
			v46 = bic_r(v1, v44);
			v47 = any(&v46);
			if v47 {
				'b12: {
					if v47 {
						v51 = 0u32;
						'l11: loop {
							v52 = fla(cx.fp as u64 + 7168, 32);
							v54 = ((v51 as u64)).wrapping_mul(8u64);
							v55 = add64(v52, splat64(v54 as u64));
							v57 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v46, a0, a3, a4, splat(11u32.wrapping_add(v51) as u32));
							{ let i = words2(iota(0)); stj_u64(v46, v57, |j| (((cx.fp as u64 + 7168).wrapping_add((v54 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
							if v47 {
								v80 = v51.wrapping_add(1u32);
								if v47 {
									if ((v80 < 4u32)) {
										v51 = v80;
										continue 'l11;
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
				}
				v66 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v46);
				v67 = fla(cx.fp as u64 + 7168, 32);
				v68 = fla(cx.fp as u64 + 8192, 12);
				v69 = i2ba83dc55036c5a7(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v46, a0, v66, v67, v68);
				v71 = ceq_r(v69, R([vdupq_n_u32(0); 2]));
				v72 = and_r(v46, v71);
				v73 = bsl_w(v72, splat64((0i64 as i64) as u64), v45);
				v74 = orr_r(v44, v72);
				v75 = bic_r(v46, v74);
				v76 = any(&v75);
				if v76 {
					v88 = ld_u32(((cx.fp as u64 + 8192)) as *const u8, iota(0), 12);
					v89 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v75, a0, v88);
					v90 = fla(cx.fp as u64 + 8196, 12);
					v91 = ld_u32(((cx.fp as u64 + 8196)) as *const u8, iota(0), 12);
					v95 = lda_u32(add64(v89, cat_w(add_r(v91, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v75);
					v97 = bsl_w(v75, cat_w(v95, R([vdupq_n_u32(0); 2])), v73);
					v39 = v97;
					break 'b5;
				} else {
					v39 = v73;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i110c633054a673a9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `clif_f16_number`, called.
pub(super) unsafe fn i27cff9c800d13114(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = i90e7d84e5feaf9aa(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
			v32 = i3922d14068969d21(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v30, and_r(a3, splat(1023u32 as u32)), 1u32);
			v33 = lo::<2, 4>(v32);
			v38 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v40 = clt_r(v33, v38);
			v41 = and_r(v2, v40);
			v42 = bic_r(v2, v41);
			v43 = any(&v42);
			if v43 {
				v49 = i48c0afecfec187ea(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v42, a0, a1, a2, 0u32, a3);
				v50 = lo::<2, 4>(v49);
				v51 = sub_r(v33, v38);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v42);
				v60 = bsl_r(v42, add_r(add_r(v38, mul_r(v51, v56)), v50), v33);
				v47 = v60;
				break 'b5;
			} else {
				v47 = v33;
				break 'b5;
			}
		} else {
			v45 = ie28e4d9d9bdc1888(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, v17, v22, a3);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `po_entry`, called.
pub(super) unsafe fn i27d00fd113d80dd4(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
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
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v65: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v102: R<2>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v112: R<2>;
	let mut v114: R<4>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	'b5: {
		v1 = k;
		v16 = (l64(a0)[first(&v1)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = (l64(a1)[first(&v1)] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a3)[first(&v1)] as u64);
		v27 = eq64(a3, splat64(v25 as u64));
		v28 = bic_r(v1, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a4)[first(&v1)] as u64);
		v32 = eq64(a4, splat64(v30 as u64));
		v33 = bic_r(v1, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			v37 = i0b8fb8b12fe1b723(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2);
			sta_u32(a3, v1, splat(4294967295u32 as u32));
			sta_u32(a4, v1, splat(4294967295u32 as u32));
			v40 = lda_u64(a1, v1);
			v41 = i08220912895d0ddb(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2);
			v42 = ibecbb4c6ac8fcb2d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, v40, v37, v41);
			v44 = cne_r(v42, splat(4294967295u32 as u32));
			v45 = and_r(v1, v44);
			v46 = bic_r(v1, v45);
			v47 = any(&v46);
			if v47 {
				v53 = lo::<2, 4>(v37);
				v54 = add64(a1, splat64(8u64 as u64));
				v55 = lda_u64(v54, v46);
				v57 = lda_u32(add64(v55, splat64(320u64 as u64)), v46);
				(v60, v61, v62) = (v46, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v63 = any(&v60);
						if v63 {
							v73 = clt_r(v61, v57);
							v76 = and_r(v73, ceq_r(v62, splat(4294967295u32 as u32)));
							v77 = and_r(v60, v76);
							v78 = any(&v77);
							if v78 {
								v81 = cne_r(v53, splat(0u32 as u32));
								v82 = v81;
								v83 = and_r(v77, v82);
								v84 = lda_u64(v54, v83);
								v91 = lda_u32(add64(v84, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v61), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v83);
								v94 = and_r(v81, ceq_r(v91, v53));
								v95 = and_r(v77, v94);
								v96 = bsl_r(v95, v61, v62);
								v97 = bic_r(v77, v45);
								v98 = any(&v97);
								if v98 {
									v102 = bsl_r(v97, add_r(v61, splat(1u32 as u32)), v61);
									(v60, v61, v62) = (v97, v102, v96);
									continue 'l6;
								} else {
									v65 = v96;
									break 'b11;
								}
							} else {
								v65 = v62;
								break 'b11;
							}
						} else {
							v65 = v62;
							break 'b11;
						}
					}
					v67 = ceq_r(v65, splat(4294967295u32 as u32));
					v68 = and_r(v46, v67);
					v69 = orr_r(v45, v68);
					v70 = bic_r(v46, v69);
					v71 = any(&v70);
					if v71 {
						v105 = lda_u64(v54, v70);
						v106 = mul_r(splat(8u32 as u32), v65);
						v112 = lda_u32(add64(v105, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v106, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v70);
						sta_u32(a4, v70, v112);
						v114 = lda_u64(v54, v70);
						v120 = lda_u32(add64(v114, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v106, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v70);
						sta_u32(a3, v70, v120);
						v122 = bsl_r(v70, v65, splat(4294967295u32 as u32));
						v51 = v122;
						break 'b5;
					} else {
						v51 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v51 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v49 = i1ba7fc4a59f3ecd5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, v20, a2, v25, v30);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `k0_free_count`, called.
pub(super) unsafe fn i2811403eeb556e3d(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: bool;
	let mut v14: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v16: u32;
	let mut v17: bool;
	let mut v40: u32;
	let mut v43: bool;
	let mut v46: bool;
	let mut v49: bool;
	let mut v54: u32;
	let mut v55: bool;
	let mut v58: bool;
	'b3: {
		v1 = k;
		v10 = (((a0.wrapping_add(376u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		v12 = (v11 != 0u32);
		if v12 {
			v21 = (0u32 < a1);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v29 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = (v29 == 9u32);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v24;
			break 'b6;
		}
	}
	'b10: {
		if v33 {
			(v14, v15) = (0u32, v11);
			'l9: loop {
				v16 = v14.wrapping_add(1u32);
				v17 = any(&v1);
				if v17 {
					v40 = (((a0.wrapping_add(((v15.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if v17 {
						'b17: {
							v43 = (v40 != 0u32);
							if v43 {
								v46 = (v16 < a1);
								v49 = v46;
								break 'b17;
							} else {
								v49 = v43;
								break 'b17;
							}
						}
						'b20: {
							if v49 {
								v54 = (((a0.wrapping_add(((v40.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v55 = (v54 == 9u32);
								v58 = v55;
								break 'b20;
							} else {
								v58 = v49;
								break 'b20;
							}
						}
						if v58 {
							(v14, v15) = (v16, v40);
							continue 'l9;
						} else {
							v19 = v16;
							break 'b10;
						}
					} else {
						v19 = v16;
						break 'b10;
					}
				} else {
					v19 = v16;
					break 'b10;
				}
			}
		} else {
			v19 = 0u32;
			break 'b10;
		}
	}
	return v19;
}

/// `cache_commit_commit_inner`, called.
pub(super) unsafe fn i2814baf44675be8e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v106: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	v8 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64 + 7936);
	v51 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64 + 37888);
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v51 as u64) as *mut u8, 176); }
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v50 as u64) as *mut u8, 176); }
	v56 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v8, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v8, v95);
		v97 = bic_r(v8, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v64.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v111 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v97, v50, v110);
			v112 = v111.wrapping_add(328u64);
			v113 = (((v67 as u64)) as *const u64).read_unaligned();
			(((v112 as u64)) as *mut u64).write_unaligned(v113);
			(((v111.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
			return ;
		} else {
			return ;
		}
	}
}

/// `wave_seed_open_items`'s chunk of every lane.
pub(super) unsafe fn i28409665bf1976a6(cx: Cx) {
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
	i1276199556eac05d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `own_get`, called.
pub(super) unsafe fn i285589d9295fed04(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v33: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v26 = (((v14.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = i12ff28b86195e017(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i5915ccf1a052bb82(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `consolidate_encplan`'s chunk of every lane.
pub(super) unsafe fn i288cddb1820fd930(cx: Cx) {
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
	i2fed3057b297be2f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_head_header_items`'s chunk of every lane.
pub(super) unsafe fn i288f13fd42decd23(cx: Cx) {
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
	i10d41992fc94a3bd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `plan_order_order`'s chunk of every lane.
pub(super) unsafe fn i28b412aa6108992a(cx: Cx) {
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
	i2011d59c737be864(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ord_place_pass`, called.
pub(super) unsafe fn i28ce119232acbc61(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: R<2>) {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v19: u64;
	let mut v20: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v33: u32;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	v0 = k;
	v11 = (l64(a0)[first(&v0)] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v0, v13);
	v15 = any(&v14);
	if v15 {
		'b5: {
			v19 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
			v20 = (((v19 as u64)) as *const u32).read_unaligned();
			if ((v20 != 0u32)) {
				v27 = a5;
				break 'b5;
			} else {
				v27 = a4;
				break 'b5;
			}
		}
		'b8: {
			v28 = (((v19 as u64)) as *const u32).read_unaligned();
			if ((v28 != 0u32)) {
				v33 = a4;
				break 'b8;
			} else {
				v33 = a5;
				break 'b8;
			}
		}
		v36 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
		v37 = ib14ec5255c425d83(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a3, v27, a6, v36, a7);
		v39 = add_r(splat(v33 as u32), mul_r(splat(4u32 as u32), v37));
		v41 = add64(splat64(a3 as u64), cat_w(v39, R([vdupq_n_u32(0); 2])));
		v43 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), a7));
		v46 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v43), 1);
		{ let i = words2(v39); stj_u32(v0, v46, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		i98381f1e23720454(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2, a3, a4, a5, a6, a7);
		return ;
	}
}

