//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `blob_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1530eb9e824971d7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v139: R<2>;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: u64;
	let mut v145: u64;
	let mut v146: R<2>;
	let mut v10: R<1>;
	let mut v17: bool;
	let mut v18: i64;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v52: R<1>;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v41: R<1>;
	let mut v56: bool;
	let mut v68: bool;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: u64;
	let mut v149: u64;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v96: u32;
	let mut v136: R<1>;
	v3 = k;
	v139 = fla((fp as u64).wrapping_add(0), 4);
	v140 = (fp as u64).wrapping_add(0);
	v141 = a2.wrapping_sub(v140);
	v142 = add64(v139, splat64(v141 as u64));
	v143 = fla((fp as u64).wrapping_add(0), 4);
	v144 = (fp as u64).wrapping_add(0);
	v145 = a3.wrapping_sub(v144);
	v146 = add64(v143, splat64(v145 as u64));
	v10 = R([vdupq_n_u32(0); 1]);
	v17 = false;
	v18 = 0i64;
	v19 = fla((fp as u64).wrapping_add(6400), 352);
	v21 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v141 as u64)).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v141 as u64)).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
	v22 = fla((fp as u64).wrapping_add(17664), 352);
	ia3022ac673b5efd1(cx, fp.wrapping_add(30208), v3, a0, a1, 0u32, v21);
	v24 = fla((fp as u64).wrapping_add(59392), 352);
	cpyb((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(59392), &v3, 352);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(17664), &v3, 352);
	v27 = i85411455be2e16af(cx, fp.wrapping_add(30208), v3, v19);
	(v29, v30, v31, v32, v33, v34, v35, v36) = (v3, v27, splat64(v18 as u64), v10, splat64(v18 as u64), splat64(v18 as u64), splat64(v18 as u64), splat(if v17 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v37 = any(&v29);
			if v37 {
				v45 = cne_r(v30, splat(4294967295u32 as u32));
				v46 = and_r(v29, v45);
				v47 = any(&v46);
				if v47 {
					(v52, v53, v54, v55) = (v46, 1u32, splat(if true { u32::MAX } else { 0 }), v31);
					'l7: loop {
						'b12: {
							v56 = any(&v52);
							if v56 {
								'b13: {
									v68 = (v53 < 4u32);
									if v68 {
										v71 = bsl_r(v52, v54, splat(if v68 { u32::MAX } else { 0 }));
										v74 = v71;
										break 'b13;
									} else {
										v74 = splat(if v68 { u32::MAX } else { 0 });
										break 'b13;
									}
								}
								v75 = v74;
								v76 = and_r(v52, v75);
								v77 = any(&v76);
								if v77 {
									v79 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(39936), v76, splat64(a0 as u64), a1, v30);
									v80 = fla((fp as u64).wrapping_add(36608), 80);
									i0fb6a01d49108bcc(cx, fp.wrapping_add(39936), v76, a0, v79);
									v82 = fla((fp as u64).wrapping_add(48640), 80);
									cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(48640), &v76, 80);
									v84 = i2d34457fe18b1ecb(cx, fp.wrapping_add(39936), v76, v80, v30, splat(v53 as u32));
									v85 = bsl_w(v76, v84, v55);
									v87 = ((v53 as u64)).wrapping_mul(8u64);
									v149 = v87.wrapping_shl(5u64 as u32);
									v89 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v141 as u64)).wrapping_add((v149 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v141 as u64)).wrapping_add((v149 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
									v91 = bsl_r(v76, eq64(v85, v89), v54);
									v92 = bic_r(v76, v32);
									v93 = any(&v92);
									if v93 {
										v96 = v53.wrapping_add(1u32);
										(v52, v53, v54, v55) = (v92, v96, v91, v85);
										continue 'l7;
									} else {
										(v58, v59) = (v91, v85);
										break 'b12;
									}
								} else {
									(v58, v59) = (v54, v55);
									break 'b12;
								}
							} else {
								(v58, v59) = (v54, v55);
								break 'b12;
							}
						}
						'b18: {
							v60 = bic_r(v46, v32);
							v62 = ceq_r(v58, R([vdupq_n_u32(0); 1]));
							v63 = and_r(v60, v62);
							v64 = bic_r(v60, v63);
							v65 = bic_r(v64, v32);
							v66 = any(&v65);
							if v66 {
								v99 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(39936), v65, splat64(a0 as u64), a1, v30);
								v100 = fla((fp as u64).wrapping_add(36608), 80);
								i0fb6a01d49108bcc(cx, fp.wrapping_add(39936), v65, a0, v99);
								v102 = fla((fp as u64).wrapping_add(48640), 80);
								cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(48640), &v65, 80);
								v104 = i2d34457fe18b1ecb(cx, fp.wrapping_add(39936), v65, v100, v30, splat(4u32 as u32));
								v105 = bsl_w(v65, v104, v33);
								{ let v = (lo::<1, 2>(v105)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v145 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v65, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v145 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v108 = add64(v146, splat64(128u64 as u64));
								v109 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(39936), v65, splat64(a0 as u64), a1, v30);
								i0fb6a01d49108bcc(cx, fp.wrapping_add(39936), v65, a0, v109);
								cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(48640), &v65, 80);
								v112 = i2d34457fe18b1ecb(cx, fp.wrapping_add(39936), v65, v100, v30, splat(5u32 as u32));
								v113 = bsl_w(v65, v112, v34);
								{ let v = (lo::<1, 2>(v113)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v145 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v65, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v145 as u64)).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v116 = add64(v146, splat64(256u64 as u64));
								v117 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(39936), v65, splat64(a0 as u64), a1, v30);
								i0fb6a01d49108bcc(cx, fp.wrapping_add(39936), v65, a0, v117);
								cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(48640), &v65, 80);
								v120 = i2d34457fe18b1ecb(cx, fp.wrapping_add(39936), v65, v100, v30, splat(6u32 as u32));
								v121 = bsl_w(v65, v120, v35);
								{ let v = (lo::<1, 2>(v121)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v145 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v65, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v145 as u64)).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v124 = bsl_r(v65, splat(if true { u32::MAX } else { 0 }), v36);
								v125 = orr_r(v32, v65);
								(v128, v129, v130, v131, v132) = (v125, v105, v113, v121, v124);
								break 'b18;
							} else {
								(v128, v129, v130, v131, v132) = (v32, v33, v34, v35, v36);
								break 'b18;
							}
						}
						v133 = bic_r(v46, v128);
						v134 = any(&v133);
						if v134 {
							v136 = i85411455be2e16af(cx, fp.wrapping_add(30208), v133, v19);
							(v29, v30, v31, v32, v33, v34, v35, v36) = (v133, v136, v59, v128, v129, v130, v131, v132);
							continue 'l1;
						} else {
							(v39, v40) = (v128, v132);
							break 'b6;
						}
					}
				} else {
					(v39, v40) = (v32, v36);
					break 'b6;
				}
			} else {
				(v39, v40) = (v32, v36);
				break 'b6;
			}
		}
		v41 = bic_r(v3, v39);
		return bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v40);
	}
}

