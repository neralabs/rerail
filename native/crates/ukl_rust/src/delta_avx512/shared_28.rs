//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_keep`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i437944070c3275f1(cx: Cx) {
	let mut v18: R<1>;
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
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v61: u32;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v81: u32;
	let mut v85: u32;
	let mut v90: u32;
	let mut v95: u32;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v118: u32;
	let mut v99: u32;
	let mut v104: u32;
	let mut v122: u32;
	let mut v126: u64;
	let mut v129: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: u64;
	let mut v148: u32;
	let mut v149: bool;
	let mut v163: R<1>;
	let mut v160: u32;
	let mut v161: bool;
	let mut v153: u64;
	let mut v154: u32;
	let mut v155: bool;
	let mut v164: bool;
	let mut v172: R<1>;
	let mut v168: u32;
	let mut v170: R<1>;
	let mut v185: u32;
	let mut v186: u64;
	let mut v188: u64;
	let mut v180: u32;
	let mut v174: i32;
	let mut v176: R<1>;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v226: u64;
	let mut v227: u64;
	let mut v259: R<1>;
	let mut v260: u32;
	let mut v261: R<1>;
	let mut v203: u32;
	let mut v266: u32;
	let mut v208: i64;
	let mut v209: u32;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v272: R<1>;
	let mut v275: R<1>;
	let mut v238: R<1>;
	let mut v240: R<2>;
	let mut v241: u64;
	let mut v242: u64;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v280: u32;
	let mut v249: u32;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v252: u64;
	let mut v288: R<2>;
	let mut v290: u64;
	let mut v292: R<2>;
	let mut v293: u64;
	let mut v295: u64;
	let mut v296: u32;
	let mut v301: u32;
	let mut v312: u32;
	let mut v304: u32;
	let mut v305: u32;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v321: u64;
	let mut v325: R<1>;
	let mut v328: R<2>;
	let mut v331: R<1>;
	let mut v333: R<1>;
	let mut v336: R<1>;
	let mut v407: u32;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: u32;
	let mut v410: u32;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v345: u32;
	let mut v348: u32;
	let mut v349: u32;
	let mut v351: u32;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v395: u32;
	let mut v420: u32;
	let mut v422: u32;
	let mut v423: u64;
	let mut v424: u64;
	let mut v425: u32;
	let mut v365: R<2>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v434: u32;
	let mut v432: u32;
	let mut v370: bool;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v438: u32;
	let mut v441: u32;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v372: R<1>;
	let mut v373: u32;
	let mut v442: u64;
	let mut v443: u64;
	let mut v444: u64;
	let mut v446: u64;
	let mut v447: u32;
	let mut v451: bool;
	let mut v392: R<1>;
	let mut v455: u32;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: u32;
	let mut v459: bool;
	let mut v461: u32;
	let mut v464: u32;
	let mut v466: u32;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v520: u32;
	let mut v480: R<2>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: bool;
	let mut v529: u64;
	let mut v531: u32;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v499: R<2>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v487: R<1>;
	let mut v488: u32;
	let mut v540: bool;
	let mut v534: u64;
	let mut v536: u32;
	let mut v513: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: bool;
	let mut v550: u32;
	let mut v552: R<1>;
	let mut v654: u32;
	let mut v655: u32;
	let mut v656: u32;
	let mut v559: R<1>;
	let mut v563: u64;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v1243: u64;
	let mut v1244: u64;
	let mut v573: u32;
	let mut v669: u64;
	let mut v673: R<1>;
	let mut v676: R<2>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v683: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v574: u64;
	let mut v588: u32;
	let mut v694: R<1>;
	let mut v695: R<2>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v601: u32;
	let mut v700: R<2>;
	let mut v609: u32;
	let mut v704: R<1>;
	let mut v705: u32;
	let mut v718: R<1>;
	let mut v747: R<2>;
	let mut v613: u32;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v716: R<1>;
	let mut v719: R<1>;
	let mut v721: R<2>;
	let mut v724: R<2>;
	let mut v725: R<1>;
	let mut v726: u32;
	let mut v728: R<2>;
	let mut v750: R<1>;
	let mut v751: u32;
	let mut v764: R<1>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v745: R<2>;
	let mut v624: u32;
	let mut v733: u32;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v762: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: bool;
	let mut v891: R<2>;
	let mut v773: u32;
	let mut v783: R<2>;
	let mut v784: R<1>;
	let mut v895: R<1>;
	let mut v896: u32;
	let mut v909: R<1>;
	let mut v936: R<2>;
	let mut v634: u32;
	let mut v638: u32;
	let mut v639: u32;
	let mut v641: u32;
	let mut v644: u32;
	let mut v646: u32;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v907: R<1>;
	let mut v910: R<1>;
	let mut v912: R<2>;
	let mut v915: R<2>;
	let mut v916: R<1>;
	let mut v917: u32;
	let mut v939: R<1>;
	let mut v940: u32;
	let mut v953: R<1>;
	let mut v931: R<2>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v923: u32;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v951: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: bool;
	let mut v1079: u32;
	let mut v1080: R<2>;
	let mut v1081: R<1>;
	let mut v1082: u32;
	let mut v1086: u32;
	let mut v807: R<1>;
	let mut v808: u32;
	let mut v821: R<1>;
	let mut v962: u32;
	let mut v972: R<2>;
	let mut v973: R<1>;
	let mut v1089: R<1>;
	let mut v1090: u32;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v819: R<1>;
	let mut v822: R<2>;
	let mut v823: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v830: R<2>;
	let mut v831: R<1>;
	let mut v872: u32;
	let mut v847: R<2>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v856: R<2>;
	let mut v860: u32;
	let mut v836: u32;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v863: u32;
	let mut v864: u32;
	let mut v981: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v867: u64;
	let mut v868: u32;
	let mut v870: u32;
	let mut v995: R<1>;
	let mut v996: u32;
	let mut v1009: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1131: R<1>;
	let mut v1132: R<1>;
	let mut v1134: R<1>;
	let mut v1135: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1141: R<1>;
	let mut v1145: R<1>;
	let mut v1150: R<1>;
	let mut v1151: R<1>;
	let mut v1152: R<1>;
	let mut v1153: R<1>;
	let mut v883: u32;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1007: R<1>;
	let mut v1010: R<2>;
	let mut v1011: R<1>;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1018: R<2>;
	let mut v1019: R<1>;
	let mut v1060: u32;
	let mut v1035: R<2>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1044: R<2>;
	let mut v1048: u32;
	let mut v1098: u64;
	let mut v1099: u64;
	let mut v1100: u32;
	let mut v1101: u32;
	let mut v1110: u32;
	let mut v1113: R<1>;
	let mut v1114: bool;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1159: R<2>;
	let mut v1160: R<1>;
	let mut v1161: u32;
	let mut v1162: u32;
	let mut v1163: R<2>;
	let mut v1164: R<1>;
	let mut v1165: u32;
	let mut v1166: u32;
	let mut v1024: u32;
	let mut v992: R<2>;
	let mut v1051: u32;
	let mut v1052: u32;
	let mut v1122: R<1>;
	let mut v1173: R<2>;
	let mut v1178: R<1>;
	let mut v1179: bool;
	let mut v1181: R<1>;
	let mut v1182: R<1>;
	let mut v1186: R<1>;
	let mut v1190: bool;
	let mut v1235: u32;
	let mut v1055: u64;
	let mut v1056: u32;
	let mut v1058: u32;
	let mut v1125: u32;
	let mut v1195: R<1>;
	let mut v1204: u32;
	let mut v1071: u32;
	let mut v1198: u32;
	let mut v1205: R<1>;
	let mut v1206: u32;
	let mut v1207: R<1>;
	let mut v1209: R<2>;
	let mut v1211: R<1>;
	let mut v1212: R<1>;
	let mut v1219: R<1>;
	let mut v1220: bool;
	let mut v1224: u32;
	'b5: {
		v18 = R([vdupq_n_u32(u32::MAX); 1]);
		v19 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(3) as u64);
		v23 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v44 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v45 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v46 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v47 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v51 = R([vdupq_n_u32(0); 1]);
		v52 = (cx.tg as u64 + 0);
		v53 = (cx.tg as u64 + 272);
		v61 = 0u32;
		v75 = (((v22.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v77 = (((v22.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v78 = (((v22 as u64)) as *const u32).read_unaligned();
		if ((v46 != 0)) {
			v81 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v85 = (((v46.wrapping_add((((v47 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v81 >= v85)) {
				return;
			} else {
				v90 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v95 = (((v46.wrapping_add((((v47.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v90 >= v95)) {
					return;
				} else {
					v99 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v104 = (((v46.wrapping_add((((v47.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v99 >= v104)) {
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
	v109 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v110 = iota(cx.lid0);
	v111 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v112 = (cx.fp as u64 + 16896);
	v113 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v19, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45);
	v115 = (cx.fp as u64 + 54784);
	{ let f = [(v115 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v113 as u64) as *mut u8, 176); }
	{ let f = [(v113 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v112 as u64) as *mut u8, 176); }
	v118 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v24, v22, v109);
	if ((v118 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v122 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v24, v22, v118);
			v126 = v20.wrapping_add((((v118.wrapping_mul(v75) as u64)).wrapping_mul(4u64)));
			v129 = v21.wrapping_add(((v118.wrapping_mul(v77) as u64)));
			v135 = ((v118.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v136 = v23.wrapping_add(v135);
			v137 = v24.wrapping_add(v135);
			v138 = v109.wrapping_sub(v122);
			v140 = ceq_r(v110, splat(0u32 as u32));
			v141 = any(&v140);
			if v141 {
				'b17: {
					v143 = v52.wrapping_add(0u64);
					v148 = (((v136.wrapping_add((((0u32.wrapping_add(v78) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v149 = (v138 >= v148);
					if v149 {
						v163 = splat(if v149 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v160 = (((v137.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v161 = (v160 != 0u32);
							if v161 {
								v172 = splat(if v161 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v168 = (((v137.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v170 = bsl_r(v140, splat(if ((v168 != 0u32)) { u32::MAX } else { 0 }), splat(if v161 { u32::MAX } else { 0 }));
								v172 = v170;
								break 'b24;
							}
						}
						v174 = (words1(and_r(v172, splat(1)))[first(&v140)] as i32);
						v176 = bsl_r(v140, splat(if ((v174 != 0)) { u32::MAX } else { 0 }), splat(if v149 { u32::MAX } else { 0 }));
						v163 = v176;
						break 'b17;
					}
				}
				'b27: {
					v164 = (words1(v163)[first(&v140)] != 0);
					if v164 {
						v180 = 1u32;
						break 'b27;
					} else {
						v180 = 0u32;
						break 'b27;
					}
				}
				(((v143 as u64)) as *mut u32).write_unaligned(v180);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v153 = v52.wrapping_add(0u64);
		v154 = (((v153 as u64)) as *const u32).read_unaligned();
		v155 = (v154 != 0u32);
		if v155 {
			return;
		} else {
			v185 = (((v126.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v186 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v112, v185);
			v188 = (((v186.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v188 != 18446744073709551615u64)) {
				return;
			} else {
				'b32: {
					v193 = (((v126.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v194 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v112, v193);
					v196 = (((v126.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v197 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v112, v196);
					if v141 {
						if v141 {
							v226 = v197.wrapping_add(328u64);
							v227 = (((v226 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v227 as u32)))) {
								v203 = 0u32;
								'l36: loop {
									'b42: {
										v208 = (((v197.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v203)) as u64))) as u64)) as *const i64).read_unaligned();
										v209 = (v208 as u32);
										v210 = fla(cx.fp as u64 + 38400, 16);
										zro(at((cx.fp as u64 + 38400), iota(0), 16), &v140, 16);
										{ let i = words1(iota(0)); stj_u32(v140, splat(0u32 as u32), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v213 = fla(cx.fp as u64 + 38404, 16);
										{ let i = words1(iota(0)); stj_u32(v140, splat(0u32 as u32), |j| (((cx.fp as u64 + 38404)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v215 = fla(cx.fp as u64 + 38408, 16);
										{ let i = words1(iota(0)); stj_u32(v140, splat(0u32 as u32), |j| (((cx.fp as u64 + 38408)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v217 = fla(cx.fp as u64 + 38412, 16);
										{ let i = words1(iota(0)); stj_u32(v140, splat(0u32 as u32), |j| (((cx.fp as u64 + 38412)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v219 = i1c1b166ce79aa1be(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v140, v194, splat(v209 as u32), 0u32, v210);
										v221 = ceq_r(v219, splat(4294967295u32 as u32));
										v222 = and_r(v140, v221);
										v223 = bic_r(v140, v222);
										v224 = any(&v223);
										if v224 {
											{ let i = words1(v219); stj_u32(v223, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v238 = add_r(v219, splat(8u32 as u32));
											v240 = add64(splat64(v194 as u64), cat_w(v238, R([vdupq_n_u32(0); 1])));
											v241 = v194.wrapping_add(376u64);
											v242 = (((v241 as u64)) as *const u64).read_unaligned();
											{ let i = words1(v238); stj_u32(v223, splat(((v242 as u32)) as u32), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											(((v241 as u64)) as *mut u64).write_unaligned((l64(cat_w(v219, R([vdupq_n_u32(0); 1])))[last(&v223)] as u64));
											break 'b42;
										} else {
											break 'b42;
										}
									}
									if v141 {
										v249 = v203.wrapping_add(1u32);
										if v141 {
											v252 = (((v226 as u64)) as *const u64).read_unaligned();
											if ((v249 < ((v252 as u32)))) {
												v203 = v249;
												continue 'l36;
											} else {
												break 'b32;
											}
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								}
							} else {
								break 'b32;
							}
						} else {
							break 'b32;
						}
					} else {
						break 'b32;
					}
				}
				(v259, v260, v261) = (v18, 0u32, v51);
				'l35: loop {
					'b41: {
						v266 = (((base_on(&v259, (v186.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v260)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						if ((v266 == 4294967295u32)) {
							v272 = orr_r(v261, v259);
							v275 = v272;
							break 'b41;
						} else {
							v275 = v261;
							break 'b41;
						}
					}
					'b49: {
						v276 = bic_r(v259, v275);
						v277 = any(&v276);
						if v277 {
							v280 = if any(&v276) { v260.wrapping_add(1u32) } else { v260 };
							if v277 {
								if ((v280 < 9u32)) {
									(v259, v260, v261) = (v276, v280, v275);
									continue 'l35;
								} else {
									break 'b49;
								}
							} else {
								break 'b49;
							}
						} else {
							break 'b49;
						}
					}
					v269 = bic_r(v18, v275);
					v270 = any(&v269);
					if v270 {
						'b62: {
							v288 = fla(cx.fp as u64 + 37888, 176);
							cpy(at((cx.fp as u64 + 37888), iota(0), 176), [(v112 as u64); 16], &v269, 176);
							v290 = (((v129 as u64)) as *const u64).read_unaligned();
							v292 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v269, v288, splat(((v290 as u32)) as u32));
							v293 = (l64(v292)[first(&v269)] as u64);
							v295 = (((v293.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v296 = (v295 as u32);
							v301 = (((v186.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v296)) as u64))) as u64)) as *const u32).read_unaligned();
							if v270 {
								if ((0u32 < v296)) {
									(v304, v305) = (0u32, 0u32);
									'l63: loop {
										'b69: {
											v306 = add_r(splat(v304 as u32), v110);
											v307 = clt_r(v306, splat(v296 as u32));
											v308 = v307;
											v309 = and_r(v269, v308);
											v310 = any(&v309);
											if v310 {
												v321 = (l64(v292)[first(&v309)] as u64);
												v325 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v306), splat(0u32 as u32))));
												v328 = ld_u64((0u64.wrapping_add((v321 as u64))) as *const u8, ix_on(v309, v325), 1);
												v331 = icc8517db6417fbec(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v309, v194, (lo::<1, 2>(v328)));
												v333 = bsl_r(v309, ceq_r(v331, splat(4294967295u32 as u32)), v307);
												v336 = v333;
												break 'b69;
											} else {
												v336 = v307;
												break 'b69;
											}
										}
										'b75: {
											v337 = v336;
											v338 = bic_r(v269, v337);
											v339 = bsl_r(v338, splat(0u32 as u32), splat(1u32 as u32));
											v340 = and_r(v110, splat(15));
											v341 = R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-4))));
											v342 = v111.checked_div(16u32).unwrap_or(0);
											if ((v342 <= 1u32)) {
												v345 = { let v = words1(v339); let b = bits(&v269); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v348 = v345;
												break 'b75;
											} else {
												if v270 {
													'b87: {
														v351 = { let v = words1(v339); let b = bits(&v269); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v353 = ceq_r(v340, splat(0u32 as u32));
														v354 = and_r(v269, v353);
														v355 = any(&v354);
														if v355 {
															{ let i = words1(v341); stj_u32(v354, splat(v351 as u32), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b87;
														} else {
															break 'b87;
														}
													}
													v365 = fla(cx.fp as u64 + 39936, 4);
													{ let i = words1(iota(0)); stj_u32(v269, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													(v368, v369) = (v269, v340);
													'l92: loop {
														'b100: {
															v370 = any(&v368);
															if v370 {
																v377 = clt_r(v369, splat(v342 as u32));
																v378 = and_r(v368, v377);
																v379 = any(&v378);
																if v379 {
																	v385 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v378, v369), 4);
																	v386 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v378, add_r(v386, v385), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	if v379 {
																		v392 = bsl_r(v378, add_r(v369, splat(16u32 as u32)), v369);
																		(v368, v369) = (v378, v392);
																		continue 'l92;
																	} else {
																		break 'b100;
																	}
																} else {
																	break 'b100;
																}
															} else {
																break 'b100;
															}
														}
														v372 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
														v373 = { let v = words1(v372); let b = bits(&v269); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v348 = v373;
														break 'b75;
													}
												} else {
													v348 = v61;
													break 'b75;
												}
											}
										}
										v349 = v305.wrapping_add(v348);
										if v270 {
											v395 = v304.wrapping_add(v111);
											if v270 {
												if ((v395 < v296)) {
													(v304, v305) = (v395, v349);
													continue 'l63;
												} else {
													v312 = v349;
													break 'b62;
												}
											} else {
												v312 = v349;
												break 'b62;
											}
										} else {
											v312 = v349;
											break 'b62;
										}
									}
								} else {
									v312 = 0u32;
									break 'b62;
								}
							} else {
								v312 = 0u32;
								break 'b62;
							}
						}
						'b68: {
							v313 = and_r(v269, v140);
							v314 = any(&v313);
							if v314 {
								(((v153 as u64)) as *mut u32).write_unaligned(v312);
								break 'b68;
							} else {
								break 'b68;
							}
						}
						'b74: {
							v407 = (((v153 as u64)) as *const u32).read_unaligned();
							if v314 {
								v410 = i5326dccb8bb49240(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v313, v194, v407);
								v411 = bsl_r(v313, splat(v410 as u32), splat(0u32 as u32));
								v414 = v411;
								break 'b74;
							} else {
								v414 = splat(0u32 as u32);
								break 'b74;
							}
						}
						'b84: {
							if v314 {
								(((v153 as u64)) as *mut u32).write_unaligned((words1(v414)[last(&v313)] as u32));
								break 'b84;
							} else {
								break 'b84;
							}
						}
						'b93: {
							v420 = (((v153 as u64)) as *const u32).read_unaligned();
							v422 = i2518f02a26a37d22(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v269, v194, v407);
							v423 = v194.wrapping_add(360u64);
							v424 = (((v423 as u64)) as *const u64).read_unaligned();
							v425 = (v424 as u32);
							if ((v425 == 0u32)) {
								v434 = 0u32;
								break 'b93;
							} else {
								v432 = (((v194.wrapping_add(((v425.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v434 = v432;
								break 'b93;
							}
						}
						'b101: {
							if ((v422 != v434)) {
								v438 = 32u32.wrapping_add(4u32.wrapping_mul(v422));
								v441 = v438;
								break 'b101;
							} else {
								v441 = 0u32;
								break 'b101;
							}
						}
						'b106: {
							v442 = v194.wrapping_add(352u64);
							v443 = (((v442 as u64)) as *const u64).read_unaligned();
							v444 = 384u64.wrapping_add(v443);
							v446 = v444.wrapping_add(((v441 as u64)));
							v447 = v407.wrapping_sub(v420);
							v451 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v269, v137, 13u32, v446.wrapping_add((((v447 as u64)).wrapping_mul(68u64))));
							if v451 {
								v455 = 1u32;
								break 'b106;
							} else {
								v455 = 0u32;
								break 'b106;
							}
						}
						'b109: {
							v456 = and_r(v110, splat(15));
							v457 = R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-4))));
							v458 = v111.checked_div(16u32).unwrap_or(0);
							v459 = (v458 <= 1u32);
							if v459 {
								v461 = { let v = words1(splat(v455 as u32)); let b = bits(&v269); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v464 = v461;
								break 'b109;
							} else {
								if v270 {
									'b117: {
										v466 = { let v = words1(splat(v455 as u32)); let b = bits(&v269); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
										v468 = ceq_r(v456, splat(0u32 as u32));
										v469 = and_r(v269, v468);
										v470 = any(&v469);
										if v470 {
											{ let i = words1(v457); stj_u32(v469, splat(v466 as u32), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b117;
										} else {
											break 'b117;
										}
									}
									v480 = fla(cx.fp as u64 + 39936, 4);
									{ let i = words1(iota(0)); stj_u32(v269, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									(v483, v484) = (v269, v456);
									'l120: loop {
										'b129: {
											v485 = any(&v483);
											if v485 {
												v492 = clt_r(v484, splat(v458 as u32));
												v493 = and_r(v483, v492);
												v494 = any(&v493);
												if v494 {
													v499 = add64(splat64(v52 as u64), mul64(cat_w(v484, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v500 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v493, v484), 4);
													v501 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
													v503 = clt_r(v500, v501);
													v504 = and_r(v493, v503);
													v505 = bic_r(v493, v503);
													v506 = ld_u32(base_on(&v504, 0u64.wrapping_add((v52 as u64))), ix_on(v504, v484), 4);
													v507 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stj_u32(v493, bsl_r(v505, v507, v506), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													if v494 {
														v513 = bsl_r(v493, add_r(v484, splat(16u32 as u32)), v484);
														(v483, v484) = (v493, v513);
														continue 'l120;
													} else {
														break 'b129;
													}
												} else {
													break 'b129;
												}
											} else {
												break 'b129;
											}
										}
										v487 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
										v488 = { let v = words1(v487); let b = bits(&v269); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
										v464 = v488;
										break 'b109;
									}
								} else {
									v464 = v61;
									break 'b109;
								}
							}
						}
						'b116: {
							if v314 {
								(((v153 as u64)) as *mut u32).write_unaligned(v464);
								break 'b116;
							} else {
								break 'b116;
							}
						}
						v520 = (((v153 as u64)) as *const u32).read_unaligned();
						if ((v520 == 0u32)) {
							return;
						} else {
							if v270 {
								'b131: {
									if ((v441 != 0u32)) {
										v529 = (((v442 as u64)) as *const u64).read_unaligned();
										v531 = 384u32.wrapping_add(((v529 as u32)));
										(v538, v539) = (v269, v110);
										'l130: loop {
											'b140: {
												v540 = any(&v538);
												if v540 {
													v545 = clt_r(v539, splat(v422 as u32));
													v546 = and_r(v538, v545);
													v547 = any(&v546);
													if v547 {
														v550 = v531.wrapping_add(32u32);
														v552 = add_r(splat(v550 as u32), mul_r(splat(4u32 as u32), v539));
														{ let i = words1(v552); stj_u32(v546, splat(0u32 as u32), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														if v547 {
															v559 = bsl_r(v546, add_r(v539, splat(v111 as u32)), v539);
															(v538, v539) = (v546, v559);
															continue 'l130;
														} else {
															break 'b140;
														}
													} else {
														break 'b140;
													}
												} else {
													break 'b140;
												}
											}
											'b153: {
												if v314 {
													'b159: {
														v563 = v194.wrapping_add(((v531 as u64)));
														(((v563 as u64)) as *mut u32).write_unaligned(0u32);
														(((v194.wrapping_add(((v531.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
														if v314 {
															v573 = 0u32;
															'l158: loop {
																v574 = v563.wrapping_add(8u64);
																(((v574.wrapping_add(((2u32.wrapping_mul(v573) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
																if v314 {
																	v601 = v573.wrapping_add(1u32);
																	if v314 {
																		if ((v601 < 4u32)) {
																			v573 = v601;
																			continue 'l158;
																		} else {
																			break 'b159;
																		}
																	} else {
																		break 'b159;
																	}
																} else {
																	break 'b159;
																}
															}
														} else {
															break 'b159;
														}
													}
													(((v194.wrapping_add(((v531.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v422);
													(((v194.wrapping_add(((v531.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													v588 = v531.wrapping_add(32u32);
													(((v442 as u64)) as *mut u64).write_unaligned(((v588.wrapping_add(4u32.wrapping_mul(v422)).wrapping_sub(384u32) as u64)));
													(((v423 as u64)) as *mut u64).write_unaligned(((v531 as u64)));
													(((v194.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
													if v314 {
														if ((384u32 < v531)) {
															v609 = 384u32;
															'l177: loop {
																'b193: {
																	v613 = (((v194.wrapping_add(((v609.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((v613 <= 4u32)) {
																		v624 = (((v194.wrapping_add(((v609 as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v624 != 4294967295u32)) {
																			id199b45ac830ff2e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v313, v194, v609);
																			break 'b193;
																		} else {
																			break 'b193;
																		}
																	} else {
																		break 'b193;
																	}
																}
																if v314 {
																	v634 = (((v194.wrapping_add(((v609.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v638 = (((v194.wrapping_add(((v609.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v639 = v609.wrapping_add(32u32);
																	v641 = 4u32.wrapping_mul(v634).wrapping_add(7u32);
																	v644 = v639.wrapping_add(((v641 & ((!7u32)))));
																	v646 = v644.wrapping_add(8u32.wrapping_mul(v638));
																	if v314 {
																		if ((v646 < v531)) {
																			v609 = v646;
																			continue 'l177;
																		} else {
																			break 'b153;
																		}
																	} else {
																		break 'b153;
																	}
																} else {
																	break 'b153;
																}
															}
														} else {
															break 'b153;
														}
													} else {
														break 'b153;
													}
												} else {
													break 'b153;
												}
											}
											break 'b131;
										}
									} else {
										break 'b131;
									}
								}
								'b143: {
									v534 = (((v442 as u64)) as *const u64).read_unaligned();
									v536 = 384u32.wrapping_add(((v534 as u32)));
									if v270 {
										if ((0u32 < v296)) {
											(v654, v655, v656) = (0u32, 0u32, 0u32);
											'l148: loop {
												'b160: {
													v657 = add_r(splat(v654 as u32), v110);
													v658 = clt_r(v657, splat(v296 as u32));
													v659 = v658;
													v660 = and_r(v269, v659);
													v661 = any(&v660);
													if v661 {
														v669 = (l64(v292)[first(&v660)] as u64);
														v673 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v657), splat(0u32 as u32))));
														v676 = ld_u64((0u64.wrapping_add((v669 as u64))) as *const u8, ix_on(v660, v673), 1);
														v679 = bsl_r(v660, (lo::<1, 2>(v676)), splat(0u32 as u32));
														v680 = icc8517db6417fbec(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v660, v194, v679);
														v681 = bsl_r(v660, v680, splat(4294967295u32 as u32));
														v683 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), v657));
														v686 = ld_u32((0u64.wrapping_add((v186 as u64))) as *const u8, ix_on(v660, v683), 1);
														v687 = bsl_r(v660, v686, splat(0u32 as u32));
														(v690, v691, v692) = (v681, v687, v679);
														break 'b160;
													} else {
														(v690, v691, v692) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b160;
													}
												}
												'b182: {
													v694 = and_r(v658, ceq_r(v690, splat(4294967295u32 as u32)));
													v695 = fla(cx.fp as u64 + 34816, 8);
													v696 = v694;
													v697 = bic_r(v269, v696);
													v698 = bsl_r(v697, splat(0u32 as u32), splat(1u32 as u32));
													if v459 {
														'b179: {
															v700 = fla(cx.fp as u64 + 39936, 4);
															{ let i = words1(iota(0)); stj_u32(v269, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v270 {
																(v704, v705) = (v698, 1u32);
																'l178: loop {
																	v706 = { let v = words1(v704); let l = words1(splat(v705 as u32)); let b = bits(&v269); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v707 = iota(cx.lid0 % 32);
																	v709 = cge_r(v707, splat(v705 as u32));
																	v710 = bic_r(v269, v709);
																	v711 = bsl_r(v710, v704, v706);
																	v713 = cge_r(v456, splat(v705 as u32));
																	v714 = and_r(v269, v713);
																	v716 = bsl_r(v714, add_r(v704, v711), v704);
																	if v270 {
																		v733 = v705.wrapping_shl(1u32 as u32);
																		if v270 {
																			if ((v733 < 16u32)) {
																				(v704, v705) = (v716, v733);
																				continue 'l178;
																			} else {
																				v718 = v716;
																				break 'b179;
																			}
																		} else {
																			v718 = v716;
																			break 'b179;
																		}
																	} else {
																		v718 = v716;
																		break 'b179;
																	}
																}
															} else {
																v718 = v698;
																break 'b179;
															}
														}
														v719 = { let v = words1(v718); let l = words1(splat(15u32 as u32)); let b = bits(&v269); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stj_u32(v269, v719, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v721 = fla(cx.fp as u64 + 39680, 8);
														{ let i = words1(iota(0)); stj_u32(v269, sub_r(v718, v698), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v724 = fla(cx.fp as u64 + 39684, 8);
														v725 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
														v726 = (((cx.fp as u64 + 39936).wrapping_add(first(&v269) as u64 * 4)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stj_u32(v269, splat(v726 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v728 = fla(cx.fp as u64 + 40960, 8);
														cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v269, 8);
														break 'b182;
													} else {
														if v270 {
															'b188: {
																v747 = fla(cx.fp as u64 + 39936, 4);
																if v270 {
																	(v750, v751) = (v698, 1u32);
																	'l187: loop {
																		v752 = { let v = words1(v750); let l = words1(splat(v751 as u32)); let b = bits(&v269); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v753 = iota(cx.lid0 % 32);
																		v755 = cge_r(v753, splat(v751 as u32));
																		v756 = bic_r(v269, v755);
																		v757 = bsl_r(v756, v750, v752);
																		v759 = cge_r(v456, splat(v751 as u32));
																		v760 = and_r(v269, v759);
																		v762 = bsl_r(v760, add_r(v750, v757), v750);
																		if v270 {
																			v773 = v751.wrapping_shl(1u32 as u32);
																			if v270 {
																				if ((v773 < 16u32)) {
																					(v750, v751) = (v762, v773);
																					continue 'l187;
																				} else {
																					v764 = v762;
																					break 'b188;
																				}
																			} else {
																				v764 = v762;
																				break 'b188;
																			}
																		} else {
																			v764 = v762;
																			break 'b188;
																		}
																	}
																} else {
																	v764 = v698;
																	break 'b188;
																}
															}
															'b210: {
																{ let i = words1(iota(0)); stj_u32(v269, v764, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																v767 = ceq_r(v456, splat(15u32 as u32));
																v768 = and_r(v269, v767);
																v769 = any(&v768);
																if v769 {
																	v783 = add64(splat64(v52 as u64), mul64(cat_w(v457, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v784 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(v457); stj_u32(v768, v784, |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b210;
																} else {
																	break 'b210;
																}
															}
															'b257: {
																if ((v458 <= 16u32)) {
																	'b244: {
																		v792 = clt_r(v456, splat(v458 as u32));
																		v793 = and_r(v269, v792);
																		v794 = bic_r(v269, v792);
																		v798 = ld_u32(base_on(&v793, 0u64.wrapping_add((v52 as u64))), ix_on(v793, v456), 4);
																		v799 = bsl_r(v794, splat(0u32 as u32), v798);
																		if v270 {
																			(v807, v808) = (v799, 1u32);
																			'l243: loop {
																				v809 = { let v = words1(v807); let l = words1(splat(v808 as u32)); let b = bits(&v269); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																				v810 = iota(cx.lid0 % 32);
																				v812 = cge_r(v810, splat(v808 as u32));
																				v813 = bic_r(v269, v812);
																				v814 = bsl_r(v813, v807, v809);
																				v816 = cge_r(v456, splat(v808 as u32));
																				v817 = and_r(v269, v816);
																				v819 = bsl_r(v817, add_r(v807, v814), v807);
																				if v270 {
																					v836 = v808.wrapping_shl(1u32 as u32);
																					if v270 {
																						if ((v836 < 16u32)) {
																							(v807, v808) = (v819, v836);
																							continue 'l243;
																						} else {
																							v821 = v819;
																							break 'b244;
																						}
																					} else {
																						v821 = v819;
																						break 'b244;
																					}
																				} else {
																					v821 = v819;
																					break 'b244;
																				}
																			}
																		} else {
																			v821 = v799;
																			break 'b244;
																		}
																	}
																	v822 = fla(cx.fp as u64 + 39680, 8);
																	v823 = sub_r(v821, v799);
																	v825 = { let v = words1(v823); let l = words1(and_r(v457, splat(15u32 as u32))); let b = bits(&v269); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v826 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v269, sub_r(add_r(v825, v826), v698), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v830 = fla(cx.fp as u64 + 39684, 8);
																	v831 = { let v = words1(v821); let l = words1(splat(15u32 as u32)); let b = bits(&v269); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	{ let i = words1(iota(0)); stj_u32(v269, v831, |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	break 'b257;
																} else {
																	'b247: {
																		if v314 {
																			'b260: {
																				if v314 {
																					if ((0u32 < v458)) {
																						(v863, v864) = (0u32, 0u32);
																						'l270: loop {
																							v867 = v52.wrapping_add((((v863 as u64)).wrapping_mul(4u64)));
																							v868 = (((v867 as u64)) as *const u32).read_unaligned();
																							(((v867 as u64)) as *mut u32).write_unaligned(v864);
																							v870 = v864.wrapping_add(v868);
																							if v314 {
																								v883 = v863.wrapping_add(1u32);
																								if v314 {
																									if ((v883 < v458)) {
																										(v863, v864) = (v883, v870);
																										continue 'l270;
																									} else {
																										v872 = v870;
																										break 'b260;
																									}
																								} else {
																									v872 = v870;
																									break 'b260;
																								}
																							} else {
																								v872 = v870;
																								break 'b260;
																							}
																						}
																					} else {
																						v872 = 0u32;
																						break 'b260;
																					}
																				} else {
																					v872 = 0u32;
																					break 'b260;
																				}
																			}
																			(((v52.wrapping_add((((v458 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v872);
																			break 'b247;
																		} else {
																			break 'b247;
																		}
																	}
																	v847 = fla(cx.fp as u64 + 39680, 8);
																	v851 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v269, v457), 4);
																	v852 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v269, sub_r(add_r(v851, v852), v698), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v856 = fla(cx.fp as u64 + 39684, 8);
																	v860 = (((v52.wrapping_add((((v458 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stj_u32(v269, splat(v860 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	break 'b257;
																}
															}
															v803 = fla(cx.fp as u64 + 39680, 8);
															v804 = fla(cx.fp as u64 + 40960, 8);
															cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v269, 8);
															break 'b182;
														} else {
															break 'b182;
														}
													}
												}
												'b215: {
													v741 = fla(cx.fp as u64 + 40960, 8);
													v742 = fla(cx.fp as u64 + 35072, 8);
													cpy(at((cx.fp as u64 + 35072), iota(0), 8), at((cx.fp as u64 + 40960), iota(0), 8), &v269, 8);
													cpy(at((cx.fp as u64 + 34816), iota(0), 8), at((cx.fp as u64 + 35072), iota(0), 8), &v269, 8);
													v745 = fla(cx.fp as u64 + 35328, 8);
													if v459 {
														'b212: {
															v891 = fla(cx.fp as u64 + 39936, 4);
															{ let i = words1(iota(0)); stj_u32(v269, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v270 {
																(v895, v896) = (v691, 1u32);
																'l211: loop {
																	v897 = { let v = words1(v895); let l = words1(splat(v896 as u32)); let b = bits(&v269); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v898 = iota(cx.lid0 % 32);
																	v900 = cge_r(v898, splat(v896 as u32));
																	v901 = bic_r(v269, v900);
																	v902 = bsl_r(v901, v895, v897);
																	v904 = cge_r(v456, splat(v896 as u32));
																	v905 = and_r(v269, v904);
																	v907 = bsl_r(v905, add_r(v895, v902), v895);
																	if v270 {
																		v923 = v896.wrapping_shl(1u32 as u32);
																		if v270 {
																			if ((v923 < 16u32)) {
																				(v895, v896) = (v907, v923);
																				continue 'l211;
																			} else {
																				v909 = v907;
																				break 'b212;
																			}
																		} else {
																			v909 = v907;
																			break 'b212;
																		}
																	} else {
																		v909 = v907;
																		break 'b212;
																	}
																}
															} else {
																v909 = v691;
																break 'b212;
															}
														}
														v910 = { let v = words1(v909); let l = words1(splat(15u32 as u32)); let b = bits(&v269); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stj_u32(v269, v910, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v912 = fla(cx.fp as u64 + 39680, 8);
														{ let i = words1(iota(0)); stj_u32(v269, sub_r(v909, v691), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v915 = fla(cx.fp as u64 + 39684, 8);
														v916 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
														v917 = (((cx.fp as u64 + 39936).wrapping_add(first(&v269) as u64 * 4)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stj_u32(v269, splat(v917 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v269, 8);
														break 'b215;
													} else {
														if v270 {
															'b225: {
																v936 = fla(cx.fp as u64 + 39936, 4);
																if v270 {
																	(v939, v940) = (v691, 1u32);
																	'l224: loop {
																		v941 = { let v = words1(v939); let l = words1(splat(v940 as u32)); let b = bits(&v269); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v942 = iota(cx.lid0 % 32);
																		v944 = cge_r(v942, splat(v940 as u32));
																		v945 = bic_r(v269, v944);
																		v946 = bsl_r(v945, v939, v941);
																		v948 = cge_r(v456, splat(v940 as u32));
																		v949 = and_r(v269, v948);
																		v951 = bsl_r(v949, add_r(v939, v946), v939);
																		if v270 {
																			v962 = v940.wrapping_shl(1u32 as u32);
																			if v270 {
																				if ((v962 < 16u32)) {
																					(v939, v940) = (v951, v962);
																					continue 'l224;
																				} else {
																					v953 = v951;
																					break 'b225;
																				}
																			} else {
																				v953 = v951;
																				break 'b225;
																			}
																		} else {
																			v953 = v951;
																			break 'b225;
																		}
																	}
																} else {
																	v953 = v691;
																	break 'b225;
																}
															}
															'b252: {
																{ let i = words1(iota(0)); stj_u32(v269, v953, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																v956 = ceq_r(v456, splat(15u32 as u32));
																v957 = and_r(v269, v956);
																v958 = any(&v957);
																if v958 {
																	v972 = add64(splat64(v52 as u64), mul64(cat_w(v457, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v973 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(v457); stj_u32(v957, v973, |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b252;
																} else {
																	break 'b252;
																}
															}
															'b296: {
																if ((v458 <= 16u32)) {
																	'b284: {
																		v981 = clt_r(v456, splat(v458 as u32));
																		v982 = and_r(v269, v981);
																		v983 = bic_r(v269, v981);
																		v987 = ld_u32(base_on(&v982, 0u64.wrapping_add((v52 as u64))), ix_on(v982, v456), 4);
																		v988 = bsl_r(v983, splat(0u32 as u32), v987);
																		if v270 {
																			(v995, v996) = (v988, 1u32);
																			'l283: loop {
																				v997 = { let v = words1(v995); let l = words1(splat(v996 as u32)); let b = bits(&v269); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																				v998 = iota(cx.lid0 % 32);
																				v1000 = cge_r(v998, splat(v996 as u32));
																				v1001 = bic_r(v269, v1000);
																				v1002 = bsl_r(v1001, v995, v997);
																				v1004 = cge_r(v456, splat(v996 as u32));
																				v1005 = and_r(v269, v1004);
																				v1007 = bsl_r(v1005, add_r(v995, v1002), v995);
																				if v270 {
																					v1024 = v996.wrapping_shl(1u32 as u32);
																					if v270 {
																						if ((v1024 < 16u32)) {
																							(v995, v996) = (v1007, v1024);
																							continue 'l283;
																						} else {
																							v1009 = v1007;
																							break 'b284;
																						}
																					} else {
																						v1009 = v1007;
																						break 'b284;
																					}
																				} else {
																					v1009 = v1007;
																					break 'b284;
																				}
																			}
																		} else {
																			v1009 = v988;
																			break 'b284;
																		}
																	}
																	v1010 = fla(cx.fp as u64 + 39680, 8);
																	v1011 = sub_r(v1009, v988);
																	v1013 = { let v = words1(v1011); let l = words1(and_r(v457, splat(15u32 as u32))); let b = bits(&v269); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1014 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v269, sub_r(add_r(v1013, v1014), v691), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1018 = fla(cx.fp as u64 + 39684, 8);
																	v1019 = { let v = words1(v1009); let l = words1(splat(15u32 as u32)); let b = bits(&v269); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	{ let i = words1(iota(0)); stj_u32(v269, v1019, |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	break 'b296;
																} else {
																	'b287: {
																		if v314 {
																			'b299: {
																				if v314 {
																					if ((0u32 < v458)) {
																						(v1051, v1052) = (0u32, 0u32);
																						'l310: loop {
																							v1055 = v52.wrapping_add((((v1051 as u64)).wrapping_mul(4u64)));
																							v1056 = (((v1055 as u64)) as *const u32).read_unaligned();
																							(((v1055 as u64)) as *mut u32).write_unaligned(v1052);
																							v1058 = v1052.wrapping_add(v1056);
																							if v314 {
																								v1071 = v1051.wrapping_add(1u32);
																								if v314 {
																									if ((v1071 < v458)) {
																										(v1051, v1052) = (v1071, v1058);
																										continue 'l310;
																									} else {
																										v1060 = v1058;
																										break 'b299;
																									}
																								} else {
																									v1060 = v1058;
																									break 'b299;
																								}
																							} else {
																								v1060 = v1058;
																								break 'b299;
																							}
																						}
																					} else {
																						v1060 = 0u32;
																						break 'b299;
																					}
																				} else {
																					v1060 = 0u32;
																					break 'b299;
																				}
																			}
																			(((v52.wrapping_add((((v458 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1060);
																			break 'b287;
																		} else {
																			break 'b287;
																		}
																	}
																	v1035 = fla(cx.fp as u64 + 39680, 8);
																	v1039 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v269, v457), 4);
																	v1040 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v269, sub_r(add_r(v1039, v1040), v691), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1044 = fla(cx.fp as u64 + 39684, 8);
																	v1048 = (((v52.wrapping_add((((v458 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stj_u32(v269, splat(v1048 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	break 'b296;
																}
															}
															v992 = fla(cx.fp as u64 + 39680, 8);
															cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v269, 8);
															break 'b215;
														} else {
															break 'b215;
														}
													}
												}
												'b242: {
													v931 = fla(cx.fp as u64 + 35584, 8);
													cpy(at((cx.fp as u64 + 35584), iota(0), 8), at((cx.fp as u64 + 40960), iota(0), 8), &v269, 8);
													cpy(at((cx.fp as u64 + 35328), iota(0), 8), at((cx.fp as u64 + 35584), iota(0), 8), &v269, 8);
													if ((v655 < v420)) {
														v1079 = v420.wrapping_sub(v655);
														v1080 = fla(cx.fp as u64 + 34820, 8);
														v1081 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
														v1082 = (((cx.fp as u64 + 34820).wrapping_add(first(&v269) as u64 * 8)) as *const u32).read_unaligned();
														if ((v1079 < v1082)) {
															v1086 = v1079;
															break 'b242;
														} else {
															v1089 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
															v1090 = (((cx.fp as u64 + 34820).wrapping_add(first(&v269) as u64 * 8)) as *const u32).read_unaligned();
															v1086 = v1090;
															break 'b242;
														}
													} else {
														v1086 = 0u32;
														break 'b242;
													}
												}
												'b267: {
													if v314 {
														if v314 {
															if ((0u32 < v1086)) {
																(v1096, v1097) = (v313, splat(0u32 as u32));
																'l288: loop {
																	v1098 = v194.wrapping_add(376u64);
																	v1099 = (((base_on(&v1096, (v1098 as u64)) as u64)) as *const u64).read_unaligned();
																	v1100 = (v1099 as u32);
																	v1101 = (words1(v1097)[first(&v1096)] as u32);
																	if any(&v1096) { (((v53.wrapping_add((((1u32.wrapping_add(v1101) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1100); }
																	v1110 = (((base_on(&v1096, (v194.wrapping_add(((v1100.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	if any(&v1096) { (((v1098 as u64)) as *mut u64).write_unaligned(((v1110 as u64))); }
																	v1113 = bic_r(v1096, v275);
																	v1114 = any(&v1113);
																	if v1114 {
																		v1122 = bsl_r(v1113, add_r(v1097, splat(1u32 as u32)), v1097);
																		if v1114 {
																			v1125 = (words1(v1122)[first(&v1113)] as u32);
																			if ((v1125 < v1086)) {
																				(v1096, v1097) = (v1113, v1122);
																				continue 'l288;
																			} else {
																				break 'b267;
																			}
																		} else {
																			break 'b267;
																		}
																	} else {
																		break 'b267;
																	}
																}
															} else {
																break 'b267;
															}
														} else {
															break 'b267;
														}
													} else {
														break 'b267;
													}
												}
												'b291: {
													if v661 {
														'b303: {
															v1131 = ld_u32(((cx.fp as u64 + 34816)) as *const u8, iota(0), 8);
															v1132 = add_r(splat(v655 as u32), v1131);
															v1134 = cne_r(v690, splat(4294967295u32 as u32));
															v1135 = bic_r(v660, v1134);
															v1137 = clt_r(v1132, splat(v420 as u32));
															v1138 = and_r(v1135, v1137);
															v1139 = bic_r(v1135, v1137);
															v1140 = ld_u32(((cx.fp as u64 + 34816)) as *const u8, iota(0), 8);
															v1141 = add_r(splat(1u32 as u32), v1140);
															v1145 = ld_u32(base_on(&v1138, 0u64.wrapping_add((v53 as u64))), ix_on(v1138, v1141), 4);
															v1150 = bsl_r(v1135, bsl_r(v1139, add_r(splat(v536 as u32), mul_r(sub_r(v1132, splat(v420 as u32)), splat(68u32 as u32))), v1145), v690);
															v1151 = ld_u32(((cx.fp as u64 + 35328)) as *const u8, iota(0), 8);
															v1152 = add_r(splat(v656 as u32), v1151);
															v1153 = add_r(v1150, splat(4u32 as u32));
															{ let i = words1(v1153); stj_u32(v660, splat(0u32 as u32), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v661 {
																(v1169, v1170) = (v660, splat(0u32 as u32));
																'l302: loop {
																	v1173 = add64(add64(splat64(v194 as u64), cat_w(v1150, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																	sta_u16(add64(v1173, cat_w(mul_r(splat(2u32 as u32), v1170), R([vdupq_n_u32(0); 1]))), v1169, splat(0u16 as u32));
																	v1178 = bic_r(v1169, v275);
																	v1179 = any(&v1178);
																	if v1179 {
																		v1195 = bsl_r(v1178, add_r(v1170, splat(1u32 as u32)), v1170);
																		if v1179 {
																			v1198 = (words1(v1195)[first(&v1178)] as u32);
																			if ((v1198 < 4u32)) {
																				(v1169, v1170) = (v1178, v1195);
																				continue 'l302;
																			} else {
																				break 'b303;
																			}
																		} else {
																			break 'b303;
																		}
																	} else {
																		break 'b303;
																	}
																}
															} else {
																break 'b303;
															}
														}
														'b328: {
															v1181 = bic_r(v660, v275);
															v1182 = add_r(v1150, splat(24u32 as u32));
															{ let i = words1(v1182); stj_u32(v1181, splat(9u32 as u32), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1186 = add_r(v1150, splat(28u32 as u32));
															{ let i = words1(v1186); stj_u32(v1181, splat(0u32 as u32), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1190 = any(&v1181);
															if v1190 {
																v1204 = 0u32;
																'l327: loop {
																	v1205 = add_r(v1150, splat(32u32 as u32));
																	v1206 = 4u32.wrapping_mul(v1204);
																	v1207 = add_r(v1205, splat(v1206 as u32));
																	v1209 = add64(splat64(v194 as u64), cat_w(v1207, R([vdupq_n_u32(0); 1])));
																	v1211 = i5925f3d69e210771(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1181, v186, v296, v301, add_r(v1152, v691), v1204);
																	v1212 = i5925f3d69e210771(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1181, v186, v296, v301, v1152, v1204);
																	{ let i = words1(v1207); stj_u32(v1181, sub_r(v1211, v1212), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v1190 {
																		v1224 = v1204.wrapping_add(1u32);
																		if v1190 {
																			if ((v1224 < 9u32)) {
																				v1204 = v1224;
																				continue 'l327;
																			} else {
																				break 'b328;
																			}
																		} else {
																			break 'b328;
																		}
																	} else {
																		break 'b328;
																	}
																}
															} else {
																break 'b328;
															}
														}
														{ let i = words1(v1150); stj_u32(v1181, v692, |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1219 = and_r(v1181, v696);
														v1220 = any(&v1219);
														if v1220 {
															i1eaa0480cb9d1309(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1219, v194, v1150);
															break 'b291;
														} else {
															break 'b291;
														}
													} else {
														break 'b291;
													}
												}
												v1159 = fla(cx.fp as u64 + 34820, 8);
												v1160 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
												v1161 = (((cx.fp as u64 + 34820).wrapping_add(first(&v269) as u64 * 8)) as *const u32).read_unaligned();
												v1162 = v655.wrapping_add(v1161);
												v1163 = fla(cx.fp as u64 + 35332, 8);
												v1164 = ld_u32(((cx.fp as u64 + 35332)) as *const u8, iota(0), 8);
												v1165 = (((cx.fp as u64 + 35332).wrapping_add(first(&v269) as u64 * 8)) as *const u32).read_unaligned();
												v1166 = v656.wrapping_add(v1165);
												if v270 {
													v1235 = v654.wrapping_add(v111);
													if v270 {
														if ((v1235 < v296)) {
															(v654, v655, v656) = (v1235, v1162, v1166);
															continue 'l148;
														} else {
															break 'b143;
														}
													} else {
														break 'b143;
													}
												} else {
													break 'b143;
												}
											}
										} else {
											break 'b143;
										}
									} else {
										break 'b143;
									}
								}
								if v314 {
									v1243 = v194.wrapping_add(368u64);
									v1244 = (((v1243 as u64)) as *const u64).read_unaligned();
									(((v1243 as u64)) as *mut u64).write_unaligned(v1244.wrapping_add(((v407 as u64))));
									if ((v407 > v420)) {
										(((v442 as u64)) as *mut u64).write_unaligned(((v536.wrapping_add(v447.wrapping_mul(68u32)).wrapping_sub(384u32) as u64)));
										return;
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
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `wv_head_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43b72f37db37442b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v13: R<1>;
	let mut v17: i64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u32;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v68: R<1>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	'b3: {
		v1 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v17 = 0i64;
		v20 = a6.wrapping_add(324u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v21 as u32), a7), splat(0u32 as u32))));
		v28 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v25), 1);
		v29 = id7833793323fe525(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, a1, v28);
		v31 = cne_r(v29, splat(0u32 as u32));
		v32 = and_r(v1, v31);
		v33 = any(&v32);
		if v33 {
			v35 = fla(cx.fp as u64 + 9216, 280);
			i81f4a9d36bcc26ba(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v32, a0, a1, a4, a6, a7, a5);
			v37 = fla(cx.fp as u64 + 47104, 280);
			cpy(at((cx.fp as u64 + 9216), iota(0), 280), at((cx.fp as u64 + 47104), iota(0), 280), &v32, 280);
			v43 = i9a275fe25ff2c7fc(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v32, v35, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			(v46, v47) = (v32, v43);
			break 'b3;
		} else {
			(v46, v47) = (v13, splat64(v17 as u64));
			break 'b3;
		}
	}
	'b6: {
		v48 = bic_r(v1, v46);
		v49 = any(&v48);
		if v49 {
			v51 = (((v20 as u64)) as *const u32).read_unaligned();
			v55 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v51 as u32), a7), splat(1u32 as u32))));
			v58 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v48, v55), 1);
			v59 = fla(cx.fp as u64 + 18432, 168);
			v60 = fla(cx.fp as u64 + 23808, 168);
			i46a4ad194d617ecb(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v48, a0, a2, v58, a3);
			v62 = fla(cx.fp as u64 + 41472, 168);
			cpy(at((cx.fp as u64 + 23808), iota(0), 168), at((cx.fp as u64 + 41472), iota(0), 168), &v48, 168);
			cpy(at((cx.fp as u64 + 18432), iota(0), 168), at((cx.fp as u64 + 23808), iota(0), 168), &v48, 168);
			v68 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v58), splat(0u32 as u32))));
			v71 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v48, v68), 1);
			v72 = v71;
			v77 = i582c36c88afd5909(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v48, splat64(a1 as u64), v59, v72, splat64(a6 as u64), a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			v78 = bsl_w(v48, v77, v47);
			v81 = v78;
			break 'b6;
		} else {
			v81 = v47;
			break 'b6;
		}
	}
	return v81;
}

/// `rl_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43c4e08346650f9b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v10: i64;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: u32;
	let mut v52: R<2>;
	let mut v54: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v97: R<2>;
	'b5: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 1]);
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
				v31 = iab15371d32a369ec(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
				v33 = cne_r(v31, splat(4294967295u32 as u32));
				v34 = and_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v34, a0, a3, a4, v31);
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
							v57 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v46, a0, a3, a4, splat(11u32.wrapping_add(v51) as u32));
							{ let i = words1(iota(0)); stj_u64(v46, v57, |j| (((cx.fp as u64 + 7168).wrapping_add((v54 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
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
				v66 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v46);
				v67 = fla(cx.fp as u64 + 7168, 32);
				v68 = fla(cx.fp as u64 + 8192, 12);
				v69 = i83fd2ee25318af44(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v46, a0, v66, v67, v68);
				v71 = ceq_r(v69, R([vdupq_n_u32(0); 1]));
				v72 = and_r(v46, v71);
				v73 = bsl_w(v72, splat64((0i64 as i64) as u64), v45);
				v74 = orr_r(v44, v72);
				v75 = bic_r(v46, v74);
				v76 = any(&v75);
				if v76 {
					v88 = ld_u32(((cx.fp as u64 + 8192)) as *const u8, iota(0), 12);
					v89 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v75, a0, v88);
					v90 = fla(cx.fp as u64 + 8196, 12);
					v91 = ld_u32(((cx.fp as u64 + 8196)) as *const u8, iota(0), 12);
					v95 = lda_u32(add64(v89, cat_w(add_r(v91, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v75);
					v97 = bsl_w(v75, cat_w(v95, R([vdupq_n_u32(0); 1])), v73);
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
			v37 = i0f50962636ac7bc5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `probe_price`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43efed88dc229c2b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v67: R<2>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	'b4: {
		v3 = k;
		v12 = (l64(a0)[first(&v3)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25) = (v3, a1, splat64(0u64 as u64));
			'l3: loop {
				v26 = any(&v23);
				if v26 {
					v29 = cne_r(v24, splat(4294967295u32 as u32));
					v30 = and_r(v23, v29);
					v31 = any(&v30);
					if v31 {
						'b11: {
							v34 = fla(cx.fp as u64 + 6912, 80);
							v35 = fla(cx.fp as u64 + 9472, 80);
							v36 = (l64(a0)[first(&v30)] as u64);
							v38 = eq64(a0, splat64(v36 as u64));
							v39 = bic_r(v30, v38);
							v40 = any(&v39);
							if v40 {
								id71e5632ebc0cf52(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v30, a0, v24);
								v44 = fla(cx.fp as u64 + 22016, 80);
								cpy(at((cx.fp as u64 + 9472), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v30, 80);
								break 'b11;
							} else {
								ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v30, v36, v24);
								v48 = fla(cx.fp as u64 + 22016, 80);
								cpy(at((cx.fp as u64 + 9472), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v30, 80);
								break 'b11;
							}
						}
						'b14: {
							cpy(at((cx.fp as u64 + 6912), iota(0), 80), at((cx.fp as u64 + 9472), iota(0), 80), &v30, 80);
							v53 = and_r((lo::<1, 2>(a2)), splat(15u32 as u32));
							v54 = fla(cx.fp as u64 + 6976, 80);
							v55 = cne_r(ld_u8(((cx.fp as u64 + 6976)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
							v56 = v55;
							v57 = and_r(v30, v56);
							v58 = bic_r(v30, v56);
							v59 = cgt_r(a3, splat(0u32 as u32));
							v60 = v59;
							v61 = and_r(v57, v60);
							v62 = ld_u64(((cx.fp as u64 + 6912)) as *const u8, iota(0), 80);
							v67 = lda_u64(add64(v62, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v53)), R([vdupq_n_u32(0); 1]))), v61);
							v70 = and_r(and_r(v59, ne64(v67, splat64(0u64 as u64))), splat(1));
							v71 = any(&v58);
							if v71 {
								v73 = i58ab2e9d8d167b8d(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v58, v34, a2, a3);
								v75 = bsl_r(v58, and_r(v73, splat(1)), v70);
								v78 = v75;
								break 'b14;
							} else {
								v78 = v70;
								break 'b14;
							}
						}
						v80 = cne_r(v78, R([vdupq_n_u32(0); 1]));
						v81 = bic_r(v30, v80);
						v82 = fla(cx.fp as u64 + 6960, 80);
						v83 = ld_u32(((cx.fp as u64 + 6960)) as *const u8, iota(0), 80);
						v84 = fla(cx.fp as u64 + 6956, 80);
						v85 = ld_u32(((cx.fp as u64 + 6956)) as *const u8, iota(0), 80);
						v90 = bsl_w(v30, add64(v25, bsl_w(v81, cat_w(sub_r(v83, v85), R([vdupq_n_u32(0); 1])), splat64(1u64 as u64))), v25);
						v91 = fla(cx.fp as u64 + 6964, 80);
						v92 = ld_u32(((cx.fp as u64 + 6964)) as *const u8, iota(0), 80);
						v93 = bsl_r(v30, v92, v24);
						(v23, v24, v25) = (v30, v93, v90);
						continue 'l3;
					} else {
						v21 = v25;
						break 'b4;
					}
				} else {
					v21 = v25;
					break 'b4;
				}
			}
		} else {
			v19 = i9d98b1bcccfea947(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `enc_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43f0ec5c758bdc26(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	'b5: {
		v1 = k;
		v8 = 0i64;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a1)[first(&v1)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = a3;
				v21 = and_r(v1, v20);
				v22 = lda_u32(a1, v21);
				v25 = and_r(a3, ceq_r(v22, splat(0u32 as u32)));
				v26 = and_r(v1, v25);
				v27 = bic_r(v1, v25);
				v28 = any(&v26);
				if v28 {
					v35 = lda_u32(add64(a1, splat64(16u64 as u64)), v26);
					v37 = i26d405862e6e46e5(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v26, a0, add_r(v35, a2), splat(0u32 as u32));
					v40 = v37;
					break 'b6;
				} else {
					v40 = splat64(v8 as u64);
					break 'b6;
				}
			}
			v41 = bsl_w(v27, splat64((0i64 as i64) as u64), v40);
			v32 = v41;
			break 'b5;
		} else {
			v30 = i507e8c7252264f09(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, v13, a2, a3);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `merge_encruns_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i443f396d9355b512(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v167: u64;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: u64;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<2>;
	let mut v188: R<2>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 73728);
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 216);
				v108 = fla(cx.fp as u64 + 26880, 216);
				if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v62, v65, false);
				v110 = fla(cx.fp as u64 + 76800, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v95, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v95, 216);
				v113 = fla(cx.fp as u64 + 33792, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v115);
				v117 = fla(cx.fp as u64 + 20180, 216);
				v118 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v119 = fla(cx.fp as u64 + 35840, 64);
				v121 = splat(if ((v116 == v116)) { u32::MAX } else { 0 });
				v122 = bic_r(v95, v121);
				v123 = any(&v122);
				if v123 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, splat64(v116 as u64), v118);
					v127 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v95, 64);
					break 'b13;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v116, v118);
					v131 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v95, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v95, 64);
				v135 = (((v114 as u64)) as *const u32).read_unaligned();
				v136 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v135);
				v137 = fla(cx.fp as u64 + 38144, 104);
				v139 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v140 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v139);
				v141 = fla(cx.fp as u64 + 56832, 64);
				cpy(at((cx.fp as u64 + 56832), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v95, 64);
				v143 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(4u64 as u64)), v95);
				v146 = fla(cx.fp as u64 + 41472, 104);
				v148 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
				v149 = bic_r(v95, v148);
				v150 = (l64(v107)[first(&v95)] as u64);
				v152 = eq64(v107, splat64(v150 as u64));
				v153 = bic_r(v95, v152);
				v154 = orr_r(v149, v153);
				v155 = any(&v154);
				if v155 {
					ie359246c3897969b(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, splat64(v140 as u64), v107, v145);
					v158 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v95, 104);
					break 'b16;
				} else {
					id0e6d2572c3ac151(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v140, v150, v145);
					v162 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v95, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v95, 104);
				v166 = fla(cx.fp as u64 + 44800, 360);
				v167 = (l64(v113)[first(&v95)] as u64);
				v169 = eq64(v113, splat64(v167 as u64));
				v170 = bic_r(v95, v169);
				v171 = orr_r(v153, v170);
				v173 = splat(if ((v136 == v136)) { u32::MAX } else { 0 });
				v174 = bic_r(v95, v173);
				v175 = orr_r(v171, v174);
				v176 = (l64(v137)[first(&v95)] as u64);
				v178 = eq64(v137, splat64(v176 as u64));
				v179 = bic_r(v95, v178);
				v180 = orr_r(v175, v179);
				v181 = any(&v180);
				if v181 {
					i5b8355b32244959c(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v107, v113, splat64(v136 as u64), v137);
					v184 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v95, 360);
					break 'b19;
				} else {
					ia1804b4e80325550(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v150, v167, v136, v176);
					v188 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v95, 360);
					break 'b19;
				}
			}
			i193d2ebbd7518e6f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v166, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `wave_retract_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4442a0553a0added(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 16], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `probe_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i447d44afd9146895(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v20: u32;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v160: bool;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v115: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v132: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v193: bool;
	let mut v393: R<1>;
	let mut v147: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<1>;
	let mut v223: R<1>;
	let mut v225: R<2>;
	let mut v227: R<1>;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v204: R<1>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v236: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v246: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v278: R<1>;
	let mut v249: R<2>;
	let mut v251: R<1>;
	let mut v253: R<2>;
	let mut v255: R<1>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v247: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v321: R<2>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v328: R<1>;
	let mut v334: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v350: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v364: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v371: R<2>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v379: R<1>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v20 = 0u32;
		v30 = (l64(a0)[first(&v2)] as u64);
		v32 = eq64(a0, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			(v41, v42, v43) = (v2, v4, splat(v20 as u32));
			'l3: loop {
				(v45, v46, v47) = (v41, v42, v43);
				'l5: loop {
					'b10: {
						v48 = any(&v45);
						if v48 {
							v54 = lda_u32(add64(a0, splat64(320u64 as u64)), v45);
							v55 = ceq_r(v54, splat(3u32 as u32));
							v56 = v55;
							v57 = and_r(v45, v56);
							v58 = add64(a0, splat64(328u64 as u64));
							v59 = lda_u32(v58, v57);
							v62 = and_r(v55, cne_r(v59, splat(0u32 as u32)));
							v63 = and_r(v45, v62);
							v64 = any(&v63);
							if v64 {
								'b15: {
									v67 = lda_u32(v58, v63);
									v68 = sub_r(v67, splat(1u32 as u32));
									v69 = add64(a0, splat64(184u64 as u64));
									v71 = lda_u32(add64(v69, splat64(44u64 as u64)), v63);
									v72 = add_r(v71, v68);
									v73 = lda_u64(v69, v63);
									v75 = lda_u64(add64(a0, splat64(344u64 as u64)), v63);
									v81 = lda_u32(add64(v73, add64(v75, cat_w(mul_r(splat(4u32 as u32), v68), R([vdupq_n_u32(0); 1])))), v63);
									sta_u32(v58, v63, v81);
									v84 = lda_u32(add64(a0, splat64(304u64 as u64)), v63);
									v85 = ibd55144183a5d8d4(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v63, a0, v69, v72, v84);
									v86 = cne_r(v85, splat((0i64 as i32) as u32));
									v87 = v86;
									v88 = bic_r(v63, v87);
									v89 = any(&v88);
									if v89 {
										v92 = ia0a77de13a1ba987(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v88, a0, v69, v72);
										v93 = bsl_r(v88, v92, v86);
										v96 = v93;
										break 'b15;
									} else {
										v96 = v86;
										break 'b15;
									}
								}
								'b26: {
									v97 = v96;
									v98 = and_r(v63, v97);
									v99 = bic_r(v63, v98);
									v100 = bic_r(v99, v46);
									v101 = any(&v100);
									if v101 {
										'b32: {
											v104 = lda_u32(add64(a0, splat64(308u64 as u64)), v100);
											v106 = lda_u32(add64(a0, splat64(312u64 as u64)), v100);
											v107 = i23cfc1d559ddeb47(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v100, a0, v104, v106, v69, v72);
											v108 = v107;
											v109 = and_r(v100, v108);
											v110 = any(&v109);
											if v110 {
												'b37: {
													v118 = lda_u64(add64(v69, splat64(72u64 as u64)), v109);
													v120 = ne64(v118, splat64(0u64 as u64));
													v121 = and_r(v109, v120);
													v122 = any(&v121);
													if v122 {
														{ let a = l64(add64(v118, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v121); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
														break 'b37;
													} else {
														break 'b37;
													}
												}
												v135 = bsl_r(v109, v72, v47);
												v136 = orr_r(v46, v109);
												(v125, v126) = (v136, v135);
												break 'b32;
											} else {
												(v125, v126) = (v46, v47);
												break 'b32;
											}
										}
										v127 = bic_r(v100, v98);
										v128 = bic_r(v127, v125);
										v129 = any(&v128);
										if v129 {
											v139 = lda_u64(add64(v69, splat64(72u64 as u64)), v128);
											v141 = ne64(v139, splat64(0u64 as u64));
											v142 = and_r(v128, v141);
											v143 = any(&v142);
											if v143 {
												{ let a = l64(add64(v139, splat64(8u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v142); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
												(v113, v114) = (v125, v126);
												break 'b26;
											} else {
												(v113, v114) = (v125, v126);
												break 'b26;
											}
										} else {
											(v113, v114) = (v125, v126);
											break 'b26;
										}
									} else {
										(v113, v114) = (v46, v47);
										break 'b26;
									}
								}
								v115 = bic_r(v63, v113);
								(v45, v46, v47) = (v115, v113, v114);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
					'b17: {
						v50 = bic_r(v41, v46);
						v51 = any(&v50);
						if v51 {
							(v157, v158, v159) = (v50, v46, v47);
							'l16: loop {
								'b29: {
									v160 = any(&v157);
									if v160 {
										v165 = add64(a0, splat64(328u64 as u64));
										v166 = lda_u32(v165, v157);
										v167 = add64(a0, splat64(332u64 as u64));
										v168 = lda_u32(v167, v157);
										v170 = clt_r(v166, v168);
										v171 = and_r(v157, v170);
										v172 = any(&v171);
										if v172 {
											'b40: {
												v175 = add64(a0, splat64(320u64 as u64));
												v176 = lda_u32(v175, v171);
												v178 = ceq_r(v176, splat(1u32 as u32));
												v179 = and_r(v171, v178);
												v180 = bic_r(v171, v178);
												v181 = any(&v179);
												if v181 {
													v185 = lda_u64(add64(a0, splat64(184u64 as u64)), v179);
													v187 = lda_u32(add64(a0, splat64(324u64 as u64)), v179);
													v188 = lda_u32(v165, v179);
													v189 = ie4b2dc1641d93749(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v179, v185, 0u32, v187, v188);
													v192 = v189;
													break 'b40;
												} else {
													v192 = splat(v20 as u32);
													break 'b40;
												}
											}
											'b49: {
												v193 = any(&v180);
												if v193 {
													'b50: {
														v195 = lda_u32(v175, v180);
														v197 = ceq_r(v195, splat(4u32 as u32));
														v198 = and_r(v180, v197);
														v199 = bic_r(v180, v197);
														v200 = any(&v198);
														if v200 {
															v223 = lda_u32(v165, v198);
															v225 = lda_u64(add64(a0, splat64(184u64 as u64)), v198);
															v227 = lda_u32(add64(a0, splat64(340u64 as u64)), v198);
															v232 = lda_u32(add64(v225, cat_w(add_r(v227, mul_r(splat(4u32 as u32), v223)), R([vdupq_n_u32(0); 1]))), v198);
															v235 = v232;
															break 'b50;
														} else {
															v235 = splat(v20 as u32);
															break 'b50;
														}
													}
													'b60: {
														v236 = any(&v199);
														if v236 {
															'b62: {
																v238 = lda_u32(v175, v199);
																v240 = ceq_r(v238, splat(5u32 as u32));
																v241 = and_r(v199, v240);
																v242 = bic_r(v199, v240);
																v243 = any(&v241);
																if v243 {
																	v249 = add64(a0, splat64(184u64 as u64));
																	v251 = lda_u32(add64(v249, splat64(44u64 as u64)), v241);
																	v253 = lda_u64(add64(v249, splat64(32u64 as u64)), v241);
																	v255 = lda_u32(add64(a0, splat64(340u64 as u64)), v241);
																	v257 = add64(v253, cat_w(v255, R([vdupq_n_u32(0); 1])));
																	v258 = lda_u32(v165, v241);
																	v259 = i048483d76f590b06(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v241, v257, v258);
																	v261 = add_r(v251, (lo::<1, 2>(v259)));
																	v264 = v261;
																	break 'b62;
																} else {
																	v264 = splat(v20 as u32);
																	break 'b62;
																}
															}
															v265 = lda_u32(v165, v242);
															v267 = bsl_r(v199, bsl_r(v242, v265, v264), v235);
															v246 = v267;
															break 'b60;
														} else {
															v246 = v235;
															break 'b60;
														}
													}
													v247 = bsl_r(v180, v246, v192);
													v203 = v247;
													break 'b49;
												} else {
													v203 = v192;
													break 'b49;
												}
											}
											'b57: {
												v204 = lda_u32(v165, v171);
												sta_u32(v165, v171, add_r(v204, splat(1u32 as u32)));
												v207 = add64(a0, splat64(184u64 as u64));
												v209 = lda_u32(add64(v207, splat64(44u64 as u64)), v171);
												v210 = clt_r(v203, v209);
												v211 = v210;
												v212 = bic_r(v171, v211);
												v214 = lda_u32(add64(v207, splat64(48u64 as u64)), v212);
												v217 = orr_r(v210, cge_r(v203, v214));
												v218 = and_r(v171, v217);
												v219 = bic_r(v171, v218);
												v220 = bic_r(v219, v158);
												v221 = any(&v220);
												if v221 {
													'b61: {
														v269 = lda_u32(v175, v220);
														v270 = ceq_r(v269, splat(0u32 as u32));
														v271 = v270;
														v272 = and_r(v220, v271);
														v273 = any(&v272);
														if v273 {
															v281 = lda_u32(add64(a0, splat64(336u64 as u64)), v272);
															v282 = ibd55144183a5d8d4(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v272, a0, v207, v203, v281);
															v284 = bsl_r(v272, cne_r(v282, splat((0i64 as i32) as u32)), v270);
															v287 = v284;
															break 'b61;
														} else {
															v287 = v270;
															break 'b61;
														}
													}
													'b65: {
														v288 = v287;
														v289 = and_r(v220, v288);
														v290 = any(&v289);
														if v290 {
															v292 = lda_u32(v167, v289);
															sta_u32(v165, v289, v292);
															v294 = orr_r(v218, v289);
															v297 = v294;
															break 'b65;
														} else {
															v297 = v218;
															break 'b65;
														}
													}
													v298 = bic_r(v220, v297);
													v299 = bic_r(v298, v158);
													v300 = any(&v299);
													if v300 {
														'b70: {
															v303 = lda_u32(add64(a0, splat64(304u64 as u64)), v299);
															v304 = ibd55144183a5d8d4(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v299, a0, v207, v203, v303);
															v305 = cne_r(v304, splat((0i64 as i32) as u32));
															v306 = v305;
															v307 = bic_r(v299, v306);
															v308 = any(&v307);
															if v308 {
																v311 = ia0a77de13a1ba987(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v307, a0, v207, v203);
																v312 = bsl_r(v307, v311, v305);
																v315 = v312;
																break 'b70;
															} else {
																v315 = v305;
																break 'b70;
															}
														}
														'b75: {
															v316 = v315;
															v317 = and_r(v299, v316);
															v318 = any(&v317);
															if v318 {
																'b76: {
																	v321 = lda_u64(add64(v207, splat64(72u64 as u64)), v317);
																	v323 = ne64(v321, splat64(0u64 as u64));
																	v324 = and_r(v317, v323);
																	v325 = any(&v324);
																	if v325 {
																		{ let a = l64(add64(v321, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v324); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																		break 'b76;
																	} else {
																		break 'b76;
																	}
																}
																v337 = orr_r(v297, v317);
																v328 = v337;
																break 'b75;
															} else {
																v328 = v297;
																break 'b75;
															}
														}
														v329 = bic_r(v299, v328);
														v330 = bic_r(v329, v158);
														v331 = any(&v330);
														if v331 {
															'b83: {
																v340 = lda_u32(add64(a0, splat64(308u64 as u64)), v330);
																v342 = lda_u32(add64(a0, splat64(312u64 as u64)), v330);
																v343 = i23cfc1d559ddeb47(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v330, a0, v340, v342, v207, v203);
																v344 = v343;
																v345 = and_r(v330, v344);
																v346 = any(&v345);
																if v346 {
																	'b84: {
																		v350 = lda_u64(add64(v207, splat64(72u64 as u64)), v345);
																		v352 = ne64(v350, splat64(0u64 as u64));
																		v353 = and_r(v345, v352);
																		v354 = any(&v353);
																		if v354 {
																			{ let a = l64(add64(v350, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v353); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																			break 'b84;
																		} else {
																			break 'b84;
																		}
																	}
																	v367 = bsl_r(v345, v203, v159);
																	v368 = orr_r(v158, v345);
																	(v357, v358) = (v368, v367);
																	break 'b83;
																} else {
																	(v357, v358) = (v158, v159);
																	break 'b83;
																}
															}
															v359 = bic_r(v330, v328);
															v360 = bic_r(v359, v357);
															v361 = any(&v360);
															if v361 {
																v371 = lda_u64(add64(v207, splat64(72u64 as u64)), v360);
																v373 = ne64(v371, splat64(0u64 as u64));
																v374 = and_r(v360, v373);
																v375 = any(&v374);
																if v375 {
																	{ let a = l64(add64(v371, splat64(8u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v374); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																	(v276, v277) = (v357, v358);
																	break 'b57;
																} else {
																	(v276, v277) = (v357, v358);
																	break 'b57;
																}
															} else {
																(v276, v277) = (v357, v358);
																break 'b57;
															}
														} else {
															(v276, v277) = (v158, v159);
															break 'b57;
														}
													} else {
														(v276, v277) = (v158, v159);
														break 'b57;
													}
												} else {
													(v276, v277) = (v158, v159);
													break 'b57;
												}
											}
											v278 = bic_r(v171, v276);
											(v157, v158, v159) = (v278, v276, v277);
											continue 'l16;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								}
								v162 = bic_r(v50, v158);
								v163 = any(&v162);
								if v163 {
									v382 = add64(a0, splat64(316u64 as u64));
									v383 = lda_u32(v382, v162);
									v385 = ceq_r(v383, splat(4294967295u32 as u32));
									v386 = and_r(v162, v385);
									v387 = bsl_r(v386, splat(4294967295u32 as u32), v159);
									v388 = orr_r(v158, v386);
									v389 = bic_r(v162, v388);
									v390 = any(&v389);
									if v390 {
										v393 = lda_u32(v382, v389);
										ic3ea26815365f297(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v389, a0, v393);
										(v152, v153) = (v388, v387);
										break 'b17;
									} else {
										(v152, v153) = (v388, v387);
										break 'b17;
									}
								} else {
									(v152, v153) = (v158, v159);
									break 'b17;
								}
							}
						} else {
							(v152, v153) = (v46, v47);
							break 'b17;
						}
					}
					v154 = bic_r(v41, v152);
					v155 = any(&v154);
					if v155 {
						(v41, v42, v43) = (v154, v152, v153);
						continue 'l3;
					} else {
						v39 = v153;
						break 'b4;
					}
				}
			}
		} else {
			v37 = if9f7aa1dd3a7b314(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v30);
			v39 = v37;
			break 'b4;
		}
	}
	return v39;
}

