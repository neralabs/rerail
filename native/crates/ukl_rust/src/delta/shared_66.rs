//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_walk`, called.
#[inline(never)]
pub(super) unsafe fn if563db079ce6cbe0(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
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
		v57 = ib15d60d8351f002f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		v58 = v57;
		v59 = and_r(v1, v58);
		v60 = any(&v59);
		if v60 {
			v62 = ia35127f053dd8f45(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v59, a0, a1, a2, a3);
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
				v76 = idf58a6017ea9248d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v67, v73, v74, v75, a2);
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
				v103 = i015438a6f8ded142(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v98, v101, v74, v102, a2);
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
								v128 = idf58a6017ea9248d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v121, v126, v74, v127, v107);
								v133 = lda_u32(add64(v125, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v128)), R([vdupq_n_u32(0); 2]))), v121);
								v138 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v133, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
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
									v153 = i45fd508b403063f6(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v147, v151, v74, v152, v107);
									v154 = lda_u64(v72, v147);
									v155 = lda_u64(v72, v147);
									v156 = i45fd508b403063f6(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v147, v154, v74, v155, a2);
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
							v173 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v170, a0, v113, 29u32);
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
								v190 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v187, a0, a2, 28u32);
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
								v208 = i1f9708a8fe4b0241(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v204, a0, v113, v207, a3);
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
										ia7d722153f651d33(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v214, a1, 0u32, v219, v220, v221, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v223 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v214, a0, v113, 30u32);
										v225 = cne_r(v223, splat(4294967295u32 as u32));
										v226 = and_r(v214, v225);
										v227 = any(&v226);
										if v227 {
											v230 = idc06288e052b0644(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v226, a0, a1, a2, splat((-1i64 as i32) as u32), v223, a3);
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
										v243 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v240, a0, a2, 27u32);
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
												v256 = idf58a6017ea9248d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v249, v254, v74, v255, v243);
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
												v281 = i015438a6f8ded142(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v276, v279, v74, v280, v243);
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
																	v302 = i31d9c4e5d0a5e6a2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v298, a0, v285);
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
																			v314 = idf58a6017ea9248d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v307, v312, v74, v313, v285);
																			v319 = lda_u32(add64(v311, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v314)), R([vdupq_n_u32(0); 2]))), v307);
																			v320 = and_r(v319, splat(65535u32 as u32));
																			v322 = ceq_r(v320, splat(25u32 as u32));
																			v323 = and_r(v307, v322);
																			v324 = bic_r(v307, v322);
																			v325 = any(&v323);
																			if v325 {
																				v335 = lda_u64(add64(a0, splat64(184u64 as u64)), v323);
																				v336 = iac77a5cbdee29851(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v323, a0, a1, a2, v287, v335, v285, a3);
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
																							v364 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v350, a0, v285, 33u32);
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
																								v389 = idf58a6017ea9248d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v383, v387, v74, v388, v364);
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
																								v415 = iac77a5cbdee29851(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v410, a0, a1, a2, v287, v414, v364, a3);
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
																								v430 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v425, a0, v285, 35u32);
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
																									v454 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v451, a0, v285, 36u32);
																									v456 = ceq_r(v454, splat(4294967295u32 as u32));
																									v457 = bic_r(v451, v456);
																									v458 = any(&v457);
																									if v458 {
																										v461 = lda_u64(v70, v457);
																										v462 = lda_u64(v72, v457);
																										v463 = lda_u64(v72, v457);
																										v464 = idf58a6017ea9248d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v457, v462, v74, v463, v454);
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
																											v501 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v498, a0, v285, 34u32);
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
																														v533 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v528, a0, v454, 39u32);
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
																														ia7d722153f651d33(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v552, a1, 1u32, v555, v220, v556, splat64(v557 as u64), v559, cat_w(v566, R([vdupq_n_u32(0); 2])));
																														v569 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v552, a0, v454, 30u32);
																														v571 = cne_r(v569, splat(4294967295u32 as u32));
																														v572 = and_r(v552, v571);
																														v573 = any(&v572);
																														if v573 {
																															v576 = idc06288e052b0644(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v572, a0, a1, a2, v287, v569, a3);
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
																														v584 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v529, a0, v454, 35u32);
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
																														ia7d722153f651d33(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v605, a1, 1u32, v608, v220, v609, splat64(v610 as u64), v612, cat_w(v619, R([vdupq_n_u32(0); 2])));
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
																																	v635 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v624, a0, v454, v634);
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
																																		ia7d722153f651d33(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v648, a1, 2u32, v651, v220, v609, splat64(v610 as u64), splat64(v652 as u64), cat_w(v635, R([vdupq_n_u32(0); 2])));
																																		v655 = i10edcd37d9fcbab2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v648, a0, a1, v635, a3);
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
																												ia7d722153f651d33(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v594, a1, 2u32, v676, v220, v677, splat64(v678 as u64), splat64(v678 as u64), cat_w(v501, R([vdupq_n_u32(0); 2])));
																												v681 = i10edcd37d9fcbab2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v594, a0, a1, v501, a3);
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
																									ia7d722153f651d33(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v513, a1, 1u32, v693, v220, v694, splat64(v695 as u64), v697, cat_w(v704, R([vdupq_n_u32(0); 2])));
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
																												v720 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v709, a0, v285, v719);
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
																													ia7d722153f651d33(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v733, a1, 2u32, v736, v220, v694, splat64(v695 as u64), splat64(v737 as u64), cat_w(v720, R([vdupq_n_u32(0); 2])));
																													v740 = i10edcd37d9fcbab2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v733, a0, a1, v720, a3);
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
																	v768 = i45fd508b403063f6(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v331, v766, v74, v767, v285);
																	v769 = lda_u64(v72, v331);
																	v770 = lda_u64(v72, v331);
																	v771 = i45fd508b403063f6(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v331, v769, v74, v770, v243);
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

