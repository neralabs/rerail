//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `plan_lines_list_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5054789a7f0c9ca5(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `text_byte`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50c446480e91a949(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: i32;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b3: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v9 = 0i32;
		v15 = add64(a0, splat64(36u64 as u64));
		v16 = lda_u32(v15, v0);
		v17 = add64(a0, splat64(32u64 as u64));
		v18 = lda_u32(v17, v0);
		v20 = ceq_r(v16, v18);
		v21 = and_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = add64(a0, splat64(24u64 as u64));
			v26 = i409deee3acdcbf1a(cx, fp.wrapping_add(1024), v21, a0, v24, add64(a0, splat64(28u64 as u64)));
			sta_u32(v17, v21, v26);
			sta_u32(v15, v21, splat(0u32 as u32));
			v29 = lda_u32(v17, v21);
			v31 = ceq_r(v29, splat(0u32 as u32));
			v32 = and_r(v21, v31);
			v33 = bic_r(v21, v32);
			v34 = lda_u32(v17, v33);
			v36 = ceq_r(v34, splat(4294967295u32 as u32));
			v37 = and_r(v33, v36);
			v38 = bsl_r(v37, splat((-2i64 as i32) as u32), splat((-1i64 as i32) as u32));
			v39 = orr_r(v32, v37);
			(v42, v43) = (v39, v38);
			break 'b3;
		} else {
			(v42, v43) = (v4, splat(v9 as u32));
			break 'b3;
		}
	}
	'b6: {
		v44 = bic_r(v0, v42);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(a0, splat64(28u64 as u64)), v44);
			v49 = lda_u32(v15, v44);
			sta_u32(v15, v44, add_r(v49, splat(1u32 as u32)));
			v56 = bsl_r(v44, and_r(R([{ let r = 0usize; vshlq_u32(v48.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v49).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32)), v43);
			v59 = v56;
			break 'b6;
		} else {
			v59 = v43;
			break 'b6;
		}
	}
	return v59;
}

