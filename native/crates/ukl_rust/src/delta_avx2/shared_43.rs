//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ab5c0931aeaeabd(cx: Cx) {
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
	i67227cce9e1f1fad(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ord_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ac1f4a05539ec8e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v105: u64;
	let mut v110: u32;
	let mut v113: u32;
	let mut v115: bool;
	let mut v117: u32;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v73: R<2>;
	let mut v75: u64;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<2>;
	v2 = k;
	v19 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = i3da52405010071fc(cx, fp.wrapping_add(18944), v2, a0, v22);
	v24 = fla((fp as u64).wrapping_add(6912), 144);
	v26 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v27 = (fp as u64).wrapping_add(11520);
	i67c6cb7ce43562bb(cx, fp.wrapping_add(18944), v2, a0, v26);
	v29 = (fp as u64).wrapping_add(27648);
	core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 80);
	cpy(at((fp as u64).wrapping_add(6912), iota(0), 144), [(v27 as u64); 8], &v2, 80);
	v32 = fla((fp as u64).wrapping_add(7008), 144);
	v33 = (fp as u64).wrapping_add(6152);
	v34 = (((v33 as u64)) as *const u32).read_unaligned();
	stj_u32(v2, splat(v34 as u32), |j| (((fp as u64).wrapping_add(7008)).wrapping_add(j as u64 * 144)) as *mut u8);
	v37 = 0u32;
	'l1: loop {
		'b4: {
			v38 = add64(v24, splat64(80u64 as u64));
			v40 = ((v37 as u64)).wrapping_mul(4u64);
			v41 = add64(v38, splat64(v40 as u64));
			v42 = (((v33 as u64)) as *const u32).read_unaligned();
			if ((v37 < v42)) {
				v105 = (((v19 as u64)) as *const u64).read_unaligned();
				v110 = (((v105.wrapping_shr(((16u32.wrapping_mul(v37) as u64)) as u32) as u32)) & 65535u32);
				v113 = v110;
				break 'b4;
			} else {
				v113 = 0u32;
				break 'b4;
			}
		}
		'b9: {
			stj_u32(v2, splat(v113 as u32), |j| (((fp as u64).wrapping_add(6912).wrapping_add(80u64).wrapping_add((v40 as u64))).wrapping_add(j as u64 * 144)) as *mut u8);
			v115 = any(&v2);
			if v115 {
				v117 = v37.wrapping_add(1u32);
				if v115 {
					if ((v117 < 4u32)) {
						v37 = v117;
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v45 = fla((fp as u64).wrapping_add(7016), 144);
		v46 = (fp as u64).wrapping_add(6156);
		v47 = (((v46 as u64)) as *const u32).read_unaligned();
		stj_u32(v2, splat(v47 as u32), |j| (((fp as u64).wrapping_add(7016)).wrapping_add(j as u64 * 144)) as *mut u8);
		v49 = fla((fp as u64).wrapping_add(7048), 144);
		v50 = (((v46 as u64)) as *const u32).read_unaligned();
		v51 = fla((fp as u64).wrapping_add(19456), 104);
		cpy(at((fp as u64).wrapping_add(19456), iota(0), 104), at((fp as u64).wrapping_add(6912), iota(0), 144), &v2, 104);
		v53 = fla((fp as u64).wrapping_add(19552), 104);
		v54 = ld_u32(((fp as u64).wrapping_add(19552)) as *const u8, iota(0), 104);
		v55 = add64(v51, splat64(80u64 as u64));
		v56 = (((fp as u64).wrapping_add(19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v57 = i07e1feea40fd57a3(cx, fp.wrapping_add(23552), v2, v23, splat(v50 as u32), v56, v55);
		stj_u8(v2, and_r(cne_r(v57, splat(4294967295u32 as u32)), splat(1)), |j| (((fp as u64).wrapping_add(7048)).wrapping_add(j as u64 * 144)) as *mut u8);
		v60 = fla((fp as u64).wrapping_add(7020), 144);
		v61 = fla((fp as u64).wrapping_add(6960), 144);
		v62 = ld_u32(((fp as u64).wrapping_add(6960)) as *const u8, iota(0), 144);
		v63 = fla((fp as u64).wrapping_add(6956), 144);
		v64 = ld_u32(((fp as u64).wrapping_add(6956)) as *const u8, iota(0), 144);
		stj_u32(v2, sub_r(v62, v64), |j| (((fp as u64).wrapping_add(7020)).wrapping_add(j as u64 * 144)) as *mut u8);
		v67 = fla((fp as u64).wrapping_add(7024), 144);
		v68 = ld_u32(((fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		stj_u32(v2, R([{ let r = 0usize; vshlq_u32(sub_r(add_r(v68, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)) }]), |j| (((fp as u64).wrapping_add(7024)).wrapping_add(j as u64 * 144)) as *mut u8);
		v73 = fla((fp as u64).wrapping_add(7028), 144);
		v75 = (((v23.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		stj_u32(v2, splat(384u32.wrapping_add(((v75 as u32))) as u32), |j| (((fp as u64).wrapping_add(7028)).wrapping_add(j as u64 * 144)) as *mut u8);
		v79 = fla((fp as u64).wrapping_add(7032), 144);
		v80 = ld_u32(((fp as u64).wrapping_add(7028)) as *const u8, iota(0), 144);
		stj_u32(v2, add_r(v80, splat(32u32 as u32)), |j| (((fp as u64).wrapping_add(7032)).wrapping_add(j as u64 * 144)) as *mut u8);
		v83 = fla((fp as u64).wrapping_add(7036), 144);
		v84 = ld_u32(((fp as u64).wrapping_add(7032)) as *const u8, iota(0), 144);
		v85 = ld_u32(((fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		v87 = add_r(mul_r(splat(4u32 as u32), v85), splat(7u32 as u32));
		stj_u32(v2, add_r(v84, and_r(v87, splat(((!7u32)) as u32))), |j| (((fp as u64).wrapping_add(7036)).wrapping_add(j as u64 * 144)) as *mut u8);
		v92 = fla((fp as u64).wrapping_add(7040), 144);
		v93 = ld_u32(((fp as u64).wrapping_add(7036)) as *const u8, iota(0), 144);
		v94 = ld_u32(((fp as u64).wrapping_add(7024)) as *const u8, iota(0), 144);
		stj_u32(v2, add_r(v93, mul_r(splat(8u32 as u32), v94)), |j| (((fp as u64).wrapping_add(7040)).wrapping_add(j as u64 * 144)) as *mut u8);
		v98 = fla((fp as u64).wrapping_add(7044), 144);
		v99 = ld_u32(((fp as u64).wrapping_add(7040)) as *const u8, iota(0), 144);
		stj_u32(v2, add_r(v99, splat(16u32 as u32)), |j| (((fp as u64).wrapping_add(7044)).wrapping_add(j as u64 * 144)) as *mut u8);
		v102 = fla((fp as u64).wrapping_add(14336), 144);
		cpyb((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(6912), &v2, 144);
		return ;
	}
}

/// `layer_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7acbdd3063e0bc19(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v8: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	'b5: {
		v6 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v6) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v6, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = lda_u64(add64(a0, splat64(336u64 as u64)), v6);
				v20 = add64(a0, v18);
				v22 = lda_u32(add64(a0, splat64(444u64 as u64)), v6);
				v23 = ceq_r(v22, splat(0u32 as u32));
				v24 = v23;
				v25 = bic_r(v6, v24);
				v26 = add64(a0, splat64(392u64 as u64));
				v27 = lda_u64(v26, v25);
				v30 = orr_r(v23, eq64(v27, splat64(0u64 as u64)));
				v31 = and_r(v6, v30);
				v32 = any(&v31);
				if v32 {
					v38 = i9312600e2c3a4a18(cx, fp.wrapping_add(1536), v31, v20);
					(v41, v42) = (v31, v38);
					break 'b6;
				} else {
					(v41, v42) = (v8, splat(v10 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v6, v41);
			v44 = any(&v43);
			if v44 {
				v47 = lda_u32_o(add64(v20, splat64(8u64 as u64)), v43);
				v48 = lda_u64(v26, v43);
				v52 = lda_u32_o(add64(add64(a0, v48), splat64(4u64 as u64)), v43);
				v54 = bsl_r(v43, add_r(v47, v52), v42);
				v36 = v54;
				break 'b5;
			} else {
				v36 = v42;
				break 'b5;
			}
		} else {
			v34 = i899aa7b497dbbd07(cx, fp.wrapping_add(0), v6, v11);
			v36 = splat(v34 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `atom_is`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7aed316518a411cd(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v53: R<1>;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v78: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: u32;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v82: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = false;
		v17 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
		v18 = add_r(v17, splat(88u32 as u32));
		v21 = and_r(v18, splat(((!0u32)) as u32));
		v22 = lda_u64(a0, v2);
		v25 = lda_u32_o(add64(v22, cat_w(v18, R([vdupq_n_u32(0); 1]))), v2);
		v28 = add_r(v21, mul_r(v25, splat((1i64 as i32) as u32)));
		v30 = ceq_r(a1, splat(0u32 as u32));
		v31 = bic_r(v2, v30);
		v32 = any(&v31);
		if v32 {
			v35 = i3b64381752ec3ccf(cx, fp.wrapping_add(4096), v31, a0, sub_r(a1, splat(1u32 as u32)));
			v36 = bsl_r(v31, v35, splat(0u32 as u32));
			v39 = v36;
			break 'b3;
		} else {
			v39 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v40 = i3b64381752ec3ccf(cx, fp.wrapping_add(4096), v2, a0, a1);
	v41 = fla((fp as u64).wrapping_add(2304), 4);
	v43 = lda_u32_o(add64(a2, splat64(8u64 as u64)), v2);
	{ let p = ((fp as u64).wrapping_add(2304)) as *mut u32; let v: R<1> = v43; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v2.0[r], v.0[r], o)); } }
	(v46, v47, v48, v49, v50) = (v2, splat(v11 as u32), v39, splat(if v15 { u32::MAX } else { 0 }), v8);
	'l4: loop {
		'b9: {
			v51 = any(&v46);
			if v51 {
				v60 = fla((fp as u64).wrapping_add(2560), 4);
				v61 = id83ded0312ae407d(cx, fp.wrapping_add(4096), v46, a2, v41, v60);
				v62 = bsl_r(v46, v61, v47);
				v63 = cne_r(v61, splat(0u32 as u32));
				v66 = and_r(v63, cne_r(v62, splat(4294967295u32 as u32)));
				v67 = and_r(v46, v66);
				v68 = any(&v67);
				if v68 {
					(v73, v74, v75, v76, v77) = (v67, 0u32, v48, v49, v50);
					'l10: loop {
						'b15: {
							v78 = any(&v73);
							if v78 {
								v85 = clt_r(splat(v74 as u32), v62);
								v86 = and_r(v73, v85);
								v87 = any(&v86);
								if v87 {
									v90 = cge_r(v75, v40);
									v91 = v90;
									v92 = bic_r(v86, v91);
									v93 = lda_u64(a0, v92);
									v97 = lda_u8(add64(v93, cat_w(add_r(v28, v75), R([vdupq_n_u32(0); 1]))), v92);
									v98 = v97;
									v99 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2560)) as *const u32).add(8 * r)) }]);
									v100 = 8u32.wrapping_mul(v74);
									v105 = orr_r(v90, cne_r(v98, and_r(R([{ let r = 0usize; vshlq_u32(v99.0[r], vdupq_n_s32(-(((v100 as u32) % 32) as i32))) }]), splat(255u32 as u32))));
									v106 = and_r(v86, v105);
									v107 = bsl_r(v106, splat(if false { u32::MAX } else { 0 }), v76);
									v108 = orr_r(v77, v106);
									v109 = bic_r(v86, v108);
									v110 = any(&v109);
									if v110 {
										v113 = v74.wrapping_add(1u32);
										v115 = bsl_r(v109, add_r(v75, splat(1u32 as u32)), v75);
										(v73, v74, v75, v76, v77) = (v109, v113, v115, v107, v108);
										continue 'l10;
									} else {
										(v80, v81) = (v108, v107);
										break 'b15;
									}
								} else {
									(v80, v81) = (v77, v76);
									break 'b15;
								}
							} else {
								(v80, v81) = (v77, v76);
								break 'b15;
							}
						}
						v82 = bic_r(v67, v80);
						(v46, v47, v48, v49, v50) = (v82, v62, v75, v81, v80);
						continue 'l4;
					}
				} else {
					v53 = v62;
					break 'b9;
				}
			} else {
				v53 = v47;
				break 'b9;
			}
		}
		v54 = bic_r(v2, v50);
		v55 = ceq_r(v53, splat(0u32 as u32));
		return bsl_r(v54, and_r(v55, ceq_r(v48, v40)), v49);
	}
}

/// `po_price`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b077b8d39f80d89(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v24: R<2>;
	let mut v309: u64;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v304: u64;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v106: R<1>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v162: R<2>;
	let mut v305: u64;
	let mut v163: R<2>;
	let mut v306: u64;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v307: u64;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v230: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v242: R<1>;
	let mut v245: R<2>;
	let mut v248: R<1>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v311: u64;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v267: R<2>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v274: R<2>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v285: R<1>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	'b5: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v24 = fla((fp as u64).wrapping_add(9472), 4);
		v309 = (fp as u64).wrapping_add(9472);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v26 = fla((fp as u64).wrapping_add(9728), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v28 = fla((fp as u64).wrapping_add(9984), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v30 = fla((fp as u64).wrapping_add(10240), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v32 = fla((fp as u64).wrapping_add(10496), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v34 = fla((fp as u64).wrapping_add(10752), 4);
		{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v36 = fla((fp as u64).wrapping_add(10880), 4);
		{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v38 = lda_u64(a1, v2);
		v39 = add64(a1, splat64(24u64 as u64));
		v40 = lda_u64(v39, v2);
		v41 = add64(a1, splat64(32u64 as u64));
		v42 = lda_u64(v41, v2);
		v43 = lda_u64(v39, v2);
		v44 = lda_u64(v41, v2);
		v45 = icc76240a583a1ffe(cx, fp.wrapping_add(25600), v2, a0, v43, v44, a2);
		v46 = i9d963ad818c9f69c(cx, fp.wrapping_add(25600), v2, a0, v38, v40, v42, v45);
		v47 = fla((fp as u64).wrapping_add(11264), 4);
		v304 = (fp as u64).wrapping_add(11264);
		v48 = i3697b0f15d10b7d5(cx, fp.wrapping_add(15872), v2, a0, a1, a2, a3, v304);
		v49 = add64(a1, splat64(16u64 as u64));
		v50 = lda_u64(v49, v2);
		v51 = add64(a1, splat64(56u64 as u64));
		v52 = lda_u32(v51, v2);
		v53 = add_r(v52, splat(1448u32 as u32));
		v58 = lda_u32_o(add64(v50, cat_w(add_r(v53, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v2);
		v59 = ceq_r(v58, v48);
		v60 = lda_u64(v49, v2);
		v61 = lda_u32(v51, v2);
		v62 = add_r(v61, splat(936u32 as u32));
		v67 = lda_u64_o(add64(v60, cat_w(add_r(v62, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v2);
		v68 = ib0a85a2b8dcad678(cx, fp.wrapping_add(15872), v2, a0, a1, a2);
		v69 = v68;
		v70 = and_r(v2, v69);
		v71 = any(&v70);
		if v71 {
			'b8: {
				{ let v = splat(1u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v70, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v74 = v59;
				v75 = bic_r(v70, v74);
				{ let v: R<2> = bsl_w(v75, splat64(65536u64 as u64), v67); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v70, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v70, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
				{ let v = bsl_r(v75, splat(4u32 as u32), splat(7u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v70, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v80 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v82 = cne_r(v80, splat(0u32 as u32));
				v83 = and_r(v70, v82);
				v84 = any(&v83);
				if v84 {
					'b11: {
						v91 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
						v93 = lt64(splat64(65536u64 as u64), v91);
						v94 = and_r(v83, v93);
						v95 = any(&v94);
						if v95 {
							{ let v: R<2> = splat64(65536u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v94, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v94, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
							break 'b11;
						} else {
							break 'b11;
						}
					}
					v106 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					{ let v = orr_r(v106, splat(128u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v83, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					break 'b8;
				} else {
					break 'b8;
				}
			}
			v98 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			{ let v: R<2> = v98; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v70, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v70, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v100 = fla((fp as u64).wrapping_add(14336), 4);
			cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v70, 48);
			v87 = v70;
			break 'b5;
		} else {
			v87 = v8;
			break 'b5;
		}
	}
	v88 = bic_r(v2, v87);
	v89 = any(&v88);
	if v89 {
		'b14: {
			v110 = i76e3165a7c270cd3(cx, fp.wrapping_add(15872), v88, a0, a1, a2);
			v111 = ceq_r(v110, R([vdupq_n_u32(0); 1]));
			v112 = v111;
			v113 = and_r(v88, v112);
			v114 = any(&v113);
			if v114 {
				v117 = lda_u64(a1, v113);
				v118 = add64(a0, splat64(180u64 as u64));
				v119 = lda_u32(v118, v113);
				v120 = lda_u64(v39, v113);
				v121 = lda_u64(v41, v113);
				v122 = icc76240a583a1ffe(cx, fp.wrapping_add(25600), v113, a0, v120, v121, a2);
				v123 = iaaef0555156b2dbf(cx, fp.wrapping_add(25600), v113, a0, v119, v122, splat(4u32 as u32));
				v124 = lda_u32(v118, v113);
				v125 = lda_u64(v39, v113);
				v126 = lda_u64(v41, v113);
				v127 = icc76240a583a1ffe(cx, fp.wrapping_add(25600), v113, a0, v125, v126, a2);
				v128 = iaaef0555156b2dbf(cx, fp.wrapping_add(25600), v113, a0, v124, v127, splat(5u32 as u32));
				v129 = ibe92f3e3fcd7e68d(cx, fp.wrapping_add(15872), v113, v117, v123, v128);
				v130 = bsl_r(v113, v129, v111);
				v133 = v130;
				break 'b14;
			} else {
				v133 = v111;
				break 'b14;
			}
		}
		'b17: {
			v134 = v133;
			v135 = and_r(v88, v134);
			v136 = any(&v135);
			if v136 {
				{ let v = splat(1u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v135, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v139 = v59;
				v140 = and_r(v135, v139);
				v141 = bic_r(v135, v139);
				v143 = lt64(v67, splat64(65536u64 as u64));
				v144 = bic_r(v140, v143);
				{ let v: R<2> = bsl_w(v141, splat64(65536u64 as u64), bsl_w(v144, splat64(65536u64 as u64), v67)); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v135, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v135, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
				{ let v = orr_r(bsl_r(v141, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v135, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v151 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
				{ let v: R<2> = v151; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v135, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v135, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
				v153 = fla((fp as u64).wrapping_add(14336), 4);
				cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v135, 48);
				v155 = orr_r(v87, v135);
				v158 = v155;
				break 'b17;
			} else {
				v158 = v87;
				break 'b17;
			}
		}
		v159 = bic_r(v88, v158);
		v160 = any(&v159);
		if v160 {
			'b22: {
				v162 = fla((fp as u64).wrapping_add(12544), 4);
				v305 = (fp as u64).wrapping_add(12544);
				v163 = fla((fp as u64).wrapping_add(12800), 4);
				v306 = (fp as u64).wrapping_add(12800);
				v164 = if4337d345c9d0ef6(cx, fp.wrapping_add(15872), v159, a0, a1, a2, v305, v306);
				v165 = ceq_r(v164, splat(4294967295u32 as u32));
				v166 = v165;
				v167 = and_r(v159, v166);
				v168 = any(&v167);
				if v168 {
					v171 = lda_u64(a1, v167);
					v173 = lda_u32(add64(a0, splat64(180u64 as u64)), v167);
					v174 = lda_u64(v39, v167);
					v175 = lda_u64(v41, v167);
					v176 = icc76240a583a1ffe(cx, fp.wrapping_add(25600), v167, a0, v174, v175, a2);
					v177 = iaaef0555156b2dbf(cx, fp.wrapping_add(25600), v167, a0, v173, v176, splat(5u32 as u32));
					v178 = lda_u64(a1, v167);
					v179 = lda_u64(v39, v167);
					v180 = lda_u64(v41, v167);
					v181 = lda_u64(v39, v167);
					v182 = lda_u64(v41, v167);
					v183 = icc76240a583a1ffe(cx, fp.wrapping_add(25600), v167, a0, v181, v182, a2);
					v184 = i9d963ad818c9f69c(cx, fp.wrapping_add(25600), v167, a0, v178, v179, v180, v183);
					v185 = i367b1137230b68c8(cx, fp.wrapping_add(15872), v167, v171, v177, v184);
					v187 = bsl_r(v167, cne_r(v185, splat(4294967295u32 as u32)), v165);
					v190 = v187;
					break 'b22;
				} else {
					v190 = v165;
					break 'b22;
				}
			}
			v191 = v190;
			v192 = and_r(v159, v191);
			v193 = fla((fp as u64).wrapping_add(14336), 4);
			cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v192, 48);
			v195 = orr_r(v158, v192);
			v196 = bic_r(v159, v195);
			v197 = any(&v196);
			if v197 {
				'b29: {
					v199 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v201 = cne_r(v199, splat(4294967295u32 as u32));
					v202 = and_r(v196, v201);
					v203 = bic_r(v196, v201);
					v204 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v205 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v206 = bsl_r(v203, v205, v204);
					v207 = fla((fp as u64).wrapping_add(11520), 4);
					v307 = (fp as u64).wrapping_add(11520);
					v208 = i5751fe95cb6ed622(cx, fp.wrapping_add(15872), v196, v46, v48, v307);
					{ let v = splat(1u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v196, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v210 = i646a5623f7223da1(cx, fp.wrapping_add(15872), v196, a0, v206, splat64(0u64 as u64), splat(0u32 as u32));
					{ let v: R<2> = v210; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v196, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v196, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
					v212 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v213 = add64(v24, splat64(1024u64 as u64));
					v214 = i9df30e4eb05b2af7(cx, fp.wrapping_add(15872), v196, a0, v206, v208, v212, v309.wrapping_add(1024u64));
					{ let v: R<2> = v214; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v196, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v196, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
					v216 = i76e3165a7c270cd3(cx, fp.wrapping_add(15872), v196, a0, a1, a2);
					v218 = ceq_r(v216, R([vdupq_n_u32(0); 1]));
					v219 = and_r(v196, v218);
					v220 = any(&v219);
					if v220 {
						'b30: {
							{ let v: R<2> = splat64(65536u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v219, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v219, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
							{ let v = splat(5u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v219, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v225 = v59;
							v226 = and_r(v219, v225);
							v227 = any(&v226);
							if v227 {
								v235 = lt64(v67, splat64(65536u64 as u64));
								v236 = bic_r(v226, v235);
								{ let v: R<2> = bsl_w(v236, splat64(65536u64 as u64), v67); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v226, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v226, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
								{ let v = splat(7u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v226, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								break 'b30;
							} else {
								break 'b30;
							}
						}
						v242 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]);
						{ let v = orr_r(v242, splat(128u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v219, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v245 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
						{ let v: R<2> = v245; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v219, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v219, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v219, 48);
						v248 = orr_r(v195, v219);
						v230 = v248;
						break 'b29;
					} else {
						v230 = v195;
						break 'b29;
					}
				}
				v231 = bic_r(v196, v230);
				v232 = any(&v231);
				if v232 {
					'b37: {
						v250 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
						v251 = fla((fp as u64).wrapping_add(13568), 4);
						v311 = (fp as u64).wrapping_add(13568);
						v252 = ibf3ea0a2e6f6cad5(cx, fp.wrapping_add(15872), v231, a0, a1, a2, v206, v48, v250, v311);
						v253 = v59;
						v254 = bic_r(v231, v253);
						{ let v: R<2> = bsl_w(v254, v252, v67); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v231, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v231, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						v257 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(8 * r)) }]);
						{ let v = bsl_r(v254, v257, splat(7u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v231, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v260 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(8 * r)) }]);
						v262 = cne_r(v260, splat(0u32 as u32));
						v263 = and_r(v231, v262);
						v264 = any(&v263);
						if v264 {
							'b38: {
								v267 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
								v269 = lt64(splat64(65536u64 as u64), v267);
								v270 = and_r(v263, v269);
								v271 = any(&v270);
								if v271 {
									{ let v: R<2> = splat64(65536u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v270, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v270, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
									break 'b38;
								} else {
									break 'b38;
								}
							}
							v285 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]);
							{ let v = orr_r(v285, splat(128u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v263, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							break 'b37;
						} else {
							break 'b37;
						}
					}
					'b41: {
						v274 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
						{ let v: R<2> = v274; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v231, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v231, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						v276 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(8 * r)) }]);
						v278 = cne_r(v276, splat(0u32 as u32));
						v279 = bic_r(v231, v278);
						v280 = any(&v279);
						if v280 {
							v289 = i2fdb6a84f31840ba(cx, fp.wrapping_add(15872), v279, a0, a1, a2, a3, v252);
							v290 = bsl_w(v279, v289, splat64(18446744073709551615u64 as u64));
							v293 = v290;
							break 'b41;
						} else {
							v293 = splat64(18446744073709551615u64 as u64);
							break 'b41;
						}
					}
					'b44: {
						v295 = ne64(v293, splat64(18446744073709551615u64 as u64));
						v296 = and_r(v231, v295);
						v297 = any(&v296);
						if v297 {
							{ let v: R<2> = v293; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v296, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v296, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
							break 'b44;
						} else {
							break 'b44;
						}
					}
					cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v231, 48);
					return ;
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
		return ;
	}
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b112dd83772ed80(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: bool;
	let mut v8: u64;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v15: R<1>;
	'b3: {
		v0 = k;
		v5 = ie508f0739a46df26(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = (v5 != 4294967295u32);
		if v6 {
			v8 = (fp as u64).wrapping_add(6400);
			i67c6cb7ce43562bb(cx, fp.wrapping_add(9728), v0, a0, v5);
			v10 = (fp as u64).wrapping_add(18432);
			core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 80);
			v12 = ifdb249e7dd245049(cx, fp.wrapping_add(9728), v0, a0, a1, v5, v8, a2);
			v15 = v12;
			break 'b3;
		} else {
			v15 = splat(if v6 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v15;
}

/// `rr_text`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b1c3f6c4f55bd75(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v6 = fla((fp as u64).wrapping_add(512), 24);
	zrob((fp as u64).wrapping_add(512), &v1, 24);
	v8 = lda_u64(a0, v1);
	stj_u64(v1, v8, |j| (((fp as u64).wrapping_add(512)).wrapping_add(j as u64 * 24)) as *mut u8);
	v10 = fla((fp as u64).wrapping_add(520), 24);
	v11 = add64(a0, splat64(8u64 as u64));
	v12 = lda_u64(v11, v1);
	v13 = add64(a0, splat64(40u64 as u64));
	v14 = lda_u64(v11, v1);
	v15 = i619e8b237b50cf22(cx, fp.wrapping_add(2560), v1, v12, v13, v14, a1);
	stj_u32(v1, v15, |j| (((fp as u64).wrapping_add(520)).wrapping_add(j as u64 * 24)) as *mut u8);
	v17 = fla((fp as u64).wrapping_add(524), 24);
	v18 = lda_u64(v11, v1);
	v19 = lda_u64(v11, v1);
	v20 = i56436d0739f705a5(cx, fp.wrapping_add(2560), v1, v18, v13, v19, a1);
	stj_u32(v1, v20, |j| (((fp as u64).wrapping_add(524)).wrapping_add(j as u64 * 24)) as *mut u8);
	v22 = fla((fp as u64).wrapping_add(528), 24);
	stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(528)).wrapping_add(j as u64 * 24)) as *mut u8);
	v24 = fla((fp as u64).wrapping_add(1536), 24);
	cpyb((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `wv_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b7c8b915399ba03(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: R<2>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: R<2>;
	let mut v152: u64;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	'b5: {
		v2 = k;
		v21 = cle_r(a1, splat(1u32 as u32));
		v22 = and_r(v2, v21);
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			'b8: {
				v27 = ceq_r(a1, splat(2u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v34 = i998e6ff0ff3598fc(cx, fp.wrapping_add(3584), v28, a0, a2);
						v38 = cne_r(R([{ let r = 0usize; vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(0u32 as u32));
						v39 = v38;
						v40 = and_r(v28, v39);
						v41 = any(&v40);
						if v41 {
							v49 = add64(a0, splat64(8u64 as u64));
							v50 = lda_u64(v49, v40);
							v51 = add64(a0, splat64(40u64 as u64));
							v52 = lda_u64(v49, v40);
							v53 = if6a079218672bb6a(cx, fp.wrapping_add(4096), v40, v50, v51, v52, a2);
							v55 = ceq_r(v53, splat(4294967295u32 as u32));
							v56 = bic_r(v40, v55);
							v59 = bsl_r(v40, cne_r(bsl_r(v56, v53, splat(4294967295u32 as u32)), splat(4294967295u32 as u32)), v38);
							v62 = v59;
							break 'b9;
						} else {
							v62 = v38;
							break 'b9;
						}
					}
					v63 = bsl_r(v28, v62, splat(if true { u32::MAX } else { 0 }));
					v64 = orr_r(v22, v28);
					(v44, v45) = (v64, v63);
					break 'b8;
				} else {
					(v44, v45) = (v22, splat(if true { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v46 = bic_r(v23, v44);
			v47 = any(&v46);
			if v47 {
				'b16: {
					v67 = ceq_r(a1, splat(3u32 as u32));
					v68 = and_r(v46, v67);
					v69 = any(&v68);
					if v69 {
						'b17: {
							v72 = ie2fce6636e9e41a7(cx, fp.wrapping_add(2560), v68, a0, a2);
							v73 = v72;
							v74 = and_r(v68, v73);
							v75 = any(&v74);
							if v75 {
								v83 = add64(a0, splat64(8u64 as u64));
								v84 = lda_u64(v83, v74);
								v85 = add64(a0, splat64(40u64 as u64));
								v86 = lda_u64(v83, v74);
								v87 = if6a079218672bb6a(cx, fp.wrapping_add(4096), v74, v84, v85, v86, a2);
								v89 = ceq_r(v87, splat(4294967295u32 as u32));
								v90 = bic_r(v74, v89);
								v93 = bsl_r(v74, cne_r(bsl_r(v90, v87, splat(4294967295u32 as u32)), splat(4294967295u32 as u32)), v72);
								v96 = v93;
								break 'b17;
							} else {
								v96 = v72;
								break 'b17;
							}
						}
						v97 = bsl_r(v68, v96, v45);
						v98 = orr_r(v44, v68);
						(v78, v79) = (v98, v97);
						break 'b16;
					} else {
						(v78, v79) = (v44, v45);
						break 'b16;
					}
				}
				v80 = bic_r(v46, v78);
				v81 = any(&v80);
				if v81 {
					'b22: {
						v101 = ceq_r(a1, splat(4u32 as u32));
						v102 = and_r(v80, v101);
						v103 = any(&v102);
						if v103 {
							v107 = lda_u64(add64(a0, splat64(16u64 as u64)), v102);
							v112 = lda_u32_o(add64(v107, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v102);
							v114 = bsl_r(v102, cne_r(v112, splat(0u32 as u32)), v79);
							v115 = orr_r(v78, v102);
							(v118, v119) = (v115, v114);
							break 'b22;
						} else {
							(v118, v119) = (v78, v79);
							break 'b22;
						}
					}
					v120 = bic_r(v80, v118);
					v121 = any(&v120);
					if v121 {
						'b29: {
							v124 = ceq_r(a1, splat(5u32 as u32));
							v125 = and_r(v120, v124);
							v126 = any(&v125);
							if v126 {
								'b30: {
									v129 = fla((fp as u64).wrapping_add(768), 4);
									v152 = (fp as u64).wrapping_add(768);
									{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(768)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v125, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(768)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(768)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v125, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(768)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
									v131 = i7ffad1f948e6bda5(cx, fp.wrapping_add(2560), v125, a0, a2, v152);
									v132 = v131;
									v133 = bic_r(v125, v132);
									v134 = any(&v133);
									if v134 {
										v143 = fla((fp as u64).wrapping_add(1024), 24);
										v144 = i0d18ab9010906e7b(cx, fp.wrapping_add(2560), v133, a0, a2, v143);
										v145 = bsl_r(v133, v144, v131);
										v148 = v145;
										break 'b30;
									} else {
										v148 = v131;
										break 'b30;
									}
								}
								v149 = bsl_r(v125, v148, v119);
								v150 = orr_r(v118, v125);
								(v137, v138) = (v150, v149);
								break 'b29;
							} else {
								(v137, v138) = (v118, v119);
								break 'b29;
							}
						}
						v139 = bic_r(v120, v137);
						v141 = bsl_r(v139, ceq_r(a2, splat(0u32 as u32)), v138);
						v32 = v141;
						break 'b5;
					} else {
						v32 = v119;
						break 'b5;
					}
				} else {
					v32 = v79;
					break 'b5;
				}
			} else {
				v32 = v45;
				break 'b5;
			}
		} else {
			v32 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v32;
}

/// `plan_lines_list_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c118755172b41ee(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v10: R<1>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: u64;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v111: u32;
	let mut v124: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v121: u32;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	v10 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(22016), v10);
	v56 = (fp as u64).wrapping_add(38912);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i1589d6829c219f01(cx, fp.wrapping_add(22016), v10, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i31c96e1c255d59d3(cx, fp.wrapping_add(22016), v10, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v10, v97);
			v99 = bic_r(v10, v98);
			v100 = any(&v99);
			if v100 {
				'b14: {
					v103 = (((v67.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v104 = i3da52405010071fc(cx, fp.wrapping_add(22016), v99, v53, v103);
					v106 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v107 = i3da52405010071fc(cx, fp.wrapping_add(22016), v99, v53, v106);
					v109 = (((v104.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
					v111 = 336u32.wrapping_add(1704u32.wrapping_mul(v109));
					if v100 {
						if ((0u32 < v109)) {
							(v114, v115) = (0u32, 0u32);
							'l15: loop {
								'b18: {
									v121 = (((v107.wrapping_add(((336u32.wrapping_add(1704u32.wrapping_mul(v114)).wrapping_add(416u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v121 != 0u32)) {
										(((v107.wrapping_add(((v111.wrapping_add(4u32.wrapping_mul(v115)) as u64))) as u64)) as *mut u32).write_unaligned(v114);
										v142 = v115.wrapping_add(1u32);
										v145 = v142;
										break 'b18;
									} else {
										v145 = v115;
										break 'b18;
									}
								}
								if v100 {
									v147 = v114.wrapping_add(1u32);
									if v100 {
										if ((v147 < v109)) {
											(v114, v115) = (v147, v145);
											continue 'l15;
										} else {
											v124 = v145;
											break 'b14;
										}
									} else {
										v124 = v145;
										break 'b14;
									}
								} else {
									v124 = v145;
									break 'b14;
								}
							}
						} else {
							v124 = 0u32;
							break 'b14;
						}
					} else {
						v124 = 0u32;
						break 'b14;
					}
				}
				(((v107.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v124);
				(((v107.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v107.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v109);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_f16_size`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c160a270ca82153(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v2) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = i0bad7592b9f4618a(cx, fp.wrapping_add(3584), v2, a0, a1, a2, 0u32, a3);
			v28 = ne64(and_r(v25, splat64(1u64 as u64)), splat64(0u64 as u64));
			v29 = bic_r(v2, v28);
			v30 = any(&v29);
			if v30 {
				v37 = lo::<1, 2>(shr64(v25, (1u64 as u32) % 64));
				v39 = clt_r(v37, splat(1u32 as u32));
				v40 = bic_r(v29, v39);
				v42 = bsl_r(v29, bsl_r(v40, v37, splat(1u32 as u32)), splat(1u32 as u32));
				v34 = v42;
				break 'b5;
			} else {
				v34 = splat(1u32 as u32);
				break 'b5;
			}
		} else {
			v32 = id92c2e3507813502(cx, fp.wrapping_add(0), v2, v9, v13, v18, a3);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `merge_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c5f994a2fa4e895(cx: Cx) {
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
	i94285abcaa9c687b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `runs_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c7f584ce0973c87(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v28: R<2>;
	let mut v34: R<1>;
	v0 = k;
	v10 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
	v13 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	v14 = add_r(splat(376u32 as u32), a2);
	v17 = ldg_u8_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v20 = cne_r(v17, splat(0u32 as u32));
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v20);
	v28 = lda_u64_o(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v21);
	v34 = lda_u32_o(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v22);
	return bsl_w(v22, sx64(v34), v28);
}

/// `merge_places_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ca74df3b410e3c8(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v43: u32;
	let mut v44: u32;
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
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i5d09069a42ce1d1c(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `same_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7cbbc46ee90a7f0a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: bool;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v19: R<2>;
	let mut v20: i64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v36: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		if ((0u32 < a5)) {
			(v15, v16, v17, v18) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v19 = i644a3c7a633dea71(cx, fp.wrapping_add(7680), v15, a0, a1, a2, v16);
				v20 = i5d4f6c3549a7980e(cx, fp.wrapping_add(7680), v15, a3, a4, v16);
				v22 = ne64(v19, splat64(v20 as u64));
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < a5)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v10, splat(if v12 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v2, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ce183357c264b43(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v25: R<1>;
	let mut v20: R<2>;
	let mut v21: i64;
	let mut v23: R<1>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 1]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), v13);
			v21 = (a4 as i64);
			v23 = lo::<1, 2>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])));
			v25 = v23;
			break 'b3;
		}
	}
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, a1, 1, v0, v25);
	v27 = add_r(a1, splat(4u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v27, 1, v0, splat(a3 as u32));
	return ;
}

/// `intern_made_hash_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ce19799cd508d36(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v9: R<1>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: u32;
	let mut v73: bool;
	let mut v80: bool;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v104: u64;
	let mut v107: u64;
	let mut v109: u32;
	let mut v111: u64;
	let mut v113: u64;
	let mut v117: u32;
	let mut v118: R<1>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v141: R<1>;
	let mut v143: R<2>;
	v9 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(23040), v9);
	v51 = (fp as u64).wrapping_add(39936);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i1589d6829c219f01(cx, fp.wrapping_add(23040), v9, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i31c96e1c255d59d3(cx, fp.wrapping_add(23040), v9, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v68 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v69 = a4.wrapping_add(v68);
			v70 = a5.wrapping_add(v68);
			v72 = (((v70.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v73 = (v72 != 0u32);
			if v73 {
				v80 = v73;
				break 'b5;
			} else {
				v77 = (((v70.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v78 = (v77 != 0u32);
				v80 = v78;
				break 'b5;
			}
		}
		if v80 {
			return ;
		} else {
			v85 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v90 = (((v69.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v85, splat(v90 as u32));
			v93 = and_r(v9, v92);
			v94 = bic_r(v9, v93);
			v95 = any(&v94);
			if v95 {
				v98 = (((v62.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v99 = i3da52405010071fc(cx, fp.wrapping_add(23040), v94, v48, v98);
				v100 = (fp as u64).wrapping_add(20224);
				v102 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v103 = i3da52405010071fc(cx, fp.wrapping_add(23040), v94, v48, v102);
				v104 = (fp as u64).wrapping_add(23296);
				core::ptr::write_bytes((v104 as u64) as *mut u8, 0, 16);
				(((v104 as u64)) as *mut u64).write_unaligned(v103);
				v107 = (fp as u64).wrapping_add(23304);
				v109 = (((v103.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v107 as u64)) as *mut u32).write_unaligned(v109);
				v111 = (fp as u64).wrapping_add(24064);
				core::ptr::copy((v104 as u64) as *const u8, (v111 as u64) as *mut u8, 16);
				v113 = (fp as u64).wrapping_add(20736);
				core::ptr::copy((v111 as u64) as *const u8, (v113 as u64) as *mut u8, 16);
				core::ptr::copy((v113 as u64) as *const u8, (v100 as u64) as *mut u8, 16);
				v117 = (((v99.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v118 = add_r(splat(v117 as u32), v85);
				v120 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v121 = i3da52405010071fc(cx, fp.wrapping_add(23040), v94, v48, v120);
				v122 = fla((fp as u64).wrapping_add(21504), 24);
				v123 = i7887c4f25513ad3d(cx, fp.wrapping_add(23040), v94, v99, v121, v118, v122);
				v125 = ceq_r(v123, R([vdupq_n_u32(0); 1]));
				v126 = and_r(v94, v125);
				v127 = orr_r(v93, v126);
				v128 = bic_r(v94, v127);
				v129 = any(&v128);
				if v129 {
					v132 = i9e4cf7b9e9a3c6b6(cx, fp.wrapping_add(23040), v128, v122);
					v133 = i9b920510d7364bb0(cx, fp.wrapping_add(23040), v128, splat64(v100 as u64), v122, v132);
					v135 = cne_r(v133, splat(4294967295u32 as u32));
					v136 = and_r(v128, v135);
					v137 = any(&v136);
					if v137 {
						v141 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v118));
						v143 = add64(splat64(v99 as u64), cat_w(v141, R([vdupq_n_u32(0); 1])));
						stg_u64_o((0u64.wrapping_add((v99 as u64))) as *mut u8, v141, 1, v136, cat_w(v133, R([vdupq_n_u32(0); 1])));
						return ;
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
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d75390afe33e9a3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<2> {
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
			v39 = i30d46f862dc6f224(cx, fp.wrapping_add(3072), v36, a0, v37, v13, v38);
			v40 = bsl_w(v36, splat64(v39 as u64), v29);
			v41 = bic_r(v27, v36);
			(v27, v28, v29) = (v41, v36, v40);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `po_term`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7db1ea7bb90f93cf(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u32, a4: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v1 = k;
		v35 = fla((fp as u64).wrapping_add(0), 4);
		v36 = (fp as u64).wrapping_add(0);
		v37 = a4.wrapping_sub(v36);
		v38 = add64(v35, splat64(v37 as u64));
		v11 = lda_u64(a1, v1);
		v12 = add64(a1, splat64(24u64 as u64));
		v13 = lda_u64(v12, v1);
		v14 = add64(a1, splat64(32u64 as u64));
		v15 = lda_u64(v14, v1);
		v16 = lda_u64(v12, v1);
		v17 = lda_u64(v14, v1);
		v18 = icc76240a583a1ffe(cx, fp.wrapping_add(10752), v1, a0, v16, v17, a2);
		v19 = ic54500918eb455a4(cx, fp.wrapping_add(10752), v1, a0, v11, v13, v15, v18, splat(a3 as u32));
		{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v37 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v37 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v37 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v37 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v22 = ceq_r(v19, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = bic_r(v1, v23);
		v25 = any(&v24);
		if v25 {
			v27 = lda_u64(v12, v24);
			v29 = i9fe7c9540716f6d5(cx, fp.wrapping_add(10752), v24, a0, v27, cat_w(v19, R([vdupq_n_u32(0); 1])), a4);
			v30 = bsl_r(v24, v29, splat(0u32 as u32));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v33;
}

/// `consolidate_xpasses_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ddac3e4dbe760f4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v6: R<1>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u32;
	let mut v54: bool;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v65: bool;
	let mut v57: u32;
	let mut v59: u64;
	let mut v60: u32;
	let mut v63: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u32;
	let mut v71: u64;
	let mut v75: u32;
	let mut v76: u32;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v95: bool;
	let mut v87: u32;
	let mut v89: u64;
	let mut v90: u32;
	let mut v93: bool;
	'b3: {
		v6 = k;
		v17 = (fp as u64).wrapping_add(7424);
		v18 = (fp as u64).wrapping_add(14336);
		i0a97b5dd1487c527(cx, fp.wrapping_add(40448), v6, a0, a1, a2, true);
		v20 = (fp as u64).wrapping_add(60416);
		core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 216);
		core::ptr::copy((v18 as u64) as *const u8, (v17 as u64) as *mut u8, 216);
		v24 = (((v18.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v25 = (fp as u64).wrapping_add(21248);
		v26 = a1.wrapping_add(4u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		v28 = i3da52405010071fc(cx, fp.wrapping_add(40448), v6, a0, v27);
		v29 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(40448), v6, v28, v24);
		v31 = (fp as u64).wrapping_add(43520);
		core::ptr::copy((v31 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		core::ptr::copy((v29 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		v35 = (((v29.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v36 = (((v26 as u64)) as *const u32).read_unaligned();
		v37 = i3da52405010071fc(cx, fp.wrapping_add(40448), v6, a0, v36);
		v38 = (fp as u64).wrapping_add(40448);
		core::ptr::copy((v25 as u64) as *const u8, (v38 as u64) as *mut u8, 64);
		v40 = (((v38 as u64)) as *const u64).read_unaligned();
		v42 = (((v40.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v42 != 0u32)) {
			v54 = false;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v25 as u64) as *const u8, (v38 as u64) as *mut u8, 64);
				v47 = (((v38 as u64)) as *const u64).read_unaligned();
				v49 = (((v47.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v50 = v35.wrapping_add(24u64);
				v51 = (((v50 as u64)) as *const u32).read_unaligned();
				if ((v51 >= v49)) {
					v65 = false;
					break 'b6;
				} else {
					v57 = 16u32.wrapping_mul(v51);
					(((v50 as u64)) as *mut u32).write_unaligned(v57);
					v59 = v35.wrapping_add(28u64);
					v60 = (((v59 as u64)) as *const u32).read_unaligned();
					(((v59 as u64)) as *mut u32).write_unaligned(((v60 ^ 1u32)));
					v63 = (v57 < v49);
					v65 = v63;
					break 'b6;
				}
			}
			'b9: {
				v66 = (fp as u64).wrapping_add(26112);
				i51982775fbd0472d(cx, fp.wrapping_add(40448), v6, v17);
				v68 = (fp as u64).wrapping_add(56320);
				core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 216);
				v70 = (((v66 as u64)) as *const u32).read_unaligned();
				v71 = (fp as u64).wrapping_add(33024);
				i51982775fbd0472d(cx, fp.wrapping_add(40448), v6, v17);
				core::ptr::copy((v68 as u64) as *const u8, (v71 as u64) as *mut u8, 216);
				v75 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v76 = v70.wrapping_add(v75);
				core::ptr::copy((v25 as u64) as *const u8, (v38 as u64) as *mut u8, 64);
				v78 = (((v38 as u64)) as *const u64).read_unaligned();
				v80 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v81 = v76.wrapping_mul(v80);
				v82 = v35.wrapping_add(32u64);
				v83 = (((v82 as u64)) as *const u32).read_unaligned();
				if ((v83 >= v81)) {
					v95 = false;
					break 'b9;
				} else {
					v87 = 16u32.wrapping_mul(v83);
					(((v82 as u64)) as *mut u32).write_unaligned(v87);
					v89 = v35.wrapping_add(36u64);
					v90 = (((v89 as u64)) as *const u32).read_unaligned();
					(((v89 as u64)) as *mut u32).write_unaligned(((v90 ^ 1u32)));
					v93 = (v87 < v81);
					v95 = v93;
					break 'b9;
				}
			}
			if v65 {
				v54 = v65;
				break 'b3;
			} else {
				v54 = v95;
				break 'b3;
			}
		}
	}
	return v54;
}

/// `k0_pass_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7de989fec87947ce(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_first_child`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e0712efe87b64d0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	v0 = k;
	v7 = i0a5683c6abff36bc(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), splat(a3.wrapping_add(1u32) as u32));
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e17cbdf209b10e7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v35: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	'b5: {
		v0 = k;
		v14 = 0u32;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = (l64(a1)[first(&v0) & 7] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v0) & 7] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v35 = lda_u32_o(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v39 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(5120), v0, a0, a3, add_r(add_r(splat(4u32 as u32), mul_r(splat(a5 as u32), v35)), a4), 1u32);
			v40 = lo::<1, 2>(v39);
			v42 = cne_r(v40, splat(255u32 as u32));
			v43 = bic_r(v0, v42);
			v44 = any(&v43);
			if v44 {
				(v52, v53, v54) = (v43, v43, splat(v14 as u32));
				'l6: loop {
					v55 = any(&v52);
					if v55 {
						v57 = iota(cx.lid0 % 32);
						v58 = (words1(v57)[first(&v52) & 7] as u32);
						v60 = ceq_r(v57, splat(v58 as u32));
						v61 = and_r(v52, v60);
						v62 = (l64(a0)[first(&v61) & 7] as u64);
						v63 = (l64(a1)[first(&v61) & 7] as u64);
						v64 = (l64(a2)[first(&v61) & 7] as u64);
						v65 = (words1(a7)[first(&v61) & 7] as u32);
						v66 = i75292d8800a24250(cx, fp.wrapping_add(3072), v61, v62, v63, v64, a6, v65);
						v67 = bsl_r(v61, splat(v66 as u32), v54);
						v68 = bic_r(v52, v61);
						(v52, v53, v54) = (v68, v61, v67);
						continue 'l6;
					} else {
						v70 = bsl_r(v43, v54, v40);
						v48 = v70;
						break 'b5;
					}
				}
			} else {
				v48 = v40;
				break 'b5;
			}
		} else {
			v46 = i6f92c954ce0e35c1(cx, fp.wrapping_add(0), v0, v15, v19, v24, a3, a4, a5, a6, a7);
			v48 = v46;
			break 'b5;
		}
	}
	return v48;
}

/// `phase_parts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e1a601a40d8d95c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v67: u32;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: u64;
	let mut v95: u64;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v80: u32;
	'b3: {
		v1 = k;
		v17 = fla((fp as u64).wrapping_add(13568), 4);
		v18 = (l64(a1)[first(&v1) & 7] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = any(&v21);
		if v22 {
			id216abf5d161c10b(cx, fp.wrapping_add(16896), v1, a1, a4);
			v25 = fla((fp as u64).wrapping_add(19968), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(19968), &v1, 24);
			break 'b3;
		} else {
			ib64f36baabfba1f5(cx, fp.wrapping_add(16896), v1, v18, a4);
			v29 = fla((fp as u64).wrapping_add(19968), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(19968), &v1, 24);
			break 'b3;
		}
	}
	v33 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
	v35 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
	v37 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
	v39 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
	v41 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
	v43 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
	v44 = fla((fp as u64).wrapping_add(14336), 4);
	zrow((fp as u64).wrapping_add(14336), &v1, 48);
	v46 = ifab319d2d1e98fd7(cx, fp.wrapping_add(16896), v1, a0, a1, v33);
	{ let v: R<2> = v46; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v48 = fla((fp as u64).wrapping_add(14592), 4);
	v49 = i97deb0b2daf68b5d(cx, fp.wrapping_add(16896), v1, a1, a2, v35);
	v50 = i97deb0b2daf68b5d(cx, fp.wrapping_add(16896), v1, a1, a2, v33);
	{ let v: R<2> = sub64(v49, v50); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v54 = fla((fp as u64).wrapping_add(14848), 4);
	{ let v: R<2> = cat_w(v39, R([vdupq_n_u32(0); 1])); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v57 = fla((fp as u64).wrapping_add(15104), 4);
	{ let v: R<2> = cat_w(v41, R([vdupq_n_u32(0); 1])); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v60 = fla((fp as u64).wrapping_add(15360), 4);
	{ let v: R<2> = cat_w(v37, R([vdupq_n_u32(0); 1])); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v63 = fla((fp as u64).wrapping_add(15616), 4);
	{ let v: R<2> = cat_w(v43, R([vdupq_n_u32(0); 1])); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v67 = 0u32;
	'l4: loop {
		v69 = lda_u64(add64(a3, splat64(344u64 as u64)), v1);
		v70 = lo::<1, 2>(v69);
		v72 = ((v67 as u64)).wrapping_mul(8u64);
		v95 = v72.wrapping_shl(5u64 as u32);
		v74 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336).wrapping_add((v95 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336).wrapping_add((v95 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
		v75 = add_r(v70, splat(40u32 as u32));
		v77 = i79517a27e0ef6fb4(cx, fp.wrapping_add(18944), v1, a3, v75, a4, v67, v74);
		v78 = any(&v1);
		if v78 {
			v80 = v67.wrapping_add(1u32);
			if v78 {
				if ((v80 < 6u32)) {
					v67 = v80;
					continue 'l4;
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

/// `clif_t_hop`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e42c064712dd78e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v8: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	v0 = k;
	v7 = add_r(splat(a3 as u32), a4);
	v8 = a3.wrapping_add(1u32);
	v10 = clt_r(v7, splat(v8 as u32));
	v11 = bic_r(v0, v10);
	v12 = bsl_r(v11, v7, splat(v8 as u32));
	v17 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v19 = clt_r(v12, splat(v17 as u32));
	v20 = bic_r(v0, v19);
	v21 = bsl_r(v20, splat(v17 as u32), v12);
	v23 = clt_r(v21, splat(v8 as u32));
	v24 = bic_r(v0, v23);
	return bsl_r(v24, v21, splat(v8 as u32));
}

