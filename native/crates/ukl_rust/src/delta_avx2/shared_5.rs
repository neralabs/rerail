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
pub(super) unsafe fn i07b6dd8714ed43e6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: u64;
	let mut v154: u64;
	let mut v156: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v240: bool;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v215: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v226: u32;
	let mut v227: bool;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v216: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v297: bool;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v273: u32;
	let mut v274: bool;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v352: bool;
	let mut v283: R<1>;
	let mut v325: u32;
	let mut v326: bool;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v365: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v393: bool;
	let mut v292: R<1>;
	let mut v335: R<1>;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v373: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v408: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v347: R<1>;
	let mut v383: R<1>;
	let mut v428: u32;
	let mut v429: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v568: R<1>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v447: bool;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v588: bool;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v564: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: bool;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v478: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v483: R<1>;
	let mut v604: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v615: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: bool;
	let mut v487: R<1>;
	let mut v490: R<1>;
	let mut v623: R<1>;
	let mut v624: u64;
	let mut v625: u32;
	let mut v626: R<2>;
	let mut v628: R<1>;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v633: R<2>;
	let mut v634: R<1>;
	let mut v635: u32;
	let mut v637: R<1>;
	let mut v640: R<2>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v972: u64;
	let mut v973: u32;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v1001: bool;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: bool;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v665: u32;
	let mut v666: bool;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v1012: u64;
	let mut v1014: u32;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: bool;
	let mut v530: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v544: R<1>;
	let mut v526: R<1>;
	let mut v527: bool;
	let mut v688: bool;
	let mut v676: R<1>;
	let mut v677: bool;
	let mut v1022: u64;
	let mut v550: u32;
	let mut v551: u32;
	let mut v552: bool;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v548: R<1>;
	let mut v560: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: bool;
	let mut v969: R<1>;
	let mut v557: R<1>;
	let mut v696: R<1>;
	let mut v698: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v710: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v724: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v729: R<1>;
	let mut v733: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: bool;
	let mut v743: R<1>;
	let mut v745: R<2>;
	let mut v746: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v762: bool;
	let mut v756: R<1>;
	let mut v757: bool;
	let mut v790: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: bool;
	let mut v764: R<1>;
	let mut v965: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v803: R<1>;
	let mut v806: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: bool;
	let mut v765: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v778: R<2>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: bool;
	let mut v817: R<1>;
	let mut v821: R<1>;
	let mut v823: R<1>;
	let mut v829: R<1>;
	let mut v830: bool;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: bool;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v845: R<1>;
	let mut v847: R<1>;
	let mut v853: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v854: bool;
	let mut v929: bool;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: bool;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v936: bool;
	let mut v931: R<1>;
	let mut v862: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: bool;
	let mut v873: R<1>;
	let mut v939: R<1>;
	let mut v942: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v949: bool;
	let mut v879: u32;
	let mut v880: u32;
	let mut v881: bool;
	let mut v882: R<1>;
	let mut v885: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: bool;
	let mut v953: R<1>;
	let mut v956: R<1>;
	let mut v958: R<2>;
	let mut v959: R<1>;
	let mut v886: R<1>;
	let mut v889: R<1>;
	let mut v891: R<1>;
	let mut v897: R<1>;
	let mut v898: bool;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: bool;
	let mut v906: R<1>;
	let mut v908: R<1>;
	let mut v914: R<1>;
	let mut v915: bool;
	let mut v918: R<1>;
	let mut v920: R<1>;
	v26 = k;
	v57 = R([vdupq_n_u32(0); 1]);
	v82 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3 as u64)) as *const u32).read_unaligned();
	v86 = (cx.fp as u64).wrapping_add(7936);
	v87 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v89 = (cx.fp as u64).wrapping_add(60928);
	core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	core::ptr::copy((v87 as u64) as *const u8, (v86 as u64) as *mut u8, 176);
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
			v146 = cne_r(v114, splat(0u32 as u32));
			v147 = and_r(v133, v146);
			v148 = orr_r(v132, v147);
			v149 = bic_r(v133, v148);
			v150 = any(&v149);
			if v150 {
				v153 = (cx.fp as u64).wrapping_add(19968);
				v154 = (cx.fp as u64).wrapping_add(26880);
				iaed23c6a15af1a49(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v149, v86, v103);
				v156 = (cx.fp as u64).wrapping_add(58880);
				core::ptr::copy((v156 as u64) as *const u8, (v154 as u64) as *mut u8, 216);
				core::ptr::copy((v154 as u64) as *const u8, (v153 as u64) as *mut u8, 216);
				v160 = (((v100.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v161 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v149, v86, v160);
				v162 = i8b6b2fc5c531a87a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v149, v86, v103);
				v164 = (((v161.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v165 = v161.wrapping_add(504u64);
				v166 = (((v165 as u64)) as *const u32).read_unaligned();
				(v169, v170) = (v149, splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v171 = any(&v169);
						if v171 {
							v174 = clt_r(v170, splat(v162 as u32));
							v175 = and_r(v169, v174);
							v176 = any(&v175);
							if v176 {
								'b25: {
									v180 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v170));
									v183 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v175, v180), 1);
									v184 = add_r(v180, splat(4u32 as u32));
									v187 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v175, v184), 1);
									v188 = add_r(v180, splat(12u32 as u32));
									v191 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v175, v188), 1);
									v192 = ceq_r(v191, splat(0u32 as u32));
									v195 = and_r(v192, cgt_r(v187, splat(0u32 as u32)));
									v196 = and_r(v175, v195);
									v197 = any(&v196);
									if v197 {
										'b29: {
											v201 = add_r(splat(v164 as u32), mul_r(splat(4u32 as u32), v183));
											v204 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v196, v201), 1);
											v205 = add_r(v204, splat(20u32 as u32));
											v208 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v196, v205), 1);
											v209 = cne_r(v208, splat(0u32 as u32));
											v210 = v209;
											v211 = and_r(v196, v210);
											v212 = any(&v211);
											if v212 {
												v226 = (words1(v204)[first(&v211) & 7] as u32);
												v227 = ia42fbeb918715b69(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v211, v161, v226);
												v228 = bsl_r(v211, splat(if v227 { u32::MAX } else { 0 }), v209);
												v231 = v228;
												break 'b29;
											} else {
												v231 = v209;
												break 'b29;
											}
										}
										v232 = bsl_r(v196, v231, splat(if false { u32::MAX } else { 0 }));
										v215 = v232;
										break 'b25;
									} else {
										v215 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v216 = add_r(v180, splat(8u32 as u32));
								v218 = add64(splat64(v161 as u64), cat_w(v216, R([vdupq_n_u32(0); 1])));
								v219 = v215;
								v220 = bic_r(v175, v219);
								{ let i = words1(v216); stj_u32(v175, bsl_r(v220, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v223 = bic_r(v175, v148);
								v224 = any(&v223);
								if v224 {
									v235 = bsl_r(v223, add_r(v170, splat(1u32 as u32)), v170);
									(v169, v170) = (v223, v235);
									continue 'l13;
								} else {
									(v238, v239) = (v149, splat(0u32 as u32));
									break 'b18;
								}
							} else {
								(v238, v239) = (v149, splat(0u32 as u32));
								break 'b18;
							}
						} else {
							(v238, v239) = (v149, splat(0u32 as u32));
							break 'b18;
						}
					}
					'l18: loop {
						'b28: {
							v240 = any(&v238);
							if v240 {
								v243 = clt_r(v239, splat(v162 as u32));
								v244 = and_r(v238, v243);
								v245 = any(&v244);
								if v245 {
									'b36: {
										v249 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v239));
										v250 = add_r(v249, splat(8u32 as u32));
										v252 = add64(splat64(v161 as u64), cat_w(v250, R([vdupq_n_u32(0); 1])));
										v253 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v244, v250), 1);
										v255 = cne_r(and_r(v253, splat(1u32 as u32)), splat(0u32 as u32));
										v256 = v255;
										v257 = and_r(v244, v256);
										v258 = any(&v257);
										if v258 {
											v263 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v257, v249), 1);
											v265 = add_r(splat(v164 as u32), mul_r(splat(4u32 as u32), v263));
											v268 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v257, v265), 1);
											v269 = add_r(v268, splat(8u32 as u32));
											v272 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v257, v269), 1);
											v273 = (words1(v272)[first(&v257) & 7] as u32);
											v274 = i5e39576231ecf18b(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v257, v161, v162, v164, v273, v273);
											v275 = bsl_r(v257, splat(if v274 { u32::MAX } else { 0 }), v255);
											v278 = v275;
											break 'b36;
										} else {
											v278 = v255;
											break 'b36;
										}
									}
									'b46: {
										v279 = v278;
										v280 = and_r(v244, v279);
										v281 = any(&v280);
										if v281 {
											v283 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v280, v250), 1);
											{ let i = words1(v250); stj_u32(v280, orr_r(v283, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b46;
										} else {
											break 'b46;
										}
									}
									v288 = bic_r(v244, v148);
									v289 = any(&v288);
									if v289 {
										v292 = bsl_r(v288, add_r(v239, splat(1u32 as u32)), v239);
										(v238, v239) = (v288, v292);
										continue 'l18;
									} else {
										(v295, v296) = (v149, splat(0u32 as u32));
										break 'b28;
									}
								} else {
									(v295, v296) = (v149, splat(0u32 as u32));
									break 'b28;
								}
							} else {
								(v295, v296) = (v149, splat(0u32 as u32));
								break 'b28;
							}
						}
						'l28: loop {
							'b39: {
								v297 = any(&v295);
								if v297 {
									v300 = clt_r(v296, splat(v162 as u32));
									v301 = and_r(v295, v300);
									v302 = any(&v301);
									if v302 {
										'b47: {
											v306 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v296));
											v307 = add_r(v306, splat(12u32 as u32));
											v310 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v301, v307), 1);
											v311 = ceq_r(v310, splat(0u32 as u32));
											v312 = v311;
											v313 = and_r(v301, v312);
											v314 = add_r(v306, splat(4u32 as u32));
											v317 = ld_u32(base_on(&v313, 0u64.wrapping_add((v161 as u64))), ix_on(v313, v314), 1);
											v319 = and_r(v311, cgt_r(v317, splat(0u32 as u32)));
											v320 = v319;
											v321 = and_r(v301, v320);
											v322 = any(&v321);
											if v322 {
												v325 = (words1(v296)[first(&v321) & 7] as u32);
												v326 = idbe6c59cf0513012(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v321, v161, v162, v164, v325);
												v327 = bsl_r(v321, splat(if v326 { u32::MAX } else { 0 }), v319);
												v330 = v327;
												break 'b47;
											} else {
												v330 = v319;
												break 'b47;
											}
										}
										'b59: {
											v331 = v330;
											v332 = and_r(v301, v331);
											v333 = any(&v332);
											if v333 {
												v335 = add_r(v306, splat(8u32 as u32));
												v337 = add64(splat64(v161 as u64), cat_w(v335, R([vdupq_n_u32(0); 1])));
												v338 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v332, v335), 1);
												{ let i = words1(v335); stj_u32(v332, orr_r(v338, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v343 = bic_r(v301, v148);
										v344 = any(&v343);
										if v344 {
											v347 = bsl_r(v343, add_r(v296, splat(1u32 as u32)), v296);
											(v295, v296) = (v343, v347);
											continue 'l28;
										} else {
											(v350, v351) = (v149, splat(0u32 as u32));
											break 'b39;
										}
									} else {
										(v350, v351) = (v149, splat(0u32 as u32));
										break 'b39;
									}
								} else {
									(v350, v351) = (v149, splat(0u32 as u32));
									break 'b39;
								}
							}
							'l39: loop {
								'b50: {
									v352 = any(&v350);
									if v352 {
										v355 = clt_r(v351, splat(v162 as u32));
										v356 = and_r(v350, v355);
										v357 = any(&v356);
										if v357 {
											'b60: {
												v361 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v351));
												v362 = add_r(v361, splat(8u32 as u32));
												v365 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v356, v362), 1);
												v368 = cne_r(and_r(v365, splat(8u32 as u32)), splat(0u32 as u32));
												v369 = and_r(v356, v368);
												v370 = any(&v369);
												if v370 {
													v373 = add_r(v361, splat(12u32 as u32));
													{ let i = words1(v373); stj_u32(v369, splat(9u32 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v379 = bic_r(v356, v148);
											v380 = any(&v379);
											if v380 {
												v383 = bsl_r(v379, add_r(v351, splat(1u32 as u32)), v351);
												(v350, v351) = (v379, v383);
												continue 'l39;
											} else {
												(v386, v387, v388, v389, v390, v391, v392) = (v149, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b50;
											}
										} else {
											(v386, v387, v388, v389, v390, v391, v392) = (v149, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b50;
										}
									} else {
										(v386, v387, v388, v389, v390, v391, v392) = (v149, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b50;
									}
								}
								'l50: loop {
									'b63: {
										v393 = any(&v386);
										if v393 {
											v402 = clt_r(v387, splat(v162 as u32));
											v403 = and_r(v386, v402);
											v404 = any(&v403);
											if v404 {
												'b73: {
													v408 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v387));
													v411 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v403, v408), 1);
													v412 = add_r(v408, splat(4u32 as u32));
													v415 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v403, v412), 1);
													v416 = add_r(v408, splat(12u32 as u32));
													v419 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v403, v416), 1);
													v421 = cne_r(v419, splat(0u32 as u32));
													v422 = and_r(v403, v421);
													v423 = bic_r(v403, v422);
													v424 = bic_r(v423, v148);
													v425 = any(&v424);
													if v425 {
														v428 = (words1(v387)[first(&v424) & 7] as u32);
														v429 = i8ad14344721c53d8(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v424, v161, v162, v164, v428);
														(v440, v441, v442, v443, v444, v445, v446) = (v424, splat(0u32 as u32), v388, v389, v390, v391, v392);
														'l72: loop {
															v447 = any(&v440);
															if v447 {
																v450 = clt_r(v441, v415);
																v451 = and_r(v440, v450);
																v452 = any(&v451);
																if v452 {
																	'b92: {
																		v457 = add_r(splat(v164 as u32), mul_r(splat(4u32 as u32), add_r(v411, v441)));
																		v460 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v451, v457), 1);
																		v461 = add_r(v460, splat(20u32 as u32));
																		v464 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v451, v461), 1);
																		v466 = ceq_r(v464, splat(0u32 as u32));
																		v467 = and_r(v451, v466);
																		v468 = bic_r(v451, v467);
																		v470 = ceq_r(v464, splat(2u32 as u32));
																		v471 = and_r(v468, v470);
																		v472 = bsl_r(v471, splat(3u32 as u32), splat(0u32 as u32));
																		v473 = orr_r(v467, v471);
																		v474 = bic_r(v468, v473);
																		v475 = add_r(v460, splat(16u32 as u32));
																		v478 = ld_u32(base_on(&v474, 0u64.wrapping_add((v161 as u64))), ix_on(v474, v475), 1);
																		v480 = ceq_r(v478, splat(4294967295u32 as u32));
																		v481 = bic_r(v474, v480);
																		v483 = bsl_r(v474, bsl_r(v481, splat(2u32 as u32), splat(1u32 as u32)), v472);
																		if v429 {
																			v487 = bsl_r(v451, ceq_r(v483, splat(3u32 as u32)), splat(if v429 { u32::MAX } else { 0 }));
																			v490 = v487;
																			break 'b92;
																		} else {
																			v490 = splat(if v429 { u32::MAX } else { 0 });
																			break 'b92;
																		}
																	}
																	'b103: {
																		v491 = v490;
																		v492 = and_r(v451, v491);
																		v493 = bic_r(v451, v492);
																		v494 = bic_r(v493, v148);
																		v495 = any(&v494);
																		if v495 {
																			'b110: {
																				v498 = ceq_r(v483, splat(0u32 as u32));
																				v499 = and_r(v494, v498);
																				v500 = bic_r(v494, v498);
																				v502 = bsl_r(v499, add_r(v442, splat(1u32 as u32)), v442);
																				v504 = ceq_r(v483, splat(1u32 as u32));
																				v505 = and_r(v500, v504);
																				v506 = bic_r(v500, v504);
																				v508 = bsl_r(v505, add_r(v443, splat(1u32 as u32)), v443);
																				v509 = ceq_r(v483, splat(2u32 as u32));
																				v510 = v509;
																				v511 = and_r(v506, v510);
																				v512 = bic_r(v506, v510);
																				v514 = bsl_r(v511, add_r(v444, splat(1u32 as u32)), v444);
																				v516 = bsl_r(v512, add_r(v445, splat(1u32 as u32)), v445);
																				v517 = and_r(v494, v510);
																				v518 = any(&v517);
																				if v518 {
																					'b117: {
																						v530 = add_r(add_r(v460, splat(48u32 as u32)), splat(4u32 as u32));
																						v533 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v517, v530), 1);
																						v534 = add_r(v460, splat(8u32 as u32));
																						v537 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v517, v534), 1);
																						v538 = ceq_r(v533, v537);
																						v539 = v538;
																						v540 = bic_r(v517, v539);
																						v541 = any(&v540);
																						if v541 {
																							v550 = (words1(v533)[first(&v540) & 7] as u32);
																							v551 = (words1(v537)[first(&v540) & 7] as u32);
																							v552 = i5e39576231ecf18b(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v540, v161, v162, v164, v550, v551);
																							v553 = bsl_r(v540, splat(if v552 { u32::MAX } else { 0 }), v538);
																							v556 = v553;
																							break 'b117;
																						} else {
																							v556 = v538;
																							break 'b117;
																						}
																					}
																					v557 = bsl_r(v517, v556, v509);
																					v544 = v557;
																					break 'b110;
																				} else {
																					v544 = v509;
																					break 'b110;
																				}
																			}
																			v545 = v544;
																			v546 = and_r(v494, v545);
																			v548 = bsl_r(v546, add_r(v446, splat(1u32 as u32)), v446);
																			(v521, v522, v523, v524, v525) = (v502, v508, v514, v516, v548);
																			break 'b103;
																		} else {
																			(v521, v522, v523, v524, v525) = (v442, v443, v444, v445, v446);
																			break 'b103;
																		}
																	}
																	v526 = bic_r(v451, v148);
																	v527 = any(&v526);
																	if v527 {
																		v560 = bsl_r(v526, add_r(v441, splat(1u32 as u32)), v441);
																		(v440, v441, v442, v443, v444, v445, v446) = (v526, v560, v521, v522, v523, v524, v525);
																		continue 'l72;
																	} else {
																		(v432, v433, v434, v435, v436) = (v521, v522, v523, v524, v525);
																		break 'b73;
																	}
																} else {
																	(v432, v433, v434, v435, v436) = (v442, v443, v444, v445, v446);
																	break 'b73;
																}
															} else {
																(v432, v433, v434, v435, v436) = (v442, v443, v444, v445, v446);
																break 'b73;
															}
														}
													} else {
														(v432, v433, v434, v435, v436) = (v388, v389, v390, v391, v392);
														break 'b73;
													}
												}
												v437 = bic_r(v403, v148);
												v438 = any(&v437);
												if v438 {
													v564 = bsl_r(v437, add_r(v387, splat(1u32 as u32)), v387);
													(v386, v387, v388, v389, v390, v391, v392) = (v437, v564, v432, v433, v434, v435, v436);
													continue 'l50;
												} else {
													(v395, v396, v397, v398, v399) = (v432, v433, v434, v436, v435);
													break 'b63;
												}
											} else {
												(v395, v396, v397, v398, v399) = (v388, v389, v390, v392, v391);
												break 'b63;
											}
										} else {
											(v395, v396, v397, v398, v399) = (v388, v389, v390, v392, v391);
											break 'b63;
										}
									}
									if v150 {
										v568 = add_r(splat(v166 as u32), mul_r(splat(4u32 as u32), v395));
										v570 = add_r(v568, mul_r(splat(4u32 as u32), v396));
										v572 = add_r(v570, mul_r(splat(4u32 as u32), v397));
										(v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587) = (v149, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v398, splat(0u32 as u32));
										'l74: loop {
											'b85: {
												v588 = any(&v575);
												if v588 {
													v598 = clt_r(v576, splat(v162 as u32));
													v599 = and_r(v575, v598);
													v600 = any(&v599);
													if v600 {
														'b93: {
															v604 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v576));
															v607 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v599, v604), 1);
															v608 = add_r(v604, splat(4u32 as u32));
															v611 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v599, v608), 1);
															v612 = add_r(v604, splat(12u32 as u32));
															v615 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v599, v612), 1);
															v617 = cne_r(v615, splat(0u32 as u32));
															v618 = and_r(v599, v617);
															v619 = any(&v618);
															if v619 {
																v623 = bsl_r(v618, add_r(v577, splat(1u32 as u32)), v577);
																v624 = (cx.fp as u64).wrapping_add(20144);
																v625 = (((v624 as u64)) as *const u32).read_unaligned();
																v626 = fla((cx.fp as u64).wrapping_add(44032), 176);
																cpy(at((cx.fp as u64).wrapping_add(44032), iota(0), 176), [(v86 as u64); 8], &v618, 176);
																v628 = i81ce5ac16251d0cb(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v618, v626, splat(v625 as u32), v576);
																v629 = fla((cx.fp as u64).wrapping_add(50432), 80);
																if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v618, v626, v628);
																v631 = fla((cx.fp as u64).wrapping_add(62464), 80);
																cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v618, 80);
																v633 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v618, v629, v576, splat(0u32 as u32));
																v634 = lo::<1, 2>(v633);
																v635 = (((v624 as u64)) as *const u32).read_unaligned();
																cpy(at((cx.fp as u64).wrapping_add(44032), iota(0), 176), [(v86 as u64); 8], &v618, 176);
																v637 = i81ce5ac16251d0cb(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v618, v626, splat(v635 as u32), v576);
																if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v618, v626, v637);
																cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v618, 80);
																v640 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v618, v629, v576, splat(1u32 as u32));
																v641 = lo::<1, 2>(v640);
																v642 = ceq_r(v578, splat(0u32 as u32));
																v644 = orr_r(v642, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v634.0[r]), vreinterpretq_s32_u32(v579.0[r])))));
																v645 = ceq_r(v634, v579);
																v649 = orr_r(v644, and_r(v645, clt_r(v641, v580)));
																v650 = and_r(v618, v649);
																v651 = bsl_r(v650, v634, v579);
																v652 = bsl_r(v650, v641, v580);
																v653 = bsl_r(v650, v615, v578);
																(v656, v657, v658, v659, v660) = (v618, v623, v653, v651, v652);
																break 'b93;
															} else {
																(v656, v657, v658, v659, v660) = (v57, v577, v578, v579, v580);
																break 'b93;
															}
														}
														'b105: {
															v661 = bic_r(v599, v656);
															v662 = bic_r(v661, v148);
															v663 = any(&v662);
															if v663 {
																v665 = (words1(v576)[first(&v662) & 7] as u32);
																v666 = i8ad14344721c53d8(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v662, v161, v162, v164, v665);
																(v679, v680, v681, v682, v683, v684, v685, v686, v687) = (v662, splat(0u32 as u32), v581, v582, v583, v584, v585, v586, v587);
																'l104: loop {
																	v688 = any(&v679);
																	if v688 {
																		v691 = clt_r(v680, v611);
																		v692 = and_r(v679, v691);
																		v693 = any(&v692);
																		if v693 {
																			'b122: {
																				v696 = add_r(v607, v680);
																				v698 = add_r(splat(v164 as u32), mul_r(splat(4u32 as u32), v696));
																				v701 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v692, v698), 1);
																				v702 = add_r(v701, splat(24u32 as u32));
																				v705 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v692, v702), 1);
																				v706 = add_r(v701, splat(48u32 as u32));
																				v707 = add_r(v701, splat(20u32 as u32));
																				v710 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v692, v707), 1);
																				v712 = ceq_r(v710, splat(0u32 as u32));
																				v713 = and_r(v692, v712);
																				v714 = bic_r(v692, v713);
																				v716 = ceq_r(v710, splat(2u32 as u32));
																				v717 = and_r(v714, v716);
																				v718 = bsl_r(v717, splat(3u32 as u32), splat(0u32 as u32));
																				v719 = orr_r(v713, v717);
																				v720 = bic_r(v714, v719);
																				v721 = add_r(v701, splat(16u32 as u32));
																				v724 = ld_u32(base_on(&v720, 0u64.wrapping_add((v161 as u64))), ix_on(v720, v721), 1);
																				v726 = ceq_r(v724, splat(4294967295u32 as u32));
																				v727 = bic_r(v720, v726);
																				v729 = bsl_r(v720, bsl_r(v727, splat(2u32 as u32), splat(1u32 as u32)), v718);
																				if v666 {
																					v733 = bsl_r(v692, ceq_r(v729, splat(3u32 as u32)), splat(if v666 { u32::MAX } else { 0 }));
																					v736 = v733;
																					break 'b122;
																				} else {
																					v736 = splat(if v666 { u32::MAX } else { 0 });
																					break 'b122;
																				}
																			}
																			'b126: {
																				v737 = v736;
																				v738 = and_r(v692, v737);
																				v739 = bic_r(v692, v738);
																				v740 = bic_r(v739, v148);
																				v741 = any(&v740);
																				if v741 {
																					v743 = add_r(v701, splat(8u32 as u32));
																					v745 = add64(splat64(v161 as u64), cat_w(v743, R([vdupq_n_u32(0); 1])));
																					v746 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v740, v743), 1);
																					(v759, v760, v761) = (v740, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l125: loop {
																						'b133: {
																							v762 = any(&v759);
																							if v762 {
																								v790 = clt_r(v760, splat(8u32 as u32));
																								v793 = and_r(v790, ceq_r(v761, splat(4294967295u32 as u32)));
																								v794 = and_r(v759, v793);
																								v795 = any(&v794);
																								if v795 {
																									v798 = cne_r(v746, splat(0u32 as u32));
																									v799 = v798;
																									v800 = and_r(v794, v799);
																									v803 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v760)));
																									v806 = ld_u32(base_on(&v800, 0u64.wrapping_add((v161 as u64))), ix_on(v800, v803), 1);
																									v809 = and_r(v798, ceq_r(v806, v746));
																									v810 = and_r(v794, v809);
																									v811 = bsl_r(v810, v760, v761);
																									v812 = bic_r(v794, v148);
																									v813 = any(&v812);
																									if v813 {
																										v817 = bsl_r(v812, add_r(v760, splat(1u32 as u32)), v760);
																										(v759, v760, v761) = (v812, v817, v811);
																										continue 'l125;
																									} else {
																										v764 = v811;
																										break 'b133;
																									}
																								} else {
																									v764 = v761;
																									break 'b133;
																								}
																							} else {
																								v764 = v761;
																								break 'b133;
																							}
																						}
																						'b138: {
																							v765 = add_r(v701, splat(44u32 as u32));
																							{ let i = words1(v765); stj_u32(v740, v764, |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v769 = ceq_r(v764, splat(4294967295u32 as u32));
																							v770 = ceq_r(v729, splat(0u32 as u32));
																							v772 = and_r(v769, v770);
																							v773 = and_r(v740, v772);
																							v775 = bsl_r(v773, add_r(v681, splat(1u32 as u32)), v681);
																							v776 = add_r(v701, splat(28u32 as u32));
																							v778 = add64(splat64(v161 as u64), cat_w(v776, R([vdupq_n_u32(0); 1])));
																							v779 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v740, v776), 1);
																							v781 = cgt_r(v779, v682);
																							v782 = and_r(v740, v781);
																							v783 = ld_u32(base_on(&v782, 0u64.wrapping_add((v161 as u64))), ix_on(v782, v776), 1);
																							v784 = bsl_r(v782, v783, v682);
																							v785 = v770;
																							v786 = and_r(v740, v785);
																							v787 = bic_r(v740, v785);
																							v788 = any(&v786);
																							if v788 {
																								v821 = bsl_r(v786, add_r(v683, splat(1u32 as u32)), v683);
																								v823 = add_r(splat(v166 as u32), mul_r(splat(4u32 as u32), v683));
																								{ let i = words1(v823); stj_u32(v786, v696, |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v829 = v821;
																								break 'b138;
																							} else {
																								v829 = v683;
																								break 'b138;
																							}
																						}
																						'b143: {
																							v830 = any(&v787);
																							if v830 {
																								'b144: {
																									v833 = ceq_r(v729, splat(1u32 as u32));
																									v834 = and_r(v787, v833);
																									v835 = bic_r(v787, v833);
																									v836 = any(&v834);
																									if v836 {
																										v845 = bsl_r(v834, add_r(v684, splat(1u32 as u32)), v684);
																										v847 = add_r(v568, mul_r(splat(4u32 as u32), v684));
																										{ let i = words1(v847); stj_u32(v834, v696, |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v853 = v845;
																										break 'b144;
																									} else {
																										v853 = v684;
																										break 'b144;
																									}
																								}
																								v854 = any(&v835);
																								if v854 {
																									'b157: {
																										v856 = ceq_r(v729, splat(2u32 as u32));
																										v857 = v856;
																										v858 = and_r(v835, v857);
																										v859 = any(&v858);
																										if v859 {
																											'b162: {
																												v862 = add_r(v706, splat(4u32 as u32));
																												v865 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v858, v862), 1);
																												v866 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v858, v743), 1);
																												v867 = ceq_r(v865, v866);
																												v868 = v867;
																												v869 = bic_r(v858, v868);
																												v870 = any(&v869);
																												if v870 {
																													v879 = (words1(v865)[first(&v869) & 7] as u32);
																													v880 = (words1(v866)[first(&v869) & 7] as u32);
																													v881 = i5e39576231ecf18b(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v869, v161, v162, v164, v879, v880);
																													v882 = bsl_r(v869, splat(if v881 { u32::MAX } else { 0 }), v867);
																													v885 = v882;
																													break 'b162;
																												} else {
																													v885 = v867;
																													break 'b162;
																												}
																											}
																											v886 = bsl_r(v858, v885, v856);
																											v873 = v886;
																											break 'b157;
																										} else {
																											v873 = v856;
																											break 'b157;
																										}
																									}
																									'b165: {
																										v874 = v873;
																										v875 = and_r(v835, v874);
																										v876 = bic_r(v835, v874);
																										v877 = any(&v875);
																										if v877 {
																											v889 = bsl_r(v875, add_r(v685, splat(1u32 as u32)), v685);
																											v891 = add_r(v570, mul_r(splat(4u32 as u32), v685));
																											{ let i = words1(v891); stj_u32(v875, v696, |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v897 = v889;
																											break 'b165;
																										} else {
																											v897 = v685;
																											break 'b165;
																										}
																									}
																									v898 = any(&v876);
																									if v898 {
																										'b170: {
																											v900 = and_r(v876, v857);
																											v901 = bic_r(v876, v857);
																											v902 = any(&v900);
																											if v902 {
																												v906 = bsl_r(v900, add_r(v686, splat(1u32 as u32)), v686);
																												v908 = add_r(v570, mul_r(splat(4u32 as u32), v686));
																												{ let i = words1(v908); stj_u32(v900, v696, |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v914 = v906;
																												break 'b170;
																											} else {
																												v914 = v686;
																												break 'b170;
																											}
																										}
																										v915 = any(&v901);
																										if v915 {
																											v918 = bsl_r(v901, add_r(v687, splat(1u32 as u32)), v687);
																											v920 = add_r(v572, mul_r(splat(4u32 as u32), v687));
																											{ let i = words1(v920); stj_u32(v901, v696, |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v839, v840, v841, v842) = (v853, v897, v914, v918);
																											break 'b143;
																										} else {
																											(v839, v840, v841, v842) = (v853, v897, v914, v687);
																											break 'b143;
																										}
																									} else {
																										(v839, v840, v841, v842) = (v853, v897, v686, v687);
																										break 'b143;
																									}
																								} else {
																									(v839, v840, v841, v842) = (v853, v685, v686, v687);
																									break 'b143;
																								}
																							} else {
																								(v839, v840, v841, v842) = (v684, v685, v686, v687);
																								break 'b143;
																							}
																						}
																						(v926, v927, v928) = (v740, splat(0u32 as u32), v706);
																						'l145: loop {
																							'b154: {
																								v929 = any(&v926);
																								if v929 {
																									v934 = clt_r(v927, v705);
																									v935 = and_r(v926, v934);
																									v936 = any(&v935);
																									if v936 {
																										v939 = add_r(v928, splat(8u32 as u32));
																										v942 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v935, v939), 1);
																										v947 = bsl_r(v935, add_r(v928, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v942)))), v928);
																										v948 = bic_r(v935, v148);
																										v949 = any(&v948);
																										if v949 {
																											v953 = bsl_r(v948, add_r(v927, splat(1u32 as u32)), v927);
																											(v926, v927, v928) = (v948, v953, v947);
																											continue 'l145;
																										} else {
																											v931 = v947;
																											break 'b154;
																										}
																									} else {
																										v931 = v928;
																										break 'b154;
																									}
																								} else {
																									v931 = v928;
																									break 'b154;
																								}
																							}
																							if v666 {
																								v956 = add_r(v931, splat(12u32 as u32));
																								v958 = add64(splat64(v161 as u64), cat_w(v956, R([vdupq_n_u32(0); 1])));
																								v959 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v740, v956), 1);
																								{ let i = words1(v956); stj_u32(v740, orr_r(v959, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v749, v750, v751, v752, v753, v754, v755) = (v775, v784, v829, v839, v840, v841, v842);
																								break 'b126;
																							} else {
																								(v749, v750, v751, v752, v753, v754, v755) = (v775, v784, v829, v839, v840, v841, v842);
																								break 'b126;
																							}
																						}
																					}
																				} else {
																					(v749, v750, v751, v752, v753, v754, v755) = (v681, v682, v683, v684, v685, v686, v687);
																					break 'b126;
																				}
																			}
																			v756 = bic_r(v692, v148);
																			v757 = any(&v756);
																			if v757 {
																				v965 = bsl_r(v756, add_r(v680, splat(1u32 as u32)), v680);
																				(v679, v680, v681, v682, v683, v684, v685, v686, v687) = (v756, v965, v749, v750, v751, v752, v753, v754, v755);
																				continue 'l104;
																			} else {
																				(v669, v670, v671, v672, v673, v674, v675) = (v749, v750, v751, v752, v753, v754, v755);
																				break 'b105;
																			}
																		} else {
																			(v669, v670, v671, v672, v673, v674, v675) = (v681, v682, v683, v684, v685, v686, v687);
																			break 'b105;
																		}
																	} else {
																		(v669, v670, v671, v672, v673, v674, v675) = (v681, v682, v683, v684, v685, v686, v687);
																		break 'b105;
																	}
																}
															} else {
																(v669, v670, v671, v672, v673, v674, v675) = (v581, v582, v583, v584, v585, v586, v587);
																break 'b105;
															}
														}
														v676 = bic_r(v599, v148);
														v677 = any(&v676);
														if v677 {
															v969 = bsl_r(v676, add_r(v576, splat(1u32 as u32)), v576);
															(v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587) = (v676, v969, v657, v658, v659, v660, v669, v670, v671, v672, v673, v674, v675);
															continue 'l74;
														} else {
															(v590, v591, v592, v593, v594, v595) = (v657, v670, v669, v658, v659, v660);
															break 'b85;
														}
													} else {
														(v590, v591, v592, v593, v594, v595) = (v577, v582, v581, v578, v579, v580);
														break 'b85;
													}
												} else {
													(v590, v591, v592, v593, v594, v595) = (v577, v582, v581, v578, v579, v580);
													break 'b85;
												}
											}
											if v150 {
												'b100: {
													v972 = v161.wrapping_add(476u64);
													v973 = i3892f047d6696c6c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v149, v161, v162);
													(((v972 as u64)) as *mut u32).write_unaligned(v973);
													(((v161.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v590)[last(&v149)] as u32));
													(((v161.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v591)[last(&v149)] as u32));
													(((v161.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v395)[last(&v149)] as u32));
													(((v165 as u64)) as *mut u32).write_unaligned(v166);
													(((v161.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v396)[last(&v149)] as u32));
													(((v161.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v568)[last(&v149)] as u32));
													(((v161.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v397)[last(&v149)] as u32));
													(((v161.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v570)[last(&v149)] as u32));
													(((v161.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v399)[last(&v149)] as u32));
													(((v161.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v572)[last(&v149)] as u32));
													(((v161.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v592)[last(&v149)] as u32));
													(((v161.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v398)[last(&v149)] as u32));
													v999 = cne_r(v593, splat(0u32 as u32));
													v1000 = and_r(v149, v999);
													v1001 = any(&v1000);
													if v1001 {
														(((v161.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v593)[last(&v1000)] as u32));
														(((v161.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v594)[last(&v1000)] as i32));
														(((v161.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v595)[last(&v1000)] as u32));
														break 'b100;
													} else {
														break 'b100;
													}
												}
												v1012 = v111.wrapping_add(412u64);
												v1014 = (((v161.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1012 as u64)) as *mut u32).write_unaligned(v1014.wrapping_sub(320u32));
												v1018 = cne_r(v590, splat(0u32 as u32));
												v1019 = and_r(v149, v1018);
												v1020 = any(&v1019);
												if v1020 {
													v1022 = v111.wrapping_add(360u64);
													(((v1022 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v593))[last(&v1019)] as u32));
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
		} else {
			return ;
		}
	}
}

