//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_walk`, called.
pub(super) unsafe fn i80447c5e20656b44(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v133: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v207: R<4>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v255: R<4>;
	let mut v256: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v311: R<4>;
	let mut v312: R<4>;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v335: R<4>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v346: bool;
	let mut v766: R<4>;
	let mut v767: R<4>;
	let mut v768: R<2>;
	let mut v769: R<4>;
	let mut v770: R<4>;
	let mut v771: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v373: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v386: R<4>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v394: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v441: bool;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v414: R<4>;
	let mut v415: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v461: R<4>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v464: R<2>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: bool;
	let mut v483: R<4>;
	let mut v488: R<2>;
	let mut v489: R<4>;
	let mut v491: R<4>;
	let mut v493: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v693: R<4>;
	let mut v694: R<4>;
	let mut v695: i64;
	let mut v697: R<4>;
	let mut v699: R<4>;
	let mut v704: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v709: R<2>;
	let mut v710: u32;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: bool;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v542: bool;
	let mut v719: u32;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: bool;
	let mut v584: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v720: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: bool;
	let mut v555: R<4>;
	let mut v556: R<4>;
	let mut v557: i64;
	let mut v559: R<4>;
	let mut v561: R<4>;
	let mut v566: R<2>;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: bool;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: bool;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v576: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: bool;
	let mut v676: R<4>;
	let mut v677: R<4>;
	let mut v678: i64;
	let mut v681: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v733: R<2>;
	let mut v734: bool;
	let mut v608: R<4>;
	let mut v609: R<4>;
	let mut v610: i64;
	let mut v612: R<4>;
	let mut v614: R<4>;
	let mut v619: R<2>;
	let mut v736: R<4>;
	let mut v737: i64;
	let mut v740: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v624: R<2>;
	let mut v625: u32;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v750: R<2>;
	let mut v751: bool;
	let mut v753: u32;
	let mut v634: u32;
	let mut v635: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: bool;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v651: R<4>;
	let mut v652: i64;
	let mut v655: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: bool;
	let mut v668: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v57 = i5e1d0f2531884a84(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		v58 = v57;
		v59 = and_r(v1, v58);
		v60 = any(&v59);
		if v60 {
			v62 = i7c13f4a94acce268(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v59, a0, a1, a2, a3);
			(v65, v66) = (v59, v62);
			break 'b3;
		} else {
			(v65, v66) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v67 = bic_r(v1, v65);
		v68 = any(&v67);
		if v68 {
			'b9: {
				v70 = add64(a0, splat64(24u64 as u64));
				v71 = lda_u64(v70, v67);
				v72 = add64(a0, splat64(8u64 as u64));
				v73 = lda_u64(v72, v67);
				v74 = add64(a0, splat64(40u64 as u64));
				v75 = lda_u64(v72, v67);
				v76 = i18fa3edf96e47e71(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v67, v73, v74, v75, a2);
				v81 = lda_u32(add64(v71, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v76)), R([vdupq_n_u32(0); 2]))), v67);
				v84 = cne_r(and_r(v81, splat(65535u32 as u32)), splat(21u32 as u32));
				v85 = and_r(v67, v84);
				v86 = any(&v85);
				if v86 {
					sta_u32(a3, v85, a2);
					v92 = bsl_r(v85, splat(4u32 as u32), v66);
					v93 = orr_r(v65, v85);
					(v96, v97) = (v93, v92);
					break 'b9;
				} else {
					(v96, v97) = (v65, v66);
					break 'b9;
				}
			}
			v98 = bic_r(v67, v96);
			v99 = any(&v98);
			if v99 {
				v101 = lda_u64(v72, v98);
				v102 = lda_u64(v72, v98);
				v103 = i39e4b6c0490ce1ee(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v98, v101, v74, v102, a2);
				(v106, v107, v108, v109) = (v98, v103, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v110 = any(&v106);
						if v110 {
							v120 = cne_r(v107, splat(4294967295u32 as u32));
							v121 = and_r(v106, v120);
							v122 = any(&v121);
							if v122 {
								v125 = lda_u64(v70, v121);
								v126 = lda_u64(v72, v121);
								v127 = lda_u64(v72, v121);
								v128 = i18fa3edf96e47e71(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v121, v126, v74, v127, v107);
								v133 = lda_u32(add64(v125, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v128)), R([vdupq_n_u32(0); 2]))), v121);
								v138 = ceq_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v133, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v139 = and_r(v121, v138);
								v141 = ceq_r(v108, splat(0u32 as u32));
								v142 = bic_r(v139, v141);
								v144 = bsl_r(v139, bsl_r(v142, v109, v107), v109);
								v146 = bsl_r(v139, add_r(v108, splat(1u32 as u32)), v108);
								v147 = bic_r(v121, v96);
								v148 = any(&v147);
								if v148 {
									v151 = lda_u64(v72, v147);
									v152 = lda_u64(v72, v147);
									v153 = i627eddf102754656(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v147, v151, v74, v152, v107);
									v154 = lda_u64(v72, v147);
									v155 = lda_u64(v72, v147);
									v156 = i627eddf102754656(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v147, v154, v74, v155, a2);
									v158 = clt_r(v153, v156);
									v159 = bic_r(v147, v158);
									v160 = bsl_r(v159, splat(4294967295u32 as u32), v153);
									(v106, v107, v108, v109) = (v147, v160, v146, v144);
									continue 'l12;
								} else {
									(v112, v113) = (v146, v144);
									break 'b17;
								}
							} else {
								(v112, v113) = (v108, v109);
								break 'b17;
							}
						} else {
							(v112, v113) = (v108, v109);
							break 'b17;
						}
					}
					'b22: {
						v115 = cne_r(v112, splat(1u32 as u32));
						v116 = and_r(v98, v115);
						v117 = any(&v116);
						if v117 {
							sta_u32(a3, v116, a2);
							v164 = bsl_r(v116, splat(5u32 as u32), v97);
							v165 = orr_r(v96, v116);
							(v168, v169) = (v165, v164);
							break 'b22;
						} else {
							(v168, v169) = (v96, v97);
							break 'b22;
						}
					}
					v170 = bic_r(v98, v168);
					v171 = any(&v170);
					if v171 {
						'b27: {
							v173 = i15123e0eecd28b91(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v170, a0, v113, 29u32);
							v175 = cne_r(v173, splat(4294967295u32 as u32));
							v176 = and_r(v170, v175);
							v177 = any(&v176);
							if v177 {
								sta_u32(a3, v176, v113);
								v181 = bsl_r(v176, splat(6u32 as u32), v169);
								v182 = orr_r(v168, v176);
								(v185, v186) = (v182, v181);
								break 'b27;
							} else {
								(v185, v186) = (v168, v169);
								break 'b27;
							}
						}
						v187 = bic_r(v170, v185);
						v188 = any(&v187);
						if v188 {
							'b32: {
								v190 = i15123e0eecd28b91(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v187, a0, a2, 28u32);
								v192 = cne_r(v190, splat(4294967295u32 as u32));
								v193 = and_r(v187, v192);
								v194 = any(&v193);
								if v194 {
									sta_u32(a3, v193, a2);
									v198 = bsl_r(v193, splat(7u32 as u32), v186);
									v199 = orr_r(v185, v193);
									(v202, v203) = (v199, v198);
									break 'b32;
								} else {
									(v202, v203) = (v185, v186);
									break 'b32;
								}
							}
							v204 = bic_r(v187, v202);
							v205 = any(&v204);
							if v205 {
								v207 = fla((cx.fp as u64).wrapping_add(1792), 8);
								v208 = ie16e73c9085730dd(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v204, a0, v113, v207, a3);
								v210 = cne_r(v208, splat(4294967295u32 as u32));
								v211 = and_r(v204, v210);
								v212 = bsl_r(v211, v208, v203);
								v213 = orr_r(v202, v211);
								v214 = bic_r(v204, v213);
								v215 = any(&v214);
								if v215 {
									'b39: {
										v218 = add64(a0, splat64(176u64 as u64));
										v219 = lda_u64(v218, v214);
										v220 = cat_w(a2, R([vdupq_n_u32(0); 2]));
										v221 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
										ie210218aa1d08421(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v214, a1, 0u32, v219, v220, v221, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v223 = i15123e0eecd28b91(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v214, a0, v113, 30u32);
										v225 = cne_r(v223, splat(4294967295u32 as u32));
										v226 = and_r(v214, v225);
										v227 = any(&v226);
										if v227 {
											v230 = i4803a1d7e236b43a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v226, a0, a1, a2, splat((-1i64 as i32) as u32), v223, a3);
											v232 = cne_r(v230, splat(4294967295u32 as u32));
											v233 = and_r(v226, v232);
											v234 = bsl_r(v233, v230, v212);
											v235 = orr_r(v213, v233);
											(v238, v239) = (v235, v234);
											break 'b39;
										} else {
											(v238, v239) = (v213, v212);
											break 'b39;
										}
									}
									v240 = bic_r(v214, v238);
									v241 = any(&v240);
									if v241 {
										v243 = i15123e0eecd28b91(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v240, a0, a2, 27u32);
										v245 = ceq_r(v243, splat(4294967295u32 as u32));
										v246 = and_r(v240, v245);
										v247 = bsl_r(v246, splat(4294967295u32 as u32), v239);
										v248 = orr_r(v238, v246);
										v249 = bic_r(v240, v248);
										v250 = any(&v249);
										if v250 {
											'b46: {
												v253 = lda_u64(v70, v249);
												v254 = lda_u64(v72, v249);
												v255 = lda_u64(v72, v249);
												v256 = i18fa3edf96e47e71(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v249, v254, v74, v255, v243);
												v261 = lda_u32(add64(v253, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v256)), R([vdupq_n_u32(0); 2]))), v249);
												v264 = cne_r(and_r(v261, splat(65535u32 as u32)), splat(23u32 as u32));
												v265 = and_r(v249, v264);
												v266 = any(&v265);
												if v266 {
													sta_u32(a3, v265, v243);
													v270 = bsl_r(v265, splat(8u32 as u32), v247);
													v271 = orr_r(v248, v265);
													(v274, v275) = (v271, v270);
													break 'b46;
												} else {
													(v274, v275) = (v248, v247);
													break 'b46;
												}
											}
											v276 = bic_r(v249, v274);
											v277 = any(&v276);
											if v277 {
												v279 = lda_u64(v72, v276);
												v280 = lda_u64(v72, v276);
												v281 = i39e4b6c0490ce1ee(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v276, v279, v74, v280, v243);
												(v284, v285, v286, v287, v288) = (v276, v281, v274, splat((0i64 as i32) as u32), v275);
												'l49: loop {
													'b54: {
														v289 = any(&v284);
														if v289 {
															v297 = cne_r(v285, splat(4294967295u32 as u32));
															v298 = and_r(v284, v297);
															v299 = any(&v298);
															if v299 {
																'b59: {
																	v302 = i3599b1d082ec2d7c(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v298, a0, v285);
																	v304 = ceq_r(v302, R([vdupq_n_u32(0); 2]));
																	v305 = and_r(v298, v304);
																	v306 = bic_r(v298, v305);
																	v307 = bic_r(v306, v286);
																	v308 = any(&v307);
																	if v308 {
																		'b60: {
																			v311 = lda_u64(v70, v307);
																			v312 = lda_u64(v72, v307);
																			v313 = lda_u64(v72, v307);
																			v314 = i18fa3edf96e47e71(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v307, v312, v74, v313, v285);
																			v319 = lda_u32(add64(v311, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v314)), R([vdupq_n_u32(0); 2]))), v307);
																			v320 = and_r(v319, splat(65535u32 as u32));
																			v322 = ceq_r(v320, splat(25u32 as u32));
																			v323 = and_r(v307, v322);
																			v324 = bic_r(v307, v322);
																			v325 = any(&v323);
																			if v325 {
																				v335 = lda_u64(add64(a0, splat64(184u64 as u64)), v323);
																				v336 = id9b290dbca15142a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v323, a0, a1, a2, v287, v335, v285, a3);
																				v338 = cne_r(v336, splat(4294967295u32 as u32));
																				v339 = and_r(v323, v338);
																				v340 = bsl_r(v339, v336, v288);
																				v341 = orr_r(v286, v339);
																				(v344, v345) = (v340, v341);
																				break 'b60;
																			} else {
																				(v344, v345) = (v288, v286);
																				break 'b60;
																			}
																		}
																		'b67: {
																			v346 = any(&v324);
																			if v346 {
																				'b70: {
																					v349 = ceq_r(v320, splat(26u32 as u32));
																					v350 = and_r(v324, v349);
																					v351 = bic_r(v324, v349);
																					v352 = any(&v350);
																					if v352 {
																						'b71: {
																							v364 = i15123e0eecd28b91(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v350, a0, v285, 33u32);
																							v366 = ceq_r(v364, splat(4294967295u32 as u32));
																							v367 = and_r(v350, v366);
																							v368 = any(&v367);
																							if v368 {
																								sta_u32(a3, v367, v285);
																								v376 = bsl_r(v367, splat(9u32 as u32), v344);
																								v377 = orr_r(v345, v367);
																								(v380, v381) = (v377, v376);
																								break 'b71;
																							} else {
																								(v380, v381) = (v345, v344);
																								break 'b71;
																							}
																						}
																						v382 = bic_r(v350, v305);
																						v383 = bic_r(v382, v380);
																						v384 = any(&v383);
																						if v384 {
																							'b83: {
																								v386 = lda_u64(v70, v383);
																								v387 = lda_u64(v72, v383);
																								v388 = lda_u64(v72, v383);
																								v389 = i18fa3edf96e47e71(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v383, v387, v74, v388, v364);
																								v394 = lda_u32(add64(v386, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v389)), R([vdupq_n_u32(0); 2]))), v383);
																								v397 = cne_r(and_r(v394, splat(65535u32 as u32)), splat(25u32 as u32));
																								v398 = and_r(v383, v397);
																								v399 = any(&v398);
																								if v399 {
																									sta_u32(a3, v398, v364);
																									v403 = bsl_r(v398, splat(10u32 as u32), v381);
																									v404 = orr_r(v380, v398);
																									(v407, v408) = (v404, v403);
																									break 'b83;
																								} else {
																									(v407, v408) = (v380, v381);
																									break 'b83;
																								}
																							}
																							v409 = bic_r(v383, v305);
																							v410 = bic_r(v409, v407);
																							v411 = any(&v410);
																							if v411 {
																								v414 = lda_u64(add64(a0, splat64(192u64 as u64)), v410);
																								v415 = id9b290dbca15142a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v410, a0, a1, a2, v287, v414, v364, a3);
																								v417 = cne_r(v415, splat(4294967295u32 as u32));
																								v418 = and_r(v410, v417);
																								v419 = bsl_r(v418, v415, v408);
																								v420 = orr_r(v407, v418);
																								(v371, v372) = (v419, v420);
																								break 'b70;
																							} else {
																								(v371, v372) = (v408, v407);
																								break 'b70;
																							}
																						} else {
																							(v371, v372) = (v381, v380);
																							break 'b70;
																						}
																					} else {
																						(v371, v372) = (v344, v345);
																						break 'b70;
																					}
																				}
																				v373 = any(&v351);
																				if v373 {
																					'b82: {
																						v424 = ceq_r(v320, splat(27u32 as u32));
																						v425 = and_r(v351, v424);
																						v426 = bic_r(v351, v424);
																						v427 = any(&v425);
																						if v427 {
																							'b84: {
																								v430 = i15123e0eecd28b91(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v425, a0, v285, 35u32);
																								v432 = ceq_r(v430, splat(4294967295u32 as u32));
																								v433 = and_r(v425, v432);
																								v434 = any(&v433);
																								if v434 {
																									sta_u32(a3, v433, v285);
																									v444 = bsl_r(v433, splat(11u32 as u32), v371);
																									v445 = orr_r(v372, v433);
																									(v448, v449) = (v445, v444);
																									break 'b84;
																								} else {
																									(v448, v449) = (v372, v371);
																									break 'b84;
																								}
																							}
																							v450 = bic_r(v425, v305);
																							v451 = bic_r(v450, v448);
																							v452 = any(&v451);
																							if v452 {
																								'b93: {
																									v454 = i15123e0eecd28b91(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v451, a0, v285, 36u32);
																									v456 = ceq_r(v454, splat(4294967295u32 as u32));
																									v457 = bic_r(v451, v456);
																									v458 = any(&v457);
																									if v458 {
																										v461 = lda_u64(v70, v457);
																										v462 = lda_u64(v72, v457);
																										v463 = lda_u64(v72, v457);
																										v464 = i18fa3edf96e47e71(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v457, v462, v74, v463, v454);
																										v469 = lda_u32(add64(v461, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v464)), R([vdupq_n_u32(0); 2]))), v457);
																										v471 = bsl_r(v457, and_r(v469, splat(65535u32 as u32)), splat(0u32 as u32));
																										v474 = v471;
																										break 'b93;
																									} else {
																										v474 = splat(0u32 as u32);
																										break 'b93;
																									}
																								}
																								'b96: {
																									v475 = ceq_r(v474, splat(31u32 as u32));
																									v477 = orr_r(v475, ceq_r(v474, splat(32u32 as u32)));
																									v478 = v477;
																									v479 = and_r(v451, v478);
																									v480 = any(&v479);
																									if v480 {
																										v483 = lda_u64(add64(a0, splat64(16u64 as u64)), v479);
																										v488 = lda_u32(add64(v483, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v430)), R([vdupq_n_u32(0); 2]))), v479);
																										v489 = cat_w(v488, R([vdupq_n_u32(0); 2]));
																										v491 = lda_u64(add64(a0, splat64(216u64 as u64)), v479);
																										v493 = bsl_r(v479, eq64(v489, v491), v477);
																										v496 = v493;
																										break 'b96;
																									} else {
																										v496 = v477;
																										break 'b96;
																									}
																								}
																								'b101: {
																									v497 = v496;
																									v498 = and_r(v451, v497);
																									v499 = any(&v498);
																									if v499 {
																										'b102: {
																											v501 = i15123e0eecd28b91(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v498, a0, v285, 34u32);
																											v503 = ceq_r(v501, splat(4294967295u32 as u32));
																											v504 = and_r(v498, v503);
																											v505 = any(&v504);
																											if v505 {
																												sta_u32(a3, v504, v285);
																												v517 = bsl_r(v504, splat(12u32 as u32), v449);
																												v518 = orr_r(v448, v504);
																												(v521, v522) = (v518, v517);
																												break 'b102;
																											} else {
																												(v521, v522) = (v448, v449);
																												break 'b102;
																											}
																										}
																										v523 = bic_r(v498, v305);
																										v524 = bic_r(v523, v521);
																										v525 = any(&v524);
																										if v525 {
																											'b114: {
																												v527 = v475;
																												v528 = and_r(v524, v527);
																												v529 = bic_r(v524, v527);
																												v530 = any(&v528);
																												if v530 {
																													'b117: {
																														v533 = i15123e0eecd28b91(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v528, a0, v454, 39u32);
																														v535 = ceq_r(v533, splat(4294967295u32 as u32));
																														v536 = and_r(v528, v535);
																														v537 = any(&v536);
																														if v537 {
																															sta_u32(a3, v536, v454);
																															v545 = bsl_r(v536, splat(16u32 as u32), v522);
																															v546 = orr_r(v521, v536);
																															(v549, v550) = (v546, v545);
																															break 'b117;
																														} else {
																															(v549, v550) = (v521, v522);
																															break 'b117;
																														}
																													}
																													v551 = bic_r(v528, v305);
																													v552 = bic_r(v551, v549);
																													v553 = any(&v552);
																													if v553 {
																														v555 = lda_u64(v218, v552);
																														v556 = sx64(v287);
																														v557 = ((-1i64 as i32) as i64);
																														v559 = lda_u64(add64(a0, splat64(208u64 as u64)), v552);
																														v561 = lda_u64(add64(a0, splat64(16u64 as u64)), v552);
																														v566 = lda_u32(add64(v561, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v533)), R([vdupq_n_u32(0); 2]))), v552);
																														ie210218aa1d08421(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v552, a1, 1u32, v555, v220, v556, splat64(v557 as u64), v559, cat_w(v566, R([vdupq_n_u32(0); 2])));
																														v569 = i15123e0eecd28b91(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v552, a0, v454, 30u32);
																														v571 = cne_r(v569, splat(4294967295u32 as u32));
																														v572 = and_r(v552, v571);
																														v573 = any(&v572);
																														if v573 {
																															v576 = i4803a1d7e236b43a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v572, a0, a1, a2, v287, v569, a3);
																															v578 = cne_r(v576, splat(4294967295u32 as u32));
																															v579 = and_r(v572, v578);
																															v580 = bsl_r(v579, v576, v550);
																															v581 = orr_r(v549, v579);
																															(v540, v541) = (v580, v581);
																															break 'b114;
																														} else {
																															(v540, v541) = (v550, v549);
																															break 'b114;
																														}
																													} else {
																														(v540, v541) = (v550, v549);
																														break 'b114;
																													}
																												} else {
																													(v540, v541) = (v522, v521);
																													break 'b114;
																												}
																											}
																											'b125: {
																												v542 = any(&v529);
																												if v542 {
																													'b130: {
																														v584 = i15123e0eecd28b91(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v529, a0, v454, 35u32);
																														v586 = ceq_r(v584, splat(4294967295u32 as u32));
																														v587 = and_r(v529, v586);
																														v588 = any(&v587);
																														if v588 {
																															sta_u32(a3, v587, v454);
																															v598 = bsl_r(v587, splat(17u32 as u32), v540);
																															v599 = orr_r(v541, v587);
																															(v602, v603) = (v599, v598);
																															break 'b130;
																														} else {
																															(v602, v603) = (v541, v540);
																															break 'b130;
																														}
																													}
																													v604 = bic_r(v529, v305);
																													v605 = bic_r(v604, v602);
																													v606 = any(&v605);
																													if v606 {
																														v608 = lda_u64(v218, v605);
																														v609 = sx64(v287);
																														v610 = ((-1i64 as i32) as i64);
																														v612 = lda_u64(add64(a0, splat64(208u64 as u64)), v605);
																														v614 = lda_u64(add64(a0, splat64(16u64 as u64)), v605);
																														v619 = lda_u32(add64(v614, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v584)), R([vdupq_n_u32(0); 2]))), v605);
																														ie210218aa1d08421(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v605, a1, 1u32, v608, v220, v609, splat64(v610 as u64), v612, cat_w(v619, R([vdupq_n_u32(0); 2])));
																														if v606 {
																															(v624, v625, v626, v627) = (v605, 0u32, v603, v602);
																															'l141: loop {
																																'b148: {
																																	if ((v625 == 0u32)) {
																																		v634 = 34u32;
																																		break 'b148;
																																	} else {
																																		v634 = 36u32;
																																		break 'b148;
																																	}
																																}
																																'b153: {
																																	v635 = i15123e0eecd28b91(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v624, a0, v454, v634);
																																	v637 = ceq_r(v635, splat(4294967295u32 as u32));
																																	v638 = and_r(v624, v637);
																																	v639 = any(&v638);
																																	if v639 {
																																		sta_u32(a3, v638, v454);
																																		v642 = bsl_r(v638, splat(18u32 as u32), v626);
																																		v643 = orr_r(v627, v638);
																																		(v646, v647) = (v643, v642);
																																		break 'b153;
																																	} else {
																																		(v646, v647) = (v627, v626);
																																		break 'b153;
																																	}
																																}
																																'b156: {
																																	v648 = bic_r(v624, v646);
																																	v649 = any(&v648);
																																	if v649 {
																																		v651 = lda_u64(v218, v648);
																																		v652 = (v625 as i64);
																																		ie210218aa1d08421(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v648, a1, 2u32, v651, v220, v609, splat64(v610 as u64), splat64(v652 as u64), cat_w(v635, R([vdupq_n_u32(0); 2])));
																																		v655 = i3792ad75eadbae10(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v648, a0, a1, v635, a3);
																																		v657 = cne_r(v655, splat(4294967295u32 as u32));
																																		v658 = and_r(v648, v657);
																																		v659 = bsl_r(v658, v655, v647);
																																		v660 = orr_r(v646, v658);
																																		(v663, v664) = (v660, v659);
																																		break 'b156;
																																	} else {
																																		(v663, v664) = (v646, v647);
																																		break 'b156;
																																	}
																																}
																																v665 = bic_r(v624, v663);
																																v666 = any(&v665);
																																if v666 {
																																	v668 = v625.wrapping_add(1u32);
																																	if v666 {
																																		if ((v668 < 2u32)) {
																																			(v624, v625, v626, v627) = (v665, v668, v664, v663);
																																			continue 'l141;
																																		} else {
																																			(v591, v592) = (v663, v664);
																																			break 'b125;
																																		}
																																	} else {
																																		(v591, v592) = (v663, v664);
																																		break 'b125;
																																	}
																																} else {
																																	(v591, v592) = (v663, v664);
																																	break 'b125;
																																}
																															}
																														} else {
																															(v591, v592) = (v602, v603);
																															break 'b125;
																														}
																													} else {
																														(v591, v592) = (v602, v603);
																														break 'b125;
																													}
																												} else {
																													(v591, v592) = (v541, v540);
																													break 'b125;
																												}
																											}
																											v593 = bic_r(v524, v305);
																											v594 = bic_r(v593, v591);
																											v595 = any(&v594);
																											if v595 {
																												v676 = lda_u64(v218, v594);
																												v677 = sx64(v287);
																												v678 = ((-1i64 as i32) as i64);
																												ie210218aa1d08421(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v594, a1, 2u32, v676, v220, v677, splat64(v678 as u64), splat64(v678 as u64), cat_w(v501, R([vdupq_n_u32(0); 2])));
																												v681 = i3792ad75eadbae10(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v594, a0, a1, v501, a3);
																												v683 = cne_r(v681, splat(4294967295u32 as u32));
																												v684 = and_r(v594, v683);
																												v685 = bsl_r(v684, v681, v592);
																												v686 = orr_r(v591, v684);
																												v687 = bic_r(v594, v686);
																												v689 = bsl_r(v687, add_r(v287, splat((1i64 as i32) as u32)), v287);
																												v690 = orr_r(v305, v687);
																												(v508, v509, v510, v511) = (v690, v686, v689, v685);
																												break 'b101;
																											} else {
																												(v508, v509, v510, v511) = (v305, v591, v287, v592);
																												break 'b101;
																											}
																										} else {
																											(v508, v509, v510, v511) = (v305, v521, v287, v522);
																											break 'b101;
																										}
																									} else {
																										(v508, v509, v510, v511) = (v305, v448, v287, v449);
																										break 'b101;
																									}
																								}
																								v512 = bic_r(v451, v508);
																								v513 = bic_r(v512, v509);
																								v514 = any(&v513);
																								if v514 {
																									v693 = lda_u64(v218, v513);
																									v694 = sx64(v510);
																									v695 = ((-1i64 as i32) as i64);
																									v697 = lda_u64(add64(a0, splat64(200u64 as u64)), v513);
																									v699 = lda_u64(add64(a0, splat64(16u64 as u64)), v513);
																									v704 = lda_u32(add64(v699, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v430)), R([vdupq_n_u32(0); 2]))), v513);
																									ie210218aa1d08421(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v513, a1, 1u32, v693, v220, v694, splat64(v695 as u64), v697, cat_w(v704, R([vdupq_n_u32(0); 2])));
																									if v514 {
																										(v709, v710, v711, v712) = (v513, 0u32, v511, v509);
																										'l111: loop {
																											'b120: {
																												if ((v710 == 0u32)) {
																													v719 = 34u32;
																													break 'b120;
																												} else {
																													v719 = 36u32;
																													break 'b120;
																												}
																											}
																											'b133: {
																												v720 = i15123e0eecd28b91(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v709, a0, v285, v719);
																												v722 = ceq_r(v720, splat(4294967295u32 as u32));
																												v723 = and_r(v709, v722);
																												v724 = any(&v723);
																												if v724 {
																													sta_u32(a3, v723, v285);
																													v727 = bsl_r(v723, splat(12u32 as u32), v711);
																													v728 = orr_r(v712, v723);
																													(v731, v732) = (v728, v727);
																													break 'b133;
																												} else {
																													(v731, v732) = (v712, v711);
																													break 'b133;
																												}
																											}
																											'b140: {
																												v733 = bic_r(v709, v731);
																												v734 = any(&v733);
																												if v734 {
																													v736 = lda_u64(v218, v733);
																													v737 = (v710 as i64);
																													ie210218aa1d08421(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v733, a1, 2u32, v736, v220, v694, splat64(v695 as u64), splat64(v737 as u64), cat_w(v720, R([vdupq_n_u32(0); 2])));
																													v740 = i3792ad75eadbae10(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v733, a0, a1, v720, a3);
																													v742 = cne_r(v740, splat(4294967295u32 as u32));
																													v743 = and_r(v733, v742);
																													v744 = bsl_r(v743, v740, v732);
																													v745 = orr_r(v731, v743);
																													(v748, v749) = (v745, v744);
																													break 'b140;
																												} else {
																													(v748, v749) = (v731, v732);
																													break 'b140;
																												}
																											}
																											v750 = bic_r(v709, v748);
																											v751 = any(&v750);
																											if v751 {
																												v753 = v710.wrapping_add(1u32);
																												if v751 {
																													if ((v753 < 2u32)) {
																														(v709, v710, v711, v712) = (v750, v753, v749, v748);
																														continue 'l111;
																													} else {
																														(v437, v438, v439, v440) = (v508, v749, v748, v510);
																														break 'b82;
																													}
																												} else {
																													(v437, v438, v439, v440) = (v508, v749, v748, v510);
																													break 'b82;
																												}
																											} else {
																												(v437, v438, v439, v440) = (v508, v749, v748, v510);
																												break 'b82;
																											}
																										}
																									} else {
																										(v437, v438, v439, v440) = (v508, v511, v509, v510);
																										break 'b82;
																									}
																								} else {
																									(v437, v438, v439, v440) = (v508, v511, v509, v510);
																									break 'b82;
																								}
																							} else {
																								(v437, v438, v439, v440) = (v305, v449, v448, v287);
																								break 'b82;
																							}
																						} else {
																							(v437, v438, v439, v440) = (v305, v371, v372, v287);
																							break 'b82;
																						}
																					}
																					v441 = any(&v426);
																					if v441 {
																						sta_u32(a3, v426, v285);
																						v762 = bsl_r(v426, splat(13u32 as u32), v438);
																						v763 = orr_r(v439, v426);
																						(v355, v356, v357, v358) = (v437, v763, v440, v762);
																						break 'b67;
																					} else {
																						(v355, v356, v357, v358) = (v437, v439, v440, v438);
																						break 'b67;
																					}
																				} else {
																					(v355, v356, v357, v358) = (v305, v372, v287, v371);
																					break 'b67;
																				}
																			} else {
																				(v355, v356, v357, v358) = (v305, v345, v287, v344);
																				break 'b67;
																			}
																		}
																		v359 = bic_r(v307, v355);
																		v360 = bic_r(v359, v356);
																		v362 = bsl_r(v360, add_r(v357, splat((1i64 as i32) as u32)), v357);
																		(v328, v329, v330) = (v356, v362, v358);
																		break 'b59;
																	} else {
																		(v328, v329, v330) = (v286, v287, v288);
																		break 'b59;
																	}
																}
																v331 = bic_r(v298, v328);
																v332 = any(&v331);
																if v332 {
																	v766 = lda_u64(v72, v331);
																	v767 = lda_u64(v72, v331);
																	v768 = i627eddf102754656(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v331, v766, v74, v767, v285);
																	v769 = lda_u64(v72, v331);
																	v770 = lda_u64(v72, v331);
																	v771 = i627eddf102754656(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v331, v769, v74, v770, v243);
																	v773 = clt_r(v768, v771);
																	v774 = bic_r(v331, v773);
																	v775 = bsl_r(v774, splat(4294967295u32 as u32), v768);
																	(v284, v285, v286, v287, v288) = (v331, v775, v328, v329, v330);
																	continue 'l49;
																} else {
																	(v291, v292) = (v328, v330);
																	break 'b54;
																}
															} else {
																(v291, v292) = (v286, v288);
																break 'b54;
															}
														} else {
															(v291, v292) = (v286, v288);
															break 'b54;
														}
													}
													v293 = bic_r(v276, v291);
													v294 = bsl_r(v293, splat(4294967295u32 as u32), v292);
													v89 = v294;
													break 'b8;
												}
											} else {
												v89 = v275;
												break 'b8;
											}
										} else {
											v89 = v247;
											break 'b8;
										}
									} else {
										v89 = v239;
										break 'b8;
									}
								} else {
									v89 = v212;
									break 'b8;
								}
							} else {
								v89 = v203;
								break 'b8;
							}
						} else {
							v89 = v186;
							break 'b8;
						}
					} else {
						v89 = v169;
						break 'b8;
					}
				}
			} else {
				v89 = v97;
				break 'b8;
			}
		} else {
			v89 = v66;
			break 'b8;
		}
	}
	return v89;
}