/// `wv_xwalk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15341c8205cb4b7c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v27: i32;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: u64;
	let mut v66: u32;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: u64;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v278: u64;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v286: u64;
	let mut v288: u64;
	let mut v289: u64;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v296: u64;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v316: u64;
	let mut v318: u64;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: R<1>;
	let mut v325: R<1>;
	let mut v326: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v335: bool;
	let mut v386: u64;
	let mut v388: u64;
	let mut v389: u32;
	let mut v390: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v398: bool;
	let mut v394: u64;
	let mut v395: u32;
	let mut v396: bool;
	let mut v151: u32;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v360: R<2>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v401: R<1>;
	let mut v178: bool;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v404: R<1>;
	let mut v407: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v383: R<1>;
	let mut v437: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v460: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v202: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v468: bool;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: bool;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v525: R<1>;
	let mut v528: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v490: R<1>;
	let mut v492: R<1>;
	let mut v495: R<1>;
	let mut v536: bool;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v260: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: bool;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v557: R<1>;
	let mut v559: R<1>;
	let mut v562: R<1>;
	let mut v596: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v516: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: bool;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v567: R<1>;
	let mut v569: R<1>;
	let mut v572: R<1>;
	let mut v611: bool;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v618: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v626: R<2>;
	let mut v628: R<2>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: bool;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v636: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v593: R<1>;
	let mut v651: bool;
	let mut v642: R<1>;
	let mut v643: bool;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: bool;
	let mut v754: R<1>;
	let mut v755: u32;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v666: R<2>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v675: R<1>;
	let mut v676: u32;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v759: bool;
	let mut v680: bool;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: bool;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: bool;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: bool;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: bool;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v784: R<1>;
	let mut v703: R<1>;
	let mut v705: R<1>;
	let mut v708: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: bool;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: bool;
	let mut v789: R<1>;
	let mut v791: R<1>;
	let mut v794: R<1>;
	let mut v713: R<1>;
	let mut v715: R<1>;
	let mut v718: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: bool;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: bool;
	let mut v799: R<1>;
	let mut v801: R<1>;
	let mut v804: R<1>;
	let mut v723: R<1>;
	let mut v725: R<1>;
	let mut v728: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: bool;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: bool;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v742: R<1>;
	let mut v743: bool;
	let mut v825: u32;
	let mut v749: u32;
	'b5: {
		v2 = k;
		v12 = 0u32;
		v27 = 0i32;
		v32 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v37 = add_r(a2, splat(4u32 as u32));
		v40 = ldg_u32_o((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v2, v37), 1);
		v41 = i6405bd7a2efff219(cx, fp.wrapping_add(35328), v2, v32, v40);
		v43 = ceq_r(v41, splat(4294967295u32 as u32));
		v44 = and_r(v2, v43);
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			'b8: {
				v48 = add_r(a2, splat(12u32 as u32));
				v50 = add64(splat64(v34 as u64), cat_w(v48, R([vdupq_n_u32(0); 1])));
				v51 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v45, v48), 1);
				v55 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v51.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v56 = and_r(v45, v55);
				v57 = any(&v56);
				if v57 {
					'b11: {
						v62 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v56, v48), 1);
						v64 = and_r(R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v65 = v36.wrapping_add(324u64);
						v66 = (((v65 as u64)) as *const u32).read_unaligned();
						v70 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v66 as u32), a1), splat(2u32 as u32))));
						v73 = ldg_u32_o((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v56, v70), 1);
						v75 = iffe804554919a6ca(cx, fp.wrapping_add(35328), v56, a0, a1, v41, v64, v73);
						v76 = a0.wrapping_add(200u64);
						v77 = icf13d2d5054a47b9(cx, fp.wrapping_add(35328), v56, v32, v76, v41);
						v79 = ceq_r(v75, splat(4294967295u32 as u32));
						v80 = and_r(v56, v79);
						v81 = any(&v80);
						if v81 {
							'b14: {
								v91 = cne_r(v77, splat(4294967295u32 as u32));
								v92 = and_r(v80, v91);
								v93 = bic_r(v80, v91);
								v94 = any(&v92);
								if v94 {
									v102 = ifcac662407632dbf(cx, fp.wrapping_add(35328), v92, a0, a1, a2, v77, a3, a4, a5, 0u32);
									v105 = v102;
									break 'b14;
								} else {
									v105 = splat(v12 as u32);
									break 'b14;
								}
							}
							v107 = bsl_r(v80, bsl_r(v93, splat(0u32 as u32), v105), splat(0u32 as u32));
							v108 = orr_r(v44, v80);
							(v97, v98) = (v108, v107);
							break 'b11;
						} else {
							(v97, v98) = (v44, splat(0u32 as u32));
							break 'b11;
						}
					}
					v99 = bic_r(v56, v97);
					v100 = any(&v99);
					if v100 {
						v110 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v99, v48), 1);
						v113 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v117 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v41), splat(2u32 as u32))));
						v120 = ldg_u32_o((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v99, v117), 1);
						v123 = and_r(v113, ceq_r(v120, splat(4294967295u32 as u32)));
						v124 = and_r(v99, v123);
						v125 = bsl_r(v124, splat(0u32 as u32), v98);
						v126 = orr_r(v97, v124);
						v127 = bic_r(v99, v126);
						v128 = any(&v127);
						if v128 {
							'b29: {
								v131 = v113;
								v132 = and_r(v127, v131);
								v133 = bic_r(v127, v131);
								v134 = any(&v132);
								if v134 {
									v137 = id04f545590f42a87(cx, fp.wrapping_add(35328), v132, a0, v120);
									v140 = v137;
									break 'b29;
								} else {
									v140 = splat(v12 as u32);
									break 'b29;
								}
							}
							'b40: {
								v141 = bsl_r(v133, splat(0u32 as u32), v140);
								v142 = icf13d2d5054a47b9(cx, fp.wrapping_add(35328), v127, v32, v76, v41);
								v143 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v127, v48), 1);
								v146 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v143.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v147 = v146;
								v148 = and_r(v127, v147);
								v149 = any(&v148);
								if v149 {
									v151 = (((v65 as u64)) as *const u32).read_unaligned();
									v155 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v151 as u32), a1), splat(2u32 as u32))));
									v158 = ldg_u32_o((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v148, v155), 1);
									v161 = bsl_r(v148, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v158.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v146);
									v164 = v161;
									break 'b40;
								} else {
									v164 = v146;
									break 'b40;
								}
							}
							v165 = fla((fp as u64).wrapping_add(11520), 352);
							v166 = fla((fp as u64).wrapping_add(22784), 352);
							i45001d63904da564(cx, fp.wrapping_add(35328), v127, a0, a1, a2, v41, v75);
							v168 = fla((fp as u64).wrapping_add(68096), 352);
							cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(68096), &v127, 352);
							cpyb((fp as u64).wrapping_add(11520), (fp as u64).wrapping_add(22784), &v127, 352);
							v171 = i85411455be2e16af(cx, fp.wrapping_add(35328), v127, v165);
							(v173, v174, v175, v176, v177) = (v127, v171, v126, splat(0u32 as u32), v125);
							'l45: loop {
								'b59: {
									v178 = any(&v173);
									if v178 {
										v187 = cne_r(v174, splat(4294967295u32 as u32));
										v188 = and_r(v173, v187);
										v189 = any(&v188);
										if v189 {
											'b72: {
												v192 = and_r(v188, v131);
												v193 = any(&v192);
												if v193 {
													'b79: {
														v196 = cge_r(v174, v141);
														v197 = v196;
														v198 = bic_r(v192, v197);
														v199 = any(&v198);
														if v199 {
															v209 = if5dde10287c23e9c(cx, fp.wrapping_add(35328), v198, splat64(a0 as u64), v120, v174);
															v211 = bsl_r(v198, ceq_r(v209, R([vdupq_n_u32(0); 1])), v196);
															v214 = v211;
															break 'b79;
														} else {
															v214 = v196;
															break 'b79;
														}
													}
													v215 = bsl_r(v192, v214, v113);
													v202 = v215;
													break 'b72;
												} else {
													v202 = v113;
													break 'b72;
												}
											}
											'b89: {
												v203 = v202;
												v204 = and_r(v188, v203);
												v205 = bic_r(v188, v204);
												v206 = bic_r(v205, v175);
												v207 = any(&v206);
												if v207 {
													v217 = i8fee2acacc250d39(cx, fp.wrapping_add(35328), v206, a0, a1, a2, v41, v75, v174);
													v219 = ceq_r(v217, R([vdupq_n_u32(0); 1]));
													v220 = and_r(v206, v219);
													v221 = orr_r(v204, v220);
													v222 = bic_r(v206, v221);
													v223 = bic_r(v222, v175);
													v224 = any(&v223);
													if v224 {
														'b100: {
															v233 = cne_r(v142, splat(4294967295u32 as u32));
															v234 = v233;
															v235 = and_r(v223, v234);
															v236 = any(&v235);
															if v236 {
																v239 = i8627bdbe9e865f9d(cx, fp.wrapping_add(35328), v235, a0, v32, v76, v41, v142, v75, v174, v164);
																v241 = bsl_r(v235, ceq_r(v239, R([vdupq_n_u32(0); 1])), v233);
																v244 = v241;
																break 'b100;
															} else {
																v244 = v233;
																break 'b100;
															}
														}
														v245 = v244;
														v246 = and_r(v223, v245);
														v247 = orr_r(v221, v246);
														v248 = bic_r(v223, v247);
														v249 = bic_r(v248, v175);
														v250 = any(&v249);
														if v250 {
															v252 = i0e9ed8cfbff9af89(cx, fp.wrapping_add(35328), v249, a0, a1, a2, v174, splat((1i64 as i32) as u32), a4, a5, v176);
															v253 = bsl_r(v249, v252, v176);
															if a3 {
																v256 = bsl_r(v249, v252, v177);
																v257 = orr_r(v175, v249);
																(v227, v228, v229) = (v257, v253, v256);
																break 'b89;
															} else {
																(v227, v228, v229) = (v175, v253, v177);
																break 'b89;
															}
														} else {
															(v227, v228, v229) = (v175, v176, v177);
															break 'b89;
														}
													} else {
														(v227, v228, v229) = (v175, v176, v177);
														break 'b89;
													}
												} else {
													(v227, v228, v229) = (v175, v176, v177);
													break 'b89;
												}
											}
											v230 = bic_r(v188, v227);
											v231 = any(&v230);
											if v231 {
												v260 = i85411455be2e16af(cx, fp.wrapping_add(35328), v230, v165);
												(v173, v174, v175, v176, v177) = (v230, v260, v227, v228, v229);
												continue 'l45;
											} else {
												(v180, v181, v182) = (v227, v228, v229);
												break 'b59;
											}
										} else {
											(v180, v181, v182) = (v175, v176, v177);
											break 'b59;
										}
									} else {
										(v180, v181, v182) = (v175, v176, v177);
										break 'b59;
									}
								}
								v183 = bic_r(v127, v180);
								v184 = any(&v183);
								if v184 {
									'b82: {
										v264 = cne_r(v142, splat(4294967295u32 as u32));
										v265 = and_r(v183, v264);
										v266 = bic_r(v183, v264);
										v267 = any(&v265);
										if v267 {
											v270 = i41dd64482566e7a0(cx, fp.wrapping_add(35328), v265, a0, a1, a2, v142, a3, a4, a5, v181);
											v273 = v270;
											break 'b82;
										} else {
											v273 = splat(v12 as u32);
											break 'b82;
										}
									}
									v275 = bsl_r(v183, bsl_r(v266, v181, v273), v182);
									v276 = orr_r(v180, v183);
									(v84, v85, v86) = (v276, v275, v181);
									break 'b8;
								} else {
									(v84, v85, v86) = (v180, v182, v181);
									break 'b8;
								}
							}
						} else {
							(v84, v85, v86) = (v126, v125, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v84, v85, v86) = (v97, v98, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v84, v85, v86) = (v44, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v87 = bic_r(v45, v84);
			v88 = any(&v87);
			if v88 {
				'b23: {
					v278 = a0.wrapping_add(200u64);
					v279 = i8a8052c027275942(cx, fp.wrapping_add(35328), v87, v32, v278, v41);
					v281 = cne_r(v279, splat(4294967295u32 as u32));
					v282 = and_r(v87, v281);
					v283 = any(&v282);
					if v283 {
						v286 = (fp as u64).wrapping_add(35328);
						core::ptr::copy((v278 as u64) as *const u8, (v286 as u64) as *mut u8, 48);
						v288 = (fp as u64).wrapping_add(35336);
						v289 = (((v288 as u64)) as *const u64).read_unaligned();
						v291 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v279));
						v294 = ldg_u32_o((0u64.wrapping_add((v289 as u64))) as *const u8, ix_on(v282, v291), 1);
						core::ptr::copy((v278 as u64) as *const u8, (v286 as u64) as *mut u8, 48);
						v296 = (((v288 as u64)) as *const u64).read_unaligned();
						v297 = add_r(v291, splat(4u32 as u32));
						v300 = ldg_u32_o((0u64.wrapping_add((v296 as u64))) as *const u8, ix_on(v282, v297), 1);
						v302 = cge_r(v294, v300);
						v303 = and_r(v282, v302);
						v304 = bsl_r(v303, splat(0u32 as u32), v85);
						v305 = orr_r(v84, v303);
						v306 = bic_r(v282, v305);
						v307 = any(&v306);
						if v307 {
							v316 = (fp as u64).wrapping_add(40960);
							core::ptr::copy((v278 as u64) as *const u8, (v316 as u64) as *mut u8, 48);
							v318 = (((v316 as u64)) as *const u64).read_unaligned();
							v319 = (fp as u64).wrapping_add(40984);
							v320 = (((v319 as u64)) as *const u32).read_unaligned();
							v321 = add_r(splat(v320 as u32), v279);
							v325 = ldg_u32_o((0u64.wrapping_add((v318 as u64))) as *const u8, ix_on(v306, v321), 4);
							v326 = ib79f82d60b64de57(cx, fp.wrapping_add(43520), v306, a0, v325);
							(v329, v330, v331, v332, v333, v334) = (v306, v294, v305, splat(v27 as u32), v86, v304);
							'l26: loop {
								'b38: {
									v335 = any(&v329);
									if v335 {
										v345 = clt_r(v330, v300);
										v346 = and_r(v329, v345);
										v347 = any(&v346);
										if v347 {
											'b48: {
												v350 = ic427f825efd67c44(cx, fp.wrapping_add(35328), v346, splat64(a0 as u64), a1, a2, v326, v330);
												v352 = ceq_r(v350, R([vdupq_n_u32(0); 1]));
												v353 = and_r(v346, v352);
												v354 = bic_r(v346, v353);
												v355 = bic_r(v354, v331);
												v356 = any(&v355);
												if v356 {
													v360 = lda_u64(add64(v326, splat64(600u64 as u64)), v355);
													v366 = lda_u32(add64(v326, add64(v360, cat_w(mul_r(splat(4u32 as u32), v330), R([vdupq_n_u32(0); 1])))), v355);
													v367 = bsl_r(v355, v366, v332);
													v368 = i0e9ed8cfbff9af89(cx, fp.wrapping_add(35328), v355, a0, a1, a2, v330, v367, a4, a5, v333);
													v369 = bsl_r(v355, v368, v333);
													if a3 {
														v379 = bsl_r(v355, v368, v334);
														v380 = orr_r(v331, v355);
														(v372, v373, v374, v375) = (v380, v367, v369, v379);
														break 'b48;
													} else {
														(v372, v373, v374, v375) = (v331, v367, v369, v334);
														break 'b48;
													}
												} else {
													(v372, v373, v374, v375) = (v331, v332, v333, v334);
													break 'b48;
												}
											}
											v376 = bic_r(v346, v372);
											v377 = any(&v376);
											if v377 {
												v383 = add_r(v330, splat(1u32 as u32));
												(v329, v330, v331, v332, v333, v334) = (v376, v383, v372, v373, v374, v375);
												continue 'l26;
											} else {
												(v337, v338, v339) = (v372, v374, v375);
												break 'b38;
											}
										} else {
											(v337, v338, v339) = (v331, v333, v334);
											break 'b38;
										}
									} else {
										(v337, v338, v339) = (v331, v333, v334);
										break 'b38;
									}
								}
								v340 = bic_r(v306, v337);
								v341 = bsl_r(v340, v338, v339);
								v342 = orr_r(v337, v340);
								(v310, v311, v312) = (v342, v341, v338);
								break 'b23;
							}
						} else {
							(v310, v311, v312) = (v305, v304, v86);
							break 'b23;
						}
					} else {
						(v310, v311, v312) = (v84, v85, v86);
						break 'b23;
					}
				}
				v313 = bic_r(v87, v310);
				v314 = any(&v313);
				if v314 {
					'b39: {
						v386 = (fp as u64).wrapping_add(35328);
						core::ptr::copy((v278 as u64) as *const u8, (v386 as u64) as *mut u8, 48);
						v388 = (fp as u64).wrapping_add(35360);
						v389 = (((v388 as u64)) as *const u32).read_unaligned();
						v390 = (v389 <= 1u32);
						if v390 {
							v398 = v390;
							break 'b39;
						} else {
							v394 = (fp as u64).wrapping_add(35364);
							v395 = (((v394 as u64)) as *const u32).read_unaligned();
							v396 = (v395 == 2u32);
							v398 = v396;
							break 'b39;
						}
					}
					if ((!v398)) {
						v401 = bsl_r(v313, splat(0u32 as u32), v311);
						v60 = v401;
						break 'b5;
					} else {
						if v314 {
							'b62: {
								v404 = mul_r(splat(8u32 as u32), v41);
								v407 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v404, splat(2u32 as u32))));
								v410 = ldg_u32_o((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v313, v407), 1);
								v413 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v404, splat(3u32 as u32))));
								v416 = ldg_u32_o((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v313, v413), 1);
								v417 = id04f545590f42a87(cx, fp.wrapping_add(35328), v313, a0, v410);
								v418 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v313, v48), 1);
								v422 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v418.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v423 = bic_r(v313, v422);
								v425 = bsl_r(v423, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v426 = i6f0a77a79f5fc680(cx, fp.wrapping_add(35328), v313, a0, a1);
								v427 = v425;
								v428 = if5de4bf75e3b9fed(cx, fp.wrapping_add(35328), v313, v278, v427, v426);
								v429 = sub_r(R([vdupq_n_u32(0); 1]), v427);
								v430 = if5de4bf75e3b9fed(cx, fp.wrapping_add(35328), v313, v278, v429, v426);
								v432 = ceq_r(v416, splat(4294967295u32 as u32));
								v433 = and_r(v313, v432);
								v434 = any(&v433);
								if v434 {
									v437 = ceq_r(v410, splat(4294967295u32 as u32));
									v440 = orr_r(v437, ceq_r(v430, R([vdupq_n_u32(0); 1])));
									v441 = and_r(v433, v440);
									v442 = bsl_r(v441, splat(0u32 as u32), v311);
									v443 = orr_r(v310, v441);
									v444 = bic_r(v433, v443);
									v445 = any(&v444);
									if v445 {
										v454 = fla((fp as u64).wrapping_add(11776), 352);
										v455 = fla((fp as u64).wrapping_add(23040), 352);
										i7a9be27d11920e0b(cx, fp.wrapping_add(35328), v444, a0, v410);
										v457 = fla((fp as u64).wrapping_add(52736), 352);
										cpyb((fp as u64).wrapping_add(23040), (fp as u64).wrapping_add(52736), &v444, 352);
										cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(23040), &v444, 352);
										v460 = i85411455be2e16af(cx, fp.wrapping_add(35328), v444, v454);
										(v463, v464, v465, v466, v467) = (v444, v460, v443, v312, v442);
										'l67: loop {
											'b85: {
												v468 = any(&v463);
												if v468 {
													v478 = cne_r(v464, splat(4294967295u32 as u32));
													v479 = and_r(v463, v478);
													v480 = any(&v479);
													if v480 {
														'b97: {
															v483 = i8fee2acacc250d39(cx, fp.wrapping_add(35328), v479, a0, a1, a2, v41, v410, v464);
															v484 = ceq_r(v483, R([vdupq_n_u32(0); 1]));
															v485 = v484;
															v486 = bic_r(v479, v485);
															v487 = any(&v486);
															if v487 {
																v490 = i162c417673879f87(cx, fp.wrapping_add(35328), v486, a0, a1, a2, v41, v464, (-1i64 as i32));
																v492 = bsl_r(v486, ceq_r(v490, R([vdupq_n_u32(0); 1])), v484);
																v495 = v492;
																break 'b97;
															} else {
																v495 = v484;
																break 'b97;
															}
														}
														'b110: {
															v496 = v495;
															v497 = and_r(v479, v496);
															v498 = bic_r(v479, v497);
															v499 = bic_r(v498, v465);
															v500 = any(&v499);
															if v500 {
																v502 = i0e9ed8cfbff9af89(cx, fp.wrapping_add(35328), v499, a0, a1, a2, v464, v429, a4, a5, v466);
																v503 = bsl_r(v499, v502, v466);
																if a3 {
																	v512 = bsl_r(v499, v502, v467);
																	v513 = orr_r(v465, v499);
																	(v506, v507, v508) = (v513, v503, v512);
																	break 'b110;
																} else {
																	(v506, v507, v508) = (v465, v503, v467);
																	break 'b110;
																}
															} else {
																(v506, v507, v508) = (v465, v466, v467);
																break 'b110;
															}
														}
														v509 = bic_r(v479, v506);
														v510 = any(&v509);
														if v510 {
															v516 = i85411455be2e16af(cx, fp.wrapping_add(35328), v509, v454);
															(v463, v464, v465, v466, v467) = (v509, v516, v506, v507, v508);
															continue 'l67;
														} else {
															(v470, v471, v472) = (v506, v507, v508);
															break 'b85;
														}
													} else {
														(v470, v471, v472) = (v465, v466, v467);
														break 'b85;
													}
												} else {
													(v470, v471, v472) = (v465, v466, v467);
													break 'b85;
												}
											}
											v473 = bic_r(v444, v470);
											v474 = bsl_r(v473, v471, v472);
											v475 = orr_r(v470, v473);
											(v448, v449, v450) = (v475, v471, v474);
											break 'b62;
										}
									} else {
										(v448, v449, v450) = (v443, v312, v442);
										break 'b62;
									}
								} else {
									(v448, v449, v450) = (v310, v312, v311);
									break 'b62;
								}
							}
							v451 = bic_r(v313, v448);
							v452 = any(&v451);
							if v452 {
								'b86: {
									v519 = v428;
									v520 = and_r(v451, v519);
									v521 = bic_r(v451, v519);
									v522 = any(&v520);
									if v522 {
										v525 = id04f545590f42a87(cx, fp.wrapping_add(35328), v520, a0, v416);
										v528 = v525;
										break 'b86;
									} else {
										v528 = splat(v12 as u32);
										break 'b86;
									}
								}
								v529 = bsl_r(v521, v417, v528);
								(v531, v532, v533, v534, v535) = (v451, v417, v448, v449, v450);
								'l92: loop {
									'b105: {
										v536 = any(&v531);
										if v536 {
											v545 = clt_r(v532, v529);
											v546 = and_r(v531, v545);
											v547 = any(&v546);
											if v547 {
												'b119: {
													v550 = i1c4ee4f563801bbe(cx, fp.wrapping_add(35328), v546, a0, v416, v532);
													v551 = ceq_r(v550, R([vdupq_n_u32(0); 1]));
													v552 = v551;
													v553 = bic_r(v546, v552);
													v554 = any(&v553);
													if v554 {
														v557 = i8fee2acacc250d39(cx, fp.wrapping_add(35328), v553, a0, a1, a2, v41, v416, v532);
														v559 = bsl_r(v553, ceq_r(v557, R([vdupq_n_u32(0); 1])), v551);
														v562 = v559;
														break 'b119;
													} else {
														v562 = v551;
														break 'b119;
													}
												}
												'b125: {
													v563 = v562;
													v564 = bic_r(v546, v563);
													v565 = any(&v564);
													if v565 {
														v567 = i162c417673879f87(cx, fp.wrapping_add(35328), v564, a0, a1, a2, v41, v532, (1i64 as i32));
														v569 = bsl_r(v564, ceq_r(v567, R([vdupq_n_u32(0); 1])), v562);
														v572 = v569;
														break 'b125;
													} else {
														v572 = v562;
														break 'b125;
													}
												}
												'b135: {
													v573 = v572;
													v574 = and_r(v546, v573);
													v575 = bic_r(v546, v574);
													v576 = bic_r(v575, v533);
													v577 = any(&v576);
													if v577 {
														v579 = i0e9ed8cfbff9af89(cx, fp.wrapping_add(35328), v576, a0, a1, a2, v532, v427, a4, a5, v534);
														v580 = bsl_r(v576, v579, v534);
														if a3 {
															v589 = bsl_r(v576, v579, v535);
															v590 = orr_r(v533, v576);
															(v583, v584, v585) = (v590, v580, v589);
															break 'b135;
														} else {
															(v583, v584, v585) = (v533, v580, v535);
															break 'b135;
														}
													} else {
														(v583, v584, v585) = (v533, v534, v535);
														break 'b135;
													}
												}
												v586 = bic_r(v546, v583);
												v587 = any(&v586);
												if v587 {
													v593 = add_r(v532, splat(1u32 as u32));
													(v531, v532, v533, v534, v535) = (v586, v593, v583, v584, v585);
													continue 'l92;
												} else {
													(v538, v539, v540) = (v583, v584, v585);
													break 'b105;
												}
											} else {
												(v538, v539, v540) = (v533, v534, v535);
												break 'b105;
											}
										} else {
											(v538, v539, v540) = (v533, v534, v535);
											break 'b105;
										}
									}
									v541 = bic_r(v451, v538);
									v542 = any(&v541);
									if v542 {
										v596 = ceq_r(v410, splat(4294967295u32 as u32));
										v599 = orr_r(v596, ceq_r(v430, R([vdupq_n_u32(0); 1])));
										v600 = and_r(v541, v599);
										v601 = bsl_r(v600, v539, v540);
										v602 = orr_r(v538, v600);
										v603 = bic_r(v541, v602);
										v604 = any(&v603);
										if v604 {
											(v609, v610) = (v603, v416);
											'l124: loop {
												'b132: {
													v611 = any(&v609);
													if v611 {
														v618 = cne_r(v610, splat(4294967295u32 as u32));
														v621 = and_r(v618, cne_r(v610, v410));
														v622 = and_r(v609, v621);
														v623 = any(&v622);
														if v623 {
															v626 = fla((fp as u64).wrapping_add(12032), 80);
															i0fb6a01d49108bcc(cx, fp.wrapping_add(35328), v622, a0, v610);
															v628 = fla((fp as u64).wrapping_add(44032), 80);
															cpyb((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(44032), &v622, 80);
															v631 = ld_u32(((fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v632 = bsl_r(v622, v631, v610);
															v633 = bic_r(v622, v602);
															(v609, v610) = (v633, v632);
															continue 'l124;
														} else {
															break 'b132;
														}
													} else {
														break 'b132;
													}
												}
												'b141: {
													v614 = ceq_r(v610, v410);
													v615 = and_r(v603, v614);
													v616 = any(&v615);
													if v616 {
														v636 = bsl_r(v615, v416, v610);
														(v645, v646, v647, v648, v649, v650) = (v615, v636, splat(v12 as u32), v602, v539, v601);
														'l140: loop {
															'b148: {
																v651 = any(&v645);
																if v651 {
																	v658 = cne_r(v646, v410);
																	v659 = and_r(v645, v658);
																	v660 = any(&v659);
																	if v660 {
																		v663 = fla((fp as u64).wrapping_add(12032), 80);
																		v664 = fla((fp as u64).wrapping_add(14592), 80);
																		i0fb6a01d49108bcc(cx, fp.wrapping_add(35328), v659, a0, v646);
																		v666 = fla((fp as u64).wrapping_add(44032), 80);
																		cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(44032), &v659, 80);
																		cpyb((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(14592), &v659, 80);
																		v670 = ld_u32(((fp as u64).wrapping_add(14592).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v671 = bsl_r(v659, v670, v647);
																		v672 = iae477b55514bf129(cx, fp.wrapping_add(35328), v659, v663);
																		(v675, v676, v677, v678, v679) = (v659, 0u32, v648, v649, v650);
																		'l150: loop {
																			'b160: {
																				v680 = any(&v675);
																				if v680 {
																					v689 = clt_r(splat(v676 as u32), v672);
																					v690 = and_r(v675, v689);
																					v691 = any(&v690);
																					if v691 {
																						'b166: {
																							v694 = if98a2d37aa0edb78(cx, fp.wrapping_add(35328), v690, a0, v663, splat(v676 as u32));
																							v695 = ceq_r(v694, splat(4294967295u32 as u32));
																							v697 = orr_r(v695, cge_r(v694, v417));
																							v698 = v697;
																							v699 = bic_r(v690, v698);
																							v700 = any(&v699);
																							if v700 {
																								v703 = i1c4ee4f563801bbe(cx, fp.wrapping_add(35328), v699, a0, v671, v694);
																								v705 = bsl_r(v699, ceq_r(v703, R([vdupq_n_u32(0); 1])), v697);
																								v708 = v705;
																								break 'b166;
																							} else {
																								v708 = v697;
																								break 'b166;
																							}
																						}
																						'b172: {
																							v709 = v708;
																							v710 = bic_r(v690, v709);
																							v711 = any(&v710);
																							if v711 {
																								v713 = i8fee2acacc250d39(cx, fp.wrapping_add(35328), v710, a0, a1, a2, v41, v410, v694);
																								v715 = bsl_r(v710, ceq_r(v713, R([vdupq_n_u32(0); 1])), v708);
																								v718 = v715;
																								break 'b172;
																							} else {
																								v718 = v708;
																								break 'b172;
																							}
																						}
																						'b178: {
																							v719 = v718;
																							v720 = bic_r(v690, v719);
																							v721 = any(&v720);
																							if v721 {
																								v723 = i162c417673879f87(cx, fp.wrapping_add(35328), v720, a0, a1, a2, v41, v694, (-1i64 as i32));
																								v725 = bsl_r(v720, ceq_r(v723, R([vdupq_n_u32(0); 1])), v718);
																								v728 = v725;
																								break 'b178;
																							} else {
																								v728 = v718;
																								break 'b178;
																							}
																						}
																						'b188: {
																							v729 = v728;
																							v730 = and_r(v690, v729);
																							v731 = bic_r(v690, v730);
																							v732 = bic_r(v731, v677);
																							v733 = any(&v732);
																							if v733 {
																								v735 = i0e9ed8cfbff9af89(cx, fp.wrapping_add(35328), v732, a0, a1, a2, v694, v429, a4, a5, v678);
																								v736 = bsl_r(v732, v735, v678);
																								if a3 {
																									v745 = bsl_r(v732, v735, v679);
																									v746 = orr_r(v677, v732);
																									(v739, v740, v741) = (v746, v736, v745);
																									break 'b188;
																								} else {
																									(v739, v740, v741) = (v677, v736, v679);
																									break 'b188;
																								}
																							} else {
																								(v739, v740, v741) = (v677, v678, v679);
																								break 'b188;
																							}
																						}
																						v742 = bic_r(v690, v739);
																						v743 = any(&v742);
																						if v743 {
																							v749 = v676.wrapping_add(1u32);
																							(v675, v676, v677, v678, v679) = (v742, v749, v739, v740, v741);
																							continue 'l150;
																						} else {
																							(v682, v683, v684) = (v739, v740, v741);
																							break 'b160;
																						}
																					} else {
																						(v682, v683, v684) = (v677, v678, v679);
																						break 'b160;
																					}
																				} else {
																					(v682, v683, v684) = (v677, v678, v679);
																					break 'b160;
																				}
																			}
																			v685 = bic_r(v659, v682);
																			v686 = bsl_r(v685, v671, v646);
																			(v645, v646, v647, v648, v649, v650) = (v685, v686, v671, v682, v683, v684);
																			continue 'l140;
																		}
																	} else {
																		break 'b148;
																	}
																} else {
																	break 'b148;
																}
															}
															v653 = bic_r(v615, v648);
															v654 = bsl_r(v653, v649, v650);
															v655 = orr_r(v648, v653);
															(v639, v640, v641) = (v655, v649, v654);
															break 'b141;
														}
													} else {
														(v639, v640, v641) = (v602, v539, v601);
														break 'b141;
													}
												}
												v642 = bic_r(v603, v639);
												v643 = any(&v642);
												if v643 {
													(v754, v755, v756, v757, v758) = (v642, 0u32, v639, v640, v641);
													'l149: loop {
														'b157: {
															v759 = any(&v754);
															if v759 {
																v768 = clt_r(splat(v755 as u32), v417);
																v769 = and_r(v754, v768);
																v770 = any(&v769);
																if v770 {
																	'b165: {
																		v773 = ib6fbca5634a3771a(cx, fp.wrapping_add(35328), v769, a0, v410, v755);
																		v774 = ceq_r(v773, R([vdupq_n_u32(0); 1]));
																		v775 = v774;
																		v776 = bic_r(v769, v775);
																		v777 = any(&v776);
																		if v777 {
																			v780 = ib6fbca5634a3771a(cx, fp.wrapping_add(35328), v776, a0, v416, v755);
																			v781 = bsl_r(v776, v780, v774);
																			v784 = v781;
																			break 'b165;
																		} else {
																			v784 = v774;
																			break 'b165;
																		}
																	}
																	'b171: {
																		v785 = v784;
																		v786 = bic_r(v769, v785);
																		v787 = any(&v786);
																		if v787 {
																			v789 = i428cee622b5c8888(cx, fp.wrapping_add(35328), v786, a0, a1, a2, v41, v410, v755);
																			v791 = bsl_r(v786, ceq_r(v789, R([vdupq_n_u32(0); 1])), v784);
																			v794 = v791;
																			break 'b171;
																		} else {
																			v794 = v784;
																			break 'b171;
																		}
																	}
																	'b177: {
																		v795 = v794;
																		v796 = bic_r(v769, v795);
																		v797 = any(&v796);
																		if v797 {
																			v799 = i0c6a619afc1d6279(cx, fp.wrapping_add(35328), v796, a0, a1, a2, v41, v755, (-1i64 as i32));
																			v801 = bsl_r(v796, ceq_r(v799, R([vdupq_n_u32(0); 1])), v794);
																			v804 = v801;
																			break 'b177;
																		} else {
																			v804 = v794;
																			break 'b177;
																		}
																	}
																	'b185: {
																		v805 = v804;
																		v806 = and_r(v769, v805);
																		v807 = bic_r(v769, v806);
																		v808 = bic_r(v807, v756);
																		v809 = any(&v808);
																		if v809 {
																			v811 = i0e9ed8cfbff9af89(cx, fp.wrapping_add(35328), v808, a0, a1, a2, splat(v755 as u32), v429, a4, a5, v757);
																			v812 = bsl_r(v808, v811, v757);
																			if a3 {
																				v821 = bsl_r(v808, v811, v758);
																				v822 = orr_r(v756, v808);
																				(v815, v816, v817) = (v822, v812, v821);
																				break 'b185;
																			} else {
																				(v815, v816, v817) = (v756, v812, v758);
																				break 'b185;
																			}
																		} else {
																			(v815, v816, v817) = (v756, v757, v758);
																			break 'b185;
																		}
																	}
																	v818 = bic_r(v769, v815);
																	v819 = any(&v818);
																	if v819 {
																		v825 = v755.wrapping_add(1u32);
																		(v754, v755, v756, v757, v758) = (v818, v825, v815, v816, v817);
																		continue 'l149;
																	} else {
																		(v761, v762, v763) = (v815, v816, v817);
																		break 'b157;
																	}
																} else {
																	(v761, v762, v763) = (v756, v757, v758);
																	break 'b157;
																}
															} else {
																(v761, v762, v763) = (v756, v757, v758);
																break 'b157;
															}
														}
														v764 = bic_r(v642, v761);
														v765 = bsl_r(v764, v762, v763);
														v60 = v765;
														break 'b5;
													}
												} else {
													v60 = v641;
													break 'b5;
												}
											}
										} else {
											v60 = v601;
											break 'b5;
										}
									} else {
										v60 = v540;
										break 'b5;
									}
								}
							} else {
								v60 = v450;
								break 'b5;
							}
						} else {
							v60 = v311;
							break 'b5;
						}
					}
				} else {
					v60 = v311;
					break 'b5;
				}
			} else {
				v60 = v85;
				break 'b5;
			}
		} else {
			v60 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v60;
}

