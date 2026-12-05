//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `order_passes_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7dc07f732ad09cf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	'b3: {
		v0 = k;
		v6 = fla(cx.fp as u64 + 7424, 144);
		v7 = fla(cx.fp as u64 + 12032, 144);
		i2b35a1eae4442272(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
		v9 = fla(cx.fp as u64 + 31744, 144);
		cpyb((cx.fp as u64 + 12032), (cx.fp as u64 + 31744), &v0, 144);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 12032), &v0, 144);
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v13);
		v15 = fla(cx.fp as u64 + 7560, 144);
		v16 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
		v17 = v16;
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = fla(cx.fp as u64 + 7552, 144);
			v22 = ld_u32(((cx.fp as u64 + 7552)) as *const u8, iota(0), 144);
			v23 = fla(cx.fp as u64 + 7532, 144);
			v24 = ld_u32(((cx.fp as u64 + 7532)) as *const u8, iota(0), 144);
			v27 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v18, v22), 1);
			v29 = clt_r(v27, v24);
			v30 = bic_r(v18, v29);
			v32 = bsl_r(v18, bsl_r(v30, splat(0u32 as u32), v24), splat(0u32 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `src_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib806caabb977352b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v10: u32;
	let mut v13: i64;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: u64;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v117: R<2>;
	let mut v121: R<2>;
	let mut v126: R<1>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v13 = 0i64;
		v14 = fla(cx.fp as u64 + 7424, 80);
		v16 = lda_u32(add64(a0, splat64(192u64 as u64)), v2);
		v17 = fla(cx.fp as u64 + 9984, 80);
		v18 = (l64(a0)[first(&v2)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, v16);
			v25 = fla(cx.fp as u64 + 27136, 80);
			cpyb((cx.fp as u64 + 9984), (cx.fp as u64 + 27136), &v2, 80);
			break 'b3;
		} else {
			ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v18, v16);
			v29 = fla(cx.fp as u64 + 27136, 80);
			cpyb((cx.fp as u64 + 9984), (cx.fp as u64 + 27136), &v2, 80);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 9984), &v2, 80);
	(v34, v35, v36, v37, v38, v39, v40) = (v2, a1, splat(0u32 as u32), splat(v10 as u32), splat64(v13 as u64), splat(v10 as u32), v8);
	'l4: loop {
		'b9: {
			v41 = fla(cx.fp as u64 + 7472, 80);
			v42 = ld_u32(((cx.fp as u64 + 7472)) as *const u8, iota(0), 80);
			v43 = fla(cx.fp as u64 + 7468, 80);
			v44 = ld_u32(((cx.fp as u64 + 7468)) as *const u8, iota(0), 80);
			v45 = sub_r(v42, v44);
			v46 = i5e2116b1d430a9ae(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v34, v14);
			v47 = add_r(v45, v46);
			v48 = clt_r(v35, v47);
			v49 = v48;
			v50 = bic_r(v34, v49);
			v51 = add_r(v36, splat(1u32 as u32));
			v53 = lda_u32(add64(a0, splat64(196u64 as u64)), v50);
			v56 = orr_r(v48, ceq_r(v51, v53));
			v57 = and_r(v34, v56);
			v58 = any(&v57);
			if v58 {
				'b10: {
					sta_u8(a3, v57, and_r(cge_r(v35, v45), splat(1)));
					v62 = cne_r(lda_u8(a3, v57), R([vdupq_n_u32(0); 1]));
					v63 = v62;
					v64 = and_r(v57, v63);
					v65 = bic_r(v57, v63);
					v66 = any(&v64);
					if v66 {
						v76 = fla(cx.fp as u64 + 7440, 80);
						v77 = ld_u64(((cx.fp as u64 + 7440)) as *const u8, iota(0), 80);
						v78 = ld_u64(((cx.fp as u64 + 7440)) as *const u8, iota(0), 80);
						v80 = lda_u32(add64(v78, splat64(8u64 as u64)), v64);
						v81 = bsl_r(v64, v80, v37);
						v84 = if960a06d0109ac50(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v64, v77, 0u32, sub_r(add_r(v81, v35), v45), splat(1u32 as u32), 0u64);
						v86 = bsl_w(v64, v84, v38);
						v88 = bsl_r(v64, (lo::<1, 2>(v86)), v39);
						(v91, v92, v93) = (v88, v81, v86);
						break 'b10;
					} else {
						(v91, v92, v93) = (v39, v37, v38);
						break 'b10;
					}
				}
				v94 = ld_u32(((cx.fp as u64 + 7468)) as *const u8, iota(0), 80);
				v96 = bsl_r(v65, add_r(v94, v35), v91);
				sta_u32(a2, v57, v96);
				v98 = fla(cx.fp as u64 + 15872, 80);
				cpyb((cx.fp as u64 + 15872), (cx.fp as u64 + 7424), &v57, 80);
				v100 = orr_r(v40, v57);
				(v69, v70, v71, v72) = (v100, v92, v93, v96);
				break 'b9;
			} else {
				(v69, v70, v71, v72) = (v40, v37, v38, v39);
				break 'b9;
			}
		}
		'b15: {
			v73 = bic_r(v34, v69);
			v74 = any(&v73);
			if v74 {
				'b16: {
					v103 = bsl_r(v73, sub_r(v35, v47), v35);
					v104 = fla(cx.fp as u64 + 7476, 80);
					v105 = ld_u32(((cx.fp as u64 + 7476)) as *const u8, iota(0), 80);
					v106 = fla(cx.fp as u64 + 13312, 80);
					v107 = (l64(a0)[first(&v73)] as u64);
					v109 = eq64(a0, splat64(v107 as u64));
					v110 = bic_r(v73, v109);
					v111 = any(&v110);
					if v111 {
						ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v73, a0, v105);
						v117 = fla(cx.fp as u64 + 27136, 80);
						cpyb((cx.fp as u64 + 13312), (cx.fp as u64 + 27136), &v73, 80);
						break 'b16;
					} else {
						ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v73, v107, v105);
						v121 = fla(cx.fp as u64 + 27136, 80);
						cpyb((cx.fp as u64 + 13312), (cx.fp as u64 + 27136), &v73, 80);
						break 'b16;
					}
				}
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 13312), &v73, 80);
				v114 = v103;
				break 'b15;
			} else {
				v114 = v35;
				break 'b15;
			}
		}
		if v74 {
			v126 = bsl_r(v73, v51, v36);
			if v74 {
				(v34, v35, v36, v37, v38, v39, v40) = (v73, v114, v126, v70, v71, v72, v69);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `house_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib80fe1ffddf7d9ac(cx: Cx) {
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
	iaba4d6528441246d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `member_kills`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib85ebae5ff9771d7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: bool;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v17: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	'b3: {
		v0 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		if v8 {
			v10 = ia780776e990c4696(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a1, a3);
			v12 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v10.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
			v17 = v12;
			break 'b3;
		} else {
			v14 = i6942b13086c73b5b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a2, a3);
			v15 = and_r(v14, splat(1));
			v17 = v15;
			break 'b3;
		}
	}
	return cne_r(v17, R([vdupq_n_u32(0); 1]));
}

