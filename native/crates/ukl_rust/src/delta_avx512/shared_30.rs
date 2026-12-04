//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `change_rows_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b4451eb5bfd08ea(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v112: u32;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u32;
	let mut v125: u32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v144: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(16u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v112 = (((v69.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				if ((((v112.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v119 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v120 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v52, v119);
					v122 = (((v120.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v123 = 320u32.wrapping_add(v122);
					v125 = (((v120.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v127 = v123.wrapping_sub(v125).checked_div(4u32).unwrap_or(0);
					v130 = v127;
					break 'b13;
				} else {
					v130 = 0u32;
					break 'b13;
				}
			}
			v132 = clt_r(v80, splat(v130 as u32));
			v133 = and_r(v99, v132);
			v134 = any(&v133);
			if v134 {
				v136 = v66.wrapping_add(4u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v52, v137);
				v139 = (((v136 as u64)) as *const u32).read_unaligned();
				v140 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v52, v139);
				v142 = (((v140.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v144 = add_r(splat(v142 as u32), mul_r(splat(4u32 as u32), v80));
				{ let i = words1(v144); stj_u32(v133, splat(0u32 as u32), |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `one_chunk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b5a4faf4d8cc5f2(cx: Cx, k: R<1>, a0: u32) -> u32 {
	let mut v0: R<1>;
	let mut v6: bool;
	let mut v18: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v10: bool;
	let mut v13: u32;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v6 = (a0 > 1u32);
		if v6 {
			v18 = a0;
			break 'b3;
		} else {
			v18 = 1u32;
			break 'b3;
		}
	}
	'b7: {
		if ((1u32 < v18)) {
			v8 = 0u32;
			'l6: loop {
				v9 = v8.wrapping_add(1u32);
				v10 = any(&v0);
				if v10 {
					'b15: {
						v23 = 1u32.wrapping_shl(v9 as u32);
						if v6 {
							v28 = a0;
							break 'b15;
						} else {
							v28 = 1u32;
							break 'b15;
						}
					}
					if ((v23 < v28)) {
						v8 = v9;
						continue 'l6;
					} else {
						v12 = v9;
						break 'b7;
					}
				} else {
					v12 = v9;
					break 'b7;
				}
			}
		} else {
			v12 = 0u32;
			break 'b7;
		}
	}
	'b14: {
		v13 = v12.wrapping_add(2u32);
		if ((v13 > 4u32)) {
			v35 = v13;
			break 'b14;
		} else {
			v35 = 4u32;
			break 'b14;
		}
	}
	return v35;
}

/// `named_blocks_named_blocks`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b62696b7aa89c25(cx: Cx) {
	let mut v9: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v53: i64;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v98: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v102: u32;
	let mut v106: u64;
	let mut v109: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: u64;
	let mut v128: u32;
	let mut v129: bool;
	let mut v143: R<1>;
	let mut v140: u32;
	let mut v141: bool;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: bool;
	let mut v144: bool;
	let mut v152: R<1>;
	let mut v148: u32;
	let mut v150: R<1>;
	let mut v164: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v175: u32;
	let mut v160: u32;
	let mut v154: i32;
	let mut v156: R<1>;
	let mut v178: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: u32;
	let mut v189: u32;
	let mut v202: u32;
	let mut v203: u32;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v684: u32;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v688: u32;
	let mut v692: u32;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: u32;
	let mut v235: bool;
	let mut v689: u32;
	let mut v698: u32;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v242: u32;
	let mut v245: R<2>;
	let mut v302: R<1>;
	let mut v303: u32;
	let mut v304: R<1>;
	let mut v702: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: u32;
	let mut v704: u32;
	let mut v801: u32;
	let mut v802: R<2>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: u32;
	let mut v249: R<1>;
	let mut v250: u32;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v267: u32;
	let mut v272: R<1>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v279: u32;
	let mut v281: R<2>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v708: u32;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v810: bool;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v300: R<1>;
	let mut v330: R<2>;
	let mut v331: R<1>;
	let mut v711: R<2>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v716: u32;
	let mut v812: R<2>;
	let mut v815: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v821: R<1>;
	let mut v824: R<2>;
	let mut v826: R<2>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v837: R<1>;
	let mut v840: R<2>;
	let mut v843: R<1>;
	let mut v844: R<2>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: u32;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v438: R<1>;
	let mut v439: u32;
	let mut v442: R<2>;
	let mut v492: R<1>;
	let mut v493: u32;
	let mut v494: R<1>;
	let mut v723: bool;
	let mut v855: R<2>;
	let mut v860: R<1>;
	let mut v861: u32;
	let mut v862: R<1>;
	let mut v858: R<2>;
	let mut v901: R<1>;
	let mut v902: u32;
	let mut v903: R<1>;
	let mut v1044: u64;
	let mut v1049: u64;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v495: R<2>;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v504: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: u32;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v356: R<1>;
	let mut v357: u32;
	let mut v358: R<1>;
	let mut v731: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: bool;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v869: R<1>;
	let mut v871: R<1>;
	let mut v873: R<1>;
	let mut v874: u32;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v910: R<1>;
	let mut v912: R<1>;
	let mut v914: R<1>;
	let mut v915: u32;
	let mut v446: R<1>;
	let mut v447: u32;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v463: R<1>;
	let mut v464: u32;
	let mut v469: R<1>;
	let mut v471: R<2>;
	let mut v474: R<2>;
	let mut v475: R<1>;
	let mut v476: u32;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v359: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v371: u32;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: bool;
	let mut v728: u32;
	let mut v878: R<1>;
	let mut v880: R<2>;
	let mut v883: R<2>;
	let mut v884: R<1>;
	let mut v885: u32;
	let mut v887: R<2>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v921: R<1>;
	let mut v922: bool;
	let mut v488: R<2>;
	let mut v623: u32;
	let mut v624: R<1>;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v375: R<2>;
	let mut v376: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v383: R<2>;
	let mut v384: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v415: u32;
	let mut v390: R<2>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v399: R<2>;
	let mut v403: u32;
	let mut v748: R<1>;
	let mut v755: R<1>;
	let mut v753: R<1>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v899: bool;
	let mut v926: R<2>;
	let mut v927: R<1>;
	let mut v1059: u32;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v406: u32;
	let mut v407: u32;
	let mut v1028: R<1>;
	let mut v1031: R<1>;
	let mut v1063: u32;
	let mut v1067: u32;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v637: u64;
	let mut v639: R<1>;
	let mut v640: R<2>;
	let mut v642: R<1>;
	let mut v648: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v534: R<1>;
	let mut v536: R<1>;
	let mut v545: R<1>;
	let mut v546: u32;
	let mut v547: R<1>;
	let mut v410: u64;
	let mut v411: u32;
	let mut v413: u32;
	let mut v761: R<1>;
	let mut v766: R<1>;
	let mut v764: R<1>;
	let mut v1037: R<2>;
	let mut v1038: R<1>;
	let mut v1039: u32;
	let mut v1040: u32;
	let mut v1042: u32;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v940: R<1>;
	let mut v942: R<1>;
	let mut v952: R<1>;
	let mut v953: u32;
	let mut v954: R<1>;
	let mut v1064: u32;
	let mut v1073: u32;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v649: u32;
	let mut v548: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v559: R<1>;
	let mut v560: u32;
	let mut v426: u32;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: bool;
	let mut v955: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v960: R<1>;
	let mut v962: R<1>;
	let mut v964: R<1>;
	let mut v965: u32;
	let mut v1077: bool;
	let mut v653: bool;
	let mut v564: R<2>;
	let mut v565: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v572: R<2>;
	let mut v573: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v604: u32;
	let mut v579: R<2>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v588: R<2>;
	let mut v592: u32;
	let mut v774: R<1>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v779: R<1>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: bool;
	let mut v969: R<2>;
	let mut v970: R<1>;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v977: R<2>;
	let mut v978: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v1009: u32;
	let mut v984: R<2>;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v993: R<2>;
	let mut v997: u32;
	let mut v1079: u32;
	let mut v1176: u32;
	let mut v1177: R<2>;
	let mut v1178: R<1>;
	let mut v1179: R<1>;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1182: R<1>;
	let mut v1183: u32;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: u64;
	let mut v658: u32;
	let mut v659: R<2>;
	let mut v661: R<1>;
	let mut v542: R<2>;
	let mut v595: u32;
	let mut v596: u32;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v1000: u32;
	let mut v1001: u32;
	let mut v1083: u32;
	let mut v1084: R<1>;
	let mut v1085: R<1>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1185: bool;
	let mut v667: R<2>;
	let mut v668: R<1>;
	let mut v669: u32;
	let mut v670: u32;
	let mut v671: R<2>;
	let mut v672: R<1>;
	let mut v673: u32;
	let mut v674: u32;
	let mut v675: u32;
	let mut v599: u64;
	let mut v600: u32;
	let mut v602: u32;
	let mut v794: R<1>;
	let mut v1004: u64;
	let mut v1005: u32;
	let mut v1007: u32;
	let mut v1086: R<2>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1091: u32;
	let mut v1187: R<2>;
	let mut v1190: R<1>;
	let mut v1192: R<1>;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v1196: R<1>;
	let mut v1199: R<2>;
	let mut v1201: R<2>;
	let mut v1202: R<1>;
	let mut v1203: R<1>;
	let mut v1204: R<1>;
	let mut v1205: R<1>;
	let mut v1206: R<1>;
	let mut v1207: R<1>;
	let mut v1208: R<1>;
	let mut v1209: R<1>;
	let mut v1212: R<1>;
	let mut v1215: R<2>;
	let mut v1218: R<1>;
	let mut v1219: R<2>;
	let mut v1220: R<1>;
	let mut v1221: R<1>;
	let mut v1223: R<1>;
	let mut v1224: R<1>;
	let mut v1225: R<1>;
	let mut v1226: u32;
	let mut v615: u32;
	let mut v1020: u32;
	let mut v1098: bool;
	let mut v1230: R<2>;
	let mut v1235: R<1>;
	let mut v1236: u32;
	let mut v1237: R<1>;
	let mut v1233: R<2>;
	let mut v1276: R<1>;
	let mut v1277: u32;
	let mut v1278: R<1>;
	let mut v1419: u64;
	let mut v1424: u64;
	let mut v1106: R<1>;
	let mut v1109: R<1>;
	let mut v1110: R<1>;
	let mut v1111: bool;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1238: R<1>;
	let mut v1239: R<1>;
	let mut v1241: R<1>;
	let mut v1242: R<1>;
	let mut v1244: R<1>;
	let mut v1246: R<1>;
	let mut v1248: R<1>;
	let mut v1249: u32;
	let mut v1279: R<1>;
	let mut v1280: R<1>;
	let mut v1282: R<1>;
	let mut v1283: R<1>;
	let mut v1285: R<1>;
	let mut v1287: R<1>;
	let mut v1289: R<1>;
	let mut v1290: u32;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1118: bool;
	let mut v1103: u32;
	let mut v1253: R<1>;
	let mut v1255: R<2>;
	let mut v1258: R<2>;
	let mut v1259: R<1>;
	let mut v1260: u32;
	let mut v1262: R<2>;
	let mut v1265: R<1>;
	let mut v1266: R<1>;
	let mut v1267: R<1>;
	let mut v1268: R<1>;
	let mut v1296: R<1>;
	let mut v1297: bool;
	let mut v1123: R<1>;
	let mut v1130: R<1>;
	let mut v1128: R<1>;
	let mut v1269: R<2>;
	let mut v1270: R<2>;
	let mut v1274: bool;
	let mut v1301: R<2>;
	let mut v1302: R<1>;
	let mut v1403: R<1>;
	let mut v1406: R<1>;
	let mut v1136: R<1>;
	let mut v1141: R<1>;
	let mut v1139: R<1>;
	let mut v1412: R<2>;
	let mut v1413: R<1>;
	let mut v1414: u32;
	let mut v1415: u32;
	let mut v1417: u32;
	let mut v1310: R<1>;
	let mut v1311: R<1>;
	let mut v1315: R<1>;
	let mut v1317: R<1>;
	let mut v1327: R<1>;
	let mut v1328: u32;
	let mut v1329: R<1>;
	let mut v1143: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1146: bool;
	let mut v1330: R<1>;
	let mut v1332: R<1>;
	let mut v1333: R<1>;
	let mut v1335: R<1>;
	let mut v1337: R<1>;
	let mut v1339: R<1>;
	let mut v1340: u32;
	let mut v1149: R<1>;
	let mut v1151: R<2>;
	let mut v1152: R<2>;
	let mut v1154: R<1>;
	let mut v1156: R<2>;
	let mut v1157: R<2>;
	let mut v1159: R<1>;
	let mut v1160: R<1>;
	let mut v1161: bool;
	let mut v1344: R<2>;
	let mut v1345: R<1>;
	let mut v1347: R<1>;
	let mut v1348: R<1>;
	let mut v1352: R<2>;
	let mut v1353: R<1>;
	let mut v1320: R<1>;
	let mut v1321: R<1>;
	let mut v1384: u32;
	let mut v1359: R<2>;
	let mut v1363: R<1>;
	let mut v1364: R<1>;
	let mut v1368: R<2>;
	let mut v1372: u32;
	let mut v1323: R<2>;
	let mut v1324: R<2>;
	let mut v1375: u32;
	let mut v1376: u32;
	let mut v1169: R<1>;
	let mut v1379: u64;
	let mut v1380: u32;
	let mut v1382: u32;
	let mut v1395: u32;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 1]);
		v10 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as u64);
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v43 = 0u32;
		v53 = 0i64;
		v55 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v61 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v65 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v61 >= v65)) {
				return;
			} else {
				v70 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v75 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v70 >= v75)) {
					return;
				} else {
					v79 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v84 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v79 >= v84)) {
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
	v89 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v90 = iota(cx.lid0);
	v91 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v92 = (cx.fp as u64 + 16896);
	v93 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v95 = (cx.fp as u64 + 53248);
	{ let f = [(v95 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v93 as u64) as *mut u8, 176); }
	{ let f = [(v93 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v92 as u64) as *mut u8, 176); }
	v98 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v15, v13, v89);
	if ((v98 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v102 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v15, v13, v98);
			v106 = v11.wrapping_add((((v98.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v109 = v12.wrapping_add(((v98.wrapping_mul(v57) as u64)));
			v115 = ((v98.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v116 = v14.wrapping_add(v115);
			v117 = v15.wrapping_add(v115);
			v118 = v89.wrapping_sub(v102);
			v120 = ceq_r(v90, splat(0u32 as u32));
			v121 = any(&v120);
			if v121 {
				'b17: {
					v123 = v42.wrapping_add(0u64);
					v128 = (((v116.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v129 = (v118 >= v128);
					if v129 {
						v143 = splat(if v129 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v140 = (((v117.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v141 = (v140 != 0u32);
							if v141 {
								v152 = splat(if v141 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v148 = (((v117.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v150 = bsl_r(v120, splat(if ((v148 != 0u32)) { u32::MAX } else { 0 }), splat(if v141 { u32::MAX } else { 0 }));
								v152 = v150;
								break 'b24;
							}
						}
						v154 = (words1(and_r(v152, splat(1)))[first(&v120)] as i32);
						v156 = bsl_r(v120, splat(if ((v154 != 0)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v143 = v156;
						break 'b17;
					}
				}
				'b27: {
					v144 = (words1(v143)[first(&v120)] != 0);
					if v144 {
						v160 = 1u32;
						break 'b27;
					} else {
						v160 = 0u32;
						break 'b27;
					}
				}
				(((v123 as u64)) as *mut u32).write_unaligned(v160);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v133 = v42.wrapping_add(0u64);
		v134 = (((v133 as u64)) as *const u32).read_unaligned();
		v135 = (v134 != 0u32);
		if v135 {
			return;
		} else {
			'b29: {
				v164 = (cx.fp as u64 + 29184);
				{ let f = [(v109 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v164 as u64) as *mut u8, 40); }
				v167 = (((v106.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v168 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v92, v167);
				v170 = (((v106.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v171 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v92, v170);
				v172 = (((v164 as u64)) as *const u64).read_unaligned();
				v173 = (v172 as u32);
				v174 = i28e2c4d81e039a52(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v92, v173);
				v175 = (words1(v174)[first(&v9)] as u32);
				if ((0u32 < v175)) {
					(v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (0u32, splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), 0u32, 0u32);
					'l28: loop {
						'b34: {
							v190 = add_r(splat(v178 as u32), v90);
							v191 = fla(cx.fp as u64 + 32512, 12);
							zro(at((cx.fp as u64 + 32512), iota(0), 12), &v9, 12);
							{ let i = words1(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 32512)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v194 = fla(cx.fp as u64 + 32516, 12);
							{ let i = words1(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 32516)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v196 = fla(cx.fp as u64 + 32520, 12);
							{ let i = words1(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 32520)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v198 = clt_r(v190, v174);
							v199 = v198;
							v200 = any(&v199);
							if v200 {
								v208 = ic82c1ff10a3192a4(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v199, v92, v173, v190);
								v209 = bsl_r(v199, v208, v198);
								v212 = v209;
								break 'b34;
							} else {
								v212 = v198;
								break 'b34;
							}
						}
						'b40: {
							v213 = v212;
							v214 = any(&v213);
							if v214 {
								v216 = i987582d1a4dca420(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v213, splat64(v92 as u64), splat64(v164 as u64), v190, v191);
								v217 = bsl_r(v213, v216, splat(0u32 as u32));
								v220 = v217;
								break 'b40;
							} else {
								v220 = splat(0u32 as u32);
								break 'b40;
							}
						}
						'b62: {
							v221 = and_r(v220, splat(1u32 as u32));
							v224 = add_r(v221, and_r(R(core::array::from_fn(|r| vshlq_u32(v220.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
							v227 = add_r(v224, and_r(R(core::array::from_fn(|r| vshlq_u32(v220.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
							v230 = and_r(v212, cne_r(and_r(v220, splat(3u32 as u32)), splat(3u32 as u32)));
							v231 = fla(cx.fp as u64 + 34048, 8);
							v232 = and_r(v90, splat(15));
							v233 = R(core::array::from_fn(|r| vshlq_u32(v90.0[r], vdupq_n_s32(-4))));
							v234 = v91.checked_div(16u32).unwrap_or(0);
							v235 = (v234 <= 1u32);
							if v235 {
								'b54: {
									v237 = fla(cx.fp as u64 + 38400, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
									v239 = fla(cx.fp as u64 + 43008, 4);
									{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
									v241 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
									v242 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
									if ((v242 < 16u32)) {
										(v247, v248) = (v227, v179);
										'l53: loop {
											v249 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v250 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											v251 = { let v = words1(v247); let l = words1(splat(v250 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v252 = iota(cx.lid0 % 32);
											v254 = cge_r(v252, splat(v250 as u32));
											v255 = bic_r(v9, v254);
											v257 = bsl_r(v255, v247, bsl_r(v254, v251, v248));
											v258 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v260 = cge_r(v232, v258);
											v262 = bsl_r(v260, add_r(v247, v257), v247);
											v263 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v263.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
											v266 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v267 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											if ((v267 < 16u32)) {
												(v247, v248) = (v262, v257);
												continue 'l53;
											} else {
												(v270, v271) = (v262, v257);
												break 'b54;
											}
										}
									} else {
										(v270, v271) = (v227, v179);
										break 'b54;
									}
								}
								v272 = { let v = words1(v270); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v272; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
								v274 = fla(cx.fp as u64 + 38144, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v270, v227), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v277 = fla(cx.fp as u64 + 38148, 8);
								v278 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v279 = (((cx.fp as u64 + 38400).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v279 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v281 = fla(cx.fp as u64 + 39424, 8);
								cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 38144), iota(0), 8), &v9, 8);
								(v288, v289, v290, v291) = (v271, v180, v181, v182);
								break 'b62;
							} else {
								v245 = fla(cx.fp as u64 + 38400, 4);
								(v302, v303, v304) = (v227, 1u32, v180);
								'l50: loop {
									v305 = fla(cx.fp as u64 + 43008, 4);
									v306 = { let v = words1(v302); let l = words1(splat(v303 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									{ let v: R<1> = v306; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
									v308 = iota(cx.lid0 % 32);
									v310 = cge_r(v308, splat(v303 as u32));
									v311 = bic_r(v9, v310);
									v312 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
									v314 = bsl_r(v311, v302, bsl_r(v310, v312, v304));
									v316 = cge_r(v232, splat(v303 as u32));
									v318 = bsl_r(v316, add_r(v302, v314), v302);
									v319 = v303.wrapping_shl(1u32 as u32);
									if ((v319 < 16u32)) {
										(v302, v303, v304) = (v318, v319, v314);
										continue 'l50;
									} else {
										'b71: {
											{ let v: R<1> = v318; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
											v325 = ceq_r(v232, splat(15u32 as u32));
											v326 = any(&v325);
											if v326 {
												v330 = add64(splat64(v42 as u64), mul64(cat_w(v233, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v331 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												{ let i = words1(v233); stj_u32(v325, v331, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b71;
											} else {
												break 'b71;
											}
										}
										'b123: {
											if ((v234 <= 16u32)) {
												v339 = clt_r(v232, splat(v234 as u32));
												v340 = bic_r(v9, v339);
												v344 = ld_u32(base_on(&v339, 0u64.wrapping_add((v42 as u64))), ix_on(v339, v232), 4);
												v346 = bsl_r(v340, splat(0u32 as u32), bsl_r(v339, v344, v181));
												(v356, v357, v358) = (v346, 1u32, v182);
												'l91: loop {
													v359 = { let v = words1(v356); let l = words1(splat(v357 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v359; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
													v362 = cge_r(v308, splat(v357 as u32));
													v363 = bic_r(v9, v362);
													v364 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
													v366 = bsl_r(v363, v356, bsl_r(v362, v364, v358));
													v368 = cge_r(v232, splat(v357 as u32));
													v370 = bsl_r(v368, add_r(v356, v366), v356);
													v371 = v357.wrapping_shl(1u32 as u32);
													if ((v371 < 16u32)) {
														(v356, v357, v358) = (v370, v371, v366);
														continue 'l91;
													} else {
														v375 = fla(cx.fp as u64 + 38144, 8);
														v376 = sub_r(v370, v346);
														v378 = { let v = words1(v376); let l = words1(and_r(v233, splat(15u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v379 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v378, v379), v227), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v383 = fla(cx.fp as u64 + 38148, 8);
														v384 = { let v = words1(v370); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v384, |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v349, v350) = (v346, v366);
														break 'b123;
													}
												}
											} else {
												'b112: {
													if v121 {
														'b126: {
															if v121 {
																if ((0u32 < v234)) {
																	(v406, v407) = (0u32, 0u32);
																	'l137: loop {
																		v410 = v42.wrapping_add((((v406 as u64)).wrapping_mul(4u64)));
																		v411 = (((v410 as u64)) as *const u32).read_unaligned();
																		(((v410 as u64)) as *mut u32).write_unaligned(v407);
																		v413 = v407.wrapping_add(v411);
																		if v121 {
																			v426 = v406.wrapping_add(1u32);
																			if v121 {
																				if ((v426 < v234)) {
																					(v406, v407) = (v426, v413);
																					continue 'l137;
																				} else {
																					v415 = v413;
																					break 'b126;
																				}
																			} else {
																				v415 = v413;
																				break 'b126;
																			}
																		} else {
																			v415 = v413;
																			break 'b126;
																		}
																	}
																} else {
																	v415 = 0u32;
																	break 'b126;
																}
															} else {
																v415 = 0u32;
																break 'b126;
															}
														}
														(((v42.wrapping_add((((v234 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v415);
														break 'b112;
													} else {
														break 'b112;
													}
												}
												v390 = fla(cx.fp as u64 + 38144, 8);
												v394 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v233, 4);
												v395 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v394, v395), v227), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v399 = fla(cx.fp as u64 + 38148, 8);
												v403 = (((v42.wrapping_add((((v234 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v403 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v349, v350) = (v181, v182);
												break 'b123;
											}
										}
										v352 = fla(cx.fp as u64 + 38144, 8);
										v353 = fla(cx.fp as u64 + 39424, 8);
										cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 38144), iota(0), 8), &v9, 8);
										(v288, v289, v290, v291) = (v179, v314, v349, v350);
										break 'b62;
									}
								}
							}
						}
						'b105: {
							v292 = fla(cx.fp as u64 + 39424, 8);
							v293 = fla(cx.fp as u64 + 34304, 8);
							cpy(at((cx.fp as u64 + 34304), iota(0), 8), at((cx.fp as u64 + 39424), iota(0), 8), &v9, 8);
							cpy(at((cx.fp as u64 + 34048), iota(0), 8), at((cx.fp as u64 + 34304), iota(0), 8), &v9, 8);
							v296 = fla(cx.fp as u64 + 34560, 8);
							v297 = v230;
							v298 = bic_r(v9, v297);
							v300 = bsl_r(v298, splat(0u32 as u32), bsl_r(v297, splat(1u32 as u32), v183));
							if v235 {
								'b88: {
									v434 = fla(cx.fp as u64 + 38400, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
									v436 = fla(cx.fp as u64 + 43008, 4);
									{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
									v438 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
									v439 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
									if ((v439 < 16u32)) {
										(v444, v445) = (v300, v184);
										'l87: loop {
											v446 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v447 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											v448 = { let v = words1(v444); let l = words1(splat(v447 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v449 = iota(cx.lid0 % 32);
											v451 = cge_r(v449, splat(v447 as u32));
											v452 = bic_r(v9, v451);
											v454 = bsl_r(v452, v444, bsl_r(v451, v448, v445));
											v455 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v457 = cge_r(v232, v455);
											v459 = bsl_r(v457, add_r(v444, v454), v444);
											v460 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v460.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
											v463 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v464 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											if ((v464 < 16u32)) {
												(v444, v445) = (v459, v454);
												continue 'l87;
											} else {
												(v467, v468) = (v459, v454);
												break 'b88;
											}
										}
									} else {
										(v467, v468) = (v300, v184);
										break 'b88;
									}
								}
								v469 = { let v = words1(v467); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v469; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
								v471 = fla(cx.fp as u64 + 38144, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v467, v300), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v474 = fla(cx.fp as u64 + 38148, 8);
								v475 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v476 = (((cx.fp as u64 + 38400).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v476 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 38144), iota(0), 8), &v9, 8);
								(v484, v485, v486, v487) = (v468, v185, v186, v187);
								break 'b105;
							} else {
								v442 = fla(cx.fp as u64 + 38400, 4);
								(v492, v493, v494) = (v300, 1u32, v185);
								'l79: loop {
									v495 = fla(cx.fp as u64 + 43008, 4);
									v496 = { let v = words1(v492); let l = words1(splat(v493 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									{ let v: R<1> = v496; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
									v498 = iota(cx.lid0 % 32);
									v500 = cge_r(v498, splat(v493 as u32));
									v501 = bic_r(v9, v500);
									v502 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
									v504 = bsl_r(v501, v492, bsl_r(v500, v502, v494));
									v506 = cge_r(v232, splat(v493 as u32));
									v508 = bsl_r(v506, add_r(v492, v504), v492);
									v509 = v493.wrapping_shl(1u32 as u32);
									if ((v509 < 16u32)) {
										(v492, v493, v494) = (v508, v509, v504);
										continue 'l79;
									} else {
										'b122: {
											{ let v: R<1> = v508; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
											v515 = ceq_r(v232, splat(15u32 as u32));
											v516 = any(&v515);
											if v516 {
												v520 = add64(splat64(v42 as u64), mul64(cat_w(v233, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v521 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												{ let i = words1(v233); stj_u32(v515, v521, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b122;
											} else {
												break 'b122;
											}
										}
										'b178: {
											if ((v234 <= 16u32)) {
												v529 = clt_r(v232, splat(v234 as u32));
												v530 = bic_r(v9, v529);
												v534 = ld_u32(base_on(&v529, 0u64.wrapping_add((v42 as u64))), ix_on(v529, v232), 4);
												v536 = bsl_r(v530, splat(0u32 as u32), bsl_r(v529, v534, v186));
												(v545, v546, v547) = (v536, 1u32, v187);
												'l146: loop {
													v548 = { let v = words1(v545); let l = words1(splat(v546 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v548; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
													v551 = cge_r(v498, splat(v546 as u32));
													v552 = bic_r(v9, v551);
													v553 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
													v555 = bsl_r(v552, v545, bsl_r(v551, v553, v547));
													v557 = cge_r(v232, splat(v546 as u32));
													v559 = bsl_r(v557, add_r(v545, v555), v545);
													v560 = v546.wrapping_shl(1u32 as u32);
													if ((v560 < 16u32)) {
														(v545, v546, v547) = (v559, v560, v555);
														continue 'l146;
													} else {
														v564 = fla(cx.fp as u64 + 38144, 8);
														v565 = sub_r(v559, v536);
														v567 = { let v = words1(v565); let l = words1(and_r(v233, splat(15u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v568 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v567, v568), v300), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v572 = fla(cx.fp as u64 + 38148, 8);
														v573 = { let v = words1(v559); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v573, |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v539, v540) = (v536, v555);
														break 'b178;
													}
												}
											} else {
												'b164: {
													if v121 {
														'b181: {
															if v121 {
																if ((0u32 < v234)) {
																	(v595, v596) = (0u32, 0u32);
																	'l195: loop {
																		v599 = v42.wrapping_add((((v595 as u64)).wrapping_mul(4u64)));
																		v600 = (((v599 as u64)) as *const u32).read_unaligned();
																		(((v599 as u64)) as *mut u32).write_unaligned(v596);
																		v602 = v596.wrapping_add(v600);
																		if v121 {
																			v615 = v595.wrapping_add(1u32);
																			if v121 {
																				if ((v615 < v234)) {
																					(v595, v596) = (v615, v602);
																					continue 'l195;
																				} else {
																					v604 = v602;
																					break 'b181;
																				}
																			} else {
																				v604 = v602;
																				break 'b181;
																			}
																		} else {
																			v604 = v602;
																			break 'b181;
																		}
																	}
																} else {
																	v604 = 0u32;
																	break 'b181;
																}
															} else {
																v604 = 0u32;
																break 'b181;
															}
														}
														(((v42.wrapping_add((((v234 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v604);
														break 'b164;
													} else {
														break 'b164;
													}
												}
												v579 = fla(cx.fp as u64 + 38144, 8);
												v583 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v233, 4);
												v584 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v583, v584), v300), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v588 = fla(cx.fp as u64 + 38148, 8);
												v592 = (((v42.wrapping_add((((v234 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v592 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v539, v540) = (v186, v187);
												break 'b178;
											}
										}
										v542 = fla(cx.fp as u64 + 38144, 8);
										cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 38144), iota(0), 8), &v9, 8);
										(v484, v485, v486, v487) = (v184, v504, v539, v540);
										break 'b105;
									}
								}
							}
						}
						v488 = fla(cx.fp as u64 + 34816, 8);
						cpy(at((cx.fp as u64 + 34816), iota(0), 8), at((cx.fp as u64 + 39424), iota(0), 8), &v9, 8);
						cpy(at((cx.fp as u64 + 34560), iota(0), 8), at((cx.fp as u64 + 34816), iota(0), 8), &v9, 8);
						(v623, v624) = (0u32, splat(0u32 as u32));
						'l121: loop {
							'b145: {
								v628 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v220.0[r], vdupq_n_s32(-(((v623 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v629 = any(&v628);
								if v629 {
									v631 = ld_u32(((cx.fp as u64 + 34048)) as *const u8, iota(0), 8);
									v632 = add_r(splat(v188 as u32), v631);
									v634 = bsl_r(v628, add_r(v624, splat(1u32 as u32)), v624);
									v635 = add_r(v632, v624);
									v637 = ((v623 as u64)).wrapping_mul(4u64);
									v639 = ld_u32(((cx.fp as u64 + 32512).wrapping_add((v637 as u64))) as *const u8, iota(0), 12);
									v640 = cat_w(v639, R([vdupq_n_u32(0); 1]));
									v642 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v635));
									{ let i = words1(v642); stj_u64(v628, v640, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v648 = v634;
									break 'b145;
								} else {
									v648 = v624;
									break 'b145;
								}
							}
							v649 = v623.wrapping_add(1u32);
							if ((v649 < 3u32)) {
								(v623, v624) = (v649, v648);
								continue 'l121;
							} else {
								'b194: {
									v653 = any(&v297);
									if v653 {
										v655 = ld_u32(((cx.fp as u64 + 34560)) as *const u8, iota(0), 8);
										v656 = add_r(splat(v189 as u32), v655);
										v657 = (cx.fp as u64 + 29204);
										v658 = (((v657 as u64)) as *const u32).read_unaligned();
										v659 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v297, v92, v173, v190, v658);
										v661 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v656));
										{ let i = words1(v661); stj_u64(v297, v659, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b194;
									} else {
										break 'b194;
									}
								}
								v667 = fla(cx.fp as u64 + 34052, 8);
								v668 = ld_u32(((cx.fp as u64 + 34052)) as *const u8, iota(0), 8);
								v669 = (((cx.fp as u64 + 34052).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
								v670 = v188.wrapping_add(v669);
								v671 = fla(cx.fp as u64 + 34564, 8);
								v672 = ld_u32(((cx.fp as u64 + 34564)) as *const u8, iota(0), 8);
								v673 = (((cx.fp as u64 + 34564).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
								v674 = v189.wrapping_add(v673);
								v675 = v178.wrapping_add(v91);
								if ((v675 < v175)) {
									(v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v675, v288, v289, v290, v291, v300, v484, v485, v486, v487, v670, v674);
									continue 'l28;
								} else {
									(v202, v203) = (v670, v674);
									break 'b29;
								}
							}
						}
					}
				} else {
					(v202, v203) = (0u32, 0u32);
					break 'b29;
				}
			}
			'b35: {
				if v121 {
					(((v133 as u64)) as *mut u32).write_unaligned(v202);
					break 'b35;
				} else {
					break 'b35;
				}
			}
			'b42: {
				v684 = (((v133 as u64)) as *const u32).read_unaligned();
				if ((1u32 < v684)) {
					v688 = 1u32;
					'l41: loop {
						v689 = v688.wrapping_shl(1u32 as u32);
						if ((v689 < v684)) {
							v688 = v689;
							continue 'l41;
						} else {
							v692 = v689;
							break 'b42;
						}
					}
				} else {
					v692 = 1u32;
					break 'b42;
				}
			}
			(v698, v699, v700) = (2u32, splat(v43 as u32), splat(v43 as u32));
			'l47: loop {
				v702 = ((v698 <= v692));
				if v702 {
					'b66: {
						v704 = v698.wrapping_shr(1u32 as u32);
						if ((v704 > 0u32)) {
							(v708, v709, v710) = (v704, v699, v700);
							'l65: loop {
								v711 = fla(cx.fp as u64 + 38400, 4);
								{ let v: R<1> = v90; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
								(v720, v721, v722) = (v9, v709, v710);
								'l72: loop {
									'b96: {
										v723 = any(&v720);
										if v723 {
											v731 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
											v734 = clt_r(v731, splat(v692.checked_div(2u32).unwrap_or(0) as u32));
											v735 = and_r(v720, v734);
											v736 = any(&v735);
											if v736 {
												'b127: {
													v739 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
													v740 = bsl_r(v735, { let w0 = words1(v739); let w1 = words1(splat(v708 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
													v741 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
													v742 = bsl_r(v735, { let w0 = words1(v741); let w1 = words1(splat(v708 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
													v743 = (v708 == v704);
													if v743 {
														v748 = bsl_r(v735, add_r(mul_r(v740, splat(v698 as u32)), v742), v721);
														v755 = v748;
														break 'b127;
													} else {
														v753 = bsl_r(v735, add_r(mul_r(mul_r(v740, splat(2u32 as u32)), splat(v708 as u32)), v742), v721);
														v755 = v753;
														break 'b127;
													}
												}
												'b151: {
													if v743 {
														v761 = bsl_r(v735, sub_r(sub_r(add_r(mul_r(v740, splat(v698 as u32)), splat(v698 as u32)), splat(1u32 as u32)), v742), v722);
														v766 = v761;
														break 'b151;
													} else {
														v764 = bsl_r(v735, add_r(v755, splat(v708 as u32)), v722);
														v766 = v764;
														break 'b151;
													}
												}
												'b186: {
													v768 = cge_r(v766, splat(v684 as u32));
													v769 = and_r(v735, v768);
													v770 = bic_r(v735, v769);
													v771 = any(&v770);
													if v771 {
														v774 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v755));
														v776 = add64(splat64(v168 as u64), cat_w(v774, R([vdupq_n_u32(0); 1])));
														v777 = ld_u64((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v770, v774), 1);
														v779 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v766));
														v781 = add64(splat64(v168 as u64), cat_w(v779, R([vdupq_n_u32(0); 1])));
														v782 = ld_u64((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v770, v779), 1);
														v784 = lt64s(v782, v777);
														v785 = and_r(v770, v784);
														v786 = any(&v785);
														if v786 {
															{ let i = words1(v774); stj_u64(v785, v782, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															{ let i = words1(v779); stj_u64(v785, v777, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															break 'b186;
														} else {
															break 'b186;
														}
													} else {
														break 'b186;
													}
												}
												if v736 {
													v794 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stj_u32(v735, add_r(v794, splat(v91 as u32)), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													(v720, v721, v722) = (v735, v755, v766);
													continue 'l72;
												} else {
													(v725, v726) = (v755, v766);
													break 'b96;
												}
											} else {
												(v725, v726) = (v721, v722);
												break 'b96;
											}
										} else {
											(v725, v726) = (v721, v722);
											break 'b96;
										}
									}
									v728 = v708.wrapping_shr(1u32 as u32);
									if ((v728 > 0u32)) {
										(v708, v709, v710) = (v728, v725, v726);
										continue 'l65;
									} else {
										(v714, v715) = (v725, v726);
										break 'b66;
									}
								}
							}
						} else {
							(v714, v715) = (v699, v700);
							break 'b66;
						}
					}
					v716 = v698.wrapping_shl(1u32 as u32);
					(v698, v699, v700) = (v716, v714, v715);
					continue 'l47;
				} else {
					(v801, v802, v803, v804, v805, v806, v807, v808) = (0u32, splat64(v53 as u64), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), 0u32);
					'l59: loop {
						v810 = ((v801 < v684));
						if v810 {
							'b117: {
								v812 = fla(cx.fp as u64 + 38400, 4);
								{ let v: R<1> = add_r(splat(v801 as u32), v90); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
								v815 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v817 = clt_r(v815, splat(v684 as u32));
								v818 = bic_r(v9, v817);
								v819 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v821 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v819));
								v824 = ld_u64(base_on(&v817, 0u64.wrapping_add((v168 as u64))), ix_on(v817, v821), 1);
								v826 = bsl_w(v818, splat64((0i64 as i64) as u64), bsl_w(v817, v824, v802));
								v827 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v828 = clt_r(v827, splat(v684 as u32));
								v829 = v828;
								v830 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v831 = ceq_r(v830, splat(0u32 as u32));
								v832 = v831;
								v833 = bic_r(v829, v832);
								v834 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v837 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v834, splat(1u32 as u32))));
								v840 = ld_u64(base_on(&v833, 0u64.wrapping_add((v168 as u64))), ix_on(v833, v837), 1);
								v843 = and_r(v828, orr_r(v831, ne64(v840, v826)));
								v844 = fla(cx.fp as u64 + 39168, 8);
								v845 = v843;
								v846 = bic_r(v9, v845);
								v848 = bsl_r(v846, splat(0u32 as u32), bsl_r(v845, splat(1u32 as u32), v803));
								v849 = and_r(v90, splat(15));
								v850 = R(core::array::from_fn(|r| vshlq_u32(v90.0[r], vdupq_n_s32(-4))));
								v851 = v91.checked_div(16u32).unwrap_or(0);
								if ((v851 <= 1u32)) {
									v855 = fla(cx.fp as u64 + 43008, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
									(v860, v861, v862) = (v848, 1u32, v804);
									'l84: loop {
										v863 = { let v = words1(v860); let l = words1(splat(v861 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v864 = iota(cx.lid0 % 32);
										v866 = cge_r(v864, splat(v861 as u32));
										v867 = bic_r(v9, v866);
										v869 = bsl_r(v867, v860, bsl_r(v866, v863, v862));
										v871 = cge_r(v849, splat(v861 as u32));
										v873 = bsl_r(v871, add_r(v860, v869), v860);
										v874 = v861.wrapping_shl(1u32 as u32);
										if ((v874 < 16u32)) {
											(v860, v861, v862) = (v873, v874, v869);
											continue 'l84;
										} else {
											v878 = { let v = words1(v873); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v878; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
											v880 = fla(cx.fp as u64 + 42752, 8);
											{ let i = words1(iota(0)); stjf_u32(sub_r(v873, v848), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v883 = fla(cx.fp as u64 + 42756, 8);
											v884 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v885 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											{ let i = words1(iota(0)); stjf_u32(splat(v885 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v887 = fla(cx.fp as u64 + 44032, 8);
											cpy(at((cx.fp as u64 + 44032), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v9, 8);
											(v890, v891, v892, v893) = (v869, v805, v806, v807);
											break 'b117;
										}
									}
								} else {
									v858 = fla(cx.fp as u64 + 43008, 4);
									(v901, v902, v903) = (v848, 1u32, v805);
									'l85: loop {
										v904 = { let v = words1(v901); let l = words1(splat(v902 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v905 = iota(cx.lid0 % 32);
										v907 = cge_r(v905, splat(v902 as u32));
										v908 = bic_r(v9, v907);
										v910 = bsl_r(v908, v901, bsl_r(v907, v904, v903));
										v912 = cge_r(v849, splat(v902 as u32));
										v914 = bsl_r(v912, add_r(v901, v910), v901);
										v915 = v902.wrapping_shl(1u32 as u32);
										if ((v915 < 16u32)) {
											(v901, v902, v903) = (v914, v915, v910);
											continue 'l85;
										} else {
											'b130: {
												{ let v: R<1> = v914; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
												v921 = ceq_r(v849, splat(15u32 as u32));
												v922 = any(&v921);
												if v922 {
													v926 = add64(splat64(v42 as u64), mul64(cat_w(v850, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v927 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
													{ let i = words1(v850); stj_u32(v921, v927, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b130;
												} else {
													break 'b130;
												}
											}
											'b187: {
												if ((v851 <= 16u32)) {
													v935 = clt_r(v849, splat(v851 as u32));
													v936 = bic_r(v9, v935);
													v940 = ld_u32(base_on(&v935, 0u64.wrapping_add((v42 as u64))), ix_on(v935, v849), 4);
													v942 = bsl_r(v936, splat(0u32 as u32), bsl_r(v935, v940, v806));
													(v952, v953, v954) = (v942, 1u32, v807);
													'l152: loop {
														v955 = { let v = words1(v952); let l = words1(splat(v953 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v957 = cge_r(v905, splat(v953 as u32));
														v958 = bic_r(v9, v957);
														v960 = bsl_r(v958, v952, bsl_r(v957, v955, v954));
														v962 = cge_r(v849, splat(v953 as u32));
														v964 = bsl_r(v962, add_r(v952, v960), v952);
														v965 = v953.wrapping_shl(1u32 as u32);
														if ((v965 < 16u32)) {
															(v952, v953, v954) = (v964, v965, v960);
															continue 'l152;
														} else {
															v969 = fla(cx.fp as u64 + 42752, 8);
															v970 = sub_r(v964, v942);
															v972 = { let v = words1(v970); let l = words1(and_r(v850, splat(15u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															v973 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v972, v973), v848), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v977 = fla(cx.fp as u64 + 42756, 8);
															v978 = { let v = words1(v964); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let i = words1(iota(0)); stjf_u32(v978, |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v945, v946) = (v942, v960);
															break 'b187;
														}
													}
												} else {
													'b173: {
														if v121 {
															'b190: {
																if v121 {
																	if ((0u32 < v851)) {
																		(v1000, v1001) = (0u32, 0u32);
																		'l198: loop {
																			v1004 = v42.wrapping_add((((v1000 as u64)).wrapping_mul(4u64)));
																			v1005 = (((v1004 as u64)) as *const u32).read_unaligned();
																			(((v1004 as u64)) as *mut u32).write_unaligned(v1001);
																			v1007 = v1001.wrapping_add(v1005);
																			if v121 {
																				v1020 = v1000.wrapping_add(1u32);
																				if v121 {
																					if ((v1020 < v851)) {
																						(v1000, v1001) = (v1020, v1007);
																						continue 'l198;
																					} else {
																						v1009 = v1007;
																						break 'b190;
																					}
																				} else {
																					v1009 = v1007;
																					break 'b190;
																				}
																			} else {
																				v1009 = v1007;
																				break 'b190;
																			}
																		}
																	} else {
																		v1009 = 0u32;
																		break 'b190;
																	}
																} else {
																	v1009 = 0u32;
																	break 'b190;
																}
															}
															(((v42.wrapping_add((((v851 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1009);
															break 'b173;
														} else {
															break 'b173;
														}
													}
													v984 = fla(cx.fp as u64 + 42752, 8);
													v988 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v850, 4);
													v989 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v988, v989), v848), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v993 = fla(cx.fp as u64 + 42756, 8);
													v997 = (((v42.wrapping_add((((v851 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v997 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v945, v946) = (v806, v807);
													break 'b187;
												}
											}
											v948 = fla(cx.fp as u64 + 42752, 8);
											v949 = fla(cx.fp as u64 + 44032, 8);
											cpy(at((cx.fp as u64 + 44032), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v9, 8);
											(v890, v891, v892, v893) = (v804, v910, v945, v946);
											break 'b117;
										}
									}
								}
							}
							'b140: {
								v894 = fla(cx.fp as u64 + 44032, 8);
								v895 = fla(cx.fp as u64 + 39424, 8);
								cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 44032), iota(0), 8), &v9, 8);
								cpy(at((cx.fp as u64 + 39168), iota(0), 8), at((cx.fp as u64 + 39424), iota(0), 8), &v9, 8);
								v899 = any(&v845);
								if v899 {
									v1028 = ld_u32(((cx.fp as u64 + 39168)) as *const u8, iota(0), 8);
									v1031 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v808 as u32), v1028)));
									{ let i = words1(v1031); stj_u64(v845, v826, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b140;
								} else {
									break 'b140;
								}
							}
							v1037 = fla(cx.fp as u64 + 39172, 8);
							v1038 = ld_u32(((cx.fp as u64 + 39172)) as *const u8, iota(0), 8);
							v1039 = (((cx.fp as u64 + 39172).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
							v1040 = v808.wrapping_add(v1039);
							v1042 = v801.wrapping_add(v91);
							(v801, v802, v803, v804, v805, v806, v807, v808) = (v1042, v826, v848, v890, v891, v892, v893, v1040);
							continue 'l59;
						} else {
							'b86: {
								if v121 {
									v1044 = v168.wrapping_add(320u64);
									(((v1044 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v808)) as u64)));
									v1049 = v168.wrapping_add(328u64);
									(((v1049 as u64)) as *mut u64).write_unaligned(((v808 as u64)));
									break 'b86;
								} else {
									break 'b86;
								}
							}
							'b120: {
								if v121 {
									(((v133 as u64)) as *mut u32).write_unaligned(v203);
									break 'b120;
								} else {
									break 'b120;
								}
							}
							'b144: {
								v1059 = (((v133 as u64)) as *const u32).read_unaligned();
								if ((1u32 < v1059)) {
									v1063 = 1u32;
									'l143: loop {
										v1064 = v1063.wrapping_shl(1u32 as u32);
										if ((v1064 < v1059)) {
											v1063 = v1064;
											continue 'l143;
										} else {
											v1067 = v1064;
											break 'b144;
										}
									}
								} else {
									v1067 = 1u32;
									break 'b144;
								}
							}
							(v1073, v1074, v1075) = (2u32, splat(v43 as u32), splat(v43 as u32));
							'l157: loop {
								v1077 = ((v1073 <= v1067));
								if v1077 {
									'b200: {
										v1079 = v1073.wrapping_shr(1u32 as u32);
										if ((v1079 > 0u32)) {
											(v1083, v1084, v1085) = (v1079, v1074, v1075);
											'l199: loop {
												v1086 = fla(cx.fp as u64 + 38400, 4);
												{ let v: R<1> = v90; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
												(v1095, v1096, v1097) = (v9, v1084, v1085);
												'l209: loop {
													'b228: {
														v1098 = any(&v1095);
														if v1098 {
															v1106 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
															v1109 = clt_r(v1106, splat(v1067.checked_div(2u32).unwrap_or(0) as u32));
															v1110 = and_r(v1095, v1109);
															v1111 = any(&v1110);
															if v1111 {
																'b240: {
																	v1114 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
																	v1115 = bsl_r(v1110, { let w0 = words1(v1114); let w1 = words1(splat(v1083 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
																	v1116 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
																	v1117 = bsl_r(v1110, { let w0 = words1(v1116); let w1 = words1(splat(v1083 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
																	v1118 = (v1083 == v1079);
																	if v1118 {
																		v1123 = bsl_r(v1110, add_r(mul_r(v1115, splat(v1073 as u32)), v1117), v1096);
																		v1130 = v1123;
																		break 'b240;
																	} else {
																		v1128 = bsl_r(v1110, add_r(mul_r(mul_r(v1115, splat(2u32 as u32)), splat(v1083 as u32)), v1117), v1096);
																		v1130 = v1128;
																		break 'b240;
																	}
																}
																'b249: {
																	if v1118 {
																		v1136 = bsl_r(v1110, sub_r(sub_r(add_r(mul_r(v1115, splat(v1073 as u32)), splat(v1073 as u32)), splat(1u32 as u32)), v1117), v1097);
																		v1141 = v1136;
																		break 'b249;
																	} else {
																		v1139 = bsl_r(v1110, add_r(v1130, splat(v1083 as u32)), v1097);
																		v1141 = v1139;
																		break 'b249;
																	}
																}
																'b262: {
																	v1143 = cge_r(v1141, splat(v1059 as u32));
																	v1144 = and_r(v1110, v1143);
																	v1145 = bic_r(v1110, v1144);
																	v1146 = any(&v1145);
																	if v1146 {
																		v1149 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1130));
																		v1151 = add64(splat64(v171 as u64), cat_w(v1149, R([vdupq_n_u32(0); 1])));
																		v1152 = ld_u64((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v1145, v1149), 1);
																		v1154 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1141));
																		v1156 = add64(splat64(v171 as u64), cat_w(v1154, R([vdupq_n_u32(0); 1])));
																		v1157 = ld_u64((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v1145, v1154), 1);
																		v1159 = lt64s(v1157, v1152);
																		v1160 = and_r(v1145, v1159);
																		v1161 = any(&v1160);
																		if v1161 {
																			{ let i = words1(v1149); stj_u64(v1160, v1157, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			{ let i = words1(v1154); stj_u64(v1160, v1152, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			break 'b262;
																		} else {
																			break 'b262;
																		}
																	} else {
																		break 'b262;
																	}
																}
																if v1111 {
																	v1169 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v1110, add_r(v1169, splat(v91 as u32)), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	(v1095, v1096, v1097) = (v1110, v1130, v1141);
																	continue 'l209;
																} else {
																	(v1100, v1101) = (v1130, v1141);
																	break 'b228;
																}
															} else {
																(v1100, v1101) = (v1096, v1097);
																break 'b228;
															}
														} else {
															(v1100, v1101) = (v1096, v1097);
															break 'b228;
														}
													}
													v1103 = v1083.wrapping_shr(1u32 as u32);
													if ((v1103 > 0u32)) {
														(v1083, v1084, v1085) = (v1103, v1100, v1101);
														continue 'l199;
													} else {
														(v1089, v1090) = (v1100, v1101);
														break 'b200;
													}
												}
											}
										} else {
											(v1089, v1090) = (v1074, v1075);
											break 'b200;
										}
									}
									v1091 = v1073.wrapping_shl(1u32 as u32);
									(v1073, v1074, v1075) = (v1091, v1089, v1090);
									continue 'l157;
								} else {
									(v1176, v1177, v1178, v1179, v1180, v1181, v1182, v1183) = (0u32, splat64(v53 as u64), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), 0u32);
									'l193: loop {
										v1185 = ((v1176 < v1059));
										if v1185 {
											'b237: {
												v1187 = fla(cx.fp as u64 + 38400, 4);
												{ let v: R<1> = add_r(splat(v1176 as u32), v90); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
												v1190 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												v1192 = clt_r(v1190, splat(v1059 as u32));
												v1193 = bic_r(v9, v1192);
												v1194 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												v1196 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1194));
												v1199 = ld_u64(base_on(&v1192, 0u64.wrapping_add((v171 as u64))), ix_on(v1192, v1196), 1);
												v1201 = bsl_w(v1193, splat64((0i64 as i64) as u64), bsl_w(v1192, v1199, v1177));
												v1202 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												v1203 = clt_r(v1202, splat(v1059 as u32));
												v1204 = v1203;
												v1205 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												v1206 = ceq_r(v1205, splat(0u32 as u32));
												v1207 = v1206;
												v1208 = bic_r(v1204, v1207);
												v1209 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												v1212 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1209, splat(1u32 as u32))));
												v1215 = ld_u64(base_on(&v1208, 0u64.wrapping_add((v171 as u64))), ix_on(v1208, v1212), 1);
												v1218 = and_r(v1203, orr_r(v1206, ne64(v1215, v1201)));
												v1219 = fla(cx.fp as u64 + 39168, 8);
												v1220 = v1218;
												v1221 = bic_r(v9, v1220);
												v1223 = bsl_r(v1221, splat(0u32 as u32), bsl_r(v1220, splat(1u32 as u32), v1178));
												v1224 = and_r(v90, splat(15));
												v1225 = R(core::array::from_fn(|r| vshlq_u32(v90.0[r], vdupq_n_s32(-4))));
												v1226 = v91.checked_div(16u32).unwrap_or(0);
												if ((v1226 <= 1u32)) {
													v1230 = fla(cx.fp as u64 + 43008, 4);
													{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
													(v1235, v1236, v1237) = (v1223, 1u32, v1179);
													'l220: loop {
														v1238 = { let v = words1(v1235); let l = words1(splat(v1236 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1239 = iota(cx.lid0 % 32);
														v1241 = cge_r(v1239, splat(v1236 as u32));
														v1242 = bic_r(v9, v1241);
														v1244 = bsl_r(v1242, v1235, bsl_r(v1241, v1238, v1237));
														v1246 = cge_r(v1224, splat(v1236 as u32));
														v1248 = bsl_r(v1246, add_r(v1235, v1244), v1235);
														v1249 = v1236.wrapping_shl(1u32 as u32);
														if ((v1249 < 16u32)) {
															(v1235, v1236, v1237) = (v1248, v1249, v1244);
															continue 'l220;
														} else {
															v1253 = { let v = words1(v1248); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1253; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
															v1255 = fla(cx.fp as u64 + 42752, 8);
															{ let i = words1(iota(0)); stjf_u32(sub_r(v1248, v1223), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1258 = fla(cx.fp as u64 + 42756, 8);
															v1259 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
															v1260 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v1260 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1262 = fla(cx.fp as u64 + 44032, 8);
															cpy(at((cx.fp as u64 + 44032), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v9, 8);
															(v1265, v1266, v1267, v1268) = (v1244, v1180, v1181, v1182);
															break 'b237;
														}
													}
												} else {
													v1233 = fla(cx.fp as u64 + 43008, 4);
													(v1276, v1277, v1278) = (v1223, 1u32, v1180);
													'l221: loop {
														v1279 = { let v = words1(v1276); let l = words1(splat(v1277 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1280 = iota(cx.lid0 % 32);
														v1282 = cge_r(v1280, splat(v1277 as u32));
														v1283 = bic_r(v9, v1282);
														v1285 = bsl_r(v1283, v1276, bsl_r(v1282, v1279, v1278));
														v1287 = cge_r(v1224, splat(v1277 as u32));
														v1289 = bsl_r(v1287, add_r(v1276, v1285), v1276);
														v1290 = v1277.wrapping_shl(1u32 as u32);
														if ((v1290 < 16u32)) {
															(v1276, v1277, v1278) = (v1289, v1290, v1285);
															continue 'l221;
														} else {
															'b243: {
																{ let v: R<1> = v1289; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
																v1296 = ceq_r(v1224, splat(15u32 as u32));
																v1297 = any(&v1296);
																if v1297 {
																	v1301 = add64(splat64(v42 as u64), mul64(cat_w(v1225, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v1302 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
																	{ let i = words1(v1225); stj_u32(v1296, v1302, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b243;
																} else {
																	break 'b243;
																}
															}
															'b263: {
																if ((v1226 <= 16u32)) {
																	v1310 = clt_r(v1224, splat(v1226 as u32));
																	v1311 = bic_r(v9, v1310);
																	v1315 = ld_u32(base_on(&v1310, 0u64.wrapping_add((v42 as u64))), ix_on(v1310, v1224), 4);
																	v1317 = bsl_r(v1311, splat(0u32 as u32), bsl_r(v1310, v1315, v1181));
																	(v1327, v1328, v1329) = (v1317, 1u32, v1182);
																	'l250: loop {
																		v1330 = { let v = words1(v1327); let l = words1(splat(v1328 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v1332 = cge_r(v1280, splat(v1328 as u32));
																		v1333 = bic_r(v9, v1332);
																		v1335 = bsl_r(v1333, v1327, bsl_r(v1332, v1330, v1329));
																		v1337 = cge_r(v1224, splat(v1328 as u32));
																		v1339 = bsl_r(v1337, add_r(v1327, v1335), v1327);
																		v1340 = v1328.wrapping_shl(1u32 as u32);
																		if ((v1340 < 16u32)) {
																			(v1327, v1328, v1329) = (v1339, v1340, v1335);
																			continue 'l250;
																		} else {
																			v1344 = fla(cx.fp as u64 + 42752, 8);
																			v1345 = sub_r(v1339, v1317);
																			v1347 = { let v = words1(v1345); let l = words1(and_r(v1225, splat(15u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																			v1348 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
																			{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1347, v1348), v1223), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			v1352 = fla(cx.fp as u64 + 42756, 8);
																			v1353 = { let v = words1(v1339); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																			{ let i = words1(iota(0)); stjf_u32(v1353, |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			(v1320, v1321) = (v1317, v1335);
																			break 'b263;
																		}
																	}
																} else {
																	'b259: {
																		if v121 {
																			'b266: {
																				if v121 {
																					if ((0u32 < v1226)) {
																						(v1375, v1376) = (0u32, 0u32);
																						'l269: loop {
																							v1379 = v42.wrapping_add((((v1375 as u64)).wrapping_mul(4u64)));
																							v1380 = (((v1379 as u64)) as *const u32).read_unaligned();
																							(((v1379 as u64)) as *mut u32).write_unaligned(v1376);
																							v1382 = v1376.wrapping_add(v1380);
																							if v121 {
																								v1395 = v1375.wrapping_add(1u32);
																								if v121 {
																									if ((v1395 < v1226)) {
																										(v1375, v1376) = (v1395, v1382);
																										continue 'l269;
																									} else {
																										v1384 = v1382;
																										break 'b266;
																									}
																								} else {
																									v1384 = v1382;
																									break 'b266;
																								}
																							} else {
																								v1384 = v1382;
																								break 'b266;
																							}
																						}
																					} else {
																						v1384 = 0u32;
																						break 'b266;
																					}
																				} else {
																					v1384 = 0u32;
																					break 'b266;
																				}
																			}
																			(((v42.wrapping_add((((v1226 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1384);
																			break 'b259;
																		} else {
																			break 'b259;
																		}
																	}
																	v1359 = fla(cx.fp as u64 + 42752, 8);
																	v1363 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v1225, 4);
																	v1364 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1363, v1364), v1223), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1368 = fla(cx.fp as u64 + 42756, 8);
																	v1372 = (((v42.wrapping_add((((v1226 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stjf_u32(splat(v1372 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1320, v1321) = (v1181, v1182);
																	break 'b263;
																}
															}
															v1323 = fla(cx.fp as u64 + 42752, 8);
															v1324 = fla(cx.fp as u64 + 44032, 8);
															cpy(at((cx.fp as u64 + 44032), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v9, 8);
															(v1265, v1266, v1267, v1268) = (v1179, v1285, v1320, v1321);
															break 'b237;
														}
													}
												}
											}
											'b246: {
												v1269 = fla(cx.fp as u64 + 44032, 8);
												v1270 = fla(cx.fp as u64 + 39424, 8);
												cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 44032), iota(0), 8), &v9, 8);
												cpy(at((cx.fp as u64 + 39168), iota(0), 8), at((cx.fp as u64 + 39424), iota(0), 8), &v9, 8);
												v1274 = any(&v1220);
												if v1274 {
													v1403 = ld_u32(((cx.fp as u64 + 39168)) as *const u8, iota(0), 8);
													v1406 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1183 as u32), v1403)));
													{ let i = words1(v1406); stj_u64(v1220, v1201, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b246;
												} else {
													break 'b246;
												}
											}
											v1412 = fla(cx.fp as u64 + 39172, 8);
											v1413 = ld_u32(((cx.fp as u64 + 39172)) as *const u8, iota(0), 8);
											v1414 = (((cx.fp as u64 + 39172).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
											v1415 = v1183.wrapping_add(v1414);
											v1417 = v1176.wrapping_add(v91);
											(v1176, v1177, v1178, v1179, v1180, v1181, v1182, v1183) = (v1417, v1201, v1223, v1265, v1266, v1267, v1268, v1415);
											continue 'l193;
										} else {
											if v121 {
												v1419 = v171.wrapping_add(320u64);
												(((v1419 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1183)) as u64)));
												v1424 = v171.wrapping_add(328u64);
												(((v1424 as u64)) as *mut u64).write_unaligned(((v1183 as u64)));
												return;
											} else {
												return;
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
}

/// `wv_xval`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ba54637342c9d44(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v7: i64;
	let mut v11: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v14 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v1, a1), 1);
		v16 = ceq_r(v14, splat(2u32 as u32));
		v17 = and_r(v1, v16);
		v18 = bic_r(v1, v16);
		v19 = any(&v17);
		if v19 {
			v21 = add_r(a1, splat(4u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v17, v21), 1);
			v25 = ic9e94bc8ac51a168(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v17, a0, v24);
			v28 = v25;
			break 'b3;
		} else {
			v28 = splat64(v7 as u64);
			break 'b3;
		}
	}
	'b6: {
		v29 = any(&v18);
		if v29 {
			v31 = add_r(a1, splat(8u32 as u32));
			v34 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v18, v31), 1);
			v35 = cat_w(v34, R([vdupq_n_u32(0); 1]));
			v36 = add_r(a1, splat(12u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v18, v36), 1);
			v44 = bsl_w(v18, orr_r(v35, shl64(cat_w(v39, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v28);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v28;
			break 'b6;
		}
	}
	return v47;
}

/// `state_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bbac4ba9ef46b2d(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = i3588ee9807965aab(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v0, 80);
	v10 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, splat(a2 as u32), splat(a3 as u32));
	return v10;
}

/// `perm_span`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bbe84cec9ce7a4b(cx: Cx, k: R<1>, a0: u64, a1: R<2>) {
	let mut v2: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = a0.wrapping_add(72u64);
		v9 = if2065f961cc2fef9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla(cx.fp as u64 + 1280, 8);
		zro(at((cx.fp as u64 + 1280), iota(0), 8), &v2, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla(cx.fp as u64 + 1284, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = clt_r(v9, splat(v16 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i365b76884b355c70(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i365b76884b355c70(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v32)), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = i365b76884b355c70(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v36)), |j| (((cx.fp as u64 + 1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla(cx.fp as u64 + 1536, 8);
	cpy(at((cx.fp as u64 + 1536), iota(0), 8), at((cx.fp as u64 + 1280), iota(0), 8), &v2, 8);
	return ;
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bec64af9e2971b1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v23: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v35: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v16, a3, 1u32);
		v18 = lo::<1, 2>(v17);
		v23 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v25 = clt_r(v18, splat(v23 as u32));
		v26 = and_r(v1, v25);
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = sub_r(v18, splat(v23 as u32));
			v35 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v37 = add_r(splat(v23 as u32), mul_r(v30, splat(v35 as u32)));
			v38 = i2ae579d8d2ad615c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, a0, a1, a2, 0u32, a3);
			v40 = bsl_r(v27, add_r(v37, v38), v18);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v18;
			break 'b3;
		}
	}
	return v43;
}

/// `semi_change_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c1c36ecf65b3538(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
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
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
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
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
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
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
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
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i3f65ecccb67da39d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i19a216779d8aa95e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `docs_of_docs_of_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ccf8dbfa5adcada(cx: Cx) {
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
	ie70e117623c7bd2a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `unheld_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cdcdbddd986c326(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v19: i32;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v68: u64;
	let mut v69: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v105: R<1>;
	let mut v107: u32;
	let mut v111: u32;
	let mut v113: u64;
	let mut v114: R<1>;
	let mut v118: R<2>;
	let mut v119: i32;
	let mut v108: R<2>;
	let mut v128: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v19 = 0i32;
		v21 = ic82c1ff10a3192a4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, a1, a2);
		v23 = ceq_r(v21, R([vdupq_n_u32(0); 1]));
		v24 = and_r(v4, v23);
		v25 = bic_r(v4, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v25, a0, a1, a2, a5);
				v30 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v32 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v30 < v32)) {
					(v40, v41, v42, v43, v44, v45, v46) = (v25, splat(0u32 as u32), splat(v30 as u32), splat(v19 as u32), splat(0u32 as u32), v24, v13);
					break 'b6;
				} else {
					(v40, v41, v42, v43, v44, v45, v46) = (v25, splat(0u32 as u32), splat(v32 as u32), splat(v19 as u32), splat(0u32 as u32), v24, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v47 = any(&v40);
					if v47 {
						v53 = clt_r(v41, v42);
						v54 = and_r(v40, v53);
						v55 = any(&v54);
						if v55 {
							'b16: {
								v59 = R(core::array::from_fn(|r| vshlq_u32(add_r(v41, v42).0[r], vdupq_n_s32(-1))));
								v60 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v54, splat64(a3 as u64), v59, splat(0u32 as u32));
								v62 = eq64(v60, v28);
								v63 = and_r(v54, v62);
								v64 = any(&v63);
								if v64 {
									v68 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v69 = mul_r(splat(4u32 as u32), v59);
									v74 = ld_u32((0u64.wrapping_add((v68 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v63, v69), 1);
									v75 = bsl_r(v63, v74, v43);
									v77 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v75.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v78 = and_r(v63, v77);
									v79 = bsl_r(v78, splat(0u32 as u32), v44);
									v80 = orr_r(v45, v78);
									v81 = bic_r(v63, v46);
									v82 = bic_r(v81, v80);
									v83 = orr_r(v46, v82);
									(v86, v87, v88, v89) = (v83, v80, v75, v79);
									break 'b16;
								} else {
									(v86, v87, v88, v89) = (v46, v45, v43, v44);
									break 'b16;
								}
							}
							v90 = bic_r(v54, v86);
							v91 = bic_r(v90, v87);
							v93 = lt64s(v60, v28);
							v94 = and_r(v91, v93);
							v95 = bic_r(v91, v93);
							v97 = bsl_r(v94, add_r(v59, splat(1u32 as u32)), v41);
							v98 = bsl_r(v95, v59, v42);
							(v40, v41, v42, v43, v44, v45, v46) = (v91, v97, v98, v88, v89, v87, v86);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v49 = bic_r(v25, v45);
				v50 = any(&v49);
				if v50 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v50 {
									if ((0u32 < a4)) {
										v107 = 0u32;
										'l25: loop {
											v108 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v49, a0, a1, a2, v107);
											i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v49, splat64(a6 as u64), a7, splat(v107 as u32), v108);
											if v50 {
												v128 = v107.wrapping_add(1u32);
												if v50 {
													if ((v128 < a4)) {
														v107 = v128;
														continue 'l25;
													} else {
														break 'b24;
													}
												} else {
													break 'b24;
												}
											} else {
												break 'b24;
											}
										}
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							}
							v111 = ((-1i64 as i32) as u32);
							v113 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v114 = mul_r(splat(4u32 as u32), a7);
							v118 = add64(splat64(a6 as u64), add64(splat64(v113 as u64), cat_w(v114, R([vdupq_n_u32(0); 1]))));
							v119 = (v111 as i32);
							{ let i = words1(v114); stj_u32(v49, splat(v119 as u32), |j| ((0u64.wrapping_add((v113 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i0455d095f42686bc(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v49, a6, a7, v119);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v105 = bsl_r(v49, splat(1u32 as u32), v44);
					v36 = v105;
					break 'b5;
				} else {
					v36 = v44;
					break 'b5;
				}
			}
		} else {
			v36 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v36;
}

