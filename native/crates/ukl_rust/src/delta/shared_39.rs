//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_xany`, called.
pub(super) unsafe fn i69f5401e43883e81(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: u64;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<4>;
	let mut v78: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	'b5: {
		v3 = k;
		v15 = (l64(a0)[first(&v3)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v3, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
			v24 = lda_u64(add64(a0, splat64(176u64 as u64)), v3);
			v28 = lda_u32(add64(v24, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v29 = i64404c7640935b95(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v22, v28);
			v31 = ceq_r(v29, splat(4294967295u32 as u32));
			v32 = and_r(v3, v31);
			v33 = bic_r(v3, v32);
			v34 = any(&v33);
			if v34 {
				v40 = add64(a0, splat64(192u64 as u64));
				v41 = lda_u64(v40, v33);
				v42 = lda_u64(v40, v33);
				v44 = lda_u32(add64(a0, splat64(200u64 as u64)), v33);
				v46 = lda_u32(add64(v42, splat64(324u64 as u64)), v33);
				v53 = lda_u32(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v46, v44), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v33);
				v55 = id03f18c1142af2b3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v33, a0, v29, splat(a2 as u32), v53);
				v57 = ceq_r(v55, splat(4294967295u32 as u32));
				v58 = and_r(v33, v57);
				v59 = orr_r(v32, v58);
				v60 = bic_r(v33, v59);
				v61 = any(&v60);
				if v61 {
					'b10: {
						v64 = fla(cx.fp as u64 + 9216, 352);
						v65 = fla(cx.fp as u64 + 20480, 352);
						v66 = (l64(a0)[first(&v60)] as u64);
						v68 = eq64(a0, splat64(v66 as u64));
						v69 = bic_r(v60, v68);
						v70 = any(&v69);
						if v70 {
							i3c1ef09cb91792b4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v60, a0, a1, v29, v55);
							v74 = fla(cx.fp as u64 + 65536, 352);
							cpy(at((cx.fp as u64 + 20480), iota(0), 352), at((cx.fp as u64 + 65536), iota(0), 352), &v60, 352);
							break 'b10;
						} else {
							i51ed8a1352e35d01(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v60, v66, a1, v29, v55);
							v78 = fla(cx.fp as u64 + 65536, 352);
							cpy(at((cx.fp as u64 + 20480), iota(0), 352), at((cx.fp as u64 + 65536), iota(0), 352), &v60, 352);
							break 'b10;
						}
					}
					cpy(at((cx.fp as u64 + 9216), iota(0), 352), at((cx.fp as u64 + 20480), iota(0), 352), &v60, 352);
					v82 = i2adb367525713d5f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v60, v64);
					(v84, v85, v86, v87) = (v60, v82, splat(if false { u32::MAX } else { 0 }), v59);
					'l11: loop {
						'b16: {
							v88 = any(&v84);
							if v88 {
								v96 = cne_r(v85, splat(4294967295u32 as u32));
								v97 = and_r(v84, v96);
								v98 = any(&v97);
								if v98 {
									v101 = ifdc25bb8aa3f3dcd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v97, a0, a1, v29, v55, v85);
									v102 = v101;
									v103 = and_r(v97, v102);
									v104 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), v86);
									v105 = orr_r(v87, v103);
									v106 = bic_r(v97, v105);
									v107 = any(&v106);
									if v107 {
										v110 = i2adb367525713d5f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v106, v64);
										v111 = bsl_r(v106, v110, v85);
										(v84, v85, v86, v87) = (v106, v111, v104, v105);
										continue 'l11;
									} else {
										(v90, v91) = (v105, v104);
										break 'b16;
									}
								} else {
									(v90, v91) = (v87, v86);
									break 'b16;
								}
							} else {
								(v90, v91) = (v87, v86);
								break 'b16;
							}
						}
						v92 = bic_r(v60, v90);
						v93 = bsl_r(v92, splat(if false { u32::MAX } else { 0 }), v91);
						v38 = v93;
						break 'b5;
					}
				} else {
					v38 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v38 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = i92a695b0fb652f70(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v15, a1, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `k0_pass_docs_items_n`, called.
#[inline]
pub(super) unsafe fn i6a113c5f678c7a0c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v4: u64;
	let mut v6: R<4>;
	let mut v8: R<4>;
	v1 = k;
	v4 = (((a2 as u64)) as *const u64).read_unaligned();
	v6 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v1, a0, splat(((v4 as u32)) as u32));
	v8 = lda_u64(add64(v6, splat64(328u64 as u64)), v1);
	return (lo::<2, 4>(v8));
}