/// `wave_retract_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib89914b360f6776c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v40: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v147: u32;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v161: R<1>;
	let mut v157: u32;
	let mut v159: R<1>;
	let mut v153: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v169: u32;
	let mut v171: u32;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v262: bool;
	let mut v177: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v264: R<2>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v279: bool;
	let mut v380: u64;
	let mut v381: u64;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v281: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v230: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v314: R<1>;
	let mut v315: R<2>;
	let mut v316: u32;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<2>;
	let mut v326: R<1>;
	let mut v327: R<2>;
	let mut v231: bool;
	let mut v334: bool;
	let mut v328: bool;
	let mut v233: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v377: R<1>;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v253: R<1>;
	let mut v354: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v364: R<2>;
	let mut v367: R<1>;
	let mut v368: R<2>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v373: R<1>;
	v10 = k;
	v40 = 0u32;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 40448);
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v10, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v10, v109);
		v111 = bic_r(v10, v110);
		v112 = any(&v111);
		if v112 {
			v124 = cne_r(v92, splat(0u32 as u32));
			v125 = and_r(v111, v124);
			v126 = orr_r(v110, v125);
			v127 = bic_r(v111, v126);
			v128 = any(&v127);
			if v128 {
				'b17: {
					v132 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v133 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v127, v64, v132);
					v135 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v127, v64, v135);
					v138 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v140 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v142 = (((v136.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					if ((v140 == 4u32)) {
						'b18: {
							v147 = (((v136.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v148 = (v147 == 0u32);
							if v148 {
								v161 = splat(if v148 { u32::MAX } else { 0 });
								break 'b18;
							} else {
								v157 = (((v136.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
								v159 = bsl_r(v127, splat(if ((v157 != 0u32)) { u32::MAX } else { 0 }), splat(if v148 { u32::MAX } else { 0 }));
								v161 = v159;
								break 'b18;
							}
						}
						v162 = v161;
						v163 = and_r(v127, v162);
						v164 = orr_r(v126, v163);
						v165 = bic_r(v127, v164);
						v166 = any(&v165);
						if v166 {
							v169 = (((v136.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v171 = (((v136.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
							(v174, v175, v176) = (v165, splat(0u32 as u32), splat(v40 as u32));
							'l24: loop {
								v177 = any(&v174);
								if v177 {
									v180 = clt_r(v175, splat(v142 as u32));
									v181 = and_r(v174, v180);
									v182 = any(&v181);
									if v182 {
										'b41: {
											v185 = mul_r(splat(8u32 as u32), v175);
											v188 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v185, splat(5u32 as u32))));
											v190 = add64(splat64(v136 as u64), cat_w(v188, R([vdupq_n_u32(0); 1])));
											v191 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v181, v188), 1);
											v194 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v185, splat(2u32 as u32))));
											v197 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v181, v194), 1);
											v198 = cne_r(v197, splat(0u32 as u32));
											v199 = (v169 == 1u32);
											if v199 {
												v203 = bsl_r(v181, ceq_r(v191, splat(1u32 as u32)), splat(if v199 { u32::MAX } else { 0 }));
												v206 = v203;
												break 'b41;
											} else {
												v206 = splat(if v199 { u32::MAX } else { 0 });
												break 'b41;
											}
										}
										'b51: {
											v207 = v206;
											v208 = and_r(v181, v207);
											v211 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v185, splat(4u32 as u32))));
											v214 = ld_u32(base_on(&v208, 0u64.wrapping_add((v136 as u64))), ix_on(v208, v211), 1);
											v217 = and_r(v206, ceq_r(v214, splat(v171 as u32)));
											v218 = and_r(v181, v217);
											v219 = bic_r(v181, v217);
											v220 = any(&v218);
											if v220 {
												v222 = v198;
												v223 = and_r(v218, v222);
												v224 = bic_r(v218, v222);
												v226 = bsl_r(v224, splat(5u32 as u32), bsl_r(v223, splat(2u32 as u32), v176));
												{ let i = words1(v188); stj_u32(v218, v226, |j| ((0u64.wrapping_add((v136 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v230 = v226;
												break 'b51;
											} else {
												v230 = v176;
												break 'b51;
											}
										}
										'b62: {
											v231 = any(&v219);
											if v231 {
												'b65: {
													v233 = (v169 == 2u32);
													if v233 {
														v240 = bsl_r(v219, ceq_r(v191, splat(3u32 as u32)), splat(if v233 { u32::MAX } else { 0 }));
														v243 = v240;
														break 'b65;
													} else {
														v243 = splat(if v233 { u32::MAX } else { 0 });
														break 'b65;
													}
												}
												v245 = and_r(v243, v198);
												v246 = and_r(v219, v245);
												v247 = any(&v246);
												if v247 {
													{ let i = words1(v188); stj_u32(v246, splat(6u32 as u32), |j| ((0u64.wrapping_add((v136 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b62;
												} else {
													break 'b62;
												}
											} else {
												break 'b62;
											}
										}
										v236 = bic_r(v181, v164);
										v237 = any(&v236);
										if v237 {
											v253 = bsl_r(v236, add_r(v175, splat(1u32 as u32)), v175);
											(v174, v175, v176) = (v236, v253, v230);
											continue 'l24;
										} else {
											(v151, v152) = (v165, v164);
											break 'b17;
										}
									} else {
										(v151, v152) = (v165, v164);
										break 'b17;
									}
								} else {
									(v151, v152) = (v165, v164);
									break 'b17;
								}
							}
						} else {
							(v151, v152) = (v165, v164);
							break 'b17;
						}
					} else {
						(v151, v152) = (v127, v126);
						break 'b17;
					}
				}
				v153 = any(&v151);
				if v153 {
					(v258, v259, v260, v261) = (v151, splat(0u32 as u32), splat(v40 as u32), splat64(0u64 as u64));
					'l23: loop {
						'b31: {
							v262 = any(&v258);
							if v262 {
								v269 = clt_r(v259, splat(8u32 as u32));
								v270 = and_r(v258, v269);
								v271 = any(&v270);
								if v271 {
									(v276, v277, v278) = (v270, splat(0u32 as u32), splat(0u32 as u32));
									'l34: loop {
										'b44: {
											v279 = any(&v276);
											if v279 {
												v291 = clt_r(v277, splat(v142 as u32));
												v292 = and_r(v276, v291);
												v293 = any(&v292);
												if v293 {
													v296 = i5432588f837b9258(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v292, splat64(v133 as u64), splat64(v136 as u64), v277, v138, v140);
													v298 = ceq_r(v296, v259);
													v299 = and_r(v292, v298);
													v301 = bsl_r(v299, add_r(v278, splat(1u32 as u32)), v278);
													v302 = bic_r(v292, v152);
													v303 = any(&v302);
													if v303 {
														v307 = bsl_r(v302, add_r(v277, splat(1u32 as u32)), v277);
														(v276, v277, v278) = (v302, v307, v301);
														continue 'l34;
													} else {
														v281 = v301;
														break 'b44;
													}
												} else {
													v281 = v278;
													break 'b44;
												}
											} else {
												v281 = v278;
												break 'b44;
											}
										}
										'b53: {
											v282 = bic_r(v270, v152);
											v284 = ceq_r(v281, splat(0u32 as u32));
											v285 = and_r(v282, v284);
											v286 = bic_r(v282, v285);
											v287 = bic_r(v286, v152);
											v288 = any(&v287);
											if v288 {
												v310 = add_r(splat(2u32 as u32), v259);
												v314 = ld_u32((0u64.wrapping_add((v78 as u64))) as *const u8, ix_on(v287, v310), 4);
												v315 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v287, v64, v314);
												v316 = (words1(v281)[first(&v287)] as u32);
												v317 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v287, v315, v316);
												v319 = ceq_r(v317, splat(4294967295u32 as u32));
												v320 = and_r(v287, v319);
												v321 = bic_r(v287, v319);
												v323 = bsl_r(v321, v317, bsl_r(v320, splat(268435455u32 as u32), v260));
												(v330, v331, v332, v333) = (v287, splat(0u32 as u32), v323, v261);
												'l52: loop {
													v334 = any(&v330);
													if v334 {
														v337 = clt_r(v331, splat(v142 as u32));
														v338 = and_r(v330, v337);
														v339 = any(&v338);
														if v339 {
															'b72: {
																v342 = i5432588f837b9258(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v338, splat64(v133 as u64), splat64(v136 as u64), v331, v138, v140);
																v344 = cne_r(v342, v259);
																v345 = and_r(v338, v344);
																v346 = bic_r(v338, v345);
																v347 = bic_r(v346, v152);
																v348 = any(&v347);
																if v348 {
																	v354 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v331), splat(3u32 as u32))));
																	{ let i = words1(v354); stj_u32(v347, v332, |j| ((0u64.wrapping_add((v136 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v359 = cne_r(v332, splat(268435455u32 as u32));
																	v360 = and_r(v347, v359);
																	v362 = bsl_r(v360, add_r(v332, splat(1u32 as u32)), v332);
																	v364 = bsl_w(v360, add64(v333, splat64(1u64 as u64)), v333);
																	(v367, v368) = (v362, v364);
																	break 'b72;
																} else {
																	(v367, v368) = (v332, v333);
																	break 'b72;
																}
															}
															v369 = bic_r(v338, v152);
															v370 = any(&v369);
															if v370 {
																v373 = bsl_r(v369, add_r(v331, splat(1u32 as u32)), v331);
																(v330, v331, v332, v333) = (v369, v373, v367, v368);
																continue 'l52;
															} else {
																(v326, v327) = (v323, v368);
																break 'b53;
															}
														} else {
															(v326, v327) = (v323, v333);
															break 'b53;
														}
													} else {
														(v326, v327) = (v323, v333);
														break 'b53;
													}
												}
											} else {
												(v326, v327) = (v260, v261);
												break 'b53;
											}
										}
										v328 = any(&v282);
										if v328 {
											v377 = bsl_r(v282, add_r(v259, splat(1u32 as u32)), v259);
											(v258, v259, v260, v261) = (v282, v377, v326, v327);
											continue 'l23;
										} else {
											v264 = v327;
											break 'b31;
										}
									}
								} else {
									v264 = v261;
									break 'b31;
								}
							} else {
								v264 = v261;
								break 'b31;
							}
						}
						v265 = bic_r(v151, v152);
						v266 = any(&v265);
						if v266 {
							v380 = v136.wrapping_add(344u64);
							v381 = (((v380 as u64)) as *const u64).read_unaligned();
							(((v380 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v381 as u64), v264))[last(&v265)] as u64));
							return ;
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

/// `replace_rows_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8f75fad37fc7e0a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_sample`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9148b63b22722f1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v2: R<1>;
	let mut v27: i64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v38: i64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: u32;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v106: u32;
	let mut v107: u32;
	let mut v108: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v113: u32;
	let mut v222: u32;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: u64;
	let mut v88: u64;
	let mut v89: u32;
	let mut v90: u64;
	let mut v91: u32;
	let mut v97: u32;
	let mut v99: u32;
	let mut v120: u32;
	let mut v123: i64;
	let mut v127: i64;
	let mut v128: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v138: i64;
	let mut v140: u64;
	let mut v144: u64;
	let mut v146: u64;
	let mut v150: i64;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v191: u32;
	let mut v192: u32;
	let mut v193: R<1>;
	let mut v196: u64;
	let mut v197: u64;
	let mut v200: u64;
	let mut v204: u64;
	let mut v205: R<2>;
	let mut v209: u32;
	let mut v212: u32;
	let mut v217: u32;
	'b4: {
		v2 = k;
		v27 = 0i64;
		v28 = a0.wrapping_add(240u64);
		v29 = (((v28 as u64)) as *const u64).read_unaligned();
		v30 = fla(cx.fp as u64 + 12544, 88);
		v31 = (cx.fp as u64 + 15360);
		if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v29, a4);
		v33 = (cx.fp as u64 + 29696);
		{ let f = [(v33 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v31 as u64) as *mut u8, 88); }
		cpy(at((cx.fp as u64 + 12544), iota(0), 88), [(v31 as u64); 8], &v2, 88);
		{ let i = words1(iota(0)); stj_u64(v2, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 12544)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v37 = fla(cx.fp as u64 + 12552, 88);
		v38 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words1(iota(0)); stj_u64(v2, splat64(v38 as u64), |j| (((cx.fp as u64 + 12552)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v40 = fla(cx.fp as u64 + 12560, 88);
		v41 = ld_u64(((cx.fp as u64 + 12552)) as *const u8, iota(0), 88);
		{ let i = words1(iota(0)); stj_u64(v2, v41, |j| (((cx.fp as u64 + 12560)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v43 = add64(v30, splat64(40u64 as u64));
		v44 = (cx.fp as u64 + 26112);
		(((v44 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v47 = (cx.fp as u64 + 26120);
		(((v47 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v49 = (cx.fp as u64 + 26624);
		{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v49 as u64) as *mut u8, 16); }
		v51 = (cx.fp as u64 + 18176);
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v51 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12544).wrapping_add(40u64), iota(0), 88), [(v51 as u64); 8], &v2, 16);
		v54 = add64(v30, splat64(56u64 as u64));
		(((v44 as u64)) as *mut u64).write_unaligned(0u64);
		(((v47 as u64)) as *mut i64).write_unaligned(v38);
		{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v49 as u64) as *mut u8, 16); }
		v58 = (cx.fp as u64 + 18688);
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v58 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12544).wrapping_add(56u64), iota(0), 88), [(v58 as u64); 8], &v2, 16);
		v61 = fla(cx.fp as u64 + 12616, 88);
		{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64 + 12616)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v63 = fla(cx.fp as u64 + 12624, 88);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 12624)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v65 = fla(cx.fp as u64 + 12628, 88);
		v66 = iabbf93630aa422a3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a3);
		{ let i = words1(iota(0)); stj_u32(v2, v66, |j| (((cx.fp as u64 + 12628)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		if ((0u32 < a3)) {
			(v70, v71, v72, v73) = (0u32, splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64));
			'l3: loop {
				'b9: {
					v74 = v70.checked_div(128u32).unwrap_or(0);
					v75 = any(&v2);
					if v75 {
						'b10: {
							v106 = v74.wrapping_mul(128u32);
							v107 = v70.wrapping_add(256u32);
							v108 = (v107 < a3);
							if v108 {
								v113 = v107;
								break 'b10;
							} else {
								v113 = a3;
								break 'b10;
							}
						}
						if ((v106 < v113)) {
							(v82, v83, v84, v85) = (v74, v71, v72, v73);
							'l17: loop {
								'b22: {
									v86 = (cx.fp as u64 + 26112);
									{ let f = [(v28 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v86 as u64) as *mut u8, 104); }
									v88 = (cx.fp as u64 + 26148);
									v89 = (((v88 as u64)) as *const u32).read_unaligned();
									v90 = (cx.fp as u64 + 26200);
									v91 = (((v90 as u64)) as *const u32).read_unaligned();
									v97 = v89.wrapping_add(a1.wrapping_mul(v91).wrapping_add(v82).wrapping_mul(6u32).wrapping_add(a2).wrapping_mul(64u32));
									v99 = a3.wrapping_sub(v82.wrapping_mul(128u32));
									if ((128u32 < v99)) {
										v120 = 128u32;
										break 'b22;
									} else {
										v120 = v99;
										break 'b22;
									}
								}
								v123 = (((v29.wrapping_add(((v97 as u64))) as u64)) as *const i64).read_unaligned();
								v127 = (((v29.wrapping_add(((v97.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
								v128 = (cx.fp as u64 + 20736);
								v132 = (((v29.wrapping_add(((v97.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v128 as u64)) as *mut u64).write_unaligned(v132);
								v134 = (cx.fp as u64 + 20744);
								v138 = (((v29.wrapping_add(((v97.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v134 as u64)) as *mut i64).write_unaligned(v138);
								v140 = (cx.fp as u64 + 21248);
								v144 = (((v29.wrapping_add(((v97.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v140 as u64)) as *mut u64).write_unaligned(v144);
								v146 = (cx.fp as u64 + 21256);
								v150 = (((v29.wrapping_add(((v97.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v146 as u64)) as *mut i64).write_unaligned(v150);
								v152 = ld_u64(((cx.fp as u64 + 12544)) as *const u8, iota(0), 88);
								v154 = lt64s(splat64(v123 as u64), v152);
								v155 = and_r(v2, v154);
								v156 = bic_r(v2, v154);
								v157 = bsl_w(v155, splat64(v123 as u64), v83);
								v158 = ld_u64(((cx.fp as u64 + 12544)) as *const u8, iota(0), 88);
								v159 = bsl_w(v156, v158, v157);
								{ let i = words1(iota(0)); stj_u64(v2, v159, |j| (((cx.fp as u64 + 12544)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
								v161 = ld_u64(((cx.fp as u64 + 12552)) as *const u8, iota(0), 88);
								v163 = lt64s(v161, splat64(v127 as u64));
								v164 = and_r(v2, v163);
								v165 = bic_r(v2, v163);
								v166 = bsl_w(v164, splat64(v127 as u64), v84);
								v167 = ld_u64(((cx.fp as u64 + 12552)) as *const u8, iota(0), 88);
								v168 = bsl_w(v165, v167, v166);
								{ let i = words1(iota(0)); stj_u64(v2, v168, |j| (((cx.fp as u64 + 12552)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
								v170 = ld_u64(((cx.fp as u64 + 12560)) as *const u8, iota(0), 88);
								v172 = lt64s(v170, splat64(v123 as u64));
								v173 = and_r(v2, v172);
								v174 = bic_r(v2, v172);
								v175 = bsl_w(v173, splat64(v123 as u64), v85);
								v176 = ld_u64(((cx.fp as u64 + 12560)) as *const u8, iota(0), 88);
								v177 = bsl_w(v174, v176, v175);
								{ let i = words1(iota(0)); stj_u64(v2, v177, |j| (((cx.fp as u64 + 12560)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
								v179 = fla(cx.fp as u64 + 21760, 16);
								i11f0a35fbba01111(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v43, splat64(v128 as u64));
								v181 = fla(cx.fp as u64 + 27648, 16);
								cpyb((cx.fp as u64 + 21760), (cx.fp as u64 + 27648), &v2, 16);
								cpy(at((cx.fp as u64 + 12544).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64 + 21760), iota(0), 16), &v2, 16);
								v184 = fla(cx.fp as u64 + 22272, 16);
								ia787b3a12c616551(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v54, splat64(v140 as u64));
								cpyb((cx.fp as u64 + 22272), (cx.fp as u64 + 27648), &v2, 16);
								cpy(at((cx.fp as u64 + 12544).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64 + 22272), iota(0), 16), &v2, 16);
								v191 = (((v29.wrapping_add(((v97.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
								v192 = (v191 & 65535u32);
								v193 = ld_u32(((cx.fp as u64 + 12624)) as *const u8, iota(0), 88);
								{ let i = words1(iota(0)); stj_u32(v2, add_r(v193, splat(v192 as u32)), |j| (((cx.fp as u64 + 12624)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
								v196 = (v120 as u64);
								v197 = (v127 as u64);
								v200 = (v197.wrapping_sub(((v123 as u64))).leading_zeros() as u64);
								v204 = v196.wrapping_mul(((64u32.wrapping_sub(((v200 as u32))) as u64)));
								v205 = ld_u64(((cx.fp as u64 + 12616)) as *const u8, iota(0), 88);
								{ let i = words1(iota(0)); stj_u64(v2, add64(v205, splat64(v204 as u64)), |j| (((cx.fp as u64 + 12616)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
								if v75 {
									v209 = v82.wrapping_add(1u32);
									if v75 {
										'b29: {
											v212 = v209.wrapping_mul(128u32);
											if v108 {
												v217 = v107;
												break 'b29;
											} else {
												v217 = a3;
												break 'b29;
											}
										}
										if ((v212 < v217)) {
											(v82, v83, v84, v85) = (v209, v159, v168, v177);
											continue 'l17;
										} else {
											(v102, v103, v104) = (v159, v168, v177);
											break 'b9;
										}
									} else {
										(v102, v103, v104) = (v159, v168, v177);
										break 'b9;
									}
								} else {
									(v102, v103, v104) = (v159, v168, v177);
									break 'b9;
								}
							}
						} else {
							(v102, v103, v104) = (v71, v72, v73);
							break 'b9;
						}
					} else {
						(v102, v103, v104) = (v71, v72, v73);
						break 'b9;
					}
				}
				if v75 {
					v222 = v70.wrapping_add(2048u32);
					if v75 {
						if ((v222 < a3)) {
							(v70, v71, v72, v73) = (v222, v102, v103, v104);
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
	v77 = fla(cx.fp as u64 + 23040, 88);
	cpyb((cx.fp as u64 + 23040), (cx.fp as u64 + 12544), &v2, 88);
	return ;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib96483711f0ed9b8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: i64;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: u32;
	let mut v43: R<2>;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v61: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: u64;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v62: R<1>;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: u64;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v114: R<2>;
	let mut v118: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	'b5: {
		v0 = k;
		v12 = 0i64;
		v13 = (l64(a0)[first(&v0)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			v19 = add64(a0, splat64(184u64 as u64));
			v20 = lda_u32(v19, v0);
			v22 = ceq_r(v20, splat(4294967295u32 as u32));
			v23 = and_r(v0, v22);
			v24 = bic_r(v0, v23);
			v25 = any(&v24);
			if v25 {
				'b8: {
					v31 = fla(cx.fp as u64 + 7936, 352);
					v32 = lda_u32(v19, v24);
					v33 = fla(cx.fp as u64 + 19200, 352);
					v34 = (l64(a0)[first(&v24)] as u64);
					v36 = eq64(a0, splat64(v34 as u64));
					v37 = bic_r(v24, v36);
					v38 = any(&v37);
					if v38 {
						v41 = (words1(v32)[first(&v24)] as u32);
						ic31d75274601bc59(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v24, a0, v41, 0u32, a1, 1u32, a2);
						v43 = fla(cx.fp as u64 + 60928, 352);
						cpyb((cx.fp as u64 + 19200), (cx.fp as u64 + 60928), &v24, 352);
						break 'b8;
					} else {
						v46 = (words1(v32)[first(&v24)] as u32);
						if986ce9ee5d585f6(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v24, v34, v46, 0u32, a1, 1u32, a2);
						v48 = fla(cx.fp as u64 + 60928, 352);
						cpyb((cx.fp as u64 + 19200), (cx.fp as u64 + 60928), &v24, 352);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64 + 7936), (cx.fp as u64 + 19200), &v24, 352);
				v52 = ica8681224a3ae36d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v24, v31);
				(v54, v55, v56, v57, v58) = (v24, v52, splat64(v12 as u64), splat64(v12 as u64), splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v59 = any(&v54);
						if v59 {
							v65 = cne_r(v55, splat(4294967295u32 as u32));
							v66 = and_r(v54, v65);
							v67 = any(&v66);
							if v67 {
								'b17: {
									v70 = lda_u32(v19, v66);
									v71 = i95bdbb76c05aadb0(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v66, a0, v70, v55);
									v72 = fla(cx.fp as u64 + 37632, 80);
									v73 = (l64(a0)[first(&v66)] as u64);
									v75 = eq64(a0, splat64(v73 as u64));
									v76 = bic_r(v66, v75);
									v77 = any(&v76);
									if v77 {
										ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v66, a0, v71);
										v81 = fla(cx.fp as u64 + 49664, 80);
										cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 49664), &v66, 80);
										break 'b17;
									} else {
										ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v66, v73, v71);
										v85 = fla(cx.fp as u64 + 49664, 80);
										cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 49664), &v66, 80);
										break 'b17;
									}
								}
								'b22: {
									v88 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v66, v72, v55, splat(2u32 as u32));
									v89 = bsl_w(v66, v88, v56);
									v90 = eq64(v89, a3);
									v91 = v90;
									v92 = and_r(v66, v91);
									v93 = any(&v92);
									if v93 {
										'b23: {
											v95 = lda_u32(v19, v92);
											v96 = i95bdbb76c05aadb0(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v92, a0, v95, v55);
											v97 = (l64(a0)[first(&v92)] as u64);
											v99 = eq64(a0, splat64(v97 as u64));
											v100 = bic_r(v92, v99);
											v101 = any(&v100);
											if v101 {
												ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v92, a0, v96);
												v114 = fla(cx.fp as u64 + 49664, 80);
												cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 49664), &v92, 80);
												break 'b23;
											} else {
												ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v92, v97, v96);
												v118 = fla(cx.fp as u64 + 49664, 80);
												cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 49664), &v92, 80);
												break 'b23;
											}
										}
										v121 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v92, v72, v55, splat(3u32 as u32));
										v122 = bsl_w(v92, v121, v57);
										v124 = bsl_r(v92, eq64(v122, a4), v90);
										(v104, v105) = (v124, v122);
										break 'b22;
									} else {
										(v104, v105) = (v90, v57);
										break 'b22;
									}
								}
								v106 = v104;
								v107 = and_r(v66, v106);
								v109 = bsl_r(v107, add_r(v58, splat(1u32 as u32)), v58);
								v110 = bic_r(v66, v23);
								v111 = any(&v110);
								if v111 {
									v126 = ica8681224a3ae36d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v110, v31);
									v127 = bsl_r(v110, v126, v55);
									(v54, v55, v56, v57, v58) = (v110, v127, v89, v105, v109);
									continue 'l9;
								} else {
									v61 = v109;
									break 'b14;
								}
							} else {
								v61 = v58;
								break 'b14;
							}
						} else {
							v61 = v58;
							break 'b14;
						}
					}
					v62 = bsl_r(v24, v61, splat(0u32 as u32));
					v29 = v62;
					break 'b5;
				}
			} else {
				v29 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v27 = i5e85bb05e6247a1c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v13, a1, a2, a3, a4);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib98a20b211bd23a6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v20: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v42: bool;
	let mut v48: R<2>;
	v0 = k;
	v10 = (l64(a0)[first(&v0)] as u64);
	v12 = eq64(a0, splat64(v10 as u64));
	v13 = bic_r(v0, v12);
	v14 = any(&v13);
	if v14 {
		'b5: {
			v20 = lda_u64(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v0);
			v24 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 1]))), v0);
			v27 = cne_r(v24, splat(0u32 as u32));
			v28 = and_r(v0, v27);
			v29 = bic_r(v0, v27);
			v30 = any(&v28);
			if v30 {
				sta_u64(add64(a0, add64(v20, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v28, a3);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v42 = any(&v29);
		if v42 {
			v48 = add64(a0, add64(v20, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]))));
			sta_u32(v48, v29, (lo::<1, 2>(a3)));
			return ;
		} else {
			return ;
		}
	} else {
		id012129b556a3d4e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, a3);
		return ;
	}
}

/// `chains_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba027129ffd3bca7(cx: Cx) {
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
	i27eca5b31949a3bb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `own_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba231a9a69b60b31(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: i64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	'b5: {
		v0 = k;
		v9 = 0i64;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v19 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v0), R([vdupq_n_u32(0); 1]));
				v20 = v19;
				v21 = and_r(v0, v20);
				v22 = bic_r(v0, v20);
				v23 = any(&v21);
				if v23 {
					v29 = add64(a0, splat64(32u64 as u64));
					v31 = lda_u64(add64(a0, splat64(8u64 as u64)), v21);
					v33 = lda_u32(add64(a0, splat64(20u64 as u64)), v21);
					v38 = lda_u32(add64(v31, cat_w(add_r(v33, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v21);
					v39 = i61766b7124bdb77b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v21, v29, v38, a2);
					v42 = v39;
					break 'b6;
				} else {
					v42 = splat64(v9 as u64);
					break 'b6;
				}
			}
			v43 = any(&v22);
			if v43 {
				v45 = lda_u64(a0, v22);
				v47 = lda_u32(add64(a0, splat64(16u64 as u64)), v22);
				v49 = i2f2354d52fb1eacb(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v22, v45, add_r(v47, splat(40u32 as u32)), a1, a2);
				v51 = bsl_w(v22, v49, v42);
				v27 = v51;
				break 'b5;
			} else {
				v27 = v42;
				break 'b5;
			}
		} else {
			v25 = i1c6103033d184821(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1, a2);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `enc_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba4eca1e6333f56a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	v0 = k;
	v10 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
	v21 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), add_r(splat(v14.wrapping_add(a1).wrapping_mul(v16) as u32), a2)));
	v24 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v21), 1);
	return bsl_r(v0, { let w0 = words1(v24); let w1 = words1(splat(v16 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
}

/// `ix_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba4ed4c6b08cccba(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: u64;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v100: bool;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v143: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v117: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: u64;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v139: R<1>;
	'b5: {
		v0 = k;
		v19 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(256u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a0.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0 as u64)) as *const u64).read_unaligned();
		v32 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v35 = bsl_r(v0, { let w0 = words1(a1); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v36 = bsl_r(v0, { let w0 = words1(a2); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v38 = cne_r(v35, v36);
		v39 = and_r(v0, v38);
		v40 = clt_r(v35, v36);
		v41 = bic_r(v0, v39);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v45 = cge_r(v35, splat(v21 as u32));
				v46 = and_r(v41, v45);
				v47 = any(&v46);
				if v47 {
					v53 = ic13463d04c5ad273(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, v23, sub_r(v35, splat(v21 as u32)));
					v54 = a0.wrapping_add(40u64);
					v56 = i1c6103033d184821(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, v54, bsl_r(v46, { let w0 = words1(a1); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v53);
					v58 = i1c6103033d184821(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, v54, bsl_r(v46, { let w0 = words1(a2); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v53);
					v60 = ne64(v56, v58);
					v61 = bic_r(v46, v60);
					v63 = and_r(lt64s(v56, v58), splat(1));
					v68 = bsl_r(v46, cne_r(bsl_r(v61, and_r(clt_r(a1, a2), splat(1)), v63), R([vdupq_n_u32(0); 1])), v40);
					v69 = orr_r(v39, v46);
					(v72, v73) = (v69, v68);
					break 'b6;
				} else {
					(v72, v73) = (v39, v40);
					break 'b6;
				}
			}
			v74 = bic_r(v41, v72);
			v75 = any(&v74);
			if v75 {
				'b12: {
					v78 = cge_r(v35, splat(v25 as u32));
					v79 = and_r(v74, v78);
					v80 = any(&v79);
					if v80 {
						v84 = add_r(splat(v27 as u32), mul_r(v35, splat(120u32 as u32)));
						v85 = add_r(v84, splat(0u32 as u32));
						v88 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v79, v85), 1);
						(v96, v97, v98, v99) = (v79, splat(0u32 as u32), v73, v72);
						'l11: loop {
							'b19: {
								v100 = any(&v96);
								if v100 {
									v110 = clt_r(v97, v88);
									v111 = and_r(v96, v110);
									v112 = any(&v111);
									if v112 {
										v117 = add64(add64(splat64(v29 as u64), cat_w(v84, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
										v121 = lda_u16(add64(v117, cat_w(mul_r(splat(2u32 as u32), v97), R([vdupq_n_u32(0); 1]))), v111);
										v122 = v121;
										v123 = a0.wrapping_add(40u64);
										v125 = i1c6103033d184821(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v111, v123, bsl_r(v111, { let w0 = words1(a1); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v122);
										v127 = i1c6103033d184821(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v111, v123, bsl_r(v111, { let w0 = words1(a2); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v122);
										v129 = ne64(v125, v127);
										v130 = and_r(v111, v129);
										v132 = bsl_r(v130, lt64s(v125, v127), v98);
										v133 = orr_r(v99, v130);
										v134 = bic_r(v111, v133);
										v135 = any(&v134);
										if v135 {
											v139 = bsl_r(v134, add_r(v97, splat(1u32 as u32)), v97);
											(v96, v97, v98, v99) = (v134, v139, v132, v133);
											continue 'l11;
										} else {
											(v102, v103) = (v133, v132);
											break 'b19;
										}
									} else {
										(v102, v103) = (v99, v98);
										break 'b19;
									}
								} else {
									(v102, v103) = (v99, v98);
									break 'b19;
								}
							}
							v104 = bic_r(v79, v102);
							v106 = bsl_r(v104, clt_r(a1, a2), v103);
							v107 = orr_r(v102, v104);
							(v91, v92) = (v107, v106);
							break 'b12;
						}
					} else {
						(v91, v92) = (v72, v73);
						break 'b12;
					}
				}
				v93 = bic_r(v74, v91);
				v94 = any(&v93);
				if v94 {
					v143 = add_r(splat(v32 as u32), mul_r(splat(8u32 as u32), a1));
					v146 = ld_u64((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v93, v143), 1);
					v148 = and_r((lo::<1, 2>(v146)), splat(v34 as u32));
					v150 = add_r(splat(v32 as u32), mul_r(splat(8u32 as u32), a2));
					v153 = ld_u64((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v93, v150), 1);
					v155 = and_r((lo::<1, 2>(v153)), splat(v34 as u32));
					v157 = cne_r(v148, v155);
					v158 = and_r(v93, v157);
					v160 = bsl_r(v158, clt_r(v148, v155), v92);
					v161 = orr_r(v91, v158);
					v162 = bic_r(v93, v161);
					v164 = bsl_r(v162, clt_r(a1, a2), v160);
					v50 = v164;
					break 'b5;
				} else {
					v50 = v92;
					break 'b5;
				}
			} else {
				v50 = v73;
				break 'b5;
			}
		} else {
			v50 = v40;
			break 'b5;
		}
	}
	return v50;
}

/// `order_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba521c32c32637e0(cx: Cx) {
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
	iab4f338e4fb5c50d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `anti_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba71cb574a78f450(cx: Cx) {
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
	i50715c8d8458b692(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `change_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba932d012c5f4a31(cx: Cx) {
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
	ia3dea5640f89ee58(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibacb633c28e27df1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64, a5: u64) -> u32 {
	let mut v8: R<1>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: u64;
	let mut v71: u64;
	let mut v75: u64;
	let mut v76: u32;
	let mut v83: u64;
	let mut v86: u64;
	let mut v88: u32;
	let mut v91: u64;
	let mut v93: u32;
	let mut v96: u64;
	let mut v98: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v109: u32;
	'b3: {
		v8 = k;
		v26 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v27 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v26);
		v28 = (((a2 as u64)) as *const u64).read_unaligned();
		v30 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, ((v28 as u32)));
		v32 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v33 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v32);
		v35 = (((v30.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v36 = (v35 as u32);
		v39 = 400u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_add(1u32)));
		v43 = v27.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v36)) as u64)));
		v44 = (((v43 as u64)) as *const u32).read_unaligned();
		v46 = v39.wrapping_add(32u32.wrapping_mul(v44));
		v47 = 2u32.wrapping_mul(a3);
		v53 = (((v27.wrapping_add(((v46.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		(((a5 as u64)) as *mut u32).write_unaligned(v53);
		v55 = (((a5 as u64)) as *const u32).read_unaligned();
		v56 = (cx.fp as u64 + 7936);
		v58 = splat(if ((v30 == v30)) { u32::MAX } else { 0 });
		v59 = bic_r(v8, v58);
		v61 = splat(if ((v33 == v33)) { u32::MAX } else { 0 });
		v62 = bic_r(v8, v61);
		v63 = orr_r(v59, v62);
		v64 = any(&v63);
		if v64 {
			ide1a2d9d3fc18b16(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v30, v33, v55);
			v67 = (cx.fp as u64 + 25600);
			{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v56 as u64) as *mut u8, 168); }
			break 'b3;
		} else {
			ide1a2d9d3fc18b16(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v30, v33, v55);
			v71 = (cx.fp as u64 + 25600);
			{ let f = [(v71 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v56 as u64) as *mut u8, 168); }
			break 'b3;
		}
	}
	{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (a4 as u64) as *mut u8, 168); }
	v75 = a4.wrapping_add(168u64);
	v76 = (((a5 as u64)) as *const u32).read_unaligned();
	v83 = (((v30.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v76).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
	(((v75 as u64)) as *mut i64).write_unaligned(((v83 as i64)));
	v86 = a4.wrapping_add(176u64);
	v88 = (((v27.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
	(((v86 as u64)) as *mut i64).write_unaligned(((v88 as i64)));
	v91 = a4.wrapping_add(184u64);
	v93 = (((v27.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	(((v91 as u64)) as *mut i64).write_unaligned(((v93 as i64)));
	v96 = a4.wrapping_add(192u64);
	v98 = (((v27.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	(((v96 as u64)) as *mut i64).write_unaligned(((v98 as i64)));
	v101 = (((v43 as u64)) as *const u32).read_unaligned();
	v103 = v39.wrapping_add(32u32.wrapping_mul(v101));
	v109 = (((v27.wrapping_add(((v103.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
	return v109;
}

/// `wv_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibafaaae5abfab76a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v39: bool;
	let mut v42: bool;
	let mut v25: u32;
	let mut v26: u32;
	let mut v37: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: bool;
	let mut v46: u32;
	let mut v49: bool;
	let mut v52: bool;
	let mut v55: bool;
	'b3: {
		v2 = k;
		v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(((v17.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = v17.wrapping_add(48u32);
		v23 = (0u32 < a2);
		if v23 {
			v39 = (0u32 < v21);
			v42 = v39;
			break 'b3;
		} else {
			v42 = v23;
			break 'b3;
		}
	}
	'b7: {
		if v42 {
			(v25, v26) = (v22, 0u32);
			'l6: loop {
				v30 = (((a0.wrapping_add(((v25.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v34 = v25.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v30))));
				v35 = any(&v2);
				if v35 {
					v46 = v26.wrapping_add(1u32);
					if v35 {
						'b14: {
							v49 = (v46 < a2);
							if v49 {
								v52 = (v46 < v21);
								v55 = v52;
								break 'b14;
							} else {
								v55 = v49;
								break 'b14;
							}
						}
						if v55 {
							(v25, v26) = (v34, v46);
							continue 'l6;
						} else {
							v37 = v34;
							break 'b7;
						}
					} else {
						v37 = v34;
						break 'b7;
					}
				} else {
					v37 = v34;
					break 'b7;
				}
			}
		} else {
			v37 = v22;
			break 'b7;
		}
	}
	return v37;
}

/// `state_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb1daf915411af83(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v16: R<1>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<1>;
	'b3: {
		v0 = k;
		if ((a1 == 4294967295u32)) {
			v16 = splat(0u32 as u32);
			break 'b3;
		} else {
			v9 = fla(cx.fp as u64 + 5888, 80);
			i31b8a7f02a5596ea(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, a0, a1);
			v11 = fla(cx.fp as u64 + 17920, 80);
			cpyb((cx.fp as u64 + 5888), (cx.fp as u64 + 17920), &v0, 80);
			v14 = ld_u32(((cx.fp as u64 + 5888).wrapping_add(48u64)) as *const u8, iota(0), 80);
			v16 = v14;
			break 'b3;
		}
	}
	return v16;
}

/// `probe_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb26e763e2f50d56(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v23: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: u64;
	let mut v66: u32;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v38: R<1>;
	let mut v77: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: u64;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v117: R<1>;
	let mut v120: R<2>;
	let mut v121: u32;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v132: R<2>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v153: u32;
	let mut v149: R<2>;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v169: R<1>;
	let mut v143: R<2>;
	let mut v144: u32;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v159: u32;
	let mut v162: u32;
	v8 = k;
	v12 = 0u32;
	v13 = R([vdupq_n_u32(0); 1]);
	v23 = false;
	v24 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
	v25 = add64(v24, splat64(432u64 as u64));
	v27 = lda_u32(add64(v25, splat64(24u64 as u64)), v8);
	(v29, v30, v31, v32, v33) = (v8, splat(0u32 as u32), splat(v12 as u32), v13, splat(if v23 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v34 = any(&v29);
			if v34 {
				v42 = clt_r(v30, v27);
				v43 = and_r(v29, v42);
				v44 = any(&v43);
				if v44 {
					v48 = add_r(splat(64u32 as u32), mul_r(v30, splat(16u32 as u32)));
					v52 = lda_u32(add64(v25, cat_w(add_r(v48, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v43);
					v57 = lda_u64(add64(v24, cat_w(add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v30)), R([vdupq_n_u32(0); 1]))), v43);
					v60 = lda_u32(add64(v25, cat_w(v48, R([vdupq_n_u32(0); 1]))), v43);
					v62 = cne_r(and_r(v60, splat(16u32 as u32)), splat(0u32 as u32));
					v63 = v62;
					v64 = and_r(v43, v63);
					v65 = a0.wrapping_add(300u64);
					v66 = (((base_on(&v64, (v65 as u64)) as u64)) as *const u32).read_unaligned();
					v68 = and_r(v62, ceq_r(v52, splat(v66 as u32)));
					v70 = and_r(v68, ne64(v57, splat64(0u64 as u64)));
					(v73, v74, v75, v76) = (v43, splat(0u32 as u32), v70, v31);
					'l7: loop {
						'b12: {
							v77 = any(&v73);
							if v77 {
								v91 = and_r(clt_r(v74, v52), v75);
								v92 = and_r(v73, v91);
								v93 = any(&v92);
								if v93 {
									v100 = lda_u8(add64(v25, cat_w(add_r(add_r(v48, splat(8u32 as u32)), v74), R([vdupq_n_u32(0); 1]))), v92);
									v101 = v100;
									v103 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v109 = bsl_r(v92, and_r((lo::<1, 2>(shrv64(splat64(v103 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v74), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v76);
									v111 = bsl_r(v92, ceq_r(v101, v109), v75);
									v112 = bic_r(v92, v32);
									v113 = any(&v112);
									if v113 {
										v117 = bsl_r(v112, add_r(v74, splat(1u32 as u32)), v74);
										(v73, v74, v75, v76) = (v112, v117, v111, v109);
										continue 'l7;
									} else {
										(v79, v80) = (v111, v109);
										break 'b12;
									}
								} else {
									(v79, v80) = (v75, v76);
									break 'b12;
								}
							} else {
								(v79, v80) = (v75, v76);
								break 'b12;
							}
						}
						'b19: {
							v81 = bic_r(v43, v32);
							v83 = ceq_r(v79, R([vdupq_n_u32(0); 1]));
							v84 = and_r(v81, v83);
							v85 = bic_r(v81, v84);
							v86 = bic_r(v85, v32);
							v87 = any(&v86);
							if v87 {
								'b22: {
									v120 = id2bab7702f50fc95(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v86, splat64(a0 as u64), 0u32);
									v121 = (((v65 as u64)) as *const u32).read_unaligned();
									if ((v121 > 1u32)) {
										'b27: {
											if v87 {
												v153 = (((v65 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v153)) {
													(v143, v144) = (splat64(2611923443488327891u64 as u64), 0u32);
													'l28: loop {
														v145 = id2bab7702f50fc95(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v86, splat64(a0 as u64), v144);
														v147 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v86, 0u64, 0u32, v143, v145);
														if v87 {
															v159 = v144.wrapping_add(1u32);
															if v87 {
																v162 = (((v65 as u64)) as *const u32).read_unaligned();
																if ((v159 < v162)) {
																	(v143, v144) = (v147, v159);
																	continue 'l28;
																} else {
																	v149 = v147;
																	break 'b27;
																}
															} else {
																v149 = v147;
																break 'b27;
															}
														} else {
															v149 = v147;
															break 'b27;
														}
													}
												} else {
													v149 = splat64(2611923443488327891u64 as u64);
													break 'b27;
												}
											} else {
												v149 = splat64(2611923443488327891u64 as u64);
												break 'b27;
											}
										}
										v150 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v86, 0u64, 0u32, v149, 24301u64);
										v151 = v150;
										v132 = v151;
										break 'b22;
									} else {
										v132 = v120;
										break 'b22;
									}
								}
								v133 = lo::<1, 2>(v57);
								v135 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v86, 0u64, 0u32, v132);
								v136 = iab0f1f6d5e633563(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v86, v24, v133, v135);
								v138 = ceq_r(v136, splat(0u32 as u32));
								v139 = and_r(v86, v138);
								v140 = bsl_r(v139, splat(if false { u32::MAX } else { 0 }), v33);
								v141 = orr_r(v32, v139);
								(v125, v126) = (v141, v140);
								break 'b19;
							} else {
								(v125, v126) = (v32, v33);
								break 'b19;
							}
						}
						v127 = bic_r(v43, v125);
						v128 = any(&v127);
						if v128 {
							v169 = bsl_r(v127, add_r(v30, splat(1u32 as u32)), v30);
							(v29, v30, v31, v32, v33) = (v127, v169, v80, v125, v126);
							continue 'l1;
						} else {
							(v36, v37) = (v125, v126);
							break 'b6;
						}
					}
				} else {
					(v36, v37) = (v32, v33);
					break 'b6;
				}
			} else {
				(v36, v37) = (v32, v33);
				break 'b6;
			}
		}
		v38 = bic_r(v8, v36);
		return bsl_r(v38, splat(if true { u32::MAX } else { 0 }), v37);
	}
}

/// `intern_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb431d4353733333(cx: Cx) {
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
	id20aceb27b36774e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_enc_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb87ff2a2d828b61(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 208);
		v9 = fla(cx.fp as u64 + 14080, 208);
		ic7ae3f4e95abbb5a(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v11 = fla(cx.fp as u64 + 51712, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
		v14 = fla(cx.fp as u64 + 20736, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v16);
		v18 = fla(cx.fp as u64 + 7628, 208);
		v19 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v20 = fla(cx.fp as u64 + 22784, 64);
		v22 = splat(if ((v17 == v17)) { u32::MAX } else { 0 });
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, splat64(v17 as u64), v19);
			v27 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
			break 'b3;
		} else {
			i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v17, v19);
			v31 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
	v35 = (((v15 as u64)) as *const u32).read_unaligned();
	v36 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v35);
	v37 = fla(cx.fp as u64 + 25088, 104);
	v39 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v40 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v39);
	v41 = fla(cx.fp as u64 + 32256, 64);
	cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
	v43 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
	v45 = lda_u32(add64(v43, splat64(4u64 as u64)), v2);
	v46 = fla(cx.fp as u64 + 28416, 104);
	i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, splat64(v40 as u64), v8, v45);
	v48 = fla(cx.fp as u64 + 57856, 104);
	cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
	cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v2, 104);
	cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
	v52 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
	v54 = lda_u32(add64(v52, splat64(8u64 as u64)), v2);
	v56 = cne_r(v54, splat(0u32 as u32));
	v57 = bic_r(v2, v56);
	v58 = fla(cx.fp as u64 + 25188, 104);
	v59 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
	v60 = fla(cx.fp as u64 + 25176, 104);
	v61 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
	return bsl_r(v57, mul_r(v59, v61), splat(0u32 as u32));
}

/// `wv_map_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbc405d6e7a7afd5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v31: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v52: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	'b4: {
		v1 = k;
		v17 = lda_u64(add64(a2, splat64(8u64 as u64)), v1);
		v19 = lda_u32(add64(v17, splat64(360u64 as u64)), v1);
		v21 = ceq_r(v19, splat(0u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = sub_r(v19, splat(1u32 as u32));
			v27 = i30b24723842380a0(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v23, a3, a4, a5);
			v28 = and_r(v27, v26);
			(v33, v34, v35, v36, v37) = (v23, splat(0u32 as u32), v28, splat(0u32 as u32), v22);
			'l3: loop {
				'b9: {
					v38 = any(&v33);
					if v38 {
						v46 = cle_r(v34, v26);
						v47 = and_r(v33, v46);
						v48 = any(&v47);
						if v48 {
							'b14: {
								v52 = lda_u64(add64(a2, splat64(16u64 as u64)), v47);
								v57 = lda_u32(add64(v52, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v35)), R([vdupq_n_u32(0); 1]))), v47);
								v59 = ceq_r(v57, splat(0u32 as u32));
								v60 = and_r(v47, v59);
								v61 = bsl_r(v60, splat(0u32 as u32), v36);
								v62 = orr_r(v37, v60);
								v63 = bic_r(v47, v62);
								v64 = any(&v63);
								if v64 {
									'b15: {
										v69 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a3);
										v70 = v69;
										v71 = and_r(v63, v70);
										v72 = any(&v71);
										if v72 {
											v81 = i517e720e981b0f55(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v71, a0, a1, a2, a3, v57, a4, a5);
											v82 = bsl_r(v71, v81, v69);
											v85 = v82;
											break 'b15;
										} else {
											v85 = v69;
											break 'b15;
										}
									}
									v86 = v85;
									v87 = and_r(v63, v86);
									v88 = bsl_r(v87, v57, v61);
									v89 = orr_r(v62, v87);
									v90 = bic_r(v63, v89);
									v93 = bsl_r(v90, and_r(add_r(v35, splat(1u32 as u32)), v26), v35);
									(v75, v76, v77) = (v89, v93, v88);
									break 'b14;
								} else {
									(v75, v76, v77) = (v62, v35, v61);
									break 'b14;
								}
							}
							v78 = bic_r(v47, v75);
							v79 = any(&v78);
							if v79 {
								v96 = bsl_r(v78, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35, v36, v37) = (v78, v96, v76, v77, v75);
								continue 'l3;
							} else {
								(v40, v41) = (v75, v77);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v23, v40);
				v43 = bsl_r(v42, splat(0u32 as u32), v41);
				v31 = v43;
				break 'b4;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `consolidate_seal_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbf9b2d1eb6623ff(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc46269106bd4942(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i97054d7aca7b7eed(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i0dd05c411d4843c3(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = ib0a2f7288b67bcf2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc76f91b322d8604(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<1>;
	let mut v18: u32;
	let mut v22: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v119: R<2>;
	'b4: {
		v3 = k;
		v10 = 0u32;
		v13 = R([vdupq_n_u32(0); 1]);
		v18 = (a4 as u32);
		v22 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v22 != 0u64)) as i32)) != (0i64 as i32))) {
			(v38, v39, v40, v41, v42, v43, v44, v45) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(v10 as u32), splat(v10 as u32), splat(0u32 as u32), splat(0u32 as u32), v13);
			'l3: loop {
				'b7: {
					v46 = add_r(v39, splat(8u32 as u32));
					v49 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v46), 1);
					v50 = add_r(v39, splat(144u32 as u32));
					v53 = ld_u64(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v50), 1);
					v54 = bsl_w(v38, v53, v40);
					v56 = and_r(clt_r(a2, v49), splat(1));
					v63 = cne_r(and_r(and_r(v56, and_r(ne64(v54, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v64 = and_r(v38, v63);
					v65 = bic_r(v38, v63);
					v66 = any(&v64);
					if v66 {
						v68 = add_r(v39, splat(4u32 as u32));
						v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v68), 1);
						v74 = cne_r(and_r(v71, splat(64u32 as u32)), splat(0u32 as u32));
						v75 = and_r(v64, v74);
						v76 = bic_r(v64, v74);
						v78 = bsl_r(v76, v39, bsl_r(v75, splat(v18 as u32), v41));
						v80 = add_r(v78, (lo::<1, 2>(v54)));
						v81 = add_r(v39, splat(152u32 as u32));
						v84 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v81), 1);
						v85 = add_r(v39, splat(160u32 as u32));
						v88 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v85), 1);
						v90 = and_r(ne64(v84, splat64(0u64 as u64)), splat(1));
						v94 = and_r(and_r(v90, and_r(clt_r(a2, v88), splat(1))), splat(0xff));
						v96 = add_r(v39, (lo::<1, 2>(v84)));
						v99 = cne_r(v94, splat((0i64 as i32) as u32));
						v100 = and_r(v64, v99);
						v101 = bic_r(v64, v99);
						v103 = bsl_r(v101, v80, bsl_r(v100, v96, v42));
						v104 = bsl_r(v64, v103, v39);
						(v107, v108, v109) = (v104, v78, v103);
						break 'b7;
					} else {
						(v107, v108, v109) = (v39, v41, v42);
						break 'b7;
					}
				}
				v110 = bsl_r(v65, v107, v43);
				v111 = bsl_r(v65, v49, v44);
				v112 = orr_r(v45, v65);
				v113 = bic_r(v38, v112);
				v114 = any(&v113);
				if v114 {
					(v38, v39, v40, v41, v42, v43, v44, v45) = (v113, v107, v54, v108, v109, v110, v111, v112);
					continue 'l3;
				} else {
					v117 = sub_r(a2, v111);
					v119 = i4ef9c1740cb09c15(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, add_r(v110, splat(40u32 as u32)), v117, a3);
					v36 = v119;
					break 'b4;
				}
			}
		} else {
			v31 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = sub_r(a2, splat(v31 as u32));
			v34 = ifd23a88e1de045be(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1.wrapping_add(40u32), v32, a3);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `delta_refer`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc866401c427deab(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v30: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v41: bool;
	let mut v63: u32;
	let mut v43: u32;
	let mut v46: u64;
	let mut v47: u32;
	let mut v51: u64;
	let mut v56: u32;
	let mut v59: u32;
	'b4: {
		v4 = k;
		(((a0.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(809911634u32);
		if ((0u32 < a2)) {
			(v20, v21) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v22 = 2u32.wrapping_mul(v20);
					v25 = a1.wrapping_add((((v22 as u64)).wrapping_mul(4u64)));
					v26 = (((v25 as u64)) as *const u32).read_unaligned();
					if ((v26 == 4294967295u32)) {
						v34 = v21;
						break 'b9;
					} else {
						if ((v21 >= 30u32)) {
							v34 = v21;
							break 'b9;
						} else {
							v41 = any(&v4);
							if v41 {
								v43 = 8u32.wrapping_mul(v21);
								v46 = a0.wrapping_add(((72u32.wrapping_add(v43) as u64)));
								v47 = (((v25 as u64)) as *const u32).read_unaligned();
								(((v46 as u64)) as *mut u32).write_unaligned(v47);
								v51 = a0.wrapping_add(((76u32.wrapping_add(v43) as u64)));
								v56 = (((a1.wrapping_add((((v22.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								(((v51 as u64)) as *mut u32).write_unaligned(v56);
								v59 = if any(&v4) { v21.wrapping_add(1u32) } else { v21 };
								v34 = v59;
								break 'b9;
							} else {
								v34 = v21;
								break 'b9;
							}
						}
					}
				}
				v35 = any(&v4);
				if v35 {
					v63 = if any(&v4) { v20.wrapping_add(1u32) } else { v20 };
					if v35 {
						if ((v63 < a2)) {
							(v20, v21) = (v63, v34);
							continue 'l3;
						} else {
							v29 = v34;
							break 'b4;
						}
					} else {
						v29 = v34;
						break 'b4;
					}
				} else {
					v29 = v34;
					break 'b4;
				}
			}
		} else {
			v29 = 0u32;
			break 'b4;
		}
	}
	v30 = any(&v4);
	if v30 {
		(((a0.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v29);
		return ;
	} else {
		return ;
	}
}