/// `k0_walk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50c8a84c0067c599(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v112: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v177: R<2>;
	let mut v679: u64;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v289: R<2>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v300: bool;
	let mut v676: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v327: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v340: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v376: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v387: bool;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v360: R<2>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v400: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v424: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: i64;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v619: R<1>;
	let mut v620: u32;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: bool;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v473: bool;
	let mut v629: u32;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v508: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v630: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: bool;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: i64;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: bool;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: bool;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: i64;
	let mut v598: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: i64;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v646: R<2>;
	let mut v647: i64;
	let mut v650: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v541: R<1>;
	let mut v542: u32;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v663: u32;
	let mut v551: u32;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: bool;
	let mut v568: R<2>;
	let mut v569: i64;
	let mut v572: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: bool;
	let mut v585: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v53 = i8ad1afd8fd477af5(cx, fp.wrapping_add(6144), v1, a0, a2);
		v54 = v53;
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			v58 = if5e55ebf81d199cb(cx, fp.wrapping_add(6144), v55, a0, a1, a2, a3);
			(v61, v62) = (v55, v58);
			break 'b3;
		} else {
			(v61, v62) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v63 = bic_r(v1, v61);
		v64 = any(&v63);
		if v64 {
			'b9: {
				v66 = id09516735a995677(cx, fp.wrapping_add(7168), v63, a0, a2);
				v69 = cne_r(and_r(v66, splat(65535u32 as u32)), splat(21u32 as u32));
				v70 = and_r(v63, v69);
				v71 = any(&v70);
				if v71 {
					sta_u32(a3, v70, a2);
					v77 = bsl_r(v70, splat(4u32 as u32), v62);
					v78 = orr_r(v61, v70);
					(v81, v82) = (v78, v77);
					break 'b9;
				} else {
					(v81, v82) = (v61, v62);
					break 'b9;
				}
			}
			v83 = bic_r(v63, v81);
			v84 = any(&v83);
			if v84 {
				v86 = add64(a0, splat64(8u64 as u64));
				v87 = lda_u64(v86, v83);
				v88 = add64(a0, splat64(40u64 as u64));
				v89 = lda_u64(v86, v83);
				v90 = i397c3a4202f9063d(cx, fp.wrapping_add(7168), v83, v87, v88, v89, a2);
				(v93, v94, v95, v96) = (v83, v90, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v97 = any(&v93);
						if v97 {
							v107 = cne_r(v94, splat(4294967295u32 as u32));
							v108 = and_r(v93, v107);
							v109 = any(&v108);
							if v109 {
								v112 = id09516735a995677(cx, fp.wrapping_add(7168), v108, a0, v94);
								v117 = ceq_r(R([{ let r = 0usize; vshlq_u32(and_r(v112, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(26u32 as u32));
								v118 = and_r(v108, v117);
								v120 = ceq_r(v95, splat(0u32 as u32));
								v121 = bic_r(v118, v120);
								v123 = bsl_r(v118, bsl_r(v121, v96, v94), v96);
								v125 = bsl_r(v118, add_r(v95, splat(1u32 as u32)), v95);
								v126 = bic_r(v108, v81);
								v127 = any(&v126);
								if v127 {
									v130 = i01a2d4bcfe8745e1(cx, fp.wrapping_add(6144), v126, a0, a2, v94);
									(v93, v94, v95, v96) = (v126, v130, v125, v123);
									continue 'l12;
								} else {
									(v99, v100) = (v125, v123);
									break 'b17;
								}
							} else {
								(v99, v100) = (v95, v96);
								break 'b17;
							}
						} else {
							(v99, v100) = (v95, v96);
							break 'b17;
						}
					}
					'b22: {
						v102 = cne_r(v99, splat(1u32 as u32));
						v103 = and_r(v83, v102);
						v104 = any(&v103);
						if v104 {
							sta_u32(a3, v103, a2);
							v134 = bsl_r(v103, splat(5u32 as u32), v82);
							v135 = orr_r(v81, v103);
							(v138, v139) = (v135, v134);
							break 'b22;
						} else {
							(v138, v139) = (v81, v82);
							break 'b22;
						}
					}
					v140 = bic_r(v83, v138);
					v141 = any(&v140);
					if v141 {
						'b27: {
							v143 = ia0459935ea52d69b(cx, fp.wrapping_add(6144), v140, a0, v100, 29u32);
							v145 = cne_r(v143, splat(4294967295u32 as u32));
							v146 = and_r(v140, v145);
							v147 = any(&v146);
							if v147 {
								sta_u32(a3, v146, v100);
								v151 = bsl_r(v146, splat(6u32 as u32), v139);
								v152 = orr_r(v138, v146);
								(v155, v156) = (v152, v151);
								break 'b27;
							} else {
								(v155, v156) = (v138, v139);
								break 'b27;
							}
						}
						v157 = bic_r(v140, v155);
						v158 = any(&v157);
						if v158 {
							'b32: {
								v160 = ia0459935ea52d69b(cx, fp.wrapping_add(6144), v157, a0, a2, 28u32);
								v162 = cne_r(v160, splat(4294967295u32 as u32));
								v163 = and_r(v157, v162);
								v164 = any(&v163);
								if v164 {
									sta_u32(a3, v163, a2);
									v168 = bsl_r(v163, splat(7u32 as u32), v156);
									v169 = orr_r(v155, v163);
									(v172, v173) = (v169, v168);
									break 'b32;
								} else {
									(v172, v173) = (v155, v156);
									break 'b32;
								}
							}
							v174 = bic_r(v157, v172);
							v175 = any(&v174);
							if v175 {
								v177 = fla((fp as u64).wrapping_add(1792), 4);
								v679 = (fp as u64).wrapping_add(1792);
								v178 = i8de94bd2a21beb26(cx, fp.wrapping_add(6144), v174, a0, v100, v679, a3);
								v180 = cne_r(v178, splat(4294967295u32 as u32));
								v181 = and_r(v174, v180);
								v182 = bsl_r(v181, v178, v173);
								v183 = orr_r(v172, v181);
								v184 = bic_r(v174, v183);
								v185 = any(&v184);
								if v185 {
									'b39: {
										v188 = add64(a0, splat64(176u64 as u64));
										v189 = lda_u64(v188, v184);
										v190 = cat_w(a2, R([vdupq_n_u32(0); 1]));
										v191 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										i056d08dfd9d42bc1(cx, fp.wrapping_add(6144), v184, a1, 0u32, v189, v190, v191, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v193 = ia0459935ea52d69b(cx, fp.wrapping_add(6144), v184, a0, v100, 30u32);
										v195 = cne_r(v193, splat(4294967295u32 as u32));
										v196 = and_r(v184, v195);
										v197 = any(&v196);
										if v197 {
											v200 = iee02ace3db2f89a0(cx, fp.wrapping_add(6144), v196, a0, a1, a2, splat((-1i64 as i32) as u32), v193, a3);
											v202 = cne_r(v200, splat(4294967295u32 as u32));
											v203 = and_r(v196, v202);
											v204 = bsl_r(v203, v200, v182);
											v205 = orr_r(v183, v203);
											(v208, v209) = (v205, v204);
											break 'b39;
										} else {
											(v208, v209) = (v183, v182);
											break 'b39;
										}
									}
									v210 = bic_r(v184, v208);
									v211 = any(&v210);
									if v211 {
										v213 = ia0459935ea52d69b(cx, fp.wrapping_add(6144), v210, a0, a2, 27u32);
										v215 = ceq_r(v213, splat(4294967295u32 as u32));
										v216 = and_r(v210, v215);
										v217 = bsl_r(v216, splat(4294967295u32 as u32), v209);
										v218 = orr_r(v208, v216);
										v219 = bic_r(v210, v218);
										v220 = any(&v219);
										if v220 {
											'b46: {
												v223 = id09516735a995677(cx, fp.wrapping_add(7168), v219, a0, v213);
												v226 = cne_r(and_r(v223, splat(65535u32 as u32)), splat(23u32 as u32));
												v227 = and_r(v219, v226);
												v228 = any(&v227);
												if v228 {
													sta_u32(a3, v227, v213);
													v232 = bsl_r(v227, splat(8u32 as u32), v217);
													v233 = orr_r(v218, v227);
													(v236, v237) = (v233, v232);
													break 'b46;
												} else {
													(v236, v237) = (v218, v217);
													break 'b46;
												}
											}
											v238 = bic_r(v219, v236);
											v239 = any(&v238);
											if v239 {
												v241 = lda_u64(v86, v238);
												v242 = lda_u64(v86, v238);
												v243 = i397c3a4202f9063d(cx, fp.wrapping_add(7168), v238, v241, v88, v242, v213);
												(v246, v247, v248, v249, v250) = (v238, v243, v236, splat((0i64 as i32) as u32), v237);
												'l49: loop {
													'b54: {
														v251 = any(&v246);
														if v251 {
															v259 = cne_r(v247, splat(4294967295u32 as u32));
															v260 = and_r(v246, v259);
															v261 = any(&v260);
															if v261 {
																'b59: {
																	v264 = if7e830f4080e280d(cx, fp.wrapping_add(6144), v260, a0, v247);
																	v266 = ceq_r(v264, R([vdupq_n_u32(0); 1]));
																	v267 = and_r(v260, v266);
																	v268 = bic_r(v260, v267);
																	v269 = bic_r(v268, v248);
																	v270 = any(&v269);
																	if v270 {
																		'b60: {
																			v273 = id09516735a995677(cx, fp.wrapping_add(7168), v269, a0, v247);
																			v274 = and_r(v273, splat(65535u32 as u32));
																			v276 = ceq_r(v274, splat(25u32 as u32));
																			v277 = and_r(v269, v276);
																			v278 = bic_r(v269, v276);
																			v279 = any(&v277);
																			if v279 {
																				v289 = lda_u64(add64(a0, splat64(184u64 as u64)), v277);
																				v290 = ic6748a45e0914bd2(cx, fp.wrapping_add(6144), v277, a0, a1, a2, v249, v289, v247, a3);
																				v292 = cne_r(v290, splat(4294967295u32 as u32));
																				v293 = and_r(v277, v292);
																				v294 = bsl_r(v293, v290, v250);
																				v295 = orr_r(v248, v293);
																				(v298, v299) = (v294, v295);
																				break 'b60;
																			} else {
																				(v298, v299) = (v250, v248);
																				break 'b60;
																			}
																		}
																		'b67: {
																			v300 = any(&v278);
																			if v300 {
																				'b70: {
																					v303 = ceq_r(v274, splat(26u32 as u32));
																					v304 = and_r(v278, v303);
																					v305 = bic_r(v278, v303);
																					v306 = any(&v304);
																					if v306 {
																						'b71: {
																							v318 = ia0459935ea52d69b(cx, fp.wrapping_add(6144), v304, a0, v247, 33u32);
																							v320 = ceq_r(v318, splat(4294967295u32 as u32));
																							v321 = and_r(v304, v320);
																							v322 = any(&v321);
																							if v322 {
																								sta_u32(a3, v321, v247);
																								v330 = bsl_r(v321, splat(9u32 as u32), v298);
																								v331 = orr_r(v299, v321);
																								(v334, v335) = (v331, v330);
																								break 'b71;
																							} else {
																								(v334, v335) = (v299, v298);
																								break 'b71;
																							}
																						}
																						v336 = bic_r(v304, v267);
																						v337 = bic_r(v336, v334);
																						v338 = any(&v337);
																						if v338 {
																							'b83: {
																								v340 = id09516735a995677(cx, fp.wrapping_add(7168), v337, a0, v318);
																								v343 = cne_r(and_r(v340, splat(65535u32 as u32)), splat(25u32 as u32));
																								v344 = and_r(v337, v343);
																								v345 = any(&v344);
																								if v345 {
																									sta_u32(a3, v344, v318);
																									v349 = bsl_r(v344, splat(10u32 as u32), v335);
																									v350 = orr_r(v334, v344);
																									(v353, v354) = (v350, v349);
																									break 'b83;
																								} else {
																									(v353, v354) = (v334, v335);
																									break 'b83;
																								}
																							}
																							v355 = bic_r(v337, v267);
																							v356 = bic_r(v355, v353);
																							v357 = any(&v356);
																							if v357 {
																								v360 = lda_u64(add64(a0, splat64(192u64 as u64)), v356);
																								v361 = ic6748a45e0914bd2(cx, fp.wrapping_add(6144), v356, a0, a1, a2, v249, v360, v318, a3);
																								v363 = cne_r(v361, splat(4294967295u32 as u32));
																								v364 = and_r(v356, v363);
																								v365 = bsl_r(v364, v361, v354);
																								v366 = orr_r(v353, v364);
																								(v325, v326) = (v365, v366);
																								break 'b70;
																							} else {
																								(v325, v326) = (v354, v353);
																								break 'b70;
																							}
																						} else {
																							(v325, v326) = (v335, v334);
																							break 'b70;
																						}
																					} else {
																						(v325, v326) = (v298, v299);
																						break 'b70;
																					}
																				}
																				v327 = any(&v305);
																				if v327 {
																					'b82: {
																						v370 = ceq_r(v274, splat(27u32 as u32));
																						v371 = and_r(v305, v370);
																						v372 = bic_r(v305, v370);
																						v373 = any(&v371);
																						if v373 {
																							'b84: {
																								v376 = ia0459935ea52d69b(cx, fp.wrapping_add(6144), v371, a0, v247, 35u32);
																								v378 = ceq_r(v376, splat(4294967295u32 as u32));
																								v379 = and_r(v371, v378);
																								v380 = any(&v379);
																								if v380 {
																									sta_u32(a3, v379, v247);
																									v390 = bsl_r(v379, splat(11u32 as u32), v325);
																									v391 = orr_r(v326, v379);
																									(v394, v395) = (v391, v390);
																									break 'b84;
																								} else {
																									(v394, v395) = (v326, v325);
																									break 'b84;
																								}
																							}
																							v396 = bic_r(v371, v267);
																							v397 = bic_r(v396, v394);
																							v398 = any(&v397);
																							if v398 {
																								'b93: {
																									v400 = ia0459935ea52d69b(cx, fp.wrapping_add(6144), v397, a0, v247, 36u32);
																									v402 = ceq_r(v400, splat(4294967295u32 as u32));
																									v403 = bic_r(v397, v402);
																									v404 = any(&v403);
																									if v404 {
																										v407 = id09516735a995677(cx, fp.wrapping_add(7168), v403, a0, v400);
																										v409 = bsl_r(v403, and_r(v407, splat(65535u32 as u32)), splat(0u32 as u32));
																										v412 = v409;
																										break 'b93;
																									} else {
																										v412 = splat(0u32 as u32);
																										break 'b93;
																									}
																								}
																								'b96: {
																									v413 = ceq_r(v412, splat(31u32 as u32));
																									v415 = orr_r(v413, ceq_r(v412, splat(32u32 as u32)));
																									v416 = v415;
																									v417 = and_r(v397, v416);
																									v418 = any(&v417);
																									if v418 {
																										v420 = i46e3abf15aaaf2e4(cx, fp.wrapping_add(6144), v417, a0, v376);
																										v422 = lda_u64(add64(a0, splat64(216u64 as u64)), v417);
																										v424 = bsl_r(v417, eq64(v420, v422), v415);
																										v427 = v424;
																										break 'b96;
																									} else {
																										v427 = v415;
																										break 'b96;
																									}
																								}
																								'b101: {
																									v428 = v427;
																									v429 = and_r(v397, v428);
																									v430 = any(&v429);
																									if v430 {
																										'b102: {
																											v432 = ia0459935ea52d69b(cx, fp.wrapping_add(6144), v429, a0, v247, 34u32);
																											v434 = ceq_r(v432, splat(4294967295u32 as u32));
																											v435 = and_r(v429, v434);
																											v436 = any(&v435);
																											if v436 {
																												sta_u32(a3, v435, v247);
																												v448 = bsl_r(v435, splat(12u32 as u32), v395);
																												v449 = orr_r(v394, v435);
																												(v452, v453) = (v449, v448);
																												break 'b102;
																											} else {
																												(v452, v453) = (v394, v395);
																												break 'b102;
																											}
																										}
																										v454 = bic_r(v429, v267);
																										v455 = bic_r(v454, v452);
																										v456 = any(&v455);
																										if v456 {
																											'b114: {
																												v458 = v413;
																												v459 = and_r(v455, v458);
																												v460 = bic_r(v455, v458);
																												v461 = any(&v459);
																												if v461 {
																													'b117: {
																														v464 = ia0459935ea52d69b(cx, fp.wrapping_add(6144), v459, a0, v400, 39u32);
																														v466 = ceq_r(v464, splat(4294967295u32 as u32));
																														v467 = and_r(v459, v466);
																														v468 = any(&v467);
																														if v468 {
																															sta_u32(a3, v467, v400);
																															v476 = bsl_r(v467, splat(16u32 as u32), v453);
																															v477 = orr_r(v452, v467);
																															(v480, v481) = (v477, v476);
																															break 'b117;
																														} else {
																															(v480, v481) = (v452, v453);
																															break 'b117;
																														}
																													}
																													v482 = bic_r(v459, v267);
																													v483 = bic_r(v482, v480);
																													v484 = any(&v483);
																													if v484 {
																														v486 = lda_u64(v188, v483);
																														v487 = sx64(v249);
																														v488 = ((-1i64 as i32) as i64);
																														v490 = lda_u64(add64(a0, splat64(208u64 as u64)), v483);
																														v491 = i46e3abf15aaaf2e4(cx, fp.wrapping_add(6144), v483, a0, v464);
																														i056d08dfd9d42bc1(cx, fp.wrapping_add(6144), v483, a1, 1u32, v486, v190, v487, splat64(v488 as u64), v490, v491);
																														v493 = ia0459935ea52d69b(cx, fp.wrapping_add(6144), v483, a0, v400, 30u32);
																														v495 = cne_r(v493, splat(4294967295u32 as u32));
																														v496 = and_r(v483, v495);
																														v497 = any(&v496);
																														if v497 {
																															v500 = iee02ace3db2f89a0(cx, fp.wrapping_add(6144), v496, a0, a1, a2, v249, v493, a3);
																															v502 = cne_r(v500, splat(4294967295u32 as u32));
																															v503 = and_r(v496, v502);
																															v504 = bsl_r(v503, v500, v481);
																															v505 = orr_r(v480, v503);
																															(v471, v472) = (v504, v505);
																															break 'b114;
																														} else {
																															(v471, v472) = (v481, v480);
																															break 'b114;
																														}
																													} else {
																														(v471, v472) = (v481, v480);
																														break 'b114;
																													}
																												} else {
																													(v471, v472) = (v453, v452);
																													break 'b114;
																												}
																											}
																											'b125: {
																												v473 = any(&v460);
																												if v473 {
																													'b130: {
																														v508 = ia0459935ea52d69b(cx, fp.wrapping_add(6144), v460, a0, v400, 35u32);
																														v510 = ceq_r(v508, splat(4294967295u32 as u32));
																														v511 = and_r(v460, v510);
																														v512 = any(&v511);
																														if v512 {
																															sta_u32(a3, v511, v400);
																															v522 = bsl_r(v511, splat(17u32 as u32), v471);
																															v523 = orr_r(v472, v511);
																															(v526, v527) = (v523, v522);
																															break 'b130;
																														} else {
																															(v526, v527) = (v472, v471);
																															break 'b130;
																														}
																													}
																													v528 = bic_r(v460, v267);
																													v529 = bic_r(v528, v526);
																													v530 = any(&v529);
																													if v530 {
																														v532 = lda_u64(v188, v529);
																														v533 = sx64(v249);
																														v534 = ((-1i64 as i32) as i64);
																														v536 = lda_u64(add64(a0, splat64(208u64 as u64)), v529);
																														v537 = i46e3abf15aaaf2e4(cx, fp.wrapping_add(6144), v529, a0, v508);
																														i056d08dfd9d42bc1(cx, fp.wrapping_add(6144), v529, a1, 1u32, v532, v190, v533, splat64(v534 as u64), v536, v537);
																														if v530 {
																															(v541, v542, v543, v544) = (v529, 0u32, v527, v526);
																															'l141: loop {
																																'b148: {
																																	if ((v542 == 0u32)) {
																																		v551 = 34u32;
																																		break 'b148;
																																	} else {
																																		v551 = 36u32;
																																		break 'b148;
																																	}
																																}
																																'b153: {
																																	v552 = ia0459935ea52d69b(cx, fp.wrapping_add(6144), v541, a0, v400, v551);
																																	v554 = ceq_r(v552, splat(4294967295u32 as u32));
																																	v555 = and_r(v541, v554);
																																	v556 = any(&v555);
																																	if v556 {
																																		sta_u32(a3, v555, v400);
																																		v559 = bsl_r(v555, splat(18u32 as u32), v543);
																																		v560 = orr_r(v544, v555);
																																		(v563, v564) = (v560, v559);
																																		break 'b153;
																																	} else {
																																		(v563, v564) = (v544, v543);
																																		break 'b153;
																																	}
																																}
																																'b156: {
																																	v565 = bic_r(v541, v563);
																																	v566 = any(&v565);
																																	if v566 {
																																		v568 = lda_u64(v188, v565);
																																		v569 = (v542 as i64);
																																		i056d08dfd9d42bc1(cx, fp.wrapping_add(6144), v565, a1, 2u32, v568, v190, v533, splat64(v534 as u64), splat64(v569 as u64), cat_w(v552, R([vdupq_n_u32(0); 1])));
																																		v572 = i846b89052cf96c1d(cx, fp.wrapping_add(6144), v565, a0, a1, v552, a3);
																																		v574 = cne_r(v572, splat(4294967295u32 as u32));
																																		v575 = and_r(v565, v574);
																																		v576 = bsl_r(v575, v572, v564);
																																		v577 = orr_r(v563, v575);
																																		(v580, v581) = (v577, v576);
																																		break 'b156;
																																	} else {
																																		(v580, v581) = (v563, v564);
																																		break 'b156;
																																	}
																																}
																																v582 = bic_r(v541, v580);
																																v583 = any(&v582);
																																if v583 {
																																	v585 = v542.wrapping_add(1u32);
																																	if v583 {
																																		if ((v585 < 2u32)) {
																																			(v541, v542, v543, v544) = (v582, v585, v581, v580);
																																			continue 'l141;
																																		} else {
																																			(v515, v516) = (v580, v581);
																																			break 'b125;
																																		}
																																	} else {
																																		(v515, v516) = (v580, v581);
																																		break 'b125;
																																	}
																																} else {
																																	(v515, v516) = (v580, v581);
																																	break 'b125;
																																}
																															}
																														} else {
																															(v515, v516) = (v526, v527);
																															break 'b125;
																														}
																													} else {
																														(v515, v516) = (v526, v527);
																														break 'b125;
																													}
																												} else {
																													(v515, v516) = (v472, v471);
																													break 'b125;
																												}
																											}
																											v517 = bic_r(v455, v267);
																											v518 = bic_r(v517, v515);
																											v519 = any(&v518);
																											if v519 {
																												v593 = lda_u64(v188, v518);
																												v594 = sx64(v249);
																												v595 = ((-1i64 as i32) as i64);
																												i056d08dfd9d42bc1(cx, fp.wrapping_add(6144), v518, a1, 2u32, v593, v190, v594, splat64(v595 as u64), splat64(v595 as u64), cat_w(v432, R([vdupq_n_u32(0); 1])));
																												v598 = i846b89052cf96c1d(cx, fp.wrapping_add(6144), v518, a0, a1, v432, a3);
																												v600 = cne_r(v598, splat(4294967295u32 as u32));
																												v601 = and_r(v518, v600);
																												v602 = bsl_r(v601, v598, v516);
																												v603 = orr_r(v515, v601);
																												v604 = bic_r(v518, v603);
																												v606 = bsl_r(v604, add_r(v249, splat((1i64 as i32) as u32)), v249);
																												v607 = orr_r(v267, v604);
																												(v439, v440, v441, v442) = (v607, v603, v606, v602);
																												break 'b101;
																											} else {
																												(v439, v440, v441, v442) = (v267, v515, v249, v516);
																												break 'b101;
																											}
																										} else {
																											(v439, v440, v441, v442) = (v267, v452, v249, v453);
																											break 'b101;
																										}
																									} else {
																										(v439, v440, v441, v442) = (v267, v394, v249, v395);
																										break 'b101;
																									}
																								}
																								v443 = bic_r(v397, v439);
																								v444 = bic_r(v443, v440);
																								v445 = any(&v444);
																								if v445 {
																									v610 = lda_u64(v188, v444);
																									v611 = sx64(v441);
																									v612 = ((-1i64 as i32) as i64);
																									v614 = lda_u64(add64(a0, splat64(200u64 as u64)), v444);
																									v615 = i46e3abf15aaaf2e4(cx, fp.wrapping_add(6144), v444, a0, v376);
																									i056d08dfd9d42bc1(cx, fp.wrapping_add(6144), v444, a1, 1u32, v610, v190, v611, splat64(v612 as u64), v614, v615);
																									if v445 {
																										(v619, v620, v621, v622) = (v444, 0u32, v442, v440);
																										'l111: loop {
																											'b120: {
																												if ((v620 == 0u32)) {
																													v629 = 34u32;
																													break 'b120;
																												} else {
																													v629 = 36u32;
																													break 'b120;
																												}
																											}
																											'b133: {
																												v630 = ia0459935ea52d69b(cx, fp.wrapping_add(6144), v619, a0, v247, v629);
																												v632 = ceq_r(v630, splat(4294967295u32 as u32));
																												v633 = and_r(v619, v632);
																												v634 = any(&v633);
																												if v634 {
																													sta_u32(a3, v633, v247);
																													v637 = bsl_r(v633, splat(12u32 as u32), v621);
																													v638 = orr_r(v622, v633);
																													(v641, v642) = (v638, v637);
																													break 'b133;
																												} else {
																													(v641, v642) = (v622, v621);
																													break 'b133;
																												}
																											}
																											'b140: {
																												v643 = bic_r(v619, v641);
																												v644 = any(&v643);
																												if v644 {
																													v646 = lda_u64(v188, v643);
																													v647 = (v620 as i64);
																													i056d08dfd9d42bc1(cx, fp.wrapping_add(6144), v643, a1, 2u32, v646, v190, v611, splat64(v612 as u64), splat64(v647 as u64), cat_w(v630, R([vdupq_n_u32(0); 1])));
																													v650 = i846b89052cf96c1d(cx, fp.wrapping_add(6144), v643, a0, a1, v630, a3);
																													v652 = cne_r(v650, splat(4294967295u32 as u32));
																													v653 = and_r(v643, v652);
																													v654 = bsl_r(v653, v650, v642);
																													v655 = orr_r(v641, v653);
																													(v658, v659) = (v655, v654);
																													break 'b140;
																												} else {
																													(v658, v659) = (v641, v642);
																													break 'b140;
																												}
																											}
																											v660 = bic_r(v619, v658);
																											v661 = any(&v660);
																											if v661 {
																												v663 = v620.wrapping_add(1u32);
																												if v661 {
																													if ((v663 < 2u32)) {
																														(v619, v620, v621, v622) = (v660, v663, v659, v658);
																														continue 'l111;
																													} else {
																														(v383, v384, v385, v386) = (v439, v659, v658, v441);
																														break 'b82;
																													}
																												} else {
																													(v383, v384, v385, v386) = (v439, v659, v658, v441);
																													break 'b82;
																												}
																											} else {
																												(v383, v384, v385, v386) = (v439, v659, v658, v441);
																												break 'b82;
																											}
																										}
																									} else {
																										(v383, v384, v385, v386) = (v439, v442, v440, v441);
																										break 'b82;
																									}
																								} else {
																									(v383, v384, v385, v386) = (v439, v442, v440, v441);
																									break 'b82;
																								}
																							} else {
																								(v383, v384, v385, v386) = (v267, v395, v394, v249);
																								break 'b82;
																							}
																						} else {
																							(v383, v384, v385, v386) = (v267, v325, v326, v249);
																							break 'b82;
																						}
																					}
																					v387 = any(&v372);
																					if v387 {
																						sta_u32(a3, v372, v247);
																						v672 = bsl_r(v372, splat(13u32 as u32), v384);
																						v673 = orr_r(v385, v372);
																						(v309, v310, v311, v312) = (v383, v673, v386, v672);
																						break 'b67;
																					} else {
																						(v309, v310, v311, v312) = (v383, v385, v386, v384);
																						break 'b67;
																					}
																				} else {
																					(v309, v310, v311, v312) = (v267, v326, v249, v325);
																					break 'b67;
																				}
																			} else {
																				(v309, v310, v311, v312) = (v267, v299, v249, v298);
																				break 'b67;
																			}
																		}
																		v313 = bic_r(v269, v309);
																		v314 = bic_r(v313, v310);
																		v316 = bsl_r(v314, add_r(v311, splat((1i64 as i32) as u32)), v311);
																		(v282, v283, v284) = (v310, v316, v312);
																		break 'b59;
																	} else {
																		(v282, v283, v284) = (v248, v249, v250);
																		break 'b59;
																	}
																}
																v285 = bic_r(v260, v282);
																v286 = any(&v285);
																if v286 {
																	v676 = i01a2d4bcfe8745e1(cx, fp.wrapping_add(6144), v285, a0, v213, v247);
																	(v246, v247, v248, v249, v250) = (v285, v676, v282, v283, v284);
																	continue 'l49;
																} else {
																	(v253, v254) = (v282, v284);
																	break 'b54;
																}
															} else {
																(v253, v254) = (v248, v250);
																break 'b54;
															}
														} else {
															(v253, v254) = (v248, v250);
															break 'b54;
														}
													}
													v255 = bic_r(v238, v253);
													v256 = bsl_r(v255, splat(4294967295u32 as u32), v254);
													v74 = v256;
													break 'b8;
												}
											} else {
												v74 = v237;
												break 'b8;
											}
										} else {
											v74 = v217;
											break 'b8;
										}
									} else {
										v74 = v209;
										break 'b8;
									}
								} else {
									v74 = v182;
									break 'b8;
								}
							} else {
								v74 = v173;
								break 'b8;
							}
						} else {
							v74 = v156;
							break 'b8;
						}
					} else {
						v74 = v139;
						break 'b8;
					}
				}
			} else {
				v74 = v82;
				break 'b8;
			}
		} else {
			v74 = v62;
			break 'b8;
		}
	}
	return v74;
}

