//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `anti_rows_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2951a0484eaf767d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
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
				v113 = (((v70.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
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

/// `phase_encplan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2964c44302afab77(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v18: R<1>;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v72: u32;
	let mut v73: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v83: u32;
	let mut v116: u32;
	let mut v119: i64;
	let mut v122: i32;
	let mut v126: u32;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v128: u32;
	let mut v129: u32;
	let mut v131: i64;
	let mut v134: i32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v141: i64;
	let mut v144: i32;
	let mut v148: u32;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v153: bool;
	let mut v245: bool;
	let mut v100: u32;
	let mut v108: u32;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v247: R<1>;
	let mut v163: R<1>;
	let mut v166: R<2>;
	let mut v169: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v258: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v179: bool;
	let mut v262: R<1>;
	let mut v263: u64;
	let mut v264: u64;
	let mut v266: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v269: u32;
	let mut v275: R<1>;
	let mut v276: u64;
	let mut v277: u32;
	let mut v279: u64;
	let mut v281: R<1>;
	let mut v283: u32;
	let mut v284: u32;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: u64;
	let mut v296: u32;
	let mut v298: u64;
	let mut v301: R<1>;
	let mut v302: u32;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v181: R<1>;
	let mut v308: u32;
	let mut v328: u64;
	let mut v329: u64;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v340: R<1>;
	let mut v341: u64;
	let mut v342: u32;
	let mut v344: u64;
	let mut v346: u64;
	let mut v348: u64;
	let mut v350: u64;
	let mut v352: u64;
	let mut v354: u64;
	let mut v356: u64;
	let mut v359: u64;
	let mut v361: u64;
	let mut v363: u64;
	let mut v365: u32;
	let mut v366: u32;
	let mut v372: R<1>;
	let mut v373: u64;
	let mut v374: u32;
	let mut v376: u64;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v324: R<1>;
	let mut v744: bool;
	let mut v192: R<1>;
	let mut v193: u64;
	let mut v195: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u32;
	let mut v204: R<1>;
	let mut v205: u64;
	let mut v206: u32;
	let mut v208: u64;
	let mut v210: u64;
	let mut v212: u64;
	let mut v214: u64;
	let mut v216: u64;
	let mut v218: u64;
	let mut v220: u64;
	let mut v222: u32;
	let mut v223: u32;
	let mut v224: u32;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v309: u32;
	let mut v383: u64;
	let mut v384: i64;
	let mut v385: i64;
	let mut v387: R<1>;
	let mut v390: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: bool;
	let mut v235: R<1>;
	let mut v239: R<1>;
	let mut v314: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: u64;
	let mut v394: i64;
	let mut v395: u64;
	let mut v396: i64;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v736: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: u64;
	let mut v757: u64;
	let mut v758: u32;
	let mut v759: R<1>;
	let mut v762: R<1>;
	let mut v763: u64;
	let mut v764: u32;
	let mut v766: u64;
	let mut v768: u64;
	let mut v770: u64;
	let mut v772: u64;
	let mut v774: u64;
	let mut v776: u64;
	let mut v778: u64;
	let mut v780: u32;
	let mut v781: u32;
	let mut v782: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: bool;
	let mut v315: u32;
	let mut v316: u32;
	let mut v317: u32;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v405: u64;
	let mut v408: u64;
	let mut v410: u64;
	let mut v412: u64;
	let mut v415: u64;
	let mut v417: u64;
	let mut v420: u32;
	let mut v421: u32;
	let mut v427: R<1>;
	let mut v428: u64;
	let mut v429: u32;
	let mut v430: u32;
	let mut v432: u64;
	let mut v434: u64;
	let mut v436: u64;
	let mut v438: u64;
	let mut v440: u64;
	let mut v442: u64;
	let mut v444: u32;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v791: R<1>;
	let mut v793: u32;
	let mut v797: u32;
	let mut v805: u64;
	let mut v807: u32;
	let mut v808: u32;
	let mut v809: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: bool;
	let mut v818: R<1>;
	let mut v463: u64;
	let mut v456: u64;
	let mut v457: u64;
	let mut v458: u64;
	let mut v459: u64;
	let mut v461: u64;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v822: R<1>;
	let mut v824: R<1>;
	let mut v826: u64;
	let mut v827: u32;
	let mut v828: u64;
	let mut v829: u32;
	let mut v836: u32;
	let mut v844: u64;
	let mut v846: u32;
	let mut v847: u32;
	let mut v848: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v464: u64;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: bool;
	let mut v694: R<1>;
	let mut v698: R<1>;
	let mut v703: u32;
	let mut v704: u32;
	let mut v705: u32;
	let mut v706: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: bool;
	let mut v856: R<1>;
	let mut v470: u32;
	let mut v471: bool;
	let mut v472: R<1>;
	let mut v475: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: bool;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<2>;
	let mut v480: R<1>;
	let mut v722: u32;
	let mut v723: u32;
	let mut v724: u32;
	let mut v725: R<1>;
	let mut v727: R<1>;
	let mut v730: R<1>;
	let mut v481: bool;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v483: R<1>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v509: R<2>;
	let mut v511: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<2>;
	let mut v514: R<2>;
	let mut v515: R<1>;
	let mut v589: u32;
	let mut v590: u32;
	let mut v597: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v522: bool;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v614: u64;
	let mut v617: R<2>;
	let mut v618: R<1>;
	let mut v620: u32;
	let mut v621: u32;
	let mut v628: u32;
	let mut v636: u64;
	let mut v639: u64;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v532: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: bool;
	let mut v524: R<2>;
	let mut v585: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v648: u32;
	let mut v649: u32;
	let mut v656: u32;
	let mut v664: u64;
	let mut v666: R<2>;
	let mut v669: R<2>;
	let mut v540: u32;
	let mut v541: u32;
	let mut v547: R<1>;
	let mut v548: u64;
	let mut v549: u32;
	let mut v550: u32;
	let mut v551: u32;
	let mut v554: u64;
	let mut v557: u64;
	let mut v561: u32;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v529: R<1>;
	let mut v672: bool;
	let mut v673: u64;
	let mut v674: u64;
	let mut v573: u64;
	let mut v566: u64;
	let mut v567: u64;
	let mut v568: u64;
	let mut v569: u64;
	let mut v571: u64;
	let mut v680: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v691: R<1>;
	let mut v576: R<2>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v581: R<1>;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v46 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v47 = a0.wrapping_add(248u64);
		v48 = (((v47 as u64)) as *const u64).read_unaligned();
		v50 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v52 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v54 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v56 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		(((v48.wrapping_add(((v50 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v48.wrapping_add(((v50.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		if ((0u32 < v52)) {
			v72 = 0u32;
			'l3: loop {
				'b10: {
					v73 = any(&v9);
					if v73 {
						v83 = 0u32;
						'l9: loop {
							v84 = (cx.fp as u64).wrapping_add(12800);
							i20178be831e93d94(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v9, v47, v72, v83);
							v86 = (cx.fp as u64).wrapping_add(62976);
							core::ptr::copy((v86 as u64) as *const u8, (v84 as u64) as *mut u8, 32);
							v88 = (cx.fp as u64).wrapping_add(57856);
							core::ptr::copy((v47 as u64) as *const u8, (v88 as u64) as *mut u8, 104);
							v90 = (cx.fp as u64).wrapping_add(57904);
							v91 = (((v90 as u64)) as *const u32).read_unaligned();
							ia8705676e91aaad4(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v9, a0, v84, v91.wrapping_add(2u32.wrapping_mul(v72).wrapping_add(v83).wrapping_mul(128u32)));
							if v73 {
								v100 = v83.wrapping_add(1u32);
								if v73 {
									if ((v100 < 2u32)) {
										v83 = v100;
										continue 'l9;
									} else {
										break 'b10;
									}
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						}
					} else {
						break 'b10;
					}
				}
				if v73 {
					v108 = v72.wrapping_add(1u32);
					if v73 {
						if ((v108 < v52)) {
							v72 = v108;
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
	v76 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v77 = (v76 as u32);
	if ((v54 == 2u32)) {
		v116 = v77.wrapping_add(8u32);
		v119 = (((v116 & ((!3u32)))) as i64);
		v122 = (((a1.wrapping_add(((v116 as u64))) as u64)) as *const i32).read_unaligned();
		v126 = (v119.wrapping_add((((v122 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		(v150, v151, v152) = (v9, splat(0u32 as u32), v18);
		'l11: loop {
			v153 = any(&v150);
			if v153 {
				v156 = clt_r(v151, splat(v56 as u32));
				v157 = and_r(v150, v156);
				v158 = any(&v157);
				if v158 {
					v163 = add_r(add_r(splat(v126 as u32), mul_r(v151, splat(24u32 as u32))), splat(16u32 as u32));
					v166 = cat_w(and_r(v163, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
					v169 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v157, v163), 1);
					v173 = lo::<1, 2>(add64(v166, mul64(sx64(v169), splat64((8i64 as i64) as u64))));
					(v176, v177, v178) = (v157, splat(0u32 as u32), v152);
					'l34: loop {
						'b48: {
							v179 = any(&v176);
							if v179 {
								v186 = clt_r(v177, splat(v58 as u32));
								v187 = and_r(v176, v186);
								v188 = any(&v187);
								if v188 {
									v192 = add_r(v173, mul_r(v177, splat(64u32 as u32)));
									v193 = (cx.fp as u64).wrapping_add(57856);
									core::ptr::copy((v47 as u64) as *const u8, (v193 as u64) as *mut u8, 104);
									v195 = (cx.fp as u64).wrapping_add(57896);
									v196 = (((v195 as u64)) as *const u32).read_unaligned();
									v197 = (cx.fp as u64).wrapping_add(57952);
									v198 = (((v197 as u64)) as *const u32).read_unaligned();
									v204 = add_r(splat(v196 as u32), mul_r(add_r(mul_r(add_r(mul_r(v151, splat(v198 as u32)), v177), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
									v205 = (cx.fp as u64).wrapping_add(68352);
									v206 = (words1(v204)[first(&v187) & 15] as u32);
									i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v48, v206);
									v208 = (cx.fp as u64).wrapping_add(76800);
									core::ptr::copy((v208 as u64) as *const u8, (v205 as u64) as *mut u8, 88);
									v210 = (cx.fp as u64).wrapping_add(60416);
									if10b19591ab85741(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v205, 4294967295u32);
									v212 = (cx.fp as u64).wrapping_add(88576);
									core::ptr::copy((v212 as u64) as *const u8, (v210 as u64) as *mut u8, 248);
									v214 = (cx.fp as u64).wrapping_add(58368);
									i4b9f83a81bff4d8f(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v210);
									v216 = (cx.fp as u64).wrapping_add(86016);
									core::ptr::copy((v216 as u64) as *const u8, (v214 as u64) as *mut u8, 64);
									v218 = (cx.fp as u64).wrapping_add(71168);
									core::ptr::copy((v214 as u64) as *const u8, (v218 as u64) as *mut u8, 64);
									v220 = (cx.fp as u64).wrapping_add(13568);
									core::ptr::copy((v218 as u64) as *const u8, (v220 as u64) as *mut u8, 64);
									v222 = (words1(v192)[first(&v187) & 15] as u32);
									v223 = (words1(v151)[first(&v187) & 15] as u32);
									v224 = (words1(v177)[first(&v187) & 15] as u32);
									v225 = i6bceea3084976ee0(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v187, a1, v47, v222, v220, 0u32, v223, 0u32, v224, a2);
									v227 = ceq_r(v225, R([vdupq_n_u32(0); 1]));
									v228 = and_r(v187, v227);
									v229 = orr_r(v178, v228);
									v230 = bic_r(v187, v229);
									v231 = any(&v230);
									if v231 {
										v235 = bsl_r(v230, add_r(v177, splat(1u32 as u32)), v177);
										(v176, v177, v178) = (v230, v235, v229);
										continue 'l34;
									} else {
										v181 = v229;
										break 'b48;
									}
								} else {
									v181 = v178;
									break 'b48;
								}
							} else {
								v181 = v178;
								break 'b48;
							}
						}
						v182 = bic_r(v157, v181);
						v183 = any(&v182);
						if v183 {
							v239 = bsl_r(v182, add_r(v151, splat(1u32 as u32)), v151);
							(v150, v151, v152) = (v182, v239, v181);
							continue 'l11;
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
	} else {
		v128 = v77.wrapping_add(32u32);
		v129 = (!7u32);
		v131 = (((v128 & v129)) as i64);
		v134 = (((a1.wrapping_add(((v128 as u64))) as u64)) as *const i32).read_unaligned();
		v138 = (v131.wrapping_add((((v134 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v139 = v77.wrapping_add(40u32);
		v141 = (((v139 & v129)) as i64);
		v144 = (((a1.wrapping_add(((v139 as u64))) as u64)) as *const i32).read_unaligned();
		v148 = (v141.wrapping_add((((v144 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		(v242, v243, v244) = (v9, splat(0u32 as u32), v18);
		'l12: loop {
			'b29: {
				v245 = any(&v242);
				if v245 {
					v252 = clt_r(v243, splat(v56 as u32));
					v253 = and_r(v242, v252);
					v254 = any(&v253);
					if v254 {
						'b52: {
							v258 = add_r(splat(v138 as u32), mul_r(v243, splat(136u32 as u32)));
							if ((v54 == 3u32)) {
								'b49: {
									v262 = add_r(splat(v52 as u32), v243);
									v263 = (cx.fp as u64).wrapping_add(13824);
									v264 = (cx.fp as u64).wrapping_add(57856);
									core::ptr::copy((v47 as u64) as *const u8, (v264 as u64) as *mut u8, 104);
									v266 = (cx.fp as u64).wrapping_add(57896);
									v267 = (((v266 as u64)) as *const u32).read_unaligned();
									v268 = (cx.fp as u64).wrapping_add(57952);
									v269 = (((v268 as u64)) as *const u32).read_unaligned();
									v275 = add_r(splat(v267 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v269 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
									v276 = (cx.fp as u64).wrapping_add(17920);
									v277 = (words1(v275)[first(&v253) & 15] as u32);
									i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v253, v48, v277);
									v279 = (cx.fp as u64).wrapping_add(61440);
									core::ptr::copy((v279 as u64) as *const u8, (v276 as u64) as *mut u8, 88);
									v281 = add_r(splat(v56 as u32), v262);
									core::ptr::copy((v47 as u64) as *const u8, (v264 as u64) as *mut u8, 104);
									v283 = (((v266 as u64)) as *const u32).read_unaligned();
									v284 = (((v268 as u64)) as *const u32).read_unaligned();
									v291 = add_r(add_r(splat(v283 as u32), mul_r(add_r(mul_r(add_r(mul_r(v281, splat(v284 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
									v294 = ld_u32((0u64.wrapping_add((v48 as u64))) as *const u8, ix_on(v253, v291), 1);
									v295 = (cx.fp as u64).wrapping_add(15872);
									v296 = (words1(v294)[first(&v253) & 15] as u32);
									i1dc357355ce356a3(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v253, v276, v296);
									v298 = (cx.fp as u64).wrapping_add(81408);
									core::ptr::copy((v298 as u64) as *const u8, (v295 as u64) as *mut u8, 64);
									core::ptr::copy((v295 as u64) as *const u8, (v263 as u64) as *mut u8, 64);
									v301 = add_r(v258, splat(8u32 as u32));
									v302 = (((v263 as u64)) as *const u32).read_unaligned();
									if ((v302 == 5u32)) {
										v308 = 2u32;
										break 'b49;
									} else {
										v308 = 0u32;
										break 'b49;
									}
								}
								'b66: {
									v309 = (((v263 as u64)) as *const u32).read_unaligned();
									if ((v309 == 5u32)) {
										v314 = v262;
										break 'b66;
									} else {
										v314 = splat(0u32 as u32);
										break 'b66;
									}
								}
								v315 = (words1(v301)[first(&v253) & 15] as u32);
								v316 = (words1(v243)[first(&v253) & 15] as u32);
								v317 = (words1(v314)[first(&v253) & 15] as u32);
								v318 = i6bceea3084976ee0(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v253, a1, v47, v315, v263, v308, v316, v317, 0u32, a2);
								v320 = ceq_r(v318, R([vdupq_n_u32(0); 1]));
								v321 = and_r(v253, v320);
								v322 = orr_r(v244, v321);
								v324 = v322;
								break 'b52;
							} else {
								if v254 {
									'b61: {
										v328 = (cx.fp as u64).wrapping_add(13568);
										v329 = (cx.fp as u64).wrapping_add(57856);
										core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
										v331 = (cx.fp as u64).wrapping_add(57896);
										v332 = (((v331 as u64)) as *const u32).read_unaligned();
										v333 = (cx.fp as u64).wrapping_add(57952);
										v334 = (((v333 as u64)) as *const u32).read_unaligned();
										v340 = add_r(splat(v332 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v334 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
										v341 = (cx.fp as u64).wrapping_add(68352);
										v342 = (words1(v340)[first(&v253) & 15] as u32);
										i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v253, v48, v342);
										v344 = (cx.fp as u64).wrapping_add(76800);
										core::ptr::copy((v344 as u64) as *const u8, (v341 as u64) as *mut u8, 88);
										v346 = (cx.fp as u64).wrapping_add(60416);
										if10b19591ab85741(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v253, v341, 4294967295u32);
										v348 = (cx.fp as u64).wrapping_add(88576);
										core::ptr::copy((v348 as u64) as *const u8, (v346 as u64) as *mut u8, 248);
										v350 = (cx.fp as u64).wrapping_add(58368);
										i4b9f83a81bff4d8f(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v253, v346);
										v352 = (cx.fp as u64).wrapping_add(86016);
										core::ptr::copy((v352 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
										v354 = (cx.fp as u64).wrapping_add(71168);
										core::ptr::copy((v350 as u64) as *const u8, (v354 as u64) as *mut u8, 64);
										v356 = (cx.fp as u64).wrapping_add(15616);
										core::ptr::copy((v354 as u64) as *const u8, (v356 as u64) as *mut u8, 64);
										core::ptr::copy((v356 as u64) as *const u8, (v328 as u64) as *mut u8, 64);
										v359 = (cx.fp as u64).wrapping_add(17664);
										core::ptr::copy((v328 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
										v361 = (cx.fp as u64).wrapping_add(19712);
										core::ptr::copy((v328 as u64) as *const u8, (v361 as u64) as *mut u8, 64);
										v363 = (cx.fp as u64).wrapping_add(22784);
										core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
										v365 = (((v331 as u64)) as *const u32).read_unaligned();
										v366 = (((v333 as u64)) as *const u32).read_unaligned();
										v372 = add_r(splat(v365 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v366 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
										v373 = (cx.fp as u64).wrapping_add(25600);
										v374 = (words1(v372)[first(&v253) & 15] as u32);
										i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v253, v48, v374);
										v376 = (cx.fp as u64).wrapping_add(61440);
										core::ptr::copy((v376 as u64) as *const u8, (v373 as u64) as *mut u8, 88);
										core::ptr::copy((v373 as u64) as *const u8, (v363 as u64) as *mut u8, 88);
										v379 = i3c4154e28b29d9af(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v253, v46, v56, v243);
										v380 = (v60 > 16u32);
										if v380 {
											v383 = (cx.fp as u64).wrapping_add(22792);
											v384 = (((v383 as u64)) as *const i64).read_unaligned();
											v385 = (((v363 as u64)) as *const i64).read_unaligned();
											v387 = bsl_r(v253, splat(if ((v384 >= v385)) { u32::MAX } else { 0 }), splat(if v380 { u32::MAX } else { 0 }));
											v390 = v387;
											break 'b61;
										} else {
											v390 = splat(if v380 { u32::MAX } else { 0 });
											break 'b61;
										}
									}
									'b73: {
										v391 = v390;
										v392 = and_r(v253, v391);
										v393 = (cx.fp as u64).wrapping_add(22792);
										v394 = (((base_on(&v392, (v393 as u64)) as u64)) as *const i64).read_unaligned();
										v395 = (v394 as u64);
										v396 = (((base_on(&v392, (v363 as u64)) as u64)) as *const i64).read_unaligned();
										v401 = and_r(v390, splat(if ((v395.wrapping_sub(((v396 as u64))) >= 262144u64)) { u32::MAX } else { 0 }));
										v402 = and_r(v253, v401);
										v403 = any(&v402);
										if v403 {
											'b77: {
												v405 = (cx.fp as u64).wrapping_add(29184);
												core::ptr::write_bytes((v405 as u64) as *mut u8, 0, 12);
												(((v405 as u64)) as *mut u32).write_unaligned(1u32);
												v408 = (cx.fp as u64).wrapping_add(29188);
												(((v408 as u64)) as *mut u32).write_unaligned(3u32);
												v410 = (cx.fp as u64).wrapping_add(29192);
												(((v410 as u64)) as *mut u32).write_unaligned(4u32);
												v412 = (cx.fp as u64).wrapping_add(29696);
												core::ptr::write_bytes((v412 as u64) as *mut u8, 0, 12);
												(((v412 as u64)) as *mut u32).write_unaligned(3u32);
												v415 = (cx.fp as u64).wrapping_add(29700);
												(((v415 as u64)) as *mut u32).write_unaligned(4u32);
												v417 = (cx.fp as u64).wrapping_add(29704);
												(((v417 as u64)) as *mut u32).write_unaligned(6u32);
												core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
												v420 = (((v331 as u64)) as *const u32).read_unaligned();
												v421 = (((v333 as u64)) as *const u32).read_unaligned();
												v427 = add_r(splat(v420 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v421 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
												v428 = (cx.fp as u64).wrapping_add(40448);
												v429 = (words1(v243)[first(&v402) & 15] as u32);
												v430 = (words1(v427)[first(&v402) & 15] as u32);
												ia2efc501a923ab86(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v402, a0, v429, 0u32, v60, v430);
												v432 = (cx.fp as u64).wrapping_add(80896);
												core::ptr::copy((v432 as u64) as *const u8, (v428 as u64) as *mut u8, 88);
												v434 = (cx.fp as u64).wrapping_add(32512);
												if10b19591ab85741(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v402, v428, 4294967295u32);
												v436 = (cx.fp as u64).wrapping_add(73216);
												core::ptr::copy((v436 as u64) as *const u8, (v434 as u64) as *mut u8, 248);
												v438 = (cx.fp as u64).wrapping_add(30464);
												i4b9f83a81bff4d8f(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v402, v434);
												v440 = (cx.fp as u64).wrapping_add(70656);
												core::ptr::copy((v440 as u64) as *const u8, (v438 as u64) as *mut u8, 64);
												v442 = (cx.fp as u64).wrapping_add(57856);
												core::ptr::copy((v438 as u64) as *const u8, (v442 as u64) as *mut u8, 64);
												v444 = (((v442 as u64)) as *const u32).read_unaligned();
												if ((v444 == 0u32)) {
													v463 = 0u64;
													break 'b77;
												} else {
													v456 = (cx.fp as u64).wrapping_add(57904);
													v457 = (((v456 as u64)) as *const u64).read_unaligned();
													v458 = (cx.fp as u64).wrapping_add(57912);
													v459 = (((v458 as u64)) as *const u64).read_unaligned();
													v461 = 8u64.wrapping_mul(v457.wrapping_add(v459));
													v463 = v461;
													break 'b77;
												}
											}
											'b86: {
												v464 = v463.wrapping_add(128u64);
												v465 = cne_r(v379, splat(0u32 as u32));
												v466 = v465;
												v467 = and_r(v402, v466);
												v468 = any(&v467);
												if v468 {
													v470 = (words1(v243)[first(&v467) & 15] as u32);
													v471 = i0916c1abe678212c(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v467, a0, v470, v60);
													v472 = bsl_r(v467, splat(if v471 { u32::MAX } else { 0 }), v465);
													v475 = v472;
													break 'b86;
												} else {
													v475 = v465;
													break 'b86;
												}
											}
											(v477, v478, v479, v480) = (v402, splat(0u32 as u32), splat64(v464 as u64), splat(3u32 as u32));
											'l89: loop {
												'b95: {
													v481 = any(&v477);
													if v481 {
														v488 = clt_r(v478, splat(3u32 as u32));
														v489 = and_r(v477, v488);
														v490 = any(&v489);
														if v490 {
															'b101: {
																v493 = cgt_r(v478, splat(0u32 as u32));
																v495 = and_r(v493, ceq_r(v379, splat(0u32 as u32)));
																v496 = ceq_r(v478, splat(1u32 as u32));
																v501 = orr_r(v495, and_r(and_r(v496, cne_r(v379, splat(2u32 as u32))), v475));
																v502 = and_r(v489, v501);
																v503 = bic_r(v489, v502);
																v504 = bic_r(v503, v244);
																v505 = any(&v504);
																if v505 {
																	v509 = mul64(cat_w(v478, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																	v511 = ld_u32((0u64.wrapping_add((v405 as u64))) as *const u8, ix_on(v504, v478), 4);
																	(v519, v520, v521) = (v504, v511, splat64(0u64 as u64));
																	'l100: loop {
																		'b112: {
																			v522 = any(&v519);
																			if v522 {
																				v532 = ld_u32((0u64.wrapping_add((v412 as u64))) as *const u8, ix_on(v519, v478), 4);
																				v534 = clt_r(v520, v532);
																				v535 = and_r(v519, v534);
																				v536 = any(&v535);
																				if v536 {
																					'b118: {
																						core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
																						v540 = (((v331 as u64)) as *const u32).read_unaligned();
																						v541 = (((v333 as u64)) as *const u32).read_unaligned();
																						v547 = add_r(splat(v540 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v541 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v520), splat(128u32 as u32)));
																						v548 = (cx.fp as u64).wrapping_add(54272);
																						v549 = (words1(v243)[first(&v535) & 15] as u32);
																						v550 = (words1(v520)[first(&v535) & 15] as u32);
																						v551 = (words1(v547)[first(&v535) & 15] as u32);
																						ia2efc501a923ab86(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v535, a0, v549, v550, v60, v551);
																						core::ptr::copy((v432 as u64) as *const u8, (v548 as u64) as *mut u8, 88);
																						v554 = (cx.fp as u64).wrapping_add(46336);
																						if10b19591ab85741(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v535, v548, 4294967295u32);
																						core::ptr::copy((v436 as u64) as *const u8, (v554 as u64) as *mut u8, 248);
																						v557 = (cx.fp as u64).wrapping_add(44288);
																						i4b9f83a81bff4d8f(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v535, v554);
																						core::ptr::copy((v440 as u64) as *const u8, (v557 as u64) as *mut u8, 64);
																						core::ptr::copy((v557 as u64) as *const u8, (v442 as u64) as *mut u8, 64);
																						v561 = (((v442 as u64)) as *const u32).read_unaligned();
																						if ((v561 == 0u32)) {
																							v573 = 0u64;
																							break 'b118;
																						} else {
																							v566 = (cx.fp as u64).wrapping_add(57904);
																							v567 = (((v566 as u64)) as *const u64).read_unaligned();
																							v568 = (cx.fp as u64).wrapping_add(57912);
																							v569 = (((v568 as u64)) as *const u64).read_unaligned();
																							v571 = 8u64.wrapping_mul(v567.wrapping_add(v569));
																							v573 = v571;
																							break 'b118;
																						}
																					}
																					v576 = bsl_w(v535, add64(v521, splat64(v573.wrapping_add(128u64) as u64)), v521);
																					v577 = bic_r(v535, v244);
																					v578 = any(&v577);
																					if v578 {
																						v581 = bsl_r(v577, add_r(v520, splat(1u32 as u32)), v520);
																						(v519, v520, v521) = (v577, v581, v576);
																						continue 'l100;
																					} else {
																						v524 = v576;
																						break 'b112;
																					}
																				} else {
																					v524 = v521;
																					break 'b112;
																				}
																			} else {
																				v524 = v521;
																				break 'b112;
																			}
																		}
																		v526 = lt64(v524, v479);
																		v527 = and_r(v504, v526);
																		v528 = bsl_w(v527, v524, v479);
																		v529 = bsl_r(v527, v478, v480);
																		(v514, v515) = (v528, v529);
																		break 'b101;
																	}
																} else {
																	(v514, v515) = (v479, v480);
																	break 'b101;
																}
															}
															v516 = bic_r(v489, v244);
															v517 = any(&v516);
															if v517 {
																v585 = bsl_r(v516, add_r(v478, splat(1u32 as u32)), v478);
																(v477, v478, v479, v480) = (v516, v585, v514, v515);
																continue 'l89;
															} else {
																v483 = v515;
																break 'b95;
															}
														} else {
															v483 = v480;
															break 'b95;
														}
													} else {
														v483 = v480;
														break 'b95;
													}
												}
												v484 = bic_r(v402, v244);
												v485 = any(&v484);
												if v485 {
													core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
													v589 = (((v331 as u64)) as *const u32).read_unaligned();
													v590 = (((v333 as u64)) as *const u32).read_unaligned();
													v597 = add_r(add_r(splat(v589 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v590 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(88u32 as u32));
													v600 = ld_u32((0u64.wrapping_add((v48 as u64))) as *const u8, ix_on(v484, v597), 1);
													v601 = cne_r(v600, splat(0u32 as u32));
													v602 = clt_r(v483, splat(3u32 as u32));
													v603 = ceq_r(v483, splat(1u32 as u32));
													v609 = and_r(v602, ceq_r(and_r(and_r(v603, cne_r(v379, splat(2u32 as u32))), v601), R([vdupq_n_u32(0); 1])));
													v610 = and_r(v484, v609);
													v611 = any(&v610);
													if v611 {
														'b113: {
															v614 = (cx.fp as u64).wrapping_add(43776);
															v617 = add64(splat64(v405 as u64), mul64(cat_w(v483, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v618 = ld_u32((0u64.wrapping_add((v405 as u64))) as *const u8, ix_on(v610, v483), 4);
															core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
															v620 = (((v331 as u64)) as *const u32).read_unaligned();
															v621 = (((v333 as u64)) as *const u32).read_unaligned();
															v628 = (words1(add_r(splat(v620 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v621 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v618), splat(128u32 as u32))))[first(&v610) & 15] as u32);
															i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v610, v48, v628);
															core::ptr::copy((v344 as u64) as *const u8, (v341 as u64) as *mut u8, 88);
															if10b19591ab85741(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v610, v341, 4294967295u32);
															core::ptr::copy((v348 as u64) as *const u8, (v346 as u64) as *mut u8, 248);
															i4b9f83a81bff4d8f(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v610, v346);
															core::ptr::copy((v352 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
															core::ptr::copy((v350 as u64) as *const u8, (v354 as u64) as *mut u8, 64);
															v636 = (cx.fp as u64).wrapping_add(45824);
															core::ptr::copy((v354 as u64) as *const u8, (v636 as u64) as *mut u8, 64);
															core::ptr::copy((v636 as u64) as *const u8, (v614 as u64) as *mut u8, 64);
															v639 = (cx.fp as u64).wrapping_add(47872);
															v640 = v603;
															v641 = bic_r(v610, v640);
															v642 = any(&v641);
															if v642 {
																v645 = ld_u32((0u64.wrapping_add((v405 as u64))) as *const u8, ix_on(v641, v483), 4);
																v646 = add_r(v645, splat(1u32 as u32));
																core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
																v648 = (((v331 as u64)) as *const u32).read_unaligned();
																v649 = (((v333 as u64)) as *const u32).read_unaligned();
																v656 = (words1(add_r(splat(v648 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v649 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v646), splat(128u32 as u32))))[first(&v641) & 15] as u32);
																i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v641, v48, v656);
																core::ptr::copy((v344 as u64) as *const u8, (v341 as u64) as *mut u8, 88);
																if10b19591ab85741(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v641, v341, 4294967295u32);
																core::ptr::copy((v348 as u64) as *const u8, (v346 as u64) as *mut u8, 248);
																i4b9f83a81bff4d8f(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v641, v346);
																core::ptr::copy((v352 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
																core::ptr::copy((v350 as u64) as *const u8, (v354 as u64) as *mut u8, 64);
																v664 = (cx.fp as u64).wrapping_add(49920);
																core::ptr::copy((v354 as u64) as *const u8, (v664 as u64) as *mut u8, 64);
																v666 = bsl_w(v641, splat64(v664 as u64), splat64(v614 as u64));
																v669 = v666;
																break 'b113;
															} else {
																v669 = splat64(v614 as u64);
																break 'b113;
															}
														}
														{ let f = l64(v669); core::ptr::copy(f[first(&v610) & 15] as *const u8, (v639 as u64) as *mut u8, 64); }
														v672 = (words1(cne_r(v483, splat(1u32 as u32)))[first(&v610) & 15] != 0);
														v673 = ie556e1cbada3e71a(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v610, v614, v639, v672);
														v674 = ie556e1cbada3e71a(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v610, v328, v328, false);
														if ((v673 < v674)) {
															core::ptr::copy((v614 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
															core::ptr::copy((v639 as u64) as *const u8, (v361 as u64) as *mut u8, 64);
															v680 = bsl_r(v610, bsl_r(v641, splat(18u32 as u32), splat(0u32 as u32)), splat(0u32 as u32));
															v682 = ceq_r(v483, splat(0u32 as u32));
															v683 = bic_r(v610, v682);
															v685 = bsl_r(v610, bsl_r(v683, splat(1u32 as u32), splat(0u32 as u32)), splat(0u32 as u32));
															v686 = ld_u32((0u64.wrapping_add((v405 as u64))) as *const u8, ix_on(v610, v483), 4);
															v687 = bsl_r(v610, v686, splat(0u32 as u32));
															v688 = ld_u32(base_on(&v641, 0u64.wrapping_add((v405 as u64))), ix_on(v641, v483), 4);
															v691 = bsl_r(v610, bsl_r(v641, add_r(v688, splat(1u32 as u32)), splat(0u32 as u32)), splat(0u32 as u32));
															(v448, v449, v450, v451) = (v680, v685, v687, v691);
															break 'b73;
														} else {
															(v448, v449, v450, v451) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b73;
														}
													} else {
														(v448, v449, v450, v451) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b73;
													}
												} else {
													(v448, v449, v450, v451) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b73;
												}
											}
										} else {
											(v448, v449, v450, v451) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b73;
										}
									}
									v452 = bic_r(v253, v244);
									v453 = any(&v452);
									if v453 {
										v694 = add_r(v258, splat(0u32 as u32));
										{ let i = words1(v694); stj_u32(v452, v448, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v698 = add_r(v258, splat(4u32 as u32));
										{ let i = words1(v698); stj_u32(v452, v449, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v703 = (words1(add_r(v258, splat(8u32 as u32)))[first(&v452) & 15] as u32);
										v704 = (words1(v243)[first(&v452) & 15] as u32);
										v705 = (words1(v450)[first(&v452) & 15] as u32);
										v706 = i6bceea3084976ee0(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v452, a1, v47, v703, v359, 0u32, v704, v705, 0u32, a2);
										v708 = ceq_r(v706, R([vdupq_n_u32(0); 1]));
										v709 = and_r(v452, v708);
										v710 = orr_r(v244, v709);
										v711 = bic_r(v452, v710);
										v712 = any(&v711);
										if v712 {
											'b90: {
												v715 = cne_r(v448, splat(0u32 as u32));
												v716 = v715;
												v717 = and_r(v711, v716);
												v718 = any(&v717);
												if v718 {
													v722 = (words1(add_r(v258, splat(72u32 as u32)))[first(&v717) & 15] as u32);
													v723 = (words1(v243)[first(&v717) & 15] as u32);
													v724 = (words1(v451)[first(&v717) & 15] as u32);
													v725 = i6bceea3084976ee0(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v717, a1, v47, v722, v361, 0u32, v723, v724, 0u32, a2);
													v727 = bsl_r(v717, ceq_r(v725, R([vdupq_n_u32(0); 1])), v715);
													v730 = v727;
													break 'b90;
												} else {
													v730 = v715;
													break 'b90;
												}
											}
											v731 = v730;
											v732 = and_r(v711, v731);
											v733 = orr_r(v710, v732);
											v324 = v733;
											break 'b52;
										} else {
											v324 = v710;
											break 'b52;
										}
									} else {
										v324 = v244;
										break 'b52;
									}
								} else {
									v324 = v244;
									break 'b52;
								}
							}
						}
						v325 = bic_r(v253, v324);
						v326 = any(&v325);
						if v326 {
							v736 = bsl_r(v325, add_r(v243, splat(1u32 as u32)), v243);
							(v242, v243, v244) = (v325, v736, v324);
							continue 'l12;
						} else {
							v247 = v324;
							break 'b29;
						}
					} else {
						v247 = v244;
						break 'b29;
					}
				} else {
					v247 = v244;
					break 'b29;
				}
			}
			v248 = bic_r(v9, v247);
			v249 = any(&v248);
			if v249 {
				(v741, v742, v743) = (v248, splat(0u32 as u32), v247);
				'l45: loop {
					v744 = any(&v741);
					if v744 {
						v747 = clt_r(v742, splat(v52 as u32));
						v748 = and_r(v741, v747);
						v749 = any(&v748);
						if v749 {
							'b76: {
								v753 = add_r(splat(v148 as u32), mul_r(v742, splat(200u32 as u32)));
								v754 = add_r(v753, splat(8u32 as u32));
								v755 = (cx.fp as u64).wrapping_add(57856);
								core::ptr::copy((v47 as u64) as *const u8, (v755 as u64) as *mut u8, 104);
								v757 = (cx.fp as u64).wrapping_add(57904);
								v758 = (((v757 as u64)) as *const u32).read_unaligned();
								v759 = mul_r(splat(2u32 as u32), v742);
								v762 = add_r(splat(v758 as u32), mul_r(add_r(v759, splat(0u32 as u32)), splat(128u32 as u32)));
								v763 = (cx.fp as u64).wrapping_add(68352);
								v764 = (words1(v762)[first(&v748) & 15] as u32);
								i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v748, v48, v764);
								v766 = (cx.fp as u64).wrapping_add(76800);
								core::ptr::copy((v766 as u64) as *const u8, (v763 as u64) as *mut u8, 88);
								v768 = (cx.fp as u64).wrapping_add(60416);
								if10b19591ab85741(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v748, v763, 4294967295u32);
								v770 = (cx.fp as u64).wrapping_add(88576);
								core::ptr::copy((v770 as u64) as *const u8, (v768 as u64) as *mut u8, 248);
								v772 = (cx.fp as u64).wrapping_add(58368);
								i4b9f83a81bff4d8f(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v748, v768);
								v774 = (cx.fp as u64).wrapping_add(86016);
								core::ptr::copy((v774 as u64) as *const u8, (v772 as u64) as *mut u8, 64);
								v776 = (cx.fp as u64).wrapping_add(71168);
								core::ptr::copy((v772 as u64) as *const u8, (v776 as u64) as *mut u8, 64);
								v778 = (cx.fp as u64).wrapping_add(13568);
								core::ptr::copy((v776 as u64) as *const u8, (v778 as u64) as *mut u8, 64);
								v780 = (words1(v754)[first(&v748) & 15] as u32);
								v781 = (words1(v742)[first(&v748) & 15] as u32);
								v782 = i6bceea3084976ee0(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v748, a1, v47, v780, v778, 1u32, v781, 0u32, 0u32, a2);
								v784 = ceq_r(v782, R([vdupq_n_u32(0); 1]));
								v785 = and_r(v748, v784);
								v786 = orr_r(v743, v785);
								v787 = bic_r(v748, v786);
								v788 = any(&v787);
								if v788 {
									v791 = add_r(v753, splat(72u32 as u32));
									core::ptr::copy((v47 as u64) as *const u8, (v755 as u64) as *mut u8, 104);
									v793 = (((v757 as u64)) as *const u32).read_unaligned();
									v797 = (words1(add_r(splat(v793 as u32), mul_r(add_r(v759, splat(1u32 as u32)), splat(128u32 as u32))))[first(&v787) & 15] as u32);
									i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v787, v48, v797);
									core::ptr::copy((v766 as u64) as *const u8, (v763 as u64) as *mut u8, 88);
									if10b19591ab85741(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v787, v763, 4294967295u32);
									core::ptr::copy((v770 as u64) as *const u8, (v768 as u64) as *mut u8, 248);
									i4b9f83a81bff4d8f(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v787, v768);
									core::ptr::copy((v774 as u64) as *const u8, (v772 as u64) as *mut u8, 64);
									core::ptr::copy((v772 as u64) as *const u8, (v776 as u64) as *mut u8, 64);
									v805 = (cx.fp as u64).wrapping_add(15616);
									core::ptr::copy((v776 as u64) as *const u8, (v805 as u64) as *mut u8, 64);
									v807 = (words1(v791)[first(&v787) & 15] as u32);
									v808 = (words1(v742)[first(&v787) & 15] as u32);
									v809 = i6bceea3084976ee0(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v787, a1, v47, v807, v805, 1u32, v808, 1u32, 0u32, a2);
									v811 = ceq_r(v809, R([vdupq_n_u32(0); 1]));
									v812 = and_r(v787, v811);
									v813 = orr_r(v786, v812);
									v814 = bic_r(v787, v813);
									v815 = any(&v814);
									if v815 {
										v822 = add_r(v753, splat(136u32 as u32));
										v824 = add_r(splat(v56.wrapping_add(v62) as u32), v742);
										core::ptr::copy((v47 as u64) as *const u8, (v755 as u64) as *mut u8, 104);
										v826 = (cx.fp as u64).wrapping_add(57896);
										v827 = (((v826 as u64)) as *const u32).read_unaligned();
										v828 = (cx.fp as u64).wrapping_add(57952);
										v829 = (((v828 as u64)) as *const u32).read_unaligned();
										v836 = (words1(add_r(splat(v827 as u32), mul_r(add_r(mul_r(add_r(mul_r(v824, splat(v829 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))))[first(&v814) & 15] as u32);
										i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v814, v48, v836);
										core::ptr::copy((v766 as u64) as *const u8, (v763 as u64) as *mut u8, 88);
										if10b19591ab85741(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v814, v763, 4294967295u32);
										core::ptr::copy((v770 as u64) as *const u8, (v768 as u64) as *mut u8, 248);
										i4b9f83a81bff4d8f(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v814, v768);
										core::ptr::copy((v774 as u64) as *const u8, (v772 as u64) as *mut u8, 64);
										core::ptr::copy((v772 as u64) as *const u8, (v776 as u64) as *mut u8, 64);
										v844 = (cx.fp as u64).wrapping_add(17664);
										core::ptr::copy((v776 as u64) as *const u8, (v844 as u64) as *mut u8, 64);
										v846 = (words1(v822)[first(&v814) & 15] as u32);
										v847 = (words1(v824)[first(&v814) & 15] as u32);
										v848 = i6bceea3084976ee0(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v814, a1, v47, v846, v844, 0u32, v847, 0u32, 0u32, a2);
										v850 = ceq_r(v848, R([vdupq_n_u32(0); 1]));
										v851 = and_r(v814, v850);
										v852 = orr_r(v813, v851);
										v818 = v852;
										break 'b76;
									} else {
										v818 = v813;
										break 'b76;
									}
								} else {
									v818 = v786;
									break 'b76;
								}
							}
							v819 = bic_r(v748, v818);
							v820 = any(&v819);
							if v820 {
								v856 = bsl_r(v819, add_r(v742, splat(1u32 as u32)), v742);
								(v741, v742, v743) = (v819, v856, v818);
								continue 'l45;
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
		}
	}
}

/// `src_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2997757f3ac0b186(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: bool) {
	let mut v6: R<1>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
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
	let mut v107: u64;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v95: R<2>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: u32;
	v6 = k;
	v18 = fla((cx.fp as u64).wrapping_add(6400), 216);
	cpy(at((cx.fp as u64).wrapping_add(6400), iota(0), 216), l64(a0), &v6, 176);
	v20 = fla((cx.fp as u64).wrapping_add(6584), 216);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, splat(v22 as u32));
	{ let i = words1(iota(0)); stj_u64(v6, add64(v23, splat64(432u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6584)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	if a3 {
		v27 = fla((cx.fp as u64).wrapping_add(6576), 216);
		v29 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v30 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, splat(v29 as u32));
		{ let i = words1(iota(0)); stj_u64(v6, v30, |j| (((cx.fp as u64).wrapping_add(6576)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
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
		v74 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, splat(v73 as u32));
		v75 = (((v57 as u64)) as *const u32).read_unaligned();
		v76 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, splat(v75 as u32));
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
						'b11: {
							v105 = fla((cx.fp as u64).wrapping_add(14592), 80);
							v106 = fla((cx.fp as u64).wrapping_add(17152), 80);
							v107 = (l64(a0)[first(&v101) & 15] as u64);
							v109 = eq64(a0, splat64(v107 as u64));
							v110 = bic_r(v101, v109);
							v111 = any(&v110);
							if v111 {
								i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v101, a0, v92);
								v115 = fla((cx.fp as u64).wrapping_add(35840), 80);
								cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(35840), &v101, 80);
								break 'b11;
							} else {
								ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v101, v107, v92);
								v119 = fla((cx.fp as u64).wrapping_add(35840), 80);
								cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(35840), &v101, 80);
								break 'b11;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(17152), &v101, 80);
						v123 = fla((cx.fp as u64).wrapping_add(14640), 80);
						v124 = ld_u32(((cx.fp as u64).wrapping_add(14640)) as *const u8, iota(0), 80);
						v125 = fla((cx.fp as u64).wrapping_add(14636), 80);
						v126 = ld_u32(((cx.fp as u64).wrapping_add(14636)) as *const u8, iota(0), 80);
						v127 = sub_r(v124, v126);
						v128 = i42fbaff1daa27655(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v101, v105);
						v129 = add_r(v127, v128);
						v130 = ld_u32(((cx.fp as u64).wrapping_add(6612)) as *const u8, iota(0), 216);
						{ let i = words1(iota(0)); stj_u32(v101, add_r(v130, v129), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
						v133 = fla((cx.fp as u64).wrapping_add(14644), 80);
						v134 = ld_u32(((cx.fp as u64).wrapping_add(14644)) as *const u8, iota(0), 80);
						v135 = bsl_r(v101, v134, v92);
						if v102 {
							v138 = if any(&v101) { v91.wrapping_add(1u32) } else { v91 };
							(v90, v91, v92) = (v101, v138, v135);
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

/// `order_rank_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i299e8009cad4edbd(cx: Cx) {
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
	ia9e77bd14d96f6bd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_digests_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a210a3f33382db0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v118: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 15] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v122 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v52, v66, v69, false);
			v124 = fla((cx.fp as u64).wrapping_add(66560), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(66560), &v7, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v7, 216);
			v127 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v128 = v66.wrapping_add(4u64);
			v129 = (((v128 as u64)) as *const u32).read_unaligned();
			v130 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v52, v129);
			v131 = fla((cx.fp as u64).wrapping_add(21204), 216);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(21204)) as *const u8, iota(0), 216);
			v133 = fla((cx.fp as u64).wrapping_add(36864), 64);
			i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v130, v132);
			v135 = fla((cx.fp as u64).wrapping_add(49664), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(49664), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v7, 64);
			v138 = (((v128 as u64)) as *const u32).read_unaligned();
			v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v52, v138);
			v140 = fla((cx.fp as u64).wrapping_add(39168), 104);
			v142 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v143 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v52, v142);
			v144 = fla((cx.fp as u64).wrapping_add(46592), 64);
			cpyb((cx.fp as u64).wrapping_add(46592), (cx.fp as u64).wrapping_add(34816), &v7, 64);
			v146 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v7);
			v149 = fla((cx.fp as u64).wrapping_add(42496), 104);
			i95e8986639c9f3f2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, splat64(v143 as u64), v121, v148);
			v151 = fla((cx.fp as u64).wrapping_add(72704), 104);
			cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(72704), &v7, 104);
			cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v7, 104);
			i83835a98f3b07cbc(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v121, v127, v140, v78, a30, a31, a28);
			return ;
		}
	}
}

/// `sk_estimate`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a22520c3af79eb6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v8: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v54: u64;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	'b5: {
		v8 = k;
		v17 = eq64(a2, splat64(0u64 as u64));
		v18 = and_r(v8, v17);
		v19 = bic_r(v8, v18);
		v20 = any(&v19);
		if v20 {
			'b8: {
				v23 = eq64(a0, splat64(0u64 as u64));
				v24 = bic_r(v19, v23);
				v25 = any(&v24);
				if v25 {
					'b9: {
						v30 = cgt_r(a1, splat(0u32 as u32));
						v31 = 2u64.wrapping_mul(51756994932945512u64);
						v35 = and_r(v30, ge64(mul64(splat64(1280u64 as u64), a0), splat64(v31 as u64)));
						v36 = and_r(v24, v35);
						v37 = bic_r(v24, v35);
						v38 = any(&v36);
						if v38 {
							v54 = (((256u64 & 0u64.wrapping_sub(256u64))).leading_zeros() as u64);
							v58 = ((63u32.wrapping_sub(((v54 as u32))) as u64)).wrapping_shl(30u64 as u32);
							v60 = i5de6eadad5c850a4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v36, cat_w(a1, R([vdupq_n_u32(0); 1])));
							v62 = mul64(sub64(splat64(v58 as u64), v60), splat64(11629080u64 as u64));
							v66 = bsl_w(v36, shr64(add64(v62, splat64(1u64.wrapping_shl(45u64 as u32) as u64)), (46u64 as u32) % 64), a2);
							v69 = v66;
							break 'b9;
						} else {
							v69 = a2;
							break 'b9;
						}
					}
					v70 = any(&v37);
					if v70 {
						v73 = add64(splat64(51756994932945512u64 as u64), shr64(a0, 1));
						v75 = bsl_w(v37, bsl_w(v37, { let w0 = l64(v73); let w1 = l64(a0); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v69);
						v41 = v75;
						break 'b8;
					} else {
						v41 = v69;
						break 'b8;
					}
				} else {
					v41 = a2;
					break 'b8;
				}
			}
			v43 = lt64(v41, splat64(1u64 as u64));
			v44 = bic_r(v19, v43);
			v46 = lt64(a2, v41);
			v47 = bic_r(v44, v46);
			v50 = bsl_w(v19, bsl_w(v44, bsl_w(v47, v41, a2), splat64(1u64 as u64)), splat64(0u64 as u64));
			v28 = v50;
			break 'b5;
		} else {
			v28 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v28;
}

/// `wv_px_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a2460c34f1a4bb9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> bool {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v21: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v22: u32;
	let mut v24: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: bool;
	let mut v38: R<1>;
	let mut v55: bool;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v58: bool;
	let mut v61: bool;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v67: bool;
	let mut v65: bool;
	let mut v103: u32;
	let mut v68: bool;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: bool;
	let mut v46: R<1>;
	let mut v47: u32;
	let mut v72: bool;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v82: u32;
	let mut v85: bool;
	let mut v88: bool;
	let mut v91: bool;
	let mut v97: bool;
	let mut v95: bool;
	let mut v98: bool;
	'b4: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		if ((0u32 <= a3)) {
			(v18, v19, v20, v21) = (v3, 0u32, v15, v11);
			'l3: loop {
				'b9: {
					v22 = i8eceebd61bdc33d2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, v19);
					v24 = (((base_on(&v18, (a0.wrapping_add(488u64) as u64)) as u64)) as *const u32).read_unaligned();
					v29 = (((base_on(&v18, (a0.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v22)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v33 = (((base_on(&v18, (a0.wrapping_add(((v29.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v34 = any(&v18);
					if v34 {
						'b12: {
							v55 = (1u32 < v33);
							if v55 {
								'b15: {
									v58 = (v19 < a3);
									if v58 {
										v67 = v58;
										break 'b15;
									} else {
										v65 = if any(&v18) { ((1u32 < a4)) } else { v58 };
										v67 = v65;
										break 'b15;
									}
								}
								v68 = if any(&v18) { v67 } else { v55 };
								v61 = v68;
								break 'b12;
							} else {
								v61 = v55;
								break 'b12;
							}
						}
						if v61 {
							(v43, v44, v45, v46) = (v18, 1u32, v20, v21);
							'l20: loop {
								'b25: {
									v47 = if76b9a5a5321bbc6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v43, a0, a1, a2, v19, v44);
									if ((v47 == a5)) {
										v72 = if any(&v43) { false } else { v45 };
										v73 = orr_r(v46, v43);
										(v76, v77) = (v73, v72);
										break 'b25;
									} else {
										(v76, v77) = (v46, v45);
										break 'b25;
									}
								}
								v78 = bic_r(v43, v76);
								v79 = any(&v78);
								if v79 {
									v82 = if any(&v78) { v44.wrapping_add(1u32) } else { v44 };
									if v79 {
										'b34: {
											v85 = (v82 < v33);
											if v85 {
												'b35: {
													v88 = (v19 < a3);
													if v88 {
														v97 = v88;
														break 'b35;
													} else {
														v95 = if any(&v78) { ((v82 < a4)) } else { v88 };
														v97 = v95;
														break 'b35;
													}
												}
												v98 = if any(&v78) { v97 } else { v85 };
												v91 = v98;
												break 'b34;
											} else {
												v91 = v85;
												break 'b34;
											}
										}
										if v91 {
											(v43, v44, v45, v46) = (v78, v82, v77, v76);
											continue 'l20;
										} else {
											(v50, v51) = (v76, v77);
											break 'b9;
										}
									} else {
										(v50, v51) = (v76, v77);
										break 'b9;
									}
								} else {
									(v50, v51) = (v76, v77);
									break 'b9;
								}
							}
						} else {
							(v50, v51) = (v21, v20);
							break 'b9;
						}
					} else {
						(v50, v51) = (v21, v20);
						break 'b9;
					}
				}
				v52 = bic_r(v18, v50);
				v53 = any(&v52);
				if v53 {
					v103 = if any(&v52) { v19.wrapping_add(1u32) } else { v19 };
					if v53 {
						if ((v103 <= a3)) {
							(v18, v19, v20, v21) = (v52, v103, v51, v50);
							continue 'l3;
						} else {
							(v36, v37) = (v50, v51);
							break 'b4;
						}
					} else {
						(v36, v37) = (v50, v51);
						break 'b4;
					}
				} else {
					(v36, v37) = (v50, v51);
					break 'b4;
				}
			}
		} else {
			(v36, v37) = (v11, v15);
			break 'b4;
		}
	}
	v38 = bic_r(v3, v36);
	return (if any(&v38) { true } else { v37 });
}

/// `wv_xfits`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a8a3a5134b3ef41(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v18: bool;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v32: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v18 = false;
	v20 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v24, v25, v26, v27) = (v2, splat(0u32 as u32), splat(if v18 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v28 = any(&v24);
			if v28 {
				v35 = add_r(a1, splat(8u32 as u32));
				v38 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v24, v35), 1);
				v40 = clt_r(v25, v38);
				v41 = and_r(v24, v40);
				v42 = any(&v41);
				if v42 {
					'b9: {
						v48 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v25))));
						v51 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v41, v48), 1);
						v53 = ceq_r(v51, splat(3u32 as u32));
						v54 = and_r(v41, v53);
						v55 = bic_r(v41, v53);
						v56 = any(&v54);
						if v56 {
							v59 = i72a8065c4e91a2e8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v54, a0, v22, a2, a3, a4, v25);
							v60 = add_r(v48, splat(4u32 as u32));
							v63 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v54, v60), 1);
							v66 = i72a8065c4e91a2e8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v54, a0, v22, a2, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v68 = ne64(v59, v66);
							v69 = and_r(v54, v68);
							v70 = bsl_r(v69, splat(if false { u32::MAX } else { 0 }), v26);
							v71 = orr_r(v27, v69);
							(v74, v75) = (v70, v71);
							break 'b9;
						} else {
							(v74, v75) = (v26, v27);
							break 'b9;
						}
					}
					'b14: {
						v76 = any(&v55);
						if v76 {
							'b15: {
								v78 = (words1(v25)[first(&v55) & 15] as u32);
								v79 = i560f9a3dc825db7b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v55, a0, a1, v78);
								v80 = v79;
								v81 = and_r(v55, v80);
								v82 = any(&v81);
								if v82 {
									v90 = i72a8065c4e91a2e8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v81, a0, v22, a2, a3, a4, v25);
									v91 = (words1(v25)[first(&v81) & 15] as u32);
									v92 = i61642d5264462bfa(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v81, a0, a1, v91);
									v94 = bsl_r(v81, ne64(v90, v92), v79);
									v97 = v94;
									break 'b15;
								} else {
									v97 = v79;
									break 'b15;
								}
							}
							v98 = v97;
							v99 = and_r(v55, v98);
							v100 = bsl_r(v99, splat(if false { u32::MAX } else { 0 }), v74);
							v101 = orr_r(v75, v99);
							(v85, v86) = (v101, v100);
							break 'b14;
						} else {
							(v85, v86) = (v75, v74);
							break 'b14;
						}
					}
					v87 = bic_r(v41, v85);
					v88 = any(&v87);
					if v88 {
						v104 = bsl_r(v87, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26, v27) = (v87, v104, v86, v85);
						continue 'l1;
					} else {
						(v30, v31) = (v85, v86);
						break 'b6;
					}
				} else {
					(v30, v31) = (v27, v26);
					break 'b6;
				}
			} else {
				(v30, v31) = (v27, v26);
				break 'b6;
			}
		}
		v32 = bic_r(v2, v30);
		return bsl_r(v32, splat(if true { u32::MAX } else { 0 }), v31);
	}
}

/// `phase_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2aa09717ff375111(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>, a5: u32, a6: u64) {
	let mut v3: R<1>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: u32;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v168: bool;
	let mut v203: u32;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v192: R<2>;
	let mut v193: R<1>;
	let mut v194: R<2>;
	let mut v195: u32;
	let mut v196: R<1>;
	let mut v200: R<1>;
	v3 = k;
	v29 = lda_u64(a1, v3);
	v31 = lda_u32(add64(a1, splat64(28u64 as u64)), v3);
	v32 = 4u32.wrapping_mul(a3);
	v36 = lda_u32(add64(v29, cat_w(add_r(v31, splat(v32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v37 = lda_u64(a1, v3);
	v39 = lda_u32(add64(a1, splat64(32u64 as u64)), v3);
	v43 = lda_u32(add64(v37, cat_w(add_r(v39, splat(v32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	(v45, v46, v47) = (0u32, v36, v43);
	'l1: loop {
		'b6: {
			v50 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v45) as u32), a4);
			v52 = clt_r(add_r(splat(v45 as u32), a4), splat(64u32 as u32));
			v53 = v52;
			v54 = and_r(v3, v53);
			v56 = lda_u32(add64(a0, splat64(212u64 as u64)), v54);
			v59 = and_r(v52, clt_r(v50, v56));
			v60 = and_r(v3, v59);
			v61 = bic_r(v3, v59);
			v62 = lda_u64(a1, v60);
			v64 = lda_u32(add64(a1, splat64(24u64 as u64)), v60);
			v65 = mul_r(splat(4u32 as u32), v50);
			v69 = lda_u32(add64(v62, cat_w(add_r(v64, v65), R([vdupq_n_u32(0); 1]))), v60);
			v70 = bsl_r(v61, splat((0i64 as i32) as u32), v69);
			v71 = fla((cx.fp as u64).wrapping_add(11520), 8);
			v73 = cne_r(v70, splat((0i64 as i32) as u32));
			v74 = bic_r(v3, v73);
			v75 = bsl_r(v74, splat(0u32 as u32), splat(1u32 as u32));
			v76 = fla((cx.fp as u64).wrapping_add(11776), 8);
			i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v75, a4, a5, a6);
			v78 = fla((cx.fp as u64).wrapping_add(17408), 8);
			cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(11776), &v3, 8);
			v81 = fla((cx.fp as u64).wrapping_add(12032), 8);
			v82 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v70.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
			v83 = v82;
			v84 = bic_r(v3, v83);
			v85 = bsl_r(v84, splat(0u32 as u32), splat(1u32 as u32));
			v86 = fla((cx.fp as u64).wrapping_add(12288), 8);
			i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v85, a4, a5, a6);
			cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(12288), &v3, 8);
			v90 = and_r(v3, v73);
			v91 = any(&v90);
			if v91 {
				'b7: {
					v93 = ld_u32(((cx.fp as u64).wrapping_add(11520)) as *const u8, iota(0), 8);
					v94 = add_r(v46, v93);
					v95 = ld_u32(((cx.fp as u64).wrapping_add(12032)) as *const u8, iota(0), 8);
					v96 = add_r(v47, v95);
					v97 = lda_u64(a1, v90);
					v98 = lda_u64(a1, v90);
					v100 = lda_u32(add64(a1, splat64(16u64 as u64)), v90);
					v102 = lda_u32(add64(a1, splat64(20u64 as u64)), v90);
					v104 = lda_u32(add64(v98, splat64(16u64 as u64)), v90);
					v106 = cne_r(v104, splat(0u32 as u32));
					v107 = bic_r(v90, v106);
					v112 = lda_u32(add64(v97, cat_w(add_r(bsl_r(v107, v100, v102), v65), R([vdupq_n_u32(0); 1]))), v90);
					v113 = lda_u64(a1, v90);
					v115 = lda_u32(add64(a1, splat64(36u64 as u64)), v90);
					v116 = mul_r(splat(4u32 as u32), v94);
					sta_u32(add64(v113, cat_w(add_r(v115, v116), R([vdupq_n_u32(0); 1]))), v90, v112);
					v121 = lda_u64(a1, v90);
					v123 = lda_u32(add64(a1, splat64(40u64 as u64)), v90);
					v126 = add64(v121, cat_w(add_r(v123, v116), R([vdupq_n_u32(0); 1])));
					v127 = bic_r(v90, v83);
					sta_u32(v126, v90, bsl_r(v127, splat(4294967295u32 as u32), splat(1u32 as u32)));
					v130 = lda_u64(a1, v90);
					v132 = lda_u32(add64(a1, splat64(48u64 as u64)), v90);
					sta_u32(add64(v130, cat_w(add_r(v132, v116), R([vdupq_n_u32(0); 1]))), v90, v96);
					v137 = and_r(v90, v83);
					v138 = add64(a0, splat64(184u64 as u64));
					v139 = lda_u64(v138, v137);
					v141 = lda_u32(add64(v139, splat64(12u64 as u64)), v137);
					v144 = and_r(v82, cne_r(v141, splat(0u32 as u32)));
					v145 = and_r(v90, v144);
					v146 = bic_r(v90, v144);
					v147 = any(&v145);
					if v147 {
						v158 = lda_u64(a1, v145);
						v160 = lda_u32(add64(a1, splat64(60u64 as u64)), v145);
						sta_u32(add64(v158, cat_w(add_r(v160, mul_r(splat(4u32 as u32), v96)), R([vdupq_n_u32(0); 1]))), v145, v112);
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v168 = any(&v146);
				if v168 {
					v170 = and_r(v146, v83);
					v171 = any(&v170);
					if v171 {
						v174 = lda_u64(v138, v170);
						v176 = lda_u32(add64(v174, splat64(0u64 as u64)), v170);
						(v179, v180) = (v170, splat(0u32 as u32));
						'l18: loop {
							v181 = any(&v179);
							if v181 {
								v184 = clt_r(v180, v176);
								v185 = and_r(v179, v184);
								v186 = any(&v185);
								if v186 {
									v190 = lda_u64(add64(a2, splat64(336u64 as u64)), v185);
									v191 = lo::<1, 2>(v190);
									v192 = ie45d37acdc738cf3(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v185, a0, v112, v180);
									v193 = add_r(v191, splat(40u32 as u32));
									v194 = v192;
									v195 = (words1(v180)[first(&v185) & 15] as u32);
									v196 = i6bad62e78096314f(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v185, a2, v193, v96, v195, v194);
									if v186 {
										v200 = bsl_r(v185, add_r(v180, splat(1u32 as u32)), v180);
										(v179, v180) = (v185, v200);
										continue 'l18;
									} else {
										break 'b6;
									}
								} else {
									break 'b6;
								}
							} else {
								break 'b6;
							}
						}
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v150 = fla((cx.fp as u64).wrapping_add(11524), 8);
		v151 = ld_u32(((cx.fp as u64).wrapping_add(11524)) as *const u8, iota(0), 8);
		v152 = add_r(v46, v151);
		v153 = fla((cx.fp as u64).wrapping_add(12036), 8);
		v154 = ld_u32(((cx.fp as u64).wrapping_add(12036)) as *const u8, iota(0), 8);
		v155 = add_r(v47, v154);
		v156 = any(&v3);
		if v156 {
			v203 = v45.wrapping_add(a5);
			if v156 {
				if ((v203 < 64u32)) {
					(v45, v46, v47) = (v203, v152, v155);
					continue 'l1;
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

/// `merge_sketch_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ab5ec573df63f77(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v118: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(56832);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 15] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v122 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v52, v66, v69, false);
			v124 = fla((cx.fp as u64).wrapping_add(59904), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(59904), &v7, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v7, 216);
			v127 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v128 = v66.wrapping_add(4u64);
			v129 = (((v128 as u64)) as *const u32).read_unaligned();
			v130 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v52, v129);
			v131 = fla((cx.fp as u64).wrapping_add(21204), 216);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(21204)) as *const u8, iota(0), 216);
			v133 = fla((cx.fp as u64).wrapping_add(36864), 64);
			i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v130, v132);
			v135 = fla((cx.fp as u64).wrapping_add(43008), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(43008), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v7, 64);
			v138 = (((v128 as u64)) as *const u32).read_unaligned();
			v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v52, v138);
			v141 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v52, v141);
			ia2a03c18f61ce383(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v121, v139, v142, v78, a30, a31, a27, a28, v77);
			return ;
		}
	}
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2afd26f02d2233f5(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v40: u32;
	let mut v44: u64;
	let mut v46: i32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v68: u32;
	let mut v56: bool;
	let mut v70: u32;
	let mut v74: u64;
	let mut v78: u32;
	let mut v80: i32;
	let mut v84: u8;
	let mut v86: u32;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v92: u32;
	let mut v93: bool;
	'b4: {
		v3 = k;
		v16 = (a4 as u32);
		v20 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v20 != 0u64)) as i32)) != (0i64 as i32))) {
			v36 = a1;
			'l3: loop {
				'b9: {
					v40 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v36.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
					v46 = (((a2 < v40)) as i32);
					if ((((((((v46 & ((((v44 != 0u64)) as i32)))) as u8)) as i32)) != (0i64 as i32))) {
						'b10: {
							v61 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v61 & 64u32)) != 0u32)) {
								v68 = v16;
								break 'b10;
							} else {
								v68 = v36;
								break 'b10;
							}
						}
						'b15: {
							v70 = v68.wrapping_add(((v44 as u32)));
							v74 = (((a0.wrapping_add(((v36.wrapping_add(152u32) as u64))) as u64)) as *const u64).read_unaligned();
							v78 = (((a0.wrapping_add(((v36.wrapping_add(160u32) as u64))) as u64)) as *const u32).read_unaligned();
							v80 = (((v74 != 0u64)) as i32);
							v84 = (((v80 & ((((a2 < v78)) as i32)))) as u8);
							v86 = v36.wrapping_add(((v74 as u32)));
							if ((((v84 as i32)) != (0i64 as i32))) {
								v92 = v86;
								break 'b15;
							} else {
								v92 = v70;
								break 'b15;
							}
						}
						v93 = any(&v3);
						if v93 {
							v36 = v92;
							continue 'l3;
						} else {
							(v54, v55) = (0u32, 0u32);
							break 'b9;
						}
					} else {
						(v54, v55) = (v40, v36);
						break 'b9;
					}
				}
				v56 = any(&v3);
				if v56 {
					v97 = a2.wrapping_sub(v54);
					v99 = i3cffad12d55ac8ff(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, splat64(a0 as u64), splat(v55.wrapping_add(40u32) as u32), splat(v97 as u32), a3);
					v34 = v99;
					break 'b4;
				} else {
					v34 = splat64(0u64 as u64);
					break 'b4;
				}
			}
		} else {
			v29 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = a2.wrapping_sub(v29);
			v32 = if660d455a14b3d60(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, splat(a1.wrapping_add(40u32) as u32), splat(v30 as u32), a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `clif_f16_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b02bf38f41aa7a1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	v3 = k;
	v8 = i3ba11a64ffacdec3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, a3);
	(v10, v11) = (v3, v8);
	'l1: loop {
		'b6: {
			v12 = any(&v10);
			if v12 {
				v19 = ne64(and_r(v11, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v25 = i3ba11a64ffacdec3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v20, a0, a1, a2, (lo::<1, 2>(v11)));
					v26 = bsl_w(v20, v25, v11);
					(v10, v11) = (v20, v26);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		return (lo::<1, 2>(v11));
	}
}

/// `merge_sketch_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b2fa7af124e0b95(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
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
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v3 = k;
		v9 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v10 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, a1, a2, false);
		v12 = fla((cx.fp as u64).wrapping_add(46080), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(46080), &v3, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v3, 216);
		v15 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v17);
		v19 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v20 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v21 = fla((cx.fp as u64).wrapping_add(23296), 64);
		i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, v18, v20);
		v23 = fla((cx.fp as u64).wrapping_add(29184), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(29184), &v3, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v3, 64);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v27 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v26);
		v28 = fla((cx.fp as u64).wrapping_add(26112), 64);
		cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(21248), &v3, 64);
		v30 = ld_u64(((cx.fp as u64).wrapping_add(26112)) as *const u8, iota(0), 64);
		v32 = lda_u32(add64(v30, splat64(8u64 as u64)), v3);
		v34 = cne_r(v32, splat(0u32 as u32));
		v35 = bic_r(v3, v34);
		v36 = any(&v35);
		if v36 {
			v38 = fla((cx.fp as u64).wrapping_add(26112), 216);
			cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(7424), &v35, 216);
			v40 = fla((cx.fp as u64).wrapping_add(26296), 216);
			v41 = ld_u64(((cx.fp as u64).wrapping_add(26296)) as *const u8, iota(0), 216);
			v43 = lda_u32(add64(v41, splat64(0u64 as u64)), v35);
			v44 = bsl_r(v35, v43, splat(0u32 as u32));
			v47 = v44;
			break 'b3;
		} else {
			v47 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v47;
}

/// `consolidate_encsum_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b30994af6629ac9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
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
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	v3 = k;
	v10 = fla((cx.fp as u64).wrapping_add(7424), 216);
	v11 = fla((cx.fp as u64).wrapping_add(14336), 216);
	i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
	v13 = fla((cx.fp as u64).wrapping_add(52736), 216);
	cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(52736), &v3, 216);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v3, 216);
	v16 = fla((cx.fp as u64).wrapping_add(21248), 64);
	v17 = a1.wrapping_add(4u64);
	v18 = (((v17 as u64)) as *const u32).read_unaligned();
	v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v18);
	v20 = fla((cx.fp as u64).wrapping_add(7636), 216);
	v21 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
	v22 = fla((cx.fp as u64).wrapping_add(23296), 64);
	i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v19, v21);
	v24 = fla((cx.fp as u64).wrapping_add(35840), 64);
	cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35840), &v3, 64);
	cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v3, 64);
	v27 = (((v17 as u64)) as *const u32).read_unaligned();
	v28 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v27);
	v29 = fla((cx.fp as u64).wrapping_add(25600), 104);
	v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v32 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v31);
	v33 = fla((cx.fp as u64).wrapping_add(32768), 64);
	cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v3, 64);
	v35 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
	v37 = lda_u32(add64(v35, splat64(4u64 as u64)), v3);
	v38 = fla((cx.fp as u64).wrapping_add(28928), 104);
	i95e8986639c9f3f2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v32 as u64), v10, v37);
	v40 = fla((cx.fp as u64).wrapping_add(58880), 104);
	cpyb((cx.fp as u64).wrapping_add(28928), (cx.fp as u64).wrapping_add(58880), &v3, 104);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(28928), &v3, 104);
	cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v3, 64);
	v44 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
	v46 = lda_u32(add64(v44, splat64(8u64 as u64)), v3);
	v48 = cne_r(v46, splat(0u32 as u32));
	v49 = bic_r(v3, v48);
	v50 = fla((cx.fp as u64).wrapping_add(25700), 104);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(25700)) as *const u8, iota(0), 104);
	v52 = fla((cx.fp as u64).wrapping_add(25696), 104);
	v53 = ld_u32(((cx.fp as u64).wrapping_add(25696)) as *const u8, iota(0), 104);
	return bsl_r(v49, mul_r(mul_r(v51, v53), splat(6u32 as u32)), splat(0u32 as u32));
}