/// `replace_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i153b75ec874e37a3(cx: Cx) {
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
	i7f50f34546e433d6(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_map_holds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15ea366f608f2d96(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v21: bool;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v64: R<1>;
	let mut v65: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v68: bool;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v99: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v109: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v107: R<1>;
	let mut v82: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v113: bool;
	let mut v96: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v126: R<2>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v140: u32;
	'b4: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v21 = false;
		v25 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a2 as u64)) as *const u64).read_unaligned();
		v28 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v30 = sub_r(and_r(a4, splat(268435455u32 as u32)), splat(1u32 as u32));
		v33 = cne_r(and_r(a4, splat(2147483648u32 as u32)), splat(0u32 as u32));
		v34 = and_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v37 = mul_r(splat(8u32 as u32), v30);
			v40 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v37, splat(0u32 as u32))));
			v43 = ldg_u32_o((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v34, v40), 1);
			v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v43), splat(2u32 as u32))));
			v50 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v34, v47), 1);
			v53 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v37, splat(1u32 as u32))));
			v56 = ldg_u32_o((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v34, v53), 1);
			(v64, v65, v66, v67) = (v34, 0u32, splat(if v21 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v68 = any(&v64);
					if v68 {
						v77 = clt_r(splat(v65 as u32), a6);
						v78 = and_r(v64, v77);
						v79 = any(&v78);
						if v79 {
							v82 = ifdfb38926da4d569(cx, fp.wrapping_add(10240), v78, a0, a1, v43, v50, v56, v65);
							v86 = lda_u64(add64(a5, splat64((((v65 as u64)).wrapping_mul(8u64)) as u64)), v78);
							v88 = ne64(v82, v86);
							v89 = and_r(v78, v88);
							v90 = bsl_r(v89, splat(if false { u32::MAX } else { 0 }), v66);
							v91 = orr_r(v67, v89);
							v92 = bic_r(v78, v91);
							v93 = any(&v92);
							if v93 {
								v96 = v65.wrapping_add(1u32);
								(v64, v65, v66, v67) = (v92, v96, v90, v91);
								continue 'l3;
							} else {
								(v70, v71) = (v91, v90);
								break 'b11;
							}
						} else {
							(v70, v71) = (v67, v66);
							break 'b11;
						}
					} else {
						(v70, v71) = (v67, v66);
						break 'b11;
					}
				}
				v72 = bic_r(v34, v70);
				v73 = bsl_r(v72, splat(if true { u32::MAX } else { 0 }), v71);
				v74 = orr_r(v70, v72);
				(v59, v60) = (v74, v73);
				break 'b4;
			}
		} else {
			(v59, v60) = (v14, splat(if v21 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b13: {
		v61 = bic_r(v2, v59);
		v62 = any(&v61);
		if v62 {
			v99 = add_r(splat(v28 as u32), a3);
			v103 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v61, v99), 4);
			v104 = ib79f82d60b64de57(cx, fp.wrapping_add(18432), v61, a0, v103);
			(v109, v110, v111, v112) = (v61, 0u32, v60, v59);
			'l12: loop {
				'b20: {
					v113 = any(&v109);
					if v113 {
						v121 = clt_r(splat(v110 as u32), a6);
						v122 = and_r(v109, v121);
						v123 = any(&v122);
						if v123 {
							v126 = ibf86343aaae0c354(cx, fp.wrapping_add(10240), v122, v104, v30, splat(v110 as u32));
							v130 = lda_u64(add64(a5, splat64((((v110 as u64)).wrapping_mul(8u64)) as u64)), v122);
							v132 = ne64(v126, v130);
							v133 = and_r(v122, v132);
							v134 = bsl_r(v133, splat(if false { u32::MAX } else { 0 }), v111);
							v135 = orr_r(v112, v133);
							v136 = bic_r(v122, v135);
							v137 = any(&v136);
							if v137 {
								v140 = v110.wrapping_add(1u32);
								(v109, v110, v111, v112) = (v136, v140, v134, v135);
								continue 'l12;
							} else {
								(v115, v116) = (v135, v134);
								break 'b20;
							}
						} else {
							(v115, v116) = (v112, v111);
							break 'b20;
						}
					} else {
						(v115, v116) = (v112, v111);
						break 'b20;
					}
				}
				v117 = bic_r(v61, v115);
				v118 = bsl_r(v117, splat(if true { u32::MAX } else { 0 }), v116);
				v107 = v118;
				break 'b13;
			}
		} else {
			v107 = v60;
			break 'b13;
		}
	}
	return v107;
}