/// `ch_lower`, called.
pub(super) unsafe fn i6ab59174f5485d3d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u32, a4: R<2>) -> R<2> {
	let mut v23: R<2>;
	let mut v31: u32;
	let mut v33: i64;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v184: R<2>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: i64;
	let mut v109: R<2>;
	let mut v112: R<4>;
	let mut v117: R<4>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v153: R<4>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v260: bool;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<4>;
	let mut v403: R<4>;
	let mut v404: R<4>;
	let mut v405: R<4>;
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
	let mut v416: R<4>;
	let mut v417: R<4>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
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
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v438: bool;
	let mut v284: R<4>;
	let mut v285: R<4>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v292: R<4>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v307: R<4>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v453: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v342: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v381: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: bool;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<4>;
	let mut v474: R<4>;
	let mut v1212: R<2>;
	let mut v1213: bool;
	let mut v345: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v352: R<2>;
	let mut v364: R<4>;
	let mut v365: R<4>;
	let mut v372: R<4>;
	let mut v373: R<4>;
	let mut v523: R<4>;
	let mut v524: R<2>;
	let mut v525: R<4>;
	let mut v526: R<4>;
	let mut v527: R<2>;
	let mut v528: R<4>;
	let mut v529: R<4>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v535: R<2>;
	let mut v536: R<4>;
	let mut v537: R<4>;
	let mut v538: R<2>;
	let mut v475: R<4>;
	let mut v476: R<2>;
	let mut v477: R<4>;
	let mut v478: R<4>;
	let mut v479: R<4>;
	let mut v480: R<2>;
	let mut v481: R<4>;
	let mut v482: R<4>;
	let mut v484: R<2>;
	let mut v485: R<4>;
	let mut v486: R<2>;
	let mut v487: R<4>;
	let mut v488: R<4>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v1264: R<2>;
	let mut v1265: R<2>;
	let mut v1268: R<2>;
	let mut v1269: R<2>;
	let mut v539: R<4>;
	let mut v540: R<2>;
	let mut v541: R<4>;
	let mut v542: R<4>;
	let mut v543: R<2>;
	let mut v544: R<4>;
	let mut v545: R<4>;
	let mut v546: R<2>;
	let mut v555: bool;
	let mut v1270: R<2>;
	let mut v1271: bool;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: bool;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v1316: R<2>;
	let mut v1317: R<2>;
	let mut v1318: R<2>;
	let mut v1319: R<2>;
	let mut v1320: R<2>;
	let mut v571: R<4>;
	let mut v572: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v562: R<2>;
	let mut v563: bool;
	let mut v1321: bool;
	let mut v582: R<4>;
	let mut v583: R<4>;
	let mut v584: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: bool;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: bool;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<4>;
	let mut v639: R<4>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v1330: R<2>;
	let mut v1331: R<2>;
	let mut v1332: bool;
	let mut v1323: R<2>;
	let mut v1324: R<2>;
	let mut v1325: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: bool;
	let mut v598: R<2>;
	let mut v599: bool;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v667: R<2>;
	let mut v660: R<2>;
	let mut v661: bool;
	let mut v1335: R<2>;
	let mut v1337: R<2>;
	let mut v1338: R<2>;
	let mut v1339: R<2>;
	let mut v1340: R<2>;
	let mut v1341: R<2>;
	let mut v1342: bool;
	let mut v1326: R<2>;
	let mut v1327: bool;
	let mut v607: R<4>;
	let mut v608: R<2>;
	let mut v610: R<2>;
	let mut v613: R<2>;
	let mut v623: R<2>;
	let mut v668: bool;
	let mut v1209: R<2>;
	let mut v1345: R<4>;
	let mut v1346: R<4>;
	let mut v1347: R<2>;
	let mut v1348: R<2>;
	let mut v1350: R<2>;
	let mut v1352: R<2>;
	let mut v1353: R<2>;
	let mut v1354: R<2>;
	let mut v1355: bool;
	let mut v1358: R<2>;
	let mut v1359: R<2>;
	let mut v1360: R<2>;
	let mut v1445: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<4>;
	let mut v683: R<4>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<4>;
	let mut v677: R<4>;
	let mut v1364: R<4>;
	let mut v1365: R<2>;
	let mut v1367: R<2>;
	let mut v1368: R<2>;
	let mut v1369: R<2>;
	let mut v1370: R<2>;
	let mut v1371: R<2>;
	let mut v1372: R<2>;
	let mut v1378: R<2>;
	let mut v1379: R<2>;
	let mut v1382: R<2>;
	let mut v1383: R<2>;
	let mut v1384: R<2>;
	let mut v1385: R<2>;
	let mut v1361: R<2>;
	let mut v1362: bool;
	let mut v684: bool;
	let mut v1387: R<2>;
	let mut v1388: R<2>;
	let mut v1389: R<2>;
	let mut v1390: R<2>;
	let mut v1391: R<2>;
	let mut v1393: R<2>;
	let mut v1394: R<2>;
	let mut v1395: R<2>;
	let mut v1396: R<2>;
	let mut v1397: R<2>;
	let mut v1398: bool;
	let mut v1435: R<2>;
	let mut v705: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: bool;
	let mut v686: R<2>;
	let mut v687: R<4>;
	let mut v688: R<4>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v770: bool;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v1402: R<2>;
	let mut v1418: R<4>;
	let mut v1419: R<4>;
	let mut v1426: R<4>;
	let mut v1427: R<4>;
	let mut v717: R<4>;
	let mut v718: R<2>;
	let mut v720: R<4>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: bool;
	let mut v689: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v786: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: bool;
	let mut v783: R<2>;
	let mut v784: bool;
	let mut v727: R<2>;
	let mut v729: R<4>;
	let mut v731: R<2>;
	let mut v734: R<2>;
	let mut v735: R<4>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: bool;
	let mut v800: R<2>;
	let mut v836: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: bool;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: bool;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v823: bool;
	let mut v826: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: bool;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v743: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v833: R<2>;
	let mut v827: R<2>;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v922: R<2>;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v929: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v875: R<4>;
	let mut v888: R<4>;
	let mut v890: R<2>;
	let mut v898: R<4>;
	let mut v905: R<4>;
	let mut v906: R<4>;
	let mut v1058: R<2>;
	let mut v1059: R<2>;
	let mut v1060: R<2>;
	let mut v1061: R<2>;
	let mut v834: R<2>;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v944: bool;
	let mut v1062: bool;
	let mut v946: R<4>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: bool;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v957: R<2>;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v961: R<2>;
	let mut v1082: R<2>;
	let mut v1083: R<2>;
	let mut v1084: bool;
	let mut v1064: R<2>;
	let mut v1065: R<2>;
	let mut v968: R<4>;
	let mut v969: R<4>;
	let mut v970: R<2>;
	let mut v972: R<2>;
	let mut v975: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: R<2>;
	let mut v966: bool;
	let mut v1087: R<4>;
	let mut v1088: R<2>;
	let mut v1089: R<4>;
	let mut v1090: R<4>;
	let mut v1091: R<2>;
	let mut v1092: R<2>;
	let mut v1094: R<2>;
	let mut v1098: R<4>;
	let mut v1101: R<2>;
	let mut v1102: R<2>;
	let mut v1103: bool;
	let mut v1075: R<2>;
	let mut v1077: R<2>;
	let mut v1078: R<2>;
	let mut v1079: R<2>;
	let mut v976: R<2>;
	let mut v977: R<2>;
	let mut v978: bool;
	let mut v1043: R<2>;
	let mut v1046: R<2>;
	let mut v1106: R<4>;
	let mut v1107: R<2>;
	let mut v1108: R<2>;
	let mut v1111: R<2>;
	let mut v1112: R<2>;
	let mut v1113: R<2>;
	let mut v1114: R<2>;
	let mut v1119: R<4>;
	let mut v1120: R<2>;
	let mut v1121: R<2>;
	let mut v1122: bool;
	let mut v1125: R<2>;
	let mut v1126: R<2>;
	let mut v1127: R<2>;
	let mut v980: R<4>;
	let mut v981: R<4>;
	let mut v982: R<2>;
	let mut v984: R<2>;
	let mut v985: R<2>;
	let mut v986: bool;
	let mut v1051: R<2>;
	let mut v1052: R<2>;
	let mut v1053: R<2>;
	let mut v1054: R<2>;
	let mut v1056: R<2>;
	let mut v1166: R<2>;
	let mut v1167: R<2>;
	let mut v1168: R<2>;
	let mut v1169: R<2>;
	let mut v1170: R<2>;
	let mut v1171: R<2>;
	let mut v1172: bool;
	let mut v1128: R<2>;
	let mut v1130: R<2>;
	let mut v1133: R<2>;
	let mut v1134: R<2>;
	let mut v1137: R<2>;
	let mut v1149: R<4>;
	let mut v1150: R<4>;
	let mut v1157: R<4>;
	let mut v1158: R<4>;
	let mut v1163: R<2>;
	let mut v1164: bool;
	let mut v994: R<2>;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v999: R<2>;
	let mut v1000: R<2>;
	let mut v1001: bool;
	let mut v1176: R<2>;
	let mut v1179: R<2>;
	let mut v1180: R<2>;
	let mut v1181: R<2>;
	let mut v1182: bool;
	let mut v1205: R<2>;
	let mut v1006: R<2>;
	let mut v1007: R<2>;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: R<2>;
	let mut v1012: R<2>;
	let mut v1014: R<2>;
	let mut v1015: R<2>;
	let mut v1016: R<2>;
	let mut v1017: R<2>;
	let mut v1019: R<2>;
	let mut v1020: R<2>;
	let mut v1021: R<2>;
	let mut v1023: R<2>;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v1028: R<2>;
	let mut v1031: R<2>;
	let mut v1032: R<2>;
	let mut v1033: R<2>;
	let mut v1034: R<2>;
	let mut v1035: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1185: R<2>;
	let mut v1188: R<2>;
	let mut v1038: R<2>;
	let mut v1039: R<2>;
	let mut v1040: R<2>;
	let mut v1189: bool;
	let mut v1192: R<2>;
	let mut v1193: R<2>;
	let mut v1194: R<2>;
	let mut v1196: R<2>;
	let mut v1198: R<2>;
	let mut v1201: R<2>;
	'b5: {
		v23 = k;
		v31 = 0u32;
		v33 = 0i64;
		v50 = (l64(a0)[first(&v23)] as u64);
		v52 = eq64(a0, splat64(v50 as u64));
		v53 = bic_r(v23, v52);
		v54 = (l64(a1)[first(&v23)] as u64);
		v56 = eq64(a1, splat64(v54 as u64));
		v57 = bic_r(v23, v56);
		v58 = orr_r(v53, v57);
		v59 = any(&v58);
		if v59 {
			v61 = i89072545beaf9dcc(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v23, a0, a2);
			v63 = ceq_r(v61, splat(4294967295u32 as u32));
			v64 = and_r(v23, v63);
			v65 = bic_r(v23, v64);
			v66 = any(&v65);
			if v66 {
				v72 = add64(a0, splat64(176u64 as u64));
				v73 = lda_u32(v72, v65);
				v74 = i4de0fc0bb46e8532(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v65, a0, v73, a2, splat(0u32 as u32));
				v75 = lda_u32(v72, v65);
				v76 = i4de0fc0bb46e8532(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v65, a0, v75, a2, splat(1u32 as u32));
				v77 = lda_u32(v72, v65);
				v78 = i4de0fc0bb46e8532(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v65, a0, v77, a2, splat(2u32 as u32));
				v79 = idecee8c3ab393f02(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v65, a0, a1, v74, v76);
				v81 = lda_u32(add64(a1, splat64(412u64 as u64)), v65);
				v82 = cat_w(v81, R([vdupq_n_u32(0); 2]));
				v84 = lda_u32(add64(a1, splat64(408u64 as u64)), v65);
				v85 = cat_w(v84, R([vdupq_n_u32(0); 2]));
				v86 = id8cfaa0807c2d87b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v65, a0, v74, v76, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				(v89, v90, v91, v92, v93, v94, v95, v96, v97) = (v65, v86, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v98 = any(&v89);
						if v98 {
							v175 = cne_r(v90, splat(4294967295u32 as u32));
							v176 = and_r(v89, v175);
							v177 = any(&v176);
							if v177 {
								'b16: {
									v180 = add64(a0, splat64(180u64 as u64));
									v181 = lda_u32(v180, v176);
									v182 = i4de0fc0bb46e8532(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v176, a0, v181, v90, splat(2u32 as u32));
									v183 = bsl_w(v176, v182, v91);
									v184 = lda_u32(v180, v176);
									v185 = i4de0fc0bb46e8532(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v176, a0, v184, v90, splat(3u32 as u32));
									v186 = bsl_w(v176, v185, v92);
									v187 = bsl_r(v176, splat(if false { u32::MAX } else { 0 }), v93);
									v188 = lda_u32(v180, v176);
									v189 = i4de0fc0bb46e8532(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v176, a0, v188, v90, splat(4u32 as u32));
									v191 = ne64(v189, v82);
									v192 = and_r(v176, v191);
									v194 = bsl_r(v192, add_r(v94, splat(1u32 as u32)), v94);
									v195 = (a3 > 0u32);
									if v195 {
										v199 = bsl_r(v192, ceq_r(v194, splat(a3 as u32)), splat(if v195 { u32::MAX } else { 0 }));
										v202 = v199;
										break 'b16;
									} else {
										v202 = splat(if v195 { u32::MAX } else { 0 });
										break 'b16;
									}
								}
								v203 = v202;
								v204 = and_r(v192, v203);
								v205 = bsl_r(v204, v90, v95);
								v206 = bsl_r(v204, v96, v97);
								v208 = bsl_r(v176, add_r(v96, splat(1u32 as u32)), v96);
								v209 = bic_r(v176, v64);
								v210 = any(&v209);
								if v210 {
									v212 = id8cfaa0807c2d87b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v209, a0, v74, v76, v187, v183, v186);
									v213 = bsl_r(v209, v212, v90);
									(v89, v90, v91, v92, v93, v94, v95, v96, v97) = (v209, v213, v183, v186, v187, v194, v205, v208, v206);
									continue 'l6;
								} else {
									(v100, v101, v102, v103) = (v194, v206, v208, v205);
									break 'b11;
								}
							} else {
								(v100, v101, v102, v103) = (v94, v97, v96, v95);
								break 'b11;
							}
						} else {
							(v100, v101, v102, v103) = (v94, v97, v96, v95);
							break 'b11;
						}
					}
					'b18: {
						v104 = ceq_r(v79, R([vdupq_n_u32(0); 2]));
						v107 = and_r(v104, ceq_r(splat(a3 as u32), add_r(v100, splat(1u32 as u32))));
						v108 = ((-1i64 as i32) as i64);
						v109 = ia804c332a447342a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v65, a0, v74, v76, splat64(v108 as u64), splat64(v108 as u64));
						v112 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v112, v65, (lo::<2, 4>(v74)));
						v117 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v117, v65, (lo::<2, 4>(v76)));
						v122 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
						v123 = lo::<2, 4>(v78);
						sta_u32(v122, v65, v123);
						v127 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
						v128 = i3cab1a8df6d47acb(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v65, a0, v74);
						sta_u32(v127, v65, v128);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v65, v101);
						v136 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 2])));
						v137 = v79;
						v138 = bic_r(v65, v137);
						v139 = v107;
						v140 = bic_r(v138, v139);
						sta_u32(v136, v65, bsl_r(v138, bsl_r(v140, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
						v146 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
						v147 = bic_r(v65, v139);
						sta_u32(v146, v65, add_r(v102, bsl_r(v147, splat(0u32 as u32), splat(1u32 as u32))));
						v153 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v153, v65, splat(0u32 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v65, v109);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v65, a2);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v65, splat(a3 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v65, splat(0u32 as u32));
						v171 = and_r(v65, v139);
						v172 = any(&v171);
						if v172 {
							sta_u32(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v171, splat(7u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 2]))), v171, v123);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v171, v109);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v171, splat(511u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v171, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 2]))), v171, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 2]))), v171, splat(0u32 as u32));
							(v255, v256, v257, v258, v259) = (v171, splat(0u32 as u32), splat(0u32 as u32), v64, splat(0u32 as u32));
							'l17: loop {
								'b27: {
									v260 = any(&v255);
									if v260 {
										v269 = clt_r(v256, v109);
										v270 = and_r(v255, v269);
										v271 = any(&v270);
										if v271 {
											'b37: {
												v274 = ia892543eea329d76(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v270, a0, v74, v76, splat64(v108 as u64), splat64(v108 as u64), v256);
												v276 = ceq_r(v274, splat(4294967295u32 as u32));
												v277 = and_r(v270, v276);
												v278 = bsl_r(v277, splat(8u32 as u32), v257);
												v279 = orr_r(v258, v277);
												v280 = bic_r(v270, v279);
												v281 = any(&v280);
												if v281 {
													'b43: {
														v284 = cat_w(v274, R([vdupq_n_u32(0); 2]));
														v285 = fla(cx.fp as u64 + 13056, 8);
														v286 = i30c058ad0a6e5e7d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v280, a0, v74, v284, v285);
														v288 = add_r(splat(20u32 as u32), mul_r(splat(4u32 as u32), v256));
														v292 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v288)), R([vdupq_n_u32(0); 2])));
														sta_u32(v292, v280, splat(0u32 as u32));
														v295 = ceq_r(v286, splat(1u32 as u32));
														v296 = and_r(v280, v295);
														v297 = bic_r(v280, v295);
														v298 = any(&v296);
														if v298 {
															v307 = ld64n((cx.fp as u64 + 13056) as u64);
															v308 = i5b07400771ae4e35(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v296, a1, a4, v288, v307);
															v310 = cne_r(v308, splat(4294967295u32 as u32));
															v311 = and_r(v296, v310);
															v312 = bic_r(v296, v310);
															v313 = bsl_r(v311, splat(3u32 as u32), v286);
															v319 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v308, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v311);
															v320 = bsl_r(v311, v319, splat(0u32 as u32));
															v321 = any(&v312);
															if v321 {
																v342 = bsl_r(v312, orr_r(splat(65024u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v256.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v320);
																(v324, v325) = (v313, v342);
																break 'b43;
															} else {
																(v324, v325) = (v313, v320);
																break 'b43;
															}
														} else {
															(v324, v325) = (v286, splat(0u32 as u32));
															break 'b43;
														}
													}
													v327 = ceq_r(v324, splat(6u32 as u32));
													v328 = and_r(v297, v327);
													v329 = bic_r(v297, v327);
													v330 = bsl_r(v328, splat(6u32 as u32), v278);
													v331 = orr_r(v279, v328);
													v333 = ceq_r(v324, splat(0u32 as u32));
													v334 = and_r(v329, v333);
													v335 = bsl_r(v334, splat(8u32 as u32), v330);
													v336 = orr_r(v331, v334);
													v337 = bic_r(v280, v336);
													v338 = any(&v337);
													if v338 {
														v345 = ceq_r(v324, splat(4u32 as u32));
														v348 = orr_r(v345, ceq_r(v324, splat(5u32 as u32)));
														v349 = and_r(v337, v348);
														v352 = bsl_r(v349, orr_r(v259, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v256.0[r], vdupq_n_u32(31))))))), v259);
														sta_u32(v292, v337, v324);
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v288, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v337, v325);
														v364 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v288, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
														v365 = ld64n((cx.fp as u64 + 13056) as u64);
														sta_u32(v364, v337, (lo::<2, 4>(v365)));
														v372 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v288, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
														v373 = ld64n((cx.fp as u64 + 13056) as u64);
														sta_u32(v372, v337, (lo::<2, 4>(shr64(v373, (32u64 as u32) % 64))));
														(v301, v302, v303) = (v336, v335, v352);
														break 'b37;
													} else {
														(v301, v302, v303) = (v336, v335, v259);
														break 'b37;
													}
												} else {
													(v301, v302, v303) = (v279, v278, v259);
													break 'b37;
												}
											}
											v304 = bic_r(v270, v301);
											v305 = any(&v304);
											if v305 {
												v381 = bsl_r(v304, add_r(v256, splat(1u32 as u32)), v256);
												(v255, v256, v257, v258, v259) = (v304, v381, v302, v301, v303);
												continue 'l17;
											} else {
												(v262, v263, v264) = (v301, v303, v302);
												break 'b27;
											}
										} else {
											(v262, v263, v264) = (v258, v259, v257);
											break 'b27;
										}
									} else {
										(v262, v263, v264) = (v258, v259, v257);
										break 'b27;
									}
								}
								v265 = bic_r(v171, v262);
								v266 = any(&v265);
								if v266 {
									sta_u32(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 2]))), v265, v263);
									v391 = bsl_r(v265, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v109))), splat(12u32 as u32));
									v392 = bsl_r(v265, splat(1u32 as u32), splat(0u32 as u32));
									v393 = bsl_r(v265, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									(v246, v247, v248, v249, v250, v251) = (v262, v256, v264, v391, v393, v392);
									break 'b18;
								} else {
									(v246, v247, v248, v249, v250, v251) = (v262, v256, v264, splat(12u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
									break 'b18;
								}
							}
						} else {
							(v246, v247, v248, v249, v250, v251) = (v64, splat(v31 as u32), splat(0u32 as u32), splat(12u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
							break 'b18;
						}
					}
					v252 = bic_r(v65, v246);
					v253 = any(&v252);
					if v253 {
						(v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437) = (v252, splat(0u32 as u32), v247, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64(v33 as u64), splat64(v33 as u64), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), v248, v246, v249, splat(v31 as u32), splat64(v33 as u64), splat64(v33 as u64), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), v250, splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), v251, splat(v31 as u32));
						'l28: loop {
							'b40: {
								v438 = any(&v398);
								if v438 {
									v448 = clt_r(v399, v102);
									v449 = and_r(v398, v448);
									v450 = any(&v449);
									if v450 {
										'b54: {
											v453 = ceq_r(v399, splat(0u32 as u32));
											v455 = and_r(v453, cne_r(v103, splat(4294967295u32 as u32)));
											v456 = v455;
											v457 = and_r(v449, v456);
											v458 = bic_r(v449, v456);
											v459 = bsl_r(v457, v103, v400);
											v460 = any(&v458);
											if v460 {
												'b57: {
													v463 = id8cfaa0807c2d87b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v458, a0, v74, v76, v401, v402, v403);
													v464 = bsl_r(v458, v463, v459);
													v466 = ceq_r(v464, v103);
													v467 = and_r(v458, v466);
													v468 = any(&v467);
													if v468 {
														v523 = add64(a0, splat64(180u64 as u64));
														v524 = lda_u32(v523, v467);
														v525 = i4de0fc0bb46e8532(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v467, a0, v524, v464, splat(2u32 as u32));
														v526 = bsl_w(v467, v525, v402);
														v527 = lda_u32(v523, v467);
														v528 = i4de0fc0bb46e8532(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v467, a0, v527, v464, splat(3u32 as u32));
														v529 = bsl_w(v467, v528, v403);
														v530 = bsl_r(v467, splat(if false { u32::MAX } else { 0 }), v401);
														v531 = id8cfaa0807c2d87b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v467, a0, v74, v76, v530, v526, v529);
														v532 = bsl_r(v467, v531, v464);
														(v535, v536, v537, v538) = (v532, v526, v529, v530);
														break 'b57;
													} else {
														(v535, v536, v537, v538) = (v464, v402, v403, v401);
														break 'b57;
													}
												}
												v539 = add64(a0, splat64(180u64 as u64));
												v540 = lda_u32(v539, v458);
												v541 = i4de0fc0bb46e8532(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v458, a0, v540, v535, splat(2u32 as u32));
												v542 = bsl_w(v458, v541, v536);
												v543 = lda_u32(v539, v458);
												v544 = i4de0fc0bb46e8532(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v458, a0, v543, v535, splat(3u32 as u32));
												v545 = bsl_w(v458, v544, v537);
												v546 = bsl_r(v458, splat(if false { u32::MAX } else { 0 }), v538);
												(v471, v472, v473, v474) = (v535, v546, v542, v545);
												break 'b54;
											} else {
												(v471, v472, v473, v474) = (v459, v401, v402, v403);
												break 'b54;
											}
										}
										v475 = add64(a0, splat64(180u64 as u64));
										v476 = lda_u32(v475, v449);
										v477 = i4de0fc0bb46e8532(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v449, a0, v476, v471, splat(2u32 as u32));
										v478 = bsl_w(v449, v477, v404);
										v479 = fla(cx.fp as u64 + 13056, 8);
										v480 = lda_u32(v475, v449);
										v481 = i4de0fc0bb46e8532(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v449, a0, v480, v471, splat(3u32 as u32));
										v482 = bsl_w(v449, v481, v405);
										{ let i = words2(iota(0)); stj_u64(v449, v482, |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v484 = lda_u32(v475, v449);
										v485 = i4de0fc0bb46e8532(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v449, a0, v484, v471, splat(4u32 as u32));
										v486 = lda_u32(v475, v449);
										v487 = i4de0fc0bb46e8532(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v449, a0, v486, v471, splat(5u32 as u32));
										v488 = ld64n((cx.fp as u64 + 13056) as u64);
										v489 = ia804c332a447342a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v449, a0, v74, v76, v478, v488);
										v490 = ceq_r(v103, splat(4294967295u32 as u32));
										v492 = orr_r(v490, v453);
										v493 = and_r(v449, v492);
										v494 = bic_r(v449, v492);
										v495 = bsl_r(v493, v399, v406);
										v496 = sub_r(v399, splat(1u32 as u32));
										v498 = cgt_r(v399, v101);
										v499 = and_r(v494, v498);
										v500 = bic_r(v494, v498);
										v502 = bsl_r(v500, splat(0u32 as u32), bsl_r(v499, splat(1u32 as u32), v407));
										v504 = bsl_r(v494, add_r(v496, v502), v495);
										v505 = eq64(v485, v82);
										v507 = orr_r(v490, v505);
										v508 = and_r(v449, v507);
										v509 = bic_r(v449, v507);
										v510 = bsl_r(v508, splat(0u32 as u32), v408);
										v511 = and_r(v509, v456);
										v512 = bic_r(v509, v456);
										v513 = bsl_r(v511, splat(2u32 as u32), v409);
										v515 = clt_r(v504, v101);
										v516 = and_r(v512, v515);
										v517 = bic_r(v512, v515);
										v519 = bsl_r(v517, splat(3u32 as u32), bsl_r(v516, splat(4u32 as u32), v410));
										v520 = bsl_r(v512, v519, v513);
										v521 = bsl_r(v509, v520, v510);
										(v548, v549, v550, v551, v552, v553, v554) = (v449, splat(0u32 as u32), v411, v412, v413, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										'l58: loop {
											'b66: {
												v555 = any(&v548);
												if v555 {
													v566 = clt_r(v549, v489);
													v567 = and_r(v548, v566);
													v568 = any(&v567);
													if v568 {
														'b76: {
															v571 = ld64n((cx.fp as u64 + 13056) as u64);
															v572 = ia892543eea329d76(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v567, a0, v74, v76, v478, v571, v549);
															v574 = ceq_r(v572, splat(4294967295u32 as u32));
															v575 = and_r(v567, v574);
															v576 = bsl_r(v575, splat(8u32 as u32), v551);
															v577 = orr_r(v552, v575);
															v578 = bic_r(v567, v577);
															v579 = any(&v578);
															if v579 {
																v582 = cat_w(v572, R([vdupq_n_u32(0); 2]));
																v583 = fla(cx.fp as u64 + 15872, 8);
																v584 = i30c058ad0a6e5e7d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v578, a0, v74, v582, v583);
																v586 = ceq_r(v584, splat(0u32 as u32));
																v587 = and_r(v578, v586);
																v588 = bsl_r(v587, splat(8u32 as u32), v576);
																v589 = orr_r(v577, v587);
																v590 = bic_r(v578, v589);
																v591 = any(&v590);
																if v591 {
																	'b94: {
																		v601 = ceq_r(v584, splat(1u32 as u32));
																		v602 = v601;
																		v603 = and_r(v590, v602);
																		v604 = any(&v603);
																		if v604 {
																			v607 = ld64n((cx.fp as u64 + 15872) as u64);
																			v608 = i5b07400771ae4e35(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v603, a1, a4, v414, v607);
																			v610 = bsl_r(v603, ceq_r(v608, splat(4294967295u32 as u32)), v601);
																			v613 = v610;
																			break 'b94;
																		} else {
																			v613 = v601;
																			break 'b94;
																		}
																	}
																	v614 = v613;
																	v615 = and_r(v590, v614);
																	v616 = bsl_r(v615, splat(if true { u32::MAX } else { 0 }), v553);
																	v618 = ceq_r(v584, splat(6u32 as u32));
																	v619 = and_r(v590, v618);
																	v620 = bsl_r(v619, splat(if true { u32::MAX } else { 0 }), v554);
																	(v594, v595, v596, v597) = (v589, v588, v616, v620);
																	break 'b76;
																} else {
																	(v594, v595, v596, v597) = (v589, v588, v553, v554);
																	break 'b76;
																}
															} else {
																(v594, v595, v596, v597) = (v577, v576, v553, v554);
																break 'b76;
															}
														}
														v598 = bic_r(v567, v594);
														v599 = any(&v598);
														if v599 {
															v623 = bsl_r(v598, add_r(v549, splat(1u32 as u32)), v549);
															(v548, v549, v550, v551, v552, v553, v554) = (v598, v623, v572, v595, v594, v596, v597);
															continue 'l58;
														} else {
															(v557, v558, v559, v560, v561) = (v594, v595, v596, v597, v572);
															break 'b66;
														}
													} else {
														(v557, v558, v559, v560, v561) = (v552, v551, v553, v554, v550);
														break 'b66;
													}
												} else {
													(v557, v558, v559, v560, v561) = (v552, v551, v553, v554, v550);
													break 'b66;
												}
											}
											'b79: {
												v562 = bic_r(v449, v557);
												v563 = any(&v562);
												if v563 {
													'b87: {
														v626 = v505;
														v627 = and_r(v562, v626);
														v628 = bic_r(v562, v626);
														v629 = bsl_r(v627, splat(4294967295u32 as u32), v415);
														v630 = any(&v628);
														if v630 {
															v663 = i71158c144c92c19e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v628, a1, v487, v489);
															v664 = bsl_r(v628, v663, v629);
															v667 = v664;
															break 'b87;
														} else {
															v667 = v629;
															break 'b87;
														}
													}
													'b101: {
														v668 = any(&v627);
														if v668 {
															(v679, v680, v681, v682, v683) = (v627, splat(0u32 as u32), splat(4294967295u32 as u32), v416, v417);
															'l100: loop {
																'b113: {
																	v684 = any(&v679);
																	if v684 {
																		v705 = clt_r(v680, splat(6u32 as u32));
																		v708 = and_r(v705, ceq_r(v681, splat(4294967295u32 as u32)));
																		v709 = and_r(v679, v708);
																		v710 = any(&v709);
																		if v710 {
																			'b123: {
																				v717 = add64(a1, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(7u32 as u32), v680))), R([vdupq_n_u32(0); 2])));
																				v718 = lda_u32(v717, v709);
																				v720 = bsl_w(v709, cat_w(v718, R([vdupq_n_u32(0); 2])), v682);
																				v721 = ne64(v720, splat64((0i64 as i64) as u64));
																				v722 = v721;
																				v723 = and_r(v709, v722);
																				v724 = any(&v723);
																				if v724 {
																					v727 = lda_u32(v717, v723);
																					v729 = bsl_w(v723, cat_w(v727, R([vdupq_n_u32(0); 2])), v683);
																					v731 = bsl_r(v723, eq64(v729, v487), v721);
																					(v734, v735) = (v731, v729);
																					break 'b123;
																				} else {
																					(v734, v735) = (v721, v683);
																					break 'b123;
																				}
																			}
																			v736 = v734;
																			v737 = and_r(v709, v736);
																			v738 = bsl_r(v737, v680, v681);
																			v739 = bic_r(v709, v557);
																			v740 = any(&v739);
																			if v740 {
																				v743 = bsl_r(v739, add_r(v680, splat(1u32 as u32)), v680);
																				(v679, v680, v681, v682, v683) = (v739, v743, v738, v720, v735);
																				continue 'l100;
																			} else {
																				(v686, v687, v688) = (v738, v720, v735);
																				break 'b113;
																			}
																		} else {
																			(v686, v687, v688) = (v681, v682, v683);
																			break 'b113;
																		}
																	} else {
																		(v686, v687, v688) = (v681, v682, v683);
																		break 'b113;
																	}
																}
																v689 = bic_r(v627, v557);
																v691 = ceq_r(v686, splat(4294967295u32 as u32));
																v692 = and_r(v689, v691);
																v693 = bsl_r(v692, splat(7u32 as u32), v558);
																v694 = orr_r(v557, v692);
																v695 = bic_r(v689, v694);
																v697 = orr_r(v559, v560);
																v698 = and_r(v695, v697);
																v699 = bsl_r(v698, splat(5u32 as u32), v693);
																v700 = orr_r(v694, v698);
																v701 = bic_r(v695, v700);
																v702 = bsl_r(v701, splat(5u32 as u32), v561);
																v703 = bsl_r(v701, v686, v418);
																(v672, v673, v674, v675, v676, v677) = (v699, v700, v702, v703, v687, v688);
																break 'b101;
															}
														} else {
															(v672, v673, v674, v675, v676, v677) = (v558, v557, v561, v418, v416, v417);
															break 'b101;
														}
													}
													'b116: {
														if v630 {
															v747 = eq64(v485, v85);
															v748 = and_r(v628, v747);
															v749 = bic_r(v628, v747);
															v752 = and_r(ceq_r(v455, R([vdupq_n_u32(0); 2])), v559);
															v753 = and_r(v748, v752);
															v754 = bsl_r(v753, splat(4u32 as u32), v672);
															v755 = orr_r(v673, v753);
															v756 = bic_r(v748, v755);
															v757 = and_r(v756, v456);
															v758 = bic_r(v756, v456);
															v760 = bsl_r(v758, splat(4u32 as u32), bsl_r(v757, splat(1u32 as u32), v419));
															v761 = bsl_r(v756, v760, v674);
															v763 = ceq_r(v667, splat(4294967295u32 as u32));
															v764 = and_r(v756, v763);
															v765 = bic_r(v756, v763);
															v767 = bsl_r(v765, v667, bsl_r(v764, splat(255u32 as u32), v420));
															v768 = bsl_r(v756, v767, v675);
															v769 = bsl_r(v756, splat(1u32 as u32), splat(0u32 as u32));
															v770 = any(&v749);
															if v770 {
																'b126: {
																	v786 = and_r(v560, v104);
																	v789 = orr_r(v559, and_r(v786, ceq_r(v107, R([vdupq_n_u32(0); 2]))));
																	v790 = v789;
																	v791 = bic_r(v749, v790);
																	v792 = any(&v791);
																	if v792 {
																		'b133: {
																			v795 = v104;
																			v796 = and_r(v791, v795);
																			v797 = any(&v796);
																			if v797 {
																				'b137: {
																					v820 = eq64(v487, v78);
																					v821 = v820;
																					v822 = bic_r(v796, v821);
																					v823 = any(&v822);
																					if v823 {
																						v829 = i9eb85967a01e40c1(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v822, a0, v487);
																						v830 = bsl_r(v822, v829, v820);
																						v833 = v830;
																						break 'b137;
																					} else {
																						v833 = v820;
																						break 'b137;
																					}
																				}
																				v834 = bsl_r(v796, v833, v104);
																				v826 = v834;
																				break 'b133;
																			} else {
																				v826 = v104;
																				break 'b133;
																			}
																		}
																		v827 = bsl_r(v791, v826, v789);
																		v800 = v827;
																		break 'b126;
																	} else {
																		v800 = v789;
																		break 'b126;
																	}
																}
																v803 = orr_r(v455, and_r(v800, v421));
																v804 = and_r(v749, v803);
																v805 = bic_r(v749, v803);
																v806 = bsl_r(v804, splat(1u32 as u32), v422);
																v807 = v800;
																v808 = and_r(v805, v807);
																v809 = bic_r(v805, v807);
																v811 = bsl_r(v809, splat(3u32 as u32), bsl_r(v808, splat(2u32 as u32), v423));
																v812 = bsl_r(v805, v811, v806);
																v813 = bsl_r(v749, v812, v761);
																v814 = and_r(v749, v763);
																v815 = bic_r(v749, v763);
																v817 = bsl_r(v815, v667, bsl_r(v814, splat(255u32 as u32), v424));
																v818 = bsl_r(v749, v817, v768);
																(v773, v774, v775, v776, v777, v778, v779, v780, v781, v782) = (v755, v813, v818, v769, v754, v760, v767, v812, v811, v817);
																break 'b116;
															} else {
																(v773, v774, v775, v776, v777, v778, v779, v780, v781, v782) = (v755, v761, v768, v769, v754, v760, v767, v422, v423, v424);
																break 'b116;
															}
														} else {
															(v773, v774, v775, v776, v777, v778, v779, v780, v781, v782) = (v673, v674, v675, splat(0u32 as u32), v672, v419, v420, v422, v423, v424);
															break 'b116;
														}
													}
													v783 = bic_r(v562, v773);
													v784 = any(&v783);
													if v784 {
														'b136: {
															v836 = ceq_r(v774, splat(1u32 as u32));
															v839 = orr_r(v836, ceq_r(v774, splat(2u32 as u32)));
															v840 = and_r(v783, v839);
															v841 = any(&v840);
															if v841 {
																'b138: {
																	v845 = ceq_r(v667, splat(4294967295u32 as u32));
																	v846 = and_r(v840, v845);
																	v847 = bic_r(v840, v845);
																	v848 = bsl_r(v846, splat(4294967295u32 as u32), v425);
																	v849 = any(&v847);
																	if v849 {
																		v917 = ceq_r(v667, splat(2u32 as u32));
																		v918 = and_r(v847, v917);
																		v919 = bic_r(v847, v917);
																		v920 = bsl_r(v918, splat(3u32 as u32), v426);
																		v922 = ceq_r(v667, splat(3u32 as u32));
																		v923 = and_r(v919, v922);
																		v924 = bic_r(v919, v922);
																		v925 = bsl_r(v923, splat(2u32 as u32), v427);
																		v927 = ceq_r(v667, splat(6u32 as u32));
																		v928 = and_r(v924, v927);
																		v929 = bic_r(v924, v927);
																		v931 = bsl_r(v929, splat(1u32 as u32), bsl_r(v928, splat(4294967295u32 as u32), v428));
																		v932 = bsl_r(v924, v931, v925);
																		v933 = bsl_r(v919, v932, v920);
																		v934 = bsl_r(v847, v933, v848);
																		(v937, v938, v939, v940) = (v934, v933, v932, v931);
																		break 'b138;
																	} else {
																		(v937, v938, v939, v940) = (v848, v426, v427, v428);
																		break 'b138;
																	}
																}
																'b146: {
																	v942 = cne_r(v937, splat(4294967295u32 as u32));
																	v943 = and_r(v840, v942);
																	v944 = any(&v943);
																	if v944 {
																		'b150: {
																			v946 = ld64n((cx.fp as u64 + 13056) as u64);
																			v947 = ia892543eea329d76(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v943, a0, v74, v76, v478, v946, v937);
																			v948 = cne_r(v947, splat(4294967295u32 as u32));
																			v949 = v948;
																			v950 = and_r(v943, v949);
																			v951 = any(&v950);
																			if v951 {
																				v968 = cat_w(v947, R([vdupq_n_u32(0); 2]));
																				v969 = fla(cx.fp as u64 + 17664, 8);
																				v970 = i30c058ad0a6e5e7d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v950, a0, v74, v968, v969);
																				v972 = bsl_r(v950, ceq_r(v970, splat(1u32 as u32)), v948);
																				v975 = v972;
																				break 'b150;
																			} else {
																				v975 = v948;
																				break 'b150;
																			}
																		}
																		v976 = v975;
																		v977 = and_r(v943, v976);
																		v978 = any(&v977);
																		if v978 {
																			v980 = fla(cx.fp as u64 + 17664, 8);
																			v981 = ld64n((cx.fp as u64 + 17664) as u64);
																			v982 = i5b07400771ae4e35(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v977, a1, a4, v414, v981);
																			v984 = cne_r(v982, splat(4294967295u32 as u32));
																			v985 = and_r(v977, v984);
																			v986 = any(&v985);
																			if v986 {
																				'b171: {
																					v994 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v982, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v985);
																					v996 = and_r(R(core::array::from_fn(|r| vshlq_u32(v994.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v997 = bsl_r(v985, v996, v429);
																					v998 = clt_r(v997, splat(6u32 as u32));
																					v999 = v998;
																					v1000 = and_r(v985, v999);
																					v1001 = any(&v1000);
																					if v1001 {
																						v1006 = bsl_r(v1000, and_r(R(core::array::from_fn(|r| vshlq_u32(v994.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v430);
																						v1007 = bsl_r(v1000, v996, v431);
																						v1009 = ceq_r(v1007, splat(2u32 as u32));
																						v1010 = and_r(v1000, v1009);
																						v1011 = bic_r(v1000, v1009);
																						v1012 = bsl_r(v1010, splat(3u32 as u32), v432);
																						v1014 = ceq_r(v1007, splat(3u32 as u32));
																						v1015 = and_r(v1011, v1014);
																						v1016 = bic_r(v1011, v1014);
																						v1017 = bsl_r(v1015, splat(2u32 as u32), v433);
																						v1019 = ceq_r(v1007, splat(6u32 as u32));
																						v1020 = and_r(v1016, v1019);
																						v1021 = bic_r(v1016, v1019);
																						v1023 = bsl_r(v1021, splat(1u32 as u32), bsl_r(v1020, splat(4294967295u32 as u32), v434));
																						v1024 = bsl_r(v1016, v1023, v1017);
																						v1025 = bsl_r(v1011, v1024, v1012);
																						v1026 = bsl_r(v1000, v1025, v435);
																						v1028 = bsl_r(v1000, ceq_r(v1006, v1026), v998);
																						(v1031, v1032, v1033, v1034, v1035, v1036, v1037) = (v1028, v1006, v1007, v1025, v1024, v1023, v1026);
																						break 'b171;
																					} else {
																						(v1031, v1032, v1033, v1034, v1035, v1036, v1037) = (v998, v430, v431, v432, v433, v434, v435);
																						break 'b171;
																					}
																				}
																				v1038 = v1031;
																				v1039 = and_r(v985, v1038);
																				v1040 = bsl_r(v1039, v994, splat(4294967295u32 as u32));
																				(v954, v955, v956, v957, v958, v959, v960, v961) = (v1040, v997, v1032, v1033, v1034, v1035, v1036, v1037);
																				break 'b146;
																			} else {
																				(v954, v955, v956, v957, v958, v959, v960, v961) = (splat(4294967295u32 as u32), v429, v430, v431, v432, v433, v434, v435);
																				break 'b146;
																			}
																		} else {
																			(v954, v955, v956, v957, v958, v959, v960, v961) = (splat(4294967295u32 as u32), v429, v430, v431, v432, v433, v434, v435);
																			break 'b146;
																		}
																	} else {
																		(v954, v955, v956, v957, v958, v959, v960, v961) = (splat(4294967295u32 as u32), v429, v430, v431, v432, v433, v434, v435);
																		break 'b146;
																	}
																}
																'b157: {
																	v963 = cne_r(v954, splat(4294967295u32 as u32));
																	v964 = and_r(v840, v963);
																	v965 = bic_r(v840, v963);
																	v966 = any(&v964);
																	if v966 {
																		v1043 = bsl_r(v964, and_r(v954, splat(255u32 as u32)), splat(255u32 as u32));
																		v1046 = v1043;
																		break 'b157;
																	} else {
																		v1046 = splat(255u32 as u32);
																		break 'b157;
																	}
																}
																v1051 = orr_r(ceq_r(and_r(v79, ceq_r(v667, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v455);
																v1052 = and_r(v965, v1051);
																v1053 = bsl_r(v1052, v436, splat(4294967295u32 as u32));
																v1054 = bsl_r(v1052, v436, v1046);
																v1056 = bsl_r(v1052, add_r(v436, splat(1u32 as u32)), v436);
																(v852, v853, v854, v855, v856, v857, v858, v859, v860, v861, v862, v863, v864, v865) = (v1053, v1054, v937, v938, v939, v940, v955, v956, v957, v958, v959, v960, v961, v1056);
																break 'b136;
															} else {
																(v852, v853, v854, v855, v856, v857, v858, v859, v860, v861, v862, v863, v864, v865) = (splat(4294967295u32 as u32), splat(255u32 as u32), v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436);
																break 'b136;
															}
														}
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v414)), R([vdupq_n_u32(0); 2]))), v783, v774);
														v875 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v414, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
														sta_u32(v875, v783, (lo::<2, 4>(v487)));
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v414, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v783, v489);
														v888 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v414, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
														v890 = orr_r(v775, R(core::array::from_fn(|r| vshlq_u32(v521.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														sta_u32(v888, v783, orr_r(v890, R(core::array::from_fn(|r| vshlq_u32(v776.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
														v898 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v414, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
														sta_u32(v898, v783, (lo::<2, 4>(v478)));
														v905 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v414, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
														v906 = ld64n((cx.fp as u64 + 13056) as u64);
														sta_u32(v905, v783, (lo::<2, 4>(v906)));
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v414, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v783, v852);
														(v1058, v1059, v1060, v1061) = (v783, splat(0u32 as u32), v437, splat(0u32 as u32));
														'l139: loop {
															'b149: {
																v1062 = any(&v1058);
																if v1062 {
																	v1082 = clt_r(v1059, v489);
																	v1083 = and_r(v1058, v1082);
																	v1084 = any(&v1083);
																	if v1084 {
																		'b160: {
																			v1087 = ld64n((cx.fp as u64 + 13056) as u64);
																			v1088 = ia892543eea329d76(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1083, a0, v74, v76, v478, v1087, v1059);
																			v1089 = cat_w(v1088, R([vdupq_n_u32(0); 2]));
																			v1090 = fla(cx.fp as u64 + 17664, 8);
																			v1091 = i30c058ad0a6e5e7d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1083, a0, v74, v1089, v1090);
																			v1092 = add_r(v414, splat(8u32 as u32));
																			v1094 = add_r(v1092, mul_r(splat(4u32 as u32), v1059));
																			v1098 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1094)), R([vdupq_n_u32(0); 2])));
																			sta_u32(v1098, v1083, splat(0u32 as u32));
																			v1101 = ceq_r(v1091, splat(1u32 as u32));
																			v1102 = and_r(v1083, v1101);
																			v1103 = any(&v1102);
																			if v1103 {
																				v1106 = ld64n((cx.fp as u64 + 17664) as u64);
																				v1107 = i5b07400771ae4e35(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1102, a1, a4, v1094, v1106);
																				v1108 = cne_r(v1107, splat(4294967295u32 as u32));
																				v1111 = and_r(v1108, cge_r(v1107, v414));
																				v1112 = and_r(v1102, v1111);
																				v1113 = bic_r(v1102, v1111);
																				v1114 = bsl_r(v1112, splat(3u32 as u32), v1091);
																				v1119 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1107, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
																				v1120 = lda_u32(v1119, v1112);
																				v1121 = bsl_r(v1112, v1120, splat(0u32 as u32));
																				v1122 = any(&v1113);
																				if v1122 {
																					v1166 = v1108;
																					v1167 = and_r(v1113, v1166);
																					v1168 = bic_r(v1113, v1166);
																					v1169 = bsl_r(v1167, splat(2u32 as u32), v1114);
																					v1170 = lda_u32(v1119, v1167);
																					v1171 = bsl_r(v1167, v1170, v1121);
																					v1172 = any(&v1168);
																					if v1172 {
																						'b172: {
																							v1176 = and_r(v79, cne_r(v667, splat(4294967295u32 as u32)));
																							v1179 = and_r(v1176, ceq_r(v1059, splat(0u32 as u32)));
																							v1180 = and_r(v1168, v1179);
																							v1181 = bic_r(v1168, v1179);
																							v1182 = any(&v1180);
																							if v1182 {
																								v1185 = bsl_r(v1180, splat(65535u32 as u32), v1171);
																								v1188 = v1185;
																								break 'b172;
																							} else {
																								v1188 = v1171;
																								break 'b172;
																							}
																						}
																						v1189 = any(&v1181);
																						if v1189 {
																							v1192 = ceq_r(v667, splat(4294967295u32 as u32));
																							v1193 = and_r(v1181, v1192);
																							v1194 = bic_r(v1181, v1192);
																							v1196 = bsl_r(v1194, v667, bsl_r(v1193, splat(254u32 as u32), v1060));
																							v1198 = orr_r(v853, R(core::array::from_fn(|r| vshlq_u32(v1196.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1201 = bsl_r(v1181, orr_r(v1198, R(core::array::from_fn(|r| vshlq_u32(v1059.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v1188);
																							(v1125, v1126, v1127) = (v1169, v1201, v1196);
																							break 'b160;
																						} else {
																							(v1125, v1126, v1127) = (v1169, v1188, v1060);
																							break 'b160;
																						}
																					} else {
																						(v1125, v1126, v1127) = (v1169, v1171, v1060);
																						break 'b160;
																					}
																				} else {
																					(v1125, v1126, v1127) = (v1114, v1121, v1060);
																					break 'b160;
																				}
																			} else {
																				(v1125, v1126, v1127) = (v1091, splat(0u32 as u32), v1060);
																				break 'b160;
																			}
																		}
																		v1128 = ceq_r(v1125, splat(2u32 as u32));
																		v1130 = orr_r(v1128, ceq_r(v1125, splat(4u32 as u32)));
																		v1133 = orr_r(v1130, ceq_r(v1125, splat(5u32 as u32)));
																		v1134 = and_r(v1083, v1133);
																		v1137 = bsl_r(v1134, orr_r(v1061, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1059.0[r], vdupq_n_u32(31))))))), v1061);
																		sta_u32(v1098, v1083, v1125);
																		sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1094, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1083, v1126);
																		v1149 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1094, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																		v1150 = ld64n((cx.fp as u64 + 17664) as u64);
																		sta_u32(v1149, v1083, (lo::<2, 4>(v1150)));
																		v1157 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1094, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																		v1158 = ld64n((cx.fp as u64 + 17664) as u64);
																		sta_u32(v1157, v1083, (lo::<2, 4>(shr64(v1158, (32u64 as u32) % 64))));
																		v1163 = bic_r(v1083, v773);
																		v1164 = any(&v1163);
																		if v1164 {
																			v1205 = bsl_r(v1163, add_r(v1059, splat(1u32 as u32)), v1059);
																			(v1058, v1059, v1060, v1061) = (v1163, v1205, v1127, v1137);
																			continue 'l139;
																		} else {
																			(v1064, v1065) = (v1137, v1127);
																			break 'b149;
																		}
																	} else {
																		(v1064, v1065) = (v1061, v1060);
																		break 'b149;
																	}
																} else {
																	(v1064, v1065) = (v1061, v1060);
																	break 'b149;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v414, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v783, v1064);
															v1075 = bsl_r(v783, add_r(v414, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v489))), v414);
															v1077 = ne64(v485, v82);
															v1078 = and_r(v783, v1077);
															v1079 = bsl_r(v1078, splat(if false { u32::MAX } else { 0 }), v421);
															(v633, v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659) = (v773, v774, v777, v1075, v667, v676, v677, v775, v778, v779, v1079, v780, v781, v782, v854, v855, v856, v857, v858, v859, v860, v861, v862, v863, v864, v865, v1065);
															break 'b79;
														}
													} else {
														(v633, v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659) = (v773, v774, v777, v414, v667, v676, v677, v775, v778, v779, v421, v780, v781, v782, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437);
														break 'b79;
													}
												} else {
													(v633, v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659) = (v557, v561, v558, v414, v415, v416, v417, v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437);
													break 'b79;
												}
											}
											v660 = bic_r(v449, v633);
											v661 = any(&v660);
											if v661 {
												v1209 = bsl_r(v660, add_r(v399, splat(1u32 as u32)), v399);
												(v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437) = (v660, v1209, v471, v472, v473, v474, v478, v482, v504, v502, v521, v520, v519, v634, v635, v633, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659);
												continue 'l28;
											} else {
												(v440, v441, v442, v443) = (v633, v636, v658, v635);
												break 'b40;
											}
										}
									} else {
										(v440, v441, v442, v443) = (v413, v414, v436, v412);
										break 'b40;
									}
								} else {
									(v440, v441, v442, v443) = (v413, v414, v436, v412);
									break 'b40;
								}
							}
							v444 = bic_r(v252, v440);
							v445 = any(&v444);
							if v445 {
								'b59: {
									v1212 = and_r(v444, v139);
									v1213 = any(&v1212);
									if v1213 {
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v441)), R([vdupq_n_u32(0); 2]))), v1212, splat(8u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1212, v123);
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1212, splat(0u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1212, splat(255u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1212, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1212, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1212, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1212, splat(0u32 as u32));
										sta_u32(v153, v1212, v442);
										v1264 = bsl_r(v1212, splat(0u32 as u32), v443);
										v1265 = orr_r(v440, v1212);
										(v1268, v1269) = (v1265, v1264);
										break 'b59;
									} else {
										(v1268, v1269) = (v440, v443);
										break 'b59;
									}
								}
								v1270 = bic_r(v444, v1268);
								v1271 = any(&v1270);
								if v1271 {
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v441)), R([vdupq_n_u32(0); 2]))), v1270, splat(6u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1270, v123);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1270, v109);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1270, splat(255u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1270, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1270, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1270, splat(4294967295u32 as u32));
									(v1316, v1317, v1318, v1319, v1320) = (v1270, splat(0u32 as u32), v1269, v1268, splat(0u32 as u32));
									'l67: loop {
										'b82: {
											v1321 = any(&v1316);
											if v1321 {
												v1330 = clt_r(v1317, v109);
												v1331 = and_r(v1316, v1330);
												v1332 = any(&v1331);
												if v1332 {
													'b99: {
														v1335 = ia892543eea329d76(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1331, a0, v74, v76, splat64(v108 as u64), splat64(v108 as u64), v1317);
														v1337 = ceq_r(v1335, splat(4294967295u32 as u32));
														v1338 = and_r(v1331, v1337);
														v1339 = bsl_r(v1338, splat(8u32 as u32), v1318);
														v1340 = orr_r(v1319, v1338);
														v1341 = bic_r(v1331, v1340);
														v1342 = any(&v1341);
														if v1342 {
															'b102: {
																v1345 = cat_w(v1335, R([vdupq_n_u32(0); 2]));
																v1346 = fla(cx.fp as u64 + 13056, 8);
																v1347 = i30c058ad0a6e5e7d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1341, a0, v74, v1345, v1346);
																v1348 = add_r(v441, splat(8u32 as u32));
																v1350 = add_r(v1348, mul_r(splat(4u32 as u32), v1317));
																v1352 = ceq_r(v1347, splat(1u32 as u32));
																v1353 = and_r(v1341, v1352);
																v1354 = bic_r(v1341, v1352);
																v1355 = any(&v1353);
																if v1355 {
																	v1364 = ld64n((cx.fp as u64 + 13056) as u64);
																	v1365 = i5b07400771ae4e35(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1353, a1, a4, v441, v1364);
																	v1367 = ceq_r(v1365, splat(4294967295u32 as u32));
																	v1368 = and_r(v1353, v1367);
																	v1369 = bsl_r(v1368, splat(6u32 as u32), v1339);
																	v1370 = orr_r(v1340, v1368);
																	v1371 = bic_r(v1353, v1370);
																	v1372 = bsl_r(v1371, splat(2u32 as u32), v1347);
																	v1378 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1365, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1371);
																	v1379 = bsl_r(v1371, v1378, splat(0u32 as u32));
																	(v1382, v1383, v1384, v1385) = (v1372, v1369, v1370, v1379);
																	break 'b102;
																} else {
																	(v1382, v1383, v1384, v1385) = (v1347, v1339, v1340, splat(0u32 as u32));
																	break 'b102;
																}
															}
															v1387 = ceq_r(v1382, splat(6u32 as u32));
															v1388 = and_r(v1354, v1387);
															v1389 = bic_r(v1354, v1387);
															v1390 = bsl_r(v1388, splat(6u32 as u32), v1383);
															v1391 = orr_r(v1384, v1388);
															v1393 = ceq_r(v1382, splat(0u32 as u32));
															v1394 = and_r(v1389, v1393);
															v1395 = bsl_r(v1394, splat(8u32 as u32), v1390);
															v1396 = orr_r(v1391, v1394);
															v1397 = bic_r(v1341, v1396);
															v1398 = any(&v1397);
															if v1398 {
																v1402 = bsl_r(v1397, orr_r(v1320, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1317.0[r], vdupq_n_u32(31))))))), v1320);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1350)), R([vdupq_n_u32(0); 2]))), v1397, v1382);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1350, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1397, v1385);
																v1418 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1350, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1419 = ld64n((cx.fp as u64 + 13056) as u64);
																sta_u32(v1418, v1397, (lo::<2, 4>(v1419)));
																v1426 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1350, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1427 = ld64n((cx.fp as u64 + 13056) as u64);
																sta_u32(v1426, v1397, (lo::<2, 4>(shr64(v1427, (32u64 as u32) % 64))));
																(v1358, v1359, v1360) = (v1396, v1395, v1402);
																break 'b99;
															} else {
																(v1358, v1359, v1360) = (v1396, v1395, v1320);
																break 'b99;
															}
														} else {
															(v1358, v1359, v1360) = (v1340, v1339, v1320);
															break 'b99;
														}
													}
													v1361 = bic_r(v1331, v1358);
													v1362 = any(&v1361);
													if v1362 {
														v1435 = bsl_r(v1361, add_r(v1317, splat(1u32 as u32)), v1317);
														(v1316, v1317, v1318, v1319, v1320) = (v1361, v1435, v1359, v1358, v1360);
														continue 'l67;
													} else {
														(v1323, v1324, v1325) = (v1358, v1360, v1359);
														break 'b82;
													}
												} else {
													(v1323, v1324, v1325) = (v1319, v1320, v1318);
													break 'b82;
												}
											} else {
												(v1323, v1324, v1325) = (v1319, v1320, v1318);
												break 'b82;
											}
										}
										v1326 = bic_r(v1270, v1323);
										v1327 = any(&v1326);
										if v1327 {
											sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1326, v1324);
											sta_u32(v153, v1326, v442);
											v1445 = bsl_r(v1326, splat(0u32 as u32), v1325);
											v70 = v1445;
											break 'b5;
										} else {
											v70 = v1325;
											break 'b5;
										}
									}
								} else {
									v70 = v1269;
									break 'b5;
								}
							} else {
								v70 = v443;
								break 'b5;
							}
						}
					} else {
						v70 = v248;
						break 'b5;
					}
				}
			} else {
				v70 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v68 = i01268663883463db(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v23, v50, v54, a2, a3, a4);
			v70 = v68;
			break 'b5;
		}
	}
	return v70;
}

