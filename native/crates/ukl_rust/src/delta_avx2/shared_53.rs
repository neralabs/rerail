//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `phase_encplan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0db1cb261a3d778(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v47: i64;
	let mut v48: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v76: bool;
	let mut v78: u32;
	let mut v88: u32;
	let mut v81: u64;
	let mut v82: u32;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v96: u32;
	let mut v102: bool;
	let mut v120: u32;
	let mut v123: i64;
	let mut v126: i32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v136: i64;
	let mut v139: i32;
	let mut v143: u32;
	let mut v144: u32;
	let mut v146: i64;
	let mut v149: i32;
	let mut v153: u32;
	let mut v104: u32;
	let mut v156: u32;
	let mut v157: R<1>;
	let mut v239: R<1>;
	let mut v240: u32;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v268: R<1>;
	let mut v160: u32;
	let mut v163: i64;
	let mut v166: i32;
	let mut v170: u32;
	let mut v265: u32;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v112: u32;
	let mut v175: u32;
	let mut v176: R<1>;
	let mut v210: R<1>;
	let mut v300: u32;
	let mut v301: u64;
	let mut v302: u64;
	let mut v304: u64;
	let mut v305: u32;
	let mut v306: u64;
	let mut v307: u32;
	let mut v313: u32;
	let mut v314: R<1>;
	let mut v315: u32;
	let mut v316: u64;
	let mut v318: u64;
	let mut v320: u32;
	let mut v322: u32;
	let mut v323: u32;
	let mut v329: u32;
	let mut v330: R<1>;
	let mut v331: u32;
	let mut v335: u32;
	let mut v336: u64;
	let mut v338: u64;
	let mut v342: u32;
	let mut v343: R<1>;
	let mut v344: u32;
	let mut v345: u32;
	let mut v346: bool;
	let mut v348: bool;
	let mut v178: u32;
	let mut v179: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u32;
	let mut v190: u32;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: u64;
	let mut v207: bool;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v350: R<1>;
	let mut v354: R<1>;
	let mut v352: R<1>;
	let mut v369: u64;
	let mut v370: u64;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v375: u32;
	let mut v381: u32;
	let mut v382: R<1>;
	let mut v383: u32;
	let mut v384: u64;
	let mut v386: u64;
	let mut v388: u64;
	let mut v390: u64;
	let mut v392: u64;
	let mut v394: u64;
	let mut v396: u64;
	let mut v398: u64;
	let mut v401: u64;
	let mut v403: u64;
	let mut v406: u32;
	let mut v407: u32;
	let mut v413: u32;
	let mut v414: R<1>;
	let mut v415: u32;
	let mut v416: u64;
	let mut v418: u64;
	let mut v421: i64;
	let mut v423: i64;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: u32;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<1>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v231: u32;
	let mut v431: bool;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<1>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<2>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v829: R<1>;
	let mut v830: u32;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v356: R<1>;
	let mut v360: R<1>;
	let mut v358: R<1>;
	let mut v434: R<2>;
	let mut v438: bool;
	let mut v502: bool;
	let mut v819: u32;
	let mut v836: u32;
	let mut v837: u32;
	let mut v838: u64;
	let mut v840: u64;
	let mut v841: u32;
	let mut v842: u32;
	let mut v845: u32;
	let mut v846: R<1>;
	let mut v847: u32;
	let mut v848: u64;
	let mut v850: u64;
	let mut v852: u64;
	let mut v854: u64;
	let mut v856: u64;
	let mut v858: u64;
	let mut v860: u64;
	let mut v862: u64;
	let mut v864: bool;
	let mut v223: u32;
	let mut v361: u32;
	let mut v362: u32;
	let mut v363: bool;
	let mut v441: u64;
	let mut v444: u64;
	let mut v446: u64;
	let mut v448: u64;
	let mut v451: u64;
	let mut v453: u64;
	let mut v456: u32;
	let mut v457: u32;
	let mut v463: u32;
	let mut v464: R<1>;
	let mut v465: u32;
	let mut v466: u64;
	let mut v468: u64;
	let mut v470: u64;
	let mut v472: u64;
	let mut v474: u64;
	let mut v476: u64;
	let mut v478: u64;
	let mut v480: u32;
	let mut v790: u32;
	let mut v791: u32;
	let mut v792: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: bool;
	let mut v871: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v873: bool;
	let mut v366: R<1>;
	let mut v504: R<2>;
	let mut v514: R<2>;
	let mut v506: u64;
	let mut v507: u64;
	let mut v508: u64;
	let mut v509: u64;
	let mut v512: R<2>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: bool;
	let mut v878: R<1>;
	let mut v879: bool;
	let mut v881: u32;
	let mut v883: u32;
	let mut v886: u32;
	let mut v887: R<1>;
	let mut v888: u32;
	let mut v896: u64;
	let mut v898: bool;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: bool;
	let mut v807: u32;
	let mut v808: u32;
	let mut v809: R<1>;
	let mut v811: R<1>;
	let mut v814: R<1>;
	let mut v937: u32;
	let mut v902: R<1>;
	let mut v519: bool;
	let mut v520: R<1>;
	let mut v523: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v905: u32;
	let mut v907: u32;
	let mut v909: u64;
	let mut v910: u32;
	let mut v911: u64;
	let mut v912: u32;
	let mut v918: u32;
	let mut v919: R<1>;
	let mut v920: u32;
	let mut v928: u64;
	let mut v930: bool;
	let mut v934: R<1>;
	let mut v525: R<1>;
	let mut v526: u32;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v532: bool;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v544: R<1>;
	let mut v547: R<1>;
	let mut v663: u32;
	let mut v664: u32;
	let mut v670: u32;
	let mut v671: R<1>;
	let mut v672: u32;
	let mut v676: u32;
	let mut v677: bool;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: bool;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v690: u64;
	let mut v693: R<2>;
	let mut v694: R<1>;
	let mut v696: u32;
	let mut v697: u32;
	let mut v704: R<1>;
	let mut v705: u32;
	let mut v713: u64;
	let mut v716: u64;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<2>;
	let mut v721: bool;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v727: u32;
	let mut v728: u32;
	let mut v735: R<1>;
	let mut v736: u32;
	let mut v744: u64;
	let mut v746: R<2>;
	let mut v749: R<2>;
	let mut v750: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: bool;
	let mut v753: bool;
	let mut v754: u64;
	let mut v755: u64;
	let mut v566: u64;
	let mut v568: u32;
	let mut v571: R<1>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<1>;
	let mut v761: R<1>;
	let mut v762: u32;
	let mut v763: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v769: R<1>;
	let mut v770: u32;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v777: R<1>;
	let mut v778: u32;
	let mut v779: R<1>;
	let mut v620: u64;
	let mut v621: u32;
	let mut v609: R<2>;
	let mut v610: R<1>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v579: R<1>;
	let mut v580: u32;
	let mut v581: R<1>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v613: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<2>;
	let mut v618: R<1>;
	let mut v654: u32;
	let mut v586: u32;
	let mut v587: u32;
	let mut v593: u32;
	let mut v594: R<1>;
	let mut v595: u32;
	let mut v596: u64;
	let mut v599: u64;
	let mut v602: u64;
	let mut v606: u32;
	let mut v627: R<2>;
	let mut v637: R<2>;
	let mut v629: u64;
	let mut v630: u64;
	let mut v631: u64;
	let mut v632: u64;
	let mut v635: R<2>;
	let mut v638: R<2>;
	let mut v641: R<2>;
	let mut v642: R<1>;
	let mut v643: bool;
	let mut v645: u32;
	let mut v648: u32;
	'b4: {
		v9 = k;
		v14 = 0u64;
		v19 = 0u32;
		v20 = R([vdupq_n_u32(0); 1]);
		v47 = 0i64;
		v48 = 0u64;
		v52 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v53 = a0.wrapping_add(240u64);
		v54 = (((v53 as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v66 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v68 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		(((v54.wrapping_add(((v56 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v54.wrapping_add(((v56.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v76 = (0u32 < v58);
		if v76 {
			v78 = 0u32;
			'l3: loop {
				v88 = 0u32;
				'l5: loop {
					'b16: {
						v89 = (fp as u64).wrapping_add(12544);
						i48fdbecfec9eb30a(cx, fp.wrapping_add(57344), v9, v53, v78, v88);
						v91 = (fp as u64).wrapping_add(62464);
						core::ptr::copy((v91 as u64) as *const u8, (v89 as u64) as *mut u8, 32);
						v93 = (fp as u64).wrapping_add(57344);
						core::ptr::copy((v53 as u64) as *const u8, (v93 as u64) as *mut u8, 104);
						v95 = (fp as u64).wrapping_add(57392);
						v96 = (((v95 as u64)) as *const u32).read_unaligned();
						icd4867f486f4f424(cx, fp.wrapping_add(57344), v9, a0, v89, v96.wrapping_add(2u32.wrapping_mul(v78).wrapping_add(v88).wrapping_mul(128u32)));
						v102 = any(&v9);
						if v102 {
							v104 = v88.wrapping_add(1u32);
							if v102 {
								if ((v104 < 2u32)) {
									v88 = v104;
									continue 'l5;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					if v102 {
						v112 = v78.wrapping_add(1u32);
						if v102 {
							if ((v112 < v58)) {
								v78 = v112;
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
			}
		} else {
			break 'b4;
		}
	}
	v81 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v82 = (v81 as u32);
	if ((v60 == 2u32)) {
		v120 = v82.wrapping_add(8u32);
		v123 = (((v120 & ((!3u32)))) as i64);
		v126 = (((a1.wrapping_add(((v120 as u64))) as u64)) as *const i32).read_unaligned();
		v130 = (v123.wrapping_add((((v126 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v62)) {
			(v156, v157) = (0u32, v20);
			'l17: loop {
				'b33: {
					v160 = v130.wrapping_add(v156.wrapping_mul(24u32)).wrapping_add(16u32);
					v163 = (((v160 & ((!7u32)))) as i64);
					v166 = (((a1.wrapping_add(((v160 as u64))) as u64)) as *const i32).read_unaligned();
					v170 = (v163.wrapping_add((((v166 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v64)) {
						(v175, v176) = (0u32, v157);
						'l32: loop {
							'b52: {
								v178 = v170.wrapping_add(v175.wrapping_mul(64u32));
								v179 = (fp as u64).wrapping_add(57344);
								core::ptr::copy((v53 as u64) as *const u8, (v179 as u64) as *mut u8, 104);
								v181 = (fp as u64).wrapping_add(57384);
								v182 = (((v181 as u64)) as *const u32).read_unaligned();
								v183 = (fp as u64).wrapping_add(57440);
								v184 = (((v183 as u64)) as *const u32).read_unaligned();
								v190 = v182.wrapping_add(v156.wrapping_mul(v184).wrapping_add(v175).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v191 = (fp as u64).wrapping_add(67840);
								i738380096a4887aa(cx, fp.wrapping_add(72704), v9, v54, v190);
								v193 = (fp as u64).wrapping_add(76288);
								core::ptr::copy((v193 as u64) as *const u8, (v191 as u64) as *mut u8, 88);
								v195 = (fp as u64).wrapping_add(59904);
								id9d99a1548e885ec(cx, fp.wrapping_add(72704), v9, v191, 4294967295u32);
								v197 = (fp as u64).wrapping_add(88064);
								core::ptr::copy((v197 as u64) as *const u8, (v195 as u64) as *mut u8, 248);
								v199 = (fp as u64).wrapping_add(57856);
								id586348c5f4f7791(cx, fp.wrapping_add(72704), v9, v195);
								v201 = (fp as u64).wrapping_add(85504);
								core::ptr::copy((v201 as u64) as *const u8, (v199 as u64) as *mut u8, 64);
								v203 = (fp as u64).wrapping_add(70656);
								core::ptr::copy((v199 as u64) as *const u8, (v203 as u64) as *mut u8, 64);
								v205 = (fp as u64).wrapping_add(13312);
								core::ptr::copy((v203 as u64) as *const u8, (v205 as u64) as *mut u8, 64);
								v207 = id314b0438959ccca(cx, fp.wrapping_add(57344), v9, a1, v53, v178, v205, 0u32, v156, 0u32, v175, a2);
								if ((!v207)) {
									v216 = orr_r(v176, v9);
									v219 = v216;
									break 'b52;
								} else {
									v219 = v176;
									break 'b52;
								}
							}
							v220 = bic_r(v9, v219);
							v221 = any(&v220);
							if v221 {
								v223 = v175.wrapping_add(1u32);
								if v221 {
									if ((v223 < v64)) {
										(v175, v176) = (v223, v219);
										continue 'l32;
									} else {
										v210 = v219;
										break 'b33;
									}
								} else {
									v210 = v219;
									break 'b33;
								}
							} else {
								v210 = v219;
								break 'b33;
							}
						}
					} else {
						v210 = v157;
						break 'b33;
					}
				}
				v211 = bic_r(v9, v210);
				v212 = any(&v211);
				if v212 {
					v231 = v156.wrapping_add(1u32);
					if v212 {
						if ((v231 < v62)) {
							(v156, v157) = (v231, v210);
							continue 'l17;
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
		'b19: {
			v133 = v82.wrapping_add(32u32);
			v134 = (!7u32);
			v136 = (((v133 & v134)) as i64);
			v139 = (((a1.wrapping_add(((v133 as u64))) as u64)) as *const i32).read_unaligned();
			v143 = (v136.wrapping_add((((v139 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v144 = v82.wrapping_add(40u32);
			v146 = (((v144 & v134)) as i64);
			v149 = (((a1.wrapping_add(((v144 as u64))) as u64)) as *const i32).read_unaligned();
			v153 = (v146.wrapping_add((((v149 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v62)) {
				(v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263) = (v9, 0u32, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), v20, splat(v19 as u32), splat(v19 as u32), splat64(v47 as u64), splat64(v47 as u64), splat(v19 as u32), splat64(v48 as u64), splat64(v48 as u64), splat(v19 as u32), splat64(v48 as u64), splat64(v48 as u64), splat(v19 as u32), splat(v19 as u32), splat64(v14 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
				'l18: loop {
					'b49: {
						v265 = v143.wrapping_add(v240.wrapping_mul(136u32));
						if ((v60 == 3u32)) {
							'b46: {
								v300 = v58.wrapping_add(v240);
								v301 = (fp as u64).wrapping_add(13568);
								v302 = (fp as u64).wrapping_add(57344);
								if any(&v239) { core::ptr::copy((v53 as u64) as *const u8, (v302 as u64) as *mut u8, 104); }
								v304 = (fp as u64).wrapping_add(57384);
								v305 = (((base_on(&v239, (v304 as u64)) as u64)) as *const u32).read_unaligned();
								v306 = (fp as u64).wrapping_add(57440);
								v307 = (((base_on(&v239, (v306 as u64)) as u64)) as *const u32).read_unaligned();
								v313 = v305.wrapping_add(v240.wrapping_mul(v307).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v314 = bsl_r(v239, splat(v313 as u32), v241);
								v315 = v313;
								v316 = (fp as u64).wrapping_add(17664);
								i738380096a4887aa(cx, fp.wrapping_add(57344), v239, v54, v315);
								v318 = (fp as u64).wrapping_add(60928);
								if any(&v239) { core::ptr::copy((v318 as u64) as *const u8, (v316 as u64) as *mut u8, 88); }
								v320 = v62.wrapping_add(v300);
								if any(&v239) { core::ptr::copy((v53 as u64) as *const u8, (v302 as u64) as *mut u8, 104); }
								v322 = (((base_on(&v239, (v304 as u64)) as u64)) as *const u32).read_unaligned();
								v323 = (((base_on(&v239, (v306 as u64)) as u64)) as *const u32).read_unaligned();
								v329 = v322.wrapping_add(v320.wrapping_mul(v323).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v330 = bsl_r(v239, splat(v329 as u32), v242);
								v331 = v329;
								v335 = (((base_on(&v239, (v54.wrapping_add(((v331.wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v336 = (fp as u64).wrapping_add(15616);
								i94e8e524a7be6454(cx, fp.wrapping_add(57344), v239, v316, v335);
								v338 = (fp as u64).wrapping_add(80896);
								if any(&v239) { core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 64); }
								if any(&v239) { core::ptr::copy((v336 as u64) as *const u8, (v301 as u64) as *mut u8, 64); }
								v342 = (((base_on(&v239, (v336.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v343 = bsl_r(v239, splat(v342 as u32), v243);
								v344 = v265.wrapping_add(8u32);
								v345 = v342;
								v346 = (v345 == 5u32);
								if v346 {
									v350 = bsl_r(v239, splat(2u32 as u32), v244);
									v354 = v350;
									break 'b46;
								} else {
									v352 = bsl_r(v239, splat(0u32 as u32), v244);
									v354 = v352;
									break 'b46;
								}
							}
							'b67: {
								if v346 {
									v356 = bsl_r(v239, splat(v300 as u32), v245);
									v360 = v356;
									break 'b67;
								} else {
									v358 = bsl_r(v239, splat(0u32 as u32), v245);
									v360 = v358;
									break 'b67;
								}
							}
							v361 = (words1(v354)[first(&v239) & 7] as u32);
							v362 = (words1(v360)[first(&v239) & 7] as u32);
							v363 = id314b0438959ccca(cx, fp.wrapping_add(57344), v239, a1, v53, v344, v301, v361, v240, v362, 0u32, a2);
							if ((!v363)) {
								v366 = orr_r(v246, v239);
								(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v366, v314, v330, v343, v354, v360, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
								break 'b49;
							} else {
								(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v246, v314, v330, v343, v354, v360, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
								break 'b49;
							}
						} else {
							v348 = any(&v239);
							if v348 {
								'b59: {
									v369 = (fp as u64).wrapping_add(13312);
									v370 = (fp as u64).wrapping_add(57344);
									core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
									v372 = (fp as u64).wrapping_add(57384);
									v373 = (((v372 as u64)) as *const u32).read_unaligned();
									v374 = (fp as u64).wrapping_add(57440);
									v375 = (((v374 as u64)) as *const u32).read_unaligned();
									v381 = v373.wrapping_add(v240.wrapping_mul(v375).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v382 = bsl_r(v239, splat(v381 as u32), v247);
									v383 = v381;
									v384 = (fp as u64).wrapping_add(67840);
									i738380096a4887aa(cx, fp.wrapping_add(72704), v239, v54, v383);
									v386 = (fp as u64).wrapping_add(76288);
									core::ptr::copy((v386 as u64) as *const u8, (v384 as u64) as *mut u8, 88);
									v388 = (fp as u64).wrapping_add(59904);
									id9d99a1548e885ec(cx, fp.wrapping_add(72704), v239, v384, 4294967295u32);
									v390 = (fp as u64).wrapping_add(88064);
									core::ptr::copy((v390 as u64) as *const u8, (v388 as u64) as *mut u8, 248);
									v392 = (fp as u64).wrapping_add(57856);
									id586348c5f4f7791(cx, fp.wrapping_add(72704), v239, v388);
									v394 = (fp as u64).wrapping_add(85504);
									core::ptr::copy((v394 as u64) as *const u8, (v392 as u64) as *mut u8, 64);
									v396 = (fp as u64).wrapping_add(70656);
									core::ptr::copy((v392 as u64) as *const u8, (v396 as u64) as *mut u8, 64);
									v398 = (fp as u64).wrapping_add(15360);
									core::ptr::copy((v396 as u64) as *const u8, (v398 as u64) as *mut u8, 64);
									core::ptr::copy((v398 as u64) as *const u8, (v369 as u64) as *mut u8, 64);
									v401 = (fp as u64).wrapping_add(17408);
									core::ptr::copy((v369 as u64) as *const u8, (v401 as u64) as *mut u8, 64);
									v403 = (fp as u64).wrapping_add(19456);
									core::ptr::copy((v369 as u64) as *const u8, (v403 as u64) as *mut u8, 64);
									core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
									v406 = (((v372 as u64)) as *const u32).read_unaligned();
									v407 = (((v374 as u64)) as *const u32).read_unaligned();
									v413 = v406.wrapping_add(v240.wrapping_mul(v407).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v414 = bsl_r(v239, splat(v413 as u32), v248);
									v415 = v413;
									v416 = (fp as u64).wrapping_add(25344);
									i738380096a4887aa(cx, fp.wrapping_add(57344), v239, v54, v415);
									v418 = (fp as u64).wrapping_add(60928);
									core::ptr::copy((v418 as u64) as *const u8, (v416 as u64) as *mut u8, 88);
									v421 = (((v416.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v423 = (((v416.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v424 = bsl_w(v239, splat64(v421 as u64), v249);
									v425 = bsl_w(v239, splat64(v423 as u64), v250);
									v426 = ie2dff35391d317a7(cx, fp.wrapping_add(57344), v239, v52, v62, v240);
									if ((v66 > 16u32)) {
										v431 = (words1(ge64s(v425, v424))[first(&v239) & 7] != 0);
										if v431 {
											v434 = v425;
											v438 = (words1(ge64(sub64(v434, v424), splat64(262144u64 as u64)))[first(&v239) & 7] != 0);
											if v438 {
												'b91: {
													v441 = (fp as u64).wrapping_add(28928);
													core::ptr::write_bytes((v441 as u64) as *mut u8, 0, 12);
													(((v441 as u64)) as *mut u32).write_unaligned(1u32);
													v444 = (fp as u64).wrapping_add(28932);
													(((v444 as u64)) as *mut u32).write_unaligned(3u32);
													v446 = (fp as u64).wrapping_add(28936);
													(((v446 as u64)) as *mut u32).write_unaligned(4u32);
													v448 = (fp as u64).wrapping_add(29440);
													core::ptr::write_bytes((v448 as u64) as *mut u8, 0, 12);
													(((v448 as u64)) as *mut u32).write_unaligned(3u32);
													v451 = (fp as u64).wrapping_add(29444);
													(((v451 as u64)) as *mut u32).write_unaligned(4u32);
													v453 = (fp as u64).wrapping_add(29448);
													(((v453 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
													v456 = (((v372 as u64)) as *const u32).read_unaligned();
													v457 = (((v374 as u64)) as *const u32).read_unaligned();
													v463 = v456.wrapping_add(v240.wrapping_mul(v457).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v464 = bsl_r(v239, splat(v463 as u32), v251);
													v465 = v463;
													v466 = (fp as u64).wrapping_add(40192);
													i79eaf76393a3571e(cx, fp.wrapping_add(57344), v239, a0, v240, 0u32, v66, v465);
													v468 = (fp as u64).wrapping_add(80384);
													core::ptr::copy((v468 as u64) as *const u8, (v466 as u64) as *mut u8, 88);
													v470 = (fp as u64).wrapping_add(32256);
													id9d99a1548e885ec(cx, fp.wrapping_add(57344), v239, v466, 4294967295u32);
													v472 = (fp as u64).wrapping_add(72704);
													core::ptr::copy((v472 as u64) as *const u8, (v470 as u64) as *mut u8, 248);
													v474 = (fp as u64).wrapping_add(30208);
													id586348c5f4f7791(cx, fp.wrapping_add(57344), v239, v470);
													v476 = (fp as u64).wrapping_add(70144);
													core::ptr::copy((v476 as u64) as *const u8, (v474 as u64) as *mut u8, 64);
													v478 = (fp as u64).wrapping_add(57344);
													core::ptr::copy((v474 as u64) as *const u8, (v478 as u64) as *mut u8, 64);
													v480 = (((v478 as u64)) as *const u32).read_unaligned();
													if ((v480 == 0u32)) {
														v504 = bsl_w(v239, splat64(0u64 as u64), v252);
														v514 = v504;
														break 'b91;
													} else {
														v506 = (fp as u64).wrapping_add(57392);
														v507 = (((v506 as u64)) as *const u64).read_unaligned();
														v508 = (fp as u64).wrapping_add(57400);
														v509 = (((v508 as u64)) as *const u64).read_unaligned();
														v512 = bsl_w(v239, splat64(8u64.wrapping_mul(v507.wrapping_add(v509)) as u64), v252);
														v514 = v512;
														break 'b91;
													}
												}
												'b105: {
													v515 = bsl_w(v239, v514, v253);
													v516 = add64(v515, splat64(128u64 as u64));
													v517 = (v426 != 0u32);
													if v517 {
														v519 = i9494870b3b0da276(cx, fp.wrapping_add(57344), v239, a0, v240, v66);
														v520 = bsl_r(v239, splat(if v519 { u32::MAX } else { 0 }), splat(if v517 { u32::MAX } else { 0 }));
														v523 = v520;
														break 'b105;
													} else {
														v523 = splat(if v517 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v348 {
														(v525, v526, v527, v528, v529, v530, v531) = (v239, 0u32, v254, v255, v256, v516, splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v532 = (v526 > 0u32);
																if v532 {
																	v544 = bsl_r(v525, splat(if ((v426 == 0u32)) { u32::MAX } else { 0 }), splat(if v532 { u32::MAX } else { 0 }));
																	v547 = v544;
																	break 'b118;
																} else {
																	v547 = splat(if v532 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v548 = v547;
																v549 = bic_r(v525, v548);
																v550 = (v526 == 1u32);
																if v550 {
																	v553 = bsl_r(v549, splat(if ((v426 != 2u32)) { u32::MAX } else { 0 }), splat(if v550 { u32::MAX } else { 0 }));
																	v556 = v553;
																	break 'b125;
																} else {
																	v556 = splat(if v550 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v559 = orr_r(v547, and_r(v556, v523));
																v560 = and_r(v525, v559);
																v561 = bic_r(v525, v560);
																v562 = bic_r(v561, v246);
																v563 = any(&v562);
																if v563 {
																	'b136: {
																		v566 = ((v526 as u64)).wrapping_mul(4u64);
																		v568 = (((v441.wrapping_add(v566) as u64)) as *const u32).read_unaligned();
																		if v563 {
																			v620 = v448.wrapping_add(v566);
																			v621 = (((v620 as u64)) as *const u32).read_unaligned();
																			if ((v568 < v621)) {
																				(v579, v580, v581, v582, v583, v584) = (v562, v568, v527, v528, v529, splat64(0u64 as u64));
																				'l139: loop {
																					'b146: {
																						if any(&v579) { core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104); }
																						v586 = (((base_on(&v579, (v372 as u64)) as u64)) as *const u32).read_unaligned();
																						v587 = (((base_on(&v579, (v374 as u64)) as u64)) as *const u32).read_unaligned();
																						v593 = v586.wrapping_add(v240.wrapping_mul(v587).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v580).wrapping_mul(128u32));
																						v594 = bsl_r(v579, splat(v593 as u32), v581);
																						v595 = v593;
																						v596 = (fp as u64).wrapping_add(54016);
																						i79eaf76393a3571e(cx, fp.wrapping_add(57344), v579, a0, v240, v580, v66, v595);
																						if any(&v579) { core::ptr::copy((v468 as u64) as *const u8, (v596 as u64) as *mut u8, 88); }
																						v599 = (fp as u64).wrapping_add(46080);
																						id9d99a1548e885ec(cx, fp.wrapping_add(57344), v579, v596, 4294967295u32);
																						if any(&v579) { core::ptr::copy((v472 as u64) as *const u8, (v599 as u64) as *mut u8, 248); }
																						v602 = (fp as u64).wrapping_add(44032);
																						id586348c5f4f7791(cx, fp.wrapping_add(57344), v579, v599);
																						if any(&v579) { core::ptr::copy((v476 as u64) as *const u8, (v602 as u64) as *mut u8, 64); }
																						if any(&v579) { core::ptr::copy((v602 as u64) as *const u8, (v478 as u64) as *mut u8, 64); }
																						v606 = (((base_on(&v579, (v478 as u64)) as u64)) as *const u32).read_unaligned();
																						if ((v606 == 0u32)) {
																							v627 = bsl_w(v579, splat64(0u64 as u64), v582);
																							v637 = v627;
																							break 'b146;
																						} else {
																							v629 = (fp as u64).wrapping_add(57392);
																							v630 = (((base_on(&v579, (v629 as u64)) as u64)) as *const u64).read_unaligned();
																							v631 = (fp as u64).wrapping_add(57400);
																							v632 = (((base_on(&v579, (v631 as u64)) as u64)) as *const u64).read_unaligned();
																							v635 = bsl_w(v579, splat64(8u64.wrapping_mul(v630.wrapping_add(v632)) as u64), v582);
																							v637 = v635;
																							break 'b146;
																						}
																					}
																					v638 = bsl_w(v579, v637, v583);
																					v641 = bsl_w(v579, add64(v584, add64(v638, splat64(128u64 as u64))), v584);
																					v642 = bic_r(v579, v246);
																					v643 = any(&v642);
																					if v643 {
																						v645 = v580.wrapping_add(1u32);
																						if v643 {
																							v648 = (((v620 as u64)) as *const u32).read_unaligned();
																							if ((v645 < v648)) {
																								(v579, v580, v581, v582, v583, v584) = (v642, v645, v594, v637, v638, v641);
																								continue 'l139;
																							} else {
																								(v609, v610, v611, v612) = (v641, v594, v637, v638);
																								break 'b136;
																							}
																						} else {
																							(v609, v610, v611, v612) = (v641, v594, v637, v638);
																							break 'b136;
																						}
																					} else {
																						(v609, v610, v611, v612) = (v641, v594, v637, v638);
																						break 'b136;
																					}
																				}
																			} else {
																				(v609, v610, v611, v612) = (splat64(0u64 as u64), v527, v528, v529);
																				break 'b136;
																			}
																		} else {
																			(v609, v610, v611, v612) = (splat64(0u64 as u64), v527, v528, v529);
																			break 'b136;
																		}
																	}
																	v613 = bic_r(v562, v246);
																	v615 = lt64(v609, v530);
																	v616 = and_r(v613, v615);
																	v617 = bsl_w(v616, v609, v530);
																	v618 = bsl_r(v616, splat(v526 as u32), v531);
																	(v571, v572, v573, v574, v575) = (v610, v611, v612, v617, v618);
																	break 'b133;
																} else {
																	(v571, v572, v573, v574, v575) = (v527, v528, v529, v530, v531);
																	break 'b133;
																}
															}
															v576 = bic_r(v525, v246);
															v577 = any(&v576);
															if v577 {
																v654 = v526.wrapping_add(1u32);
																if v577 {
																	if ((v654 < 3u32)) {
																		(v525, v526, v527, v528, v529, v530, v531) = (v576, v654, v571, v572, v573, v574, v575);
																		continue 'l112;
																	} else {
																		(v534, v535, v536, v537) = (v575, v571, v572, v573);
																		break 'b113;
																	}
																} else {
																	(v534, v535, v536, v537) = (v575, v571, v572, v573);
																	break 'b113;
																}
															} else {
																(v534, v535, v536, v537) = (v575, v571, v572, v573);
																break 'b113;
															}
														}
													} else {
														(v534, v535, v536, v537) = (splat(3u32 as u32), v254, v255, v256);
														break 'b113;
													}
												}
												v538 = bic_r(v239, v246);
												v539 = any(&v538);
												if v539 {
													core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
													v663 = (((v372 as u64)) as *const u32).read_unaligned();
													v664 = (((v374 as u64)) as *const u32).read_unaligned();
													v670 = v663.wrapping_add(v240.wrapping_mul(v664).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v671 = bsl_r(v538, splat(v670 as u32), v257);
													v672 = v670;
													v676 = (((v54.wrapping_add(((v672.wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v677 = (v676 != 0u32);
													v678 = clt_r(v534, splat(3u32 as u32));
													v679 = ceq_r(v534, splat(1u32 as u32));
													v685 = and_r(v678, ceq_r(and_r(and_r(v679, splat(if ((v426 != 2u32)) { u32::MAX } else { 0 })), splat(if v677 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 1])));
													v686 = and_r(v538, v685);
													v687 = any(&v686);
													if v687 {
														'b126: {
															v690 = (fp as u64).wrapping_add(43520);
															v693 = add64(splat64(v441 as u64), mul64(cat_w(v534, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v694 = ld_u32((0u64.wrapping_add((v441 as u64))) as *const u8, ix_on(v686, v534), 4);
															core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
															v696 = (((v372 as u64)) as *const u32).read_unaligned();
															v697 = (((v374 as u64)) as *const u32).read_unaligned();
															v704 = bsl_r(v686, add_r(splat(v696 as u32), mul_r(add_r(splat(v240.wrapping_mul(v697).wrapping_add(0u32).wrapping_mul(6u32) as u32), v694), splat(128u32 as u32))), v258);
															v705 = (words1(v704)[first(&v686) & 7] as u32);
															i738380096a4887aa(cx, fp.wrapping_add(72704), v686, v54, v705);
															core::ptr::copy((v386 as u64) as *const u8, (v384 as u64) as *mut u8, 88);
															id9d99a1548e885ec(cx, fp.wrapping_add(72704), v686, v384, 4294967295u32);
															core::ptr::copy((v390 as u64) as *const u8, (v388 as u64) as *mut u8, 248);
															id586348c5f4f7791(cx, fp.wrapping_add(72704), v686, v388);
															core::ptr::copy((v394 as u64) as *const u8, (v392 as u64) as *mut u8, 64);
															core::ptr::copy((v392 as u64) as *const u8, (v396 as u64) as *mut u8, 64);
															v713 = (fp as u64).wrapping_add(45568);
															core::ptr::copy((v396 as u64) as *const u8, (v713 as u64) as *mut u8, 64);
															core::ptr::copy((v713 as u64) as *const u8, (v690 as u64) as *mut u8, 64);
															v716 = (fp as u64).wrapping_add(47616);
															v717 = v679;
															v718 = and_r(v686, v717);
															v719 = bic_r(v686, v717);
															v720 = bsl_w(v718, splat64(v690 as u64), v259);
															v721 = any(&v719);
															if v721 {
																v724 = ld_u32((0u64.wrapping_add((v441 as u64))) as *const u8, ix_on(v719, v534), 4);
																v725 = add_r(v724, splat(1u32 as u32));
																core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
																v727 = (((v372 as u64)) as *const u32).read_unaligned();
																v728 = (((v374 as u64)) as *const u32).read_unaligned();
																v735 = bsl_r(v719, add_r(splat(v727 as u32), mul_r(add_r(splat(v240.wrapping_mul(v728).wrapping_add(0u32).wrapping_mul(6u32) as u32), v725), splat(128u32 as u32))), v260);
																v736 = (words1(v735)[first(&v719) & 7] as u32);
																i738380096a4887aa(cx, fp.wrapping_add(72704), v719, v54, v736);
																core::ptr::copy((v386 as u64) as *const u8, (v384 as u64) as *mut u8, 88);
																id9d99a1548e885ec(cx, fp.wrapping_add(72704), v719, v384, 4294967295u32);
																core::ptr::copy((v390 as u64) as *const u8, (v388 as u64) as *mut u8, 248);
																id586348c5f4f7791(cx, fp.wrapping_add(72704), v719, v388);
																core::ptr::copy((v394 as u64) as *const u8, (v392 as u64) as *mut u8, 64);
																core::ptr::copy((v392 as u64) as *const u8, (v396 as u64) as *mut u8, 64);
																v744 = (fp as u64).wrapping_add(49664);
																core::ptr::copy((v396 as u64) as *const u8, (v744 as u64) as *mut u8, 64);
																v746 = bsl_w(v719, splat64(v744 as u64), v720);
																(v749, v750) = (v746, v735);
																break 'b126;
															} else {
																(v749, v750) = (v720, v260);
																break 'b126;
															}
														}
														{ let f = l64(v749); core::ptr::copy(f[first(&v686) & 7] as *const u8, (v716 as u64) as *mut u8, 64); }
														v753 = (words1(cne_r(v534, splat(1u32 as u32)))[first(&v686) & 7] != 0);
														v754 = i690f108a04510f03(cx, fp.wrapping_add(57344), v686, v690, v716, v753);
														v755 = i690f108a04510f03(cx, fp.wrapping_add(57344), v686, v369, v369, false);
														if ((v754 < v755)) {
															core::ptr::copy((v690 as u64) as *const u8, (v401 as u64) as *mut u8, 64);
															core::ptr::copy((v716 as u64) as *const u8, (v403 as u64) as *mut u8, 64);
															v761 = bsl_r(v719, splat(18u32 as u32), bsl_r(v718, splat(0u32 as u32), v261));
															v762 = (words1(v761)[first(&v686) & 7] as u32);
															v763 = bsl_r(v686, splat(v762 as u32), splat(0u32 as u32));
															v765 = ceq_r(v534, splat(0u32 as u32));
															v766 = and_r(v686, v765);
															v767 = bic_r(v686, v765);
															v769 = bsl_r(v767, splat(1u32 as u32), bsl_r(v766, splat(0u32 as u32), v262));
															v770 = (words1(v769)[first(&v686) & 7] as u32);
															v771 = bsl_r(v686, splat(v770 as u32), splat(0u32 as u32));
															v772 = ld_u32((0u64.wrapping_add((v441 as u64))) as *const u8, ix_on(v686, v534), 4);
															v773 = bsl_r(v686, v772, splat(0u32 as u32));
															v774 = bsl_r(v718, splat(0u32 as u32), v263);
															v775 = ld_u32(base_on(&v719, 0u64.wrapping_add((v441 as u64))), ix_on(v719, v534), 4);
															v777 = bsl_r(v719, add_r(v775, splat(1u32 as u32)), v774);
															v778 = (words1(v777)[first(&v686) & 7] as u32);
															v779 = bsl_r(v686, splat(v778 as u32), splat(0u32 as u32));
															(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v538, v763, v771, v773, v779, v464, v514, v515, v535, v536, v537, v671, v704, v749, v750, v761, v769, v777);
															break 'b59;
														} else {
															(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v538, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v464, v514, v515, v535, v536, v537, v671, v704, v749, v750, v261, v262, v263);
															break 'b59;
														}
													} else {
														(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v538, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v464, v514, v515, v535, v536, v537, v671, v258, v259, v260, v261, v262, v263);
														break 'b59;
													}
												} else {
													(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v538, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v464, v514, v515, v535, v536, v537, v257, v258, v259, v260, v261, v262, v263);
													break 'b59;
												}
											} else {
												(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v239, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
												break 'b59;
											}
										} else {
											(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v239, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
											break 'b59;
										}
									} else {
										(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v239, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
										break 'b59;
									}
								}
								v502 = any(&v484);
								if v502 {
									(((a1.wrapping_add(((v265.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v485)[last(&v484)] as u32));
									(((a1.wrapping_add(((v265.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v486)[last(&v484)] as u32));
									v790 = v265.wrapping_add(8u32);
									v791 = (words1(v487)[first(&v484) & 7] as u32);
									v792 = ia8cc9d470bc1338a(cx, fp.wrapping_add(57344), v484, a1, v53, v790, v401, 0u32, v240, v791, 0u32, a2);
									v794 = ceq_r(v792, R([vdupq_n_u32(0); 1]));
									v795 = and_r(v484, v794);
									v796 = orr_r(v246, v795);
									v797 = bic_r(v484, v796);
									v798 = any(&v797);
									if v798 {
										'b100: {
											v801 = cne_r(v485, splat(0u32 as u32));
											v802 = v801;
											v803 = and_r(v797, v802);
											v804 = any(&v803);
											if v804 {
												v807 = v265.wrapping_add(72u32);
												v808 = (words1(v488)[first(&v803) & 7] as u32);
												v809 = ia8cc9d470bc1338a(cx, fp.wrapping_add(57344), v803, a1, v53, v807, v403, 0u32, v240, v808, 0u32, a2);
												v811 = bsl_r(v803, ceq_r(v809, R([vdupq_n_u32(0); 1])), v801);
												v814 = v811;
												break 'b100;
											} else {
												v814 = v801;
												break 'b100;
											}
										}
										v815 = v814;
										v816 = and_r(v797, v815);
										v817 = orr_r(v796, v816);
										(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v817, v241, v242, v243, v244, v245, v382, v414, v424, v425, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501);
										break 'b49;
									} else {
										(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v796, v241, v242, v243, v244, v245, v382, v414, v424, v425, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501);
										break 'b49;
									}
								} else {
									(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v246, v241, v242, v243, v244, v245, v382, v414, v424, v425, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501);
									break 'b49;
								}
							} else {
								(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v246, v241, v242, v243, v244, v245, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
								break 'b49;
							}
						}
					}
					v297 = bic_r(v239, v274);
					v298 = any(&v297);
					if v298 {
						v819 = v240.wrapping_add(1u32);
						if v298 {
							if ((v819 < v62)) {
								(v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263) = (v297, v819, v275, v276, v277, v278, v279, v274, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296);
								continue 'l18;
							} else {
								v268 = v274;
								break 'b19;
							}
						} else {
							v268 = v274;
							break 'b19;
						}
					} else {
						v268 = v274;
						break 'b19;
					}
				}
			} else {
				v268 = v20;
				break 'b19;
			}
		}
		v269 = bic_r(v9, v268);
		v270 = any(&v269);
		if v270 {
			if v270 {
				if v76 {
					(v829, v830, v831, v832, v833, v834) = (v269, 0u32, splat(v19 as u32), v268, splat(v19 as u32), splat(v19 as u32));
					'l62: loop {
						'b86: {
							v836 = v153.wrapping_add(v830.wrapping_mul(200u32));
							v837 = v836.wrapping_add(8u32);
							v838 = (fp as u64).wrapping_add(57344);
							if any(&v829) { core::ptr::copy((v53 as u64) as *const u8, (v838 as u64) as *mut u8, 104); }
							v840 = (fp as u64).wrapping_add(57392);
							v841 = (((base_on(&v829, (v840 as u64)) as u64)) as *const u32).read_unaligned();
							v842 = 2u32.wrapping_mul(v830);
							v845 = v841.wrapping_add(v842.wrapping_add(0u32).wrapping_mul(128u32));
							v846 = bsl_r(v829, splat(v845 as u32), v831);
							v847 = v845;
							v848 = (fp as u64).wrapping_add(67840);
							i738380096a4887aa(cx, fp.wrapping_add(72704), v829, v54, v847);
							v850 = (fp as u64).wrapping_add(76288);
							if any(&v829) { core::ptr::copy((v850 as u64) as *const u8, (v848 as u64) as *mut u8, 88); }
							v852 = (fp as u64).wrapping_add(59904);
							id9d99a1548e885ec(cx, fp.wrapping_add(72704), v829, v848, 4294967295u32);
							v854 = (fp as u64).wrapping_add(88064);
							if any(&v829) { core::ptr::copy((v854 as u64) as *const u8, (v852 as u64) as *mut u8, 248); }
							v856 = (fp as u64).wrapping_add(57856);
							id586348c5f4f7791(cx, fp.wrapping_add(72704), v829, v852);
							v858 = (fp as u64).wrapping_add(85504);
							if any(&v829) { core::ptr::copy((v858 as u64) as *const u8, (v856 as u64) as *mut u8, 64); }
							v860 = (fp as u64).wrapping_add(70656);
							if any(&v829) { core::ptr::copy((v856 as u64) as *const u8, (v860 as u64) as *mut u8, 64); }
							v862 = (fp as u64).wrapping_add(13312);
							if any(&v829) { core::ptr::copy((v860 as u64) as *const u8, (v862 as u64) as *mut u8, 64); }
							v864 = id314b0438959ccca(cx, fp.wrapping_add(57344), v829, a1, v53, v837, v862, 1u32, v830, 0u32, 0u32, a2);
							if ((!v864)) {
								v871 = orr_r(v832, v829);
								(v875, v876, v877) = (v871, v833, v834);
								break 'b86;
							} else {
								v873 = any(&v829);
								if v873 {
									v881 = v836.wrapping_add(72u32);
									core::ptr::copy((v53 as u64) as *const u8, (v838 as u64) as *mut u8, 104);
									v883 = (((v840 as u64)) as *const u32).read_unaligned();
									v886 = v883.wrapping_add(v842.wrapping_add(1u32).wrapping_mul(128u32));
									v887 = bsl_r(v829, splat(v886 as u32), v833);
									v888 = v886;
									i738380096a4887aa(cx, fp.wrapping_add(72704), v829, v54, v888);
									core::ptr::copy((v850 as u64) as *const u8, (v848 as u64) as *mut u8, 88);
									id9d99a1548e885ec(cx, fp.wrapping_add(72704), v829, v848, 4294967295u32);
									core::ptr::copy((v854 as u64) as *const u8, (v852 as u64) as *mut u8, 248);
									id586348c5f4f7791(cx, fp.wrapping_add(72704), v829, v852);
									core::ptr::copy((v858 as u64) as *const u8, (v856 as u64) as *mut u8, 64);
									core::ptr::copy((v856 as u64) as *const u8, (v860 as u64) as *mut u8, 64);
									v896 = (fp as u64).wrapping_add(15360);
									core::ptr::copy((v860 as u64) as *const u8, (v896 as u64) as *mut u8, 64);
									v898 = id314b0438959ccca(cx, fp.wrapping_add(57344), v829, a1, v53, v881, v896, 1u32, v830, 1u32, 0u32, a2);
									if ((!v898)) {
										v902 = orr_r(v832, v829);
										(v875, v876, v877) = (v902, v887, v834);
										break 'b86;
									} else {
										if v873 {
											v905 = v836.wrapping_add(136u32);
											v907 = v62.wrapping_add(v68).wrapping_add(v830);
											core::ptr::copy((v53 as u64) as *const u8, (v838 as u64) as *mut u8, 104);
											v909 = (fp as u64).wrapping_add(57384);
											v910 = (((v909 as u64)) as *const u32).read_unaligned();
											v911 = (fp as u64).wrapping_add(57440);
											v912 = (((v911 as u64)) as *const u32).read_unaligned();
											v918 = v910.wrapping_add(v907.wrapping_mul(v912).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
											v919 = bsl_r(v829, splat(v918 as u32), v834);
											v920 = v918;
											i738380096a4887aa(cx, fp.wrapping_add(72704), v829, v54, v920);
											core::ptr::copy((v850 as u64) as *const u8, (v848 as u64) as *mut u8, 88);
											id9d99a1548e885ec(cx, fp.wrapping_add(72704), v829, v848, 4294967295u32);
											core::ptr::copy((v854 as u64) as *const u8, (v852 as u64) as *mut u8, 248);
											id586348c5f4f7791(cx, fp.wrapping_add(72704), v829, v852);
											core::ptr::copy((v858 as u64) as *const u8, (v856 as u64) as *mut u8, 64);
											core::ptr::copy((v856 as u64) as *const u8, (v860 as u64) as *mut u8, 64);
											v928 = (fp as u64).wrapping_add(17408);
											core::ptr::copy((v860 as u64) as *const u8, (v928 as u64) as *mut u8, 64);
											v930 = id314b0438959ccca(cx, fp.wrapping_add(57344), v829, a1, v53, v905, v928, 0u32, v907, 0u32, 0u32, a2);
											if ((!v930)) {
												v934 = orr_r(v832, v829);
												(v875, v876, v877) = (v934, v887, v919);
												break 'b86;
											} else {
												(v875, v876, v877) = (v832, v887, v919);
												break 'b86;
											}
										} else {
											(v875, v876, v877) = (v832, v887, v834);
											break 'b86;
										}
									}
								} else {
									(v875, v876, v877) = (v832, v833, v834);
									break 'b86;
								}
							}
						}
						v878 = bic_r(v829, v875);
						v879 = any(&v878);
						if v879 {
							v937 = v830.wrapping_add(1u32);
							if v879 {
								if ((v937 < v58)) {
									(v829, v830, v831, v832, v833, v834) = (v878, v937, v846, v875, v876, v877);
									continue 'l62;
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
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_source_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie11cf0429da2deff(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	iaacdd2b5a79bc2f6(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_filter_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie12a7ac16b004370(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v10: R<1>;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v105: u32;
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u64;
	let mut v115: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: R<1>;
	let mut v188: bool;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v204: R<1>;
	v10 = k;
	v55 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3 as u64)) as *const u32).read_unaligned();
	v59 = (fp as u64).wrapping_add(7936);
	v60 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(25088), v10);
	v62 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v62 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	core::ptr::copy((v60 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v65 = i1589d6829c219f01(cx, fp.wrapping_add(25088), v10, a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v69 = i31c96e1c255d59d3(cx, fp.wrapping_add(25088), v10, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v57) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v86 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v87 = (v86 != 0u32);
			if v87 {
				v94 = v87;
				break 'b5;
			} else {
				v91 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v92 = (v91 != 0u32);
				v94 = v92;
				break 'b5;
			}
		}
		if v94 {
			return ;
		} else {
			v97 = (fp as u64).wrapping_add(19712);
			v98 = v73.wrapping_add(24u64);
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			v100 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v10, v59, v99);
			v102 = (((v73.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v103 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v10, v59, v102);
			v105 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v107 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v108 = (fp as u64).wrapping_add(21248);
			i084f30362d0bc79a(cx, fp.wrapping_add(25088), v10, v73, v100, v103, 8u32, v105, v107);
			v110 = (fp as u64).wrapping_add(28160);
			core::ptr::copy((v110 as u64) as *const u8, (v108 as u64) as *mut u8, 48);
			core::ptr::copy((v108 as u64) as *const u8, (v97 as u64) as *mut u8, 48);
			v115 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(8u32) as u32), a28);
			v120 = (((v83.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v115, splat(v120 as u32));
			v123 = and_r(v10, v122);
			v124 = bic_r(v10, v123);
			v125 = any(&v124);
			if v125 {
				v128 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v129 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v124, v59, v128);
				v131 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v132 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v124, v59, v131);
				v134 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v138 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v134 as u32), v115), splat(3u32 as u32))));
				v141 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v124, v138), 1);
				v142 = (((v76 as u64)) as *const u32).read_unaligned();
				v145 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v141.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
				v146 = and_r(v124, v145);
				v147 = orr_r(v123, v146);
				v148 = bic_r(v124, v147);
				v149 = any(&v148);
				if v149 {
					v152 = v73.wrapping_add(20u64);
					v153 = (((v152 as u64)) as *const u32).read_unaligned();
					v154 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v148, v59, v153);
					v155 = if215711fc740445a(cx, fp.wrapping_add(25088), v148, v129, v154, v132, v115, v142, 5u32);
					v157 = ceq_r(v155, splat(4294967295u32 as u32));
					v158 = and_r(v148, v157);
					v159 = orr_r(v147, v158);
					v160 = bic_r(v148, v159);
					v161 = any(&v160);
					if v161 {
						'b16: {
							v164 = if9aaa95a7e0d2ffb(cx, fp.wrapping_add(25088), v160, v129, v132, v115, v142);
							v165 = v164;
							v166 = and_r(v160, v165);
							v167 = bic_r(v160, v165);
							v168 = any(&v166);
							if v168 {
								v172 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v173 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v166, v59, v172);
								v175 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v176 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v166, v59, v175);
								v177 = (((v152 as u64)) as *const u32).read_unaligned();
								v178 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v166, v59, v177);
								v179 = (((v98 as u64)) as *const u32).read_unaligned();
								v180 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v166, v59, v179);
								v182 = (((v73.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v183 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v166, v59, v182);
								v185 = ibbd11a28a3e204f7(cx, fp.wrapping_add(25088), v166, v59, v129, v173, v176, v178, v180, v97, v132, v115, v155, 5u32, v183, and_r(v141, splat(268435455u32 as u32)));
								break 'b16;
							} else {
								break 'b16;
							}
						}
						v188 = any(&v167);
						if v188 {
							v191 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v192 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v167, v59, v191);
							v194 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v195 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v167, v59, v194);
							v196 = (((v152 as u64)) as *const u32).read_unaligned();
							v197 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v167, v59, v196);
							v198 = (((v98 as u64)) as *const u32).read_unaligned();
							v199 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v167, v59, v198);
							v201 = (((v73.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v202 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v167, v59, v201);
							v204 = ibbd11a28a3e204f7(cx, fp.wrapping_add(25088), v167, v59, v129, v192, v195, v197, v199, v97, v132, v115, v155, 5u32, v202, and_r(v141, splat(268435455u32 as u32)));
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
				return ;
			}
		}
	}
}

/// `phase_ranges`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie15161fc2dced0aa(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v3: R<1>;
	let mut v14: i64;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: i64;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<2>;
	let mut v81: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v91: R<1>;
	let mut v135: u32;
	v3 = k;
	v14 = 0i64;
	v20 = fla((fp as u64).wrapping_add(3584), 280);
	cpy(at((fp as u64).wrapping_add(3584), iota(0), 280), l64(a2), &v3, 280);
	(v23, v24, v25, v26) = (v3, a3, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v27 = any(&v23);
			if v27 {
				v38 = add64(v20, splat64(12u64 as u64));
				v40 = mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v41 = add64(v38, v40);
				v42 = lda_u32(v41, v23);
				v44 = cge_r(v24, v42);
				v45 = and_r(v23, v44);
				v46 = any(&v45);
				if v46 {
					v49 = lda_u32(v41, v45);
					v52 = lda_u32(add64(add64(v20, splat64(24u64 as u64)), v40), v45);
					v55 = bsl_r(v45, add_r(v26, mul_r(v49, v52)), v26);
					v56 = lda_u32(v41, v45);
					v58 = bsl_r(v45, sub_r(v24, v56), v24);
					v60 = bsl_r(v45, add_r(v25, splat(1u32 as u32)), v25);
					(v23, v24, v25, v26) = (v45, v58, v60, v55);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v29 = add64(v20, splat64(24u64 as u64));
		v31 = mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v32 = add64(v29, v31);
		v33 = lda_u32(v32, v3);
		v35 = add_r(v26, mul_r(v24, v33));
		v36 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(v63, v64, v65, v66, v67, v68) = (v3, 0u32, splat64((9223372036854775807i64 as i64) as u64), splat64(v14 as u64), splat64(v36 as u64), splat64(v14 as u64));
		'l7: loop {
			'b12: {
				v69 = any(&v63);
				if v69 {
					v96 = lda_u32(v32, v63);
					v98 = clt_r(splat(v64 as u32), v96);
					v99 = and_r(v63, v98);
					v100 = any(&v99);
					if v100 {
						v103 = lda_u64(a1, v99);
						v104 = add64(a1, splat64(16u64 as u64));
						v105 = lda_u32(v104, v99);
						v107 = mul_r(splat(16u32 as u32), add_r(v35, splat(v64 as u32)));
						v111 = lda_u64(add64(v103, cat_w(add_r(v105, v107), R([vdupq_n_u32(0); 1]))), v99);
						v112 = lda_u64(a1, v99);
						v113 = lda_u32(v104, v99);
						v118 = lda_u64(add64(v112, cat_w(add_r(add_r(v113, v107), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v99);
						v120 = lt64s(v111, v65);
						v121 = and_r(v99, v120);
						v122 = bic_r(v99, v120);
						v124 = bsl_w(v122, v65, bsl_w(v121, v111, v66));
						v125 = bsl_w(v99, v124, v65);
						v127 = lt64s(v67, v118);
						v128 = and_r(v99, v127);
						v129 = bic_r(v99, v127);
						v131 = bsl_w(v129, v67, bsl_w(v128, v118, v68));
						v132 = bsl_w(v99, v131, v67);
						if v100 {
							v135 = v64.wrapping_add(1u32);
							(v63, v64, v65, v66, v67, v68) = (v99, v135, v125, v124, v132, v131);
							continue 'l7;
						} else {
							(v71, v72) = (v125, v132);
							break 'b12;
						}
					} else {
						(v71, v72) = (v65, v67);
						break 'b12;
					}
				} else {
					(v71, v72) = (v65, v67);
					break 'b12;
				}
			}
			v74 = lda_u32_o(add64(v20, v31), v3);
			v75 = add_r(v74, splat(120u32 as u32));
			v78 = cat_w(and_r(v75, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v81 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v75), 1);
			v85 = lo::<1, 2>(add64(v78, mul64(sx64(v81), splat64((8i64 as i64) as u64))));
			v87 = add_r(v85, mul_r(splat(16u32 as u32), v24));
			stg_u64_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v87, 1, v3, v71);
			v91 = add_r(v87, splat(8u32 as u32));
			stg_u64_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v91, 1, v3, v72);
			return ;
		}
	}
}

/// `rr_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie179b955e9b907f3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v7: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v59: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v17 = add64(a0, splat64(8u64 as u64));
			v18 = lda_u64(v17, v0);
			v19 = add64(a0, splat64(32u64 as u64));
			v20 = lda_u64(v17, v0);
			v21 = i61094a2e07a2d79a(cx, fp.wrapping_add(2560), v0, v18, v19, v20, a1);
			(v27, v28, v29, v30, v31) = (v0, v21, splat(v7 as u32), splat(v7 as u32), v4);
			'l3: loop {
				'b9: {
					v32 = any(&v27);
					if v32 {
						v40 = cne_r(v28, splat(4294967295u32 as u32));
						v41 = and_r(v27, v40);
						v42 = any(&v41);
						if v42 {
							v45 = i1296a7b4afbd95a5(cx, fp.wrapping_add(2560), v41, a0, v28);
							v49 = bsl_r(v41, R(core::array::from_fn(|r| vshlq_u32(and_r(v45, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v29);
							v51 = ceq_r(v49, splat(a2 as u32));
							v52 = and_r(v41, v51);
							v53 = bsl_r(v52, v28, v30);
							v54 = orr_r(v31, v52);
							v55 = bic_r(v41, v54);
							v56 = any(&v55);
							if v56 {
								v59 = i8f3d0d4524326e68(cx, fp.wrapping_add(1536), v55, a0, a1, v28);
								(v27, v28, v29, v30, v31) = (v55, v59, v49, v53, v54);
								continue 'l3;
							} else {
								(v34, v35) = (v54, v53);
								break 'b9;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b9;
						}
					} else {
						(v34, v35) = (v31, v30);
						break 'b9;
					}
				}
				v36 = bic_r(v0, v34);
				v37 = bsl_r(v36, splat(4294967295u32 as u32), v35);
				v25 = v37;
				break 'b4;
			}
		} else {
			v23 = i478f9f0824a9f3d6(cx, fp.wrapping_add(0), v0, v11, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1ba0072c7bacc7a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: i64, a4: i64) -> R<1> {
	let mut v0: R<1>;
	let mut v12: i64;
	let mut v14: u32;
	let mut v26: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	'b3: {
		v0 = k;
		v12 = 0i64;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v26 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(7936), 352);
			v19 = fla((fp as u64).wrapping_add(19200), 352);
			ic11927fea4efa9bc(cx, fp.wrapping_add(31232), v0, a0, v14, 0u32, a1, 1u32, a2);
			v21 = fla((fp as u64).wrapping_add(60928), 352);
			cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(60928), &v0, 352);
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(19200), &v0, 352);
			v24 = i2a584ef6f9b2fc77(cx, fp.wrapping_add(31232), v0, v18);
			(v28, v29, v30, v31, v32) = (v0, v24, splat64(v12 as u64), splat64(v12 as u64), splat(0u32 as u32));
			'l4: loop {
				v33 = any(&v28);
				if v33 {
					v36 = cne_r(v29, splat(4294967295u32 as u32));
					v37 = and_r(v28, v36);
					v38 = any(&v37);
					if v38 {
						'b11: {
							v41 = ic6c878647d143c65(cx, fp.wrapping_add(40960), v37, splat64(a0 as u64), splat(v14 as u32), v29);
							v42 = fla((fp as u64).wrapping_add(37632), 80);
							i7de1537e5475e705(cx, fp.wrapping_add(40960), v37, splat64(a0 as u64), v41);
							v44 = fla((fp as u64).wrapping_add(49664), 80);
							cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49664), &v37, 80);
							v46 = i151aedc7069fe6e7(cx, fp.wrapping_add(40960), v37, v42, v29, splat(2u32 as u32));
							v47 = bsl_w(v37, v46, v30);
							v48 = eq64(v47, splat64(a3 as u64));
							v49 = v48;
							v50 = and_r(v37, v49);
							v51 = any(&v50);
							if v51 {
								v54 = ic6c878647d143c65(cx, fp.wrapping_add(40960), v50, splat64(a0 as u64), splat(v14 as u32), v29);
								i7de1537e5475e705(cx, fp.wrapping_add(40960), v50, splat64(a0 as u64), v54);
								cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49664), &v50, 80);
								v57 = i151aedc7069fe6e7(cx, fp.wrapping_add(40960), v50, v42, v29, splat(3u32 as u32));
								v58 = bsl_w(v50, v57, v31);
								v60 = bsl_r(v50, eq64(v58, splat64(a4 as u64)), v48);
								(v63, v64) = (v60, v58);
								break 'b11;
							} else {
								(v63, v64) = (v48, v31);
								break 'b11;
							}
						}
						v65 = v63;
						v66 = and_r(v37, v65);
						v68 = bsl_r(v66, add_r(v32, splat(1u32 as u32)), v32);
						if v38 {
							v70 = i2a584ef6f9b2fc77(cx, fp.wrapping_add(31232), v37, v18);
							(v28, v29, v30, v31, v32) = (v37, v70, v47, v64, v68);
							continue 'l4;
						} else {
							v26 = v68;
							break 'b3;
						}
					} else {
						v26 = v32;
						break 'b3;
					}
				} else {
					v26 = v32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `wv_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2086aa908e71afb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: u32;
	'b4: {
		v1 = k;
		v16 = 0u32;
		v18 = R([vdupq_n_u32(0); 1]);
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = i5be563a345421910(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = and_r(v25, splat(v24 as u32));
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32, v33) = (v1, v26, splat(v16 as u32), v18, 0u32);
			'l3: loop {
				'b7: {
					v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
					v40 = ld_u32(base_on(&v29, 0u64.wrapping_add((a7 as u64))), ix_on(v29, v37), 1);
					v42 = ceq_r(v40, splat(0u32 as u32));
					v43 = and_r(v29, v42);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v31);
					v45 = orr_r(v32, v43);
					v46 = bic_r(v29, v45);
					v47 = any(&v46);
					if v47 {
						v57 = i57f187f3cfbcab54(cx, fp.wrapping_add(11776), v46, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v40, splat(1u32 as u32)), a11, a12);
						v58 = v57;
						v59 = and_r(v46, v58);
						v60 = bsl_r(v59, v30, v44);
						v61 = orr_r(v45, v59);
						v62 = bic_r(v46, v61);
						v65 = bsl_r(v62, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
						(v68, v69, v70) = (v61, v65, v60);
						break 'b7;
					} else {
						(v68, v69, v70) = (v45, v30, v44);
						break 'b7;
					}
				}
				v71 = bic_r(v29, v68);
				v72 = any(&v71);
				if v72 {
					v74 = v33.wrapping_add(1u32);
					if v72 {
						if ((v74 <= v24)) {
							(v29, v30, v31, v32, v33) = (v71, v69, v70, v68, v74);
							continue 'l3;
						} else {
							(v49, v50) = (v68, v70);
							break 'b4;
						}
					} else {
						(v49, v50) = (v68, v70);
						break 'b4;
					}
				} else {
					(v49, v50) = (v68, v70);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v18, splat(v16 as u32));
			break 'b4;
		}
	}
	v51 = bic_r(v1, v49);
	return bsl_r(v51, splat(4294967295u32 as u32), v50);
}

/// `runs_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie250cbed1a946b99(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v21: R<1>;
	let mut v26: R<2>;
	let mut v36: R<2>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v21 = mul_r(splat(8u32 as u32), a1);
			v26 = ldg_u64_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v21), 1);
			v36 = v26;
			break 'b3;
		} else {
			v28 = mul_r(splat(4u32 as u32), a1);
			v33 = ldg_u32_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
			v34 = sx64(v33);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `i128_min`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2c29be29166d510(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v6: i64;
	let mut v8: i64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: bool;
	let mut v16: bool;
	let mut v14: bool;
	let mut v18: bool;
	let mut v23: u64;
	let mut v27: i64;
	let mut v28: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v6 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v9 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (((a0 as u64)) as *const u64).read_unaligned();
		v11 = (v6 < v8);
		if v11 {
			v16 = v11;
			break 'b3;
		} else {
			v14 = (v6 == v8);
			if v14 {
				v18 = (v9 < v10);
				v16 = v18;
				break 'b3;
			} else {
				v16 = v14;
				break 'b3;
			}
		}
	}
	'b8: {
		if v16 {
			v23 = v9;
			break 'b8;
		} else {
			v23 = v10;
			break 'b8;
		}
	}
	'b11: {
		if v16 {
			v27 = v6;
			break 'b11;
		} else {
			v27 = v8;
			break 'b11;
		}
	}
	v28 = (fp as u64).wrapping_add(4096);
	(((v28.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v28.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v27);
	v33 = (fp as u64).wrapping_add(1024);
	core::ptr::copy((v28 as u64) as *const u8, (v33 as u64) as *mut u8, 16);
	v35 = (fp as u64).wrapping_add(1536);
	core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
	return ;
}

/// `enc_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2dff35391d317a7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<1>;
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

/// `wave_filter_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie325a26068c5938d(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v156: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7680);
	v50 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v7);
	v52 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = id8df326d953993b2(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v74, v75, v76, v77) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v83 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v117 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v58, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v118 = bsl_r(v58, v117, v75);
								v119 = (words1(v118)[first(&v58) & 7] != 0);
								v121 = bsl_r(v58, splat(if ((!v119)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
								(v105, v106) = (v121, v118);
								break 'b18;
							} else {
								(v105, v106) = (splat(if v91 { u32::MAX } else { 0 }), v75);
								break 'b18;
							}
						}
						'b22: {
							v107 = v105;
							v108 = and_r(v58, v107);
							v109 = any(&v108);
							if v109 {
								v126 = v84.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v58, v107);
							if v109 {
								v137 = a1.wrapping_add((((v74.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v141 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v142 = i66e97e4abdc83e73(cx, fp.wrapping_add(28672), v108, v138, v141);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = bsl_r(v108, splat(v144 as u32), v76);
								v146 = v144;
								v147 = bsl_r(v108, splat(v146 as u32), v77);
								(v150, v151) = (v147, v145);
								break 'b25;
							} else {
								(v150, v151) = (v77, v76);
								break 'b25;
							}
						}
						v152 = bsl_r(v132, splat(0u32 as u32), v150);
						v153 = (words1(v152)[first(&v58) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v58, v84, v153);
						if v59 {
							v156 = v74.wrapping_add(1u32);
							if v59 {
								if ((v156 < v46)) {
									(v74, v75, v76, v77) = (v156, v106, v151, v152);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `wave_seed_seed_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie33469089f76bb8d(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i4f4b5421cfac281a(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `house_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie35cdcae2a69392f(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v36: R<1>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: bool;
	let mut v124: bool;
	let mut v121: u32;
	let mut v122: bool;
	let mut v129: R<1>;
	let mut v134: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v142: u32;
	let mut v143: u64;
	let mut v147: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v284: u32;
	let mut v285: u64;
	let mut v287: u64;
	v36 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (fp as u64).wrapping_add(7936);
	v88 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v36);
	v90 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v94 = (((v88.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v95 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v36, a27);
	if ((v95 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v99 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v36, v95);
			v103 = a1.wrapping_add((((v95.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v106 = a2.wrapping_add(((v95.wrapping_mul(v85) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = a4.wrapping_add(v112);
			v114 = a5.wrapping_add(v112);
			v116 = (((v114.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v117 = (v116 != 0u32);
			if v117 {
				v124 = v117;
				break 'b5;
			} else {
				v121 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v122 = (v121 != 0u32);
				v124 = v122;
				break 'b5;
			}
		}
		if v124 {
			return ;
		} else {
			v129 = add_r(splat(a27.wrapping_sub(v99).wrapping_mul(8u32) as u32), a28);
			v134 = (((v113.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v136 = cge_r(v129, splat(v134 as u32));
			v137 = and_r(v36, v136);
			v138 = bic_r(v36, v137);
			v139 = any(&v138);
			if v139 {
				v142 = (((v103.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v143 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v142);
				i83043dc7b5b1af72(cx, fp.wrapping_add(20480), v138, v143, v106.wrapping_add(16u64), 16u32);
				v147 = (((v106.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
				if ((((v147.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v153 = v103.wrapping_add(8u64);
					v154 = (((v153 as u64)) as *const u32).read_unaligned();
					v155 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v154);
					(((v155.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
					v158 = (((v153 as u64)) as *const u32).read_unaligned();
					v159 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v158);
					(((v159.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
					v162 = (((v153 as u64)) as *const u32).read_unaligned();
					v163 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v162);
					(((v163.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v166 = (((v153 as u64)) as *const u32).read_unaligned();
					v167 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v166);
					(((v167.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v170 = (((v153 as u64)) as *const u32).read_unaligned();
					v171 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v170);
					(((v171.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v174 = (((v153 as u64)) as *const u32).read_unaligned();
					v175 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v174);
					(((v175.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v178 = (((v153 as u64)) as *const u32).read_unaligned();
					v179 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v178);
					(((v179.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v182 = (((v153 as u64)) as *const u32).read_unaligned();
					v183 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v182);
					(((v183.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v186 = (((v153 as u64)) as *const u32).read_unaligned();
					v187 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v186);
					(((v187.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
					v190 = (((v153 as u64)) as *const u32).read_unaligned();
					v191 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v190);
					(((v191.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
					v194 = (((v153 as u64)) as *const u32).read_unaligned();
					v195 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v194);
					(((v195.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v198 = (((v153 as u64)) as *const u32).read_unaligned();
					v199 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v198);
					(((v199.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v202 = (((v153 as u64)) as *const u32).read_unaligned();
					v203 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v202);
					(((v203.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v206 = (((v153 as u64)) as *const u32).read_unaligned();
					v207 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v206);
					(((v207.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
					v210 = (((v153 as u64)) as *const u32).read_unaligned();
					v211 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v210);
					(((v211.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v214 = (((v153 as u64)) as *const u32).read_unaligned();
					v215 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v214);
					(((v215.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v218 = (((v153 as u64)) as *const u32).read_unaligned();
					v219 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v218);
					(((v219.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v222 = (((v153 as u64)) as *const u32).read_unaligned();
					v223 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v222);
					(((v223.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v226 = (((v153 as u64)) as *const u32).read_unaligned();
					v227 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v226);
					(((v227.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v230 = (((v153 as u64)) as *const u32).read_unaligned();
					v231 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v230);
					(((v231.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v234 = (((v153 as u64)) as *const u32).read_unaligned();
					v235 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v234);
					(((v235.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v238 = (((v153 as u64)) as *const u32).read_unaligned();
					v239 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v238);
					(((v239.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v242 = (((v153 as u64)) as *const u32).read_unaligned();
					v243 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v242);
					(((v243.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v246 = (((v153 as u64)) as *const u32).read_unaligned();
					v247 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v246);
					(((v247.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v250 = (((v153 as u64)) as *const u32).read_unaligned();
					v251 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v250);
					(((v251.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v254 = (((v153 as u64)) as *const u32).read_unaligned();
					v255 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v254);
					(((v255.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v258 = (((v153 as u64)) as *const u32).read_unaligned();
					v259 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v258);
					(((v259.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v262 = (((v153 as u64)) as *const u32).read_unaligned();
					v263 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v262);
					(((v263.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v266 = (((v153 as u64)) as *const u32).read_unaligned();
					v267 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v266);
					(((v267.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v270 = (((v153 as u64)) as *const u32).read_unaligned();
					v271 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v270);
					(((v271.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v274 = (((v153 as u64)) as *const u32).read_unaligned();
					v275 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v274);
					(((v275.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v278 = (((v153 as u64)) as *const u32).read_unaligned();
					v279 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v278);
					(((v279.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v282 = (((v153 as u64)) as *const u32).read_unaligned();
					v283 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v138, v87, v282);
					v284 = (((v153 as u64)) as *const u32).read_unaligned();
					v285 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v138, v94, v284);
					v287 = (((v285.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ib78334173cac7cf7(cx, fp.wrapping_add(20480), v138, v283, v287);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `wave_head_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie364125629222b6b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v10: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v31 = i66e97e4abdc83e73(cx, fp.wrapping_add(10240), v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v54 = i66e97e4abdc83e73(cx, fp.wrapping_add(10240), v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v77 = i66e97e4abdc83e73(cx, fp.wrapping_add(10240), v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v100 = i66e97e4abdc83e73(cx, fp.wrapping_add(10240), v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v123 = i66e97e4abdc83e73(cx, fp.wrapping_add(10240), v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v146 = i66e97e4abdc83e73(cx, fp.wrapping_add(10240), v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v169 = i66e97e4abdc83e73(cx, fp.wrapping_add(10240), v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v192 = i66e97e4abdc83e73(cx, fp.wrapping_add(10240), v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