/// `probe_built`, called.
pub(super) unsafe fn i80657b126a3b8083(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v32: R<4>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v42: R<4>;
	let mut v60: R<4>;
	let mut v64: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v92: R<2>;
	'b3: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0u64;
		v15 = 0u32;
		sta_u64(a4, v2, splat64(0u64 as u64));
		v18 = ceq_r(a3, splat(0u32 as u32));
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = if09ee407f5c23f1d(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v19, a0, a1, a2, a3);
			(v25, v26) = (v19, v22);
			break 'b3;
		} else {
			(v25, v26) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b7: {
		v27 = bic_r(v2, v25);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36, v37, v38, v39) = (v27, a1, splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat64(0u64 as u64));
			'l6: loop {
				'b12: {
					v40 = any(&v34);
					if v40 {
						v45 = cne_r(v35, splat(4294967295u32 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							'b15: {
								v50 = fla((cx.fp as u64).wrapping_add(7168), 80);
								v51 = fla((cx.fp as u64).wrapping_add(9728), 80);
								v52 = (l64(a0)[first(&v46) & 7] as u64);
								v54 = eq64(a0, splat64(v52 as u64));
								v55 = bic_r(v46, v54);
								v56 = any(&v55);
								if v56 {
									i3f01deab6d6ef49a(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v46, a0, v35);
									v60 = fla((cx.fp as u64).wrapping_add(21504), 80);
									cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(21504), &v46, 80);
									break 'b15;
								} else {
									i68272e0bf3cc47f4(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v46, v52, v35);
									v64 = fla((cx.fp as u64).wrapping_add(21504), 80);
									cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(21504), &v46, 80);
									break 'b15;
								}
							}
							'b18: {
								cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(9728), &v46, 80);
								v69 = ld_u32(((cx.fp as u64).wrapping_add(9728).wrapping_add(44u64)) as *const u8, iota(0), 80);
								v71 = ld_u32(((cx.fp as u64).wrapping_add(9728).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v73 = ld_u32(((cx.fp as u64).wrapping_add(9728).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v74 = bsl_r(v46, v69, v36);
								v75 = bsl_r(v46, v71, v37);
								v76 = bsl_r(v46, v73, v38);
								v78 = bsl_w(v46, add64(v39, splat64(1u64 as u64)), v39);
								v79 = i24ee2e8525aba3ea(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v46, v50, a2, a3);
								v81 = ceq_r(v79, R([vdupq_n_u32(0); 2]));
								v82 = and_r(v46, v81);
								v83 = any(&v82);
								if v83 {
									v86 = cat_w(sub_r(v75, v74), R([vdupq_n_u32(0); 2]));
									v87 = lda_u64(a4, v82);
									sta_u64(a4, v82, add64(v87, v86));
									break 'b18;
								} else {
									break 'b18;
								}
							}
							v92 = bic_r(v46, v25);
							(v34, v35, v36, v37, v38, v39) = (v92, v76, v74, v75, v76, v78);
							continue 'l6;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v42 = bsl_w(v27, v39, v26);
				v32 = v42;
				break 'b7;
			}
		} else {
			v32 = v26;
			break 'b7;
		}
	}
	return v32;
}