/// `clif_rows_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i518cbfeb7a5c6e70(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v69: bool;
	let mut v88: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v95: bool;
	let mut v102: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v100: R<1>;
	let mut v123: bool;
	let mut v128: R<1>;
	'b5: {
		v6 = k;
		v24 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v28 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v30 = and_r(clt_r(a2, v24), splat(1));
		v37 = cne_r(and_r(and_r(v30, and_r(clt_r(splat(a3 as u32), v28), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
		v38 = and_r(v6, v37);
		v39 = bic_r(v6, v37);
		v40 = any(&v38);
		if v40 {
			'b8: {
				v42 = i0db57ace25c68b7e(cx, fp.wrapping_add(6144), v38, a0, a1, a2, a3);
				v43 = bsl_r(v38, v42, splat(0u32 as u32));
				v44 = add_r(a1, splat(24u32 as u32));
				v47 = lda_u32_o(add64(a0, cat_w(v44, R([vdupq_n_u32(0); 1]))), v38);
				v49 = v47;
				v51 = and_r(v44, splat(((18446744073709551608u64 as u32)) as u32));
				v53 = add_r(v51, mul_r(v49, splat(8u32 as u32)));
				v58 = lda_u32_o(add64(a0, cat_w(add_r(v53, splat(a3.wrapping_mul(776u32) as u32)), R([vdupq_n_u32(0); 1]))), v38);
				v62 = cne_r(and_r(ceq_r(v58, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v63 = and_r(v38, v62);
				v64 = bic_r(v38, v62);
				v65 = any(&v63);
				if v65 {
					'b11: {
						v71 = lo::<1, 2>(a4);
						v72 = cat_w(v43, R([vdupq_n_u32(0); 1]));
						v73 = cat_w(v71, R([vdupq_n_u32(0); 1]));
						v81 = bsl_r(v63, ceq_r(and_r((lo::<1, 2>(and_r(add64(a0, v72), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v82 = and_r(v63, v81);
						v83 = bic_r(v63, v81);
						v84 = any(&v82);
						if v84 {
							sta_u32_o(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 1]))), v82, v71);
							break 'b11;
						} else {
							break 'b11;
						}
					}
					'b20: {
						v95 = any(&v83);
						if v95 {
							i5f904caf982d3e3f(cx, fp.wrapping_add(7680), v83, a0, v72, v73, 32u32);
							break 'b20;
						} else {
							break 'b20;
						}
					}
					v100 = bsl_r(v63, splat(1u32 as u32), splat(0u32 as u32));
					v87 = v100;
					break 'b8;
				} else {
					v87 = splat(0u32 as u32);
					break 'b8;
				}
			}
			'b19: {
				v88 = any(&v64);
				if v88 {
					'b21: {
						v102 = cat_w(v43, R([vdupq_n_u32(0); 1]));
						v109 = bsl_r(v64, ceq_r((lo::<1, 2>(and_r(add64(a0, v102), splat64(7u64 as u64)))), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v110 = and_r(v64, v109);
						v111 = bic_r(v64, v109);
						v112 = any(&v110);
						if v112 {
							sta_u64_o(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 1]))), v110, a4);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					'b24: {
						v123 = any(&v111);
						if v123 {
							i5f904caf982d3e3f(cx, fp.wrapping_add(7680), v111, a0, v102, a4, 64u32);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v128 = bsl_r(v64, splat(1u32 as u32), v87);
					v115 = v128;
					break 'b19;
				} else {
					v115 = v87;
					break 'b19;
				}
			}
			v116 = bsl_r(v38, v115, splat(0u32 as u32));
			v68 = v116;
			break 'b5;
		} else {
			v68 = splat(0u32 as u32);
			break 'b5;
		}
	}
	'b14: {
		v69 = any(&v39);
		if v69 {
			{ let mut b = bits(&v39); if b != 0 { let a = l64(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
			v134 = bsl_r(v39, splat(0u32 as u32), v68);
			v137 = v134;
			break 'b14;
		} else {
			v137 = v68;
			break 'b14;
		}
	}
	return v137;
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5198948c27d145d8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: i32;
	let mut v20: i64;
	let mut v23: i32;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = (0i64 as i32);
			break 'b3;
		} else {
			v20 = ((a2 as i64)).wrapping_sub(v13);
			v23 = (v20.checked_div(((a4 as i64))).unwrap_or(0) as i32);
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned(v25);
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `ord_rank`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51a510a4c538a13b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v24: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	v1 = k;
	v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v12 = and_r(a2, splat(((!63u32)) as u32));
	v13 = add_r(v12, splat(64u32 as u32));
	v15 = clt_r(v13, splat(a1 as u32));
	v16 = bic_r(v1, v15);
	v17 = bsl_r(v16, splat(a1 as u32), v13);
	(v19, v20, v21) = (v1, v12, v12);
	'l1: loop {
		'b6: {
			v22 = any(&v19);
			if v22 {
				v27 = clt_r(v20, v17);
				v28 = and_r(v19, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v20, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = add_r(splat(v10 as u32), v20);
							v40 = i5fba6e3e761c8955(cx, fp.wrapping_add(10240), v34, a0, v38, add_r(splat(v10 as u32), a2));
							v41 = bsl_r(v34, v40, v32);
							v44 = v41;
							break 'b9;
						} else {
							v44 = v32;
							break 'b9;
						}
					}
					v45 = v44;
					v46 = bic_r(v28, v45);
					v49 = bsl_r(v28, add_r(v21, bsl_r(v46, splat(0u32 as u32), splat(1u32 as u32))), v21);
					if v29 {
						v51 = add_r(v20, splat(1u32 as u32));
						(v19, v20, v21) = (v28, v51, v49);
						continue 'l1;
					} else {
						v24 = v49;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51a5faa10482f3c5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	v3 = k;
	v13 = ie71f750a7040a1c6(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 3u32);
	v15 = ia49072bc4a784a84(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 4u32, R([{ let r = 0usize; vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))) }]));
	v20 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(4096), v3, a0, v15, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), v13), 8u32);
	v22 = cge_r(v13, splat(8u32 as u32));
	v23 = bic_r(v3, v22);
	v24 = (!0u64);
	return and_r(v20, bsl_w(v23, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v13, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v24 as u64)));
}

