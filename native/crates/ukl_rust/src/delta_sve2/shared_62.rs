//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `phase_gone`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn icfb2f4a44d382667(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	'b3: {
		v2 = k;
		v16 = lda_u64(a1, v2);
		v17 = lda_u64(a1, v2);
		v19 = lda_u32(add64(a1, splat64(16u64 as u64)), v2);
		v21 = lda_u32(add64(a1, splat64(20u64 as u64)), v2);
		v23 = lda_u32_o(add64(v17, splat64(28u64 as u64)), v2);
		v25 = cne_r(v23, splat(0u32 as u32));
		v26 = bic_r(v2, v25);
		v27 = bsl_r(v26, v19, v21);
		v32 = lda_u32_o(add64(v16, cat_w(add_r(v27, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 2]))), v2);
		v33 = lda_u64(a1, v2);
		v35 = lda_u32(add64(a1, splat64(24u64 as u64)), v2);
		v36 = mul_r(splat(4u32 as u32), v32);
		v40 = lda_u32_o(add64(v33, cat_w(add_r(v35, v36), R([vdupq_n_u32(0); 2]))), v2);
		v41 = fla((fp as u64).wrapping_add(10496), 24);
		v42 = (l64(a1)[first(&v2) & 7] as u64);
		v44 = eq64(a1, splat64(v42 as u64));
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			v48 = (fp as u64).wrapping_add(10496);
			v49 = (fp as u64).wrapping_add(15360);
			i33a0cca757c5acfe(cx, fp.wrapping_add(12288), v2, a1, v40, v48.wrapping_sub(v49));
			break 'b3;
		} else {
			v53 = (fp as u64).wrapping_add(10496);
			v54 = (fp as u64).wrapping_add(15360);
			i7254125dbf7a1907(cx, fp.wrapping_add(12288), v2, v42, v40, v53.wrapping_sub(v54));
			break 'b3;
		}
	}
	v59 = ld_u32(((fp as u64).wrapping_add(10496).wrapping_add(0u64)) as *const u8, iota(0), 24);
	v61 = ld_u32(((fp as u64).wrapping_add(10496).wrapping_add(16u64)) as *const u8, iota(0), 24);
	v63 = ld_u32(((fp as u64).wrapping_add(10496).wrapping_add(20u64)) as *const u8, iota(0), 24);
	v64 = sub_r(a3, v59);
	v66 = cge_r(v64, v61);
	v67 = and_r(v2, v66);
	v68 = bic_r(v2, v67);
	v69 = any(&v68);
	if v69 {
		v71 = add64(a2, splat64(352u64 as u64));
		v72 = lda_u64(v71, v68);
		v73 = lo::<2, 4>(v72);
		v74 = add_r(v63, v64);
		v75 = icb6bc2893b228e2c(cx, fp.wrapping_add(12288), v68, a0, a1, v59);
		v76 = add_r(v73, splat(40u32 as u32));
		v78 = i54c62334cac0fb17(cx, fp.wrapping_add(14336), v68, a2, v76, v74, 0u32, v75);
		v79 = lda_u64(v71, v68);
		v80 = lo::<2, 4>(v79);
		v81 = lda_u64(a1, v68);
		v83 = lda_u32(add64(a1, splat64(44u64 as u64)), v68);
		v87 = lda_u32_o(add64(v81, cat_w(add_r(v83, v36), R([vdupq_n_u32(0); 2]))), v68);
		v88 = add_r(v80, splat(40u32 as u32));
		v90 = i54c62334cac0fb17(cx, fp.wrapping_add(14336), v68, a2, v88, v74, 1u32, cat_w(v87, R([vdupq_n_u32(0); 2])));
		return ;
	} else {
		return ;
	}
}

/// `consolidate_encsum_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id00015b9d46ed418(cx: Cx) {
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
	i5afd999a164604fa(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id0025d6789dd9215(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<2>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: bool;
	let mut v35: bool;
	let mut v37: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v56: bool;
	let mut v54: bool;
	let mut v61: u32;
	let mut v59: u32;
	'b3: {
		v2 = k;
		v16 = i6095ad22454fe153(cx, fp.wrapping_add(3584), v2, a0, a1, a2, a3);
		v18 = (v16.wrapping_shr(32u64 as u32) as u32);
		v19 = (v16 as u32);
		v24 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v27 = 4u32.wrapping_add(3u32.wrapping_mul(v24)).wrapping_add(v19);
		v28 = i9c5f41e028bc8e44(cx, fp.wrapping_add(5632), v2, a0, v18, v27, 1u32);
		v29 = (v28 as u32);
		v30 = (v29 >= 240u32);
		if v30 {
			v32 = (v29 != 255u32);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v30;
			break 'b3;
		}
	}
	'b6: {
		if v35 {
			v37 = v29.wrapping_sub(239u32);
			v40 = v37;
			break 'b6;
		} else {
			v40 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v41 = a3.wrapping_sub(v40);
		v43 = i9c5f41e028bc8e44(cx, fp.wrapping_add(5632), v2, a0, v18, v27.wrapping_sub(v40), 1u32);
		v44 = (v43 as u32);
		if ((v44 == 255u32)) {
			v47 = iba2b1c8c39c051e5(cx, fp.wrapping_add(3584), v2, a0, a1, a2, 4u32, v41);
			v50 = v47;
			break 'b9;
		} else {
			v50 = v44;
			break 'b9;
		}
	}
	'b12: {
		v51 = (v50 == 0u32);
		if v51 {
			v56 = v51;
			break 'b12;
		} else {
			v54 = (v50 > v41);
			v56 = v54;
			break 'b12;
		}
	}
	'b15: {
		if v56 {
			v61 = 4294967295u32;
			break 'b15;
		} else {
			v59 = v41.wrapping_sub(v50);
			v61 = v59;
			break 'b15;
		}
	}
	return v61;
}