/// `sk_atomic_register`, called.
pub(super) unsafe fn i80e4db21c84ccd80(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	v0 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v9 = a0.wrapping_add(80u64);
	v11 = and_r(a1, splat(((!3u32)) as u32));
	v13 = add64(splat64(v9 as u64), cat_w(v11, R([vdupq_n_u32(0); 2])));
	v15 = mul_r(splat(8u32 as u32), and_r(a1, splat(3u32 as u32)));
	v16 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v11), 1);
	(v18, v19, v20) = (v0, v16, v7);
	'l1: loop {
		'b4: {
			v24 = cge_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v19.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), a2);
			v25 = and_r(v18, v24);
			v26 = orr_r(v20, v25);
			v27 = bic_r(v18, v26);
			v28 = any(&v27);
			if v28 {
				v32 = and_r(v19, mvn_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(255u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))))));
				v35 = { let a = at(0u64.wrapping_add((v9 as u64)), v11, 1); let xs = words2(v19); let ys = words2(orr_r(v32, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a2.0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31)))))))); let b = bits(&v27); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v37 = ceq_r(v35, v19);
				v38 = and_r(v27, v37);
				v39 = orr_r(v26, v38);
				v40 = bic_r(v27, v39);
				v41 = bsl_r(v40, v35, v19);
				(v44, v45) = (v39, v41);
				break 'b4;
			} else {
				(v44, v45) = (v26, v19);
				break 'b4;
			}
		}
		v46 = bic_r(v18, v44);
		v47 = any(&v46);
		if v47 {
			(v18, v19, v20) = (v46, v45, v44);
			continue 'l1;
		} else {
			return ;
		}
	}
}

