//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_pass_place`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04cee4d77cc9412f(cx: Cx) {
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
	i3f57105d665cc923(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04f4c652a37aa67a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v41: R<1>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = add_r(splat(v23 as u32), mul_r(a3, splat(776u32 as u32)));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words1(v25)[first(&v36) & 7] as u32);
			v38 = (words1(a2)[first(&v36) & 7] as u32);
			v39 = i12a9f70c9feeb5cb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v37, v13, v38);
			v40 = bsl_w(v36, splat64(v39 as u64), v29);
			v41 = bic_r(v27, v36);
			(v27, v28, v29) = (v41, v36, v40);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i051c4c6dd11a2f04(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v2: R<1>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	v2 = k;
	v26 = fla((cx.fp as u64).wrapping_add(5888), 352);
	cpy(at((cx.fp as u64).wrapping_add(5888), iota(0), 352), l64(a0), &v2, 176);
	v28 = fla((cx.fp as u64).wrapping_add(17408), 352);
	v29 = add64(v28, splat64(0u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(17408).wrapping_add(0u64), iota(0), 352), at((cx.fp as u64).wrapping_add(5888).wrapping_add(0u64), iota(0), 352), &v2, 176);
	{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(176u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(264u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(272u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(280u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(288u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(296u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(300u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(304u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(308u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(312u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(316u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(320u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(324u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(328u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(332u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(336u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(344u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	return ;
}

/// `digest_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0536f939e122569e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v12 = lda_u64(a0, v1);
		v14 = lda_u32(add64(v12, splat64(0u64 as u64)), v1);
		v16 = ceq_r(a2, v14);
		v17 = and_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(a1, v17);
			v22 = lda_u32(add64(a1, splat64(12u64 as u64)), v17);
			v30 = lda_u64(add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v14, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 1]))), v17);
			(v33, v34) = (v17, v30);
			break 'b3;
		} else {
			(v33, v34) = (v5, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b6: {
		v35 = bic_r(v1, v33);
		v36 = any(&v35);
		if v36 {
			v38 = lda_u64(a1, v35);
			v40 = lda_u32(add64(a1, splat64(12u64 as u64)), v35);
			v46 = lda_u64(add64(v38, cat_w(add_r(v40, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 1]))), v35);
			v47 = lda_u64(a1, v35);
			v49 = lda_u32(add64(a1, splat64(8u64 as u64)), v35);
			v54 = lda_u64(add64(v47, cat_w(add_r(v49, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v35);
			v56 = bsl_w(v35, add64(v46, v54), v34);
			v59 = v56;
			break 'b6;
		} else {
			v59 = v34;
			break 'b6;
		}
	}
	return v59;
}

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i055063e02f9a5d47(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v40: R<1>;
	let mut v92: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v103: u64;
	let mut v104: u32;
	let mut v108: u32;
	let mut v112: u64;
	let mut v115: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v126: R<1>;
	let mut v131: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: u32;
	let mut v139: bool;
	let mut v142: R<1>;
	let mut v154: R<1>;
	let mut v150: u32;
	let mut v152: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v155: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v193: u32;
	let mut v194: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v237: u32;
	let mut v238: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v249: u32;
	let mut v250: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v273: u32;
	let mut v274: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v281: u32;
	let mut v282: u64;
	let mut v285: u32;
	let mut v286: u64;
	let mut v289: u32;
	let mut v290: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u64;
	let mut v302: u32;
	let mut v307: u64;
	let mut v308: u32;
	let mut v309: u64;
	let mut v312: u32;
	let mut v313: u64;
	let mut v316: u32;
	let mut v317: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v324: u32;
	let mut v325: u64;
	let mut v328: u32;
	let mut v329: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v336: u32;
	let mut v337: u64;
	let mut v340: u32;
	let mut v341: u64;
	let mut v344: u32;
	let mut v345: u64;
	let mut v348: u32;
	let mut v349: u64;
	let mut v352: u32;
	let mut v353: u64;
	let mut v356: u32;
	let mut v357: u64;
	let mut v360: u32;
	let mut v361: u64;
	let mut v364: u32;
	let mut v365: u64;
	let mut v368: u32;
	let mut v369: u64;
	let mut v372: u32;
	let mut v373: u64;
	let mut v376: u32;
	let mut v377: u64;
	let mut v380: u32;
	let mut v381: u64;
	let mut v384: u32;
	let mut v385: u64;
	let mut v388: u32;
	let mut v389: u64;
	let mut v392: u32;
	let mut v393: u64;
	let mut v396: u32;
	let mut v397: u64;
	let mut v400: u32;
	let mut v401: u64;
	let mut v404: u32;
	let mut v405: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v412: u32;
	let mut v413: u64;
	let mut v416: u32;
	let mut v417: u64;
	let mut v420: u32;
	let mut v421: u64;
	let mut v424: u32;
	let mut v425: u64;
	let mut v428: u32;
	let mut v429: u64;
	let mut v432: u32;
	let mut v433: u64;
	let mut v436: u32;
	let mut v437: u64;
	let mut v438: u32;
	let mut v439: u64;
	let mut v441: u64;
	let mut v445: u32;
	let mut v450: u64;
	let mut v451: u32;
	let mut v452: u64;
	let mut v455: u32;
	let mut v456: u64;
	let mut v459: u32;
	let mut v460: u64;
	let mut v463: u32;
	let mut v464: u64;
	let mut v467: u32;
	let mut v468: u64;
	let mut v471: u32;
	let mut v472: u64;
	let mut v475: u32;
	let mut v476: u64;
	let mut v479: u32;
	let mut v480: u64;
	let mut v483: u32;
	let mut v484: u64;
	let mut v487: u32;
	let mut v488: u64;
	let mut v491: u32;
	let mut v492: u64;
	let mut v495: u32;
	let mut v496: u64;
	let mut v499: u32;
	let mut v500: u64;
	let mut v503: u32;
	let mut v504: u64;
	let mut v507: u32;
	let mut v508: u64;
	let mut v511: u32;
	let mut v512: u64;
	let mut v515: u32;
	let mut v516: u64;
	let mut v519: u32;
	let mut v520: u64;
	let mut v523: u32;
	let mut v524: u64;
	let mut v527: u32;
	let mut v528: u64;
	let mut v531: u32;
	let mut v532: u64;
	let mut v535: u32;
	let mut v536: u64;
	let mut v539: u32;
	let mut v540: u64;
	let mut v543: u32;
	let mut v544: u64;
	let mut v547: u32;
	let mut v548: u64;
	let mut v551: u32;
	let mut v552: u64;
	let mut v555: u32;
	let mut v556: u64;
	let mut v559: u32;
	let mut v560: u64;
	let mut v563: u32;
	let mut v564: u64;
	let mut v567: u32;
	let mut v568: u64;
	let mut v571: u32;
	let mut v572: u64;
	let mut v575: u32;
	let mut v576: u64;
	let mut v579: u32;
	let mut v580: u64;
	let mut v581: u32;
	let mut v582: u64;
	let mut v584: u64;
	let mut v588: u32;
	let mut v593: u64;
	let mut v594: u32;
	let mut v595: u64;
	let mut v598: u32;
	let mut v599: u64;
	let mut v602: u32;
	let mut v603: u64;
	let mut v606: u32;
	let mut v607: u64;
	let mut v610: u32;
	let mut v611: u64;
	let mut v614: u32;
	let mut v615: u64;
	let mut v618: u32;
	let mut v619: u64;
	let mut v622: u32;
	let mut v623: u64;
	let mut v626: u32;
	let mut v627: u64;
	let mut v630: u32;
	let mut v631: u64;
	let mut v634: u32;
	let mut v635: u64;
	let mut v638: u32;
	let mut v639: u64;
	let mut v642: u32;
	let mut v643: u64;
	let mut v646: u32;
	let mut v647: u64;
	let mut v650: u32;
	let mut v651: u64;
	let mut v654: u32;
	let mut v655: u64;
	let mut v658: u32;
	let mut v659: u64;
	let mut v662: u32;
	let mut v663: u64;
	let mut v666: u32;
	let mut v667: u64;
	let mut v670: u32;
	let mut v671: u64;
	let mut v674: u32;
	let mut v675: u64;
	let mut v678: u32;
	let mut v679: u64;
	let mut v682: u32;
	let mut v683: u64;
	let mut v686: u32;
	let mut v687: u64;
	let mut v690: u32;
	let mut v691: u64;
	let mut v694: u32;
	let mut v695: u64;
	let mut v698: u32;
	let mut v699: u64;
	let mut v702: u32;
	let mut v703: u64;
	let mut v706: u32;
	let mut v707: u64;
	let mut v710: u32;
	let mut v711: u64;
	let mut v714: u32;
	let mut v715: u64;
	let mut v718: u32;
	let mut v719: u64;
	let mut v722: u32;
	let mut v723: u64;
	let mut v724: u32;
	let mut v725: u64;
	let mut v727: u64;
	let mut v731: u32;
	let mut v736: u64;
	let mut v737: u32;
	let mut v738: u64;
	let mut v741: u32;
	let mut v742: u64;
	let mut v745: u32;
	let mut v746: u64;
	let mut v749: u32;
	let mut v750: u64;
	let mut v753: u32;
	let mut v754: u64;
	let mut v757: u32;
	let mut v758: u64;
	let mut v761: u32;
	let mut v762: u64;
	let mut v765: u32;
	let mut v766: u64;
	let mut v769: u32;
	let mut v770: u64;
	let mut v773: u32;
	let mut v774: u64;
	let mut v777: u32;
	let mut v778: u64;
	let mut v781: u32;
	let mut v782: u64;
	let mut v785: u32;
	let mut v786: u64;
	let mut v789: u32;
	let mut v790: u64;
	let mut v793: u32;
	let mut v794: u64;
	let mut v797: u32;
	let mut v798: u64;
	let mut v801: u32;
	let mut v802: u64;
	let mut v805: u32;
	let mut v806: u64;
	let mut v809: u32;
	let mut v810: u64;
	let mut v813: u32;
	let mut v814: u64;
	let mut v817: u32;
	let mut v818: u64;
	let mut v821: u32;
	let mut v822: u64;
	let mut v825: u32;
	let mut v826: u64;
	let mut v829: u32;
	let mut v830: u64;
	let mut v833: u32;
	let mut v834: u64;
	let mut v837: u32;
	let mut v838: u64;
	let mut v841: u32;
	let mut v842: u64;
	let mut v845: u32;
	let mut v846: u64;
	let mut v849: u32;
	let mut v850: u64;
	let mut v853: u32;
	let mut v854: u64;
	let mut v857: u32;
	let mut v858: u64;
	let mut v861: u32;
	let mut v862: u64;
	let mut v865: u32;
	let mut v866: u64;
	let mut v867: u32;
	let mut v868: u64;
	let mut v870: u64;
	let mut v874: u32;
	let mut v879: u64;
	let mut v880: u32;
	let mut v881: u64;
	let mut v884: u32;
	let mut v885: u64;
	let mut v888: u32;
	let mut v889: u64;
	let mut v892: u32;
	let mut v893: u64;
	let mut v896: u32;
	let mut v897: u64;
	let mut v900: u32;
	let mut v901: u64;
	let mut v904: u32;
	let mut v905: u64;
	let mut v908: u32;
	let mut v909: u64;
	let mut v912: u32;
	let mut v913: u64;
	let mut v916: u32;
	let mut v917: u64;
	let mut v920: u32;
	let mut v921: u64;
	let mut v924: u32;
	let mut v925: u64;
	let mut v928: u32;
	let mut v929: u64;
	let mut v932: u32;
	let mut v933: u64;
	let mut v936: u32;
	let mut v937: u64;
	let mut v940: u32;
	let mut v941: u64;
	let mut v944: u32;
	let mut v945: u64;
	let mut v948: u32;
	let mut v949: u64;
	let mut v952: u32;
	let mut v953: u64;
	let mut v956: u32;
	let mut v957: u64;
	let mut v960: u32;
	let mut v961: u64;
	let mut v964: u32;
	let mut v965: u64;
	let mut v968: u32;
	let mut v969: u64;
	let mut v972: u32;
	let mut v973: u64;
	let mut v976: u32;
	let mut v977: u64;
	let mut v980: u32;
	let mut v981: u64;
	let mut v984: u32;
	let mut v985: u64;
	let mut v988: u32;
	let mut v989: u64;
	let mut v992: u32;
	let mut v993: u64;
	let mut v996: u32;
	let mut v997: u64;
	let mut v1000: u32;
	let mut v1001: u64;
	let mut v1004: u32;
	let mut v1005: u64;
	let mut v1008: u32;
	let mut v1009: u64;
	let mut v1010: u32;
	let mut v1011: u64;
	let mut v1013: u64;
	let mut v1017: u32;
	let mut v1022: u64;
	let mut v1023: u32;
	let mut v1024: u64;
	let mut v1027: u32;
	let mut v1028: u64;
	let mut v1031: u32;
	let mut v1032: u64;
	let mut v1035: u32;
	let mut v1036: u64;
	let mut v1039: u32;
	let mut v1040: u64;
	let mut v1043: u32;
	let mut v1044: u64;
	let mut v1047: u32;
	let mut v1048: u64;
	let mut v1051: u32;
	let mut v1052: u64;
	let mut v1055: u32;
	let mut v1056: u64;
	let mut v1059: u32;
	let mut v1060: u64;
	let mut v1063: u32;
	let mut v1064: u64;
	let mut v1067: u32;
	let mut v1068: u64;
	let mut v1071: u32;
	let mut v1072: u64;
	let mut v1075: u32;
	let mut v1076: u64;
	let mut v1079: u32;
	let mut v1080: u64;
	let mut v1083: u32;
	let mut v1084: u64;
	let mut v1087: u32;
	let mut v1088: u64;
	let mut v1091: u32;
	let mut v1092: u64;
	let mut v1095: u32;
	let mut v1096: u64;
	let mut v1099: u32;
	let mut v1100: u64;
	let mut v1103: u32;
	let mut v1104: u64;
	let mut v1107: u32;
	let mut v1108: u64;
	let mut v1111: u32;
	let mut v1112: u64;
	let mut v1115: u32;
	let mut v1116: u64;
	let mut v1119: u32;
	let mut v1120: u64;
	let mut v1123: u32;
	let mut v1124: u64;
	let mut v1127: u32;
	let mut v1128: u64;
	let mut v1131: u32;
	let mut v1132: u64;
	let mut v1135: u32;
	let mut v1136: u64;
	let mut v1139: u32;
	let mut v1140: u64;
	let mut v1143: u32;
	let mut v1144: u64;
	let mut v1147: u32;
	let mut v1148: u64;
	let mut v1151: u32;
	let mut v1152: u64;
	let mut v1153: u32;
	let mut v1154: u64;
	let mut v1156: u64;
	let mut v1160: u32;
	let mut v1165: u64;
	let mut v1166: u32;
	let mut v1167: u64;
	let mut v1170: u32;
	let mut v1171: u64;
	let mut v1174: u32;
	let mut v1175: u64;
	let mut v1178: u32;
	let mut v1179: u64;
	let mut v1182: u32;
	let mut v1183: u64;
	let mut v1186: u32;
	let mut v1187: u64;
	let mut v1190: u32;
	let mut v1191: u64;
	let mut v1194: u32;
	let mut v1195: u64;
	let mut v1198: u32;
	let mut v1199: u64;
	let mut v1202: u32;
	let mut v1203: u64;
	let mut v1206: u32;
	let mut v1207: u64;
	let mut v1210: u32;
	let mut v1211: u64;
	let mut v1214: u32;
	let mut v1215: u64;
	let mut v1218: u32;
	let mut v1219: u64;
	let mut v1222: u32;
	let mut v1223: u64;
	let mut v1226: u32;
	let mut v1227: u64;
	let mut v1230: u32;
	let mut v1231: u64;
	let mut v1234: u32;
	let mut v1235: u64;
	let mut v1238: u32;
	let mut v1239: u64;
	let mut v1242: u32;
	let mut v1243: u64;
	let mut v1246: u32;
	let mut v1247: u64;
	let mut v1250: u32;
	let mut v1251: u64;
	let mut v1254: u32;
	let mut v1255: u64;
	let mut v1258: u32;
	let mut v1259: u64;
	let mut v1262: u32;
	let mut v1263: u64;
	let mut v1266: u32;
	let mut v1267: u64;
	let mut v1270: u32;
	let mut v1271: u64;
	let mut v1274: u32;
	let mut v1275: u64;
	let mut v1278: u32;
	let mut v1279: u64;
	let mut v1282: u32;
	let mut v1283: u64;
	let mut v1286: u32;
	let mut v1287: u64;
	let mut v1290: u32;
	let mut v1291: u64;
	let mut v1294: u32;
	let mut v1295: u64;
	let mut v1296: u32;
	let mut v1297: u64;
	let mut v1299: u64;
	v40 = k;
	v92 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v94 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v95 = (((a3 as u64)) as *const u32).read_unaligned();
	v96 = (cx.fp as u64).wrapping_add(7936);
	v97 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v99 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v99 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	core::ptr::copy((v97 as u64) as *const u8, (v96 as u64) as *mut u8, 176);
	v103 = (((v97.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v104 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a5, a3, a27);
	if ((v104 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v108 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a5, a3, v104);
			v112 = a1.wrapping_add((((v104.wrapping_mul(v92) as u64)).wrapping_mul(4u64)));
			v115 = a2.wrapping_add(((v104.wrapping_mul(v94) as u64)));
			v121 = ((v104.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v122 = a4.wrapping_add(v121);
			v123 = a5.wrapping_add(v121);
			v126 = add_r(splat(a27.wrapping_sub(v108).wrapping_mul(8u32) as u32), a28);
			v131 = (((v122.wrapping_add((((0u32.wrapping_add(v95) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v132 = cge_r(v126, splat(v131 as u32));
			v133 = v132;
			v134 = bic_r(v40, v133);
			v135 = any(&v134);
			if v135 {
				'b8: {
					v138 = (((v123.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v139 = (v138 != 0u32);
					if v139 {
						v154 = splat(if v139 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v150 = (((v123.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v152 = bsl_r(v134, splat(if ((v150 != 0u32)) { u32::MAX } else { 0 }), splat(if v139 { u32::MAX } else { 0 }));
						v154 = v152;
						break 'b8;
					}
				}
				v155 = bsl_r(v134, v154, v132);
				v142 = v155;
				break 'b7;
			} else {
				v142 = v132;
				break 'b7;
			}
		}
		v143 = v142;
		v144 = and_r(v40, v143);
		v145 = bic_r(v40, v144);
		v146 = any(&v145);
		if v146 {
			'b13: {
				v157 = v115.wrapping_add(16u64);
				v158 = (((v157 as u64)) as *const u32).read_unaligned();
				if ((((v158.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v164 = v112.wrapping_add(16u64);
					v165 = (((v164 as u64)) as *const u32).read_unaligned();
					v166 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v165);
					(((v166.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v169 = (((v164 as u64)) as *const u32).read_unaligned();
					v170 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v169);
					(((v170.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v173 = (((v164 as u64)) as *const u32).read_unaligned();
					v174 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v173);
					(((v174.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v177 = (((v164 as u64)) as *const u32).read_unaligned();
					v178 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v177);
					(((v178.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v181 = (((v164 as u64)) as *const u32).read_unaligned();
					v182 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v181);
					(((v182.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v185 = (((v164 as u64)) as *const u32).read_unaligned();
					v186 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v185);
					(((v186.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v189 = (((v164 as u64)) as *const u32).read_unaligned();
					v190 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v189);
					(((v190.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v193 = (((v164 as u64)) as *const u32).read_unaligned();
					v194 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v193);
					(((v194.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v197 = (((v164 as u64)) as *const u32).read_unaligned();
					v198 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v197);
					(((v198.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v201 = (((v164 as u64)) as *const u32).read_unaligned();
					v202 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v201);
					(((v202.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v205 = (((v164 as u64)) as *const u32).read_unaligned();
					v206 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v205);
					(((v206.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v209 = (((v164 as u64)) as *const u32).read_unaligned();
					v210 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v209);
					(((v210.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v213 = (((v164 as u64)) as *const u32).read_unaligned();
					v214 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v213);
					(((v214.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v217 = (((v164 as u64)) as *const u32).read_unaligned();
					v218 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v217);
					(((v218.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v221 = (((v164 as u64)) as *const u32).read_unaligned();
					v222 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v221);
					(((v222.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v225 = (((v164 as u64)) as *const u32).read_unaligned();
					v226 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v225);
					(((v226.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v229 = (((v164 as u64)) as *const u32).read_unaligned();
					v230 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v229);
					(((v230.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v233 = (((v164 as u64)) as *const u32).read_unaligned();
					v234 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v233);
					(((v234.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v237 = (((v164 as u64)) as *const u32).read_unaligned();
					v238 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v237);
					(((v238.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v241 = (((v164 as u64)) as *const u32).read_unaligned();
					v242 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v241);
					(((v242.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v245 = (((v164 as u64)) as *const u32).read_unaligned();
					v246 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v245);
					(((v246.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v249 = (((v164 as u64)) as *const u32).read_unaligned();
					v250 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v249);
					(((v250.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v253 = (((v164 as u64)) as *const u32).read_unaligned();
					v254 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v253);
					(((v254.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v257 = (((v164 as u64)) as *const u32).read_unaligned();
					v258 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v257);
					(((v258.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v261 = (((v164 as u64)) as *const u32).read_unaligned();
					v262 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v261);
					(((v262.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v265 = (((v164 as u64)) as *const u32).read_unaligned();
					v266 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v265);
					(((v266.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v269 = (((v164 as u64)) as *const u32).read_unaligned();
					v270 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v269);
					(((v270.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v273 = (((v164 as u64)) as *const u32).read_unaligned();
					v274 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v273);
					(((v274.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v277 = (((v164 as u64)) as *const u32).read_unaligned();
					v278 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v277);
					(((v278.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v281 = (((v164 as u64)) as *const u32).read_unaligned();
					v282 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v281);
					(((v282.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v285 = (((v164 as u64)) as *const u32).read_unaligned();
					v286 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v285);
					(((v286.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v289 = (((v164 as u64)) as *const u32).read_unaligned();
					v290 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v289);
					(((v290.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v293 = (((v164 as u64)) as *const u32).read_unaligned();
					v294 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v293);
					v295 = (((v164 as u64)) as *const u32).read_unaligned();
					v296 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v103, v295);
					v298 = (((v296.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v294, v298);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v302 = (((v157 as u64)) as *const u32).read_unaligned();
				if ((((v302.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					v307 = v112.wrapping_add(20u64);
					v308 = (((v307 as u64)) as *const u32).read_unaligned();
					v309 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v308);
					(((v309.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v312 = (((v307 as u64)) as *const u32).read_unaligned();
					v313 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v312);
					(((v313.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v316 = (((v307 as u64)) as *const u32).read_unaligned();
					v317 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v316);
					(((v317.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v320 = (((v307 as u64)) as *const u32).read_unaligned();
					v321 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v320);
					(((v321.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v324 = (((v307 as u64)) as *const u32).read_unaligned();
					v325 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v324);
					(((v325.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v328 = (((v307 as u64)) as *const u32).read_unaligned();
					v329 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v328);
					(((v329.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v332 = (((v307 as u64)) as *const u32).read_unaligned();
					v333 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v332);
					(((v333.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v336 = (((v307 as u64)) as *const u32).read_unaligned();
					v337 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v336);
					(((v337.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v340 = (((v307 as u64)) as *const u32).read_unaligned();
					v341 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v340);
					(((v341.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v344 = (((v307 as u64)) as *const u32).read_unaligned();
					v345 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v344);
					(((v345.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v348 = (((v307 as u64)) as *const u32).read_unaligned();
					v349 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v348);
					(((v349.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v352 = (((v307 as u64)) as *const u32).read_unaligned();
					v353 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v352);
					(((v353.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v356 = (((v307 as u64)) as *const u32).read_unaligned();
					v357 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v356);
					(((v357.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v360 = (((v307 as u64)) as *const u32).read_unaligned();
					v361 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v360);
					(((v361.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v364 = (((v307 as u64)) as *const u32).read_unaligned();
					v365 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v364);
					(((v365.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v368 = (((v307 as u64)) as *const u32).read_unaligned();
					v369 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v368);
					(((v369.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v372 = (((v307 as u64)) as *const u32).read_unaligned();
					v373 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v372);
					(((v373.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v376 = (((v307 as u64)) as *const u32).read_unaligned();
					v377 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v376);
					(((v377.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v380 = (((v307 as u64)) as *const u32).read_unaligned();
					v381 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v380);
					(((v381.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v384 = (((v307 as u64)) as *const u32).read_unaligned();
					v385 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v384);
					(((v385.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v388 = (((v307 as u64)) as *const u32).read_unaligned();
					v389 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v388);
					(((v389.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v392 = (((v307 as u64)) as *const u32).read_unaligned();
					v393 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v392);
					(((v393.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v396 = (((v307 as u64)) as *const u32).read_unaligned();
					v397 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v396);
					(((v397.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v400 = (((v307 as u64)) as *const u32).read_unaligned();
					v401 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v400);
					(((v401.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v404 = (((v307 as u64)) as *const u32).read_unaligned();
					v405 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v404);
					(((v405.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v408 = (((v307 as u64)) as *const u32).read_unaligned();
					v409 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v408);
					(((v409.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v412 = (((v307 as u64)) as *const u32).read_unaligned();
					v413 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v412);
					(((v413.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v416 = (((v307 as u64)) as *const u32).read_unaligned();
					v417 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v416);
					(((v417.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v420 = (((v307 as u64)) as *const u32).read_unaligned();
					v421 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v420);
					(((v421.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v424 = (((v307 as u64)) as *const u32).read_unaligned();
					v425 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v424);
					(((v425.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v428 = (((v307 as u64)) as *const u32).read_unaligned();
					v429 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v428);
					(((v429.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v432 = (((v307 as u64)) as *const u32).read_unaligned();
					v433 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v432);
					(((v433.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v436 = (((v307 as u64)) as *const u32).read_unaligned();
					v437 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v436);
					v438 = (((v307 as u64)) as *const u32).read_unaligned();
					v439 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v103, v438);
					v441 = (((v439.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v437, v441);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v445 = (((v157 as u64)) as *const u32).read_unaligned();
				if ((((v445.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					v450 = v112.wrapping_add(24u64);
					v451 = (((v450 as u64)) as *const u32).read_unaligned();
					v452 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v451);
					(((v452.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v455 = (((v450 as u64)) as *const u32).read_unaligned();
					v456 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v455);
					(((v456.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v459 = (((v450 as u64)) as *const u32).read_unaligned();
					v460 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v459);
					(((v460.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v463 = (((v450 as u64)) as *const u32).read_unaligned();
					v464 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v463);
					(((v464.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v467 = (((v450 as u64)) as *const u32).read_unaligned();
					v468 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v467);
					(((v468.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v471 = (((v450 as u64)) as *const u32).read_unaligned();
					v472 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v471);
					(((v472.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v475 = (((v450 as u64)) as *const u32).read_unaligned();
					v476 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v475);
					(((v476.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v479 = (((v450 as u64)) as *const u32).read_unaligned();
					v480 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v479);
					(((v480.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v483 = (((v450 as u64)) as *const u32).read_unaligned();
					v484 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v483);
					(((v484.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v487 = (((v450 as u64)) as *const u32).read_unaligned();
					v488 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v487);
					(((v488.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v491 = (((v450 as u64)) as *const u32).read_unaligned();
					v492 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v491);
					(((v492.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v495 = (((v450 as u64)) as *const u32).read_unaligned();
					v496 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v495);
					(((v496.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v499 = (((v450 as u64)) as *const u32).read_unaligned();
					v500 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v499);
					(((v500.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v503 = (((v450 as u64)) as *const u32).read_unaligned();
					v504 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v503);
					(((v504.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v507 = (((v450 as u64)) as *const u32).read_unaligned();
					v508 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v507);
					(((v508.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v511 = (((v450 as u64)) as *const u32).read_unaligned();
					v512 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v511);
					(((v512.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v515 = (((v450 as u64)) as *const u32).read_unaligned();
					v516 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v515);
					(((v516.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v519 = (((v450 as u64)) as *const u32).read_unaligned();
					v520 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v519);
					(((v520.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v523 = (((v450 as u64)) as *const u32).read_unaligned();
					v524 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v523);
					(((v524.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v527 = (((v450 as u64)) as *const u32).read_unaligned();
					v528 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v527);
					(((v528.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v531 = (((v450 as u64)) as *const u32).read_unaligned();
					v532 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v531);
					(((v532.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v535 = (((v450 as u64)) as *const u32).read_unaligned();
					v536 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v535);
					(((v536.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v539 = (((v450 as u64)) as *const u32).read_unaligned();
					v540 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v539);
					(((v540.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v543 = (((v450 as u64)) as *const u32).read_unaligned();
					v544 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v543);
					(((v544.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v547 = (((v450 as u64)) as *const u32).read_unaligned();
					v548 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v547);
					(((v548.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v551 = (((v450 as u64)) as *const u32).read_unaligned();
					v552 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v551);
					(((v552.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v555 = (((v450 as u64)) as *const u32).read_unaligned();
					v556 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v555);
					(((v556.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v559 = (((v450 as u64)) as *const u32).read_unaligned();
					v560 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v559);
					(((v560.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v563 = (((v450 as u64)) as *const u32).read_unaligned();
					v564 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v563);
					(((v564.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v567 = (((v450 as u64)) as *const u32).read_unaligned();
					v568 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v567);
					(((v568.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v571 = (((v450 as u64)) as *const u32).read_unaligned();
					v572 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v571);
					(((v572.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v575 = (((v450 as u64)) as *const u32).read_unaligned();
					v576 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v575);
					(((v576.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v579 = (((v450 as u64)) as *const u32).read_unaligned();
					v580 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v579);
					v581 = (((v450 as u64)) as *const u32).read_unaligned();
					v582 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v103, v581);
					v584 = (((v582.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v580, v584);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v588 = (((v157 as u64)) as *const u32).read_unaligned();
				if ((((v588.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					v593 = v112.wrapping_add(28u64);
					v594 = (((v593 as u64)) as *const u32).read_unaligned();
					v595 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v594);
					(((v595.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v598 = (((v593 as u64)) as *const u32).read_unaligned();
					v599 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v598);
					(((v599.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v602 = (((v593 as u64)) as *const u32).read_unaligned();
					v603 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v602);
					(((v603.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v606 = (((v593 as u64)) as *const u32).read_unaligned();
					v607 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v606);
					(((v607.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v610 = (((v593 as u64)) as *const u32).read_unaligned();
					v611 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v610);
					(((v611.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v614 = (((v593 as u64)) as *const u32).read_unaligned();
					v615 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v614);
					(((v615.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v618 = (((v593 as u64)) as *const u32).read_unaligned();
					v619 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v618);
					(((v619.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v622 = (((v593 as u64)) as *const u32).read_unaligned();
					v623 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v622);
					(((v623.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v626 = (((v593 as u64)) as *const u32).read_unaligned();
					v627 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v626);
					(((v627.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v630 = (((v593 as u64)) as *const u32).read_unaligned();
					v631 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v630);
					(((v631.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v634 = (((v593 as u64)) as *const u32).read_unaligned();
					v635 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v634);
					(((v635.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v638 = (((v593 as u64)) as *const u32).read_unaligned();
					v639 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v638);
					(((v639.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v642 = (((v593 as u64)) as *const u32).read_unaligned();
					v643 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v642);
					(((v643.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v646 = (((v593 as u64)) as *const u32).read_unaligned();
					v647 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v646);
					(((v647.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v650 = (((v593 as u64)) as *const u32).read_unaligned();
					v651 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v650);
					(((v651.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v654 = (((v593 as u64)) as *const u32).read_unaligned();
					v655 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v654);
					(((v655.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v658 = (((v593 as u64)) as *const u32).read_unaligned();
					v659 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v658);
					(((v659.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v662 = (((v593 as u64)) as *const u32).read_unaligned();
					v663 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v662);
					(((v663.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v666 = (((v593 as u64)) as *const u32).read_unaligned();
					v667 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v666);
					(((v667.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v670 = (((v593 as u64)) as *const u32).read_unaligned();
					v671 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v670);
					(((v671.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v674 = (((v593 as u64)) as *const u32).read_unaligned();
					v675 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v674);
					(((v675.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v678 = (((v593 as u64)) as *const u32).read_unaligned();
					v679 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v678);
					(((v679.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v682 = (((v593 as u64)) as *const u32).read_unaligned();
					v683 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v682);
					(((v683.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v686 = (((v593 as u64)) as *const u32).read_unaligned();
					v687 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v686);
					(((v687.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v690 = (((v593 as u64)) as *const u32).read_unaligned();
					v691 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v690);
					(((v691.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v694 = (((v593 as u64)) as *const u32).read_unaligned();
					v695 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v694);
					(((v695.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v698 = (((v593 as u64)) as *const u32).read_unaligned();
					v699 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v698);
					(((v699.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v702 = (((v593 as u64)) as *const u32).read_unaligned();
					v703 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v702);
					(((v703.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v706 = (((v593 as u64)) as *const u32).read_unaligned();
					v707 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v706);
					(((v707.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v710 = (((v593 as u64)) as *const u32).read_unaligned();
					v711 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v710);
					(((v711.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v714 = (((v593 as u64)) as *const u32).read_unaligned();
					v715 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v714);
					(((v715.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v718 = (((v593 as u64)) as *const u32).read_unaligned();
					v719 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v718);
					(((v719.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v722 = (((v593 as u64)) as *const u32).read_unaligned();
					v723 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v722);
					v724 = (((v593 as u64)) as *const u32).read_unaligned();
					v725 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v103, v724);
					v727 = (((v725.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v723, v727);
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v731 = (((v157 as u64)) as *const u32).read_unaligned();
				if ((((v731.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					v736 = v112.wrapping_add(32u64);
					v737 = (((v736 as u64)) as *const u32).read_unaligned();
					v738 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v737);
					(((v738.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v741 = (((v736 as u64)) as *const u32).read_unaligned();
					v742 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v741);
					(((v742.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v745 = (((v736 as u64)) as *const u32).read_unaligned();
					v746 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v745);
					(((v746.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v749 = (((v736 as u64)) as *const u32).read_unaligned();
					v750 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v749);
					(((v750.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v753 = (((v736 as u64)) as *const u32).read_unaligned();
					v754 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v753);
					(((v754.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v757 = (((v736 as u64)) as *const u32).read_unaligned();
					v758 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v757);
					(((v758.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v761 = (((v736 as u64)) as *const u32).read_unaligned();
					v762 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v761);
					(((v762.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v765 = (((v736 as u64)) as *const u32).read_unaligned();
					v766 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v765);
					(((v766.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v769 = (((v736 as u64)) as *const u32).read_unaligned();
					v770 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v769);
					(((v770.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v773 = (((v736 as u64)) as *const u32).read_unaligned();
					v774 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v773);
					(((v774.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v777 = (((v736 as u64)) as *const u32).read_unaligned();
					v778 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v777);
					(((v778.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v781 = (((v736 as u64)) as *const u32).read_unaligned();
					v782 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v781);
					(((v782.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v785 = (((v736 as u64)) as *const u32).read_unaligned();
					v786 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v785);
					(((v786.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v789 = (((v736 as u64)) as *const u32).read_unaligned();
					v790 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v789);
					(((v790.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v793 = (((v736 as u64)) as *const u32).read_unaligned();
					v794 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v793);
					(((v794.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v797 = (((v736 as u64)) as *const u32).read_unaligned();
					v798 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v797);
					(((v798.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v801 = (((v736 as u64)) as *const u32).read_unaligned();
					v802 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v801);
					(((v802.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v805 = (((v736 as u64)) as *const u32).read_unaligned();
					v806 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v805);
					(((v806.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v809 = (((v736 as u64)) as *const u32).read_unaligned();
					v810 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v809);
					(((v810.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v813 = (((v736 as u64)) as *const u32).read_unaligned();
					v814 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v813);
					(((v814.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v817 = (((v736 as u64)) as *const u32).read_unaligned();
					v818 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v817);
					(((v818.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v821 = (((v736 as u64)) as *const u32).read_unaligned();
					v822 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v821);
					(((v822.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v825 = (((v736 as u64)) as *const u32).read_unaligned();
					v826 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v825);
					(((v826.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v829 = (((v736 as u64)) as *const u32).read_unaligned();
					v830 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v829);
					(((v830.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v833 = (((v736 as u64)) as *const u32).read_unaligned();
					v834 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v833);
					(((v834.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v837 = (((v736 as u64)) as *const u32).read_unaligned();
					v838 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v837);
					(((v838.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v841 = (((v736 as u64)) as *const u32).read_unaligned();
					v842 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v841);
					(((v842.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v845 = (((v736 as u64)) as *const u32).read_unaligned();
					v846 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v845);
					(((v846.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v849 = (((v736 as u64)) as *const u32).read_unaligned();
					v850 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v849);
					(((v850.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v853 = (((v736 as u64)) as *const u32).read_unaligned();
					v854 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v853);
					(((v854.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v857 = (((v736 as u64)) as *const u32).read_unaligned();
					v858 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v857);
					(((v858.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v861 = (((v736 as u64)) as *const u32).read_unaligned();
					v862 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v861);
					(((v862.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v865 = (((v736 as u64)) as *const u32).read_unaligned();
					v866 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v865);
					v867 = (((v736 as u64)) as *const u32).read_unaligned();
					v868 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v103, v867);
					v870 = (((v868.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v866, v870);
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v874 = (((v157 as u64)) as *const u32).read_unaligned();
				if ((((v874.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					v879 = v112.wrapping_add(36u64);
					v880 = (((v879 as u64)) as *const u32).read_unaligned();
					v881 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v880);
					(((v881.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v884 = (((v879 as u64)) as *const u32).read_unaligned();
					v885 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v884);
					(((v885.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v888 = (((v879 as u64)) as *const u32).read_unaligned();
					v889 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v888);
					(((v889.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v892 = (((v879 as u64)) as *const u32).read_unaligned();
					v893 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v892);
					(((v893.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v896 = (((v879 as u64)) as *const u32).read_unaligned();
					v897 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v896);
					(((v897.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v900 = (((v879 as u64)) as *const u32).read_unaligned();
					v901 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v900);
					(((v901.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v904 = (((v879 as u64)) as *const u32).read_unaligned();
					v905 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v904);
					(((v905.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v908 = (((v879 as u64)) as *const u32).read_unaligned();
					v909 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v908);
					(((v909.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v912 = (((v879 as u64)) as *const u32).read_unaligned();
					v913 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v912);
					(((v913.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
					v916 = (((v879 as u64)) as *const u32).read_unaligned();
					v917 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v916);
					(((v917.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v920 = (((v879 as u64)) as *const u32).read_unaligned();
					v921 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v920);
					(((v921.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v924 = (((v879 as u64)) as *const u32).read_unaligned();
					v925 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v924);
					(((v925.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v928 = (((v879 as u64)) as *const u32).read_unaligned();
					v929 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v928);
					(((v929.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v932 = (((v879 as u64)) as *const u32).read_unaligned();
					v933 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v932);
					(((v933.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v936 = (((v879 as u64)) as *const u32).read_unaligned();
					v937 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v936);
					(((v937.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v940 = (((v879 as u64)) as *const u32).read_unaligned();
					v941 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v940);
					(((v941.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v944 = (((v879 as u64)) as *const u32).read_unaligned();
					v945 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v944);
					(((v945.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v948 = (((v879 as u64)) as *const u32).read_unaligned();
					v949 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v948);
					(((v949.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v952 = (((v879 as u64)) as *const u32).read_unaligned();
					v953 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v952);
					(((v953.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v956 = (((v879 as u64)) as *const u32).read_unaligned();
					v957 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v956);
					(((v957.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v960 = (((v879 as u64)) as *const u32).read_unaligned();
					v961 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v960);
					(((v961.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v964 = (((v879 as u64)) as *const u32).read_unaligned();
					v965 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v964);
					(((v965.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v968 = (((v879 as u64)) as *const u32).read_unaligned();
					v969 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v968);
					(((v969.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v972 = (((v879 as u64)) as *const u32).read_unaligned();
					v973 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v972);
					(((v973.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v976 = (((v879 as u64)) as *const u32).read_unaligned();
					v977 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v976);
					(((v977.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v980 = (((v879 as u64)) as *const u32).read_unaligned();
					v981 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v980);
					(((v981.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v984 = (((v879 as u64)) as *const u32).read_unaligned();
					v985 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v984);
					(((v985.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v988 = (((v879 as u64)) as *const u32).read_unaligned();
					v989 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v988);
					(((v989.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v992 = (((v879 as u64)) as *const u32).read_unaligned();
					v993 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v992);
					(((v993.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v996 = (((v879 as u64)) as *const u32).read_unaligned();
					v997 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v996);
					(((v997.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1000 = (((v879 as u64)) as *const u32).read_unaligned();
					v1001 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1000);
					(((v1001.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1004 = (((v879 as u64)) as *const u32).read_unaligned();
					v1005 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1004);
					(((v1005.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1008 = (((v879 as u64)) as *const u32).read_unaligned();
					v1009 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1008);
					v1010 = (((v879 as u64)) as *const u32).read_unaligned();
					v1011 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v103, v1010);
					v1013 = (((v1011.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v1009, v1013);
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v1017 = (((v157 as u64)) as *const u32).read_unaligned();
				if ((((v1017.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					v1022 = v112.wrapping_add(40u64);
					v1023 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1024 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1023);
					(((v1024.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1027 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1028 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1027);
					(((v1028.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1031 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1032 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1031);
					(((v1032.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1035 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1036 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1035);
					(((v1036.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1039 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1040 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1039);
					(((v1040.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1043 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1044 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1043);
					(((v1044.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1047 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1048 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1047);
					(((v1048.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1051 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1052 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1051);
					(((v1052.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1055 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1056 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1055);
					(((v1056.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1059 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1060 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1059);
					(((v1060.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1063 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1064 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1063);
					(((v1064.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1067 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1068 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1067);
					(((v1068.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1071 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1072 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1071);
					(((v1072.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1075 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1076 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1075);
					(((v1076.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1079 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1080 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1079);
					(((v1080.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1083 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1084 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1083);
					(((v1084.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1087 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1088 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1087);
					(((v1088.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1091 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1092 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1091);
					(((v1092.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1095 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1096 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1095);
					(((v1096.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1099 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1100 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1099);
					(((v1100.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1103 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1104 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1103);
					(((v1104.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1107 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1108 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1107);
					(((v1108.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1111 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1112 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1111);
					(((v1112.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1115 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1116 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1115);
					(((v1116.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1119 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1119);
					(((v1120.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1123 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1123);
					(((v1124.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1127 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1127);
					(((v1128.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1131 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1131);
					(((v1132.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1135 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1135);
					(((v1136.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1139 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1139);
					(((v1140.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1143 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1144 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1143);
					(((v1144.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1147 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1148 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1147);
					(((v1148.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1151 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1152 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1151);
					v1153 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1154 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v103, v1153);
					v1156 = (((v1154.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v1152, v1156);
					break 'b31;
				} else {
					break 'b31;
				}
			}
			v1160 = (((v157 as u64)) as *const u32).read_unaligned();
			if ((((v1160.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				v1165 = v112.wrapping_add(44u64);
				v1166 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1167 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1166);
				(((v1167.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
				v1170 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1170);
				(((v1171.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1174 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1175 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1174);
				(((v1175.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1178 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1179 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1178);
				(((v1179.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1182 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1183 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1182);
				(((v1183.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1186 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1187 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1186);
				(((v1187.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1190 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1191 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1190);
				(((v1191.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1194 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1195 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1194);
				(((v1195.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1198 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1199 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1198);
				(((v1199.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1202 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1203 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1202);
				(((v1203.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1206 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1207 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1206);
				(((v1207.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1210 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1211 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1210);
				(((v1211.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1214 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1215 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1214);
				(((v1215.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
				v1218 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1219 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1218);
				(((v1219.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1222 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1223 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1222);
				(((v1223.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1226 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1227 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1226);
				(((v1227.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1230 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1231 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1230);
				(((v1231.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1234 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1235 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1234);
				(((v1235.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1238 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1239 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1238);
				(((v1239.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1242 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1243 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1242);
				(((v1243.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1246 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1247 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1246);
				(((v1247.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1250 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1251 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1250);
				(((v1251.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1254 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1255 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1254);
				(((v1255.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1258 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1259 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1258);
				(((v1259.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1262 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1263 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1262);
				(((v1263.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1266 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1267 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1266);
				(((v1267.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1270 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1271 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1270);
				(((v1271.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1274 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1275 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1274);
				(((v1275.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1278 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1279 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1278);
				(((v1279.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1282 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1283 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1282);
				(((v1283.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1286 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1287 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1286);
				(((v1287.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1290 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1291 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1290);
				(((v1291.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1294 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1295 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1294);
				v1296 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1297 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v103, v1296);
				v1299 = (((v1297.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v1295, v1299);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `change_rows_change`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0569ced3d4f7c2d0(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i8c69c94b170adbbd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05ed56bb1af3de18(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: u32;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	'b5: {
		v1 = k;
		v9 = 0u32;
		v13 = (l64(a0)[first(&v1) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v1) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v33 = lda_u32(add64(a1, splat64((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v34 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v33, a3, 1u32);
			v35 = lo::<1, 2>(v34);
			v40 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v42 = clt_r(v35, v40);
			v43 = and_r(v1, v42);
			v44 = bic_r(v1, v43);
			v45 = any(&v44);
			if v45 {
				v51 = sub_r(v35, v40);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v44);
				v58 = add_r(v40, mul_r(v51, v56));
				(v61, v62, v63) = (v44, v44, splat(v9 as u32));
				'l6: loop {
					v64 = any(&v61);
					if v64 {
						v66 = iota(cx.lid0 % 32);
						v67 = (words1(v66)[first(&v61) & 7] as u32);
						v69 = ceq_r(v66, splat(v67 as u32));
						v70 = and_r(v61, v69);
						v71 = (l64(a0)[first(&v70) & 7] as u64);
						v72 = (l64(a1)[first(&v70) & 7] as u64);
						v73 = (l64(a2)[first(&v70) & 7] as u64);
						v74 = (words1(a3)[first(&v70) & 7] as u32);
						v75 = i14284b02300658c8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v70, v71, v72, v73, 0u32, v74);
						v76 = bsl_r(v70, splat(v75 as u32), v63);
						v77 = bic_r(v61, v70);
						(v61, v62, v63) = (v77, v70, v76);
						continue 'l6;
					} else {
						v80 = bsl_r(v44, add_r(v58, v63), v35);
						v49 = v80;
						break 'b5;
					}
				}
			} else {
				v49 = v35;
				break 'b5;
			}
		} else {
			v47 = ic4ca5b4ca4442f60(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, v17, v22, a3);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `px_insert`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05fc3578169048ec(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) {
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
	v15 = (l64(a0)[first(&v0) & 7] as u64);
	v17 = eq64(a0, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = (l64(a3)[first(&v0) & 7] as u64);
	v21 = eq64(a3, splat64(v19 as u64));
	v22 = bic_r(v0, v21);
	v23 = orr_r(v18, v22);
	v24 = any(&v23);
	if v24 {
		v27 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
		v30 = lda_u32(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 1]))), v0);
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
							v99 = if00225b69c0a7aed(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v68, a3, a4, a2, v80);
							v106 = add64(a0, cat_w(add_r(v98, mul_r(splat(4u32 as u32), and_r(and_r(v99, sub_r(v89, splat(1u32 as u32))), splat(536870911u32 as u32)))), R([vdupq_n_u32(0); 1])));
							v108 = { let a = l64(v106); let xs = words1(add_r(a4, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v68); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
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
		i6e9ba0854130a2e6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, v19, a4);
		return ;
	}
}

/// `wv_xvalue`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i062f90597b41abd3(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: u32;
	let mut v11: R<1>;
	let mut v21: i64;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	'b3: {
		v1 = k;
		v5 = 0u32;
		v11 = R([vdupq_n_u32(0); 1]);
		v21 = 0i64;
		v24 = and_r(a1, splat(255u32 as u32));
		v26 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v27 = add64(a0, splat64(176u64 as u64));
		v28 = lda_u64(v27, v1);
		v29 = add64(a0, splat64(192u64 as u64));
		v30 = lda_u64(v29, v1);
		v31 = lda_u64(v29, v1);
		v32 = add64(a0, splat64(200u64 as u64));
		v33 = lda_u32(v32, v1);
		v35 = lda_u32(add64(v31, splat64(324u64 as u64)), v1);
		v42 = lda_u32(add64(v30, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v35, v33), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
		v43 = i8c228d1d95493c53(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v28, v42, v24);
		v44 = add64(a0, splat64(184u64 as u64));
		v45 = lda_u64(v44, v1);
		v46 = lda_u64(v27, v1);
		v50 = lda_u32(add64(v46, cat_w(add_r(v43, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
		v51 = i92c052fe3f2ba9fb(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v45, v50);
		v52 = lda_u64(v27, v1);
		v54 = cat_w(add_r(v43, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
		v56 = lda_u32(add64(v52, v54), v1);
		v60 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v56.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
		v61 = and_r(v1, v60);
		v62 = bic_r(v1, v60);
		v63 = any(&v61);
		if v63 {
			v65 = lda_u64(v44, v61);
			v67 = if33de97233b9c8d7(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v61, v65, add64(a0, splat64(208u64 as u64)), v51);
			v70 = v67;
			break 'b3;
		} else {
			v70 = splat(v5 as u32);
			break 'b3;
		}
	}
	'b6: {
		v71 = bsl_r(v62, splat(4294967295u32 as u32), v70);
		v73 = cne_r(v71, splat(4294967295u32 as u32));
		v74 = and_r(v1, v73);
		v75 = any(&v74);
		if v75 {
			v77 = add64(a0, splat64(208u64 as u64));
			v78 = fla((cx.fp as u64).wrapping_add(16896), 48);
			cpy(at((cx.fp as u64).wrapping_add(16896), iota(0), 48), l64(v77), &v74, 48);
			v80 = ld_u64(((cx.fp as u64).wrapping_add(16896)) as *const u8, iota(0), 48);
			v81 = fla((cx.fp as u64).wrapping_add(16920), 48);
			v82 = ld_u32(((cx.fp as u64).wrapping_add(16920)) as *const u8, iota(0), 48);
			v87 = lda_u32(add64(v80, mul64(cat_w(add_r(v82, v71), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v74);
			v88 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v74, a0, v87);
			v89 = lda_u64(v29, v74);
			v90 = lda_u64(v29, v74);
			v91 = lda_u32(v32, v74);
			v92 = add_r(splat(4u32 as u32), v24);
			v94 = lda_u32(add64(v90, splat64(324u64 as u64)), v74);
			v101 = lda_u32(add64(v89, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v94, v91), v92))), R([vdupq_n_u32(0); 1]))), v74);
			v102 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v74, v88, v101, v26);
			(v105, v106) = (v74, v102);
			break 'b6;
		} else {
			(v105, v106) = (v11, splat64(v21 as u64));
			break 'b6;
		}
	}
	'b11: {
		v107 = bic_r(v1, v105);
		v108 = any(&v107);
		if v108 {
			'b12: {
				v110 = lda_u64(v29, v107);
				v111 = lda_u64(v29, v107);
				v112 = lda_u32(v32, v107);
				v114 = lda_u32(add64(v111, splat64(324u64 as u64)), v107);
				v121 = lda_u32(add64(v110, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v114, v112), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v107);
				v122 = v121;
				v123 = lda_u64(v27, v107);
				v125 = lda_u32(add64(v123, v54), v107);
				v128 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v125.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v129 = v128;
				v130 = and_r(v107, v129);
				v131 = any(&v130);
				if v131 {
					v136 = lda_u64(v27, v130);
					v138 = lda_u32(add64(v136, v54), v130);
					v142 = bsl_r(v130, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v138.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v128);
					v145 = v142;
					break 'b12;
				} else {
					v145 = v128;
					break 'b12;
				}
			}
			'b15: {
				v146 = v145;
				v147 = and_r(v107, v146);
				v149 = bsl_r(v147, sub_r(R([vdupq_n_u32(0); 1]), v122), v122);
				v150 = lda_u64(v29, v107);
				v151 = lda_u64(v29, v107);
				v152 = lda_u32(v32, v107);
				v153 = add_r(splat(4u32 as u32), v24);
				v155 = lda_u32(add64(v151, splat64(324u64 as u64)), v107);
				v162 = lda_u32(add64(v150, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v155, v152), v153))), R([vdupq_n_u32(0); 1]))), v107);
				v163 = lda_u64(v44, v107);
				v164 = add64(a0, splat64(208u64 as u64));
				v165 = if44e611a4e55f3ae(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v107, v163, v164, v51);
				v167 = cne_r(and_r(v162, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v170 = and_r(v167, cne_r(v165, splat(4294967295u32 as u32)));
				v171 = and_r(v107, v170);
				v172 = any(&v171);
				if v172 {
					v174 = ic5ec11cb27128fcd(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v171, a0, v164, v165, v162, v26);
					v175 = bsl_w(v171, v174, v106);
					v176 = orr_r(v105, v171);
					(v179, v180) = (v176, v175);
					break 'b15;
				} else {
					(v179, v180) = (v105, v106);
					break 'b15;
				}
			}
			v181 = bic_r(v107, v179);
			v182 = any(&v181);
			if v182 {
				v184 = lda_u64(v27, v181);
				v186 = lda_u32(add64(v184, v54), v181);
				v189 = iaad9ff894e9500f2(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v181, a0, v51, and_r(R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v149);
				v190 = lda_u64(v44, v181);
				v191 = i035c107e9d18b800(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v181, a0, v190, v51, v189, v162, v26);
				v192 = bsl_w(v181, v191, v180);
				v134 = v192;
				break 'b11;
			} else {
				v134 = v180;
				break 'b11;
			}
		} else {
			v134 = v106;
			break 'b11;
		}
	}
	return v134;
}

/// `ch_projects`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06550a3b0b7c5cad(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v14: bool;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: u32;
	let mut v23: u32;
	let mut v34: u32;
	let mut v27: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v38: u32;
	let mut v42: u32;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v53: u32;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v57: u32;
	let mut v62: R<1>;
	let mut v67: u32;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v73: u32;
	let mut v76: u32;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: bool;
	let mut v172: u32;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v114: bool;
	let mut v164: u32;
	let mut v98: u32;
	let mut v108: bool;
	let mut v102: u32;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v121: u32;
	let mut v125: u32;
	let mut v126: bool;
	let mut v129: bool;
	let mut v160: bool;
	let mut v161: R<1>;
	let mut v134: u32;
	let mut v138: u32;
	let mut v139: bool;
	let mut v142: bool;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v146: u32;
	let mut v149: bool;
	let mut v153: bool;
	let mut v156: bool;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v14 = false;
		v18 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(48u32);
		v20 = (0u32 < v18);
		if v20 {
			(v22, v23) = (v19, 0u32);
			'l3: loop {
				v27 = (((a0.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v31 = v22.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27))));
				v32 = any(&v3);
				if v32 {
					v42 = v23.wrapping_add(1u32);
					if v32 {
						if ((v42 < v18)) {
							(v22, v23) = (v31, v42);
							continue 'l3;
						} else {
							v34 = v31;
							break 'b4;
						}
					} else {
						v34 = v31;
						break 'b4;
					}
				} else {
					v34 = v31;
					break 'b4;
				}
			}
		} else {
			v34 = v19;
			break 'b4;
		}
	}
	'b12: {
		v38 = (((a0.wrapping_add(((v34.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if v20 {
			(v50, v51, v52, v53) = (v19, v10, v14, 0u32);
			'l11: loop {
				'b18: {
					v57 = (((a0.wrapping_add(((v50.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v57)) {
						(v67, v68, v69) = (0u32, v51, v52);
						'l17: loop {
							'b23: {
								v73 = v50.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v67))));
								v76 = (((a0.wrapping_add(((v73 as u64))) as u64)) as *const u32).read_unaligned();
								if ((v76 != 1u32)) {
									(v90, v91) = (v68, v69);
									break 'b23;
								} else {
									'b30: {
										v96 = (0u32 < v38);
										if v96 {
											v114 = true;
											break 'b30;
										} else {
											v114 = v96;
											break 'b30;
										}
									}
									'b40: {
										if v114 {
											v98 = 0u32;
											'l39: loop {
												'b45: {
													v102 = v34.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v98))));
													v105 = (((a0.wrapping_add(((v102 as u64))) as u64)) as *const u32).read_unaligned();
													v106 = (v105 == 2u32);
													if v106 {
														v121 = (((a0.wrapping_add(((v102.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
														v125 = (((a0.wrapping_add(((v73.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
														v126 = (v121 == v125);
														v129 = v126;
														break 'b45;
													} else {
														v129 = v106;
														break 'b45;
													}
												}
												'b48: {
													if v129 {
														v134 = (((a0.wrapping_add(((v102.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v138 = (((a0.wrapping_add(((v73.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v139 = (v134 == v138);
														v142 = v139;
														break 'b48;
													} else {
														v142 = v129;
														break 'b48;
													}
												}
												v143 = bic_r(v3, v68);
												v144 = any(&v143);
												if v144 {
													v146 = v98.wrapping_add(1u32);
													if v144 {
														'b55: {
															v149 = (v146 < v38);
															if v149 {
																v153 = if any(&v143) { ((!v142)) } else { v149 };
																v156 = v153;
																break 'b55;
															} else {
																v156 = v149;
																break 'b55;
															}
														}
														if v156 {
															v98 = v146;
															continue 'l39;
														} else {
															v108 = v142;
															break 'b40;
														}
													} else {
														v108 = v142;
														break 'b40;
													}
												} else {
													v108 = v142;
													break 'b40;
												}
											}
										} else {
											v108 = false;
											break 'b40;
										}
									}
									v109 = bic_r(v3, v68);
									if ((!v108)) {
										v160 = if any(&v109) { true } else { v69 };
										v161 = orr_r(v68, v109);
										(v90, v91) = (v161, v160);
										break 'b23;
									} else {
										(v90, v91) = (v68, v69);
										break 'b23;
									}
								}
							}
							v92 = bic_r(v3, v90);
							v93 = any(&v92);
							if v93 {
								v164 = v67.wrapping_add(1u32);
								if v93 {
									if ((v164 < v57)) {
										(v67, v68, v69) = (v164, v90, v91);
										continue 'l17;
									} else {
										(v79, v80) = (v90, v91);
										break 'b18;
									}
								} else {
									(v79, v80) = (v90, v91);
									break 'b18;
								}
							} else {
								(v79, v80) = (v90, v91);
								break 'b18;
							}
						}
					} else {
						(v79, v80) = (v51, v52);
						break 'b18;
					}
				}
				v84 = v50.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v57))));
				v85 = bic_r(v3, v79);
				v86 = any(&v85);
				if v86 {
					v172 = v53.wrapping_add(1u32);
					if v86 {
						if ((v172 < v18)) {
							(v50, v51, v52, v53) = (v84, v79, v80, v172);
							continue 'l11;
						} else {
							(v60, v61) = (v79, v80);
							break 'b12;
						}
					} else {
						(v60, v61) = (v79, v80);
						break 'b12;
					}
				} else {
					(v60, v61) = (v79, v80);
					break 'b12;
				}
			}
		} else {
			(v60, v61) = (v10, v14);
			break 'b12;
		}
	}
	v62 = bic_r(v3, v60);
	return (if any(&v62) { false } else { v61 });
}