/// `order_seal_items_n`, called.
pub(super) unsafe fn i6ac362ee7d65908a(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v39: u32;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	'b5: {
		v0 = k;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a3)[first(&v0)] as u64);
		v16 = eq64(a3, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = fla(cx.fp as u64 + 7424, 144);
				v22 = fla(cx.fp as u64 + 12032, 144);
				v23 = any(&v13);
				if v23 {
					i2dda656729cd5355(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
					v30 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
					break 'b6;
				} else {
					i1d7af85dd9a50f7e(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v10, a1, a2);
					v34 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 7424), iota(0), 144), at((cx.fp as u64 + 12032), iota(0), 144), &v0, 144);
			v39 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v40 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, splat(v39 as u32));
			v41 = fla(cx.fp as u64 + 7560, 144);
			v42 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 2]));
			v43 = v42;
			v44 = bic_r(v0, v43);
			v45 = bsl_r(v44, splat(1u32 as u32), splat(0u32 as u32));
			v27 = v45;
			break 'b5;
		} else {
			v25 = i5541d2845be5e1ff(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, v14, a4, a5);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `merge_place_items`'s chunk of every lane.
pub(super) unsafe fn i6acca77d0f83756a(cx: Cx) {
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
	i82d5755e7447a379(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_label_remove`, called.
pub(super) unsafe fn i6ae04b051136b954(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v4: R<2>;
	let mut v15: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: u64;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: u64;
	let mut v69: u64;
	v4 = k;
	v15 = ge64s(a1, splat64((0i64 as i64) as u64));
	v20 = ceq_r(and_r(v15, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 2]));
	v21 = and_r(v4, v20);
	v22 = bic_r(v4, v21);
	v23 = any(&v22);
	if v23 {
		v25 = i25043b7f8aa4ed06(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v22, a0, a1);
		v26 = a0.wrapping_add(18768u64);
		v29 = add64(splat64(v26 as u64), mul64(cat_w(v25, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
		v30 = add64(v29, splat64(8u64 as u64));
		v31 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v22, v25), 16);
		v32 = v31;
		v34 = lt64(splat64(a2 as u64), v32);
		v35 = bic_r(v22, v34);
		v37 = bsl_w(v22, bsl_w(v35, v32, splat64(a2 as u64)), splat64(a2 as u64));
		v39 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v22, v25), 16);
		v40 = ne64(v39, a1);
		v43 = orr_r(v40, eq64(v37, splat64(0u64 as u64)));
		v44 = and_r(v22, v43);
		v45 = orr_r(v21, v44);
		v46 = bic_r(v22, v45);
		v47 = any(&v46);
		if v47 {
			v50 = a0.wrapping_add(64u64);
			v52 = mul64(mul64(splat64(2u64 as u64), v32), v37);
			v54 = sub64(v52, mul64(v37, v37));
			v55 = (((v50 as u64)) as *const u64).read_unaligned();
			(((v50 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v55 as u64), v54))[last(&v46)] as u64));
			v58 = v37;
			v59 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v46, v25), 16);
			{ let i = words2(v25); stj_u64(v46, sub64(v59, v58), |j| ((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v63 = eq64(v32, v37);
			v64 = and_r(v46, v63);
			v65 = any(&v64);
			if v65 {
				v68 = a0.wrapping_add(72u64);
				v69 = (((v68 as u64)) as *const u64).read_unaligned();
				(((v68 as u64)) as *mut u64).write_unaligned(v69.wrapping_add(1u64));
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
}

/// `k0_index_one`, called.
pub(super) unsafe fn i6b18ad3718785173(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v5: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: u64;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: R<2>;
	'b3: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v5 = 0u32;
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
	v23 = (((v11 as u64)) as *const u64).read_unaligned();
	v25 = ((v23 as u32)).wrapping_add(32u32);
	v26 = (cx.fp as u64 + 1024);
	core::ptr::write_bytes((v26 as u64) as *mut u8, 0, 16);
	(((v26 as u64)) as *mut u32).write_unaligned(0u32);
	v29 = (cx.fp as u64 + 1028);
	(((v29 as u64)) as *mut u32).write_unaligned(0u32);
	v31 = (cx.fp as u64 + 1032);
	(((v31 as u64)) as *mut u32).write_unaligned(0u32);
	v33 = (cx.fp as u64 + 1036);
	(((v33 as u64)) as *mut u32).write_unaligned(0u32);
	v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a1), 1);
	v38 = i9f249a47b5000a1b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v37, 0u32, v26);
	v39 = v22.wrapping_sub(1u32);
	v40 = and_r(v38, splat(v39 as u32));
	(v42, v43, v44, v45) = (v1, v40, splat(v5 as u32), v4);
	'l4: loop {
		v47 = a0.wrapping_add(((v25 as u64)));
		v48 = mul_r(splat(4u32 as u32), v43);
		v51 = { let a = at(0u64.wrapping_add((v47 as u64)), v48, 1); let xs = words2(splat(0u32 as u32)); let ys = words2(a1); let b = bits(&v42); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
		v52 = bsl_r(v42, v51, v44);
		v54 = ceq_r(v52, splat(0u32 as u32));
		v55 = and_r(v42, v54);
		v56 = orr_r(v45, v55);
		v57 = bic_r(v42, v56);
		v58 = any(&v57);
		if v58 {
			v62 = bsl_r(v57, and_r(add_r(v43, splat(1u32 as u32)), splat(v39 as u32)), v43);
			if v58 {
				(v42, v43, v44, v45) = (v57, v62, v52, v56);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `intern_hash_inner`, called.
pub(super) unsafe fn i6b4c78ad722c7321(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v47: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v68: u32;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v82: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v92: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: R<4>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v153: u64;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v161: R<4>;
	let mut v165: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	v7 = k;
	v47 = (l64(a3)[first(&v7)] as u64);
	v49 = eq64(a3, splat64(v47 as u64));
	v50 = bic_r(v7, v49);
	v51 = any(&v50);
	if v51 {
		v53 = (cx.fp as u64 + 7936);
		v54 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v56 = (cx.fp as u64 + 53760);
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		v59 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a5, a3, a27);
		v61 = ceq_r(v59, splat(4294967295u32 as u32));
		v62 = and_r(v7, v61);
		v63 = bic_r(v7, v62);
		v64 = any(&v63);
		if v64 {
			'b7: {
				v68 = (words2(v59)[first(&v63)] as u32);
				v69 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v63, a5, a3, v68);
				v71 = lda_u32(add64(a3, splat64(12u64 as u64)), v63);
				v76 = bsl_w(v63, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v59, v71), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v78 = lda_u32(add64(a3, splat64(16u64 as u64)), v63);
				v82 = bsl_w(v63, add64(splat64(a2 as u64), cat_w(mul_r(v59, v78), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v88 = mul64(cat_w(mul_r(v59, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v90 = bsl_w(v63, add64(splat64(a4 as u64), v88), splat64(a4 as u64));
				v92 = bsl_w(v63, add64(splat64(a5 as u64), v88), splat64(a5 as u64));
				v95 = add_r(mul_r(sub_r(splat(a27 as u32), v69), splat(8u32 as u32)), a28);
				v96 = lda_u32(a3, v63);
				v101 = lda_u32(add64(v90, mul64(cat_w(add_r(splat(0u32 as u32), v96), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v63);
				v102 = cge_r(v95, v101);
				v103 = v102;
				v104 = bic_r(v63, v103);
				v105 = any(&v104);
				if v105 {
					v109 = lda_u32(add64(v92, splat64(360u64 as u64)), v104);
					v110 = cne_r(v109, splat(0u32 as u32));
					v111 = v110;
					v112 = bic_r(v104, v111);
					v114 = lda_u32(add64(v92, splat64(364u64 as u64)), v112);
					v117 = bsl_r(v104, orr_r(v110, cne_r(v114, splat(0u32 as u32))), v102);
					v120 = v117;
					break 'b7;
				} else {
					v120 = v102;
					break 'b7;
				}
			}
			v121 = v120;
			v122 = and_r(v63, v121);
			v123 = orr_r(v62, v122);
			v124 = bic_r(v63, v123);
			v125 = any(&v124);
			if v125 {
				'b12: {
					v127 = fla(cx.fp as u64 + 19968, 168);
					v128 = fla(cx.fp as u64 + 25344, 168);
					v129 = (l64(v76)[first(&v124)] as u64);
					v130 = (l64(v82)[first(&v124)] as u64);
					ieecbcc9ed7325a44(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v124, v53, v129, v130);
					v132 = fla(cx.fp as u64 + 49664, 168);
					cpy(at((cx.fp as u64 + 25344), iota(0), 168), at((cx.fp as u64 + 49664), iota(0), 168), &v124, 168);
					cpy(at((cx.fp as u64 + 19968), iota(0), 168), at((cx.fp as u64 + 25344), iota(0), 168), &v124, 168);
					v135 = fla(cx.fp as u64 + 30720, 16);
					v137 = lda_u32(add64(v76, splat64(8u64 as u64)), v124);
					v138 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v124, v53, v137);
					v139 = fla(cx.fp as u64 + 37120, 16);
					zro(at((cx.fp as u64 + 37120), iota(0), 16), &v124, 16);
					{ let i = words2(iota(0)); stj_u64(v124, v138, |j| (((cx.fp as u64 + 37120)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v142 = fla(cx.fp as u64 + 37128, 16);
					v144 = lda_u32(add64(v138, splat64(40u64 as u64)), v124);
					{ let i = words2(iota(0)); stj_u32(v124, v144, |j| (((cx.fp as u64 + 37128)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v146 = fla(cx.fp as u64 + 37888, 16);
					cpy(at((cx.fp as u64 + 37888), iota(0), 16), at((cx.fp as u64 + 37120), iota(0), 16), &v124, 16);
					v148 = fla(cx.fp as u64 + 31232, 16);
					cpy(at((cx.fp as u64 + 31232), iota(0), 16), at((cx.fp as u64 + 37888), iota(0), 16), &v124, 16);
					cpy(at((cx.fp as u64 + 30720), iota(0), 16), at((cx.fp as u64 + 31232), iota(0), 16), &v124, 16);
					v151 = fla(cx.fp as u64 + 31744, 56);
					v152 = fla(cx.fp as u64 + 33536, 56);
					v153 = (l64(v127)[first(&v124)] as u64);
					v155 = eq64(v127, splat64(v153 as u64));
					v156 = bic_r(v124, v155);
					v157 = any(&v156);
					if v157 {
						i5016541abee48bfb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v124, v127, v95);
						v161 = fla(cx.fp as u64 + 40448, 56);
						cpy(at((cx.fp as u64 + 33536), iota(0), 56), at((cx.fp as u64 + 40448), iota(0), 56), &v124, 56);
						break 'b12;
					} else {
						icbdbeef7269320f5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v124, v153, v95);
						v165 = fla(cx.fp as u64 + 40448, 56);
						cpy(at((cx.fp as u64 + 33536), iota(0), 56), at((cx.fp as u64 + 40448), iota(0), 56), &v124, 56);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 31744), iota(0), 56), at((cx.fp as u64 + 33536), iota(0), 56), &v124, 56);
					v169 = fla(cx.fp as u64 + 31792, 56);
					v170 = cne_r(ld_u8(((cx.fp as u64 + 31792)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v171 = v170;
					v172 = and_r(v124, v171);
					v173 = any(&v172);
					if v173 {
						v175 = i01d1f1404b4bc64b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v172, v151);
						v176 = ie676b62ca936b2bb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v172, v135, v151, v175);
						v177 = bsl_r(v172, v176, splat(0u32 as u32));
						v179 = ceq_r(v177, splat(4294967295u32 as u32));
						v180 = and_r(v172, v179);
						v181 = fla(cx.fp as u64 + 31793, 56);
						v182 = cne_r(ld_u8(((cx.fp as u64 + 31793)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
						v183 = v182;
						v184 = bic_r(v180, v183);
						v186 = bsl_r(v180, bsl_r(v184, splat(4294967294u32 as u32), splat(4294967295u32 as u32)), v177);
						v189 = v186;
						break 'b15;
					} else {
						v189 = splat(0u32 as u32);
						break 'b15;
					}
				}
				'b18: {
					v190 = fla(cx.fp as u64 + 31794, 56);
					v191 = cne_r(ld_u8(((cx.fp as u64 + 31794)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v192 = v191;
					v193 = and_r(v124, v192);
					v194 = any(&v193);
					if v194 {
						v196 = add64(v151, splat64(24u64 as u64));
						v197 = i01d1f1404b4bc64b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v193, v196);
						v198 = ie676b62ca936b2bb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v193, v135, v196, v197);
						v199 = bsl_r(v193, v198, splat(0u32 as u32));
						v201 = ceq_r(v199, splat(4294967295u32 as u32));
						v202 = and_r(v193, v201);
						v203 = bsl_r(v202, splat(4294967295u32 as u32), v199);
						v206 = v203;
						break 'b18;
					} else {
						v206 = splat(0u32 as u32);
						break 'b18;
					}
				}
				v208 = lda_u32(add64(v76, splat64(12u64 as u64)), v124);
				v209 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v124, v53, v208);
				v211 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v95));
				v212 = cat_w(v211, R([vdupq_n_u32(0); 2]));
				sta_u32(add64(v209, cat_w(v211, R([vdupq_n_u32(0); 2]))), v124, v189);
				sta_u32(add64(v209, add64(v212, splat64(4u64 as u64))), v124, v206);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i0129aac839f59b59(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v47, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `clif_rel_key_mix`, called.
pub(super) unsafe fn i6b50cbce2504a01b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>) -> R<4> {
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	v8 = eor_r(a2, a3);
	v9 = lo::<2, 4>(v8);
	v11 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v14 = orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v15 = R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v17 = orr_r(v15, R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v27 = eor_r(v23, R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v29 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v31 = eor_r(v27, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v32);
}

/// `consolidate_sort_items`'s chunk of every lane.
pub(super) unsafe fn i6b60836525d478d1(cx: Cx) {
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
	ida53871ff595c98f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_negates_own`, called.
pub(super) unsafe fn i6b8c6bbf330ee88f(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v18: bool;
	let mut v22: u64;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: R<2>;
	let mut v47: u32;
	let mut v48: bool;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v54: u32;
	let mut v58: u32;
	let mut v65: R<2>;
	let mut v88: u32;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: u32;
	let mut v97: bool;
	let mut v81: bool;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v70: bool;
	let mut v71: R<2>;
	let mut v102: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v18 = false;
		v22 = a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(a3)) as u64)));
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(((v28.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v33 = (((v22 as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v33)) as u64))) as u64)) as *const u32).read_unaligned();
		v39 = v38.wrapping_add(48u32);
		v43 = (((a0.wrapping_add(((v38.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v43)) {
			(v46, v47, v48, v49, v50) = (v3, v39, v18, v8, 0u32);
			'l3: loop {
				'b12: {
					'b9: {
						v54 = (((base_on(&v46, (a0.wrapping_add(((v47.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						v58 = (((base_on(&v46, (a0.wrapping_add(((v47.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						if ((((v58.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
							if ((((v58 & 255u32)) == 255u32)) {
								'b13: {
									if ((v54 == v32)) {
										break 'b13;
									} else {
										v81 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v46, a0, a1, a2, v54, v32);
										if v81 {
											break 'b13;
										} else {
											break 'b9;
										}
									}
								}
								v70 = if any(&v46) { true } else { v48 };
								v71 = orr_r(v49, v46);
								(v95, v96, v97) = (v71, v47, v70);
								break 'b12;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v88 = (((base_on(&v46, (a0.wrapping_add(((v47.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v93 = if any(&v46) { v47.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v88)))) } else { v47 };
					(v95, v96, v97) = (v49, v93, v48);
					break 'b12;
				}
				v98 = bic_r(v46, v95);
				v99 = any(&v98);
				if v99 {
					v102 = if any(&v98) { v50.wrapping_add(1u32) } else { v50 };
					if v99 {
						if ((v102 < v43)) {
							(v46, v47, v48, v49, v50) = (v98, v96, v97, v95, v102);
							continue 'l3;
						} else {
							(v63, v64) = (v95, v97);
							break 'b4;
						}
					} else {
						(v63, v64) = (v95, v97);
						break 'b4;
					}
				} else {
					(v63, v64) = (v95, v97);
					break 'b4;
				}
			}
		} else {
			(v63, v64) = (v8, v18);
			break 'b4;
		}
	}
	v65 = bic_r(v3, v63);
	return (if any(&v65) { false } else { v64 });
}

/// `wave_filter_count_items_inner`, called.
pub(super) unsafe fn i6bcbff0181961b05(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v37: u32;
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
	let mut v154: R<2>;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v177: R<2>;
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
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
									v154 = mul_r(v85, v153);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(v154, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v158 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v137, 176);
									v161 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v137, v154), 4);
									v162 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v137, v158, v161);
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
							v171 = (words2(v169)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v170, a3, v171);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ibdb6c0ea936ca90e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