/// `rel_open`, called.
pub(super) unsafe fn i80f9f4951abf6091(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32, a5: bool) -> R<2> {
	let mut v4: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: R<2>;
	let mut v51: u32;
	let mut v48: R<2>;
	let mut v52: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: u32;
	let mut v78: u32;
	let mut v79: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v94: u32;
	let mut v117: R<2>;
	let mut v118: u32;
	let mut v113: R<2>;
	let mut v119: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v121: R<2>;
	let mut v140: u32;
	'b3: {
		v4 = k;
		v21 = add_r(a3, splat(0u32 as u32));
		v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v21), 1);
		v26 = cgt_r(v24, splat(1u32 as u32));
		v27 = bic_r(v4, v26);
		v28 = bsl_r(v27, splat(1u32 as u32), v24);
		if ((a4 > 16u32)) {
			v33 = a4;
			break 'b3;
		} else {
			v33 = 16u32;
			break 'b3;
		}
	}
	'b7: {
		v35 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, mul_r(splat(16u32 as u32), v28), 8u32);
		v36 = 120u32.wrapping_mul(v33);
		v37 = i1af5e04cfe98e00b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, v36, 8u32);
		v38 = ceq_r(v35, splat(4294967295u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(4294967295u32 as u32)));
		v42 = and_r(v4, v41);
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			(v50, v51) = (v43, 0u32);
			'l6: loop {
				'b12: {
					v52 = any(&v50);
					if v52 {
						v56 = clt_r(splat(v51 as u32), v24);
						v57 = and_r(v50, v56);
						v58 = any(&v57);
						if v58 {
							v61 = 16u32.wrapping_mul(v51);
							v62 = add_r(v35, splat(v61 as u32));
							{ let i = words2(v62); stj_u64(v57, splat64((9223372036854775807i64 as i64) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v66 = add_r(v62, splat(8u32 as u32));
							v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 2])));
							{ let i = words2(v66); stj_u64(v57, splat64(((-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64))) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v71 = bic_r(v57, v42);
							v72 = any(&v71);
							if v72 {
								v75 = v51.wrapping_add(1u32);
								(v50, v51) = (v71, v75);
								continue 'l6;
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
				'b19: {
					if v44 {
						if ((0u32 < v36)) {
							v78 = 0u32;
							'l20: loop {
								v79 = add_r(v37, splat(v78 as u32));
								{ let i = words2(v79); stj_u64(v43, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v44 {
									v94 = v78.wrapping_add(8u32);
									if v44 {
										if ((v94 < v36)) {
											v78 = v94;
											continue 'l20;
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
				'b27: {
					i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(120u32 as u32)), v35, v24, 8u32);
					i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(112u32 as u32)), v37, v33, 8u32);
					if a5 {
						v103 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a1, a2, mul_r(splat(8u32 as u32), v28), 8u32);
						v105 = ceq_r(v103, splat(4294967295u32 as u32));
						v106 = and_r(v43, v105);
						v107 = orr_r(v42, v106);
						v108 = bic_r(v43, v107);
						v109 = any(&v108);
						if v109 {
							(v117, v118) = (v108, 0u32);
							'l30: loop {
								'b37: {
									v119 = any(&v117);
									if v119 {
										v126 = clt_r(splat(v118 as u32), v28);
										v127 = and_r(v117, v126);
										v128 = any(&v127);
										if v128 {
											v131 = 8u32.wrapping_mul(v118);
											v132 = add_r(v103, splat(v131 as u32));
											{ let i = words2(v132); stj_u64(v127, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v136 = bic_r(v127, v107);
											v137 = any(&v136);
											if v137 {
												v140 = v118.wrapping_add(1u32);
												(v117, v118) = (v136, v140);
												continue 'l30;
											} else {
												break 'b37;
											}
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								}
								v121 = add_r(a3, splat(216u32 as u32));
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v108, a0, v121, v103, mul_r(splat(8u32 as u32), v24), 1u32);
								v112 = v108;
								break 'b27;
							}
						} else {
							v112 = v108;
							break 'b27;
						}
					} else {
						v112 = v43;
						break 'b27;
					}
				}
				v113 = bsl_r(v112, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v48 = v113;
				break 'b7;
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v48;
}

/// `k0_pass_header`'s chunk of every lane.
pub(super) unsafe fn i8116b4aca284c537(cx: Cx) {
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
	i68f726d1193215d1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `row_is`, called.
pub(super) unsafe fn i81603385b6ddac17(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v12: bool;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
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
	let mut v46: u32;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v12 = false;
	v14 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
	v16 = lda_u32(add64(v14, splat64(0u64 as u64)), v3);
	(v18, v19, v20, v21) = (v3, 0u32, splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v30 = clt_r(splat(v19 as u32), v16);
				v31 = and_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v35 = ic61af8486d496400(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v31, a1, a2, splat(v19 as u32));
					v36 = i2035d9f18ca008b7(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v31, a0, a3, splat(v19 as u32));
					v38 = ne64(v35, v36);
					v39 = and_r(v31, v38);
					v40 = bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v20);
					v41 = orr_r(v21, v39);
					v42 = bic_r(v31, v41);
					v43 = any(&v42);
					if v43 {
						v46 = v19.wrapping_add(1u32);
						(v18, v19, v20, v21) = (v42, v46, v40, v41);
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

/// `enc_of`, called.
pub(super) unsafe fn i817a5b5ec2d6f987(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v30: u32;
	let mut v32: u64;
	'b3: {
		v1 = k;
		v10 = (((a1 as u64)) as *const u64).read_unaligned();
		v12 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = (cx.fp as u64).wrapping_add(12544);
		v16 = (cx.fp as u64).wrapping_add(24064);
		i4dbdef45f14710b7(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v1, a0, a2);
		v18 = (cx.fp as u64).wrapping_add(61440);
		core::ptr::copy((v18 as u64) as *const u8, (v16 as u64) as *mut u8, 248);
		core::ptr::copy((v16 as u64) as *const u8, (v15 as u64) as *mut u8, 248);
		v21 = v15.wrapping_add(248u64);
		core::ptr::copy((a3 as u64) as *const u8, (v21 as u64) as *mut u8, 104);
		v23 = (cx.fp as u64).wrapping_add(12896);
		v25 = (((v10.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0u32)) {
			v30 = v14;
			break 'b3;
		} else {
			v30 = v12;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v30);
	v32 = (cx.fp as u64).wrapping_add(32256);
	core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 360);
	return ;
}

/// `wv_seeds`, called.
pub(super) unsafe fn i818a5fe43ef51384(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32) -> u32 {
	let mut v10: R<2>;
	let mut v22: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v51: bool;
	let mut v57: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v85: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v91: u32;
	let mut v93: u32;
	let mut v94: u32;
	'b10: {
		'b5: {
			v10 = k;
			v22 = (((a2.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
			if ((a4 != 3u32)) {
				if ((v22 != 0u32)) {
					v29 = (((a2.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
					if ((v29 != 0u32)) {
						v37 = 0u32;
						break 'b10;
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
		if ((a4 == 0u32)) {
			v40 = (((a0.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
			v42 = (((a1.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v44 = v40.wrapping_mul(((v42 as u32)));
			v37 = v44;
			break 'b10;
		} else {
			if ((a4 == 1u32)) {
				v49 = (((a0.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
				v37 = v49;
				break 'b10;
			} else {
				'b17: {
					v51 = (a4 == 2u32);
					if v51 {
						if ((v22 >= 2u32)) {
							v57 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v57 != 2u32)) {
								v62 = (((a0.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
								v63 = i724deeee184ef1e7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v10, a0, a2);
								v64 = v62.wrapping_sub(v63);
								v37 = v64;
								break 'b10;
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
				if v51 {
					v69 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v70 = i724deeee184ef1e7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v10, a0, a2);
					v71 = v69.wrapping_sub(v70);
					v37 = v71;
					break 'b10;
				} else {
					'b26: {
						if ((a4 == 4u32)) {
							v76 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v76 == 0u32)) {
								v37 = 0u32;
								break 'b10;
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					}
					if ((v22 != 0u32)) {
						v85 = (((a0.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
						v87 = (((a3.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v88 = v85.wrapping_mul(v87);
						v37 = v88;
						break 'b10;
					} else {
						v91 = (((a0.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
						v93 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v94 = v91.wrapping_mul(v93);
						v37 = v94;
						break 'b10;
					}
				}
			}
		}
	}
	return v37;
}

/// `wave_map_scan_items`'s chunk of every lane.
pub(super) unsafe fn i81d288133bdbb9be(cx: Cx) {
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
	ica13c266f5ec3fa3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `work_of`, called.
pub(super) unsafe fn i81d4796bc22ca763(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v23: u32;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	v1 = k;
	v23 = (!63u32);
	v26 = add64(a0, splat64(((((623u32 & v23)) as u64)) as u64));
	v29 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v30 = mul_r(splat(4u32 as u32), a1);
	v33 = and_r(add_r(add_r(splat(64u32 as u32), v30), splat(63u32 as u32)), splat(v23 as u32));
	v36 = and_r(add_r(add_r(v33, v30), splat(63u32 as u32)), splat(v23 as u32));
	v39 = and_r(add_r(add_r(v36, v30), splat(63u32 as u32)), splat(v23 as u32));
	v41 = mul_r(splat(4u32 as u32), add_r(v29, splat(1u32 as u32)));
	v44 = and_r(add_r(add_r(v39, v41), splat(63u32 as u32)), splat(v23 as u32));
	v47 = and_r(add_r(add_r(v44, v41), splat(63u32 as u32)), splat(v23 as u32));
	v50 = and_r(add_r(add_r(v47, v30), splat(63u32 as u32)), splat(v23 as u32));
	v53 = and_r(add_r(add_r(v50, v30), splat(63u32 as u32)), splat(v23 as u32));
	v56 = and_r(add_r(add_r(v53, v30), splat(63u32 as u32)), splat(v23 as u32));
	v58 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v61 = and_r(add_r(add_r(v56, v58), splat(63u32 as u32)), splat(v23 as u32));
	v64 = and_r(add_r(add_r(v61, v30), splat(63u32 as u32)), splat(v23 as u32));
	v67 = and_r(add_r(add_r(v64, v58), splat(63u32 as u32)), splat(v23 as u32));
	v68 = fla((cx.fp as u64).wrapping_add(3072), 64);
	{ let i = words2(iota(0)); stj_u64(v1, v26, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, a1, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v29, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v33, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v36, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v39, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v44, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v47, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v50, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v53, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v56, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v61, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v64, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v67, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	return ;
}

/// `merge_xpasses_again`'s chunk of every lane.
pub(super) unsafe fn i8226c8d1d6859157(cx: Cx) {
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
	i8c37724b0a951e29(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_pscan_inner`, called.
pub(super) unsafe fn i824dfb7a26bcc263(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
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
	let mut v79: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v119: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(8704);
	v54 = (cx.fp as u64).wrapping_add(14336);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v123 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i427345ca387fc013(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v67, v70, false);
			v125 = fla((cx.fp as u64).wrapping_add(66560), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(66560), &v7, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v132);
			v134 = fla((cx.fp as u64).wrapping_add(36864), 64);
			i046dee9f6b3219d2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v133, v129);
			v136 = fla((cx.fp as u64).wrapping_add(49664), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(49664), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v139);
			v141 = fla((cx.fp as u64).wrapping_add(39168), 104);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v143);
			v145 = fla((cx.fp as u64).wrapping_add(46592), 64);
			cpyb((cx.fp as u64).wrapping_add(46592), (cx.fp as u64).wrapping_add(34816), &v7, 64);
			v147 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v7);
			v150 = fla((cx.fp as u64).wrapping_add(42496), 104);
			id8ee72d7a6fd9baa(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, splat64(v144 as u64), v122, v149);
			v152 = fla((cx.fp as u64).wrapping_add(72704), 104);
			cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(72704), &v7, 104);
			cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v7, 104);
			i9a7ea3acee1f8af1(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v130, v140, a30, a31, a27, v78);
			ic5d682caeccd5faa(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v130, v141, a30, a31, a28);
			return ;
		}
	}
}

/// `phase_scan`, called.
pub(super) unsafe fn i8287e3b330d98e29(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: u64) {
	let mut v2: R<2>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v52: R<4>;
	let mut v55: R<4>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	v2 = k;
	v13 = lda_u64(a0, v2);
	v14 = add64(a0, splat64(28u64 as u64));
	v15 = lda_u32(v14, v2);
	v16 = add64(a0, splat64(12u64 as u64));
	v17 = lda_u32(v16, v2);
	v18 = (l64(v13)[first(&v2) & 7] as u64);
	v19 = (words2(v15)[first(&v2) & 7] as u32);
	v20 = (words2(v17)[first(&v2) & 7] as u32);
	v21 = ic3b33d488cb9cdf4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, v18, v19, v20, a1, a2, a3);
	v22 = lda_u64(a0, v2);
	v23 = add64(a0, splat64(32u64 as u64));
	v24 = lda_u32(v23, v2);
	v25 = lda_u32(v16, v2);
	v26 = (l64(v22)[first(&v2) & 7] as u64);
	v27 = (words2(v24)[first(&v2) & 7] as u32);
	v28 = (words2(v25)[first(&v2) & 7] as u32);
	v29 = ic3b33d488cb9cdf4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, v26, v27, v28, a1, a2, a3);
	v31 = cne_r(a1, splat(0u32 as u32));
	v32 = and_r(v2, v31);
	v33 = bic_r(v2, v32);
	v34 = any(&v33);
	if v34 {
		v36 = lda_u64(a0, v33);
		v37 = lda_u32(v14, v33);
		v38 = lda_u32(v16, v33);
		sta_u32(add64(v36, cat_w(add_r(v37, mul_r(splat(4u32 as u32), v38)), R([vdupq_n_u32(0); 2]))), v33, v21);
		v44 = lda_u64(a0, v33);
		v45 = lda_u32(v23, v33);
		v46 = lda_u32(v16, v33);
		sta_u32(add64(v44, cat_w(add_r(v45, mul_r(splat(4u32 as u32), v46)), R([vdupq_n_u32(0); 2]))), v33, v29);
		v52 = lda_u64(a0, v33);
		sta_u32(add64(v52, splat64(0u64 as u64)), v33, v21);
		v55 = lda_u64(a0, v33);
		sta_u32(add64(v55, splat64(4u64 as u64)), v33, v29);
		v58 = lda_u64(a0, v33);
		v60 = lda_u32(add64(a0, splat64(48u64 as u64)), v33);
		sta_u32(add64(v58, cat_w(add_r(v60, mul_r(splat(4u32 as u32), v21)), R([vdupq_n_u32(0); 2]))), v33, v29);
		return ;
	} else {
		return ;
	}
}

/// `ic_get`, called.
pub(super) unsafe fn i82ba41f0c34e239e(cx: Cx, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v17: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: i64;
	let mut v42: i64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v55: u64;
	let mut v85: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v63: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v77: i64;
	let mut v79: u64;
	let mut v82: u64;
	let mut v91: u32;
	let mut v92: u32;
	let mut v98: u32;
	let mut v151: bool;
	let mut v94: u32;
	let mut v95: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v161: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: u64;
	let mut v215: u64;
	let mut v216: u64;
	let mut v217: u32;
	let mut v219: u32;
	let mut v220: u64;
	let mut v221: u64;
	let mut v226: u64;
	let mut v227: u64;
	let mut v228: u64;
	let mut v229: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v234: u64;
	let mut v235: u64;
	let mut v109: u32;
	let mut v110: u32;
	let mut v122: u64;
	let mut v163: i64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: i64;
	let mut v169: u64;
	let mut v170: i64;
	let mut v174: u64;
	let mut v178: i64;
	let mut v180: i64;
	let mut v181: i64;
	let mut v183: i64;
	let mut v188: u64;
	let mut v241: u64;
	let mut v349: u64;
	let mut v111: bool;
	let mut v124: u32;
	let mut v126: u32;
	let mut v127: u32;
	let mut v130: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v144: i64;
	let mut v146: u64;
	let mut v149: u64;
	let mut v190: u32;
	let mut v192: u32;
	let mut v193: u32;
	let mut v196: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v203: u64;
	let mut v208: u64;
	let mut v210: u64;
	let mut v213: u64;
	let mut v243: u32;
	let mut v245: u32;
	let mut v246: u32;
	let mut v249: u64;
	let mut v253: u64;
	let mut v255: u64;
	let mut v256: u64;
	let mut v261: u64;
	let mut v262: u64;
	let mut v264: u64;
	let mut v267: u64;
	let mut v270: u64;
	let mut v351: u32;
	let mut v353: u32;
	let mut v354: u32;
	let mut v357: u64;
	let mut v361: u64;
	let mut v363: u64;
	let mut v364: u64;
	let mut v369: u64;
	let mut v370: u64;
	let mut v371: u64;
	let mut v372: u64;
	let mut v375: u64;
	let mut v378: u64;
	let mut v275: u64;
	let mut v383: u64;
	let mut v277: u32;
	let mut v279: u32;
	let mut v280: u32;
	let mut v283: u64;
	let mut v287: u64;
	let mut v289: u64;
	let mut v290: u64;
	let mut v295: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v299: u64;
	let mut v301: u64;
	let mut v302: u64;
	let mut v304: u64;
	let mut v307: u64;
	let mut v310: u64;
	let mut v385: u32;
	let mut v387: u32;
	let mut v388: u32;
	let mut v391: u64;
	let mut v395: u64;
	let mut v397: u64;
	let mut v398: u64;
	let mut v405: i64;
	let mut v407: u64;
	let mut v410: u64;
	let mut v315: u64;
	let mut v317: u32;
	let mut v319: u32;
	let mut v320: u32;
	let mut v323: u64;
	let mut v327: u64;
	let mut v329: u64;
	let mut v330: u64;
	let mut v335: u64;
	let mut v337: i64;
	let mut v339: i64;
	let mut v341: u64;
	let mut v344: u64;
	'b3: {
		v17 = k;
		v30 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		if ((v30 == 0u32)) {
			v42 = v36;
			break 'b3;
		} else {
			if ((v30 == 1u32)) {
				'b10: {
					v44 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
					v45 = (a1 as u64);
					v46 = (v32 as u64);
					v47 = v45.wrapping_mul(v46);
					if ((v32 == 0u32)) {
						v55 = 0u64;
						break 'b10;
					} else {
						if ((v32 >= 64u32)) {
							v79 = (!0u64);
							v55 = v79;
							break 'b10;
						} else {
							v82 = 1u64.wrapping_shl(v46 as u32).wrapping_sub(1u64);
							v55 = v82;
							break 'b10;
						}
					}
				}
				v57 = (v47.wrapping_shr(6u64 as u32) as u32);
				v59 = (((v47 & 63u64)) as u32);
				v60 = 8u32.wrapping_mul(v57);
				v63 = (((v44.wrapping_add(((v60 as u64))) as u64)) as *const u64).read_unaligned();
				v67 = (((v44.wrapping_add(((v60.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
				v69 = v63.wrapping_shr(((v59 as u64)) as u32);
				v70 = v67.wrapping_shl(1u64 as u32);
				v77 = v36.wrapping_add(((((((v69 | v70.wrapping_shl(((63u32.wrapping_sub(v59) as u64)) as u32))) & v55)) as i64)));
				v42 = v77;
				break 'b3;
			} else {
				if ((v30 == 2u32)) {
					'b18: {
						v85 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						if ((v85.wrapping_sub(0u32) > 1u32)) {
							(v91, v92) = (0u32, v85);
							'l17: loop {
								'b34: {
									v94 = v91.wrapping_add(v92).checked_div(2u32).unwrap_or(0);
									v95 = ic24a4b842d4103c8(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0, v94);
									if ((v95 <= a1)) {
										(v109, v110) = (v92, v94);
										break 'b34;
									} else {
										(v109, v110) = (v94, v91);
										break 'b34;
									}
								}
								v111 = any(&v17);
								if v111 {
									if ((v109.wrapping_sub(v110) > 1u32)) {
										(v91, v92) = (v110, v109);
										continue 'l17;
									} else {
										v98 = v110;
										break 'b18;
									}
								} else {
									v98 = v110;
									break 'b18;
								}
							}
						} else {
							v98 = 0u32;
							break 'b18;
						}
					}
					'b35: {
						v99 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
						v100 = (v98 as u64);
						v101 = (v32 as u64);
						v102 = v100.wrapping_mul(v101);
						if ((v32 == 0u32)) {
							v122 = 0u64;
							break 'b35;
						} else {
							if ((v32 >= 64u32)) {
								v146 = (!0u64);
								v122 = v146;
								break 'b35;
							} else {
								v149 = 1u64.wrapping_shl(v101 as u32).wrapping_sub(1u64);
								v122 = v149;
								break 'b35;
							}
						}
					}
					v124 = (v102.wrapping_shr(6u64 as u32) as u32);
					v126 = (((v102 & 63u64)) as u32);
					v127 = 8u32.wrapping_mul(v124);
					v130 = (((v99.wrapping_add(((v127 as u64))) as u64)) as *const u64).read_unaligned();
					v134 = (((v99.wrapping_add(((v127.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
					v136 = v130.wrapping_shr(((v126 as u64)) as u32);
					v137 = v134.wrapping_shl(1u64 as u32);
					v144 = v36.wrapping_add(((((((v136 | v137.wrapping_shl(((63u32.wrapping_sub(v126) as u64)) as u32))) & v122)) as i64)));
					v42 = v144;
					break 'b3;
				} else {
					if ((v30 == 3u32)) {
						'b27: {
							v151 = (v32 == 0u32);
							if v151 {
								v161 = 0u64;
								break 'b27;
							} else {
								'b38: {
									v156 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
									v157 = (a1 as u64);
									v158 = (v32 as u64);
									v159 = v157.wrapping_mul(v158);
									if v151 {
										v188 = 0u64;
										break 'b38;
									} else {
										if ((v32 >= 64u32)) {
											v210 = (!0u64);
											v188 = v210;
											break 'b38;
										} else {
											v213 = 1u64.wrapping_shl(v158 as u32).wrapping_sub(1u64);
											v188 = v213;
											break 'b38;
										}
									}
								}
								v190 = (v159.wrapping_shr(6u64 as u32) as u32);
								v192 = (((v159 & 63u64)) as u32);
								v193 = 8u32.wrapping_mul(v190);
								v196 = (((v156.wrapping_add(((v193 as u64))) as u64)) as *const u64).read_unaligned();
								v200 = (((v156.wrapping_add(((v193.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v202 = v196.wrapping_shr(((v192 as u64)) as u32);
								v203 = v200.wrapping_shl(1u64 as u32);
								v208 = (((v202 | v203.wrapping_shl(((63u32.wrapping_sub(v192) as u64)) as u32))) & v188);
								v161 = v208;
								break 'b27;
							}
						}
						v163 = (((a0.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
						v164 = (v163 as u64);
						v165 = (a1 as u64);
						v166 = (v164 as i64);
						v169 = v165.wrapping_mul(((((v166 as u32)) as u64)));
						v170 = (a1 as i64);
						v174 = ((v170.wrapping_mul(v166.wrapping_shr((32i64 as i64) as u32)) as u64)).wrapping_shl(16u64 as u32);
						v178 = v36.wrapping_add(((v174.wrapping_add(v169.wrapping_shr(16u64 as u32)) as i64)));
						v180 = (((a0.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
						v181 = v178.wrapping_add(v180);
						v183 = v181.wrapping_add(((v161 as i64)));
						v42 = v183;
						break 'b3;
					} else {
						if ((v30 == 4u32)) {
							'b41: {
								v215 = i41532665ed449ef5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v216 = (v215 as u64);
								v217 = a1.wrapping_shr(7u32 as u32);
								v219 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v220 = (v219 as u64);
								v221 = (v32 as u64);
								v226 = v220.wrapping_mul(v221).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64).wrapping_mul(64u64);
								v227 = (v216 as u64);
								v228 = (v217 as u64);
								v229 = v228.wrapping_mul(v221);
								if ((v32 == 0u32)) {
									v241 = 0u64;
									break 'b41;
								} else {
									if ((v32 >= 64u32)) {
										v267 = (!0u64);
										v241 = v267;
										break 'b41;
									} else {
										v270 = 1u64.wrapping_shl(v221 as u32).wrapping_sub(1u64);
										v241 = v270;
										break 'b41;
									}
								}
							}
							'b55: {
								v243 = (v229.wrapping_shr(6u64 as u32) as u32);
								v245 = (((v229 & 63u64)) as u32);
								v246 = 8u32.wrapping_mul(v243);
								v249 = (((v227.wrapping_add(((v246 as u64))) as u64)) as *const u64).read_unaligned();
								v253 = (((v227.wrapping_add(((v246.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v255 = v249.wrapping_shr(((v245 as u64)) as u32);
								v256 = v253.wrapping_shl(1u64 as u32);
								v261 = (((v255 | v256.wrapping_shl(((63u32.wrapping_sub(v245) as u64)) as u32))) & v241);
								v262 = (v34 as u64);
								v264 = v226.wrapping_add(v228.wrapping_mul(v262));
								if ((v34 == 0u32)) {
									v275 = 0u64;
									break 'b55;
								} else {
									if ((v34 >= 64u32)) {
										v307 = (!0u64);
										v275 = v307;
										break 'b55;
									} else {
										v310 = 1u64.wrapping_shl(v262 as u32).wrapping_sub(1u64);
										v275 = v310;
										break 'b55;
									}
								}
							}
							'b63: {
								v277 = (v264.wrapping_shr(6u64 as u32) as u32);
								v279 = (((v264 & 63u64)) as u32);
								v280 = 8u32.wrapping_mul(v277);
								v283 = (((v227.wrapping_add(((v280 as u64))) as u64)) as *const u64).read_unaligned();
								v287 = (((v227.wrapping_add(((v280.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v289 = v283.wrapping_shr(((v279 as u64)) as u32);
								v290 = v287.wrapping_shl(1u64 as u32);
								v295 = (((v289 | v290.wrapping_shl(((63u32.wrapping_sub(v279) as u64)) as u32))) & v275);
								v297 = (((v295 & 127u64)) as u32);
								v298 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v299 = v295.wrapping_shr(7u64 as u32);
								v301 = (((a1 & 127u32)) as u64);
								v302 = (v297 as u64);
								v304 = v299.wrapping_add(v301.wrapping_mul(v302));
								if ((v297 == 0u32)) {
									v315 = 0u64;
									break 'b63;
								} else {
									if ((v297 >= 64u32)) {
										v341 = (!0u64);
										v315 = v341;
										break 'b63;
									} else {
										v344 = 1u64.wrapping_shl(v302 as u32).wrapping_sub(1u64);
										v315 = v344;
										break 'b63;
									}
								}
							}
							v317 = (v304.wrapping_shr(6u64 as u32) as u32);
							v319 = (((v304 & 63u64)) as u32);
							v320 = 8u32.wrapping_mul(v317);
							v323 = (((v298.wrapping_add(((v320 as u64))) as u64)) as *const u64).read_unaligned();
							v327 = (((v298.wrapping_add(((v320.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v329 = v323.wrapping_shr(((v319 as u64)) as u32);
							v330 = v327.wrapping_shl(1u64 as u32);
							v335 = (((v329 | v330.wrapping_shl(((63u32.wrapping_sub(v319) as u64)) as u32))) & v315);
							v337 = v36.wrapping_add(((v261 as i64)));
							v339 = v337.wrapping_add(((v335 as i64)));
							v42 = v339;
							break 'b3;
						} else {
							'b44: {
								v232 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v233 = (a1 as u64);
								v234 = (v34 as u64);
								v235 = v233.wrapping_mul(v234);
								if ((v34 == 0u32)) {
									v349 = 0u64;
									break 'b44;
								} else {
									if ((v34 >= 64u32)) {
										v375 = (!0u64);
										v349 = v375;
										break 'b44;
									} else {
										v378 = 1u64.wrapping_shl(v234 as u32).wrapping_sub(1u64);
										v349 = v378;
										break 'b44;
									}
								}
							}
							'b58: {
								v351 = (v235.wrapping_shr(6u64 as u32) as u32);
								v353 = (((v235 & 63u64)) as u32);
								v354 = 8u32.wrapping_mul(v351);
								v357 = (((v232.wrapping_add(((v354 as u64))) as u64)) as *const u64).read_unaligned();
								v361 = (((v232.wrapping_add(((v354.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v363 = v357.wrapping_shr(((v353 as u64)) as u32);
								v364 = v361.wrapping_shl(1u64 as u32);
								v369 = (((v363 | v364.wrapping_shl(((63u32.wrapping_sub(v353) as u64)) as u32))) & v349);
								v370 = i41532665ed449ef5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v371 = (v32 as u64);
								v372 = v369.wrapping_mul(v371);
								if ((v32 == 0u32)) {
									v383 = 0u64;
									break 'b58;
								} else {
									if ((v32 >= 64u32)) {
										v407 = (!0u64);
										v383 = v407;
										break 'b58;
									} else {
										v410 = 1u64.wrapping_shl(v371 as u32).wrapping_sub(1u64);
										v383 = v410;
										break 'b58;
									}
								}
							}
							v385 = (v372.wrapping_shr(6u64 as u32) as u32);
							v387 = (((v372 & 63u64)) as u32);
							v388 = 8u32.wrapping_mul(v385);
							v391 = (((v370.wrapping_add(((v388 as u64))) as u64)) as *const u64).read_unaligned();
							v395 = (((v370.wrapping_add(((v388.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v397 = v391.wrapping_shr(((v387 as u64)) as u32);
							v398 = v395.wrapping_shl(1u64 as u32);
							v405 = v36.wrapping_add(((((((v397 | v398.wrapping_shl(((63u32.wrapping_sub(v387) as u64)) as u32))) & v383)) as i64)));
							v42 = v405;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v42;
}

/// `clif_f16_column`, called.
pub(super) unsafe fn i82cbc4530fa325fe(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v47: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	'b3: {
		v1 = k;
		v15 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
		v16 = mul_r(a4, v15);
		v21 = lda_u32(add64(a1, splat64((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
		v22 = add_r(v16, v21);
		if ((a3 == 0u32)) {
			v47 = v22;
			break 'b3;
		} else {
			v30 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v32 = sub_r(v30, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
			v34 = clt_r(v32, splat(1024u32 as u32));
			v35 = bic_r(v1, v34);
			v36 = bsl_r(v35, splat(1024u32 as u32), v32);
			v43 = lda_u32(add64(a1, splat64((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v45 = add_r(v22, mul_r(v36, v43));
			v47 = v45;
			break 'b3;
		}
	}
	return v47;
}

/// `sk_counter_add`, called.
pub(super) unsafe fn i82e25813cbc6c902(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: i64) {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	v4 = k;
	v14 = lo::<2, 4>(and_r(shr64(a1, (8u64 as u32) % 64), splat64(255u64 as u64)));
	v15 = a0.wrapping_add(336u64);
	v18 = add64(splat64(v15 as u64), mul64(cat_w(v14, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
	v19 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v4, v14), 4);
	v20 = v19;
	v23 = eq64(and_r(a1, splat64(1u64 as u64)), splat64(0u64 as u64));
	v24 = bic_r(v4, v23);
	v26 = bsl_r(v24, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
	{ let i = words2(v14); stj_u32(v4, add_r(v20, mul_r(v26, splat(((a2 as u32)) as u32))), |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	return ;
}

/// `k0_item`, called.
pub(super) unsafe fn i83046661e8c37af5(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<2>, a4: R<4>, a5: R<4>) -> R<2> {
	let mut v15: R<2>;
	let mut v46: u32;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v50: R<4>;
	let mut v52: u32;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: u64;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: u64;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: u64;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<4>;
	let mut v98: R<4>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v110: R<4>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v128: R<4>;
	let mut v130: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v138: R<4>;
	let mut v140: R<2>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v185: R<2>;
	'b3: {
		v15 = k;
		v46 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v47 = id4365198484c6ce2(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v15, a0, splat(v46 as u32));
		v48 = (((a2 as u64)) as *const u64).read_unaligned();
		v50 = id4365198484c6ce2(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v15, a0, splat(((v48 as u32)) as u32));
		v52 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v53 = id4365198484c6ce2(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v15, a0, splat(v52 as u32));
		v55 = lda_u64(add64(v50, splat64(328u64 as u64)), v15);
		v56 = lo::<2, 4>(v55);
		v59 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), add_r(v56, splat(1u32 as u32))));
		v63 = add64(v47, cat_w(add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v56)), R([vdupq_n_u32(0); 2])));
		v64 = lda_u32(v63, v15);
		v66 = add_r(v59, mul_r(splat(36u32 as u32), v64));
		v67 = mul_r(splat(2u32 as u32), a3);
		v73 = lda_u32(add64(v47, cat_w(add_r(v66, mul_r(splat(4u32 as u32), add_r(v67, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v15);
		sta_u32(a5, v15, v73);
		v75 = lda_u32(a5, v15);
		v76 = fla((cx.fp as u64).wrapping_add(7936), 176);
		v77 = (l64(a0)[first(&v15) & 7] as u64);
		v79 = eq64(a0, splat64(v77 as u64));
		v80 = bic_r(v15, v79);
		v81 = (l64(v50)[first(&v15) & 7] as u64);
		v83 = eq64(v50, splat64(v81 as u64));
		v84 = bic_r(v15, v83);
		v85 = orr_r(v80, v84);
		v86 = (l64(v53)[first(&v15) & 7] as u64);
		v88 = eq64(v53, splat64(v86 as u64));
		v89 = bic_r(v15, v88);
		v90 = orr_r(v85, v89);
		v91 = any(&v90);
		if v91 {
			ia6271dd3545a8543(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v15, a0, v50, v53, v75);
			v94 = fla((cx.fp as u64).wrapping_add(26624), 176);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(26624), &v15, 176);
			break 'b3;
		} else {
			i4389356e0441d648(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v15, v77, v81, v86, v75);
			v98 = fla((cx.fp as u64).wrapping_add(26624), 176);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(26624), &v15, 176);
			break 'b3;
		}
	}
	cpy(l64(a4), at((cx.fp as u64).wrapping_add(7936), iota(0), 176), &v15, 176);
	v102 = add64(a4, splat64(176u64 as u64));
	v103 = lda_u32(a5, v15);
	v110 = lda_u64(add64(v50, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v103), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v15);
	sta_u64(v102, v15, v110);
	v113 = add64(a4, splat64(184u64 as u64));
	v115 = lda_u32(add64(v47, splat64(388u64 as u64)), v15);
	sta_u64(v113, v15, cat_w(v115, R([vdupq_n_u32(0); 2])));
	v118 = add64(a4, splat64(192u64 as u64));
	v120 = lda_u32(add64(v47, splat64(392u64 as u64)), v15);
	sta_u64(v118, v15, cat_w(v120, R([vdupq_n_u32(0); 2])));
	v123 = add64(a4, splat64(200u64 as u64));
	v125 = lda_u32(add64(v47, splat64(396u64 as u64)), v15);
	sta_u64(v123, v15, cat_w(v125, R([vdupq_n_u32(0); 2])));
	v128 = add64(a4, splat64(208u64 as u64));
	v130 = lda_u32(add64(v47, splat64(412u64 as u64)), v15);
	sta_u64(v128, v15, cat_w(v130, R([vdupq_n_u32(0); 2])));
	v133 = add64(a4, splat64(216u64 as u64));
	v135 = lda_u32(add64(v47, splat64(416u64 as u64)), v15);
	sta_u64(v133, v15, cat_w(v135, R([vdupq_n_u32(0); 2])));
	v138 = add64(a4, splat64(224u64 as u64));
	v140 = lda_u32(add64(v47, splat64(400u64 as u64)), v15);
	sta_u64(v138, v15, cat_w(v140, R([vdupq_n_u32(0); 2])));
	v143 = add64(a4, splat64(232u64 as u64));
	v145 = lda_u32(add64(v47, splat64(404u64 as u64)), v15);
	sta_u64(v143, v15, cat_w(v145, R([vdupq_n_u32(0); 2])));
	v148 = add64(a4, splat64(240u64 as u64));
	v150 = lda_u32(add64(v47, splat64(408u64 as u64)), v15);
	sta_u64(v148, v15, cat_w(v150, R([vdupq_n_u32(0); 2])));
	v153 = add64(a4, splat64(248u64 as u64));
	v155 = lda_u32(add64(v47, splat64(420u64 as u64)), v15);
	sta_u64(v153, v15, cat_w(v155, R([vdupq_n_u32(0); 2])));
	v158 = add64(a4, splat64(256u64 as u64));
	v160 = lda_u32(add64(v47, splat64(424u64 as u64)), v15);
	sta_u64(v158, v15, cat_w(v160, R([vdupq_n_u32(0); 2])));
	v163 = add64(a4, splat64(264u64 as u64));
	v165 = lda_u32(add64(v47, splat64(428u64 as u64)), v15);
	sta_u64(v163, v15, cat_w(v165, R([vdupq_n_u32(0); 2])));
	sta_u64(add64(a4, splat64(272u64 as u64)), v15, v47);
	sta_u32(add64(a4, splat64(280u64 as u64)), v15, v56);
	sta_u32(add64(a4, splat64(284u64 as u64)), v15, a3);
	v174 = add64(a4, splat64(288u64 as u64));
	v175 = lda_u32(a5, v15);
	sta_u32(v174, v15, v175);
	v177 = lda_u32(v63, v15);
	v179 = add_r(v59, mul_r(splat(36u32 as u32), v177));
	v185 = lda_u32(add64(v47, cat_w(add_r(v179, mul_r(splat(4u32 as u32), add_r(v67, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v15);
	return v185;
}

/// `text_ascii`, called.
pub(super) unsafe fn i830553ed028b0e50(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v10: u32;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v23: u8;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v10 = a1.wrapping_add(a3);
		if ((v10 < a2)) {
			v15 = v10;
			break 'b3;
		} else {
			v15 = a2;
			break 'b3;
		}
	}
	'b7: {
		if ((a1 < v15)) {
			(v18, v19, v20) = (a1, v5, v9);
			'l6: loop {
				'b10: {
					v23 = (((a0.wrapping_add(((v18 as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v23 as u32)) >= 128u32)) {
						v34 = orr_r(v19, v0);
						(v37, v38) = (v34, 4294967295u32);
						break 'b10;
					} else {
						(v37, v38) = (v19, v20);
						break 'b10;
					}
				}
				v39 = bic_r(v0, v37);
				v40 = any(&v39);
				if v40 {
					v42 = v18.wrapping_add(1u32);
					if v40 {
						if ((v42 < v15)) {
							(v18, v19, v20) = (v42, v37, v38);
							continue 'l6;
						} else {
							(v27, v28) = (v37, v38);
							break 'b7;
						}
					} else {
						(v27, v28) = (v37, v38);
						break 'b7;
					}
				} else {
					(v27, v28) = (v37, v38);
					break 'b7;
				}
			}
		} else {
			(v27, v28) = (v5, v9);
			break 'b7;
		}
	}
	v29 = bic_r(v0, v27);
	return (if any(&v29) { v15 } else { v28 });
}

/// `part_of`, called.
pub(super) unsafe fn i8323202dd4c5c2d4(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v31: R<4>;
	'b3: {
		v2 = k;
		v11 = lda_u64(add64(a0, splat64(184u64 as u64)), v2);
		v13 = lda_u32(add64(v11, splat64(4u64 as u64)), v2);
		v15 = ceq_r(v13, splat(4294967295u32 as u32));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = lda_u64(a1, v16);
			v21 = lda_u32(add64(a1, splat64(36u64 as u64)), v16);
			v26 = lda_u32(add64(v19, cat_w(add_r(v21, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v16);
			v27 = i2035d9f18ca008b7(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v16, a0, v26, v13);
			v28 = bsl_w(v16, v27, splat64((0i64 as i64) as u64));
			v31 = v28;
			break 'b3;
		} else {
			v31 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v31;
}

/// `ord_place_pass`, called.
pub(super) unsafe fn i8398c6c1eba9ff64(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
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
	v29 = ia73e6a3393c21678(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 2])));
	v35 = add_r(splat(v19 as u32), mul_r(splat(4u32 as u32), a7));
	v38 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	{ let i = words2(v31); stj_u32(v0, v38, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `wv_ends_here`, called.
pub(super) unsafe fn i83f8b882f593e240(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32) -> bool {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v29: bool;
	let mut v27: bool;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v12.wrapping_mul(a2).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = ib74899e5b7bf94cf(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, a0, v19, a3);
		v23 = (((a0.wrapping_add(((v20 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (v23 == 6u32);
		if v24 {
			v29 = v24;
			break 'b3;
		} else {
			v27 = (v23 == 8u32);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