/// `ch_lower_fn`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id014fb396301b1d0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<2>, a7: u64, a8: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v387: R<4>;
	let mut v388: u64;
	let mut v389: u64;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v392: u64;
	let mut v393: u64;
	let mut v394: R<4>;
	let mut v13: R<2>;
	let mut v19: u32;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v397: u64;
	let mut v46: R<4>;
	let mut v395: u64;
	let mut v47: R<4>;
	let mut v396: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v143: R<4>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v163: R<4>;
	let mut v170: R<4>;
	let mut v177: R<4>;
	let mut v183: R<4>;
	let mut v186: R<2>;
	let mut v187: u32;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v207: R<2>;
	let mut v208: u32;
	let mut v209: R<2>;
	let mut v213: R<4>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<4>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v233: R<2>;
	let mut v380: R<2>;
	let mut v384: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v246: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v275: R<4>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v357: R<4>;
	let mut v358: R<4>;
	let mut v365: R<4>;
	let mut v366: R<4>;
	let mut v373: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v375: u32;
	'b3: {
		v3 = k;
		v387 = fla((fp as u64).wrapping_add(0), 4);
		v388 = (fp as u64).wrapping_add(0);
		v389 = a7.wrapping_sub(v388);
		v390 = add64(v387, splat64(v389 as u64));
		v391 = fla((fp as u64).wrapping_add(0), 4);
		v392 = (fp as u64).wrapping_add(0);
		v393 = a8.wrapping_sub(v392);
		v394 = add64(v391, splat64(v393 as u64));
		v13 = R([vdupq_n_u32(0); 2]);
		v19 = 0u32;
		v36 = add64(a0, splat64(180u64 as u64));
		v37 = lda_u32(v36, v3);
		v38 = iaefd592558674adb(cx, fp.wrapping_add(23552), v3, a0, v37, a6, splat(2u32 as u32));
		v39 = lda_u32(v36, v3);
		v40 = iaefd592558674adb(cx, fp.wrapping_add(23552), v3, a0, v39, a6, splat(3u32 as u32));
		v41 = lda_u32(v36, v3);
		v42 = iaefd592558674adb(cx, fp.wrapping_add(15872), v3, a0, v41, a6, splat(5u32 as u32));
		v43 = i724e6faaac95cf82(cx, fp.wrapping_add(15872), v3, a0, a4, a5, v38, v40);
		v44 = fla((fp as u64).wrapping_add(10496), 4);
		v397 = (fp as u64).wrapping_add(10496);
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v46 = fla((fp as u64).wrapping_add(9984), 4);
		v395 = (fp as u64).wrapping_add(9984);
		v47 = fla((fp as u64).wrapping_add(10240), 4);
		v396 = (fp as u64).wrapping_add(10240);
		v48 = i6ca988fde16eb3b0(cx, fp.wrapping_add(15872), v3, a0, a1, a2, a3, a4, a5, a6, v43, v395, v396);
		v49 = v48;
		v50 = and_r(v3, v49);
		v51 = bic_r(v3, v49);
		v52 = any(&v50);
		if v52 {
			v54 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(4 * r))));
			v55 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(4 * r))));
			v56 = i5142e00d8cbf0eb1(cx, fp.wrapping_add(15872), v50, a1, v42, v43, v54, v55, v397);
			v59 = v56;
			break 'b3;
		} else {
			v59 = splat(v19 as u32);
			break 'b3;
		}
	}
	'b6: {
		v60 = bsl_r(v51, splat(4294967295u32 as u32), v59);
		v62 = ceq_r(v60, splat(4294967295u32 as u32));
		v63 = and_r(v3, v62);
		v64 = any(&v63);
		if v64 {
			v67 = ceq_r(v43, splat(0u32 as u32));
			v68 = bic_r(v63, v67);
			v71 = ib0e89cfb7bd64f32(cx, fp.wrapping_add(15872), v63, a1, v42, bsl_r(v68, sub_r(v43, splat(1u32 as u32)), splat(0u32 as u32)));
			v73 = ceq_r(v71, splat(4294967295u32 as u32));
			v74 = bic_r(v63, v73);
			v75 = bsl_r(v74, splat(11u32 as u32), splat(10u32 as u32));
			(v78, v79) = (v63, v75);
			break 'b6;
		} else {
			(v78, v79) = (v13, splat(v19 as u32));
			break 'b6;
		}
	}
	'b11: {
		v80 = bic_r(v3, v78);
		v81 = any(&v80);
		if v81 {
			'b12: {
				v83 = sub_r(v43, splat(1u32 as u32));
				v84 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r))));
				v85 = i2927a0f6b4071967(cx, fp.wrapping_add(15872), v80, a1, v84);
				v86 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r))));
				v92 = lda_u32_o(add64(a1, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v86)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v80);
				v93 = and_r(v92, splat(255u32 as u32));
				v95 = cne_r(v60, splat(0u32 as u32));
				v96 = and_r(v80, v95);
				v97 = any(&v96);
				if v97 {
					v102 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r))));
					v103 = add_r(splat(1u32 as u32), v60);
					v105 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v102));
					v110 = lda_u32_o(add64(a1, cat_w(add_r(v105, mul_r(splat(4u32 as u32), v103)), R([vdupq_n_u32(0); 2]))), v96);
					v113 = bsl_r(v96, and_r(R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v93);
					v116 = bsl_r(v96, and_r(R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32)), v83);
					v118 = bsl_r(v96, R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-(((20u32 as u32) % 32) as i32))))), splat(528u32 as u32));
					v120 = and_r(R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(15u32 as u32));
					v123 = and_r(v85, clt_r(v120, splat(2u32 as u32)));
					v124 = bic_r(v96, v123);
					v127 = bsl_r(v96, bsl_r(v124, v120, sub_r(splat(1u32 as u32), v120)), v83);
					(v130, v131, v132, v133) = (v116, v113, v118, v127);
					break 'b12;
				} else {
					(v130, v131, v132, v133) = (v83, v93, splat(528u32 as u32), v83);
					break 'b12;
				}
			}
			sta_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 2]))), v80, splat(9u32 as u32));
			v143 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32_o(v143, v80, (lo::<2, 4>(v42)));
			v150 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
			v151 = add_r(v130, splat(1u32 as u32));
			sta_u32_o(v150, v80, v151);
			sta_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v80, v131);
			v163 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32_o(v163, v80, (lo::<2, 4>(v38)));
			v170 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32_o(v170, v80, (lo::<2, 4>(v40)));
			v177 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v177, v80, splat(4294967295u32 as u32));
			v183 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v183, v80, splat(0u32 as u32));
			(v186, v187, v188, v189, v190, v191) = (v80, 0u32, splat(4294967295u32 as u32), v79, v78, splat(0u32 as u32));
			'l13: loop {
				'b18: {
					v192 = any(&v186);
					if v192 {
						v202 = cle_r(splat(v187 as u32), v130);
						v203 = and_r(v186, v202);
						v204 = any(&v203);
						if v204 {
							'b25: {
								v207 = add_r(a3, splat(8u32 as u32));
								v208 = 4u32.wrapping_mul(v187);
								v209 = add_r(v207, splat(v208 as u32));
								v213 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v209)), R([vdupq_n_u32(0); 2])));
								sta_u32(v213, v203, splat(0u32 as u32));
								v216 = ceq_r(splat(v187 as u32), v130);
								v217 = bic_r(v203, v216);
								v220 = bsl_r(v217, and_r(R(core::array::from_fn(|r| vshlq_u32(v132.0[r], vdupq_n_s32(-(((v208 as u32) % 32) as i32))))), splat(15u32 as u32)), splat(4294967295u32 as u32));
								v221 = fla((fp as u64).wrapping_add(14336), 8);
								stj_u64(v203, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(14336)).wrapping_add(j as u64 * 8)) as *mut u8);
								v224 = cne_r(v220, splat(15u32 as u32));
								v225 = and_r(v203, v224);
								v226 = any(&v225);
								if v226 {
									'b28: {
										v229 = bic_r(v225, v216);
										v230 = any(&v229);
										if v230 {
											'b31: {
												v241 = ceq_r(v220, splat(14u32 as u32));
												v242 = bic_r(v229, v241);
												v243 = any(&v242);
												if v243 {
													v255 = and_r(v85, clt_r(v220, splat(2u32 as u32)));
													v256 = bic_r(v242, v255);
													v259 = bsl_r(v242, bsl_r(v256, v220, sub_r(splat(1u32 as u32), v220)), v83);
													v262 = v259;
													break 'b31;
												} else {
													v262 = v83;
													break 'b31;
												}
											}
											v263 = bsl_r(v229, v262, v133);
											v246 = v263;
											break 'b28;
										} else {
											v246 = v133;
											break 'b28;
										}
									}
									'b37: {
										v247 = i42acad04eaa537cf(cx, fp.wrapping_add(15872), v225, a0, a1, a4, a5, a6, v246);
										v249 = ceq_r(v247, splat(4294967295u32 as u32));
										v250 = bic_r(v225, v249);
										v251 = any(&v250);
										if v251 {
											v266 = i4bef4c48352c3a2d(cx, fp.wrapping_add(15872), v250, a0, a4, cat_w(v247, R([vdupq_n_u32(0); 2])), v221);
											v267 = bsl_r(v250, v266, splat(0u32 as u32));
											v270 = v267;
											break 'b37;
										} else {
											v270 = splat(0u32 as u32);
											break 'b37;
										}
									}
									v271 = bsl_r(v225, v270, splat(7u32 as u32));
									v272 = and_r(v225, v249);
									stj_u64(v272, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(14336)).wrapping_add(j as u64 * 8)) as *mut u8);
									v233 = v271;
									break 'b25;
								} else {
									v233 = splat(7u32 as u32);
									break 'b25;
								}
							}
							'b36: {
								v235 = ceq_r(v233, splat(1u32 as u32));
								v236 = and_r(v203, v235);
								v237 = bic_r(v203, v235);
								v238 = any(&v236);
								if v238 {
									v275 = ld64n((fp as u64).wrapping_add(14336) as u64);
									v276 = i0978926a3f0b12c5(cx, fp.wrapping_add(15872), v236, a1, a2, v209, v275);
									v278 = cne_r(v276, splat(4294967295u32 as u32));
									v279 = and_r(v236, v278);
									v280 = bic_r(v236, v278);
									v281 = bsl_r(v279, splat(2u32 as u32), v233);
									v287 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v276, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v279);
									v288 = bsl_r(v279, v287, splat(0u32 as u32));
									v289 = any(&v280);
									if v289 {
										'b42: {
											v314 = and_r(v280, v216);
											v315 = bic_r(v280, v216);
											v316 = any(&v314);
											if v316 {
												v319 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v389 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
												v320 = bsl_r(v314, v319, v188);
												v321 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v389 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
												{ let v = add_r(v321, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v389 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v314, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v389 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v326 = bsl_r(v314, orr_r(orr_r(v320, splat(64768u32 as u32)), splat(0u32 as u32)), v288);
												(v329, v330) = (v326, v320);
												break 'b42;
											} else {
												(v329, v330) = (v288, v188);
												break 'b42;
											}
										}
										v331 = bsl_r(v315, splat(11u32 as u32), v189);
										v332 = orr_r(v190, v315);
										(v292, v293, v294, v295, v296) = (v281, v331, v332, v329, v330);
										break 'b36;
									} else {
										(v292, v293, v294, v295, v296) = (v281, v189, v190, v288, v188);
										break 'b36;
									}
								} else {
									(v292, v293, v294, v295, v296) = (v233, v189, v190, splat(0u32 as u32), v188);
									break 'b36;
								}
							}
							'b43: {
								v298 = ceq_r(v292, splat(6u32 as u32));
								v299 = and_r(v237, v298);
								v300 = bic_r(v237, v298);
								v302 = cne_r(splat(v187 as u32), v130);
								v303 = and_r(v299, v302);
								v304 = bsl_r(v303, splat(11u32 as u32), v293);
								v305 = orr_r(v294, v303);
								v307 = ceq_r(v292, splat(0u32 as u32));
								v308 = and_r(v300, v307);
								v309 = bsl_r(v308, splat(8u32 as u32), v304);
								v310 = orr_r(v305, v308);
								v311 = bic_r(v203, v310);
								v312 = any(&v311);
								if v312 {
									v334 = ceq_r(v292, splat(2u32 as u32));
									v336 = orr_r(v334, ceq_r(v292, splat(4u32 as u32)));
									v338 = orr_r(v336, ceq_r(v292, splat(5u32 as u32)));
									v341 = orr_r(v338, ceq_r(v292, splat(7u32 as u32)));
									v342 = and_r(v311, v341);
									v345 = bsl_r(v342, orr_r(v191, splat(1u32.wrapping_shl(v187 as u32) as u32)), v191);
									sta_u32(v213, v311, v292);
									sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v209, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v311, v295);
									v357 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v209, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
									v358 = ld64n((fp as u64).wrapping_add(14336) as u64);
									sta_u32(v357, v311, (lo::<2, 4>(v358)));
									v365 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v209, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
									v366 = ld64n((fp as u64).wrapping_add(14336) as u64);
									sta_u32(v365, v311, (lo::<2, 4>(shr64(v366, (32u64 as u32) % 64))));
									v373 = v345;
									break 'b43;
								} else {
									v373 = v191;
									break 'b43;
								}
							}
							if v312 {
								v375 = v187.wrapping_add(1u32);
								(v186, v187, v188, v189, v190, v191) = (v311, v375, v296, v309, v310, v373);
								continue 'l13;
							} else {
								(v194, v195, v196, v197) = (v310, v296, v373, v309);
								break 'b18;
							}
						} else {
							(v194, v195, v196, v197) = (v190, v188, v191, v189);
							break 'b18;
						}
					} else {
						(v194, v195, v196, v197) = (v190, v188, v191, v189);
						break 'b18;
					}
				}
				v198 = bic_r(v80, v194);
				v199 = any(&v198);
				if v199 {
					sta_u32(v177, v198, v195);
					sta_u32(v183, v198, v196);
					v380 = add_r(a3, splat(8u32 as u32));
					{ let v = add_r(v380, mul_r(splat(4u32 as u32), v151)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v393 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v198, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v393 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v384 = bsl_r(v198, splat(0u32 as u32), v197);
					v100 = v384;
					break 'b11;
				} else {
					v100 = v197;
					break 'b11;
				}
			}
		} else {
			v100 = v79;
			break 'b11;
		}
	}
	return v100;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id017ba1c46ec3e13(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v49: R<2>;
	let mut v61: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	'b4: {
		v2 = k;
		v14 = 0u32;
		v17 = i491e8428a7f92113(cx, fp.wrapping_add(3584), v2, splat64(a0 as u64), a1, splat64(a2 as u64), a3);
		v19 = lo::<2, 4>(shr64(v17, (32u64 as u32) % 64));
		v20 = lo::<2, 4>(v17);
		v25 = lda_u32_o(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
		v28 = add_r(add_r(splat(4u32 as u32), mul_r(splat(3u32 as u32), v25)), v20);
		v29 = i01f52b41d832f55b(cx, fp.wrapping_add(5632), v2, a0, v19, v28, 1u32);
		v30 = lo::<2, 4>(v29);
		v31 = cge_r(v30, splat(240u32 as u32));
		v34 = and_r(v31, cne_r(v30, splat(255u32 as u32)));
		v35 = bic_r(v2, v34);
		v37 = bsl_r(v35, splat(0u32 as u32), sub_r(v30, splat(239u32 as u32)));
		v38 = sub_r(a3, v37);
		v40 = i01f52b41d832f55b(cx, fp.wrapping_add(5632), v2, a0, v19, sub_r(v28, v37), 1u32);
		v41 = lo::<2, 4>(v40);
		v43 = ceq_r(v41, splat(255u32 as u32));
		v44 = and_r(v2, v43);
		v45 = any(&v44);
		if v45 {
			(v58, v59, v60) = (v44, v44, splat(v14 as u32));
			'l3: loop {
				v61 = any(&v58);
				if v61 {
					v63 = iota(cx.lid0 % 32);
					v64 = (words2(v63)[first(&v58) & 7] as u32);
					v66 = ceq_r(v63, splat(v64 as u32));
					v67 = and_r(v58, v66);
					v68 = (l64(a1)[first(&v67) & 7] as u64);
					v69 = (words2(v38)[first(&v67) & 7] as u32);
					v70 = iba2b1c8c39c051e5(cx, fp.wrapping_add(3584), v67, a0, v68, a2, 4u32, v69);
					v71 = bsl_r(v67, splat(v70 as u32), v60);
					v72 = bic_r(v58, v67);
					(v58, v59, v60) = (v72, v67, v71);
					continue 'l3;
				} else {
					v74 = bsl_r(v44, v60, v41);
					v49 = v74;
					break 'b4;
				}
			}
		} else {
			v49 = v41;
			break 'b4;
		}
	}
	v50 = ceq_r(v49, splat(0u32 as u32));
	v53 = orr_r(v50, cgt_r(v49, v38));
	v54 = bic_r(v2, v53);
	return bsl_r(v54, sub_r(v38, v49), splat(4294967295u32 as u32));
}

