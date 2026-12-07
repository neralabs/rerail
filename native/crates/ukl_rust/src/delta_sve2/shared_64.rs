//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `ch_arity`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id5f811f65572b42c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v26: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v26 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla((fp as u64).wrapping_add(8192), 368);
			v18 = fla((fp as u64).wrapping_add(19968), 368);
			v19 = (fp as u64).wrapping_add(19968);
			v20 = (fp as u64).wrapping_add(63488);
			iaf37d91c2d03ad77(cx, fp.wrapping_add(32768), v0, a0, v13, 0u32, a1, 1u32, a2, v19.wrapping_sub(v20));
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(19968), &v0, 368);
			v24 = id6570d2641e8098e(cx, fp.wrapping_add(32768), v0, v17);
			(v28, v29, v30) = (v0, v24, splat(0u32 as u32));
			'l4: loop {
				v31 = any(&v28);
				if v31 {
					v34 = cne_r(v29, splat(4294967295u32 as u32));
					v35 = and_r(v28, v34);
					v36 = any(&v35);
					if v36 {
						'b11: {
							v39 = i874e253c314a16cf(cx, fp.wrapping_add(32768), v35, a0, splat(v13 as u32), v29, splat(2u32 as u32));
							v40 = eq64(v39, a3);
							v41 = v40;
							v42 = and_r(v35, v41);
							v43 = any(&v42);
							if v43 {
								v46 = i874e253c314a16cf(cx, fp.wrapping_add(32768), v42, a0, splat(v13 as u32), v29, splat(3u32 as u32));
								v48 = bsl_r(v42, eq64(v46, a4), v40);
								v51 = v48;
								break 'b11;
							} else {
								v51 = v40;
								break 'b11;
							}
						}
						v52 = v51;
						v53 = and_r(v35, v52);
						v55 = bsl_r(v53, add_r(v30, splat(1u32 as u32)), v30);
						if v36 {
							v57 = id6570d2641e8098e(cx, fp.wrapping_add(32768), v35, v17);
							(v28, v29, v30) = (v35, v57, v55);
							continue 'l4;
						} else {
							v26 = v55;
							break 'b3;
						}
					} else {
						v26 = v30;
						break 'b3;
					}
				} else {
					v26 = v30;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `consolidate_rowsout_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id606070ae172b70b(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i225a90edffe5cebb(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `probe_next`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id6570d2641e8098e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v23: u32;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v94: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v179: bool;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v184: R<4>;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v134: R<2>;
	let mut v194: R<4>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v151: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v204: R<4>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v418: R<4>;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v212: bool;
	let mut v429: R<2>;
	let mut v166: R<2>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v222: R<2>;
	let mut v242: R<2>;
	let mut v244: R<4>;
	let mut v246: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v223: R<2>;
	let mut v226: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v255: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v265: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v297: R<2>;
	let mut v268: R<4>;
	let mut v270: R<2>;
	let mut v272: R<4>;
	let mut v274: R<2>;
	let mut v276: R<4>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v266: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v330: R<4>;
	let mut v332: R<4>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v340: R<2>;
	let mut v345: R<2>;
	let mut v346: R<4>;
	let mut v348: R<4>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v354: R<2>;
	let mut v357: R<4>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v364: R<2>;
	let mut v370: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v373: R<2>;
	let mut v376: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v386: R<4>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v400: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v407: R<4>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v415: R<2>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v23 = 0u32;
		v32 = (l64(a0)[first(&v2) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			(v43, v44, v45) = (v2, v4, splat(v23 as u32));
			'l3: loop {
				(v47, v48, v49) = (v43, v44, v45);
				'l5: loop {
					'b10: {
						v50 = any(&v47);
						if v50 {
							v56 = lda_u32(add64(a0, splat64(320u64 as u64)), v47);
							v57 = ceq_r(v56, splat(3u32 as u32));
							v58 = v57;
							v59 = and_r(v47, v58);
							v60 = add64(a0, splat64(328u64 as u64));
							v61 = lda_u32(v60, v59);
							v64 = and_r(v57, cne_r(v61, splat(0u32 as u32)));
							v65 = and_r(v47, v64);
							v66 = any(&v65);
							if v66 {
								'b17: {
									v69 = lda_u32(v60, v65);
									v70 = sub_r(v69, splat(1u32 as u32));
									v71 = add64(a0, splat64(184u64 as u64));
									v73 = lda_u32(add64(v71, splat64(44u64 as u64)), v65);
									v74 = add_r(v73, v70);
									v75 = lda_u64(v71, v65);
									v77 = lda_u64(add64(a0, splat64(344u64 as u64)), v65);
									v83 = lda_u32(add64(v75, add64(v77, cat_w(mul_r(splat(4u32 as u32), v70), R([vdupq_n_u32(0); 2])))), v65);
									sta_u32(v60, v65, v83);
									v86 = lda_u32(add64(a0, splat64(304u64 as u64)), v65);
									v87 = icd4f7ab55ebcf44a(cx, fp.wrapping_add(1536), v65, a0, v71, v74, v86);
									v88 = cne_r(v87, splat((0i64 as i32) as u32));
									v89 = v88;
									v90 = bic_r(v65, v89);
									v91 = any(&v90);
									if v91 {
										'b20: {
											v94 = fla((fp as u64).wrapping_add(1792), 80);
											cpy(at((fp as u64).wrapping_add(1792), iota(0), 80), l64(v71), &v90, 80);
											v96 = add64(a0, splat64(352u64 as u64));
											v97 = lda_u32(v96, v90);
											v98 = cne_r(v97, splat(4294967295u32 as u32));
											v99 = v98;
											v100 = and_r(v90, v99);
											v101 = any(&v100);
											if v101 {
												v111 = lda_u32(v96, v100);
												v112 = i74bd6b5b7d04d110(cx, fp.wrapping_add(5120), v100, v94, v74, v111);
												v114 = lda_u64(add64(a0, splat64(360u64 as u64)), v100);
												v116 = bsl_r(v100, ge64s(v112, v114), v98);
												v119 = v116;
												break 'b20;
											} else {
												v119 = v98;
												break 'b20;
											}
										}
										v120 = bsl_r(v90, v119, v88);
										v104 = v120;
										break 'b17;
									} else {
										v104 = v88;
										break 'b17;
									}
								}
								'b29: {
									v105 = v104;
									v106 = and_r(v65, v105);
									v107 = bic_r(v65, v106);
									v108 = bic_r(v107, v48);
									v109 = any(&v108);
									if v109 {
										'b35: {
											v123 = lda_u32(add64(a0, splat64(308u64 as u64)), v108);
											v125 = lda_u32(add64(a0, splat64(312u64 as u64)), v108);
											v126 = iea48586d9fa216dc(cx, fp.wrapping_add(1536), v108, a0, v123, v125, v71, v74);
											v127 = v126;
											v128 = and_r(v108, v127);
											v129 = any(&v128);
											if v129 {
												'b40: {
													v137 = lda_u64(add64(v71, splat64(72u64 as u64)), v128);
													v139 = ne64(v137, splat64(0u64 as u64));
													v140 = and_r(v128, v139);
													v141 = any(&v140);
													if v141 {
														{ let mut b = bits(&v140); if b != 0 { let a = l64(add64(v137, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
														break 'b40;
													} else {
														break 'b40;
													}
												}
												v154 = bsl_r(v128, v74, v49);
												v155 = orr_r(v48, v128);
												(v144, v145) = (v155, v154);
												break 'b35;
											} else {
												(v144, v145) = (v48, v49);
												break 'b35;
											}
										}
										v146 = bic_r(v108, v106);
										v147 = bic_r(v146, v144);
										v148 = any(&v147);
										if v148 {
											v158 = lda_u64(add64(v71, splat64(72u64 as u64)), v147);
											v160 = ne64(v158, splat64(0u64 as u64));
											v161 = and_r(v147, v160);
											v162 = any(&v161);
											if v162 {
												{ let mut b = bits(&v161); if b != 0 { let a = l64(add64(v158, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
												(v132, v133) = (v144, v145);
												break 'b29;
											} else {
												(v132, v133) = (v144, v145);
												break 'b29;
											}
										} else {
											(v132, v133) = (v144, v145);
											break 'b29;
										}
									} else {
										(v132, v133) = (v48, v49);
										break 'b29;
									}
								}
								v134 = bic_r(v65, v132);
								(v47, v48, v49) = (v134, v132, v133);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
					'b19: {
						v52 = bic_r(v43, v48);
						v53 = any(&v52);
						if v53 {
							(v176, v177, v178) = (v52, v48, v49);
							'l18: loop {
								'b32: {
									v179 = any(&v176);
									if v179 {
										v184 = add64(a0, splat64(328u64 as u64));
										v185 = lda_u32(v184, v176);
										v186 = add64(a0, splat64(332u64 as u64));
										v187 = lda_u32(v186, v176);
										v189 = clt_r(v185, v187);
										v190 = and_r(v176, v189);
										v191 = any(&v190);
										if v191 {
											'b43: {
												v194 = add64(a0, splat64(320u64 as u64));
												v195 = lda_u32(v194, v190);
												v197 = ceq_r(v195, splat(1u32 as u32));
												v198 = and_r(v190, v197);
												v199 = bic_r(v190, v197);
												v200 = any(&v198);
												if v200 {
													v204 = lda_u64(add64(a0, splat64(184u64 as u64)), v198);
													v206 = lda_u32(add64(a0, splat64(324u64 as u64)), v198);
													v207 = lda_u32(v184, v198);
													v208 = i2ebc8dd64660c3f8(cx, fp.wrapping_add(1536), v198, v204, 0u32, v206, v207);
													v211 = v208;
													break 'b43;
												} else {
													v211 = splat(v23 as u32);
													break 'b43;
												}
											}
											'b52: {
												v212 = any(&v199);
												if v212 {
													'b53: {
														v214 = lda_u32(v194, v199);
														v216 = ceq_r(v214, splat(4u32 as u32));
														v217 = and_r(v199, v216);
														v218 = bic_r(v199, v216);
														v219 = any(&v217);
														if v219 {
															v242 = lda_u32(v184, v217);
															v244 = lda_u64(add64(a0, splat64(184u64 as u64)), v217);
															v246 = lda_u32(add64(a0, splat64(340u64 as u64)), v217);
															v251 = lda_u32(add64(v244, cat_w(add_r(v246, mul_r(splat(4u32 as u32), v242)), R([vdupq_n_u32(0); 2]))), v217);
															v254 = v251;
															break 'b53;
														} else {
															v254 = splat(v23 as u32);
															break 'b53;
														}
													}
													'b63: {
														v255 = any(&v218);
														if v255 {
															'b65: {
																v257 = lda_u32(v194, v218);
																v259 = ceq_r(v257, splat(5u32 as u32));
																v260 = and_r(v218, v259);
																v261 = bic_r(v218, v259);
																v262 = any(&v260);
																if v262 {
																	v268 = add64(a0, splat64(184u64 as u64));
																	v270 = lda_u32(add64(v268, splat64(44u64 as u64)), v260);
																	v272 = lda_u64(add64(v268, splat64(32u64 as u64)), v260);
																	v274 = lda_u32(add64(a0, splat64(340u64 as u64)), v260);
																	v276 = add64(v272, cat_w(v274, R([vdupq_n_u32(0); 2])));
																	v277 = lda_u32(v184, v260);
																	v278 = iaa5081ff43ef57fb(cx, fp.wrapping_add(1536), v260, v276, v277);
																	v280 = add_r(v270, (lo::<2, 4>(v278)));
																	v283 = v280;
																	break 'b65;
																} else {
																	v283 = splat(v23 as u32);
																	break 'b65;
																}
															}
															v284 = lda_u32(v184, v261);
															v286 = bsl_r(v218, bsl_r(v261, v284, v283), v254);
															v265 = v286;
															break 'b63;
														} else {
															v265 = v254;
															break 'b63;
														}
													}
													v266 = bsl_r(v199, v265, v211);
													v222 = v266;
													break 'b52;
												} else {
													v222 = v211;
													break 'b52;
												}
											}
											'b60: {
												v223 = lda_u32(v184, v190);
												sta_u32(v184, v190, add_r(v223, splat(1u32 as u32)));
												v226 = add64(a0, splat64(184u64 as u64));
												v228 = lda_u32(add64(v226, splat64(44u64 as u64)), v190);
												v229 = clt_r(v222, v228);
												v230 = v229;
												v231 = bic_r(v190, v230);
												v233 = lda_u32(add64(v226, splat64(48u64 as u64)), v231);
												v236 = orr_r(v229, cge_r(v222, v233));
												v237 = and_r(v190, v236);
												v238 = bic_r(v190, v237);
												v239 = bic_r(v238, v177);
												v240 = any(&v239);
												if v240 {
													'b64: {
														v288 = lda_u32(v194, v239);
														v289 = ceq_r(v288, splat(0u32 as u32));
														v290 = v289;
														v291 = and_r(v239, v290);
														v292 = any(&v291);
														if v292 {
															v300 = lda_u32(add64(a0, splat64(336u64 as u64)), v291);
															v301 = icd4f7ab55ebcf44a(cx, fp.wrapping_add(1536), v291, a0, v226, v222, v300);
															v303 = bsl_r(v291, cne_r(v301, splat((0i64 as i32) as u32)), v289);
															v306 = v303;
															break 'b64;
														} else {
															v306 = v289;
															break 'b64;
														}
													}
													'b68: {
														v307 = v306;
														v308 = and_r(v239, v307);
														v309 = any(&v308);
														if v309 {
															v311 = lda_u32(v186, v308);
															sta_u32(v184, v308, v311);
															v313 = orr_r(v237, v308);
															v316 = v313;
															break 'b68;
														} else {
															v316 = v237;
															break 'b68;
														}
													}
													v317 = bic_r(v239, v316);
													v318 = bic_r(v317, v177);
													v319 = any(&v318);
													if v319 {
														'b75: {
															v322 = lda_u32(add64(a0, splat64(304u64 as u64)), v318);
															v323 = icd4f7ab55ebcf44a(cx, fp.wrapping_add(1536), v318, a0, v226, v222, v322);
															v324 = cne_r(v323, splat((0i64 as i32) as u32));
															v325 = v324;
															v326 = bic_r(v318, v325);
															v327 = any(&v326);
															if v327 {
																'b76: {
																	v330 = fla((fp as u64).wrapping_add(1792), 80);
																	cpy(at((fp as u64).wrapping_add(1792), iota(0), 80), l64(v226), &v326, 80);
																	v332 = add64(a0, splat64(352u64 as u64));
																	v333 = lda_u32(v332, v326);
																	v334 = cne_r(v333, splat(4294967295u32 as u32));
																	v335 = v334;
																	v336 = and_r(v326, v335);
																	v337 = any(&v336);
																	if v337 {
																		v345 = lda_u32(v332, v336);
																		v346 = i74bd6b5b7d04d110(cx, fp.wrapping_add(5120), v336, v330, v222, v345);
																		v348 = lda_u64(add64(a0, splat64(360u64 as u64)), v336);
																		v350 = bsl_r(v336, ge64s(v346, v348), v334);
																		v353 = v350;
																		break 'b76;
																	} else {
																		v353 = v334;
																		break 'b76;
																	}
																}
																v354 = bsl_r(v326, v353, v324);
																v340 = v354;
																break 'b75;
															} else {
																v340 = v324;
																break 'b75;
															}
														}
														'b81: {
															v341 = v340;
															v342 = and_r(v318, v341);
															v343 = any(&v342);
															if v343 {
																'b82: {
																	v357 = lda_u64(add64(v226, splat64(72u64 as u64)), v342);
																	v359 = ne64(v357, splat64(0u64 as u64));
																	v360 = and_r(v342, v359);
																	v361 = any(&v360);
																	if v361 {
																		{ let mut b = bits(&v360); if b != 0 { let a = l64(add64(v357, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																		break 'b82;
																	} else {
																		break 'b82;
																	}
																}
																v373 = orr_r(v316, v342);
																v364 = v373;
																break 'b81;
															} else {
																v364 = v316;
																break 'b81;
															}
														}
														v365 = bic_r(v318, v364);
														v366 = bic_r(v365, v177);
														v367 = any(&v366);
														if v367 {
															'b89: {
																v376 = lda_u32(add64(a0, splat64(308u64 as u64)), v366);
																v378 = lda_u32(add64(a0, splat64(312u64 as u64)), v366);
																v379 = iea48586d9fa216dc(cx, fp.wrapping_add(1536), v366, a0, v376, v378, v226, v222);
																v380 = v379;
																v381 = and_r(v366, v380);
																v382 = any(&v381);
																if v382 {
																	'b90: {
																		v386 = lda_u64(add64(v226, splat64(72u64 as u64)), v381);
																		v388 = ne64(v386, splat64(0u64 as u64));
																		v389 = and_r(v381, v388);
																		v390 = any(&v389);
																		if v390 {
																			{ let mut b = bits(&v389); if b != 0 { let a = l64(add64(v386, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																			break 'b90;
																		} else {
																			break 'b90;
																		}
																	}
																	v403 = bsl_r(v381, v222, v178);
																	v404 = orr_r(v177, v381);
																	(v393, v394) = (v404, v403);
																	break 'b89;
																} else {
																	(v393, v394) = (v177, v178);
																	break 'b89;
																}
															}
															v395 = bic_r(v366, v364);
															v396 = bic_r(v395, v393);
															v397 = any(&v396);
															if v397 {
																v407 = lda_u64(add64(v226, splat64(72u64 as u64)), v396);
																v409 = ne64(v407, splat64(0u64 as u64));
																v410 = and_r(v396, v409);
																v411 = any(&v410);
																if v411 {
																	{ let mut b = bits(&v410); if b != 0 { let a = l64(add64(v407, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																	(v295, v296) = (v393, v394);
																	break 'b60;
																} else {
																	(v295, v296) = (v393, v394);
																	break 'b60;
																}
															} else {
																(v295, v296) = (v393, v394);
																break 'b60;
															}
														} else {
															(v295, v296) = (v177, v178);
															break 'b60;
														}
													} else {
														(v295, v296) = (v177, v178);
														break 'b60;
													}
												} else {
													(v295, v296) = (v177, v178);
													break 'b60;
												}
											}
											v297 = bic_r(v190, v295);
											(v176, v177, v178) = (v297, v295, v296);
											continue 'l18;
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								}
								v181 = bic_r(v52, v177);
								v182 = any(&v181);
								if v182 {
									v418 = add64(a0, splat64(316u64 as u64));
									v419 = lda_u32(v418, v181);
									v421 = ceq_r(v419, splat(4294967295u32 as u32));
									v422 = and_r(v181, v421);
									v423 = bsl_r(v422, splat(4294967295u32 as u32), v178);
									v424 = orr_r(v177, v422);
									v425 = bic_r(v181, v424);
									v426 = any(&v425);
									if v426 {
										v429 = lda_u32(v418, v425);
										ib3abe3e76d178c40(cx, fp.wrapping_add(1536), v425, a0, v429);
										(v171, v172) = (v424, v423);
										break 'b19;
									} else {
										(v171, v172) = (v424, v423);
										break 'b19;
									}
								} else {
									(v171, v172) = (v177, v178);
									break 'b19;
								}
							}
						} else {
							(v171, v172) = (v48, v49);
							break 'b19;
						}
					}
					v173 = bic_r(v43, v171);
					v174 = any(&v173);
					if v174 {
						(v43, v44, v45) = (v173, v171, v172);
						continue 'l3;
					} else {
						v41 = v172;
						break 'b4;
					}
				}
			}
		} else {
			v39 = if6a9183a1b76e571(cx, fp.wrapping_add(0), v2, v32);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}

/// `house_probe`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id693b2dd12549bff(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i0c6e21ec3f419a65(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `probe_may`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id6c1eb1c22d7ac00(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v11: R<2>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v56: u32;
	let mut v60: R<2>;
	let mut v65: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v84: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v86: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v111: u64;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v121: u32;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v152: R<4>;
	let mut v139: R<4>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v153: bool;
	let mut v140: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v179: u32;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v155: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v156: R<2>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v176: u32;
	'b4: {
		v8 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v22 = false;
		v23 = (l64(a0)[first(&v8) & 7] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v8, v25);
		v27 = any(&v26);
		if v27 {
			v29 = if7c502eb9662b5bd(cx, fp.wrapping_add(4096), v8, a0, a1);
			v30 = add64(v29, splat64(432u64 as u64));
			v32 = lda_u32(add64(v30, splat64(24u64 as u64)), v8);
			(v38, v39, v40, v41) = (v8, 0u32, v11, splat(if v22 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(splat(v39 as u32), v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v56 = 64u32.wrapping_add(v39.wrapping_mul(16u32));
							v60 = lda_u32(add64(v30, splat64(((v56.wrapping_add(4u32) as u64)) as u64)), v51);
							v65 = lda_u64(add64(v29, splat64(((400u32.wrapping_add(8u32.wrapping_mul(v39)) as u64)) as u64)), v51);
							v68 = lda_u32(add64(v30, splat64(((v56 as u64)) as u64)), v51);
							v70 = cne_r(and_r(v68, splat(16u32 as u32)), splat(0u32 as u32));
							v71 = v70;
							v72 = and_r(v51, v71);
							v73 = add64(a0, splat64(304u64 as u64));
							v74 = lda_u32(v73, v72);
							v76 = and_r(v70, ceq_r(v60, v74));
							v78 = and_r(v76, ne64(v65, splat64(0u64 as u64)));
							(v81, v82, v83) = (v51, 0u32, v78);
							'l10: loop {
								'b15: {
									v84 = any(&v81);
									if v84 {
										v97 = and_r(clt_r(splat(v82 as u32), v60), v83);
										v98 = and_r(v81, v97);
										v99 = any(&v98);
										if v99 {
											v106 = lda_u8(add64(v30, splat64(((v56.wrapping_add(8u32).wrapping_add(v82) as u64)) as u64)), v98);
											v107 = v106;
											v109 = lda_u64(add64(a0, splat64(280u64 as u64)), v98);
											v111 = (4u32.wrapping_mul(v82) as u64);
											v116 = bsl_r(v98, ceq_r(v107, and_r((lo::<2, 4>(shr64(v109, (v111 as u32) % 64))), splat(15u32 as u32))), v83);
											v117 = bic_r(v98, v40);
											v118 = any(&v117);
											if v118 {
												v121 = v82.wrapping_add(1u32);
												(v81, v82, v83) = (v117, v121, v116);
												continue 'l10;
											} else {
												v86 = v116;
												break 'b15;
											}
										} else {
											v86 = v83;
											break 'b15;
										}
									} else {
										v86 = v83;
										break 'b15;
									}
								}
								'b22: {
									v87 = bic_r(v51, v40);
									v89 = ceq_r(v86, R([vdupq_n_u32(0); 2]));
									v90 = and_r(v87, v89);
									v91 = bic_r(v87, v90);
									v92 = bic_r(v91, v40);
									v93 = any(&v92);
									if v93 {
										'b24: {
											v124 = ie7a0200754e0f591(cx, fp.wrapping_add(4096), v92, a0, 0u32);
											v125 = lda_u32(v73, v92);
											v127 = cgt_r(v125, splat(1u32 as u32));
											v128 = and_r(v92, v127);
											v129 = any(&v128);
											if v129 {
												(v150, v151, v152) = (v128, 0u32, splat64(2611923443488327891u64 as u64));
												'l23: loop {
													'b31: {
														v153 = any(&v150);
														if v153 {
															v161 = lda_u32(v73, v150);
															v163 = clt_r(splat(v151 as u32), v161);
															v164 = and_r(v150, v163);
															v165 = any(&v164);
															if v165 {
																v168 = ie7a0200754e0f591(cx, fp.wrapping_add(4096), v164, a0, v151);
																v170 = if3a19ac111e31064(cx, fp.wrapping_add(4096), v164, 0u64, 0u32, v152, v168);
																v171 = bsl_w(v164, v170, v152);
																v172 = bic_r(v164, v40);
																v173 = any(&v172);
																if v173 {
																	v176 = v151.wrapping_add(1u32);
																	(v150, v151, v152) = (v172, v176, v171);
																	continue 'l23;
																} else {
																	v155 = v171;
																	break 'b31;
																}
															} else {
																v155 = v152;
																break 'b31;
															}
														} else {
															v155 = v152;
															break 'b31;
														}
													}
													v156 = bic_r(v128, v40);
													v157 = icb712607ec6cc54d(cx, fp.wrapping_add(4096), v156, 0u64, 0u32, v155, 24301u64);
													v159 = bsl_w(v156, v157, v124);
													v139 = v159;
													break 'b24;
												}
											} else {
												v139 = v124;
												break 'b24;
											}
										}
										v140 = lo::<2, 4>(v65);
										v142 = iab5a03801773a859(cx, fp.wrapping_add(4096), v92, 0u64, 0u32, v139);
										v143 = i98337874f3e9559a(cx, fp.wrapping_add(4096), v92, v29, v140, v142);
										v145 = ceq_r(v143, splat(0u32 as u32));
										v146 = and_r(v92, v145);
										v147 = bsl_r(v146, splat(if false { u32::MAX } else { 0 }), v41);
										v148 = orr_r(v40, v146);
										(v132, v133) = (v148, v147);
										break 'b22;
									} else {
										(v132, v133) = (v40, v41);
										break 'b22;
									}
								}
								v134 = bic_r(v51, v132);
								v135 = any(&v134);
								if v135 {
									v179 = v39.wrapping_add(1u32);
									(v38, v39, v40, v41) = (v134, v179, v132, v133);
									continue 'l3;
								} else {
									(v44, v45) = (v132, v133);
									break 'b9;
								}
							}
						} else {
							(v44, v45) = (v40, v41);
							break 'b9;
						}
					} else {
						(v44, v45) = (v40, v41);
						break 'b9;
					}
				}
				v46 = bic_r(v8, v44);
				v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = i063472a3de428af5(cx, fp.wrapping_add(0), v8, v23, a1);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