/// `merge_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15ed33bea2c8fef4(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i328004bd387bf448(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v43)) {
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 15] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v53, v79, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `wave_gate_gate_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15f2b41730f5979c(cx: Cx) {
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
	iedecaf06d777ea58(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_flips`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i162c417673879f87(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: i32) -> R<1> {
	let mut v1: R<1>;
	let mut v22: u64;
	let mut v24: u64;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	'b5: {
		v1 = k;
		v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = add_r(a2, splat(12u32 as u32));
		v28 = ldg_u32_o((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v1, v25), 1);
		v33 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v28.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v34 = and_r(v1, v33);
		v35 = bic_r(v1, v34);
		v36 = any(&v35);
		if v36 {
			'b6: {
				v38 = (a5 > (0i64 as i32));
				if v38 {
					v45 = 3u32;
					break 'b6;
				} else {
					v45 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v46 = mul_r(splat(8u32 as u32), a3);
				v49 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v46, splat(v45 as u32))));
				v52 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v35, v49), 1);
				if v38 {
					v56 = 2u32;
					break 'b9;
				} else {
					v56 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v59 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v46, splat(v56 as u32))));
				v62 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v35, v59), 1);
				v63 = ib698fc0785037fd4(cx, fp.wrapping_add(10240), v35, a0, a1, a2, a3, v52, a4, v62);
				v64 = ceq_r(v63, splat(4294967295u32 as u32));
				v65 = v64;
				v66 = and_r(v35, v65);
				v67 = any(&v66);
				if v67 {
					v69 = ib698fc0785037fd4(cx, fp.wrapping_add(10240), v66, a0, a1, a2, a3, v52, a4, v52);
					v71 = bsl_r(v66, ceq_r(v69, a4), v64);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v64;
					break 'b12;
				}
			}
			v75 = bsl_r(v35, v74, splat(if true { u32::MAX } else { 0 }));
			v41 = v75;
			break 'b5;
		} else {
			v41 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v41;
}