/// `clif_f17_number`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id04bb8740533f5ed(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v24: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	let mut v38: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v41: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b4: {
		v1 = k;
		v10 = 0u32;
		v17 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ia034b7bbbed71350(cx, fp.wrapping_add(2048), v1, a0, v17, a3, 1u32);
		v19 = lo::<2, 4>(v18);
		v24 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v26 = clt_r(v19, splat(v24 as u32));
		v27 = and_r(v1, v26);
		v28 = bic_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = sub_r(v19, splat(v24 as u32));
			v36 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v38 = add_r(splat(v24 as u32), mul_r(v31, splat(v36 as u32)));
			(v43, v44, v45) = (v28, v28, splat(v10 as u32));
			'l3: loop {
				v46 = any(&v43);
				if v46 {
					v48 = iota(cx.lid0 % 32);
					v49 = (words2(v48)[first(&v43) & 7] as u32);
					v51 = ceq_r(v48, splat(v49 as u32));
					v52 = and_r(v43, v51);
					v53 = (words2(a3)[first(&v52) & 7] as u32);
					v54 = iba2b1c8c39c051e5(cx, fp.wrapping_add(2048), v52, a0, a1, a2, 0u32, v53);
					v55 = bsl_r(v52, splat(v54 as u32), v45);
					v56 = bic_r(v43, v52);
					(v43, v44, v45) = (v56, v52, v55);
					continue 'l3;
				} else {
					v59 = bsl_r(v28, add_r(v38, v45), v19);
					v41 = v59;
					break 'b4;
				}
			}
		} else {
			v41 = v19;
			break 'b4;
		}
	}
	return v41;
}