/// `wave_join_scan_inner`, called.
pub(super) unsafe fn if56c101dc64d888c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v144: R<2>;
	let mut v145: u32;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v162: u32;
	let mut v169: u32;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v202: u32;
	let mut v190: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v213: u32;
	let mut v208: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v198: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v218: u32;
	let mut v219: u32;
	let mut v224: u64;
	let mut v225: bool;
	let mut v234: u64;
	let mut v235: bool;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v255: R<2>;
	let mut v256: u32;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v270: u64;
	let mut v271: u32;
	let mut v278: u32;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v288: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v333: u64;
	let mut v334: R<4>;
	let mut v335: u64;
	let mut v296: u32;
	let mut v302: u64;
	let mut v307: R<2>;
	let mut v309: u32;
	let mut v315: u64;
	let mut v320: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v322: u32;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = cne_r(v91, splat(0u32 as u32));
			v124 = and_r(v110, v123);
			v125 = orr_r(v109, v124);
			v126 = bic_r(v110, v125);
			v127 = any(&v126);
			if v127 {
				v131 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v131);
				v134 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v135 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v134);
				v137 = (((v135.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v139 = (((v132.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v140 = 4u32.wrapping_add(v139);
				v141 = (((v80 as u64)) as *const u32).read_unaligned();
				(v144, v145, v146, v147, v148) = (v126, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v149 = any(&v144);
						if v149 {
							v156 = splat(if ((v145 < v137)) { u32::MAX } else { 0 });
							v157 = and_r(v144, v156);
							v158 = any(&v157);
							if v158 {
								'b25: {
									v162 = (((v135.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v169 = (((v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v162.wrapping_mul(v145).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v172 = splat(if ((v169.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
									v173 = and_r(v157, v172);
									v174 = bic_r(v157, v173);
									v175 = bic_r(v174, v125);
									v176 = any(&v175);
									if v176 {
										v179 = i83f8b882f593e240(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v175, v132, v135, v145, v141);
										if v179 {
											v190 = bsl_r(v175, add_r(v146, splat(((v169 & 268435455u32)) as u32)), v146);
											(v182, v183, v184) = (v190, v147, v148);
											break 'b25;
										} else {
											v194 = bsl_r(v175, add_r(v147, splat(((v169 & 268435455u32)) as u32)), v147);
											v196 = bsl_r(v175, add_r(v148, splat(1u32 as u32)), v148);
											(v182, v183, v184) = (v146, v194, v196);
											break 'b25;
										}
									} else {
										(v182, v183, v184) = (v146, v147, v148);
										break 'b25;
									}
								}
								v185 = bic_r(v157, v125);
								v186 = any(&v185);
								if v186 {
									v198 = v145.wrapping_add(1u32);
									(v144, v145, v146, v147, v148) = (v185, v198, v182, v183, v184);
									continue 'l13;
								} else {
									(v151, v152, v153) = (v183, v182, v184);
									break 'b18;
								}
							} else {
								(v151, v152, v153) = (v147, v146, v148);
								break 'b18;
							}
						} else {
							(v151, v152, v153) = (v147, v146, v148);
							break 'b18;
						}
					}
					if v127 {
						'b30: {
							v202 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v202 != 0u32)) {
								v213 = 0u32;
								break 'b30;
							} else {
								v208 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v209 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v208);
								v211 = (((v209.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v213 = v211;
								break 'b30;
							}
						}
						v214 = v77.wrapping_add(28u64);
						v215 = (((v214 as u64)) as *const u32).read_unaligned();
						v216 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v215);
						v218 = (((v216.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v219 = 4u32.wrapping_mul(v140);
						v224 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v219 as u32), add_r(splat(v213 as u32), v151))), R([vdupq_n_u32(0); 2])))[first(&v126) & 7] as u64);
						v225 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v88, 4u32, v224);
						if ((!v225)) {
							return ;
						} else {
							if v127 {
								v234 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v219 as u32), add_r(splat(v218 as u32), v152))), R([vdupq_n_u32(0); 2])))[first(&v126) & 7] as u64);
								v235 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v88, 7u32, v234);
								if ((!v235)) {
									return ;
								} else {
									if v127 {
										v242 = (((v77.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
										v243 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v242);
										ic31406024a9d0100(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v132, v135, v243, v137, v141, 2u32);
										v246 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v247 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v246);
										v248 = (((v214 as u64)) as *const u32).read_unaligned();
										v249 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v248);
										v251 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v252 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v251);
										(v255, v256, v257, v258) = (v126, 0u32, splat(v218 as u32), splat(v213 as u32));
										'l39: loop {
											'b44: {
												v259 = any(&v255);
												if v259 {
													v265 = splat(if ((v256 < v137)) { u32::MAX } else { 0 });
													v266 = and_r(v255, v265);
													v267 = any(&v266);
													if v267 {
														'b51: {
															v270 = v135.wrapping_add(324u64);
															v271 = (((v270 as u64)) as *const u32).read_unaligned();
															v278 = (((v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v271.wrapping_mul(v256).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v281 = splat(if ((v278.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
															v282 = and_r(v266, v281);
															v283 = bic_r(v266, v282);
															v284 = bic_r(v283, v125);
															v285 = any(&v284);
															if v285 {
																v288 = i83f8b882f593e240(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v284, v132, v135, v256, v141);
																if v288 {
																	v296 = (((v270 as u64)) as *const u32).read_unaligned();
																	v302 = v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v296.wrapping_mul(v256).wrapping_add(3u32))) as u64)));
																	(((v302 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(536870912u32 as u32), v257))[last(&v284)] as u32));
																	v307 = bsl_r(v284, add_r(v257, splat(((v278 & 268435455u32)) as u32)), v257);
																	(v291, v292) = (v307, v258);
																	break 'b51;
																} else {
																	v309 = (((v270 as u64)) as *const u32).read_unaligned();
																	v315 = v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v309.wrapping_mul(v256).wrapping_add(3u32))) as u64)));
																	(((v315 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(536870912u32 as u32), v258))[last(&v284)] as u32));
																	v320 = bsl_r(v284, add_r(v258, splat(((v278 & 268435455u32)) as u32)), v258);
																	(v291, v292) = (v257, v320);
																	break 'b51;
																}
															} else {
																(v291, v292) = (v257, v258);
																break 'b51;
															}
														}
														v293 = bic_r(v266, v125);
														v294 = any(&v293);
														if v294 {
															v322 = v256.wrapping_add(1u32);
															(v255, v256, v257, v258) = (v293, v322, v291, v292);
															continue 'l39;
														} else {
															(v261, v262) = (v292, v291);
															break 'b44;
														}
													} else {
														(v261, v262) = (v258, v257);
														break 'b44;
													}
												} else {
													(v261, v262) = (v258, v257);
													break 'b44;
												}
											}
											if v127 {
												(((v247.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v261)[last(&v126)] as u32));
												(((v247.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v140);
												(((v249.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v262)[last(&v126)] as u32));
												(((v249.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v140);
												v333 = v252.wrapping_add(336u64);
												v334 = cat_w(v153, R([vdupq_n_u32(0); 2]));
												v335 = (((v333 as u64)) as *const u64).read_unaligned();
												(((v333 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v335 as u64), v334))[last(&v126)] as u64));
												return ;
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
	}
}

/// `wave_map_write_items`'s chunk of every lane.
pub(super) unsafe fn if592fe030b0ccbfb(cx: Cx) {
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
	ief6c32688ab6d372(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `layer_get`, called.
#[inline(never)]
pub(super) unsafe fn if5a8d32b9072eea5(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v32: i64;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v44: R<4>;
	let mut v47: R<4>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, a1.wrapping_sub(v20), a2);
			v36 = splat64(v32 as u64);
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i3104dbf484b00503(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = ie116e0485ccfc3a3(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = id5b05e5f097ae45c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `enc_rel`, called.
pub(super) unsafe fn if5e030ff0364c3df(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<2>;
	let mut v16: u32;
	let mut v14: bool;
	let mut v26: u32;
	let mut v18: bool;
	let mut v19: u32;
	let mut v21: bool;
	let mut v39: bool;
	let mut v35: u8;
	let mut v37: bool;
	let mut v56: u8;
	let mut v40: bool;
	let mut v42: u32;
	let mut v49: u32;
	'b3: {
		v2 = k;
		if ((a2 == 0u32)) {
			v16 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v14 = (a1 < 8u32);
				if v14 {
					v26 = a1;
					break 'b6;
				} else {
					v26 = 8u32;
					break 'b6;
				}
			}
			'b10: {
				if ((0u32 < v26)) {
					(v18, v19) = (false, 0u32);
					'l9: loop {
						'b15: {
							if v18 {
								v39 = v18;
								break 'b15;
							} else {
								v35 = (((a0.wrapping_add(((48u32.wrapping_add(v19) as u64))) as u64)) as *const u8).read_unaligned();
								v37 = (((v35 as u32)) == a2);
								v39 = v37;
								break 'b15;
							}
						}
						v40 = any(&v2);
						if v40 {
							v42 = v19.wrapping_add(1u32);
							if v40 {
								'b24: {
									if v14 {
										v49 = a1;
										break 'b24;
									} else {
										v49 = 8u32;
										break 'b24;
									}
								}
								if ((v42 < v49)) {
									(v18, v19) = (v39, v42);
									continue 'l9;
								} else {
									v21 = v39;
									break 'b10;
								}
							} else {
								v21 = v39;
								break 'b10;
							}
						} else {
							v21 = v39;
							break 'b10;
						}
					}
				} else {
					v21 = false;
					break 'b10;
				}
			}
			if ((!v21)) {
				v16 = 2u32;
				break 'b3;
			} else {
				v56 = (((a0.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
				if ((((v56 as u32)) == 0u32)) {
					v16 = 1u32;
					break 'b3;
				} else {
					v16 = 0u32;
					break 'b3;
				}
			}
		}
	}
	return v16;
}

/// `wv_count_before`, called.
pub(super) unsafe fn if5f22b92756acba3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v30: R<4>;
	'b3: {
		v1 = k;
		v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a5), splat(2u32 as u32))));
		v19 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
		v20 = i4c3e258ad72db3f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, a2, a3, a4, v19);
		v22 = ceq_r(v20, splat(4294967295u32 as u32));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i82883fbfe8e63069(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v23, a0, v19, v20, a4);
			v27 = bsl_w(v23, v26, splat64((0i64 as i64) as u64));
			v30 = v27;
			break 'b3;
		} else {
			v30 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v30;
}