/// `chains_place_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51f63c08918a1b2b(cx: Cx) {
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
	i7983ebb38ab96d4a(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5226601468a40f67(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v11: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v34: bool;
	let mut v40: R<2>;
	'b3: {
		v0 = k;
		v11 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v14 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
		v15 = add_r(splat(376u32 as u32), a2);
		v18 = ldg_u8_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v21 = cne_r(v18, splat(0u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			sta_u64_o(add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v22, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v34 = any(&v23);
	if v34 {
		v40 = add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]))));
		sta_u32_o(v40, v23, (lo::<1, 2>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `consolidate_place_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52a5a0ad2e8aad98(cx: Cx) {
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
	i1cee892da60257b2(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_reads_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52b4a07ff3b4ea73(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: u32;
	let mut v17: R<1>;
	let mut v20: R<1>;
	'b3: {
		v2 = k;
		v6 = (((a0.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v8 = eq64(a1, splat64(((v6 as i64)) as u64));
		v9 = v8;
		v10 = bic_r(v2, v9);
		v11 = any(&v10);
		if v11 {
			v14 = (((a0.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v17 = bsl_r(v10, eq64(a1, splat64(((v14 as i64)) as u64)), v8);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v8;
			break 'b3;
		}
	}
	return v20;
}

/// `parts_seal`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i530c6895e3f596a0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: u32;
	let mut v31: u32;
	let mut v35: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v44: u32;
	let mut v45: bool;
	let mut v48: bool;
	let mut v141: u32;
	let mut v142: R<1>;
	let mut v51: u32;
	let mut v147: bool;
	let mut v144: R<1>;
	let mut v54: u32;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v169: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: u64;
	let mut v177: u64;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v138: u32;
	let mut v185: R<2>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v203: u64;
	let mut v208: u64;
	let mut v65: bool;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v200: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v81: R<1>;
	let mut v87: R<1>;
	let mut v85: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v94: R<1>;
	let mut v130: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v124: R<1>;
	'b3: {
		v4 = k;
		v17 = ceq_r(a2, splat(0u32 as u32));
		v18 = and_r(v4, v17);
		v19 = any(&v18);
		if v19 {
			(((a4.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a1);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b7: {
		v27 = (((a4.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((1u32 < v27)) {
			v31 = 1u32;
			'l6: loop {
				v32 = v31.wrapping_shl(1u32 as u32);
				v33 = any(&v4);
				if v33 {
					if ((v32 < v27)) {
						v31 = v32;
						continue 'l6;
					} else {
						v35 = v32;
						break 'b7;
					}
				} else {
					v35 = v32;
					break 'b7;
				}
			}
		} else {
			v35 = 1u32;
			break 'b7;
		}
	}
	v44 = 2u32;
	'l10: loop {
		'b17: {
			v45 = any(&v4);
			if v45 {
				v48 = ((v44 <= v35));
				if v48 {
					'b24: {
						v51 = v44.wrapping_shr(1u32 as u32);
						if v45 {
							if ((v51 > 0u32)) {
								v54 = v51;
								'l28: loop {
									(v63, v64) = (v4, a2);
									'l35: loop {
										'b43: {
											v65 = any(&v63);
											if v65 {
												v70 = clt_r(v64, splat(v35.checked_div(2u32).unwrap_or(0) as u32));
												v71 = and_r(v63, v70);
												v72 = any(&v71);
												if v72 {
													'b48: {
														v75 = bsl_r(v71, { let w0 = words1(v64); let w1 = words1(splat(v54 as u32)); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
														v76 = bsl_r(v71, { let w0 = words1(v64); let w1 = words1(splat(v54 as u32)); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
														v77 = (v54 == v51);
														if v77 {
															v81 = add_r(mul_r(v75, splat(v44 as u32)), v76);
															v87 = v81;
															break 'b48;
														} else {
															v85 = add_r(mul_r(mul_r(v75, splat(2u32 as u32)), splat(v54 as u32)), v76);
															v87 = v85;
															break 'b48;
														}
													}
													'b54: {
														if v77 {
															v92 = sub_r(sub_r(add_r(mul_r(v75, splat(v44 as u32)), splat(v44 as u32)), splat(1u32 as u32)), v76);
															v96 = v92;
															break 'b54;
														} else {
															v94 = add_r(v87, splat(v54 as u32));
															v96 = v94;
															break 'b54;
														}
													}
													'b63: {
														v98 = cge_r(v96, splat(v27 as u32));
														v99 = and_r(v71, v98);
														v100 = bic_r(v71, v99);
														v101 = any(&v100);
														if v101 {
															v104 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v87));
															v106 = add64(splat64(a0 as u64), cat_w(v104, R([vdupq_n_u32(0); 1])));
															v107 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v100, v104), 1);
															v109 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v96));
															v111 = add64(splat64(a0 as u64), cat_w(v109, R([vdupq_n_u32(0); 1])));
															v112 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v100, v109), 1);
															v114 = lt64s(v112, v107);
															v115 = and_r(v100, v114);
															v116 = any(&v115);
															if v116 {
																{ let i = words1(v104); stj_u64(v115, v112, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																{ let i = words1(v109); stj_u64(v115, v107, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																break 'b63;
															} else {
																break 'b63;
															}
														} else {
															break 'b63;
														}
													}
													if v72 {
														v124 = add_r(v64, splat(a3 as u32));
														(v63, v64) = (v71, v124);
														continue 'l35;
													} else {
														break 'b43;
													}
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										}
										'b49: {
											if v45 {
												break 'b49;
											} else {
												break 'b49;
											}
										}
										if v45 {
											v130 = v54.wrapping_shr(1u32 as u32);
											if v45 {
												if ((v130 > 0u32)) {
													v54 = v130;
													continue 'l28;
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
								}
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
					if v45 {
						v138 = v44.wrapping_shl(1u32 as u32);
						v44 = v138;
						continue 'l10;
					} else {
						(v141, v142) = (0u32, splat(0u32 as u32));
						break 'b17;
					}
				} else {
					(v141, v142) = (0u32, splat(0u32 as u32));
					break 'b17;
				}
			} else {
				(v141, v142) = (0u32, splat(0u32 as u32));
				break 'b17;
			}
		}
		'l17: loop {
			'b27: {
				if v45 {
					v147 = ((v141 < v27));
					if v147 {
						'b36: {
							v150 = add_r(splat(v141 as u32), a2);
							v151 = clt_r(v150, splat(v27 as u32));
							v152 = v151;
							v153 = and_r(v4, v152);
							v154 = bic_r(v4, v152);
							v156 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v150));
							v159 = ld_u64(base_on(&v153, 0u64.wrapping_add((a0 as u64))), ix_on(v153, v156), 1);
							v160 = bsl_w(v154, splat64((0i64 as i64) as u64), v159);
							v161 = ceq_r(v150, splat(0u32 as u32));
							v162 = v161;
							v163 = bic_r(v153, v162);
							v166 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v150, splat(1u32 as u32))));
							v169 = ld_u64(base_on(&v163, 0u64.wrapping_add((a0 as u64))), ix_on(v163, v166), 1);
							v173 = and_r(v151, orr_r(v161, ne64(v169, v160)));
							v174 = bic_r(v4, v173);
							v175 = bsl_r(v174, splat(0u32 as u32), splat(1u32 as u32));
							v176 = (fp as u64).wrapping_add(3840);
							v177 = (fp as u64).wrapping_add(8192);
							icabe9f72f5ce9c33(cx, fp.wrapping_add(5120), v4, v175, a2, a3, a4, v176.wrapping_sub(v177));
							v181 = and_r(v4, v173);
							v182 = any(&v181);
							if v182 {
								v185 = fla((fp as u64).wrapping_add(3840), 8);
								v186 = ld_u32(((fp as u64).wrapping_add(3840)) as *const u8, iota(0), 8);
								v189 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(v142, v186)));
								{ let i = words1(v189); stj_u64(v181, v160, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b36;
							} else {
								break 'b36;
							}
						}
						v195 = fla((fp as u64).wrapping_add(3844), 8);
						v196 = ld_u32(((fp as u64).wrapping_add(3844)) as *const u8, iota(0), 8);
						v197 = add_r(v142, v196);
						if v45 {
							v200 = v141.wrapping_add(a3);
							(v141, v142) = (v200, v197);
							continue 'l17;
						} else {
							v144 = v197;
							break 'b27;
						}
					} else {
						v144 = v142;
						break 'b27;
					}
				} else {
					v144 = v142;
					break 'b27;
				}
			}
			if v19 {
				v203 = a0.wrapping_add(320u64);
				(((v203 as u64)) as *mut u64).write_unaligned((l64(cat_w(add_r(splat(16u32 as u32), mul_r(splat(8u32 as u32), v144)), R([vdupq_n_u32(0); 1])))[last(&v18)] as u64));
				v208 = a0.wrapping_add(328u64);
				(((v208 as u64)) as *mut u64).write_unaligned((l64(cat_w(v144, R([vdupq_n_u32(0); 1])))[last(&v18)] as u64));
				return v144;
			} else {
				return v144;
			}
		}
	}
}

/// `po_waits_on`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5340475d065cbe7a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: bool, a5: R<1>, a6: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v30: R<1>;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v140: u32;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: u32;
	v4 = k;
	v13 = R([vdupq_n_u32(0); 1]);
	v20 = false;
	(v22, v23, v24, v25) = (v4, 0u32, v13, splat(if v20 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v34 = lda_u32(add64(a1, splat64(52u64 as u64)), v22);
				v36 = clt_r(splat(v23 as u32), v34);
				v37 = and_r(v22, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = ceq_r(splat(v23 as u32), a2);
						v42 = v41;
						v43 = bic_r(v37, v42);
						if a4 {
							v46 = (v23 as u64);
							v50 = bsl_r(v43, eq64(and_r(shr64(a3, (v46 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)), splat(if a4 { u32::MAX } else { 0 }));
							v53 = v50;
							break 'b9;
						} else {
							v53 = splat(if a4 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					'b12: {
						v54 = orr_r(v41, v53);
						v55 = v54;
						v56 = bic_r(v37, v55);
						v57 = any(&v56);
						if v57 {
							v59 = i592c348af5638413(cx, fp.wrapping_add(11776), v56, a0, a1, splat(v23 as u32));
							v61 = bsl_r(v56, ceq_r(v59, R([vdupq_n_u32(0); 1])), v54);
							v64 = v61;
							break 'b12;
						} else {
							v64 = v54;
							break 'b12;
						}
					}
					'b17: {
						v65 = v64;
						v66 = and_r(v37, v65);
						v67 = bic_r(v37, v66);
						v68 = bic_r(v67, v24);
						v69 = any(&v68);
						if v69 {
							'b18: {
								v71 = a5;
								v72 = and_r(v68, v71);
								v73 = any(&v72);
								if v73 {
									v82 = lda_u32(add64(a0, splat64(180u64 as u64)), v72);
									v84 = lda_u64(add64(a1, splat64(24u64 as u64)), v72);
									v86 = lda_u64(add64(a1, splat64(32u64 as u64)), v72);
									v87 = ic588802e38dbb1e8(cx, fp.wrapping_add(21504), v72, a0, v84, v86, splat(v23 as u32));
									v88 = id8d8d095ff8afe34(cx, fp.wrapping_add(21504), v72, a0, v82, v87, splat(5u32 as u32));
									v90 = eq64(v88, a6);
									v91 = and_r(v72, v90);
									v92 = bsl_r(v91, splat(if true { u32::MAX } else { 0 }), v25);
									v93 = orr_r(v24, v91);
									v94 = bic_r(v72, v66);
									v95 = bic_r(v94, v93);
									v96 = orr_r(v66, v95);
									(v99, v100, v101) = (v96, v93, v92);
									break 'b18;
								} else {
									(v99, v100, v101) = (v66, v24, v25);
									break 'b18;
								}
							}
							v102 = bic_r(v68, v99);
							v103 = bic_r(v102, v100);
							v104 = any(&v103);
							if v104 {
								v106 = ib207db552624c7bd(cx, fp.wrapping_add(11776), v103, a0, a1, splat(v23 as u32));
								(v109, v110, v111, v112) = (v103, 0u32, v101, v100);
								'l23: loop {
									v113 = any(&v109);
									if v113 {
										v116 = clt_r(splat(v110 as u32), v106);
										v117 = and_r(v109, v116);
										v118 = any(&v117);
										if v118 {
											v121 = fla((fp as u64).wrapping_add(11008), 8);
											v122 = ic3ccd915091ec3d4(cx, fp.wrapping_add(11776), v117, a0, a1, splat(v23 as u32), v110, v121);
											v123 = ceq_r(v122, splat(1u32 as u32));
											v124 = v123;
											v125 = and_r(v117, v124);
											v126 = ld64n((fp as u64).wrapping_add(11008) as u64);
											v129 = and_r(v123, eq64(v126, a6));
											v130 = and_r(v117, v129);
											v131 = bsl_r(v130, splat(if true { u32::MAX } else { 0 }), v111);
											v132 = orr_r(v112, v130);
											v133 = bic_r(v117, v132);
											v134 = any(&v133);
											if v134 {
												v137 = v110.wrapping_add(1u32);
												(v109, v110, v111, v112) = (v133, v137, v131, v132);
												continue 'l23;
											} else {
												(v76, v77) = (v132, v131);
												break 'b17;
											}
										} else {
											(v76, v77) = (v112, v111);
											break 'b17;
										}
									} else {
										(v76, v77) = (v112, v111);
										break 'b17;
									}
								}
							} else {
								(v76, v77) = (v100, v101);
								break 'b17;
							}
						} else {
							(v76, v77) = (v24, v25);
							break 'b17;
						}
					}
					v78 = bic_r(v37, v76);
					v79 = any(&v78);
					if v79 {
						v140 = v23.wrapping_add(1u32);
						(v22, v23, v24, v25) = (v78, v140, v76, v77);
						continue 'l1;
					} else {
						(v28, v29) = (v76, v77);
						break 'b6;
					}
				} else {
					(v28, v29) = (v24, v25);
					break 'b6;
				}
			} else {
				(v28, v29) = (v24, v25);
				break 'b6;
			}
		}
		v30 = bic_r(v4, v28);
		return bsl_r(v30, splat(if false { u32::MAX } else { 0 }), v29);
	}
}

/// `wv_counts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5361ec7f980dc932(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	'b3: {
		v1 = k;
		v15 = i475c7a9cc94008ae(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3, a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v18);
			v29 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v22, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v18);
			v30 = i175e70350fa30a40(cx, fp.wrapping_add(2048), v18, a0, v29, splat(a4 as u32));
			v34 = lda_u32_o(add64(a0, cat_w(add_r(v30, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v18);
			v38 = bsl_r(v18, ceq_r(cne_r(and_r(v34, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), v16);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v16;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v53 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v44);
			v54 = bsl_r(v44, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `order_open`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5368ebf5ea444791(cx: Cx) {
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
	i90ea7999fe47a8e9(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `pcol_whole`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i539199b3b841de67(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v10: i64;
	let mut v23: i64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: i64;
	let mut v21: i64;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = if0d75ac059785aa6(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = (v10 as u64);
			v16 = v14.wrapping_shl(((v8 as u64)) as u32);
			v18 = if0d75ac059785aa6(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(72u64), a1);
			v21 = (((v16 | ((v18 as u64)))) as i64);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `order_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53b48392aa73291b(cx: Cx) {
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
	i7afd3dceaf8e5aeb(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_enc_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53bab3e924f6eba1(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<1>;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: u64;
	let mut v127: u64;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v133: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(73728);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(56832), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i1589d6829c219f01(cx, fp.wrapping_add(56832), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i31c96e1c255d59d3(cx, fp.wrapping_add(56832), v5, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(76800);
				i141ad6184d17b940(cx, fp.wrapping_add(56832), v98, v48, v63, v66, true, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = v63.wrapping_add(4u64);
				v109 = (((v108 as u64)) as *const u32).read_unaligned();
				v110 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v48, v109);
				v111 = (fp as u64).wrapping_add(33792);
				v112 = (fp as u64).wrapping_add(59904);
				i4cdf4086ec01e68d(cx, fp.wrapping_add(56832), v98, v110, v107, v111.wrapping_sub(v112));
				v115 = (((v108 as u64)) as *const u32).read_unaligned();
				v116 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v48, v115);
				v118 = (((v63.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v119 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v48, v118);
				v120 = fla((fp as u64).wrapping_add(33792), 64);
				v121 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v123 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v125 = lda_u32_o(add64(v123, splat64(4u64 as u64)), v98);
				v126 = (fp as u64).wrapping_add(38144);
				v127 = (fp as u64).wrapping_add(82944);
				ic432955322547fbd(cx, fp.wrapping_add(56832), v98, splat64(v119 as u64), v101, v125, v126.wrapping_sub(v127));
				v130 = fla((fp as u64).wrapping_add(38144), 104);
				v131 = fla((fp as u64).wrapping_add(44800), 360);
				v132 = (fp as u64).wrapping_add(44800);
				v133 = (fp as u64).wrapping_add(89088);
				i05b3574c0e725b62(cx, fp.wrapping_add(56832), v98, v101, v120, splat64(v116 as u64), v130, v132.wrapping_sub(v133));
				i6387f46ff631450d(cx, fp.wrapping_add(56832), v98, v131, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wave_seed_open_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53ce6cb5331dc88e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v22: R<1>;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u64;
	let mut v77: R<2>;
	let mut v78: u64;
	let mut v80: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v91: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v101: u32;
	let mut v102: bool;
	let mut v109: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v114: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v184: u32;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: u32;
	let mut v179: bool;
	let mut v190: u64;
	let mut v192: u32;
	let mut v197: u32;
	let mut v241: bool;
	let mut v204: u32;
	let mut v247: bool;
	let mut v214: u32;
	let mut v222: u32;
	let mut v253: bool;
	let mut v231: u32;
	let mut v260: u32;
	let mut v261: u64;
	let mut v263: u32;
	let mut v264: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v269: u32;
	let mut v270: u64;
	v22 = k;
	v69 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3 as u64)) as *const u32).read_unaligned();
	v73 = (fp as u64).wrapping_add(7936);
	v74 = (fp as u64).wrapping_add(39936);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(23040), v22, v73.wrapping_sub(v74));
	v77 = fla((fp as u64).wrapping_add(7936), 176);
	v78 = (l64(v77)[first(&v22) & 7] as u64);
	core::ptr::copy((v78 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	v80 = i1589d6829c219f01(cx, fp.wrapping_add(23040), v22, a27);
	if ((v80 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v84 = i31c96e1c255d59d3(cx, fp.wrapping_add(23040), v22, v80);
			v88 = a1.wrapping_add((((v80.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
			v91 = a2.wrapping_add(((v80.wrapping_mul(v71) as u64)));
			v97 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v101 = (((v99.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v102 = (v101 != 0u32);
			if v102 {
				v109 = v102;
				break 'b5;
			} else {
				v106 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v107 = (v106 != 0u32);
				v109 = v107;
				break 'b5;
			}
		}
		if v109 {
			return ;
		} else {
			v114 = add_r(splat(a27.wrapping_sub(v84).wrapping_mul(8u32) as u32), a28);
			v119 = (((v98.wrapping_add((((0u32.wrapping_add(v72) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v114, splat(v119 as u32));
			v122 = and_r(v22, v121);
			v123 = bic_r(v22, v122);
			v124 = any(&v123);
			if v124 {
				v127 = cne_r(v114, splat(0u32 as u32));
				v128 = and_r(v123, v127);
				v129 = orr_r(v122, v128);
				v130 = bic_r(v123, v129);
				v131 = any(&v130);
				if v131 {
					'b16: {
						v135 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v136 = i3da52405010071fc(cx, fp.wrapping_add(23040), v130, v73, v135);
						v138 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v138 != 0u32)) {
							'b17: {
								(((v136.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v136.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v136.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
								(((v136.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
								(((v136.wrapping_add(344u64) as u64)) as *mut u64).write_unaligned(0u64);
								(((v136.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
								v154 = v136.wrapping_add(352u64);
								v156 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								if ((v156 != 0u32)) {
									v184 = 1u32;
									break 'b17;
								} else {
									v184 = 0u32;
									break 'b17;
								}
							}
							'b24: {
								(((v154 as u64)) as *mut u32).write_unaligned(v184);
								(((v136.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v136.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
								v190 = v136.wrapping_add(364u64);
								v192 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								if ((v192 == 1u32)) {
									v197 = 0u32;
									break 'b24;
								} else {
									v197 = 1u32;
									break 'b24;
								}
							}
							'b32: {
								(((v190 as u64)) as *mut u32).write_unaligned(v197);
								(((v136.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v136.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
								if v131 {
									v204 = 0u32;
									'l31: loop {
										(((v136.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v204)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v131 {
											v214 = v204.wrapping_add(1u32);
											if v131 {
												if ((v214 < 16u32)) {
													v204 = v214;
													continue 'l31;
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
							}
							if v131 {
								v222 = 0u32;
								'l43: loop {
									(((v136.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v222)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
									if v131 {
										v231 = v222.wrapping_add(1u32);
										if v131 {
											if ((v231 < 8u32)) {
												v222 = v231;
												continue 'l43;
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
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v161 = (((v88.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v162 = i3da52405010071fc(cx, fp.wrapping_add(23040), v130, v73, v161);
					v164 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v166 = (((v88.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v167 = i3da52405010071fc(cx, fp.wrapping_add(23040), v130, v73, v166);
					v169 = (((v88.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v170 = i3da52405010071fc(cx, fp.wrapping_add(23040), v130, v73, v169);
					v171 = id9d421f74c67f2e6(cx, fp.wrapping_add(23040), v130, v162, v167, v136, v170, v164);
					v173 = (((v162.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v174 = 4u32.wrapping_add(v173);
					v179 = i420471b791297785(cx, fp.wrapping_add(23040), v130, v99, 2u32, ((384u32.wrapping_add(4u32.wrapping_mul(v174).wrapping_mul(v171)) as u64)));
					if ((!v179)) {
						return ;
					} else {
						if v131 {
							v241 = i420471b791297785(cx, fp.wrapping_add(23040), v130, v99, 4u32, 384u64);
							if ((!v241)) {
								return ;
							} else {
								if v131 {
									v247 = i420471b791297785(cx, fp.wrapping_add(23040), v130, v99, 6u32, 384u64);
									if ((!v247)) {
										return ;
									} else {
										if v131 {
											v253 = i420471b791297785(cx, fp.wrapping_add(23040), v130, v99, 7u32, 328u64);
											if ((!v253)) {
												return ;
											} else {
												if v131 {
													v260 = (((v88.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
													v261 = i3da52405010071fc(cx, fp.wrapping_add(23040), v130, v73, v260);
													v263 = (((v88.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
													v264 = i3da52405010071fc(cx, fp.wrapping_add(23040), v130, v73, v263);
													v266 = (((v88.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
													v267 = i3da52405010071fc(cx, fp.wrapping_add(23040), v130, v73, v266);
													v269 = (((v88.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v270 = i3da52405010071fc(cx, fp.wrapping_add(23040), v130, v73, v269);
													(((v261.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v171);
													(((v261.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v174);
													(((v264.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
													(((v264.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v174);
													(((v267.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
													(((v267.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
													(((v270.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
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
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53e462d0d075fea4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	'b3: {
		v0 = k;
		v5 = i4618363940fd36b0(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((fp as u64).wrapping_add(6400), 80);
			v12 = (fp as u64).wrapping_add(6400);
			v13 = (fp as u64).wrapping_add(18432);
			i74545e635a39fc7e(cx, fp.wrapping_add(9728), v8, a0, v5, v12.wrapping_sub(v13));
			v16 = ia15618b1143e5d82(cx, fp.wrapping_add(9728), v8, splat64(a0 as u64), splat(a1 as u32), v5, v11, a2);
			v17 = bsl_r(v8, v16, v6);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v6;
			break 'b3;
		}
	}
	return v20;
}