/// `cache_commit_commit`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i165eba191b2a9193(cx: Cx) {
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
	i841b86b9761f5f5a(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `killed_above`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16887cb3eebc64e1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: R<2>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v22: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v53: u32;
	'b4: {
		v2 = k;
		v12 = add64(splat64(a0 as u64), mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
		v13 = ib5c02c2c8d1f1ee9(cx, fp.wrapping_add(2048), v2, v12, a3);
		v15 = ceq_r(v13, R([vdupq_n_u32(0); 1]));
		v16 = and_r(v2, v15);
		v17 = bic_r(v2, v16);
		v18 = any(&v17);
		if v18 {
			(v24, v25, v26, v27) = (v17, 0u32, splat(if true { u32::MAX } else { 0 }), v16);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(splat(v25 as u32), a1);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v44 = ib4d95be5881acef3(cx, fp.wrapping_add(2048), v37, splat64(a0.wrapping_add((((v25 as u64)).wrapping_mul(80u64))) as u64), v12, a2, a3);
							v45 = v44;
							v46 = and_r(v37, v45);
							v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v26);
							v48 = orr_r(v27, v46);
							v49 = bic_r(v37, v48);
							v50 = any(&v49);
							if v50 {
								v53 = v25.wrapping_add(1u32);
								(v24, v25, v26, v27) = (v49, v53, v47, v48);
								continue 'l3;
							} else {
								(v30, v31) = (v48, v47);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v17, v30);
				v33 = bsl_r(v32, splat(if false { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v22 = splat(if true { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v22;
}

/// `text_hex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16eae71e2dfab601(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v110: R<1>;
	'b5: {
		v4 = k;
		v11 = 0u32;
		v17 = (l64(a0)[first(&v4) & 15] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = any(&v20);
		if v21 {
			v23 = clt_r(a1, a2);
			v24 = v23;
			v25 = and_r(v4, v24);
			v28 = lda_u8_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v25);
			v32 = and_r(v23, ceq_r(v28, splat((43i64 as i32) as u32)));
			v33 = and_r(v4, v32);
			v35 = bsl_r(v33, add_r(a1, splat(1u32 as u32)), a1);
			v37 = ceq_r(v35, a2);
			v38 = and_r(v4, v37);
			v39 = bic_r(v4, v38);
			v40 = any(&v39);
			if v40 {
				(v48, v49, v50, v51, v52, v53, v54) = (v39, v35, splat(v11 as u32), splat(v11 as u32), splat(4294967295u32 as u32), v38, splat64(0u64 as u64));
				'l6: loop {
					'b11: {
						v55 = any(&v48);
						if v55 {
							v65 = clt_r(v49, a2);
							v66 = and_r(v48, v65);
							v67 = any(&v66);
							if v67 {
								v72 = lda_u8(add64(a0, cat_w(v49, R([vdupq_n_u32(0); 1]))), v66);
								v73 = v72;
								v74 = sub_r(v73, splat(48u32 as u32));
								v76 = clt_r(v74, splat(10u32 as u32));
								v77 = and_r(v66, v76);
								v78 = bic_r(v66, v76);
								v79 = bsl_r(v77, v74, v50);
								v81 = sub_r(orr_r(v73, splat(32u32 as u32)), splat(97u32 as u32));
								v83 = clt_r(v81, splat(6u32 as u32));
								v84 = and_r(v78, v83);
								v85 = bic_r(v78, v83);
								v88 = bsl_r(v85, splat(16u32 as u32), bsl_r(v84, add_r(v81, splat(10u32 as u32)), v51));
								v89 = bsl_r(v78, v88, v79);
								v91 = ceq_r(v89, splat(16u32 as u32));
								v92 = and_r(v66, v91);
								v93 = bsl_r(v92, splat(4294967295u32 as u32), v52);
								v94 = orr_r(v53, v92);
								v95 = bic_r(v66, v94);
								v96 = mul64(v54, splat64(16u64 as u64));
								v99 = bsl_w(v95, add64(v96, cat_w(v89, R([vdupq_n_u32(0); 1]))), v54);
								v101 = lt64(splat64(4294967295u64 as u64), v99);
								v102 = and_r(v95, v101);
								v103 = bsl_r(v102, splat(4294967295u32 as u32), v93);
								v104 = orr_r(v94, v102);
								v105 = bic_r(v66, v104);
								v106 = any(&v105);
								if v106 {
									v110 = bsl_r(v105, add_r(v49, splat(1u32 as u32)), v49);
									(v48, v49, v50, v51, v52, v53, v54) = (v105, v110, v89, v88, v103, v104, v99);
									continue 'l6;
								} else {
									(v57, v58, v59) = (v104, v99, v103);
									break 'b11;
								}
							} else {
								(v57, v58, v59) = (v53, v54, v52);
								break 'b11;
							}
						} else {
							(v57, v58, v59) = (v53, v54, v52);
							break 'b11;
						}
					}
					v60 = bic_r(v39, v57);
					v62 = bsl_r(v60, (lo::<1, 2>(v58)), v59);
					v44 = v62;
					break 'b5;
				}
			} else {
				v44 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v42 = ib2a9bd7396896f17(cx, fp.wrapping_add(0), v4, v17, a1, a2);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `state_layers`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16fdbb8659a26e5a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: bool;
	let mut v30: bool;
	let mut v13: u32;
	let mut v14: u32;
	let mut v26: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: bool;
	let mut v39: u32;
	let mut v42: bool;
	let mut v45: bool;
	let mut v48: bool;
	'b3: {
		v2 = k;
		v11 = (a1 != 4294967295u32);
		if v11 {
			v30 = true;
			break 'b3;
		} else {
			v30 = v11;
			break 'b3;
		}
	}
	'b7: {
		if v30 {
			(v13, v14) = (0u32, a1);
			'l6: loop {
				v15 = v13.wrapping_add(1u32);
				v18 = a2.wrapping_add((((v13 as u64)).wrapping_mul(80u64)));
				v19 = (fp as u64).wrapping_add(6656);
				i96625400bcb5a3c6(cx, fp.wrapping_add(9728), v2, a0, v14);
				v21 = (fp as u64).wrapping_add(18432);
				core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 80);
				core::ptr::copy((v19 as u64) as *const u8, (v18 as u64) as *mut u8, 80);
				v24 = any(&v2);
				if v24 {
					v39 = (((a2.wrapping_add((((v15.wrapping_sub(1u32) as u64)).wrapping_mul(80u64))).wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					if v24 {
						'b14: {
							v42 = (v39 != 4294967295u32);
							if v42 {
								v45 = (v15 < 65u32);
								v48 = v45;
								break 'b14;
							} else {
								v48 = v42;
								break 'b14;
							}
						}
						if v48 {
							(v13, v14) = (v15, v39);
							continue 'l6;
						} else {
							v26 = v15;
							break 'b7;
						}
					} else {
						v26 = v15;
						break 'b7;
					}
				} else {
					v26 = v15;
					break 'b7;
				}
			}
		} else {
			v26 = 0u32;
			break 'b7;
		}
	}
	return v26;
}

/// `chains_finish`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17026461c318a923(cx: Cx) {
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
	i5838461e5bc0080e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_gate_pick_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17534a09b3bf23a0(cx: Cx) {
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
	i90c009a394e6fbb9(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `probe_of_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17a8a6179047007a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u64, a5: u32) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	v0 = k;
	v7 = fla((fp as u64).wrapping_add(6912), 352);
	v8 = (fp as u64).wrapping_add(18176);
	ie3d41a72a487e20a(cx, fp.wrapping_add(40960), v0, a0, a1);
	v10 = (fp as u64).wrapping_add(58368);
	core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 352);
	cpy(at((fp as u64).wrapping_add(6912), iota(0), 352), [(v8 as u64); 16], &v0, 352);
	v13 = fla((fp as u64).wrapping_add(7212), 352);
	stj_u32(v0, splat(a5 as u32), |j| (((fp as u64).wrapping_add(7212)).wrapping_add(j as u64 * 352)) as *mut u8);
	v15 = fla((fp as u64).wrapping_add(7088), 352);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(7088)).wrapping_add(j as u64 * 352)) as *mut u8);
	v17 = fla((fp as u64).wrapping_add(7208), 352);
	stj_u32(v0, a3, |j| (((fp as u64).wrapping_add(7208)).wrapping_add(j as u64 * 352)) as *mut u8);
	v19 = fla((fp as u64).wrapping_add(7192), 352);
	stj_u64(v0, splat64(a4 as u64), |j| (((fp as u64).wrapping_add(7192)).wrapping_add(j as u64 * 352)) as *mut u8);
	v21 = fla((fp as u64).wrapping_add(7200), 352);
	stj_u64(v0, splat64(a4 as u64), |j| (((fp as u64).wrapping_add(7200)).wrapping_add(j as u64 * 352)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(29696), 352);
	cpyb((fp as u64).wrapping_add(29696), (fp as u64).wrapping_add(6912), &v0, 352);
	return ;
}

/// `cache_commit_commit_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17c895a7bd21a383(cx: Cx) {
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
	ib3409521b0dc775b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `enc_cost`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17f1c98d11d75639(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: bool) -> u64 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	let mut v40: u64;
	'b3: {
		v3 = k;
		v10 = (((a0 as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1 as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		if ((v10 == 0u32)) {
			v26 = 0u64;
			break 'b3;
		} else {
			v24 = 8u64.wrapping_mul(v12.wrapping_add(v14));
			v26 = v24;
			break 'b3;
		}
	}
	'b8: {
		v27 = v26.wrapping_add(128u64);
		if a2 {
			'b9: {
				if ((v15 == 0u32)) {
					v39 = 0u64;
					break 'b9;
				} else {
					v37 = 8u64.wrapping_mul(v17.wrapping_add(v19));
					v39 = v37;
					break 'b9;
				}
			}
			v40 = v39.wrapping_add(128u64);
			v32 = v40;
			break 'b8;
		} else {
			v32 = 0u64;
			break 'b8;
		}
	}
	return v27.wrapping_add(v32);
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i180b3e9fff172ce0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = iaa6b0609b2259934(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = id62e615a90236e11(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `px_insert`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1828377a5465234f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: u32;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: u32;
	v0 = k;
	v7 = 0u32;
	v15 = (l64(a0)[first(&v0) & 15] as u64);
	v17 = eq64(a0, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = (l64(a3)[first(&v0) & 15] as u64);
	v21 = eq64(a3, splat64(v19 as u64));
	v22 = bic_r(v0, v21);
	v23 = orr_r(v18, v22);
	v24 = any(&v23);
	if v24 {
		v27 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
		v30 = lda_u32_o(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 1]))), v0);
		(v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46) = (v0, 0u32, splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32));
		'l3: loop {
			v47 = any(&v34);
			if v47 {
				v50 = clt_r(splat(v35 as u32), v30);
				v51 = and_r(v34, v50);
				v52 = any(&v51);
				if v52 {
					'b10: {
						v55 = bsl_r(v51, v27, v36);
						v56 = add_r(v55, splat(4u32 as u32));
						v57 = 5u32.wrapping_mul(v35);
						v63 = lda_u32(add64(a0, cat_w(add_r(v56, splat(4u32.wrapping_mul(v57.wrapping_add(0u32)) as u32)), R([vdupq_n_u32(0); 1]))), v51);
						v64 = bsl_r(v51, v63, v37);
						v66 = cne_r(v64, a2);
						v67 = and_r(v51, v66);
						v68 = bic_r(v51, v67);
						v69 = any(&v68);
						if v69 {
							v72 = bsl_r(v68, v27, v38);
							v73 = add_r(v72, splat(4u32 as u32));
							v79 = lda_u32(add64(a0, cat_w(add_r(v73, splat(4u32.wrapping_mul(v57.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 1]))), v68);
							v80 = bsl_r(v68, v79, v39);
							v81 = bsl_r(v68, v27, v40);
							v82 = add_r(v81, splat(4u32 as u32));
							v88 = lda_u32(add64(a0, cat_w(add_r(v82, splat(4u32.wrapping_mul(v57.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 1]))), v68);
							v89 = bsl_r(v68, v88, v41);
							v90 = bsl_r(v68, v27, v42);
							v91 = add_r(v90, splat(4u32 as u32));
							v97 = lda_u32(add64(a0, cat_w(add_r(v91, splat(4u32.wrapping_mul(v57.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 1]))), v68);
							v98 = bsl_r(v68, v97, v43);
							v99 = i86fec0ce6a0391fa(cx, fp.wrapping_add(3584), v68, a3, a4, a2, v80);
							v106 = add64(a0, cat_w(add_r(v98, mul_r(splat(4u32 as u32), and_r(and_r(v99, sub_r(v89, splat(1u32 as u32))), splat(536870911u32 as u32)))), R([vdupq_n_u32(0); 1])));
							v108 = { let a = l64(v106); let xs = words1(add_r(a4, splat(1u32 as u32))); let ys = [0; 16]; let b = bits(&v68); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v109 = bsl_r(v68, v108, v44);
							v110 = bsl_r(v68, v27, v45);
							v111 = add_r(v110, splat(4u32 as u32));
							v117 = lda_u32(add64(a0, cat_w(add_r(v111, splat(4u32.wrapping_mul(v57.wrapping_add(4u32)) as u32)), R([vdupq_n_u32(0); 1]))), v68);
							v118 = bsl_r(v68, v117, v46);
							sta_u32(add64(a0, cat_w(add_r(v118, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v68, v109);
							(v126, v127, v128, v129, v130, v131, v132, v133, v134) = (v72, v80, v81, v89, v90, v98, v109, v110, v118);
							break 'b10;
						} else {
							(v126, v127, v128, v129, v130, v131, v132, v133, v134) = (v38, v39, v40, v41, v42, v43, v44, v45, v46);
							break 'b10;
						}
					}
					if v52 {
						v136 = v35.wrapping_add(1u32);
						(v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46) = (v51, v136, v55, v64, v126, v127, v128, v129, v130, v131, v132, v133, v134);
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
		ib6fb0cef8f2ac8f1(cx, fp.wrapping_add(0), v0, v15, a1, a2, v19, a4);
		return ;
	}
}

/// `enc_raw`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18c41cdb741bac19(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v8: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0i64;
		v20 = lda_u32(a1, v0);
		v22 = ceq_r(v20, splat(0u32 as u32));
		v23 = and_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v27 = lda_u32(add64(a1, splat64(16u64 as u64)), v23);
			v28 = add_r(v27, a2);
			v30 = lda_u32(add64(a1, splat64(4u64 as u64)), v23);
			v31 = ic359b08d9a346599(cx, fp.wrapping_add(13312), v23, a0, v28, v30);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v5, splat64(v8 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v0, v34);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v39 = lda_u32(a1, v36);
				v41 = ceq_r(v39, splat(1u32 as u32));
				v42 = and_r(v36, v41);
				v43 = any(&v42);
				if v43 {
					v48 = add64(a1, splat64(12u64 as u64));
					v49 = lda_u32(v48, v42);
					v50 = if16b42afc7f4116a(cx, fp.wrapping_add(13312), v42, a0, v49, a2);
					v52 = lda_u64(add64(a0, splat64(216u64 as u64)), v42);
					v53 = lda_u32(v48, v42);
					v54 = i105db8d974a7730d(cx, fp.wrapping_add(13312), v42, v52, v53);
					v55 = ic359b08d9a346599(cx, fp.wrapping_add(13312), v42, a0, v50, v54);
					v56 = bsl_w(v42, v55, v35);
					v57 = orr_r(v34, v42);
					(v60, v61) = (v57, v56);
					break 'b9;
				} else {
					(v60, v61) = (v34, v35);
					break 'b9;
				}
			}
			v62 = bic_r(v36, v60);
			v63 = any(&v62);
			if v63 {
				'b14: {
					v65 = lda_u32(a1, v62);
					v67 = ceq_r(v65, splat(2u32 as u32));
					v68 = and_r(v62, v67);
					v69 = any(&v68);
					if v69 {
						v73 = lda_u32(add64(a1, splat64(12u64 as u64)), v68);
						v74 = if16b42afc7f4116a(cx, fp.wrapping_add(13312), v68, a0, v73, a2);
						v76 = bsl_w(v68, cat_w(v74, R([vdupq_n_u32(0); 1])), v61);
						v77 = orr_r(v60, v68);
						(v80, v81) = (v77, v76);
						break 'b14;
					} else {
						(v80, v81) = (v60, v61);
						break 'b14;
					}
				}
				v82 = bic_r(v62, v80);
				v83 = any(&v82);
				if v83 {
					'b19: {
						v85 = lda_u32(a1, v82);
						v87 = ceq_r(v85, splat(3u32 as u32));
						v88 = and_r(v82, v87);
						v89 = any(&v88);
						if v89 {
							v93 = lda_u64(add64(a0, splat64(240u64 as u64)), v88);
							v95 = lda_u32(add64(a0, splat64(296u64 as u64)), v88);
							v97 = lda_u32(add64(a1, splat64(12u64 as u64)), v88);
							v99 = lda_u32(add64(a0, splat64(304u64 as u64)), v88);
							v106 = lda_u64_o(add64(v93, cat_w(add_r(v95, mul_r(splat(8u32 as u32), add_r(mul_r(v97, v99), a2))), R([vdupq_n_u32(0); 1]))), v88);
							v107 = bsl_w(v88, v106, v81);
							v108 = orr_r(v80, v88);
							(v111, v112) = (v108, v107);
							break 'b19;
						} else {
							(v111, v112) = (v80, v81);
							break 'b19;
						}
					}
					v113 = bic_r(v82, v111);
					v114 = any(&v113);
					if v114 {
						v117 = lda_u64(add64(a0, splat64(240u64 as u64)), v113);
						v119 = lda_u32(add64(a0, splat64(292u64 as u64)), v113);
						v121 = lda_u32(add64(a1, splat64(12u64 as u64)), v113);
						v123 = lda_u32(add64(a0, splat64(304u64 as u64)), v113);
						v131 = lda_u32_o(add64(v117, cat_w(add_r(v119, mul_r(splat(4u32 as u32), add_r(mul_r(v121, add_r(v123, splat(1u32 as u32))), a2))), R([vdupq_n_u32(0); 1]))), v113);
						v133 = bsl_w(v113, cat_w(v131, R([vdupq_n_u32(0); 1])), v112);
						v46 = v133;
						break 'b8;
					} else {
						v46 = v112;
						break 'b8;
					}
				} else {
					v46 = v81;
					break 'b8;
				}
			} else {
				v46 = v61;
				break 'b8;
			}
		} else {
			v46 = v35;
			break 'b8;
		}
	}
	return v46;
}

