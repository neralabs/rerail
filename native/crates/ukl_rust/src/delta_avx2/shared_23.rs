//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_sketch_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39256585a61eaa48(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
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
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	'b5: {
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
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 208);
				v24 = fla(cx.fp as u64 + 14080, 208);
				v25 = any(&v15);
				if v25 {
					i31e86cff99645ecc(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v3, 208);
					break 'b6;
				} else {
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
				v40 = fla(cx.fp as u64 + 20736, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v3)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v3, v49);
				v51 = any(&v50);
				if v51 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v43, v45);
					v54 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
					break 'b9;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v47, v45);
					v58 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
			v62 = (((v41 as u64)) as *const u32).read_unaligned();
			v63 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v62 as u32));
			v64 = fla(cx.fp as u64 + 25600, 64);
			cpyb((cx.fp as u64 + 25600), (cx.fp as u64 + 20736), &v3, 64);
			v66 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
			v68 = lda_u32(add64(v66, splat64(8u64 as u64)), v3);
			v70 = cne_r(v68, splat(0u32 as u32));
			v71 = bic_r(v3, v70);
			v72 = any(&v71);
			if v72 {
				v74 = fla(cx.fp as u64 + 25600, 208);
				cpyb((cx.fp as u64 + 25600), (cx.fp as u64 + 7424), &v71, 208);
				v76 = fla(cx.fp as u64 + 25784, 208);
				v77 = ld_u64(((cx.fp as u64 + 25784)) as *const u8, iota(0), 208);
				v79 = lda_u32(add64(v77, splat64(0u64 as u64)), v71);
				v80 = bsl_r(v71, v79, splat(0u32 as u32));
				v29 = v80;
				break 'b5;
			} else {
				v29 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v27 = id965cbd8279c8c2d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3936e689bf2e9e86(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v54: u32;
	let mut v67: bool;
	let mut v82: u64;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v103: u32;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v117: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: u64;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: u64;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v213: u64;
	let mut v214: u32;
	let mut v216: R<2>;
	let mut v219: u64;
	let mut v220: u32;
	let mut v222: u64;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v232: R<1>;
	let mut v248: u64;
	let mut v249: u64;
	let mut v250: u64;
	let mut v251: u32;
	let mut v252: u32;
	let mut v253: u32;
	let mut v254: u32;
	let mut v255: bool;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v277: R<2>;
	let mut v278: u64;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v271: R<1>;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v309: R<1>;
	let mut v319: bool;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v883: u32;
	let mut v884: R<1>;
	let mut v885: R<2>;
	let mut v887: R<2>;
	let mut v352: R<1>;
	let mut v357: R<1>;
	let mut v358: R<2>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v389: bool;
	let mut v894: bool;
	let mut v1053: R<1>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1056: R<1>;
	let mut v1057: R<1>;
	let mut v378: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v391: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: bool;
	let mut v896: R<1>;
	let mut v1058: bool;
	let mut v405: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v910: u32;
	let mut v911: u32;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: bool;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: bool;
	let mut v1063: R<1>;
	let mut v1064: R<1>;
	let mut v1065: bool;
	let mut v1060: R<1>;
	let mut v425: R<1>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v436: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v919: u32;
	let mut v920: R<1>;
	let mut v922: R<1>;
	let mut v925: R<1>;
	let mut v949: R<1>;
	let mut v950: R<2>;
	let mut v951: u32;
	let mut v952: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v958: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: R<2>;
	let mut v961: R<1>;
	let mut v962: R<2>;
	let mut v1068: u64;
	let mut v1069: u64;
	let mut v1070: u64;
	let mut v1071: u32;
	let mut v1072: u32;
	let mut v1073: u32;
	let mut v1074: u32;
	let mut v1075: bool;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v466: bool;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: bool;
	let mut v968: bool;
	let mut v1083: R<1>;
	let mut v1079: R<1>;
	let mut v1081: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v450: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: bool;
	let mut v930: u64;
	let mut v931: u32;
	let mut v932: u32;
	let mut v934: R<1>;
	let mut v937: R<1>;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v973: bool;
	let mut v1043: u32;
	let mut v1084: R<1>;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1088: bool;
	let mut v1120: u32;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1124: R<2>;
	let mut v1126: R<2>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v468: R<1>;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v938: R<1>;
	let mut v939: bool;
	let mut v976: u32;
	let mut v977: u32;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v980: R<1>;
	let mut v981: R<1>;
	let mut v982: bool;
	let mut v1091: R<1>;
	let mut v1092: R<1>;
	let mut v1097: R<1>;
	let mut v1099: R<2>;
	let mut v1103: R<1>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1108: R<1>;
	let mut v1130: R<1>;
	let mut v1131: R<1>;
	let mut v1132: R<1>;
	let mut v459: R<1>;
	let mut v496: bool;
	let mut v942: R<1>;
	let mut v985: u32;
	let mut v986: R<1>;
	let mut v988: R<1>;
	let mut v991: R<1>;
	let mut v1109: R<1>;
	let mut v1110: bool;
	let mut v1133: bool;
	let mut v1272: R<2>;
	let mut v1273: R<2>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v994: bool;
	let mut v1113: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1146: bool;
	let mut v1135: R<1>;
	let mut v509: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v527: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v500: bool;
	let mut v996: u64;
	let mut v997: u32;
	let mut v998: u32;
	let mut v1000: R<1>;
	let mut v1003: R<1>;
	let mut v1149: u64;
	let mut v1150: u64;
	let mut v1151: u64;
	let mut v1152: u32;
	let mut v1153: u32;
	let mut v1154: u32;
	let mut v1155: u32;
	let mut v1156: bool;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1141: bool;
	let mut v536: bool;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1008: bool;
	let mut v1159: R<1>;
	let mut v1161: R<1>;
	let mut v1164: R<1>;
	let mut v1180: R<1>;
	let mut v1181: R<2>;
	let mut v1182: u32;
	let mut v1183: R<1>;
	let mut v1185: R<1>;
	let mut v1186: R<1>;
	let mut v1187: R<1>;
	let mut v1189: R<1>;
	let mut v1197: R<1>;
	let mut v1198: R<1>;
	let mut v1199: R<1>;
	let mut v1200: R<1>;
	let mut v1201: R<1>;
	let mut v1202: R<2>;
	let mut v1192: R<1>;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v1195: R<2>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: bool;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v633: R<1>;
	let mut v634: R<2>;
	let mut v637: R<1>;
	let mut v640: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: bool;
	let mut v1023: R<1>;
	let mut v1024: R<2>;
	let mut v1165: R<1>;
	let mut v1166: R<1>;
	let mut v1168: R<1>;
	let mut v1169: R<1>;
	let mut v1170: bool;
	let mut v1203: bool;
	let mut v551: u64;
	let mut v552: u64;
	let mut v553: u32;
	let mut v554: u32;
	let mut v555: u32;
	let mut v556: u32;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v1028: u64;
	let mut v1029: u32;
	let mut v1030: u32;
	let mut v1032: R<1>;
	let mut v1033: u32;
	let mut v1036: R<2>;
	let mut v1025: R<1>;
	let mut v1026: bool;
	let mut v1173: R<1>;
	let mut v1206: R<1>;
	let mut v1207: R<1>;
	let mut v1208: bool;
	let mut v1264: u32;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v561: bool;
	let mut v623: R<1>;
	let mut v644: R<2>;
	let mut v645: u64;
	let mut v646: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v1040: R<1>;
	let mut v1211: u64;
	let mut v1212: u64;
	let mut v1213: u64;
	let mut v1214: u32;
	let mut v1215: u32;
	let mut v1216: u32;
	let mut v1217: u32;
	let mut v1218: bool;
	let mut v570: R<1>;
	let mut v571: bool;
	let mut v655: R<1>;
	let mut v656: R<2>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v1225: R<1>;
	let mut v1222: R<1>;
	let mut v1223: R<1>;
	let mut v619: R<1>;
	let mut v579: R<1>;
	let mut v580: R<2>;
	let mut v582: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v589: R<1>;
	let mut v591: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v661: bool;
	let mut v1226: R<1>;
	let mut v1227: R<1>;
	let mut v1228: R<1>;
	let mut v1229: R<1>;
	let mut v1230: bool;
	let mut v596: bool;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v1233: R<1>;
	let mut v1234: R<1>;
	let mut v1239: R<1>;
	let mut v1241: R<2>;
	let mut v1245: R<1>;
	let mut v1246: R<1>;
	let mut v1248: R<1>;
	let mut v1250: R<2>;
	let mut v1253: R<1>;
	let mut v1254: R<1>;
	let mut v1255: R<1>;
	let mut v1256: R<2>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v680: R<1>;
	let mut v681: bool;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v1257: R<1>;
	let mut v1258: bool;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v598: R<1>;
	let mut v600: R<1>;
	let mut v604: R<1>;
	let mut v685: R<1>;
	let mut v697: bool;
	let mut v1261: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v707: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v715: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v725: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: bool;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: bool;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v751: u64;
	let mut v752: u64;
	let mut v753: u32;
	let mut v754: u32;
	let mut v755: u32;
	let mut v756: u32;
	let mut v742: R<1>;
	let mut v743: bool;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v761: bool;
	let mut v875: R<1>;
	let mut v771: R<1>;
	let mut v772: bool;
	let mut v871: R<1>;
	let mut v774: u32;
	let mut v775: u32;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v779: R<1>;
	let mut v784: R<1>;
	let mut v785: R<2>;
	let mut v787: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v794: R<1>;
	let mut v796: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: bool;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: bool;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v803: R<1>;
	let mut v810: R<2>;
	let mut v823: R<2>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: bool;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: bool;
	let mut v862: R<1>;
	let mut v863: bool;
	let mut v847: R<1>;
	let mut v849: R<1>;
	let mut v867: R<1>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v82 = (l64(a3)[first(&v24)] as u64);
	v84 = eq64(a3, splat64(v82 as u64));
	v85 = bic_r(v24, v84);
	v86 = any(&v85);
	if v86 {
		v88 = (cx.fp as u64 + 7936);
		v89 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v91 = (cx.fp as u64 + 48640);
		{ let f = [(v91 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v89 as u64) as *mut u8, 176); }
		{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v88 as u64) as *mut u8, 176); }
		v94 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
		v96 = ceq_r(v94, splat(4294967295u32 as u32));
		v97 = and_r(v24, v96);
		v98 = bic_r(v24, v97);
		v99 = any(&v98);
		if v99 {
			'b7: {
				v103 = (words1(v94)[first(&v98)] as u32);
				v104 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a5, a3, v103);
				v106 = lda_u32(add64(a3, splat64(12u64 as u64)), v98);
				v111 = bsl_w(v98, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v94, v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v113 = lda_u32(add64(a3, splat64(16u64 as u64)), v98);
				v117 = bsl_w(v98, add64(splat64(a2 as u64), cat_w(mul_r(v94, v113), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v123 = mul64(cat_w(mul_r(v94, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v125 = bsl_w(v98, add64(splat64(a4 as u64), v123), splat64(a4 as u64));
				v127 = bsl_w(v98, add64(splat64(a5 as u64), v123), splat64(a5 as u64));
				v130 = add_r(mul_r(sub_r(splat(a27 as u32), v104), splat(8u32 as u32)), a28);
				v131 = lda_u32(a3, v98);
				v136 = lda_u32(add64(v125, mul64(cat_w(add_r(splat(0u32 as u32), v131), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v98);
				v137 = cge_r(v130, v136);
				v138 = v137;
				v139 = bic_r(v98, v138);
				v140 = any(&v139);
				if v140 {
					v144 = lda_u32(add64(v127, splat64(360u64 as u64)), v139);
					v145 = cne_r(v144, splat(0u32 as u32));
					v146 = v145;
					v147 = bic_r(v139, v146);
					v149 = lda_u32(add64(v127, splat64(364u64 as u64)), v147);
					v152 = bsl_r(v139, orr_r(v145, cne_r(v149, splat(0u32 as u32))), v137);
					v155 = v152;
					break 'b7;
				} else {
					v155 = v137;
					break 'b7;
				}
			}
			v156 = v155;
			v157 = and_r(v98, v156);
			v158 = orr_r(v97, v157);
			v159 = bic_r(v98, v158);
			v160 = any(&v159);
			if v160 {
				v163 = cne_r(v130, splat(0u32 as u32));
				v164 = and_r(v159, v163);
				v165 = orr_r(v158, v164);
				v166 = bic_r(v159, v165);
				v167 = any(&v166);
				if v167 {
					'b14: {
						v171 = lda_u32(add64(v111, splat64(0u64 as u64)), v166);
						v172 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v88, v171);
						v174 = lda_u32(add64(v111, splat64(8u64 as u64)), v166);
						v175 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v88, v174);
						v177 = lda_u32(add64(v111, splat64(12u64 as u64)), v166);
						v178 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v88, v177);
						v180 = lda_u32(add64(v111, splat64(52u64 as u64)), v166);
						v181 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v88, v180);
						v183 = lda_u32(add64(v111, splat64(4u64 as u64)), v166);
						v184 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v88, v183);
						v186 = lda_u32(add64(v111, splat64(16u64 as u64)), v166);
						v187 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v88, v186);
						v188 = lda_u32(v117, v166);
						v190 = lda_u32(add64(v117, splat64(12u64 as u64)), v166);
						v192 = lda_u32(add64(v184, splat64(320u64 as u64)), v166);
						v193 = fla(cx.fp as u64 + 22528, 48);
						v194 = add64(v111, splat64(56u64 as u64));
						v195 = lda_u32(v194, v166);
						v196 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v88, v195);
						v197 = add64(v111, splat64(60u64 as u64));
						v198 = lda_u32(v197, v166);
						v199 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v88, v198);
						v200 = fla(cx.fp as u64 + 24064, 48);
						v201 = (l64(v196)[first(&v166)] as u64);
						v203 = eq64(v196, splat64(v201 as u64));
						v204 = bic_r(v166, v203);
						v205 = (l64(v199)[first(&v166)] as u64);
						v207 = eq64(v199, splat64(v205 as u64));
						v208 = bic_r(v166, v207);
						v209 = orr_r(v204, v208);
						v210 = any(&v209);
						if v210 {
							v213 = (l64(v111)[first(&v166)] as u64);
							v214 = (words1(v190)[first(&v166)] as u32);
							i64cd8e412ca97cf5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v213, v196, v199, 5u32, v214, 2u32);
							v216 = fla(cx.fp as u64 + 34816, 48);
							cpyb((cx.fp as u64 + 24064), (cx.fp as u64 + 34816), &v166, 48);
							break 'b14;
						} else {
							v219 = (l64(v111)[first(&v166)] as u64);
							v220 = (words1(v190)[first(&v166)] as u32);
							ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v219, v201, v205, 5u32, v220, 2u32);
							v222 = (cx.fp as u64 + 34816);
							cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v222 as u64); 8], &v166, 48);
							break 'b14;
						}
					}
					cpyb((cx.fp as u64 + 22528), (cx.fp as u64 + 24064), &v166, 48);
					(v227, v228, v229) = (v166, splat(0u32 as u32), splat(0u32 as u32));
					'l15: loop {
						'b20: {
							v230 = any(&v227);
							if v230 {
								v243 = clt_r(v228, v192);
								v244 = and_r(v227, v243);
								v245 = any(&v244);
								if v245 {
									'b25: {
										v248 = (l64(v172)[first(&v244)] as u64);
										v249 = (l64(v181)[first(&v244)] as u64);
										v250 = (l64(v184)[first(&v244)] as u64);
										v251 = (words1(v228)[first(&v244)] as u32);
										v252 = (words1(v188)[first(&v244)] as u32);
										v253 = (words1(v190)[first(&v244)] as u32);
										v254 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v244, v248, v249, v250, v251, v252, v253);
										v255 = (v254 != 4294967295u32);
										if v255 {
											v258 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v244, v248, v249, v250, v251, v252);
											v259 = bsl_r(v244, v258, splat(if v255 { u32::MAX } else { 0 }));
											v262 = v259;
											break 'b25;
										} else {
											v262 = splat(if v255 { u32::MAX } else { 0 });
											break 'b25;
										}
									}
									v263 = v262;
									v264 = and_r(v244, v263);
									v266 = bsl_r(v264, add_r(v229, splat(1u32 as u32)), v229);
									v267 = bic_r(v244, v165);
									v268 = any(&v267);
									if v268 {
										v271 = bsl_r(v267, add_r(v228, splat(1u32 as u32)), v228);
										(v227, v228, v229) = (v267, v271, v266);
										continue 'l15;
									} else {
										v232 = v266;
										break 'b20;
									}
								} else {
									v232 = v229;
									break 'b20;
								}
							} else {
								v232 = v229;
								break 'b20;
							}
						}
						'b26: {
							v233 = lda_u32(v194, v166);
							v234 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v88, v233);
							v236 = lda_u32(add64(v234, splat64(320u64 as u64)), v166);
							v237 = cgt_r(v232, splat(0u32 as u32));
							v238 = v237;
							v239 = and_r(v166, v238);
							v240 = any(&v239);
							if v240 {
								v277 = cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(v236, v232))), R([vdupq_n_u32(0); 1]));
								v278 = (l64(v127)[first(&v239)] as u64);
								v279 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v239, v278, 14u32, v277);
								v281 = bsl_r(v239, ceq_r(v279, R([vdupq_n_u32(0); 1])), v237);
								v284 = v281;
								break 'b26;
							} else {
								v284 = v237;
								break 'b26;
							}
						}
						v285 = v284;
						v286 = and_r(v166, v285);
						v287 = orr_r(v165, v286);
						v288 = bic_r(v166, v287);
						v289 = any(&v288);
						if v289 {
							'b34: {
								v291 = lda_u32(v194, v288);
								v292 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v288, v88, v291);
								v294 = lda_u32(add64(v292, splat64(352u64 as u64)), v288);
								v295 = cne_r(v294, splat(0u32 as u32));
								v296 = v295;
								v297 = and_r(v288, v296);
								v298 = add64(v292, splat64(360u64 as u64));
								v299 = lda_u32(v298, v297);
								v302 = and_r(v295, ceq_r(v299, splat(0u32 as u32)));
								v303 = and_r(v288, v302);
								v304 = any(&v303);
								if v304 {
									(v313, v314, v315, v316, v317, v318) = (v303, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
									'l33: loop {
										'b41: {
											v319 = any(&v313);
											if v319 {
												v327 = clt_r(v314, splat(8u32 as u32));
												v328 = and_r(v313, v327);
												v329 = any(&v328);
												if v329 {
													'b50: {
														v333 = add_r(mul_r(v190, splat(8u32 as u32)), v314);
														v335 = lda_u32(add64(v181, splat64(324u64 as u64)), v328);
														v341 = lda_u32(add64(v181, cat_w(add_r(add_r(v335, mul_r(splat(128u32 as u32), v333)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v328);
														v343 = bsl_r(v328, cne_r(v341, splat(0u32 as u32)), v315);
														v345 = ceq_r(v343, R([vdupq_n_u32(0); 1]));
														v346 = and_r(v328, v345);
														v347 = bic_r(v328, v346);
														v348 = bic_r(v347, v287);
														v349 = any(&v348);
														if v349 {
															v352 = bsl_r(v348, splat(if true { u32::MAX } else { 0 }), v316);
															v357 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(5u32 as u32), v314), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v348);
															v358 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v348, v88, v357);
															v360 = lda_u32(add64(v358, splat64(328u64 as u64)), v348);
															v362 = bsl_r(v348, ceq_r(v360, splat(810440018u32 as u32)), v317);
															v363 = v362;
															v364 = and_r(v348, v363);
															v366 = lda_u32(add64(v358, splat64(332u64 as u64)), v364);
															v368 = bsl_r(v364, add_r(v318, v366), v318);
															(v371, v372, v373) = (v352, v362, v368);
															break 'b50;
														} else {
															(v371, v372, v373) = (v316, v317, v318);
															break 'b50;
														}
													}
													v374 = bic_r(v328, v287);
													v375 = any(&v374);
													if v375 {
														v378 = bsl_r(v374, add_r(v314, splat(1u32 as u32)), v314);
														(v313, v314, v315, v316, v317, v318) = (v374, v378, v343, v371, v372, v373);
														continue 'l33;
													} else {
														(v321, v322) = (v373, v371);
														break 'b41;
													}
												} else {
													(v321, v322) = (v318, v316);
													break 'b41;
												}
											} else {
												(v321, v322) = (v318, v316);
												break 'b41;
											}
										}
										v323 = bic_r(v303, v287);
										v324 = any(&v323);
										if v324 {
											(v383, v384, v385, v386, v387, v388) = (v323, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v321);
											'l51: loop {
												'b64: {
													v389 = any(&v383);
													if v389 {
														v397 = lda_u32(add64(v181, splat64(320u64 as u64)), v383);
														v398 = bsl_r(v383, v397, v385);
														v400 = clt_r(v384, v398);
														v401 = and_r(v383, v400);
														v402 = any(&v401);
														if v402 {
															'b81: {
																v405 = mul_r(splat(8u32 as u32), v384);
																v411 = lda_u32(add64(v181, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v405, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v401);
																v412 = bsl_r(v401, v411, v386);
																v413 = cne_r(v412, splat(4294967295u32 as u32));
																v414 = v413;
																v415 = and_r(v401, v414);
																v418 = and_r(v413, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v412.0[r], vdupq_n_s32(-3)))), v190));
																v419 = v418;
																v420 = and_r(v401, v419);
																v421 = any(&v420);
																if v421 {
																	v425 = lda_u32(add64(v181, splat64(324u64 as u64)), v420);
																	v431 = lda_u32(add64(v181, cat_w(add_r(add_r(v425, mul_r(splat(128u32 as u32), v412)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v420);
																	v433 = bsl_r(v420, cne_r(v431, splat(0u32 as u32)), v418);
																	v436 = v433;
																	break 'b81;
																} else {
																	v436 = v418;
																	break 'b81;
																}
															}
															'b103: {
																v437 = v436;
																v438 = and_r(v401, v437);
																v439 = any(&v438);
																if v439 {
																	v446 = lda_u32(add64(v181, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v405, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v438);
																	v447 = bsl_r(v438, v446, v387);
																	v448 = i222c47861c161e09(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v438, v88, v447);
																	v450 = bsl_r(v438, add_r(v388, v448), v388);
																	(v453, v454) = (v447, v450);
																	break 'b103;
																} else {
																	(v453, v454) = (v387, v388);
																	break 'b103;
																}
															}
															v455 = bic_r(v401, v287);
															v456 = any(&v455);
															if v456 {
																v459 = bsl_r(v455, add_r(v384, splat(1u32 as u32)), v384);
																(v383, v384, v385, v386, v387, v388) = (v455, v459, v398, v412, v453, v454);
																continue 'l51;
															} else {
																v391 = v454;
																break 'b64;
															}
														} else {
															v391 = v388;
															break 'b64;
														}
													} else {
														v391 = v388;
														break 'b64;
													}
												}
												v392 = v322;
												v393 = and_r(v323, v392);
												v394 = any(&v393);
												if v394 {
													(v464, v465) = (v393, splat(16u32 as u32));
													'l82: loop {
														'b106: {
															v466 = any(&v464);
															if v466 {
																v478 = clt_r(v465, mul_r(splat(2u32 as u32), v391));
																v479 = and_r(v464, v478);
																v480 = any(&v479);
																if v480 {
																	v484 = bsl_r(v479, mul_r(v465, splat(2u32 as u32)), v465);
																	v485 = bic_r(v479, v287);
																	(v464, v465) = (v485, v484);
																	continue 'l82;
																} else {
																	break 'b106;
																}
															} else {
																break 'b106;
															}
														}
														v468 = bic_r(v393, v287);
														v470 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v465));
														v472 = add_r(add_r(v470, splat(4u32 as u32)), splat(160u32 as u32));
														v474 = lda_u32(add64(v172, splat64(520u64 as u64)), v468);
														(v488, v489, v490, v491, v492, v493, v494, v495) = (v468, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), v472);
														'l118: loop {
															'b138: {
																v496 = any(&v488);
																if v496 {
																	v503 = clt_r(v489, v474);
																	v504 = and_r(v488, v503);
																	v505 = any(&v504);
																	if v505 {
																		v509 = lda_u32(add64(v172, splat64(524u64 as u64)), v504);
																		v514 = lda_u32(add64(v172, cat_w(add_r(v509, mul_r(splat(4u32 as u32), v489)), R([vdupq_n_u32(0); 1]))), v504);
																		v515 = bsl_r(v504, v514, v490);
																		v517 = lda_u32(add64(v172, splat64(488u64 as u64)), v504);
																		v522 = lda_u32(add64(v172, cat_w(add_r(v517, mul_r(splat(4u32 as u32), v515)), R([vdupq_n_u32(0); 1]))), v504);
																		v523 = bsl_r(v504, v522, v491);
																		v527 = lda_u32(add64(v172, cat_w(add_r(v523, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v504);
																		(v530, v531, v532, v533, v534, v535) = (v504, splat(1u32 as u32), v492, v493, v494, v495);
																		'l144: loop {
																			'b163: {
																				v536 = any(&v530);
																				if v536 {
																					v546 = clt_r(v531, v527);
																					v547 = and_r(v530, v546);
																					v548 = any(&v547);
																					if v548 {
																						'b186: {
																							v551 = (l64(v172)[first(&v547)] as u64);
																							v552 = (l64(v181)[first(&v547)] as u64);
																							v553 = (words1(v190)[first(&v547)] as u32);
																							v554 = (words1(v489)[first(&v547)] as u32);
																							v555 = (words1(v531)[first(&v547)] as u32);
																							v556 = i00e2657134b7a0de(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v547, v551, v552, v553, v554, v555);
																							if ((v556 == 0u32)) {
																								(v566, v567, v568, v569) = (v532, v533, v534, v535);
																								break 'b186;
																							} else {
																								v561 = ica87b559975af0f4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v547, v551, v552, v553, v554, v555, v556);
																								if ((!v561)) {
																									(v566, v567, v568, v569) = (v532, v533, v534, v535);
																									break 'b186;
																								} else {
																									if v548 {
																										v579 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(((v556.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64)) as u64)), v547);
																										v580 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v547, v88, v579);
																										v582 = lda_u32(add64(v580, splat64(328u64 as u64)), v547);
																										v584 = bsl_r(v547, ceq_r(v582, splat(810440018u32 as u32)), v532);
																										v585 = v584;
																										v586 = and_r(v547, v585);
																										v587 = bic_r(v547, v585);
																										v589 = lda_u32(add64(v580, splat64(332u64 as u64)), v586);
																										v591 = bsl_r(v587, splat(0u32 as u32), bsl_r(v586, v589, v533));
																										(v594, v595) = (v547, splat(16u32 as u32));
																										'l201: loop {
																											'b214: {
																												v596 = any(&v594);
																												if v596 {
																													v608 = clt_r(v595, mul_r(splat(2u32 as u32), v591));
																													v609 = and_r(v594, v608);
																													v610 = any(&v609);
																													if v610 {
																														v614 = bsl_r(v609, mul_r(v595, splat(2u32 as u32)), v595);
																														v615 = bic_r(v609, v287);
																														(v594, v595) = (v615, v614);
																														continue 'l201;
																													} else {
																														break 'b214;
																													}
																												} else {
																													break 'b214;
																												}
																											}
																											v598 = bic_r(v547, v287);
																											v600 = bsl_r(v598, add_r(v534, splat(1u32 as u32)), v534);
																											v604 = bsl_r(v598, add_r(v535, mul_r(splat(4u32 as u32), add_r(v595, v591))), v535);
																											(v566, v567, v568, v569) = (v584, v591, v600, v604);
																											break 'b186;
																										}
																									} else {
																										(v566, v567, v568, v569) = (v532, v533, v534, v535);
																										break 'b186;
																									}
																								}
																							}
																						}
																						v570 = bic_r(v547, v287);
																						v571 = any(&v570);
																						if v571 {
																							v619 = bsl_r(v570, add_r(v531, splat(1u32 as u32)), v531);
																							(v530, v531, v532, v533, v534, v535) = (v570, v619, v566, v567, v568, v569);
																							continue 'l144;
																						} else {
																							(v538, v539, v540, v541) = (v566, v567, v568, v569);
																							break 'b163;
																						}
																					} else {
																						(v538, v539, v540, v541) = (v532, v533, v534, v535);
																						break 'b163;
																					}
																				} else {
																					(v538, v539, v540, v541) = (v532, v533, v534, v535);
																					break 'b163;
																				}
																			}
																			v542 = bic_r(v504, v287);
																			v543 = any(&v542);
																			if v543 {
																				v623 = bsl_r(v542, add_r(v489, splat(1u32 as u32)), v489);
																				(v488, v489, v490, v491, v492, v493, v494, v495) = (v542, v623, v515, v523, v538, v539, v540, v541);
																				continue 'l118;
																			} else {
																				(v498, v499) = (v540, v541);
																				break 'b138;
																			}
																		}
																	} else {
																		(v498, v499) = (v494, v495);
																		break 'b138;
																	}
																} else {
																	(v498, v499) = (v494, v495);
																	break 'b138;
																}
															}
															v500 = any(&v468);
															if v500 {
																'b164: {
																	v627 = cgt_r(v498, splat(8u32 as u32));
																	v628 = and_r(v468, v627);
																	v629 = any(&v628);
																	if v629 {
																		{ let a = l64(add64(v292, splat64(324u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v628); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																		v634 = add64(v127, splat64(360u64 as u64));
																		sta_u32(v634, v628, splat(((2147483648u32 | 5u32)) as u32));
																		v637 = orr_r(v287, v628);
																		v640 = v637;
																		break 'b164;
																	} else {
																		v640 = v287;
																		break 'b164;
																	}
																}
																v641 = bic_r(v468, v640);
																v642 = any(&v641);
																if v642 {
																	v644 = cat_w(v499, R([vdupq_n_u32(0); 1]));
																	v645 = (l64(v127)[first(&v641)] as u64);
																	v646 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v641, v645, 15u32, v644);
																	v648 = ceq_r(v646, R([vdupq_n_u32(0); 1]));
																	v649 = and_r(v641, v648);
																	v650 = orr_r(v640, v649);
																	v651 = bic_r(v641, v650);
																	v652 = any(&v651);
																	if v652 {
																		v655 = lda_u32(v197, v651);
																		v656 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v651, v88, v655);
																		(v659, v660) = (v651, splat(0u32 as u32));
																		'l199: loop {
																			'b210: {
																				v661 = any(&v659);
																				if v661 {
																					v670 = clt_r(v660, v465);
																					v671 = and_r(v659, v670);
																					v672 = any(&v671);
																					if v672 {
																						sta_u32(add64(v656, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v660)), R([vdupq_n_u32(0); 1]))), v671, splat(0u32 as u32));
																						v680 = bic_r(v671, v650);
																						v681 = any(&v680);
																						if v681 {
																							v685 = bsl_r(v680, add_r(v660, splat(1u32 as u32)), v660);
																							(v659, v660) = (v680, v685);
																							continue 'l199;
																						} else {
																							break 'b210;
																						}
																					} else {
																						break 'b210;
																					}
																				} else {
																					break 'b210;
																				}
																			}
																			sta_u32(add64(v656, splat64(320u64 as u64)), v651, v465);
																			sta_u32(add64(v656, cat_w(v470, R([vdupq_n_u32(0); 1]))), v651, v498);
																			(v688, v689, v690, v691, v692, v693, v694, v695, v696) = (v651, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v472);
																			'l217: loop {
																				'b224: {
																					v697 = any(&v688);
																					if v697 {
																						v701 = clt_r(v689, v474);
																						v702 = and_r(v688, v701);
																						v703 = any(&v702);
																						if v703 {
																							v707 = lda_u32(add64(v172, splat64(524u64 as u64)), v702);
																							v712 = lda_u32(add64(v172, cat_w(add_r(v707, mul_r(splat(4u32 as u32), v689)), R([vdupq_n_u32(0); 1]))), v702);
																							v713 = bsl_r(v702, v712, v690);
																							v715 = lda_u32(add64(v172, splat64(488u64 as u64)), v702);
																							v720 = lda_u32(add64(v172, cat_w(add_r(v715, mul_r(splat(4u32 as u32), v713)), R([vdupq_n_u32(0); 1]))), v702);
																							v721 = bsl_r(v702, v720, v691);
																							v725 = lda_u32(add64(v172, cat_w(add_r(v721, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v702);
																							(v728, v729, v730, v731, v732, v733, v734) = (v702, splat(1u32 as u32), v692, v693, v694, v695, v696);
																							'l225: loop {
																								'b232: {
																									v735 = any(&v728);
																									if v735 {
																										v746 = clt_r(v729, v725);
																										v747 = and_r(v728, v746);
																										v748 = any(&v747);
																										if v748 {
																											'b237: {
																												v751 = (l64(v172)[first(&v747)] as u64);
																												v752 = (l64(v181)[first(&v747)] as u64);
																												v753 = (words1(v190)[first(&v747)] as u32);
																												v754 = (words1(v689)[first(&v747)] as u32);
																												v755 = (words1(v729)[first(&v747)] as u32);
																												v756 = i00e2657134b7a0de(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v747, v751, v752, v753, v754, v755);
																												if ((v756 == 0u32)) {
																													(v766, v767, v768, v769, v770) = (v730, v731, v732, v733, v734);
																													break 'b237;
																												} else {
																													v761 = ica87b559975af0f4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v747, v751, v752, v753, v754, v755, v756);
																													if ((!v761)) {
																														(v766, v767, v768, v769, v770) = (v730, v731, v732, v733, v734);
																														break 'b237;
																													} else {
																														if v748 {
																															v774 = v756.wrapping_sub(1u32);
																															v775 = (v774 & 255u32);
																															v776 = bsl_r(v747, v470, v730);
																															v777 = add_r(v776, splat(4u32 as u32));
																															v779 = add_r(v777, mul_r(splat(20u32 as u32), v731));
																															v784 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(v775) as u64)).wrapping_mul(4u64)) as u64)), v747);
																															v785 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v747, v88, v784);
																															v787 = lda_u32(add64(v785, splat64(328u64 as u64)), v747);
																															v789 = bsl_r(v747, ceq_r(v787, splat(810440018u32 as u32)), v732);
																															v790 = v789;
																															v791 = and_r(v747, v790);
																															v792 = bic_r(v747, v790);
																															v794 = lda_u32(add64(v785, splat64(332u64 as u64)), v791);
																															v796 = bsl_r(v792, splat(0u32 as u32), bsl_r(v791, v794, v733));
																															(v799, v800) = (v747, splat(16u32 as u32));
																															'l244: loop {
																																'b249: {
																																	v801 = any(&v799);
																																	if v801 {
																																		v830 = clt_r(v800, mul_r(splat(2u32 as u32), v796));
																																		v831 = and_r(v799, v830);
																																		v832 = any(&v831);
																																		if v832 {
																																			v836 = bsl_r(v831, mul_r(v800, splat(2u32 as u32)), v800);
																																			v837 = bic_r(v831, v650);
																																			(v799, v800) = (v837, v836);
																																			continue 'l244;
																																		} else {
																																			break 'b249;
																																		}
																																	} else {
																																		break 'b249;
																																	}
																																}
																																v803 = bic_r(v747, v650);
																																sta_u32(add64(v656, cat_w(add_r(v779, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v803, splat(v775 as u32));
																																v810 = add64(v656, cat_w(add_r(v779, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
																																sta_u32(v810, v803, splat(v774.wrapping_shr(8u32 as u32) as u32));
																																sta_u32(add64(v656, cat_w(add_r(v779, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v803, v800);
																																sta_u32(add64(v656, cat_w(add_r(v779, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v803, v734);
																																v823 = add64(v656, cat_w(add_r(v779, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
																																sta_u32(v823, v803, add_r(v734, mul_r(splat(4u32 as u32), v800)));
																																(v840, v841) = (v803, splat(0u32 as u32));
																																'l250: loop {
																																	'b255: {
																																		v842 = any(&v840);
																																		if v842 {
																																			v852 = clt_r(v841, v800);
																																			v853 = and_r(v840, v852);
																																			v854 = any(&v853);
																																			if v854 {
																																				sta_u32(add64(v656, cat_w(add_r(v734, mul_r(splat(4u32 as u32), v841)), R([vdupq_n_u32(0); 1]))), v853, splat(0u32 as u32));
																																				v862 = bic_r(v853, v650);
																																				v863 = any(&v862);
																																				if v863 {
																																					v867 = bsl_r(v862, add_r(v841, splat(1u32 as u32)), v841);
																																					(v840, v841) = (v862, v867);
																																					continue 'l250;
																																				} else {
																																					break 'b255;
																																				}
																																			} else {
																																				break 'b255;
																																			}
																																		} else {
																																			break 'b255;
																																		}
																																	}
																																	v847 = bsl_r(v803, add_r(v734, mul_r(splat(4u32 as u32), add_r(v800, v796))), v734);
																																	v849 = bsl_r(v803, add_r(v731, splat(1u32 as u32)), v731);
																																	(v766, v767, v768, v769, v770) = (v776, v849, v789, v796, v847);
																																	break 'b237;
																																}
																															}
																														} else {
																															(v766, v767, v768, v769, v770) = (v730, v731, v732, v733, v734);
																															break 'b237;
																														}
																													}
																												}
																											}
																											v771 = bic_r(v747, v650);
																											v772 = any(&v771);
																											if v772 {
																												v871 = bsl_r(v771, add_r(v729, splat(1u32 as u32)), v729);
																												(v728, v729, v730, v731, v732, v733, v734) = (v771, v871, v766, v767, v768, v769, v770);
																												continue 'l225;
																											} else {
																												(v737, v738, v739, v740, v741) = (v766, v767, v768, v769, v770);
																												break 'b232;
																											}
																										} else {
																											(v737, v738, v739, v740, v741) = (v730, v731, v732, v733, v734);
																											break 'b232;
																										}
																									} else {
																										(v737, v738, v739, v740, v741) = (v730, v731, v732, v733, v734);
																										break 'b232;
																									}
																								}
																								v742 = bic_r(v702, v650);
																								v743 = any(&v742);
																								if v743 {
																									v875 = bsl_r(v742, add_r(v689, splat(1u32 as u32)), v689);
																									(v688, v689, v690, v691, v692, v693, v694, v695, v696) = (v742, v875, v713, v721, v737, v738, v739, v740, v741);
																									continue 'l217;
																								} else {
																									break 'b224;
																								}
																							}
																						} else {
																							break 'b224;
																						}
																					} else {
																						break 'b224;
																					}
																				}
																				if v652 {
																					sta_u32(v298, v651, v465);
																					v309 = v650;
																					break 'b34;
																				} else {
																					v309 = v650;
																					break 'b34;
																				}
																			}
																		}
																	} else {
																		v309 = v650;
																		break 'b34;
																	}
																} else {
																	v309 = v640;
																	break 'b34;
																}
															} else {
																v309 = v287;
																break 'b34;
															}
														}
													}
												} else {
													v309 = v287;
													break 'b34;
												}
											}
										} else {
											v309 = v287;
											break 'b34;
										}
									}
								} else {
									v309 = v287;
									break 'b34;
								}
							}
							v310 = bic_r(v288, v309);
							v311 = any(&v310);
							if v311 {
								'b49: {
									if v311 {
										(v883, v884, v885) = (0u32, splat(v54 as u32), splat64(0u64 as u64));
										'l48: loop {
											(v891, v892, v893) = (v310, splat(0u32 as u32), splat(0u32 as u32));
											'l52: loop {
												'b67: {
													v894 = any(&v891);
													if v894 {
														v905 = clt_r(v892, v192);
														v906 = and_r(v891, v905);
														v907 = any(&v906);
														if v907 {
															'b83: {
																v910 = (words1(v188)[first(&v906)] as u32);
																v911 = (words1(v190)[first(&v906)] as u32);
																v912 = i50bb2028de88e1c5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v906, splat64(v88 as u64), v172, v175, v178, v181, v193, v184, v187, v892, v910, v911);
																v913 = cne_r(v912, splat(4294967295u32 as u32));
																v914 = v913;
																v915 = and_r(v906, v914);
																v916 = any(&v915);
																if v916 {
																	v919 = (words1(v188)[first(&v915)] as u32);
																	v920 = ie41c9cd9809bdabb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v915, v172, v181, v184, v892, v919);
																	v922 = bsl_r(v915, ceq_r(v920, splat(v883 as u32)), v913);
																	v925 = v922;
																	break 'b83;
																} else {
																	v925 = v913;
																	break 'b83;
																}
															}
															'b107: {
																v926 = v925;
																v927 = and_r(v906, v926);
																v928 = any(&v927);
																if v928 {
																	v930 = (l64(v187)[first(&v927)] as u64);
																	v931 = (words1(v912)[first(&v927)] as u32);
																	v932 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v927, v930, v931);
																	v934 = bsl_r(v927, add_r(v893, splat(v932 as u32)), v893);
																	v937 = v934;
																	break 'b107;
																} else {
																	v937 = v893;
																	break 'b107;
																}
															}
															v938 = bic_r(v906, v309);
															v939 = any(&v938);
															if v939 {
																v942 = bsl_r(v938, add_r(v892, splat(1u32 as u32)), v892);
																(v891, v892, v893) = (v938, v942, v937);
																continue 'l52;
															} else {
																v896 = v937;
																break 'b67;
															}
														} else {
															v896 = v893;
															break 'b67;
														}
													} else {
														v896 = v893;
														break 'b67;
													}
												}
												'b85: {
													v898 = ceq_r(v896, splat(0u32 as u32));
													v899 = and_r(v310, v898);
													v900 = bic_r(v310, v899);
													v901 = bic_r(v900, v309);
													v902 = any(&v901);
													if v902 {
														v949 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(v883) as u64)).wrapping_mul(4u64)) as u64)), v901);
														v950 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v901, v88, v949);
														v951 = (words1(v896)[first(&v901)] as u32);
														v952 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v901, v950, v951);
														v954 = ceq_r(v952, splat(4294967295u32 as u32));
														v955 = and_r(v901, v954);
														v956 = bic_r(v901, v954);
														v958 = bsl_r(v956, v952, bsl_r(v955, splat(268435455u32 as u32), v884));
														(v964, v965, v966, v967) = (v901, splat(0u32 as u32), v958, v885);
														'l84: loop {
															v968 = any(&v964);
															if v968 {
																v971 = clt_r(v965, v192);
																v972 = and_r(v964, v971);
																v973 = any(&v972);
																if v973 {
																	'b131: {
																		v976 = (words1(v188)[first(&v972)] as u32);
																		v977 = (words1(v190)[first(&v972)] as u32);
																		v978 = i50bb2028de88e1c5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v972, splat64(v88 as u64), v172, v175, v178, v181, v193, v184, v187, v965, v976, v977);
																		v979 = ceq_r(v978, splat(4294967295u32 as u32));
																		v980 = v979;
																		v981 = bic_r(v972, v980);
																		v982 = any(&v981);
																		if v982 {
																			v985 = (words1(v188)[first(&v981)] as u32);
																			v986 = ie41c9cd9809bdabb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v981, v172, v181, v184, v965, v985);
																			v988 = bsl_r(v981, cne_r(v986, splat(v883 as u32)), v979);
																			v991 = v988;
																			break 'b131;
																		} else {
																			v991 = v979;
																			break 'b131;
																		}
																	}
																	'b147: {
																		v992 = v991;
																		v993 = bic_r(v972, v992);
																		v994 = any(&v993);
																		if v994 {
																			v996 = (l64(v187)[first(&v993)] as u64);
																			v997 = (words1(v978)[first(&v993)] as u32);
																			v998 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v993, v996, v997);
																			v1000 = bsl_r(v993, splat(if ((v998 == 0u32)) { u32::MAX } else { 0 }), v991);
																			v1003 = v1000;
																			break 'b147;
																		} else {
																			v1003 = v991;
																			break 'b147;
																		}
																	}
																	'b167: {
																		v1004 = v1003;
																		v1005 = and_r(v972, v1004);
																		v1006 = bic_r(v972, v1005);
																		v1007 = bic_r(v1006, v309);
																		v1008 = any(&v1007);
																		if v1008 {
																			sta_u32(add64(v187, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v978), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1007, v966);
																			v1018 = cne_r(v966, splat(268435455u32 as u32));
																			v1019 = and_r(v1007, v1018);
																			v1020 = any(&v1019);
																			if v1020 {
																				v1028 = (l64(v187)[first(&v1019)] as u64);
																				v1029 = (words1(v978)[first(&v1019)] as u32);
																				v1030 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1019, v1028, v1029);
																				v1032 = bsl_r(v1019, add_r(v966, splat(v1030 as u32)), v966);
																				v1033 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1019, v1028, v1029);
																				v1036 = bsl_w(v1019, add64(v967, splat64(((v1033 as u64)) as u64)), v967);
																				(v1023, v1024) = (v1032, v1036);
																				break 'b167;
																			} else {
																				(v1023, v1024) = (v966, v967);
																				break 'b167;
																			}
																		} else {
																			(v1023, v1024) = (v966, v967);
																			break 'b167;
																		}
																	}
																	v1025 = bic_r(v972, v309);
																	v1026 = any(&v1025);
																	if v1026 {
																		v1040 = bsl_r(v1025, add_r(v965, splat(1u32 as u32)), v965);
																		(v964, v965, v966, v967) = (v1025, v1040, v1023, v1024);
																		continue 'l84;
																	} else {
																		(v961, v962) = (v958, v1024);
																		break 'b85;
																	}
																} else {
																	(v961, v962) = (v958, v967);
																	break 'b85;
																}
															} else {
																(v961, v962) = (v958, v967);
																break 'b85;
															}
														}
													} else {
														(v961, v962) = (v884, v885);
														break 'b85;
													}
												}
												if v311 {
													v1043 = v883.wrapping_add(1u32);
													if v311 {
														if ((v1043 < 8u32)) {
															(v883, v884, v885) = (v1043, v961, v962);
															continue 'l48;
														} else {
															v887 = v962;
															break 'b49;
														}
													} else {
														v887 = v962;
														break 'b49;
													}
												} else {
													v887 = v962;
													break 'b49;
												}
											}
										}
									} else {
										v887 = splat64(0u64 as u64);
										break 'b49;
									}
								}
								if v311 {
									(v1053, v1054, v1055, v1056, v1057) = (v310, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), v236);
									'l61: loop {
										'b80: {
											v1058 = any(&v1053);
											if v1058 {
												v1063 = clt_r(v1054, v192);
												v1064 = and_r(v1053, v1063);
												v1065 = any(&v1064);
												if v1065 {
													'b100: {
														v1068 = (l64(v172)[first(&v1064)] as u64);
														v1069 = (l64(v181)[first(&v1064)] as u64);
														v1070 = (l64(v184)[first(&v1064)] as u64);
														v1071 = (words1(v1054)[first(&v1064)] as u32);
														v1072 = (words1(v188)[first(&v1064)] as u32);
														v1073 = (words1(v190)[first(&v1064)] as u32);
														v1074 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1064, v1068, v1069, v1070, v1071, v1072, v1073);
														v1075 = (v1074 == 4294967295u32);
														if v1075 {
															v1083 = splat(if v1075 { u32::MAX } else { 0 });
															break 'b100;
														} else {
															v1079 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1064, v1068, v1069, v1070, v1071, v1072);
															v1081 = bsl_r(v1064, ceq_r(v1079, R([vdupq_n_u32(0); 1])), splat(if v1075 { u32::MAX } else { 0 }));
															v1083 = v1081;
															break 'b100;
														}
													}
													'b125: {
														v1084 = v1083;
														v1085 = and_r(v1064, v1084);
														v1086 = bic_r(v1064, v1085);
														v1087 = bic_r(v1086, v309);
														v1088 = any(&v1087);
														if v1088 {
															v1091 = lda_u32(add64(v184, splat64(324u64 as u64)), v1087);
															v1092 = bsl_r(v1087, v1091, v1055);
															v1097 = bsl_r(v1087, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1092, v1054), splat(3u32 as u32)))), v1056);
															v1099 = add64(v184, cat_w(v1097, R([vdupq_n_u32(0); 1])));
															sta_u32(v1099, v1087, orr_r(splat(1610612736u32 as u32), v1057));
															v1103 = bsl_r(v1087, add_r(v1057, splat(1u32 as u32)), v1057);
															(v1106, v1107, v1108) = (v1092, v1097, v1103);
															break 'b125;
														} else {
															(v1106, v1107, v1108) = (v1055, v1056, v1057);
															break 'b125;
														}
													}
													v1109 = bic_r(v1064, v309);
													v1110 = any(&v1109);
													if v1110 {
														v1113 = bsl_r(v1109, add_r(v1054, splat(1u32 as u32)), v1054);
														(v1053, v1054, v1055, v1056, v1057) = (v1109, v1113, v1106, v1107, v1108);
														continue 'l61;
													} else {
														v1060 = v1108;
														break 'b80;
													}
												} else {
													v1060 = v1057;
													break 'b80;
												}
											} else {
												v1060 = v1057;
												break 'b80;
											}
										}
										if v311 {
											'b115: {
												sta_u32(add64(v292, splat64(320u64 as u64)), v310, v1060);
												if v311 {
													(v1120, v1121, v1122, v1123, v1124) = (0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v887);
													'l114: loop {
														(v1130, v1131, v1132) = (v310, splat(0u32 as u32), splat(0u32 as u32));
														'l126: loop {
															'b143: {
																v1133 = any(&v1130);
																if v1133 {
																	v1144 = clt_r(v1131, v192);
																	v1145 = and_r(v1130, v1144);
																	v1146 = any(&v1145);
																	if v1146 {
																		'b158: {
																			v1149 = (l64(v172)[first(&v1145)] as u64);
																			v1150 = (l64(v181)[first(&v1145)] as u64);
																			v1151 = (l64(v184)[first(&v1145)] as u64);
																			v1152 = (words1(v1131)[first(&v1145)] as u32);
																			v1153 = (words1(v188)[first(&v1145)] as u32);
																			v1154 = (words1(v190)[first(&v1145)] as u32);
																			v1155 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1145, v1149, v1150, v1151, v1152, v1153, v1154);
																			v1156 = (v1155 == v1120);
																			if v1156 {
																				v1159 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1145, v1149, v1150, v1151, v1152, v1153);
																				v1161 = bsl_r(v1145, ceq_r(v1159, R([vdupq_n_u32(0); 1])), splat(if v1156 { u32::MAX } else { 0 }));
																				v1164 = v1161;
																				break 'b158;
																			} else {
																				v1164 = splat(if v1156 { u32::MAX } else { 0 });
																				break 'b158;
																			}
																		}
																		v1165 = v1164;
																		v1166 = and_r(v1145, v1165);
																		v1168 = bsl_r(v1166, add_r(v1132, splat(1u32 as u32)), v1132);
																		v1169 = bic_r(v1145, v309);
																		v1170 = any(&v1169);
																		if v1170 {
																			v1173 = bsl_r(v1169, add_r(v1131, splat(1u32 as u32)), v1131);
																			(v1130, v1131, v1132) = (v1169, v1173, v1168);
																			continue 'l126;
																		} else {
																			v1135 = v1168;
																			break 'b143;
																		}
																	} else {
																		v1135 = v1132;
																		break 'b143;
																	}
																} else {
																	v1135 = v1132;
																	break 'b143;
																}
															}
															'b160: {
																v1137 = ceq_r(v1135, splat(0u32 as u32));
																v1138 = and_r(v310, v1137);
																v1139 = bic_r(v310, v1138);
																v1140 = bic_r(v1139, v309);
																v1141 = any(&v1140);
																if v1141 {
																	v1180 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(v1120) as u64)).wrapping_mul(4u64)) as u64)), v1140);
																	v1181 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1140, v88, v1180);
																	v1182 = (words1(v1135)[first(&v1140)] as u32);
																	v1183 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1140, v1181, v1182);
																	v1185 = ceq_r(v1183, splat(4294967295u32 as u32));
																	v1186 = and_r(v1140, v1185);
																	v1187 = bic_r(v1140, v1185);
																	v1189 = bsl_r(v1187, v1183, bsl_r(v1186, splat(268435455u32 as u32), v1121));
																	(v1197, v1198, v1199, v1200, v1201, v1202) = (v1140, splat(0u32 as u32), v1122, v1123, v1189, v1124);
																	'l159: loop {
																		v1203 = any(&v1197);
																		if v1203 {
																			v1206 = clt_r(v1198, v192);
																			v1207 = and_r(v1197, v1206);
																			v1208 = any(&v1207);
																			if v1208 {
																				'b200: {
																					v1211 = (l64(v172)[first(&v1207)] as u64);
																					v1212 = (l64(v181)[first(&v1207)] as u64);
																					v1213 = (l64(v184)[first(&v1207)] as u64);
																					v1214 = (words1(v1198)[first(&v1207)] as u32);
																					v1215 = (words1(v188)[first(&v1207)] as u32);
																					v1216 = (words1(v190)[first(&v1207)] as u32);
																					v1217 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1207, v1211, v1212, v1213, v1214, v1215, v1216);
																					v1218 = (v1217 != v1120);
																					if v1218 {
																						v1225 = splat(if v1218 { u32::MAX } else { 0 });
																						break 'b200;
																					} else {
																						v1222 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1207, v1211, v1212, v1213, v1214, v1215);
																						v1223 = bsl_r(v1207, v1222, splat(if v1218 { u32::MAX } else { 0 }));
																						v1225 = v1223;
																						break 'b200;
																					}
																				}
																				'b211: {
																					v1226 = v1225;
																					v1227 = and_r(v1207, v1226);
																					v1228 = bic_r(v1207, v1227);
																					v1229 = bic_r(v1228, v309);
																					v1230 = any(&v1229);
																					if v1230 {
																						v1233 = lda_u32(add64(v184, splat64(324u64 as u64)), v1229);
																						v1234 = bsl_r(v1229, v1233, v1199);
																						v1239 = bsl_r(v1229, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1234, v1198), splat(3u32 as u32)))), v1200);
																						v1241 = add64(v184, cat_w(v1239, R([vdupq_n_u32(0); 1])));
																						sta_u32(v1241, v1229, orr_r(splat(1610612736u32 as u32), v1201));
																						v1245 = cne_r(v1201, splat(268435455u32 as u32));
																						v1246 = and_r(v1229, v1245);
																						v1248 = bsl_r(v1246, add_r(v1201, splat(1u32 as u32)), v1201);
																						v1250 = bsl_w(v1246, add64(v1202, splat64(1u64 as u64)), v1202);
																						(v1253, v1254, v1255, v1256) = (v1234, v1239, v1248, v1250);
																						break 'b211;
																					} else {
																						(v1253, v1254, v1255, v1256) = (v1199, v1200, v1201, v1202);
																						break 'b211;
																					}
																				}
																				v1257 = bic_r(v1207, v309);
																				v1258 = any(&v1257);
																				if v1258 {
																					v1261 = bsl_r(v1257, add_r(v1198, splat(1u32 as u32)), v1198);
																					(v1197, v1198, v1199, v1200, v1201, v1202) = (v1257, v1261, v1253, v1254, v1255, v1256);
																					continue 'l159;
																				} else {
																					(v1192, v1193, v1194, v1195) = (v1189, v1253, v1254, v1256);
																					break 'b160;
																				}
																			} else {
																				(v1192, v1193, v1194, v1195) = (v1189, v1199, v1200, v1202);
																				break 'b160;
																			}
																		} else {
																			(v1192, v1193, v1194, v1195) = (v1189, v1199, v1200, v1202);
																			break 'b160;
																		}
																	}
																} else {
																	(v1192, v1193, v1194, v1195) = (v1121, v1122, v1123, v1124);
																	break 'b160;
																}
															}
															if v311 {
																v1264 = v1120.wrapping_add(1u32);
																if v311 {
																	if ((v1264 < 8u32)) {
																		(v1120, v1121, v1122, v1123, v1124) = (v1264, v1192, v1193, v1194, v1195);
																		continue 'l114;
																	} else {
																		v1126 = v1195;
																		break 'b115;
																	}
																} else {
																	v1126 = v1195;
																	break 'b115;
																}
															} else {
																v1126 = v1195;
																break 'b115;
															}
														}
													}
												} else {
													v1126 = v887;
													break 'b115;
												}
											}
											if v311 {
												v1272 = add64(v292, splat64(344u64 as u64));
												v1273 = lda_u64(v1272, v310);
												sta_u64(v1272, v310, add64(v1273, v1126));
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
	} else {
		i1f7d0f7d4bfb19d2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, a0, a1, a2, v82, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