/// `k0_pass_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07d0d11482b1a2da(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v151: u32;
	let mut v154: u32;
	let mut v158: R<1>;
	let mut v160: R<2>;
	let mut v162: u64;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v174: u32;
	let mut v184: u32;
	let mut v188: R<1>;
	v10 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(52736);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v10, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v10, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v10, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v10, v101);
		v103 = bic_r(v10, v102);
		v104 = any(&v103);
		if v104 {
			'b14: {
				v115 = fla((cx.fp as u64).wrapping_add(28160), 4);
				{ let i = words1(iota(0)); stj_u32(v103, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(28160)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v117 = fla((cx.fp as u64).wrapping_add(19968), 248);
				v118 = fla((cx.fp as u64).wrapping_add(27904), 4);
				v119 = i33b062976cac2db0(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v103, splat64(v56 as u64), v70, v73, v84, v117, v118);
				v120 = fla((cx.fp as u64).wrapping_add(28672), 152);
				zrob((cx.fp as u64).wrapping_add(28672), &v103, 152);
				zro(at((cx.fp as u64).wrapping_add(28672), iota(0), 152), &v103, 36);
				{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(28672)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v124 = fla((cx.fp as u64).wrapping_add(28708), 152);
				zro(at((cx.fp as u64).wrapping_add(28708), iota(0), 152), &v103, 36);
				{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(28708)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v127 = fla((cx.fp as u64).wrapping_add(28744), 152);
				zro(at((cx.fp as u64).wrapping_add(28744), iota(0), 152), &v103, 72);
				{ let i = words1(iota(0)); stj_u64(v103, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(28744)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v130 = fla((cx.fp as u64).wrapping_add(28816), 152);
				{ let i = words1(iota(0)); stj_u8(v103, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(28816)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v132 = fla((cx.fp as u64).wrapping_add(28820), 152);
				{ let i = words1(iota(0)); stj_u32(v103, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(28820)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v134 = ib7f4047e2332721e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v103, v117, v120, v119, v115);
				v136 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v103, v56, v136);
				v138 = (cx.fp as u64).wrapping_add(35840);
				core::ptr::copy((v56 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
				v140 = (((v73 as u64)) as *const u64).read_unaligned();
				v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v103, v138, ((v140 as u32)));
				v144 = (((v70.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v103, v56, v144);
				v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v148 = (v147 as u32);
				if v104 {
					v151 = 0u32;
					'l13: loop {
						v154 = 420u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
						v158 = add_r(splat(v154 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v84), splat(v151 as u32))));
						v160 = add64(splat64(v137 as u64), cat_w(v158, R([vdupq_n_u32(0); 1])));
						v162 = ((v151 as u64)).wrapping_mul(4u64);
						v164 = ld_u32(((cx.fp as u64).wrapping_add(28672).wrapping_add((v162 as u64))) as *const u8, iota(0), 152);
						{ let i = words1(v158); stj_u32(v103, v164, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v104 {
							v174 = v151.wrapping_add(1u32);
							if v104 {
								if ((v174 < 9u32)) {
									v151 = v174;
									continue 'l13;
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
				} else {
					break 'b14;
				}
			}
			v168 = cne_r(v134, splat(4294967295u32 as u32));
			v169 = and_r(v103, v168);
			v170 = any(&v169);
			if v170 {
				v184 = 420u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
				v188 = add_r(splat(v184 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v84), splat(0u32 as u32))));
				{ let i = words1(v188); stj_u32(v169, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_xpasses_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07ecce24b4386651(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v43: u32;
	let mut v45: u32;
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
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v79: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: u64;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v167: R<1>;
	let mut v154: u64;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v163: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v43 = 0u32;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		(v65, v66) = (v60, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v67 = any(&v65);
				if v67 {
					v71 = clt_r(v66, splat(v45 as u32));
					v72 = and_r(v65, v71);
					v73 = any(&v72);
					if v73 {
						'b13: {
							v79 = mul_r(v66, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
							v81 = mul64(cat_w(v79, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v82 = add64(splat64(a4 as u64), v81);
							v83 = add64(splat64(a5 as u64), v81);
							v86 = ((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
							v87 = add64(v82, splat64(v86 as u64));
							v88 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v86 as u64))) as *const u8, ix_on(v72, v79), 4);
							v89 = ceq_r(v88, splat(0u32 as u32));
							v90 = v89;
							v91 = bic_r(v72, v90);
							v92 = any(&v91);
							if v92 {
								v96 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v91, v79), 4);
								v97 = cne_r(v96, splat(0u32 as u32));
								v98 = v97;
								v99 = bic_r(v91, v98);
								v101 = ld_u32(base_on(&v99, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v99, v79), 4);
								v104 = bsl_r(v91, orr_r(v97, cne_r(v101, splat(0u32 as u32))), v89);
								v107 = v104;
								break 'b13;
							} else {
								v107 = v89;
								break 'b13;
							}
						}
						'b16: {
							v108 = v107;
							v109 = and_r(v72, v108);
							v110 = any(&v109);
							if v110 {
								v112 = (l64(v82)[first(&v109) & 7] as u64);
								iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v112, a3, 0u32);
								v116 = v109;
								break 'b16;
							} else {
								v116 = v35;
								break 'b16;
							}
						}
						'b21: {
							v117 = bic_r(v72, v116);
							v118 = bic_r(v117, v59);
							v119 = any(&v118);
							if v119 {
								'b22: {
									v124 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v66, splat(v48 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v127 = add64(splat64(a2 as u64), cat_w(mul_r(v66, splat(v50 as u32)), R([vdupq_n_u32(0); 1])));
									v128 = (l64(v124)[first(&v118) & 7] as u64);
									v129 = (l64(v127)[first(&v118) & 7] as u64);
									v130 = (l64(v82)[first(&v118) & 7] as u64);
									v131 = (l64(v83)[first(&v118) & 7] as u64);
									v132 = i0e68d26c8ceb39ed(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v51, v128, v129, a3, v130, v131);
									v133 = v132;
									v134 = bic_r(v118, v133);
									{ let i = words1(v79); stj_u32(v118, bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v86 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v137 = and_r(v118, v133);
									v138 = any(&v137);
									if v138 {
										v146 = ((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
										v147 = add64(v82, splat64(v146 as u64));
										v148 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v146 as u64))) as *const u8, ix_on(v137, v79), 4);
										{ let i = words1(v79); stj_u32(v137, add_r(v148, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v146 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b22;
									} else {
										break 'b22;
									}
								}
								'b27: {
									if v138 {
										v154 = (l64(v124)[first(&v137) & 7] as u64);
										v155 = (l64(v127)[first(&v137) & 7] as u64);
										v156 = (l64(v82)[first(&v137) & 7] as u64);
										v157 = (l64(v83)[first(&v137) & 7] as u64);
										v158 = iffddccb4c0422a87(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v51, v154, v155, a3, v156, v157);
										v161 = v158;
										break 'b27;
									} else {
										v161 = splat(v43 as u32);
										break 'b27;
									}
								}
								v163 = (words1(bsl_r(v134, splat(0u32 as u32), v161))[first(&v118) & 7] as u32);
								iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v130, a3, v163);
								break 'b21;
							} else {
								break 'b21;
							}
						}
						v141 = bic_r(v72, v59);
						v142 = any(&v141);
						if v142 {
							v167 = bsl_r(v141, add_r(v66, splat(1u32 as u32)), v66);
							(v65, v66) = (v141, v167);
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
			if v61 {
				i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `sk_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07f827bd68cc18fd(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v9: R<1>;
	let mut v24: u64;
	let mut v30: u64;
	let mut v28: u64;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v48: R<1>;
	let mut v49: i64;
	let mut v52: u64;
	let mut v55: u64;
	let mut v56: u64;
	let mut v74: u64;
	let mut v79: u64;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: u64;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: u64;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v222: R<1>;
	let mut v127: u32;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v128: u64;
	let mut v145: bool;
	let mut v135: u32;
	let mut v147: R<2>;
	let mut v149: u64;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: u64;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v179: R<2>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v219: R<1>;
	let mut v209: R<2>;
	let mut v211: R<1>;
	let mut v190: R<1>;
	let mut v191: u64;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	'b3: {
		v9 = k;
		v24 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((a2 < v24)) {
			v30 = a2;
			break 'b3;
		} else {
			v28 = (((a0 as u64)) as *const u64).read_unaligned();
			v30 = v28;
			break 'b3;
		}
	}
	if ((v30 == 0u64)) {
		return ;
	} else {
		v35 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v9, 0u64, 0u32, a1);
		v37 = v35;
		v39 = lo::<1, 2>(shr64(v37, (56u64 as u32) % 64));
		v41 = orr_r(shl64(v37, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v43, v44, v45) = (v9, v41, splat(0u32 as u32));
		'l6: loop {
			'b11: {
				v46 = any(&v43);
				if v46 {
					v61 = eq64(and_r(v44, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v62 = and_r(v43, v61);
					v63 = any(&v62);
					if v63 {
						v67 = bsl_w(v62, shl64(v44, (1u64 as u32) % 64), v44);
						v69 = bsl_r(v62, add_r(v45, splat(1u32 as u32)), v45);
						(v43, v44, v45) = (v62, v67, v69);
						continue 'l6;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			}
			v48 = add_r(v45, splat(1u32 as u32));
			v49 = (v30 as i64);
			ife6c623e706fd671(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, v35, v49.wrapping_neg());
			v52 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v52.wrapping_sub(v30));
			v55 = a0.wrapping_add(8u64);
			v56 = (((v55 as u64)) as *const u64).read_unaligned();
			if ((v56 == 2u64)) {
				i9a0993fc7d77f0c4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v30);
				return ;
			} else {
				v74 = (((v55 as u64)) as *const u64).read_unaligned();
				if ((v74 == 1u64)) {
					iccaa42c337303e52(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v30);
					return ;
				} else {
					v79 = (((v55 as u64)) as *const u64).read_unaligned();
					if ((v79 == 0u64)) {
						v82 = i59a75c11e16afe4a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v49);
						v84 = ne64(v82, splat64((0i64 as i64) as u64));
						v85 = and_r(v9, v84);
						v86 = bic_r(v9, v85);
						v87 = any(&v86);
						if v87 {
							'b25: {
								if v87 {
									v127 = 0u32;
									'l24: loop {
										v128 = a0.wrapping_add(80u64);
										(((v128.wrapping_add(((v127 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
										if v87 {
											v135 = v127.wrapping_add(1u32);
											if v87 {
												if ((v135 < 256u32)) {
													v127 = v135;
													continue 'l24;
												} else {
													(v143, v144) = (v86, splat(0u32 as u32));
													break 'b25;
												}
											} else {
												(v143, v144) = (v86, splat(0u32 as u32));
												break 'b25;
											}
										} else {
											(v143, v144) = (v86, splat(0u32 as u32));
											break 'b25;
										}
									}
								} else {
									(v143, v144) = (v86, splat(0u32 as u32));
									break 'b25;
								}
							}
							'l25: loop {
								v145 = any(&v143);
								if v145 {
									v147 = cat_w(v144, R([vdupq_n_u32(0); 1]));
									v149 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
									v151 = lt64(v147, splat64(v149 as u64));
									v152 = and_r(v143, v151);
									v153 = any(&v152);
									if v153 {
										'b39: {
											v156 = a0.wrapping_add(1360u64);
											v159 = add64(splat64(v156 as u64), mul64(cat_w(v144, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
											v161 = ld_u64((0u64.wrapping_add((v156 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v152, v144), 16);
											v163 = ge64s(splat64((0i64 as i64) as u64), v161);
											v164 = and_r(v152, v163);
											v165 = bic_r(v152, v164);
											v166 = bic_r(v165, v85);
											v167 = any(&v166);
											if v167 {
												v171 = ld_u64((0u64.wrapping_add((v156 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v166, v144), 16);
												v173 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v166, 0u64, 0u32, v171);
												v175 = v173;
												v177 = lo::<1, 2>(shr64(v175, (56u64 as u32) % 64));
												v179 = orr_r(shl64(v175, (8u64 as u32) % 64), splat64(128u64 as u64));
												(v185, v186, v187) = (v166, v179, splat(0u32 as u32));
												'l38: loop {
													'b46: {
														v188 = any(&v185);
														if v188 {
															v203 = eq64(and_r(v186, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
															v204 = and_r(v185, v203);
															v205 = any(&v204);
															if v205 {
																v209 = bsl_w(v204, shl64(v186, (1u64 as u32) % 64), v186);
																v211 = bsl_r(v204, add_r(v187, splat(1u32 as u32)), v187);
																(v185, v186, v187) = (v204, v209, v211);
																continue 'l38;
															} else {
																break 'b46;
															}
														} else {
															break 'b46;
														}
													}
													v190 = add_r(v187, splat(1u32 as u32));
													v191 = a0.wrapping_add(80u64);
													v193 = add64(splat64(v191 as u64), cat_w(v177, R([vdupq_n_u32(0); 1])));
													v194 = ld_u8((0u64.wrapping_add((v191 as u64))) as *const u8, ix_on(v166, v177), 1);
													v197 = cgt_r(v190, v194);
													v198 = and_r(v166, v197);
													v199 = any(&v198);
													if v199 {
														{ let i = words1(v177); stj_u8(v198, and_r(v190, splat(0xff)), |j| ((0u64.wrapping_add((v191 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b39;
													} else {
														break 'b39;
													}
												}
											} else {
												break 'b39;
											}
										}
										v182 = bic_r(v152, v85);
										v183 = any(&v182);
										if v183 {
											v219 = bsl_r(v182, add_r(v144, splat(1u32 as u32)), v144);
											(v143, v144) = (v182, v219);
											continue 'l25;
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
						v89 = mul_r(v39, splat(32u32 as u32));
						v91 = clt_r(v48, splat(32u32 as u32));
						v92 = bic_r(v9, v91);
						v93 = bsl_r(v92, splat(32u32 as u32), v48);
						v95 = sub_r(add_r(v89, v93), splat(1u32 as u32));
						v96 = a0.wrapping_add(51536u64);
						v99 = add64(splat64(v96 as u64), mul64(cat_w(v95, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						v100 = ld_u32((0u64.wrapping_add((v96 as u64))) as *const u8, ix_on(v9, v95), 4);
						v101 = (v30 as u32);
						v103 = cgt_r(v100, splat(v101 as u32));
						v104 = and_r(v9, v103);
						v105 = bic_r(v9, v103);
						v106 = ld_u32(base_on(&v104, 0u64.wrapping_add((v96 as u64))), ix_on(v104, v95), 4);
						{ let i = words1(v95); stj_u32(v9, bsl_r(v105, splat(0u32 as u32), sub_r(v106, splat(v101 as u32))), |j| ((0u64.wrapping_add((v96 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v110 = ld_u32((0u64.wrapping_add((v96 as u64))) as *const u8, ix_on(v9, v95), 4);
						v111 = ceq_r(v110, splat(0u32 as u32));
						v112 = v111;
						v113 = and_r(v9, v112);
						v114 = a0.wrapping_add(80u64);
						v116 = add64(splat64(v114 as u64), cat_w(v39, R([vdupq_n_u32(0); 1])));
						v117 = ld_u8(base_on(&v113, 0u64.wrapping_add((v114 as u64))), ix_on(v113, v39), 1);
						v121 = and_r(v111, cge_r(v93, v117));
						v122 = and_r(v9, v121);
						v123 = any(&v122);
						if v123 {
							v222 = i6d3f9cee8995952f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v122, a0, v39);
							{ let i = words1(v39); stj_u8(v122, v222, |j| ((0u64.wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							return ;
						} else {
							return ;
						}
					}
				}
			}
		}
	}
}

/// `wv_lost`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08148e772f5b0a1c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<1> {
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
			v24 = ifbc344276e39a442(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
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

/// `src_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i082306e4d07c06b5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: bool) {
	let mut v6: R<1>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: u32;
	let mut v23: u64;
	let mut v27: R<2>;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: u64;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v66: u32;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v70: u32;
	let mut v72: R<2>;
	let mut v73: u32;
	let mut v74: R<2>;
	let mut v75: u32;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v86: R<2>;
	let mut v88: u32;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v95: R<2>;
	let mut v127: u32;
	v6 = k;
	v18 = fla((cx.fp as u64).wrapping_add(6400), 216);
	cpy(at((cx.fp as u64).wrapping_add(6400), iota(0), 216), [(a0 as u64); 8], &v6, 176);
	v20 = fla((cx.fp as u64).wrapping_add(6584), 216);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v22);
	{ let i = words1(iota(0)); stj_u64(v6, splat64(v23.wrapping_add(432u64) as u64), |j| (((cx.fp as u64).wrapping_add(6584)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	if a3 {
		v27 = fla((cx.fp as u64).wrapping_add(6576), 216);
		v29 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v30 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v29);
		{ let i = words1(iota(0)); stj_u64(v6, splat64(v30 as u64), |j| (((cx.fp as u64).wrapping_add(6576)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v32 = fla((cx.fp as u64).wrapping_add(6592), 216);
		v33 = ld_u64(((cx.fp as u64).wrapping_add(6576)) as *const u8, iota(0), 216);
		{ let i = words1(iota(0)); stj_u64(v6, add64(v33, splat64(344u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6592)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v36 = fla((cx.fp as u64).wrapping_add(6608), 216);
		v37 = (((a2 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v6, splat(v37 as u32), |j| (((cx.fp as u64).wrapping_add(6608)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v39 = fla((cx.fp as u64).wrapping_add(6612), 216);
		v40 = ld_u64(((cx.fp as u64).wrapping_add(6576)) as *const u8, iota(0), 216);
		v42 = lda_u32(add64(v40, splat64(336u64 as u64)), v6);
		v44 = lda_u32(add64(v40, splat64(332u64 as u64)), v6);
		v46 = clt_r(v42, v44);
		v47 = bic_r(v6, v46);
		{ let i = words1(iota(0)); stj_u32(v6, bsl_r(v47, v44, v42), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v50 = fla((cx.fp as u64).wrapping_add(6600), 216);
		{ let i = words1(iota(0)); stj_u32(v6, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6600)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v52 = fla((cx.fp as u64).wrapping_add(6604), 216);
		{ let i = words1(iota(0)); stj_u32(v6, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6604)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v54 = fla((cx.fp as u64).wrapping_add(19968), 216);
		cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(6400), &v6, 216);
		return ;
	} else {
		v57 = (cx.fp as u64).wrapping_add(13312);
		core::ptr::copy((a2 as u64) as *const u8, (v57 as u64) as *mut u8, 20);
		v59 = fla((cx.fp as u64).wrapping_add(6576), 216);
		{ let i = words1(iota(0)); stj_u64(v6, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6576)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v61 = fla((cx.fp as u64).wrapping_add(6600), 216);
		v62 = (((v57 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v6, splat(v62 as u32), |j| (((cx.fp as u64).wrapping_add(6600)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v64 = fla((cx.fp as u64).wrapping_add(6604), 216);
		v65 = (cx.fp as u64).wrapping_add(13316);
		v66 = (((v65 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v6, splat(v66 as u32), |j| (((cx.fp as u64).wrapping_add(6604)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v68 = fla((cx.fp as u64).wrapping_add(6608), 216);
		v69 = (cx.fp as u64).wrapping_add(13320);
		v70 = (((v69 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v6, splat(v70 as u32), |j| (((cx.fp as u64).wrapping_add(6608)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v72 = fla((cx.fp as u64).wrapping_add(6592), 216);
		v73 = (((v57 as u64)) as *const u32).read_unaligned();
		v74 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, splat(v73 as u32));
		v75 = (((v57 as u64)) as *const u32).read_unaligned();
		v76 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, splat(v75 as u32));
		v78 = lda_u32(add64(v76, splat64(328u64 as u64)), v6);
		v80 = ceq_r(v78, splat(810440018u32 as u32));
		v81 = bic_r(v6, v80);
		{ let i = words1(iota(0)); stj_u64(v6, add64(v74, cat_w(bsl_r(v81, splat(432u32 as u32), splat(344u32 as u32)), R([vdupq_n_u32(0); 1]))), |j| (((cx.fp as u64).wrapping_add(6592)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v86 = fla((cx.fp as u64).wrapping_add(6612), 216);
		{ let i = words1(iota(0)); stj_u32(v6, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v88 = (((v57 as u64)) as *const u32).read_unaligned();
		(v90, v91, v92) = (v6, 0u32, splat(v88 as u32));
		'l3: loop {
			'b8: {
				v93 = any(&v90);
				if v93 {
					v98 = (((v65 as u64)) as *const u32).read_unaligned();
					v100 = splat(if ((v91 < v98)) { u32::MAX } else { 0 });
					v101 = and_r(v90, v100);
					v102 = any(&v101);
					if v102 {
						v105 = fla((cx.fp as u64).wrapping_add(14592), 80);
						v106 = fla((cx.fp as u64).wrapping_add(17152), 80);
						ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v101, a0, v92);
						v108 = fla((cx.fp as u64).wrapping_add(35840), 80);
						cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(35840), &v101, 80);
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(17152), &v101, 80);
						v111 = fla((cx.fp as u64).wrapping_add(14640), 80);
						v112 = ld_u32(((cx.fp as u64).wrapping_add(14640)) as *const u8, iota(0), 80);
						v113 = fla((cx.fp as u64).wrapping_add(14636), 80);
						v114 = ld_u32(((cx.fp as u64).wrapping_add(14636)) as *const u8, iota(0), 80);
						v115 = sub_r(v112, v114);
						v116 = i21d3b81b8b3750b8(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v101, v105);
						v117 = add_r(v115, v116);
						v118 = ld_u32(((cx.fp as u64).wrapping_add(6612)) as *const u8, iota(0), 216);
						{ let i = words1(iota(0)); stj_u32(v101, add_r(v118, v117), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
						v121 = fla((cx.fp as u64).wrapping_add(14644), 80);
						v122 = ld_u32(((cx.fp as u64).wrapping_add(14644)) as *const u8, iota(0), 80);
						v123 = bsl_r(v101, v122, v92);
						if v102 {
							v127 = if any(&v101) { v91.wrapping_add(1u32) } else { v91 };
							(v90, v91, v92) = (v101, v127, v123);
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
			v95 = fla((cx.fp as u64).wrapping_add(19968), 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(6400), &v6, 216);
			return ;
		}
	}
}

/// `wave_source_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0831bdb50a09bca4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `delta_key_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i086cfc476fcd1d5b(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v9: R<1>;
	let mut v13: R<1>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v55: bool;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: bool;
	let mut v39: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v40: u64;
	let mut v43: u64;
	let mut v45: u32;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v60: u8;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v65: bool;
	let mut v66: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: u32;
	let mut v78: bool;
	let mut v82: bool;
	let mut v85: bool;
	'b3: {
		v9 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = a0.wrapping_add(344u64);
		v20 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v20)) {
			v29 = false;
			break 'b3;
		} else {
			v25 = (((v18.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
			if ((((v25 as u32)) == a1)) {
				v29 = true;
				break 'b3;
			} else {
				'b8: {
					v33 = (((v18.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v34 = (0u32 < v33);
					if v34 {
						v55 = true;
						break 'b8;
					} else {
						v55 = v34;
						break 'b8;
					}
				}
				'b12: {
					if v55 {
						(v36, v37, v38, v39) = (v9, 0u32, v17, v13);
						'l11: loop {
							'b17: {
								v40 = v18.wrapping_add(64u64);
								v43 = v40.wrapping_add(((v37.wrapping_mul(16u32) as u64)));
								v45 = (((base_on(&v36, (v43.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
								if ((v45 > 0u32)) {
									v60 = (((base_on(&v36, (v43.wrapping_add(8u64) as u64)) as u64)) as *const u8).read_unaligned();
									if ((((v60 as u32)) == a1)) {
										v65 = if any(&v36) { true } else { v38 };
										v66 = orr_r(v39, v36);
										(v69, v70) = (v66, v65);
										break 'b17;
									} else {
										(v69, v70) = (v39, v38);
										break 'b17;
									}
								} else {
									(v69, v70) = (v39, v38);
									break 'b17;
								}
							}
							v71 = bic_r(v36, v69);
							v72 = any(&v71);
							if v72 {
								v75 = if any(&v71) { v37.wrapping_add(1u32) } else { v37 };
								if v72 {
									'b24: {
										v78 = (v75 < v33);
										if v78 {
											v82 = if any(&v71) { ((v75 < 4u32)) } else { v78 };
											v85 = v82;
											break 'b24;
										} else {
											v85 = v78;
											break 'b24;
										}
									}
									if v85 {
										(v36, v37, v38, v39) = (v71, v75, v70, v69);
										continue 'l11;
									} else {
										(v48, v49) = (v69, v70);
										break 'b12;
									}
								} else {
									(v48, v49) = (v69, v70);
									break 'b12;
								}
							} else {
								(v48, v49) = (v69, v70);
								break 'b12;
							}
						}
					} else {
						(v48, v49) = (v13, v17);
						break 'b12;
					}
				}
				v50 = bic_r(v9, v48);
				v51 = if any(&v50) { false } else { v49 };
				v29 = v51;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `merge_sort_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0887c407282b2f91(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i55f6229307e7a395(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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

/// `wave_filter_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08dd526d9f812e0c(cx: Cx) {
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
	i7efdef99584173b3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_seed_seed_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i093049d615da6b96(cx: Cx) {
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
	i4d79f131856b3cf0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `semi_change_semi`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09595870b05821db(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i64a508d7c2469d7a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