/// `bloom_word_at`, called.
pub(super) unsafe fn if605652097b714e1(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v42: R<2>;
	'b3: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v21 = i8e6a559207f60924(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a1, bsl_r(v2, { let w0 = words2(a3); let w1 = words2(a2); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])));
			v26 = lda_u64(add64(a0, cat_w(add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v21)), R([vdupq_n_u32(0); 2]))), v2);
			v27 = lo::<2, 4>(v26);
			v30 = cat_w(and_r(v27, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v33 = lda_u32(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 2]))), v2);
			v37 = lo::<2, 4>(add64(v30, mul64(sx64(v33), splat64((8i64 as i64) as u64))));
			v40 = add_r(v37, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words2(a3); let w1 = words2(a2); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))));
			v44 = v40;
			break 'b3;
		} else {
			v42 = i410151171c9aa647(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, v13, a2, a3);
			v44 = v42;
			break 'b3;
		}
	}
	return v44;
}

/// `consolidate_ranges_items_inner`, called.
pub(super) unsafe fn if614b8e73ec93e89(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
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
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i889cf05dca4e31a7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_sampled`, called.
pub(super) unsafe fn if627d1aab616d47f(cx: Cx, k: R<2>, a0: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v23: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a0)) {
			(v7, v8) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v9 = v7.wrapping_add(256u32);
					if ((v9 < a0)) {
						v18 = v9;
						break 'b7;
					} else {
						v18 = a0;
						break 'b7;
					}
				}
				v20 = v8.wrapping_add(v18.wrapping_sub(v7));
				v21 = any(&v0);
				if v21 {
					v23 = v7.wrapping_add(2048u32);
					if v21 {
						if ((v23 < a0)) {
							(v7, v8) = (v23, v20);
							continue 'l3;
						} else {
							v12 = v20;
							break 'b4;
						}
					} else {
						v12 = v20;
						break 'b4;
					}
				} else {
					v12 = v20;
					break 'b4;
				}
			}
		} else {
			v12 = 0u32;
			break 'b4;
		}
	}
	return v12;
}

/// `wv_xv`, called.
pub(super) unsafe fn if62c6cf6674e77e2(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v13: i64;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v49: R<4>;
	'b3: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v13 = 0i64;
		v17 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2))) as u32));
		v19 = lda_u64(add64(a0, splat64(176u64 as u64)), v0);
		v22 = lda_u32(add64(v19, cat_w(v17, R([vdupq_n_u32(0); 2]))), v0);
		v24 = ceq_r(v22, splat(1u32 as u32));
		v25 = and_r(v0, v24);
		v26 = any(&v25);
		if v26 {
			v29 = lda_u64(add64(a0, splat64(184u64 as u64)), v25);
			v31 = lda_u32(add64(a0, splat64(272u64 as u64)), v25);
			v33 = lda_u32(add64(a0, splat64(276u64 as u64)), v25);
			v35 = lda_u32(add64(a0, splat64(280u64 as u64)), v25);
			v36 = i24b04d9ee6b077a0(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v25, a0, a2);
			v37 = i7f89e27cea7c110f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v25, a0, v29, v31, v33, v35, v36);
			(v40, v41) = (v25, v37);
			break 'b3;
		} else {
			(v40, v41) = (v4, splat64(v13 as u64));
			break 'b3;
		}
	}
	'b6: {
		v42 = bic_r(v0, v40);
		v43 = any(&v42);
		if v43 {
			v45 = i192557683c2da12f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v42, a0, v17);
			v46 = bsl_w(v42, v45, v41);
			v49 = v46;
			break 'b6;
		} else {
			v49 = v41;
			break 'b6;
		}
	}
	return v49;
}

/// `enc_join`, called.
pub(super) unsafe fn if62dce9f0828711c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<2>;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v42: u64;
	let mut v44: u64;
	let mut v45: i64;
	let mut v47: u64;
	let mut v48: i64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u64;
	let mut v63: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v74: u32;
	let mut v75: bool;
	let mut v82: bool;
	let mut v77: u32;
	let mut v79: u32;
	let mut v83: u64;
	let mut v84: bool;
	let mut v90: u32;
	let mut v205: i64;
	let mut v203: i64;
	let mut v93: i64;
	let mut v97: i64;
	let mut v98: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v108: i64;
	let mut v110: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v120: i64;
	let mut v125: u32;
	let mut v128: u64;
	let mut v129: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v136: i64;
	let mut v207: u64;
	let mut v142: i64;
	let mut v140: i64;
	let mut v215: i64;
	let mut v210: i64;
	let mut v212: i64;
	let mut v213: i64;
	let mut v144: i64;
	let mut v218: u64;
	let mut v219: i64;
	let mut v223: u64;
	let mut v224: i64;
	let mut v228: u64;
	let mut v229: u64;
	let mut v230: u64;
	let mut v234: u64;
	let mut v235: u64;
	let mut v236: i64;
	let mut v240: u64;
	let mut v241: u64;
	let mut v242: u64;
	let mut v246: u64;
	let mut v247: u64;
	let mut v248: i64;
	let mut v252: u64;
	let mut v253: u64;
	let mut v257: u64;
	let mut v258: u32;
	let mut v262: u64;
	let mut v263: u32;
	let mut v267: u64;
	let mut v268: i64;
	let mut v272: u64;
	let mut v273: i64;
	let mut v277: u64;
	let mut v278: i64;
	let mut v282: u64;
	let mut v150: i64;
	let mut v148: i64;
	let mut v286: u32;
	let mut v152: i64;
	let mut v158: i64;
	let mut v156: i64;
	let mut v160: u64;
	let mut v162: u64;
	let mut v165: u64;
	let mut v169: u32;
	let mut v170: u32;
	let mut v173: u64;
	let mut v174: u64;
	let mut v177: u64;
	let mut v181: u64;
	let mut v182: u64;
	let mut v190: bool;
	let mut v188: bool;
	let mut v191: bool;
	let mut v193: u32;
	'b4: {
		v4 = k;
		v35 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v42 = (cx.fp as u64).wrapping_add(13056);
		(((v42 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v44 = (cx.fp as u64).wrapping_add(13064);
		v45 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(((v44 as u64)) as *mut i64).write_unaligned(v45);
		v47 = (cx.fp as u64).wrapping_add(13072);
		v48 = (((v44 as u64)) as *const i64).read_unaligned();
		(((v47 as u64)) as *mut i64).write_unaligned(v48);
		v50 = v42.wrapping_add(40u64);
		v51 = (!0u64);
		v52 = (cx.fp as u64).wrapping_add(22016);
		v53 = v52.wrapping_add(0u64);
		(((v53 as u64)) as *mut u64).write_unaligned(v51);
		v55 = v52.wrapping_add(8u64);
		(((v55 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v57 = (cx.fp as u64).wrapping_add(15872);
		core::ptr::copy((v52 as u64) as *const u8, (v57 as u64) as *mut u8, 16);
		core::ptr::copy((v57 as u64) as *const u8, (v50 as u64) as *mut u8, 16);
		v60 = v42.wrapping_add(56u64);
		(((v53 as u64)) as *mut u64).write_unaligned(0u64);
		(((v55 as u64)) as *mut i64).write_unaligned(v45);
		v63 = (cx.fp as u64).wrapping_add(16384);
		core::ptr::copy((v52 as u64) as *const u8, (v63 as u64) as *mut u8, 16);
		core::ptr::copy((v63 as u64) as *const u8, (v60 as u64) as *mut u8, 16);
		v66 = (cx.fp as u64).wrapping_add(13128);
		(((v66 as u64)) as *mut u64).write_unaligned(0u64);
		v68 = (cx.fp as u64).wrapping_add(13136);
		(((v68 as u64)) as *mut u32).write_unaligned(0u32);
		v70 = (cx.fp as u64).wrapping_add(13140);
		(((v70 as u64)) as *mut u32).write_unaligned(v37);
		if ((0u32 < v37)) {
			(v74, v75) = (0u32, false);
			'l3: loop {
				'b9: {
					v77 = v39.wrapping_add(v74.wrapping_mul(v41));
					v79 = v37.wrapping_sub(v74.wrapping_mul(128u32));
					if ((128u32 < v79)) {
						v90 = 128u32;
						break 'b9;
					} else {
						v90 = v79;
						break 'b9;
					}
				}
				'b15: {
					v93 = (((v35.wrapping_add(((v77 as u64))) as u64)) as *const i64).read_unaligned();
					v97 = (((v35.wrapping_add(((v77.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
					v98 = (cx.fp as u64).wrapping_add(18432);
					v102 = (((v35.wrapping_add(((v77.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v98 as u64)) as *mut u64).write_unaligned(v102);
					v104 = (cx.fp as u64).wrapping_add(18440);
					v108 = (((v35.wrapping_add(((v77.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v104 as u64)) as *mut i64).write_unaligned(v108);
					v110 = (cx.fp as u64).wrapping_add(18944);
					v114 = (((v35.wrapping_add(((v77.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v110 as u64)) as *mut u64).write_unaligned(v114);
					v116 = (cx.fp as u64).wrapping_add(18952);
					v120 = (((v35.wrapping_add(((v77.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v116 as u64)) as *mut i64).write_unaligned(v120);
					v125 = (((v35.wrapping_add(((v77.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
					v128 = v35.wrapping_add(((v77.wrapping_add(48u32) as u64)));
					v129 = (((v66 as u64)) as *const u64).read_unaligned();
					(((v128 as u64)) as *mut u64).write_unaligned(v129);
					v133 = v35.wrapping_add(((v77.wrapping_add(60u32) as u64)));
					v134 = (((v68 as u64)) as *const u32).read_unaligned();
					(((v133 as u64)) as *mut u32).write_unaligned(v134);
					v136 = (((v42 as u64)) as *const i64).read_unaligned();
					if ((v93 < v136)) {
						v142 = v93;
						break 'b15;
					} else {
						v140 = (((v42 as u64)) as *const i64).read_unaligned();
						v142 = v140;
						break 'b15;
					}
				}
				'b21: {
					(((v42 as u64)) as *mut i64).write_unaligned(v142);
					v144 = (((v44 as u64)) as *const i64).read_unaligned();
					if ((v97 > v144)) {
						v150 = v97;
						break 'b21;
					} else {
						v148 = (((v44 as u64)) as *const i64).read_unaligned();
						v150 = v148;
						break 'b21;
					}
				}
				'b25: {
					(((v44 as u64)) as *mut i64).write_unaligned(v150);
					v152 = (((v47 as u64)) as *const i64).read_unaligned();
					if ((v93 > v152)) {
						v158 = v93;
						break 'b25;
					} else {
						v156 = (((v47 as u64)) as *const i64).read_unaligned();
						v158 = v156;
						break 'b25;
					}
				}
				'b28: {
					(((v47 as u64)) as *mut i64).write_unaligned(v158);
					v160 = (cx.fp as u64).wrapping_add(19712);
					i0bff1cd8209a24ed(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v50, v98);
					v162 = (cx.fp as u64).wrapping_add(23040);
					core::ptr::copy((v162 as u64) as *const u8, (v160 as u64) as *mut u8, 16);
					core::ptr::copy((v160 as u64) as *const u8, (v50 as u64) as *mut u8, 16);
					v165 = (cx.fp as u64).wrapping_add(20224);
					ibda879da03b85e9f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v60, v110);
					core::ptr::copy((v162 as u64) as *const u8, (v165 as u64) as *mut u8, 16);
					core::ptr::copy((v165 as u64) as *const u8, (v60 as u64) as *mut u8, 16);
					v169 = (v125 & 65535u32);
					v170 = (((v68 as u64)) as *const u32).read_unaligned();
					(((v68 as u64)) as *mut u32).write_unaligned(v170.wrapping_add(v169));
					v173 = (v90 as u64);
					v174 = (v97 as u64);
					v177 = (v174.wrapping_sub(((v93 as u64))).leading_zeros() as u64);
					v181 = v173.wrapping_mul(((64u32.wrapping_sub(((v177 as u32))) as u64)));
					v182 = (((v66 as u64)) as *const u64).read_unaligned();
					(((v66 as u64)) as *mut u64).write_unaligned(v182.wrapping_add(v181));
					if v75 {
						v190 = v75;
						break 'b28;
					} else {
						v188 = (v125.wrapping_shr(16u32 as u32) != 0u32);
						v190 = v188;
						break 'b28;
					}
				}
				v191 = any(&v4);
				if v191 {
					v193 = v74.wrapping_add(1u32);
					if v191 {
						if ((v193.wrapping_mul(128u32) < v37)) {
							(v74, v75) = (v193, v190);
							continue 'l3;
						} else {
							v82 = v190;
							break 'b4;
						}
					} else {
						v82 = v190;
						break 'b4;
					}
				} else {
					v82 = v190;
					break 'b4;
				}
			}
		} else {
			v82 = false;
			break 'b4;
		}
	}
	'b10: {
		v83 = (cx.fp as u64).wrapping_add(13080);
		v84 = (v37 == 0u32);
		if v84 {
			v205 = (0i64 as i64);
			break 'b10;
		} else {
			v203 = ie3ce34fe1a959c77(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, a0, a1, 0u32);
			v205 = v203;
			break 'b10;
		}
	}
	'b16: {
		(((v83 as u64)) as *mut i64).write_unaligned(v205);
		v207 = (cx.fp as u64).wrapping_add(13088);
		if v84 {
			v215 = (0i64 as i64);
			break 'b16;
		} else {
			v210 = (((v83 as u64)) as *const i64).read_unaligned();
			v212 = ie3ce34fe1a959c77(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, a0, a1, v37.wrapping_sub(1u32));
			v213 = i9ffeb09a3ca8c878(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v210, v212, v37);
			v215 = v213;
			break 'b16;
		}
	}
	'b22: {
		(((v207 as u64)) as *mut i64).write_unaligned(v215);
		v218 = v35.wrapping_add(((a2 as u64)));
		v219 = (((v42 as u64)) as *const i64).read_unaligned();
		(((v218 as u64)) as *mut i64).write_unaligned(v219);
		v223 = v35.wrapping_add(((a2.wrapping_add(8u32) as u64)));
		v224 = (((v44 as u64)) as *const i64).read_unaligned();
		(((v223 as u64)) as *mut i64).write_unaligned(v224);
		v228 = v35.wrapping_add(((a2.wrapping_add(16u32) as u64)));
		v229 = (cx.fp as u64).wrapping_add(13096);
		v230 = (((v229 as u64)) as *const u64).read_unaligned();
		(((v228 as u64)) as *mut u64).write_unaligned(v230);
		v234 = v35.wrapping_add(((a2.wrapping_add(24u32) as u64)));
		v235 = (cx.fp as u64).wrapping_add(13104);
		v236 = (((v235 as u64)) as *const i64).read_unaligned();
		(((v234 as u64)) as *mut i64).write_unaligned(v236);
		v240 = v35.wrapping_add(((a2.wrapping_add(32u32) as u64)));
		v241 = (cx.fp as u64).wrapping_add(13112);
		v242 = (((v241 as u64)) as *const u64).read_unaligned();
		(((v240 as u64)) as *mut u64).write_unaligned(v242);
		v246 = v35.wrapping_add(((a2.wrapping_add(40u32) as u64)));
		v247 = (cx.fp as u64).wrapping_add(13120);
		v248 = (((v247 as u64)) as *const i64).read_unaligned();
		(((v246 as u64)) as *mut i64).write_unaligned(v248);
		v252 = v35.wrapping_add(((a2.wrapping_add(48u32) as u64)));
		v253 = (((v66 as u64)) as *const u64).read_unaligned();
		(((v252 as u64)) as *mut u64).write_unaligned(v253);
		v257 = v35.wrapping_add(((a2.wrapping_add(56u32) as u64)));
		v258 = (((v68 as u64)) as *const u32).read_unaligned();
		(((v257 as u64)) as *mut u32).write_unaligned(v258);
		v262 = v35.wrapping_add(((a2.wrapping_add(60u32) as u64)));
		v263 = (((v70 as u64)) as *const u32).read_unaligned();
		(((v262 as u64)) as *mut u32).write_unaligned(v263);
		v267 = v35.wrapping_add(((a2.wrapping_add(64u32) as u64)));
		v268 = (((v47 as u64)) as *const i64).read_unaligned();
		(((v267 as u64)) as *mut i64).write_unaligned(v268);
		v272 = v35.wrapping_add(((a2.wrapping_add(72u32) as u64)));
		v273 = (((v83 as u64)) as *const i64).read_unaligned();
		(((v272 as u64)) as *mut i64).write_unaligned(v273);
		v277 = v35.wrapping_add(((a2.wrapping_add(80u32) as u64)));
		v278 = (((v207 as u64)) as *const i64).read_unaligned();
		(((v277 as u64)) as *mut i64).write_unaligned(v278);
		v282 = v35.wrapping_add(((a2.wrapping_add(88u32) as u64)));
		if v82 {
			v286 = 1u32;
			break 'b22;
		} else {
			v286 = 0u32;
			break 'b22;
		}
	}
	(((v282 as u64)) as *mut u32).write_unaligned(v286);
	return ;
}

/// `merge_encruns_items`'s chunk of every lane.
pub(super) unsafe fn if65b7bddc4092eec(cx: Cx) {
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
	i069d4a23a7e4d4a1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_scan_inner`, called.
pub(super) unsafe fn if691528cb2e359c9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v14: R<2>;
	let mut v48: R<2>;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v118: R<2>;
	let mut v115: u32;
	let mut v116: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v131: R<2>;
	let mut v127: u32;
	let mut v129: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v132: R<2>;
	let mut v157: bool;
	let mut v163: bool;
	let mut v159: u32;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v175: u32;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: u32;
	let mut v212: R<4>;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: R<4>;
	let mut v221: R<4>;
	let mut v224: R<4>;
	let mut v227: R<4>;
	let mut v229: R<4>;
	let mut v231: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v234: R<2>;
	let mut v235: u32;
	let mut v237: u64;
	let mut v238: R<2>;
	let mut v239: u32;
	let mut v242: u64;
	let mut v243: u32;
	let mut v245: u64;
	let mut v246: u64;
	let mut v247: i64;
	let mut v251: R<2>;
	let mut v210: bool;
	let mut v196: u32;
	let mut v256: R<2>;
	let mut v257: u32;
	let mut v198: u32;
	let mut v258: R<4>;
	let mut v260: u64;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v266: R<2>;
	let mut v278: u32;
	let mut v270: u32;
	let mut v279: bool;
	let mut v285: bool;
	let mut v288: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v291: u32;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v366: R<2>;
	let mut v367: u32;
	let mut v368: R<2>;
	let mut v377: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v303: u32;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v359: u32;
	let mut v369: R<4>;
	let mut v371: u64;
	let mut v372: R<4>;
	let mut v373: R<2>;
	let mut v374: u32;
	let mut v378: R<2>;
	let mut v379: u64;
	let mut v431: bool;
	let mut v314: R<2>;
	let mut v315: R<4>;
	let mut v316: R<4>;
	let mut v318: R<4>;
	let mut v396: u32;
	let mut v390: u32;
	let mut v391: u64;
	let mut v392: R<2>;
	let mut v393: u32;
	let mut v394: u32;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v324: u32;
	let mut v328: R<2>;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v333: u64;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v402: u64;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: u32;
	let mut v410: u32;
	let mut v412: R<2>;
	let mut v413: u32;
	let mut v415: u32;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: bool;
	let mut v341: R<4>;
	let mut v343: u64;
	let mut v344: R<4>;
	let mut v345: R<4>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v421: u32;
	let mut v441: R<2>;
	let mut v442: u32;
	let mut v351: u32;
	let mut v445: u32;
	let mut v449: R<2>;
	let mut v451: R<4>;
	let mut v454: u64;
	let mut v455: u32;
	let mut v458: R<2>;
	let mut v459: bool;
	let mut v468: R<2>;
	let mut v464: u32;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v481: R<2>;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v473: u32;
	v14 = k;
	v48 = R([vdupq_n_u32(0); 2]);
	v57 = 0u32;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(8704);
	v67 = (cx.fp as u64).wrapping_add(14336);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v14, a5, a3, a29);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v14, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v92 = a29.wrapping_sub(v76);
			v94 = ceq_r(a30, splat(0u32 as u32));
			v95 = and_r(v14, v94);
			v96 = any(&v95);
			if v96 {
				'b8: {
					v98 = a27.wrapping_add(0u64);
					v103 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v104 = (v92 >= v103);
					if v104 {
						v118 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v115 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v116 = (v115 != 0u32);
							if v116 {
								v131 = splat(if v116 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v127 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v129 = bsl_r(v95, splat(if ((v127 != 0u32)) { u32::MAX } else { 0 }), splat(if v116 { u32::MAX } else { 0 }));
								v131 = v129;
								break 'b13;
							}
						}
						v132 = bsl_r(v95, v131, splat(if v104 { u32::MAX } else { 0 }));
						v118 = v132;
						break 'b8;
					}
				}
				v119 = v118;
				v120 = bic_r(v95, v119);
				v122 = (words2(bsl_r(v120, splat(0u32 as u32), splat(1u32 as u32)))[first(&v95) & 7] as u32);
				(((v98 as u64)) as *mut u32).write_unaligned(v122);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v109 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v110 = (v109 != 0u32);
		if v110 {
			return ;
		} else {
			v136 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v137 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v14, v66, v136);
			v138 = (cx.fp as u64).wrapping_add(38400);
			core::ptr::copy((v66 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
			v140 = (((v83 as u64)) as *const u64).read_unaligned();
			v142 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v14, v138, ((v140 as u32)));
			v144 = (((v80.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v145 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v14, v66, v144);
			v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v148 = (v147 as u32);
			v153 = (((v137.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v148)) as u64))) as u64)) as *const u32).read_unaligned();
			(v155, v156) = (0u32, 4294967295u32);
			'l14: loop {
				'b19: {
					v157 = any(&v14);
					if v157 {
						v163 = ((v155 < v153));
						if v163 {
							'b24: {
								v166 = add_r(splat(v155 as u32), a30);
								v167 = clt_r(v166, splat(v153 as u32));
								v168 = v167;
								v169 = and_r(v14, v168);
								v170 = any(&v169);
								if v170 {
									v175 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
									v179 = add_r(splat(v175 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v166), splat(0u32 as u32))));
									v182 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v169, v179), 1);
									v184 = bsl_r(v169, ceq_r(v182, splat(4294967295u32 as u32)), v167);
									v187 = v184;
									break 'b24;
								} else {
									v187 = v167;
									break 'b24;
								}
							}
							'b32: {
								v188 = v187;
								v189 = bic_r(v14, v188);
								v191 = ibeda5b61ecb3a14a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v14, bsl_r(v189, splat(4294967295u32 as u32), v166), a30, a31, a27);
								if ((v191 < v156)) {
									v196 = v191;
									break 'b32;
								} else {
									v196 = v156;
									break 'b32;
								}
							}
							if v157 {
								v198 = v155.wrapping_add(a31);
								(v155, v156) = (v198, v196);
								continue 'l14;
							} else {
								v159 = v196;
								break 'b19;
							}
						} else {
							v159 = v156;
							break 'b19;
						}
					} else {
						v159 = v156;
						break 'b19;
					}
				}
				'b27: {
					if ((v159 != 4294967295u32)) {
						v202 = cne_r(a30, splat(0u32 as u32));
						v203 = and_r(v14, v202);
						v204 = bic_r(v14, v203);
						v205 = any(&v204);
						if v205 {
							v212 = fla((cx.fp as u64).wrapping_add(32256), 4);
							{ let i = words2(iota(0)); stj_u32(v204, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(32256)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v214 = (cx.fp as u64).wrapping_add(22528);
							v215 = (cx.fp as u64).wrapping_add(32000);
							v216 = i88feafbce022d648(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v204, v66, v80, v83, v159, v214, v215);
							v217 = fla((cx.fp as u64).wrapping_add(32768), 152);
							zrob((cx.fp as u64).wrapping_add(32768), &v204, 152);
							zro(at((cx.fp as u64).wrapping_add(32768), iota(0), 152), &v204, 36);
							{ let i = words2(iota(0)); stj_u32(v204, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(32768)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
							v221 = fla((cx.fp as u64).wrapping_add(32804), 152);
							zro(at((cx.fp as u64).wrapping_add(32804), iota(0), 152), &v204, 36);
							{ let i = words2(iota(0)); stj_u32(v204, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(32804)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
							v224 = fla((cx.fp as u64).wrapping_add(32840), 152);
							zro(at((cx.fp as u64).wrapping_add(32840), iota(0), 152), &v204, 72);
							{ let i = words2(iota(0)); stj_u64(v204, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(32840)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
							v227 = fla((cx.fp as u64).wrapping_add(32912), 152);
							{ let i = words2(iota(0)); stj_u8(v204, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(32912)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
							v229 = fla((cx.fp as u64).wrapping_add(32916), 152);
							{ let i = words2(iota(0)); stj_u32(v204, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(32916)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
							v231 = v137.wrapping_add(328u64);
							v232 = (l64(v217)[first(&v204) & 7] as u64);
							v233 = (l64(v212)[first(&v204) & 7] as u64);
							v234 = i27aa6c6b632bfd83(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v204, v214, v232, v216, v233);
							v235 = (words2(v234)[first(&v204) & 7] as u32);
							(((v231 as u64)) as *mut u32).write_unaligned(v235);
							v237 = v137.wrapping_add(320u64);
							v238 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32256)) as *const u32).add(4 * r))));
							v239 = (((cx.fp as u64).wrapping_add(32256).wrapping_add(first(&v204) as u64 * 4)) as *const u32).read_unaligned();
							(((v237 as u64)) as *mut u64).write_unaligned(((v239 as u64)));
							v242 = v137.wrapping_add(332u64);
							v243 = (((v215 as u64)) as *const u32).read_unaligned();
							(((v242 as u64)) as *mut u32).write_unaligned(v243);
							v245 = v137.wrapping_add(344u64);
							v246 = (cx.fp as u64).wrapping_add(22704);
							v247 = (((v246 as u64)) as *const i64).read_unaligned();
							(((v245 as u64)) as *mut i64).write_unaligned(v247);
							(((v91.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
							v251 = orr_r(v203, v204);
							(v208, v209) = (v48, v251);
							break 'b27;
						} else {
							(v208, v209) = (v204, v203);
							break 'b27;
						}
					} else {
						(v208, v209) = (v14, v48);
						break 'b27;
					}
				}
				v210 = any(&v208);
				if v210 {
					'b38: {
						if v210 {
							(v256, v257) = (v208, 0u32);
							'l37: loop {
								v258 = fla((cx.fp as u64).wrapping_add(22528), 36);
								v260 = ((v257 as u64)).wrapping_mul(4u64);
								{ let i = words2(iota(0)); stj_u32(v256, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(22528).wrapping_add((v260 as u64))).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
								v263 = bic_r(v256, v209);
								v264 = any(&v263);
								if v264 {
									v270 = v257.wrapping_add(1u32);
									if v264 {
										if ((v270 < 9u32)) {
											(v256, v257) = (v263, v270);
											continue 'l37;
										} else {
											break 'b38;
										}
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							}
						} else {
							break 'b38;
						}
					}
					v266 = bic_r(v208, v209);
					v278 = 0u32;
					'l41: loop {
						'b50: {
							v279 = any(&v266);
							if v279 {
								v285 = ((v278 < v153));
								if v285 {
									'b56: {
										v288 = add_r(splat(v278 as u32), a30);
										if v279 {
											v291 = 0u32;
											'l55: loop {
												'b67: {
													v293 = clt_r(v288, splat(v153 as u32));
													v294 = and_r(v266, v293);
													v295 = bic_r(v266, v293);
													v296 = any(&v294);
													if v296 {
														v303 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
														v307 = add_r(splat(v303 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v288), splat(v291 as u32))));
														v310 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v294, v307), 1);
														v313 = v310;
														break 'b67;
													} else {
														v313 = splat(v57 as u32);
														break 'b67;
													}
												}
												'b77: {
													v314 = bsl_r(v295, splat(0u32 as u32), v313);
													v315 = fla((cx.fp as u64).wrapping_add(24832), 8);
													v316 = fla((cx.fp as u64).wrapping_add(25088), 8);
													ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v266, v314, a30, a31, a27);
													v318 = fla((cx.fp as u64).wrapping_add(41472), 8);
													cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(41472), &v266, 8);
													cpyb((cx.fp as u64).wrapping_add(24832), (cx.fp as u64).wrapping_add(25088), &v266, 8);
													if v296 {
														v324 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
														v328 = add_r(splat(v324 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v288), splat(v291 as u32))));
														v330 = add64(splat64(v137 as u64), cat_w(v328, R([vdupq_n_u32(0); 2])));
														v331 = fla((cx.fp as u64).wrapping_add(22528), 36);
														v333 = ((v291 as u64)).wrapping_mul(4u64);
														v335 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v333 as u64))) as *const u8, iota(0), 36);
														v336 = ld_u32(((cx.fp as u64).wrapping_add(24832)) as *const u8, iota(0), 8);
														{ let i = words2(v328); stj_u32(v294, add_r(v335, v336), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b77;
													} else {
														break 'b77;
													}
												}
												v341 = fla((cx.fp as u64).wrapping_add(22528), 36);
												v343 = ((v291 as u64)).wrapping_mul(4u64);
												v344 = add64(v341, splat64(v343 as u64));
												v345 = fla((cx.fp as u64).wrapping_add(24836), 8);
												v346 = ld_u32(((cx.fp as u64).wrapping_add(24836)) as *const u8, iota(0), 8);
												v347 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v343 as u64))) as *const u8, iota(0), 36);
												{ let i = words2(iota(0)); stj_u32(v266, add_r(v347, v346), |j| (((cx.fp as u64).wrapping_add(22528).wrapping_add((v343 as u64))).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
												if v279 {
													v351 = v291.wrapping_add(1u32);
													if v279 {
														if ((v351 < 9u32)) {
															v291 = v351;
															continue 'l55;
														} else {
															break 'b56;
														}
													} else {
														break 'b56;
													}
												} else {
													break 'b56;
												}
											}
										} else {
											break 'b56;
										}
									}
									if v279 {
										v359 = v278.wrapping_add(a31);
										v278 = v359;
										continue 'l41;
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
						'b59: {
							v281 = and_r(v266, v94);
							v282 = any(&v281);
							if v282 {
								'b65: {
									if v282 {
										(v366, v367, v368) = (v281, 0u32, splat(0u32 as u32));
										'l64: loop {
											'b74: {
												v369 = fla((cx.fp as u64).wrapping_add(22528), 36);
												v371 = ((v367 as u64)).wrapping_mul(4u64);
												v372 = add64(v369, splat64(v371 as u64));
												v373 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
												v374 = (((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v366) as u64 * 36)) as *const u32).read_unaligned();
												if ((v374 == 0u32)) {
													v396 = 0u32;
													break 'b74;
												} else {
													v390 = (((base_on(&v366, (v80.wrapping_add((((4u32.wrapping_add(v367) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v391 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v366, v66, v390);
													v392 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
													v393 = (((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v366) as u64 * 36)) as *const u32).read_unaligned();
													v394 = i58460acb6f53e4a7(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v366, v391, v393);
													v396 = v394;
													break 'b74;
												}
											}
											if any(&v366) { (((a28.wrapping_add(v371) as u64)) as *mut u32).write_unaligned(v396); }
											v402 = v137.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v367)) as u64)));
											v404 = splat(if ((v396 == 4294967295u32)) { u32::MAX } else { 0 });
											v405 = bic_r(v366, v404);
											v406 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
											v407 = (((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v405) as u64 * 36)) as *const u32).read_unaligned();
											v410 = (words2(bsl_r(v405, splat(v396.wrapping_add(v407) as u32), splat(4294967295u32 as u32)))[first(&v366) & 7] as u32);
											if any(&v366) { (((v402 as u64)) as *mut u32).write_unaligned(v410); }
											v412 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
											v413 = (((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v405) as u64 * 36)) as *const u32).read_unaligned();
											v415 = (words2(bsl_r(v405, splat(v413 as u32), splat(0u32 as u32)))[first(&v366) & 7] as u32);
											v417 = bsl_r(v366, add_r(v368, splat(v415 as u32)), v368);
											v418 = bic_r(v366, v209);
											v419 = any(&v418);
											if v419 {
												v421 = v367.wrapping_add(1u32);
												if v419 {
													if ((v421 < 9u32)) {
														(v366, v367, v368) = (v418, v421, v417);
														continue 'l64;
													} else {
														v377 = v417;
														break 'b65;
													}
												} else {
													v377 = v417;
													break 'b65;
												}
											} else {
												v377 = v417;
												break 'b65;
											}
										}
									} else {
										v377 = splat(0u32 as u32);
										break 'b65;
									}
								}
								v378 = bic_r(v281, v209);
								v379 = v137.wrapping_add(336u64);
								if any(&v378) { (((v379 as u64)) as *mut u64).write_unaligned((l64(cat_w(v377, R([vdupq_n_u32(0); 2])))[last(&v378)] as u64)); }
								break 'b59;
							} else {
								break 'b59;
							}
						}
						(v429, v430) = (v266, a30);
						'l66: loop {
							v431 = any(&v429);
							if v431 {
								v434 = clt_r(v430, splat(v153 as u32));
								v435 = and_r(v429, v434);
								v436 = any(&v435);
								if v436 {
									'b87: {
										if v436 {
											(v441, v442) = (v435, 0u32);
											'l86: loop {
												'b98: {
													v445 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
													v449 = add_r(splat(v445 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v430), splat(v442 as u32))));
													v451 = add64(splat64(v137 as u64), cat_w(v449, R([vdupq_n_u32(0); 2])));
													v454 = a28.wrapping_add((((v442 as u64)).wrapping_mul(4u64)));
													v455 = (((base_on(&v441, (v454 as u64)) as u64)) as *const u32).read_unaligned();
													if ((v455 == 4294967295u32)) {
														v468 = splat(4294967295u32 as u32);
														break 'b98;
													} else {
														v464 = (((base_on(&v441, (v454 as u64)) as u64)) as *const u32).read_unaligned();
														v465 = ld_u32(base_on(&v441, 0u64.wrapping_add((v137 as u64))), ix_on(v441, v449), 1);
														v466 = add_r(splat(v464 as u32), v465);
														v468 = v466;
														break 'b98;
													}
												}
												{ let i = words2(v449); stj_u32(v441, v468, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v470 = bic_r(v441, v209);
												v471 = any(&v470);
												if v471 {
													v473 = v442.wrapping_add(1u32);
													if v471 {
														if ((v473 < 9u32)) {
															(v441, v442) = (v470, v473);
															continue 'l86;
														} else {
															break 'b87;
														}
													} else {
														break 'b87;
													}
												} else {
													break 'b87;
												}
											}
										} else {
											break 'b87;
										}
									}
									v458 = bic_r(v435, v209);
									v459 = any(&v458);
									if v459 {
										v481 = add_r(v430, splat(a31 as u32));
										(v429, v430) = (v458, v481);
										continue 'l66;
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
					}
				} else {
					return ;
				}
			}
		}
	}
}