/// `rel_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b8b5ca8e39c3831(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: u64;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: bool;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v16: u32;
	'b3: {
		v2 = k;
		v4 = (l64(a0)[first(&v2) & 15] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v2, v6);
		v8 = any(&v7);
		if v8 {
			v11 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v13 = lda_u32(add64(a0, splat64(40u64 as u64)), v2);
			v14 = add_r(v11, v13);
			v18 = v14;
			break 'b3;
		} else {
			v16 = ia474086ddcad27ba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v4);
			v18 = splat(v16 as u32);
			break 'b3;
		}
	}
	return v18;
}

/// `sk_remove_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b8eaa771e8827c3(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<1>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: bool;
	let mut v41: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			'b6: {
				v16 = id5e732c64a8b9c4a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a3, a4.wrapping_add(40u32), v14, 1u32);
				v18 = (((v16 as i64)) as u32);
				v19 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, splat(a2 as u32), splat(v18 as u32));
				v20 = fla((cx.fp as u64).wrapping_add(14592), 80);
				v21 = (l64(a1)[first(&v1) & 15] as u64);
				v23 = eq64(a1, splat64(v21 as u64));
				v24 = bic_r(v1, v23);
				v25 = any(&v24);
				if v25 {
					i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, v19);
					v30 = fla((cx.fp as u64).wrapping_add(26624), 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v1, 80);
					break 'b6;
				} else {
					ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v21, v19);
					v34 = fla((cx.fp as u64).wrapping_add(26624), 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v1, 80);
					break 'b6;
				}
			}
			v37 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v20, splat(v18 as u32), splat(a5 as u32));
			i254721426127bb38(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v37, 1u64);
			v39 = any(&v1);
			if v39 {
				v41 = v14.wrapping_add(1u32);
				if v39 {
					if ((v41 < a7)) {
						v14 = v41;
						continue 'l3;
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
}

/// `merge_xpasses_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bd1609cb220870f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v112 = (l64(v82)[first(&v109) & 15] as u64);
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v112, a3, 0u32);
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
									v128 = (l64(v124)[first(&v118) & 15] as u64);
									v129 = (l64(v127)[first(&v118) & 15] as u64);
									v130 = (l64(v82)[first(&v118) & 15] as u64);
									v131 = (l64(v83)[first(&v118) & 15] as u64);
									v132 = id651ad5ad5547025(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v51, v128, v129, a3, v130, v131);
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
										v154 = (l64(v124)[first(&v137) & 15] as u64);
										v155 = (l64(v127)[first(&v137) & 15] as u64);
										v156 = (l64(v82)[first(&v137) & 15] as u64);
										v157 = (l64(v83)[first(&v137) & 15] as u64);
										v158 = i5ffedfe430189248(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v51, v154, v155, a3, v156, v157);
										v161 = v158;
										break 'b27;
									} else {
										v161 = splat(v43 as u32);
										break 'b27;
									}
								}
								v163 = (words1(bsl_r(v134, splat(0u32 as u32), v161))[first(&v118) & 15] as u32);
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v130, a3, v163);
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
				i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}