/// `k0_pass_keep_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id06342306e16adfd(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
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
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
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
				v61 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v53, v59);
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
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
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
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `semi_change_semi_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id06a51e0a1315fc2(cx: Cx) {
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
	i9d8c1a03eb8e3e7c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ic_runs`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id0cbf6dfa67cca4e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u64 {
	let mut v3: R<2>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((56u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(56u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `xt_full`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id0cf9aebcffebd90(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u32, a6: u32, a7: u32, a8: u32, a9: u32, a10: u32, a11: u64) {
	let mut v0: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: u64;
	v0 = k;
	v24 = (fp as u64).wrapping_add(9728);
	core::ptr::copy((a0 as u64) as *const u8, (v24 as u64) as *mut u8, 176);
	v26 = v24.wrapping_add(200u64);
	core::ptr::copy((a4 as u64) as *const u8, (v26 as u64) as *mut u8, 56);
	v28 = (fp as u64).wrapping_add(18944);
	v29 = a11.wrapping_add(v28);
	v30 = v29.wrapping_add(0u64);
	v31 = v24.wrapping_add(0u64);
	core::ptr::copy((v31 as u64) as *const u8, (v30 as u64) as *mut u8, 176);
	v33 = v29.wrapping_add(200u64);
	core::ptr::copy((v26 as u64) as *const u8, (v33 as u64) as *mut u8, 56);
	(((v29.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v29.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v29.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(a3);
	(((v29.wrapping_add(256u64) as u64)) as *mut u32).write_unaligned(a5);
	(((v29.wrapping_add(260u64) as u64)) as *mut u32).write_unaligned(a6);
	(((v29.wrapping_add(264u64) as u64)) as *mut u32).write_unaligned(a7);
	(((v29.wrapping_add(268u64) as u64)) as *mut u32).write_unaligned(a8);
	(((v29.wrapping_add(272u64) as u64)) as *mut u32).write_unaligned(a9);
	(((v29.wrapping_add(276u64) as u64)) as *mut u32).write_unaligned(a10);
	return ;
}

/// `sk_clear_form`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id0e7463168db3ccf(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: u32) {
	let mut v1: R<2>;
	let mut v23: u8;
	let mut v24: u32;
	let mut v27: u32;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v44: u64;
	let mut v58: bool;
	let mut v51: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: u64;
	let mut v73: R<2>;
	'b3: {
		v1 = k;
		if ((a3.wrapping_sub(a2) >= 2u32)) {
			v23 = (((a1.wrapping_add(((a2.wrapping_add(1u32) as u64))) as u64)) as *const u8).read_unaligned();
			v24 = (v23 as u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = 4294967295u32;
			break 'b3;
		}
	}
	'b7: {
		if ((v27 == 1u32)) {
			(v34, v35) = (v1, a4);
			'l6: loop {
				v36 = any(&v34);
				if v36 {
					v39 = clt_r(v35, splat(4096u32 as u32));
					v40 = and_r(v34, v39);
					v41 = any(&v40);
					if v41 {
						v44 = a0.wrapping_add(2384u64);
						{ let (v, ix, km): (R<2>, R<2>, R<2>) = (splat(0u32 as u32), v35, v40); for r in 0..2 { scatter_u32((0u64.wrapping_add((v44 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
						if v41 {
							v51 = add_r(v35, splat(a5 as u32));
							(v34, v35) = (v40, v51);
							continue 'l6;
						} else {
							break 'b7;
						}
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
		} else {
			break 'b7;
		}
	}
	if ((v27 == 3u32)) {
		(v56, v57) = (v1, a4);
		'l14: loop {
			v58 = any(&v56);
			if v58 {
				v61 = clt_r(v57, splat(8192u32 as u32));
				v62 = and_r(v56, v61);
				v63 = any(&v62);
				if v63 {
					v66 = a0.wrapping_add(51536u64);
					{ let (v, ix, km): (R<2>, R<2>, R<2>) = (splat(0u32 as u32), v57, v62); for r in 0..2 { scatter_u32((0u64.wrapping_add((v66 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
					if v63 {
						v73 = add_r(v57, splat(a5 as u32));
						(v56, v57) = (v62, v73);
						continue 'l14;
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

/// `wv_xprobe`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id104a071df84812e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: bool;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v35: u64;
	let mut v36: u64;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v106: bool;
	let mut v118: u32;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v116: R<2>;
	v2 = k;
	v17 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v21, v22, v23, v24, v25, v26, v27) = (v2, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v28 = any(&v21);
			if v28 {
				v56 = add_r(a2, splat(8u32 as u32));
				v59 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v21, v56), 1);
				v60 = clt_r(splat(v22 as u32), v59);
				v63 = and_r(v60, clt_r(v23, splat(2u32 as u32)));
				v64 = and_r(v21, v63);
				v65 = any(&v64);
				if v65 {
					'b9: {
						v68 = i4c5e9a09f27d836d(cx, fp.wrapping_add(46592), v64, v19, a3, v22);
						v69 = ceq_r(v68, splat(4294967295u32 as u32));
						v70 = v69;
						v71 = bic_r(v64, v70);
						v72 = any(&v71);
						if v72 {
							v75 = idded296bebfcee05(cx, fp.wrapping_add(46592), v71, a0, a1, a2, v22);
							v77 = bsl_r(v71, ceq_r(v75, R([vdupq_n_u32(0); 2])), v69);
							v80 = v77;
							break 'b9;
						} else {
							v80 = v69;
							break 'b9;
						}
					}
					'b14: {
						v81 = v80;
						v82 = and_r(v64, v81);
						v83 = bic_r(v64, v82);
						v84 = any(&v83);
						if v84 {
							'b15: {
								v87 = ceq_r(v23, splat(0u32 as u32));
								v88 = and_r(v83, v87);
								v89 = bic_r(v83, v87);
								v90 = any(&v88);
								if v90 {
									v99 = bsl_r(v88, v68, v24);
									v100 = i567e0ffd9fcbd354(cx, fp.wrapping_add(46592), v88, a0, a1, a2, v22);
									v101 = bsl_w(v88, v100, v25);
									(v104, v105) = (v99, v101);
									break 'b15;
								} else {
									(v104, v105) = (v24, v25);
									break 'b15;
								}
							}
							'b20: {
								v106 = any(&v89);
								if v106 {
									v108 = bsl_r(v89, v68, v26);
									v109 = i567e0ffd9fcbd354(cx, fp.wrapping_add(46592), v89, a0, a1, a2, v22);
									v110 = bsl_w(v89, v109, v27);
									(v113, v114) = (v108, v110);
									break 'b20;
								} else {
									(v113, v114) = (v26, v27);
									break 'b20;
								}
							}
							v116 = bsl_r(v83, add_r(v23, splat(1u32 as u32)), v23);
							(v93, v94, v95, v96, v97) = (v116, v104, v105, v113, v114);
							break 'b14;
						} else {
							(v93, v94, v95, v96, v97) = (v23, v24, v25, v26, v27);
							break 'b14;
						}
					}
					if v65 {
						v118 = v22.wrapping_add(1u32);
						(v21, v22, v23, v24, v25, v26, v27) = (v64, v118, v93, v94, v95, v96, v97);
						continue 'l1;
					} else {
						(v30, v31, v32, v33, v34) = (v93, v94, v96, v95, v97);
						break 'b6;
					}
				} else {
					(v30, v31, v32, v33, v34) = (v23, v24, v26, v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31, v32, v33, v34) = (v23, v24, v26, v25, v27);
				break 'b6;
			}
		}
		v35 = (fp as u64).wrapping_add(11264);
		v36 = (fp as u64).wrapping_add(64512);
		i37e4de58496ae7b5(cx, fp.wrapping_add(46592), v2, a0, a4, v35.wrapping_sub(v36));
		v39 = fla((fp as u64).wrapping_add(11568), 368);
		stj_u32(v2, v30, |j| (((fp as u64).wrapping_add(11568)).wrapping_add(j as u64 * 368)) as *mut u8);
		v41 = fla((fp as u64).wrapping_add(11544), 368);
		v42 = cat_w(v31, R([vdupq_n_u32(0); 2]));
		stj_u64(v2, orr_r(v42, shl64(cat_w(v32, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 368)) as *mut u8);
		v47 = fla((fp as u64).wrapping_add(11528), 368);
		stj_u64(v2, v33, |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 368)) as *mut u8);
		v49 = fla((fp as u64).wrapping_add(11536), 368);
		stj_u64(v2, v34, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 368)) as *mut u8);
		v51 = fla((fp as u64).wrapping_add(11264), 368);
		v52 = fla((fp as u64).wrapping_add(34816), 368);
		cpyb((fp as u64).wrapping_add(34816).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(11264), &v2, 368);
		return ;
	}
}

/// `clif_f16_number`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id12f5d633ce49e4f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v22: u32;
	let mut v38: u32;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v33: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v14 = i027e24201ff6a4ea(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, a3.wrapping_shr(10u32 as u32));
		v16 = i9c5f41e028bc8e44(cx, fp.wrapping_add(4608), v2, a0, v14, ((a3 & 1023u32)), 1u32);
		v17 = (v16 as u32);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 < v22)) {
			v38 = v17;
			break 'b3;
		} else {
			v26 = i84dd810b47fc7bcc(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, a3);
			v27 = (v26 as u32);
			v28 = v17.wrapping_sub(v22);
			v33 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v36 = v22.wrapping_add(v28.wrapping_mul(v33)).wrapping_add(v27);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id133974328ec98cb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<2>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v18.wrapping_add(((a1.wrapping_mul(136u32) as u64)));
}

/// `wave_retract_header_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id139d836f388acb7(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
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
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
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
				v61 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v53, v59);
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
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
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
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `phase_encplan`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id1667ed7c8f038bf(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<2>;
	let mut v18: R<2>;
	let mut v36: u32;
	let mut v46: i64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v74: bool;
	let mut v76: u32;
	let mut v86: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v100: bool;
	let mut v118: u32;
	let mut v121: i64;
	let mut v124: i32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v134: i64;
	let mut v137: i32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v144: i64;
	let mut v147: i32;
	let mut v151: u32;
	let mut v102: u32;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v237: R<2>;
	let mut v238: u32;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v247: R<2>;
	let mut v158: u32;
	let mut v161: i64;
	let mut v164: i32;
	let mut v168: u32;
	let mut v244: u32;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v110: u32;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v208: R<2>;
	let mut v260: u32;
	let mut v261: u64;
	let mut v263: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v272: u32;
	let mut v273: u64;
	let mut v274: u64;
	let mut v277: u32;
	let mut v279: u32;
	let mut v280: u32;
	let mut v290: u32;
	let mut v291: u64;
	let mut v292: u64;
	let mut v296: u32;
	let mut v297: R<2>;
	let mut v298: u32;
	let mut v299: u32;
	let mut v300: bool;
	let mut v302: bool;
	let mut v176: u32;
	let mut v177: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v182: u32;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: u64;
	let mut v193: u64;
	let mut v194: u64;
	let mut v197: u64;
	let mut v198: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: bool;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v306: u32;
	let mut v317: u64;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v328: u32;
	let mut v329: u64;
	let mut v330: u64;
	let mut v331: u64;
	let mut v333: u64;
	let mut v334: u64;
	let mut v335: u64;
	let mut v337: u64;
	let mut v338: u64;
	let mut v339: u64;
	let mut v341: u64;
	let mut v343: u64;
	let mut v345: u64;
	let mut v348: u32;
	let mut v349: u32;
	let mut v355: u32;
	let mut v356: u64;
	let mut v357: u64;
	let mut v361: i64;
	let mut v363: i64;
	let mut v364: R<4>;
	let mut v365: R<4>;
	let mut v366: u32;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v229: u32;
	let mut v371: bool;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v710: R<2>;
	let mut v711: u32;
	let mut v712: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v310: u32;
	let mut v374: R<4>;
	let mut v378: bool;
	let mut v427: bool;
	let mut v700: u32;
	let mut v714: u32;
	let mut v715: u32;
	let mut v716: u64;
	let mut v718: u64;
	let mut v719: u32;
	let mut v720: u32;
	let mut v723: u32;
	let mut v724: u64;
	let mut v725: u64;
	let mut v726: u64;
	let mut v728: u64;
	let mut v729: u64;
	let mut v730: u64;
	let mut v732: u64;
	let mut v733: u64;
	let mut v734: u64;
	let mut v736: u64;
	let mut v738: u64;
	let mut v740: bool;
	let mut v221: u32;
	let mut v311: bool;
	let mut v381: u64;
	let mut v384: u64;
	let mut v386: u64;
	let mut v388: u64;
	let mut v391: u64;
	let mut v393: u64;
	let mut v396: u32;
	let mut v397: u32;
	let mut v403: u32;
	let mut v404: u64;
	let mut v405: u64;
	let mut v408: u64;
	let mut v409: u64;
	let mut v412: u64;
	let mut v413: u64;
	let mut v416: u64;
	let mut v418: u32;
	let mut v671: u32;
	let mut v672: u32;
	let mut v673: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: bool;
	let mut v747: R<2>;
	let mut v751: R<2>;
	let mut v749: bool;
	let mut v314: R<2>;
	let mut v437: u64;
	let mut v430: u64;
	let mut v431: u64;
	let mut v432: u64;
	let mut v433: u64;
	let mut v435: u64;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: bool;
	let mut v752: R<2>;
	let mut v753: bool;
	let mut v755: u32;
	let mut v757: u32;
	let mut v765: u64;
	let mut v767: bool;
	let mut v438: u64;
	let mut v439: bool;
	let mut v688: u32;
	let mut v689: u32;
	let mut v690: R<2>;
	let mut v692: R<2>;
	let mut v695: R<2>;
	let mut v801: u32;
	let mut v771: R<2>;
	let mut v441: bool;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v774: u32;
	let mut v776: u32;
	let mut v778: u64;
	let mut v779: u32;
	let mut v780: u64;
	let mut v781: u32;
	let mut v792: u64;
	let mut v794: bool;
	let mut v798: R<2>;
	let mut v447: R<2>;
	let mut v448: u32;
	let mut v449: R<4>;
	let mut v450: R<2>;
	let mut v453: R<2>;
	let mut v451: bool;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v460: R<2>;
	let mut v463: R<2>;
	let mut v560: u32;
	let mut v561: u32;
	let mut v571: u32;
	let mut v572: bool;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: bool;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: bool;
	let mut v585: u64;
	let mut v588: R<4>;
	let mut v589: R<2>;
	let mut v591: u32;
	let mut v592: u32;
	let mut v599: u32;
	let mut v603: u64;
	let mut v605: u64;
	let mut v608: u64;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: bool;
	let mut v469: R<2>;
	let mut v472: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v617: u32;
	let mut v618: u32;
	let mut v625: u32;
	let mut v630: u64;
	let mut v632: R<4>;
	let mut v635: R<4>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v638: bool;
	let mut v639: u64;
	let mut v640: u64;
	let mut v482: u64;
	let mut v484: u32;
	let mut v487: R<4>;
	let mut v488: R<2>;
	let mut v646: u32;
	let mut v647: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v652: u32;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v659: u32;
	let mut v660: R<2>;
	let mut v523: u64;
	let mut v524: u32;
	let mut v516: u64;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v492: u32;
	let mut v493: u64;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<4>;
	let mut v521: R<2>;
	let mut v551: u32;
	let mut v495: u32;
	let mut v496: u32;
	let mut v502: u32;
	let mut v503: u64;
	let mut v506: u64;
	let mut v509: u64;
	let mut v513: u32;
	let mut v538: u64;
	let mut v531: u64;
	let mut v532: u64;
	let mut v533: u64;
	let mut v534: u64;
	let mut v536: u64;
	let mut v540: u64;
	let mut v542: u32;
	let mut v545: u32;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v46 = 0i64;
		v50 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v51 = a0.wrapping_add(248u64);
		v52 = (((v51 as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v56 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v66 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		(((v52.wrapping_add(((v54 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v52.wrapping_add(((v54.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v74 = (0u32 < v56);
		if v74 {
			v76 = 0u32;
			'l3: loop {
				v86 = 0u32;
				'l5: loop {
					'b16: {
						v87 = (fp as u64).wrapping_add(12800);
						v88 = (fp as u64).wrapping_add(62976);
						ib2106ab2260e1ab2(cx, fp.wrapping_add(57856), v9, v51, v76, v86, v87.wrapping_sub(v88));
						v91 = (fp as u64).wrapping_add(57856);
						core::ptr::copy((v51 as u64) as *const u8, (v91 as u64) as *mut u8, 104);
						v93 = (fp as u64).wrapping_add(57904);
						v94 = (((v93 as u64)) as *const u32).read_unaligned();
						i47f8714b5f2f11af(cx, fp.wrapping_add(57856), v9, a0, v87, v94.wrapping_add(2u32.wrapping_mul(v76).wrapping_add(v86).wrapping_mul(128u32)));
						v100 = any(&v9);
						if v100 {
							v102 = v86.wrapping_add(1u32);
							if v100 {
								if ((v102 < 2u32)) {
									v86 = v102;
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
					if v100 {
						v110 = v76.wrapping_add(1u32);
						if v100 {
							if ((v110 < v56)) {
								v76 = v110;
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
	v79 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v80 = (v79 as u32);
	if ((v58 == 2u32)) {
		v118 = v80.wrapping_add(8u32);
		v121 = (((v118 & ((!3u32)))) as i64);
		v124 = (((a1.wrapping_add(((v118 as u64))) as u64)) as *const i32).read_unaligned();
		v128 = (v121.wrapping_add((((v124 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v60)) {
			(v154, v155) = (0u32, v18);
			'l17: loop {
				'b33: {
					v158 = v128.wrapping_add(v154.wrapping_mul(24u32)).wrapping_add(16u32);
					v161 = (((v158 & ((!7u32)))) as i64);
					v164 = (((a1.wrapping_add(((v158 as u64))) as u64)) as *const i32).read_unaligned();
					v168 = (v161.wrapping_add((((v164 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v62)) {
						(v173, v174) = (0u32, v155);
						'l32: loop {
							'b52: {
								v176 = v168.wrapping_add(v173.wrapping_mul(64u32));
								v177 = (fp as u64).wrapping_add(57856);
								core::ptr::copy((v51 as u64) as *const u8, (v177 as u64) as *mut u8, 104);
								v179 = (fp as u64).wrapping_add(57896);
								v180 = (((v179 as u64)) as *const u32).read_unaligned();
								v181 = (fp as u64).wrapping_add(57952);
								v182 = (((v181 as u64)) as *const u32).read_unaligned();
								v188 = v180.wrapping_add(v154.wrapping_mul(v182).wrapping_add(v173).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v189 = (fp as u64).wrapping_add(68352);
								v190 = (fp as u64).wrapping_add(76800);
								i4333d147726eb059(cx, fp.wrapping_add(73216), v9, v52, v188, v189.wrapping_sub(v190));
								v193 = (fp as u64).wrapping_add(60416);
								v194 = (fp as u64).wrapping_add(88576);
								i794d5d40f880eff3(cx, fp.wrapping_add(73216), v9, v189, 4294967295u32, v193.wrapping_sub(v194));
								v197 = (fp as u64).wrapping_add(58368);
								v198 = (fp as u64).wrapping_add(86016);
								i6c724745df8afd55(cx, fp.wrapping_add(73216), v9, v193, v197.wrapping_sub(v198));
								v201 = (fp as u64).wrapping_add(71168);
								core::ptr::copy((v197 as u64) as *const u8, (v201 as u64) as *mut u8, 64);
								v203 = (fp as u64).wrapping_add(13568);
								core::ptr::copy((v197 as u64) as *const u8, (v203 as u64) as *mut u8, 64);
								v205 = i32fbcb15808b13c1(cx, fp.wrapping_add(57856), v9, a1, v51, v176, v203, 0u32, v154, 0u32, v173, a2);
								if ((!v205)) {
									v214 = orr_r(v174, v9);
									v217 = v214;
									break 'b52;
								} else {
									v217 = v174;
									break 'b52;
								}
							}
							v218 = bic_r(v9, v217);
							v219 = any(&v218);
							if v219 {
								v221 = v173.wrapping_add(1u32);
								if v219 {
									if ((v221 < v62)) {
										(v173, v174) = (v221, v217);
										continue 'l32;
									} else {
										v208 = v217;
										break 'b33;
									}
								} else {
									v208 = v217;
									break 'b33;
								}
							} else {
								v208 = v217;
								break 'b33;
							}
						}
					} else {
						v208 = v155;
						break 'b33;
					}
				}
				v209 = bic_r(v9, v208);
				v210 = any(&v209);
				if v210 {
					v229 = v154.wrapping_add(1u32);
					if v210 {
						if ((v229 < v60)) {
							(v154, v155) = (v229, v208);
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
			v131 = v80.wrapping_add(32u32);
			v132 = (!7u32);
			v134 = (((v131 & v132)) as i64);
			v137 = (((a1.wrapping_add(((v131 as u64))) as u64)) as *const i32).read_unaligned();
			v141 = (v134.wrapping_add((((v137 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v142 = v80.wrapping_add(40u32);
			v144 = (((v142 & v132)) as i64);
			v147 = (((a1.wrapping_add(((v142 as u64))) as u64)) as *const i32).read_unaligned();
			v151 = (v144.wrapping_add((((v147 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v60)) {
				(v237, v238, v239, v240, v241, v242) = (v9, 0u32, splat(v36 as u32), v18, splat64(v46 as u64), splat64(v46 as u64));
				'l18: loop {
					'b49: {
						v244 = v141.wrapping_add(v238.wrapping_mul(136u32));
						if ((v58 == 3u32)) {
							'b46: {
								v260 = v56.wrapping_add(v238);
								v261 = (fp as u64).wrapping_add(57856);
								if any(&v237) { core::ptr::copy((v51 as u64) as *const u8, (v261 as u64) as *mut u8, 104); }
								v263 = (fp as u64).wrapping_add(57896);
								v264 = (((base_on(&v237, (v263 as u64)) as u64)) as *const u32).read_unaligned();
								v265 = (fp as u64).wrapping_add(57952);
								v266 = (((base_on(&v237, (v265 as u64)) as u64)) as *const u32).read_unaligned();
								v272 = v264.wrapping_add(v238.wrapping_mul(v266).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v273 = (fp as u64).wrapping_add(17920);
								v274 = (fp as u64).wrapping_add(61440);
								i4333d147726eb059(cx, fp.wrapping_add(57856), v237, v52, v272, v273.wrapping_sub(v274));
								v277 = v60.wrapping_add(v260);
								if any(&v237) { core::ptr::copy((v51 as u64) as *const u8, (v261 as u64) as *mut u8, 104); }
								v279 = (((base_on(&v237, (v263 as u64)) as u64)) as *const u32).read_unaligned();
								v280 = (((base_on(&v237, (v265 as u64)) as u64)) as *const u32).read_unaligned();
								v290 = (((base_on(&v237, (v52.wrapping_add(((v279.wrapping_add(v277.wrapping_mul(v280).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v291 = (fp as u64).wrapping_add(13824);
								v292 = (fp as u64).wrapping_add(81408);
								i9cf1460f1c3c32fa(cx, fp.wrapping_add(57856), v237, v273, v290, v291.wrapping_sub(v292));
								v296 = (((base_on(&v237, (v291.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v297 = bsl_r(v237, splat(v296 as u32), v239);
								v298 = v244.wrapping_add(8u32);
								v299 = v296;
								v300 = (v299 == 5u32);
								if v300 {
									v306 = 2u32;
									break 'b46;
								} else {
									v306 = 0u32;
									break 'b46;
								}
							}
							'b67: {
								if v300 {
									v310 = v260;
									break 'b67;
								} else {
									v310 = 0u32;
									break 'b67;
								}
							}
							v311 = i32fbcb15808b13c1(cx, fp.wrapping_add(57856), v237, a1, v51, v298, v291, v306, v238, v310, 0u32, a2);
							if ((!v311)) {
								v314 = orr_r(v240, v237);
								(v253, v254, v255, v256) = (v314, v297, v241, v242);
								break 'b49;
							} else {
								(v253, v254, v255, v256) = (v240, v297, v241, v242);
								break 'b49;
							}
						} else {
							v302 = any(&v237);
							if v302 {
								'b59: {
									v317 = (fp as u64).wrapping_add(57856);
									core::ptr::copy((v51 as u64) as *const u8, (v317 as u64) as *mut u8, 104);
									v319 = (fp as u64).wrapping_add(57896);
									v320 = (((v319 as u64)) as *const u32).read_unaligned();
									v321 = (fp as u64).wrapping_add(57952);
									v322 = (((v321 as u64)) as *const u32).read_unaligned();
									v328 = v320.wrapping_add(v238.wrapping_mul(v322).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v329 = (fp as u64).wrapping_add(68352);
									v330 = (fp as u64).wrapping_add(76800);
									v331 = v329.wrapping_sub(v330);
									i4333d147726eb059(cx, fp.wrapping_add(73216), v237, v52, v328, v331);
									v333 = (fp as u64).wrapping_add(60416);
									v334 = (fp as u64).wrapping_add(88576);
									v335 = v333.wrapping_sub(v334);
									i794d5d40f880eff3(cx, fp.wrapping_add(73216), v237, v329, 4294967295u32, v335);
									v337 = (fp as u64).wrapping_add(58368);
									v338 = (fp as u64).wrapping_add(86016);
									v339 = v337.wrapping_sub(v338);
									i6c724745df8afd55(cx, fp.wrapping_add(73216), v237, v333, v339);
									v341 = (fp as u64).wrapping_add(13568);
									core::ptr::copy((v337 as u64) as *const u8, (v341 as u64) as *mut u8, 64);
									v343 = (fp as u64).wrapping_add(17664);
									core::ptr::copy((v337 as u64) as *const u8, (v343 as u64) as *mut u8, 64);
									v345 = (fp as u64).wrapping_add(19712);
									core::ptr::copy((v341 as u64) as *const u8, (v345 as u64) as *mut u8, 64);
									core::ptr::copy((v51 as u64) as *const u8, (v317 as u64) as *mut u8, 104);
									v348 = (((v319 as u64)) as *const u32).read_unaligned();
									v349 = (((v321 as u64)) as *const u32).read_unaligned();
									v355 = v348.wrapping_add(v238.wrapping_mul(v349).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v356 = (fp as u64).wrapping_add(25600);
									v357 = (fp as u64).wrapping_add(61440);
									i4333d147726eb059(cx, fp.wrapping_add(57856), v237, v52, v355, v356.wrapping_sub(v357));
									v361 = (((v356.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v363 = (((v356.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v364 = bsl_w(v237, splat64(v361 as u64), v241);
									v365 = bsl_w(v237, splat64(v363 as u64), v242);
									v366 = idab9d5e364062d6e(cx, fp.wrapping_add(57856), v237, v50, v60, v238);
									if ((v64 > 16u32)) {
										v371 = (words2(ge64s(v365, v364))[first(&v237) & 7] != 0);
										if v371 {
											v374 = v365;
											v378 = (words2(ge64(sub64(v374, v364), splat64(262144u64 as u64)))[first(&v237) & 7] != 0);
											if v378 {
												'b91: {
													v381 = (fp as u64).wrapping_add(29184);
													core::ptr::write_bytes((v381 as u64) as *mut u8, 0, 12);
													(((v381 as u64)) as *mut u32).write_unaligned(1u32);
													v384 = (fp as u64).wrapping_add(29188);
													(((v384 as u64)) as *mut u32).write_unaligned(3u32);
													v386 = (fp as u64).wrapping_add(29192);
													(((v386 as u64)) as *mut u32).write_unaligned(4u32);
													v388 = (fp as u64).wrapping_add(29696);
													core::ptr::write_bytes((v388 as u64) as *mut u8, 0, 12);
													(((v388 as u64)) as *mut u32).write_unaligned(3u32);
													v391 = (fp as u64).wrapping_add(29700);
													(((v391 as u64)) as *mut u32).write_unaligned(4u32);
													v393 = (fp as u64).wrapping_add(29704);
													(((v393 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v51 as u64) as *const u8, (v317 as u64) as *mut u8, 104);
													v396 = (((v319 as u64)) as *const u32).read_unaligned();
													v397 = (((v321 as u64)) as *const u32).read_unaligned();
													v403 = v396.wrapping_add(v238.wrapping_mul(v397).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v404 = (fp as u64).wrapping_add(40448);
													v405 = (fp as u64).wrapping_add(80896);
													i6beabbe76441761f(cx, fp.wrapping_add(57856), v237, a0, v238, 0u32, v64, v403, v404.wrapping_sub(v405));
													v408 = (fp as u64).wrapping_add(32512);
													v409 = (fp as u64).wrapping_add(73216);
													i794d5d40f880eff3(cx, fp.wrapping_add(57856), v237, v404, 4294967295u32, v408.wrapping_sub(v409));
													v412 = (fp as u64).wrapping_add(30464);
													v413 = (fp as u64).wrapping_add(70656);
													i6c724745df8afd55(cx, fp.wrapping_add(57856), v237, v408, v412.wrapping_sub(v413));
													v416 = (fp as u64).wrapping_add(57856);
													core::ptr::copy((v412 as u64) as *const u8, (v416 as u64) as *mut u8, 64);
													v418 = (((v416 as u64)) as *const u32).read_unaligned();
													if ((v418 == 0u32)) {
														v437 = 0u64;
														break 'b91;
													} else {
														v430 = (fp as u64).wrapping_add(57904);
														v431 = (((v430 as u64)) as *const u64).read_unaligned();
														v432 = (fp as u64).wrapping_add(57912);
														v433 = (((v432 as u64)) as *const u64).read_unaligned();
														v435 = 8u64.wrapping_mul(v431.wrapping_add(v433));
														v437 = v435;
														break 'b91;
													}
												}
												'b105: {
													v438 = v437.wrapping_add(128u64);
													v439 = (v366 != 0u32);
													if v439 {
														v441 = i5f03b557e0a17bf3(cx, fp.wrapping_add(57856), v237, a0, v238, v64);
														v442 = bsl_r(v237, splat(if v441 { u32::MAX } else { 0 }), splat(if v439 { u32::MAX } else { 0 }));
														v445 = v442;
														break 'b105;
													} else {
														v445 = splat(if v439 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v302 {
														(v447, v448, v449, v450) = (v237, 0u32, splat64(v438 as u64), splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v451 = (v448 > 0u32);
																if v451 {
																	v460 = bsl_r(v447, splat(if ((v366 == 0u32)) { u32::MAX } else { 0 }), splat(if v451 { u32::MAX } else { 0 }));
																	v463 = v460;
																	break 'b118;
																} else {
																	v463 = splat(if v451 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v464 = v463;
																v465 = bic_r(v447, v464);
																v466 = (v448 == 1u32);
																if v466 {
																	v469 = bsl_r(v465, splat(if ((v366 != 2u32)) { u32::MAX } else { 0 }), splat(if v466 { u32::MAX } else { 0 }));
																	v472 = v469;
																	break 'b125;
																} else {
																	v472 = splat(if v466 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v475 = orr_r(v463, and_r(v472, v445));
																v476 = and_r(v447, v475);
																v477 = bic_r(v447, v476);
																v478 = bic_r(v477, v240);
																v479 = any(&v478);
																if v479 {
																	'b136: {
																		v482 = ((v448 as u64)).wrapping_mul(4u64);
																		v484 = (((v381.wrapping_add(v482) as u64)) as *const u32).read_unaligned();
																		if v479 {
																			v523 = v388.wrapping_add(v482);
																			v524 = (((v523 as u64)) as *const u32).read_unaligned();
																			if ((v484 < v524)) {
																				(v492, v493) = (v484, 0u64);
																				'l139: loop {
																					'b146: {
																						core::ptr::copy((v51 as u64) as *const u8, (v317 as u64) as *mut u8, 104);
																						v495 = (((v319 as u64)) as *const u32).read_unaligned();
																						v496 = (((v321 as u64)) as *const u32).read_unaligned();
																						v502 = v495.wrapping_add(v238.wrapping_mul(v496).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v492).wrapping_mul(128u32));
																						v503 = (fp as u64).wrapping_add(54272);
																						i6beabbe76441761f(cx, fp.wrapping_add(57856), v478, a0, v238, v492, v64, v502, v503.wrapping_sub(v405));
																						v506 = (fp as u64).wrapping_add(46336);
																						i794d5d40f880eff3(cx, fp.wrapping_add(57856), v478, v503, 4294967295u32, v506.wrapping_sub(v409));
																						v509 = (fp as u64).wrapping_add(44288);
																						i6c724745df8afd55(cx, fp.wrapping_add(57856), v478, v506, v509.wrapping_sub(v413));
																						core::ptr::copy((v509 as u64) as *const u8, (v416 as u64) as *mut u8, 64);
																						v513 = (((v416 as u64)) as *const u32).read_unaligned();
																						if ((v513 == 0u32)) {
																							v538 = 0u64;
																							break 'b146;
																						} else {
																							v531 = (fp as u64).wrapping_add(57904);
																							v532 = (((v531 as u64)) as *const u64).read_unaligned();
																							v533 = (fp as u64).wrapping_add(57912);
																							v534 = (((v533 as u64)) as *const u64).read_unaligned();
																							v536 = 8u64.wrapping_mul(v532.wrapping_add(v534));
																							v538 = v536;
																							break 'b146;
																						}
																					}
																					v540 = v493.wrapping_add(v538.wrapping_add(128u64));
																					if v479 {
																						v542 = v492.wrapping_add(1u32);
																						if v479 {
																							v545 = (((v523 as u64)) as *const u32).read_unaligned();
																							if ((v542 < v545)) {
																								(v492, v493) = (v542, v540);
																								continue 'l139;
																							} else {
																								v516 = v540;
																								break 'b136;
																							}
																						} else {
																							v516 = v540;
																							break 'b136;
																						}
																					} else {
																						v516 = v540;
																						break 'b136;
																					}
																				}
																			} else {
																				v516 = 0u64;
																				break 'b136;
																			}
																		} else {
																			v516 = 0u64;
																			break 'b136;
																		}
																	}
																	v518 = lt64(splat64(v516 as u64), v449);
																	v519 = and_r(v478, v518);
																	v520 = bsl_w(v519, splat64(v516 as u64), v449);
																	v521 = bsl_r(v519, splat(v448 as u32), v450);
																	(v487, v488) = (v520, v521);
																	break 'b133;
																} else {
																	(v487, v488) = (v449, v450);
																	break 'b133;
																}
															}
															v489 = bic_r(v447, v240);
															v490 = any(&v489);
															if v490 {
																v551 = v448.wrapping_add(1u32);
																if v490 {
																	if ((v551 < 3u32)) {
																		(v447, v448, v449, v450) = (v489, v551, v487, v488);
																		continue 'l112;
																	} else {
																		v453 = v488;
																		break 'b113;
																	}
																} else {
																	v453 = v488;
																	break 'b113;
																}
															} else {
																v453 = v488;
																break 'b113;
															}
														}
													} else {
														v453 = splat(3u32 as u32);
														break 'b113;
													}
												}
												v454 = bic_r(v237, v240);
												v455 = any(&v454);
												if v455 {
													core::ptr::copy((v51 as u64) as *const u8, (v317 as u64) as *mut u8, 104);
													v560 = (((v319 as u64)) as *const u32).read_unaligned();
													v561 = (((v321 as u64)) as *const u32).read_unaligned();
													v571 = (((v52.wrapping_add(((v560.wrapping_add(v238.wrapping_mul(v561).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v572 = (v571 != 0u32);
													v573 = clt_r(v453, splat(3u32 as u32));
													v574 = ceq_r(v453, splat(1u32 as u32));
													v580 = and_r(v573, ceq_r(and_r(and_r(v574, splat(if ((v366 != 2u32)) { u32::MAX } else { 0 })), splat(if v572 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 2])));
													v581 = and_r(v454, v580);
													v582 = any(&v581);
													if v582 {
														'b126: {
															v585 = (fp as u64).wrapping_add(43776);
															v588 = add64(splat64(v381 as u64), mul64(cat_w(v453, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v589 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v381 as u64))) as *const u32, v453.0[r], v581.0[r])));
															core::ptr::copy((v51 as u64) as *const u8, (v317 as u64) as *mut u8, 104);
															v591 = (((v319 as u64)) as *const u32).read_unaligned();
															v592 = (((v321 as u64)) as *const u32).read_unaligned();
															v599 = (words2(add_r(splat(v591 as u32), mul_r(add_r(splat(v238.wrapping_mul(v592).wrapping_add(0u32).wrapping_mul(6u32) as u32), v589), splat(128u32 as u32))))[first(&v581) & 7] as u32);
															i4333d147726eb059(cx, fp.wrapping_add(73216), v581, v52, v599, v331);
															i794d5d40f880eff3(cx, fp.wrapping_add(73216), v581, v329, 4294967295u32, v335);
															i6c724745df8afd55(cx, fp.wrapping_add(73216), v581, v333, v339);
															v603 = (fp as u64).wrapping_add(71168);
															core::ptr::copy((v337 as u64) as *const u8, (v603 as u64) as *mut u8, 64);
															v605 = (fp as u64).wrapping_add(45824);
															core::ptr::copy((v337 as u64) as *const u8, (v605 as u64) as *mut u8, 64);
															core::ptr::copy((v337 as u64) as *const u8, (v585 as u64) as *mut u8, 64);
															v608 = (fp as u64).wrapping_add(47872);
															v609 = v574;
															v610 = bic_r(v581, v609);
															v611 = any(&v610);
															if v611 {
																v614 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v381 as u64))) as *const u32, v453.0[r], v610.0[r])));
																v615 = add_r(v614, splat(1u32 as u32));
																core::ptr::copy((v51 as u64) as *const u8, (v317 as u64) as *mut u8, 104);
																v617 = (((v319 as u64)) as *const u32).read_unaligned();
																v618 = (((v321 as u64)) as *const u32).read_unaligned();
																v625 = (words2(add_r(splat(v617 as u32), mul_r(add_r(splat(v238.wrapping_mul(v618).wrapping_add(0u32).wrapping_mul(6u32) as u32), v615), splat(128u32 as u32))))[first(&v610) & 7] as u32);
																i4333d147726eb059(cx, fp.wrapping_add(73216), v610, v52, v625, v331);
																i794d5d40f880eff3(cx, fp.wrapping_add(73216), v610, v329, 4294967295u32, v335);
																i6c724745df8afd55(cx, fp.wrapping_add(73216), v610, v333, v339);
																core::ptr::copy((v337 as u64) as *const u8, (v603 as u64) as *mut u8, 64);
																v630 = (fp as u64).wrapping_add(49920);
																core::ptr::copy((v337 as u64) as *const u8, (v630 as u64) as *mut u8, 64);
																v632 = bsl_w(v610, splat64(v630 as u64), splat64(v585 as u64));
																v635 = v632;
																break 'b126;
															} else {
																v635 = splat64(v585 as u64);
																break 'b126;
															}
														}
														{ let f = l64(v635); core::ptr::copy(f[first(&v581) & 7] as *const u8, (v608 as u64) as *mut u8, 64); }
														v638 = (words2(cne_r(v453, splat(1u32 as u32)))[first(&v581) & 7] != 0);
														v639 = icaee0a00f115a97c(cx, fp.wrapping_add(57856), v581, v585, v608, v638);
														v640 = icaee0a00f115a97c(cx, fp.wrapping_add(57856), v581, v341, v341, false);
														if ((v639 < v640)) {
															core::ptr::copy((v585 as u64) as *const u8, (v343 as u64) as *mut u8, 64);
															core::ptr::copy((v608 as u64) as *const u8, (v345 as u64) as *mut u8, 64);
															v646 = (words2(bsl_r(v610, splat(18u32 as u32), splat(0u32 as u32)))[first(&v581) & 7] as u32);
															v647 = bsl_r(v581, splat(v646 as u32), splat(0u32 as u32));
															v649 = ceq_r(v453, splat(0u32 as u32));
															v650 = bic_r(v581, v649);
															v652 = (words2(bsl_r(v650, splat(1u32 as u32), splat(0u32 as u32)))[first(&v581) & 7] as u32);
															v653 = bsl_r(v581, splat(v652 as u32), splat(0u32 as u32));
															v654 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v381 as u64))) as *const u32, v453.0[r], v581.0[r])));
															v655 = bsl_r(v581, v654, splat(0u32 as u32));
															v656 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v381 as u64))) as *const u32, v453.0[r], v610.0[r])));
															v659 = (words2(bsl_r(v610, add_r(v656, splat(1u32 as u32)), splat(0u32 as u32)))[first(&v581) & 7] as u32);
															v660 = bsl_r(v581, splat(v659 as u32), splat(0u32 as u32));
															(v422, v423, v424, v425, v426) = (v454, v647, v653, v655, v660);
															break 'b59;
														} else {
															(v422, v423, v424, v425, v426) = (v454, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b59;
														}
													} else {
														(v422, v423, v424, v425, v426) = (v454, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b59;
													}
												} else {
													(v422, v423, v424, v425, v426) = (v454, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b59;
												}
											} else {
												(v422, v423, v424, v425, v426) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b59;
											}
										} else {
											(v422, v423, v424, v425, v426) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b59;
										}
									} else {
										(v422, v423, v424, v425, v426) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b59;
									}
								}
								v427 = any(&v422);
								if v427 {
									(((a1.wrapping_add(((v244.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v423)[last(&v422)] as u32));
									(((a1.wrapping_add(((v244.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v424)[last(&v422)] as u32));
									v671 = v244.wrapping_add(8u32);
									v672 = (words2(v425)[first(&v422) & 7] as u32);
									v673 = i399ef750f50500c0(cx, fp.wrapping_add(57856), v422, a1, v51, v671, v343, 0u32, v238, v672, 0u32, a2);
									v675 = ceq_r(v673, R([vdupq_n_u32(0); 2]));
									v676 = and_r(v422, v675);
									v677 = orr_r(v240, v676);
									v678 = bic_r(v422, v677);
									v679 = any(&v678);
									if v679 {
										'b100: {
											v682 = cne_r(v423, splat(0u32 as u32));
											v683 = v682;
											v684 = and_r(v678, v683);
											v685 = any(&v684);
											if v685 {
												v688 = v244.wrapping_add(72u32);
												v689 = (words2(v426)[first(&v684) & 7] as u32);
												v690 = i399ef750f50500c0(cx, fp.wrapping_add(57856), v684, a1, v51, v688, v345, 0u32, v238, v689, 0u32, a2);
												v692 = bsl_r(v684, ceq_r(v690, R([vdupq_n_u32(0); 2])), v682);
												v695 = v692;
												break 'b100;
											} else {
												v695 = v682;
												break 'b100;
											}
										}
										v696 = v695;
										v697 = and_r(v678, v696);
										v698 = orr_r(v677, v697);
										(v253, v254, v255, v256) = (v698, v239, v364, v365);
										break 'b49;
									} else {
										(v253, v254, v255, v256) = (v677, v239, v364, v365);
										break 'b49;
									}
								} else {
									(v253, v254, v255, v256) = (v240, v239, v364, v365);
									break 'b49;
								}
							} else {
								(v253, v254, v255, v256) = (v240, v239, v241, v242);
								break 'b49;
							}
						}
					}
					v257 = bic_r(v237, v253);
					v258 = any(&v257);
					if v258 {
						v700 = v238.wrapping_add(1u32);
						if v258 {
							if ((v700 < v60)) {
								(v237, v238, v239, v240, v241, v242) = (v257, v700, v254, v253, v255, v256);
								continue 'l18;
							} else {
								v247 = v253;
								break 'b19;
							}
						} else {
							v247 = v253;
							break 'b19;
						}
					} else {
						v247 = v253;
						break 'b19;
					}
				}
			} else {
				v247 = v18;
				break 'b19;
			}
		}
		v248 = bic_r(v9, v247);
		v249 = any(&v248);
		if v249 {
			if v249 {
				if v74 {
					(v710, v711, v712) = (v248, 0u32, v247);
					'l62: loop {
						'b86: {
							v714 = v151.wrapping_add(v711.wrapping_mul(200u32));
							v715 = v714.wrapping_add(8u32);
							v716 = (fp as u64).wrapping_add(57856);
							if any(&v710) { core::ptr::copy((v51 as u64) as *const u8, (v716 as u64) as *mut u8, 104); }
							v718 = (fp as u64).wrapping_add(57904);
							v719 = (((base_on(&v710, (v718 as u64)) as u64)) as *const u32).read_unaligned();
							v720 = 2u32.wrapping_mul(v711);
							v723 = v719.wrapping_add(v720.wrapping_add(0u32).wrapping_mul(128u32));
							v724 = (fp as u64).wrapping_add(68352);
							v725 = (fp as u64).wrapping_add(76800);
							v726 = v724.wrapping_sub(v725);
							i4333d147726eb059(cx, fp.wrapping_add(73216), v710, v52, v723, v726);
							v728 = (fp as u64).wrapping_add(60416);
							v729 = (fp as u64).wrapping_add(88576);
							v730 = v728.wrapping_sub(v729);
							i794d5d40f880eff3(cx, fp.wrapping_add(73216), v710, v724, 4294967295u32, v730);
							v732 = (fp as u64).wrapping_add(58368);
							v733 = (fp as u64).wrapping_add(86016);
							v734 = v732.wrapping_sub(v733);
							i6c724745df8afd55(cx, fp.wrapping_add(73216), v710, v728, v734);
							v736 = (fp as u64).wrapping_add(71168);
							if any(&v710) { core::ptr::copy((v732 as u64) as *const u8, (v736 as u64) as *mut u8, 64); }
							v738 = (fp as u64).wrapping_add(13568);
							if any(&v710) { core::ptr::copy((v732 as u64) as *const u8, (v738 as u64) as *mut u8, 64); }
							v740 = i32fbcb15808b13c1(cx, fp.wrapping_add(57856), v710, a1, v51, v715, v738, 1u32, v711, 0u32, 0u32, a2);
							if ((!v740)) {
								v747 = orr_r(v712, v710);
								v751 = v747;
								break 'b86;
							} else {
								v749 = any(&v710);
								if v749 {
									v755 = v714.wrapping_add(72u32);
									core::ptr::copy((v51 as u64) as *const u8, (v716 as u64) as *mut u8, 104);
									v757 = (((v718 as u64)) as *const u32).read_unaligned();
									i4333d147726eb059(cx, fp.wrapping_add(73216), v710, v52, v757.wrapping_add(v720.wrapping_add(1u32).wrapping_mul(128u32)), v726);
									i794d5d40f880eff3(cx, fp.wrapping_add(73216), v710, v724, 4294967295u32, v730);
									i6c724745df8afd55(cx, fp.wrapping_add(73216), v710, v728, v734);
									core::ptr::copy((v732 as u64) as *const u8, (v736 as u64) as *mut u8, 64);
									v765 = (fp as u64).wrapping_add(15616);
									core::ptr::copy((v732 as u64) as *const u8, (v765 as u64) as *mut u8, 64);
									v767 = i32fbcb15808b13c1(cx, fp.wrapping_add(57856), v710, a1, v51, v755, v765, 1u32, v711, 1u32, 0u32, a2);
									if ((!v767)) {
										v771 = orr_r(v712, v710);
										v751 = v771;
										break 'b86;
									} else {
										if v749 {
											v774 = v714.wrapping_add(136u32);
											v776 = v60.wrapping_add(v66).wrapping_add(v711);
											core::ptr::copy((v51 as u64) as *const u8, (v716 as u64) as *mut u8, 104);
											v778 = (fp as u64).wrapping_add(57896);
											v779 = (((v778 as u64)) as *const u32).read_unaligned();
											v780 = (fp as u64).wrapping_add(57952);
											v781 = (((v780 as u64)) as *const u32).read_unaligned();
											i4333d147726eb059(cx, fp.wrapping_add(73216), v710, v52, v779.wrapping_add(v776.wrapping_mul(v781).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)), v726);
											i794d5d40f880eff3(cx, fp.wrapping_add(73216), v710, v724, 4294967295u32, v730);
											i6c724745df8afd55(cx, fp.wrapping_add(73216), v710, v728, v734);
											core::ptr::copy((v732 as u64) as *const u8, (v736 as u64) as *mut u8, 64);
											v792 = (fp as u64).wrapping_add(17664);
											core::ptr::copy((v732 as u64) as *const u8, (v792 as u64) as *mut u8, 64);
											v794 = i32fbcb15808b13c1(cx, fp.wrapping_add(57856), v710, a1, v51, v774, v792, 0u32, v776, 0u32, 0u32, a2);
											if ((!v794)) {
												v798 = orr_r(v712, v710);
												v751 = v798;
												break 'b86;
											} else {
												v751 = v712;
												break 'b86;
											}
										} else {
											v751 = v712;
											break 'b86;
										}
									}
								} else {
									v751 = v712;
									break 'b86;
								}
							}
						}
						v752 = bic_r(v710, v751);
						v753 = any(&v752);
						if v753 {
							v801 = v711.wrapping_add(1u32);
							if v753 {
								if ((v801 < v56)) {
									(v710, v711, v712) = (v752, v801, v751);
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

/// `po_arity`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id18c3d9d44727156(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v10: i64;
	let mut v12: i64;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	v0 = k;
	v10 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v12 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v15 = ie950a52854b0ba86(cx, fp.wrapping_add(10240), v0, a0, v10, v12, a2);
	v16 = icaf1a6144efb40ee(cx, fp.wrapping_add(17920), v0, a0, v14, v15, 2u32);
	v17 = icaf1a6144efb40ee(cx, fp.wrapping_add(17920), v0, a0, v14, v15, 3u32);
	v18 = i6030fbe24fce9479(cx, fp.wrapping_add(10240), v0, a0, v10, v12, v16, v17);
	return v18;
}

/// `sk_count_in`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id19f7dd516ef7e5f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v44: u32;
	let mut v52: u32;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v86: R<2>;
	let mut v87: u64;
	let mut v88: R<4>;
	let mut v83: R<4>;
	let mut v89: bool;
	let mut v84: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v139: R<4>;
	let mut v145: R<2>;
	let mut v146: u64;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v142: R<4>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v117: u64;
	let mut v149: bool;
	let mut v143: bool;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v236: R<2>;
	let mut v161: R<4>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v168: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v195: R<2>;
	let mut v196: u64;
	let mut v197: R<4>;
	let mut v192: R<4>;
	let mut v180: u64;
	let mut v198: bool;
	let mut v193: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v210: R<4>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v223: u64;
	'b5: {
		v4 = k;
		v15 = fla((fp as u64).wrapping_add(1280), 24);
		stj_u64(v4, a0, |j| (((fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 24)) as *mut u8);
		v17 = fla((fp as u64).wrapping_add(1288), 24);
		stj_u32(v4, a1, |j| (((fp as u64).wrapping_add(1288)).wrapping_add(j as u64 * 24)) as *mut u8);
		v19 = fla((fp as u64).wrapping_add(1292), 24);
		stj_u32(v4, a2, |j| (((fp as u64).wrapping_add(1292)).wrapping_add(j as u64 * 24)) as *mut u8);
		v21 = fla((fp as u64).wrapping_add(1296), 24);
		stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(1296)).wrapping_add(j as u64 * 24)) as *mut u8);
		v23 = i27fd87be1b1503fc(cx, fp.wrapping_add(4608), v4, v15);
		v26 = cne_r(v23, splat(1u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = i27fd87be1b1503fc(cx, fp.wrapping_add(4608), v28, v15);
				v32 = v31;
				v33 = i5740f8d3392670c0(cx, fp.wrapping_add(4608), v28, v15);
				if v29 {
					v38 = 0u32;
					'l6: loop {
						v39 = i27fd87be1b1503fc(cx, fp.wrapping_add(4608), v28, v15);
						if v29 {
							v44 = v38.wrapping_add(1u32);
							if v29 {
								if ((v44 < 256u32)) {
									v38 = v44;
									continue 'l6;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				if v29 {
					v52 = 0u32;
					'l14: loop {
						v53 = i5740f8d3392670c0(cx, fp.wrapping_add(4608), v28, v15);
						if v29 {
							v66 = v52.wrapping_add(1u32);
							if v29 {
								if ((v66 < 256u32)) {
									v52 = v66;
									continue 'l14;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					}
				} else {
					break 'b15;
				}
			}
			v55 = i5740f8d3392670c0(cx, fp.wrapping_add(4608), v28, v15);
			v56 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
			v59 = and_r(v28, v58);
			v60 = orr_r(v27, v59);
			v61 = bic_r(v28, v60);
			v62 = any(&v61);
			if v62 {
				'b29: {
					v75 = ceq_r(v32, splat(0u32 as u32));
					v76 = and_r(v61, v75);
					v77 = bic_r(v61, v75);
					v78 = any(&v76);
					if v78 {
						(v86, v87, v88) = (v76, 0u64, splat64(0u64 as u64));
						'l28: loop {
							v89 = any(&v86);
							if v89 {
								v91 = lt64(splat64(v87 as u64), v55);
								v92 = v91;
								v93 = and_r(v86, v92);
								v94 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
								v96 = and_r(v91, v94);
								v97 = and_r(v86, v96);
								v98 = any(&v97);
								if v98 {
									v101 = i5740f8d3392670c0(cx, fp.wrapping_add(4608), v97, v15);
									v103 = shr64(v101, (1u64 as u32) % 64);
									v107 = eor_r(v103, sub64(R([vdupq_n_u32(0); 4]), and_r(v101, splat64(1u64 as u64))));
									v108 = i5740f8d3392670c0(cx, fp.wrapping_add(4608), v97, v15);
									v110 = eq64(v107, a3);
									v111 = and_r(v97, v110);
									v112 = bsl_w(v111, v108, v88);
									v113 = bic_r(v97, v60);
									v114 = any(&v113);
									if v114 {
										v117 = v87.wrapping_add(1u64);
										(v86, v87, v88) = (v113, v117, v112);
										continue 'l28;
									} else {
										v83 = v112;
										break 'b29;
									}
								} else {
									v83 = v88;
									break 'b29;
								}
							} else {
								v83 = v88;
								break 'b29;
							}
						}
					} else {
						v83 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b38: {
					v84 = any(&v77);
					if v84 {
						'b42: {
							v121 = ceq_r(v32, splat(1u32 as u32));
							v122 = and_r(v77, v121);
							v123 = bic_r(v77, v121);
							v124 = any(&v122);
							if v124 {
								v132 = i5740f8d3392670c0(cx, fp.wrapping_add(4608), v122, v15);
								v134 = shr64(v132, (1u64 as u32) % 64);
								v139 = eor_r(v134, sub64(R([vdupq_n_u32(0); 4]), and_r(v132, splat64(1u64 as u64))));
								(v145, v146, v147, v148) = (v122, 0u64, splat64((0i64 as i64) as u64), v83);
								'l41: loop {
									v149 = any(&v145);
									if v149 {
										v151 = lt64(splat64(v146 as u64), v55);
										v152 = v151;
										v153 = and_r(v145, v152);
										v154 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
										v156 = and_r(v151, v154);
										v157 = and_r(v145, v156);
										v158 = any(&v157);
										if v158 {
											v161 = i5740f8d3392670c0(cx, fp.wrapping_add(4608), v157, v15);
											v165 = bsl_w(v157, add64(v147, v161), v147);
											v166 = i5740f8d3392670c0(cx, fp.wrapping_add(4608), v157, v15);
											v168 = v139;
											v173 = eq64(add64(v168, v165), a3);
											v174 = and_r(v157, v173);
											v175 = bsl_w(v174, v166, v148);
											v176 = bic_r(v157, v60);
											v177 = any(&v176);
											if v177 {
												v180 = v146.wrapping_add(1u64);
												(v145, v146, v147, v148) = (v176, v180, v165, v175);
												continue 'l41;
											} else {
												v142 = v175;
												break 'b42;
											}
										} else {
											v142 = v148;
											break 'b42;
										}
									} else {
										v142 = v148;
										break 'b42;
									}
								}
							} else {
								v142 = v83;
								break 'b42;
							}
						}
						v143 = any(&v123);
						if v143 {
							'b58: {
								v184 = ceq_r(v32, splat(2u32 as u32));
								v185 = and_r(v123, v184);
								v186 = bic_r(v123, v184);
								v187 = any(&v185);
								if v187 {
									(v195, v196, v197) = (v185, 0u64, v142);
									'l57: loop {
										v198 = any(&v195);
										if v198 {
											v200 = lt64(splat64(v196 as u64), v55);
											v201 = v200;
											v202 = and_r(v195, v201);
											v203 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
											v205 = and_r(v200, v203);
											v206 = and_r(v195, v205);
											v207 = any(&v206);
											if v207 {
												v210 = i5740f8d3392670c0(cx, fp.wrapping_add(4608), v206, v15);
												v211 = v210;
												v212 = i5740f8d3392670c0(cx, fp.wrapping_add(4608), v206, v15);
												v216 = eq64(v211, a3);
												v217 = and_r(v206, v216);
												v218 = bsl_w(v217, v212, v197);
												v219 = bic_r(v206, v60);
												v220 = any(&v219);
												if v220 {
													v223 = v196.wrapping_add(1u64);
													(v195, v196, v197) = (v219, v223, v218);
													continue 'l57;
												} else {
													v192 = v218;
													break 'b58;
												}
											} else {
												v192 = v197;
												break 'b58;
											}
										} else {
											v192 = v197;
											break 'b58;
										}
									}
								} else {
									v192 = v142;
									break 'b58;
								}
							}
							v193 = orr_r(v60, v186);
							(v127, v128) = (v193, v192);
							break 'b38;
						} else {
							(v127, v128) = (v60, v142);
							break 'b38;
						}
					} else {
						(v127, v128) = (v60, v83);
						break 'b38;
					}
				}
				v129 = bic_r(v61, v127);
				v130 = any(&v129);
				if v130 {
					v226 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
					v228 = ceq_r(v226, R([vdupq_n_u32(0); 2]));
					v229 = and_r(v129, v228);
					v230 = orr_r(v127, v229);
					v231 = bic_r(v129, v230);
					v232 = any(&v231);
					if v232 {
						sta_u64_o(a4, v231, v128);
						v236 = bsl_r(v231, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v36 = v236;
						break 'b5;
					} else {
						v36 = splat(if false { u32::MAX } else { 0 });
						break 'b5;
					}
				} else {
					v36 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v36 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v36;
}

/// `clif_f17_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id1a1286ff603dfeb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v9: u32;
	let mut v14: u32;
	let mut v19: u32;
	let mut v24: u32;
	'b3: {
		v0 = k;
		v8 = i74a91ec82339d611(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3);
		v9 = i80e3ee49849a15cc(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3);
		if ((v9 < v8)) {
			v14 = v8;
			break 'b3;
		} else {
			v14 = v9;
			break 'b3;
		}
	}
	'b6: {
		v19 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 < v19)) {
			v24 = v14;
			break 'b6;
		} else {
			v24 = v19;
			break 'b6;
		}
	}
	return v24;
}

/// `cache_reindex`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id1b046fdb01760a0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) {
	let mut v6: R<2>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v37: u32;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v52: u32;
	let mut v50: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u64;
	let mut v71: u32;
	let mut v72: u64;
	let mut v77: bool;
	let mut v89: u32;
	let mut v97: u32;
	let mut v98: u32;
	let mut v105: u32;
	let mut v118: u32;
	let mut v126: u32;
	let mut v130: u32;
	let mut v138: u32;
	let mut v148: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v160: u32;
	'b3: {
		v6 = k;
		v21 = a0.wrapping_add(368u64);
		v22 = (((v21 as u64)) as *const u64).read_unaligned();
		v25 = 2u32.wrapping_mul((((v22 as u32)).wrapping_add(1u32)));
		v26 = a0.wrapping_add(360u64);
		v27 = (((v26 as u64)) as *const u64).read_unaligned();
		v28 = (v27 as u32);
		if ((v28 == 0u32)) {
			v37 = 0u32;
			break 'b3;
		} else {
			v35 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v37 = v35;
			break 'b3;
		}
	}
	if ((!((v25 > v37)))) {
		return ;
	} else {
		'b8: {
			v42 = (((v26 as u64)) as *const u64).read_unaligned();
			v43 = (v42 as u32);
			if ((v43 == 0u32)) {
				v52 = 0u32;
				break 'b8;
			} else {
				v50 = (((a0.wrapping_add(((v43.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
				v52 = v50;
				break 'b8;
			}
		}
		'b11: {
			v53 = 2u32.wrapping_mul(v52);
			v54 = a0.wrapping_add(352u64);
			v55 = (((v54 as u64)) as *const u64).read_unaligned();
			v57 = 384u32.wrapping_add(((v55 as u32)));
			if ((v53 > 16u32)) {
				v62 = v53;
				break 'b11;
			} else {
				v62 = 16u32;
				break 'b11;
			}
		}
		v64 = a0.wrapping_add(((v57 as u64)));
		(((v64 as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
		v71 = 0u32;
		'l12: loop {
			'b17: {
				v72 = v64.wrapping_add(8u64);
				(((v72.wrapping_add(((2u32.wrapping_mul(v71) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
				v77 = any(&v6);
				if v77 {
					v89 = v71.wrapping_add(1u32);
					if v77 {
						if ((v89 < 4u32)) {
							v71 = v89;
							continue 'l12;
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b23: {
				(((a0.wrapping_add(((v57.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v62);
				(((a0.wrapping_add(((v57.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				if ((0u32 < v62)) {
					v97 = 0u32;
					'l22: loop {
						v98 = v57.wrapping_add(32u32);
						(((a0.wrapping_add(((v98.wrapping_add(4u32.wrapping_mul(v97)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v77 {
							v118 = v97.wrapping_add(1u32);
							if v77 {
								if ((v118 < v62)) {
									v97 = v118;
									continue 'l22;
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
				} else {
					break 'b23;
				}
			}
			v105 = v57.wrapping_add(32u32);
			(((v54 as u64)) as *mut u64).write_unaligned(((v105.wrapping_add(4u32.wrapping_mul(v62)).wrapping_sub(384u32) as u64)));
			(((v26 as u64)) as *mut u64).write_unaligned(((v57 as u64)));
			(((v21 as u64)) as *mut u64).write_unaligned(0u64);
			if ((384u32 < v57)) {
				v126 = 384u32;
				'l30: loop {
					'b37: {
						v130 = (((a0.wrapping_add(((v126.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v130 <= 4u32)) {
							v138 = (((a0.wrapping_add(((v126 as u64))) as u64)) as *const u32).read_unaligned();
							if ((v138 != 4294967295u32)) {
								ic98336ae960e8ddb(cx, fp.wrapping_add(1536), v6, a0, v126);
								break 'b37;
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
					if v77 {
						v148 = (((a0.wrapping_add(((v126.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
						v152 = (((a0.wrapping_add(((v126.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
						v153 = v126.wrapping_add(32u32);
						v155 = 4u32.wrapping_mul(v148).wrapping_add(7u32);
						v158 = v153.wrapping_add(((v155 & ((!7u32)))));
						v160 = v158.wrapping_add(8u32.wrapping_mul(v152));
						if v77 {
							if ((v160 < v57)) {
								v126 = v160;
								continue 'l30;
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

