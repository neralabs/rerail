//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `ic_lower_bound`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i47ddfe7f0e6a123e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v1 = k;
	v7 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	(v9, v10, v11) = (v1, splat(0u32 as u32), splat(v7 as u32));
	'l1: loop {
		v12 = any(&v9);
		if v12 {
			v15 = clt_r(v10, v11);
			v16 = and_r(v9, v15);
			v17 = any(&v16);
			if v17 {
				v22 = add_r(v10, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v11, v10).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v23 = i6180fab764616ef5(cx, fp.wrapping_add(2048), v16, a0, v22);
				v25 = lt64s(v23, a1);
				v26 = and_r(v16, v25);
				v27 = bic_r(v16, v25);
				v29 = bsl_r(v26, add_r(v22, splat(1u32 as u32)), v10);
				v30 = bsl_r(v27, v22, v11);
				(v9, v10, v11) = (v16, v29, v30);
				continue 'l1;
			} else {
				return v10;
			}
		} else {
			return v10;
		}
	}
}

/// `clif_f16_parent`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i47e3355cd8dba0c7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v13: u32;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v23: R<2>;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v13 = 0u32;
	v14 = i212d935f469aa6d5(cx, fp.wrapping_add(2048), v3, a0, a1, a2, a3);
	(v16, v17, v18, v19, v20) = (v3, v14, splat(0u32 as u32), splat(v13 as u32), v9);
	'l1: loop {
		'b6: {
			v21 = any(&v16);
			if v21 {
				v30 = ne64(and_r(v17, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
				v31 = and_r(v16, v30);
				v32 = any(&v31);
				if v32 {
					v36 = cge_r(v18, splat(8u32 as u32));
					v37 = and_r(v31, v36);
					v38 = bsl_r(v37, splat(4294967295u32 as u32), v19);
					v39 = orr_r(v20, v37);
					v40 = bic_r(v31, v39);
					v41 = any(&v40);
					if v41 {
						v45 = bsl_r(v40, add_r(v18, splat(1u32 as u32)), v18);
						v47 = i9292418a496f7ee4(cx, fp.wrapping_add(2048), v40, a0, splat64(a1 as u64), a2, (lo::<2, 4>(v17)));
						v48 = bsl_w(v40, v47, v17);
						(v16, v17, v18, v19, v20) = (v40, v48, v45, v38, v39);
						continue 'l1;
					} else {
						(v16, v17, v18, v19, v20) = (v40, v17, v18, v38, v39);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v23 = bic_r(v3, v20);
		return bsl_r(v23, (lo::<2, 4>(v17)), v19);
	}
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i48081819c1b1b6a8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i5a2c6d90c3b09748(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i7bd969021103a395(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `consolidate_header`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i48166c59ff5ddeb6(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	if549a433d971e642(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ch_pv_kind`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i481f256c10a60880(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v8: i64;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v28: i64;
	let mut v31: R<2>;
	let mut v32: i64;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v8 = 0i64;
		v11 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v12 = ceq_r(a3, splat(4294967294u32 as u32));
		v13 = v12;
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			v17 = i4200e37bbee83176(cx, fp.wrapping_add(9728), v14, a0, a1, a3);
			v18 = bsl_r(v14, v17, v12);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v12;
			break 'b3;
		}
	}
	'b6: {
		v22 = v21;
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v27 = (((a1.wrapping_add(416u64) as u64)) as *const u32).read_unaligned();
			v28 = (v27 as i64);
			(v31, v32) = (v23, v28);
			break 'b6;
		} else {
			(v31, v32) = (v6, v8);
			break 'b6;
		}
	}
	'b9: {
		v33 = bic_r(v1, v31);
		v34 = any(&v33);
		if v34 {
			v36 = i99e1724416cc1857(cx, fp.wrapping_add(9728), v33, a0, v11, a3, 4u32);
			v37 = bsl_w(v33, v36, splat64(v32 as u64));
			v40 = v37;
			break 'b9;
		} else {
			v40 = splat64(v32 as u64);
			break 'b9;
		}
	}
	return v40;
}

/// `wv_step`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i48474b212a89be33(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v29: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: u32;
	v2 = k;
	v12 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, 0u32, v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(splat(v25 as u32), a2);
				v34 = and_r(v31, clt_r(splat(v25 as u32), v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v50 = v25.wrapping_add(1u32);
						(v24, v25, v26) = (v35, v50, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `wave_retract_scan_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i485c1bf24d09955f(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v10: R<2>;
	let mut v41: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v70: R<4>;
	let mut v71: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v107: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: bool;
	let mut v143: u32;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v155: u32;
	let mut v149: bool;
	let mut v151: R<2>;
	let mut v161: u32;
	let mut v163: u32;
	let mut v233: R<2>;
	let mut v234: u32;
	let mut v235: R<4>;
	let mut v238: R<4>;
	let mut v236: bool;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v166: u32;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v462: u64;
	let mut v463: u64;
	let mut v167: u32;
	let mut v172: u64;
	let mut v173: u32;
	let mut v179: u32;
	let mut v180: bool;
	let mut v244: R<2>;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v248: u32;
	let mut v316: R<4>;
	let mut v199: u32;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v267: bool;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v275: u32;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v454: u32;
	let mut v210: u32;
	let mut v306: u32;
	let mut v281: u32;
	let mut v336: u32;
	let mut v337: u64;
	let mut v338: u32;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v223: u32;
	let mut v282: bool;
	let mut v346: R<2>;
	let mut v347: u32;
	let mut v348: R<2>;
	let mut v349: R<4>;
	let mut v288: R<2>;
	let mut v286: R<2>;
	let mut v350: bool;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v294: R<2>;
	let mut v361: R<2>;
	let mut v362: R<4>;
	let mut v300: R<2>;
	let mut v298: R<2>;
	let mut v354: R<2>;
	let mut v355: u32;
	let mut v356: R<2>;
	let mut v357: R<4>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v358: u32;
	let mut v446: u32;
	let mut v371: R<2>;
	let mut v372: R<4>;
	let mut v377: bool;
	let mut v373: R<2>;
	let mut v374: bool;
	let mut v379: u32;
	let mut v385: u32;
	let mut v386: bool;
	let mut v387: bool;
	let mut v438: u32;
	let mut v394: R<2>;
	let mut v392: R<2>;
	let mut v395: bool;
	let mut v398: R<2>;
	let mut v403: R<2>;
	let mut v401: i32;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: bool;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v436: R<4>;
	v10 = k;
	v41 = R([vdupq_n_u32(0); 2]);
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(41472);
	i9c8e94a77e689ade(cx, fp.wrapping_add(24576), v10, v66.wrapping_sub(v67));
	v70 = fla((fp as u64).wrapping_add(7936), 176);
	v71 = (l64(v70)[first(&v10) & 7] as u64);
	core::ptr::copy((v71 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v73 = ia215259217eebe44(cx, fp.wrapping_add(24576), v10, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = i6506bd37c82c5674(cx, fp.wrapping_add(24576), v10, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v64) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v94 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v95 = (v94 != 0u32);
			if v95 {
				v102 = v95;
				break 'b5;
			} else {
				v99 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v100 = (v99 != 0u32);
				v102 = v100;
				break 'b5;
			}
		}
		if v102 {
			return ;
		} else {
			v107 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v112 = (((v91.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v107, splat(v112 as u32));
			v115 = and_r(v10, v114);
			v116 = bic_r(v10, v115);
			v117 = any(&v116);
			if v117 {
				v120 = cne_r(v107, splat(0u32 as u32));
				v121 = and_r(v116, v120);
				v122 = orr_r(v115, v121);
				v123 = bic_r(v116, v122);
				v124 = any(&v123);
				if v124 {
					'b16: {
						v128 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v129 = if4d177b29973b08b(cx, fp.wrapping_add(24576), v123, v66, v128);
						v131 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v132 = if4d177b29973b08b(cx, fp.wrapping_add(24576), v123, v66, v131);
						v134 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v136 = (((v84.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v138 = (((v132.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v139 = (v136 == 4u32);
						if v139 {
							'b17: {
								v143 = (((v132.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v143 == 0u32)) {
									break 'b17;
								} else {
									v155 = (((v132.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
									if ((v155 != 0u32)) {
										break 'b17;
									} else {
										if v124 {
											v161 = (((v132.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
											v163 = (((v132.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
											if v124 {
												if ((0u32 < v138)) {
													v166 = 0u32;
													'l36: loop {
														'b67: {
															'b47: {
																v167 = 8u32.wrapping_mul(v166);
																v172 = v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v167.wrapping_add(5u32))) as u64)));
																v173 = (((v172 as u64)) as *const u32).read_unaligned();
																v179 = (((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v167.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v180 = (v179 != 0u32);
																if ((v161 == 1u32)) {
																	if ((v173 == 1u32)) {
																		v199 = (((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v167.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v199 == v163)) {
																			'b76: {
																				if ((!v180)) {
																					v210 = 5u32;
																					break 'b76;
																				} else {
																					if ((4294967295u32.wrapping_sub(v179) <= v163)) {
																						v210 = 2u32;
																						break 'b76;
																					} else {
																						v210 = 7u32;
																						break 'b76;
																					}
																				}
																			}
																			(((v172 as u64)) as *mut u32).write_unaligned(v210);
																			break 'b67;
																		} else {
																			break 'b47;
																		}
																	} else {
																		break 'b47;
																	}
																} else {
																	break 'b47;
																}
															}
															if ((v161 == 2u32)) {
																if ((v173 == 3u32)) {
																	if v180 {
																		(((v172 as u64)) as *mut u32).write_unaligned(6u32);
																		break 'b67;
																	} else {
																		break 'b67;
																	}
																} else {
																	break 'b67;
																}
															} else {
																break 'b67;
															}
														}
														if v124 {
															v223 = v166.wrapping_add(1u32);
															if v124 {
																if ((v223 < v138)) {
																	v166 = v223;
																	continue 'l36;
																} else {
																	(v147, v148) = (v123, v122);
																	break 'b16;
																}
															} else {
																(v147, v148) = (v123, v122);
																break 'b16;
															}
														} else {
															(v147, v148) = (v123, v122);
															break 'b16;
														}
													}
												} else {
													(v147, v148) = (v123, v122);
													break 'b16;
												}
											} else {
												(v147, v148) = (v123, v122);
												break 'b16;
											}
										} else {
											(v147, v148) = (v123, v122);
											break 'b16;
										}
									}
								}
							}
							v151 = orr_r(v122, v123);
							(v147, v148) = (v41, v151);
							break 'b16;
						} else {
							(v147, v148) = (v123, v122);
							break 'b16;
						}
					}
					v149 = any(&v147);
					if v149 {
						'b29: {
							if v149 {
								(v233, v234, v235) = (v147, 0u32, splat64(0u64 as u64));
								'l28: loop {
									'b39: {
										v236 = any(&v233);
										if v236 {
											if ((0u32 < v138)) {
												(v244, v245, v246, v247) = (v233, 0u32, splat(0u32 as u32), splat(0u32 as u32));
												'l42: loop {
													'b57: {
														v248 = i039ec1d99249202a(cx, fp.wrapping_add(24576), v244, v129, v132, v245, v134, v136);
														if ((v248 != v234)) {
															(v261, v262) = (v246, v247);
															break 'b57;
														} else {
															v267 = any(&v244);
															if v267 {
																'b85: {
																	v275 = (((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v245).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((v275 != 6u32)) {
																		v281 = 1u32;
																		break 'b85;
																	} else {
																		v281 = 0u32;
																		break 'b85;
																	}
																}
																'b99: {
																	v282 = (v275 == 6u32);
																	if v282 {
																		v288 = splat(if v282 { u32::MAX } else { 0 });
																		break 'b99;
																	} else {
																		v286 = bsl_r(v244, splat(if ((v275 == 7u32)) { u32::MAX } else { 0 }), splat(if v282 { u32::MAX } else { 0 }));
																		v288 = v286;
																		break 'b99;
																	}
																}
																'b107: {
																	v289 = v288;
																	v290 = bic_r(v244, v289);
																	v294 = bsl_r(v244, add_r(v246, add_r(splat(v281 as u32), bsl_r(v290, splat(0u32 as u32), splat(1u32 as u32)))), v246);
																	if v282 {
																		v300 = splat(if v282 { u32::MAX } else { 0 });
																		break 'b107;
																	} else {
																		v298 = bsl_r(v244, splat(if ((v275 == 7u32)) { u32::MAX } else { 0 }), splat(if v282 { u32::MAX } else { 0 }));
																		v300 = v298;
																		break 'b107;
																	}
																}
																v301 = v300;
																v302 = and_r(v244, v301);
																v304 = bsl_r(v302, add_r(v247, splat(1u32 as u32)), v247);
																(v261, v262) = (v294, v304);
																break 'b57;
															} else {
																(v261, v262) = (v246, v247);
																break 'b57;
															}
														}
													}
													v263 = bic_r(v244, v148);
													v264 = any(&v263);
													if v264 {
														v306 = v245.wrapping_add(1u32);
														if v264 {
															if ((v306 < v138)) {
																(v244, v245, v246, v247) = (v263, v306, v261, v262);
																continue 'l42;
															} else {
																(v251, v252) = (v262, v261);
																break 'b39;
															}
														} else {
															(v251, v252) = (v262, v261);
															break 'b39;
														}
													} else {
														(v251, v252) = (v262, v261);
														break 'b39;
													}
												}
											} else {
												(v251, v252) = (splat(0u32 as u32), splat(0u32 as u32));
												break 'b39;
											}
										} else {
											(v251, v252) = (splat(0u32 as u32), splat(0u32 as u32));
											break 'b39;
										}
									}
									'b52: {
										v253 = bic_r(v233, v148);
										v254 = any(&v253);
										if v254 {
											'b60: {
												if v139 {
													(((v132.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v234)) as u64))) as u64)) as *mut u32).write_unaligned((words2(v251)[last(&v253)] as u32));
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v326 = ceq_r(v252, splat(0u32 as u32));
											v327 = and_r(v253, v326);
											v328 = bic_r(v253, v327);
											v329 = bic_r(v328, v148);
											v330 = any(&v329);
											if v330 {
												v336 = (((v81.wrapping_add((((2u32.wrapping_add(v234) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v337 = if4d177b29973b08b(cx, fp.wrapping_add(24576), v329, v66, v336);
												v338 = (words2(v252)[first(&v329) & 7] as u32);
												v339 = i2598c9b8a6dd6c13(cx, fp.wrapping_add(24576), v329, v337, v338);
												v341 = ceq_r(v339, splat(4294967295u32 as u32));
												v342 = bic_r(v329, v341);
												v343 = bsl_r(v342, v339, splat(268435455u32 as u32));
												if v330 {
													(v346, v347, v348, v349) = (v329, 0u32, v343, v235);
													'l96: loop {
														'b106: {
															v350 = any(&v346);
															if v350 {
																if ((0u32 < v138)) {
																	(v354, v355, v356, v357) = (v346, 0u32, v348, v349);
																	'l108: loop {
																		'b115: {
																			v358 = i039ec1d99249202a(cx, fp.wrapping_add(24576), v354, v129, v132, v355, v134, v136);
																			if ((v358 != v234)) {
																				(v371, v372) = (v356, v357);
																				break 'b115;
																			} else {
																				v377 = any(&v354);
																				if v377 {
																					'b126: {
																						v379 = 8u32.wrapping_mul(v355);
																						v385 = (((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v379.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																						v386 = (v385 != 6u32);
																						v387 = (v385 == 6u32);
																						if v387 {
																							v394 = splat(if v387 { u32::MAX } else { 0 });
																							break 'b126;
																						} else {
																							v392 = bsl_r(v354, splat(if ((v385 == 7u32)) { u32::MAX } else { 0 }), splat(if v387 { u32::MAX } else { 0 }));
																							v394 = v392;
																							break 'b126;
																						}
																					}
																					'b131: {
																						v395 = (v347 != 0u32);
																						if v395 {
																							v398 = and_r(ceq_r(v394, R([vdupq_n_u32(0); 2])), splat(1));
																							v403 = v398;
																							break 'b131;
																						} else {
																							v401 = (((!v386)) as i32);
																							v403 = splat(v401 as u32);
																							break 'b131;
																						}
																					}
																					v405 = cne_r(v403, R([vdupq_n_u32(0); 2]));
																					v406 = and_r(v354, v405);
																					v407 = bic_r(v354, v406);
																					v408 = bic_r(v407, v148);
																					v409 = any(&v408);
																					if v409 {
																						'b139: {
																							'b138: {
																								if v395 {
																									if v386 {
																										(((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v379.wrapping_add(6u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v356)[last(&v408)] as u32));
																										break 'b139;
																									} else {
																										break 'b138;
																									}
																								} else {
																									break 'b138;
																								}
																							}
																							(((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v379.wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v356)[last(&v408)] as u32));
																							break 'b139;
																						}
																						v431 = cne_r(v356, splat(268435455u32 as u32));
																						v432 = and_r(v408, v431);
																						v434 = bsl_r(v432, add_r(v356, splat(1u32 as u32)), v356);
																						v436 = bsl_w(v432, add64(v357, splat64(1u64 as u64)), v357);
																						(v371, v372) = (v434, v436);
																						break 'b115;
																					} else {
																						(v371, v372) = (v356, v357);
																						break 'b115;
																					}
																				} else {
																					(v371, v372) = (v356, v357);
																					break 'b115;
																				}
																			}
																		}
																		v373 = bic_r(v354, v148);
																		v374 = any(&v373);
																		if v374 {
																			v438 = v355.wrapping_add(1u32);
																			if v374 {
																				if ((v438 < v138)) {
																					(v354, v355, v356, v357) = (v373, v438, v371, v372);
																					continue 'l108;
																				} else {
																					(v361, v362) = (v371, v372);
																					break 'b106;
																				}
																			} else {
																				(v361, v362) = (v371, v372);
																				break 'b106;
																			}
																		} else {
																			(v361, v362) = (v371, v372);
																			break 'b106;
																		}
																	}
																} else {
																	(v361, v362) = (v348, v349);
																	break 'b106;
																}
															} else {
																(v361, v362) = (v348, v349);
																break 'b106;
															}
														}
														v363 = bic_r(v346, v148);
														v364 = any(&v363);
														if v364 {
															v446 = v347.wrapping_add(1u32);
															if v364 {
																if ((v446 < 2u32)) {
																	(v346, v347, v348, v349) = (v363, v446, v361, v362);
																	continue 'l96;
																} else {
																	v316 = v362;
																	break 'b52;
																}
															} else {
																v316 = v362;
																break 'b52;
															}
														} else {
															v316 = v362;
															break 'b52;
														}
													}
												} else {
													v316 = v235;
													break 'b52;
												}
											} else {
												v316 = v235;
												break 'b52;
											}
										} else {
											v316 = v235;
											break 'b52;
										}
									}
									if v254 {
										v454 = v234.wrapping_add(1u32);
										if v254 {
											if ((v454 < 8u32)) {
												(v233, v234, v235) = (v253, v454, v316);
												continue 'l28;
											} else {
												v238 = v316;
												break 'b29;
											}
										} else {
											v238 = v316;
											break 'b29;
										}
									} else {
										v238 = v316;
										break 'b29;
									}
								}
							} else {
								v238 = splat64(0u64 as u64);
								break 'b29;
							}
						}
						v239 = bic_r(v147, v148);
						v240 = any(&v239);
						if v240 {
							v462 = v132.wrapping_add(344u64);
							v463 = (((v462 as u64)) as *const u64).read_unaligned();
							(((v462 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v463 as u64), v238))[last(&v239)] as u64));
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
	}
}

/// `probe_open_within`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i487b177c95e3184a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) -> bool {
	let mut v10: R<2>;
	let mut v16: R<2>;
	let mut v38: bool;
	let mut v40: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u32;
	let mut v59: bool;
	let mut v56: u32;
	let mut v57: bool;
	let mut v68: bool;
	let mut v71: bool;
	let mut v74: u8;
	let mut v75: u32;
	let mut v77: u64;
	let mut v81: bool;
	let mut v84: bool;
	let mut v61: u32;
	let mut v65: u32;
	let mut v62: u32;
	let mut v63: bool;
	let mut v88: bool;
	let mut v91: bool;
	let mut v94: bool;
	let mut v119: u8;
	let mut v120: u32;
	let mut v121: u32;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v243: u32;
	let mut v241: u32;
	let mut v98: u8;
	let mut v99: u32;
	let mut v101: u64;
	let mut v107: bool;
	let mut v110: bool;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v246: R<2>;
	let mut v247: u32;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v155: bool;
	let mut v250: u64;
	let mut v252: u32;
	let mut v253: bool;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v263: u32;
	let mut v265: bool;
	let mut v268: bool;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v270: u64;
	let mut v274: u16;
	let mut v275: u32;
	let mut v276: u32;
	let mut v278: bool;
	let mut v281: bool;
	let mut v189: R<2>;
	let mut v190: u32;
	let mut v191: R<4>;
	let mut v193: i64;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v206: bool;
	let mut v282: bool;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v305: bool;
	let mut v225: R<2>;
	let mut v226: u32;
	let mut v227: R<4>;
	let mut v229: i64;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v311: bool;
	let mut v314: bool;
	let mut v306: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v332: bool;
	let mut v284: R<2>;
	let mut v285: u32;
	let mut v286: bool;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v287: u64;
	let mut v291: u16;
	let mut v292: u32;
	let mut v294: u64;
	let mut v301: bool;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v459: u32;
	let mut v346: i64;
	let mut v350: u32;
	let mut v351: u64;
	let mut v352: u32;
	let mut v355: i64;
	let mut v358: i32;
	let mut v366: u64;
	let mut v370: u32;
	let mut v318: u32;
	let mut v373: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v376: u32;
	let mut v377: u32;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v321: bool;
	let mut v382: bool;
	let mut v324: bool;
	let mut v327: bool;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v394: R<2>;
	let mut v396: u64;
	let mut v398: u32;
	let mut v400: R<2>;
	let mut v403: R<2>;
	let mut v404: u32;
	let mut v405: R<4>;
	let mut v407: i64;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v435: R<2>;
	let mut v437: u64;
	let mut v439: u32;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v445: u32;
	let mut v446: R<4>;
	let mut v448: i64;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v424: bool;
	let mut v425: R<2>;
	'b3: {
		v10 = k;
		v16 = R([vdupq_n_u32(0); 2]);
		v38 = false;
		v40 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v42 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v44 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v46 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v48 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v49 = (((a1 as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(360u64);
		v51 = (((v50 as u64)) as *const u32).read_unaligned();
		if ((v51 == 4294967295u32)) {
			v59 = false;
			break 'b3;
		} else {
			'b6: {
				v56 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
				v57 = (0u32 < v56);
				if v57 {
					v68 = (0u32 < v40);
					v71 = v68;
					break 'b6;
				} else {
					v71 = v57;
					break 'b6;
				}
			}
			'b9: {
				if v71 {
					v74 = (((v42.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
					v75 = (v74 as u32);
					v77 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v81 = (v75 == ((((v77.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
					v84 = v81;
					break 'b9;
				} else {
					v84 = v71;
					break 'b9;
				}
			}
			'b13: {
				if v84 {
					v61 = 0u32;
					'l12: loop {
						v62 = v61.wrapping_add(1u32);
						v63 = any(&v10);
						if v63 {
							'b23: {
								v88 = (v62 < v56);
								if v88 {
									v91 = (v62 < v40);
									v94 = v91;
									break 'b23;
								} else {
									v94 = v88;
									break 'b23;
								}
							}
							'b32: {
								if v94 {
									v98 = (((v42.wrapping_add(((v62 as u64))) as u64)) as *const u8).read_unaligned();
									v99 = (v98 as u32);
									v101 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v107 = (v99 == ((((v101.wrapping_shr(((4u32.wrapping_mul(v62) as u64)) as u32) as u32)) & 15u32)));
									v110 = v107;
									break 'b32;
								} else {
									v110 = v94;
									break 'b32;
								}
							}
							if v110 {
								v61 = v62;
								continue 'l12;
							} else {
								v65 = v62;
								break 'b13;
							}
						} else {
							v65 = v62;
							break 'b13;
						}
					}
				} else {
					v65 = 0u32;
					break 'b13;
				}
			}
			'b22: {
				if ((v65 == v56)) {
					if ((v56 < v40)) {
						v119 = (((v42.wrapping_add(((v56 as u64))) as u64)) as *const u8).read_unaligned();
						v120 = (v119 as u32);
						v121 = (((v50 as u64)) as *const u32).read_unaligned();
						if ((v120 == v121)) {
							(v128, v129, v130) = (v10, splat(v44 as u32), splat(v46 as u32));
							'l30: loop {
								'b41: {
									v131 = any(&v128);
									if v131 {
										v134 = clt_r(v129, v130);
										v135 = and_r(v128, v134);
										v136 = any(&v135);
										if v136 {
											v141 = add_r(v129, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v130, v129).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
											v142 = i64dbaadb5da408bb(cx, fp.wrapping_add(6144), v135, a0, a1, v141, splat(v56 as u32));
											v144 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v142.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
											v145 = and_r(v135, v144);
											v146 = bic_r(v135, v144);
											v148 = bsl_r(v145, add_r(v141, splat(1u32 as u32)), v129);
											v149 = bsl_r(v146, v141, v130);
											(v128, v129, v130) = (v135, v148, v149);
											continue 'l30;
										} else {
											(v152, v153, v154) = (v10, v129, splat(v46 as u32));
											break 'b41;
										}
									} else {
										(v152, v153, v154) = (v10, v129, splat(v46 as u32));
										break 'b41;
									}
								}
								'l41: loop {
									'b50: {
										v155 = any(&v152);
										if v155 {
											v158 = clt_r(v153, v154);
											v159 = and_r(v152, v158);
											v160 = any(&v159);
											if v160 {
												v165 = add_r(v153, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v154, v153).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
												v166 = i64dbaadb5da408bb(cx, fp.wrapping_add(6144), v159, a0, a1, v165, splat(v56 as u32));
												v168 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v166.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v169 = and_r(v159, v168);
												v170 = bic_r(v159, v168);
												v172 = bsl_r(v169, add_r(v165, splat(1u32 as u32)), v153);
												v173 = bsl_r(v170, v165, v154);
												(v152, v153, v154) = (v159, v172, v173);
												continue 'l41;
											} else {
												(v176, v177, v178) = (v10, v129, v153);
												break 'b50;
											}
										} else {
											(v176, v177, v178) = (v10, v129, v153);
											break 'b50;
										}
									}
									'l50: loop {
										'b58: {
											v179 = any(&v176);
											if v179 {
												v182 = clt_r(v177, v178);
												v183 = and_r(v176, v182);
												v184 = any(&v183);
												if v184 {
													v189 = add_r(v177, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v178, v177).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
													v190 = (((v50 as u64)) as *const u32).read_unaligned();
													v191 = if0f28180e34ed732(cx, fp.wrapping_add(6144), v183, a1, v189, splat(v190 as u32));
													v193 = (((a0.wrapping_add(368u64) as u64)) as *const i64).read_unaligned();
													v195 = lt64s(v191, splat64(v193 as u64));
													v196 = and_r(v183, v195);
													v197 = bic_r(v183, v195);
													v199 = bsl_r(v196, add_r(v189, splat(1u32 as u32)), v177);
													v200 = bsl_r(v197, v189, v178);
													(v176, v177, v178) = (v183, v199, v200);
													continue 'l50;
												} else {
													(v203, v204, v205) = (v10, v177, v153);
													break 'b58;
												}
											} else {
												(v203, v204, v205) = (v10, v177, v153);
												break 'b58;
											}
										}
										'l58: loop {
											'b66: {
												v206 = any(&v203);
												if v206 {
													v218 = clt_r(v204, v205);
													v219 = and_r(v203, v218);
													v220 = any(&v219);
													if v220 {
														v225 = add_r(v204, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v205, v204).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
														v226 = (((v50 as u64)) as *const u32).read_unaligned();
														v227 = if0f28180e34ed732(cx, fp.wrapping_add(6144), v219, a1, v225, splat(v226 as u32));
														v229 = (((a0.wrapping_add(376u64) as u64)) as *const i64).read_unaligned();
														v231 = ge64s(splat64(v229 as u64), v227);
														v232 = and_r(v219, v231);
														v233 = bic_r(v219, v231);
														v235 = bsl_r(v232, add_r(v225, splat(1u32 as u32)), v204);
														v236 = bsl_r(v233, v225, v205);
														(v203, v204, v205) = (v219, v235, v236);
														continue 'l58;
													} else {
														break 'b66;
													}
												} else {
													break 'b66;
												}
											}
											(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
											(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(v56);
											(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words2(v177)[last(&v10)] as u32));
											(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words2(v204)[last(&v10)] as u32));
											v59 = true;
											break 'b3;
										}
									}
								}
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				} else {
					break 'b22;
				}
			}
			'b31: {
				if v48 {
					v243 = 0u32;
					break 'b31;
				} else {
					v241 = (((v49.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v243 = v241;
					break 'b31;
				}
			}
			'b43: {
				if ((0u32 < v243)) {
					(v246, v247, v248, v249) = (v10, 0u32, v16, v38);
					'l42: loop {
						'b51: {
							v250 = ia9a44d6e349543dd(cx, fp.wrapping_add(6144), v246, a1, v247);
							v252 = (((base_on(&v246, (v250.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
							v253 = (v252 == 2u32);
							if v253 {
								v263 = (((base_on(&v246, (v250.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v265 = if any(&v246) { ((v263 > v56)) } else { v253 };
								v268 = v265;
								break 'b51;
							} else {
								v268 = v253;
								break 'b51;
							}
						}
						'b59: {
							if v268 {
								v270 = v250.wrapping_add(8u64);
								v274 = (((base_on(&v246, (v270.wrapping_add(((2u32.wrapping_mul(v56) as u64))) as u64)) as u64)) as *const u16).read_unaligned();
								v275 = (v274 as u32);
								v276 = (((base_on(&v246, (v50 as u64)) as u64)) as *const u32).read_unaligned();
								v278 = if any(&v246) { ((v275 == v276)) } else { v268 };
								v281 = v278;
								break 'b59;
							} else {
								v281 = v268;
								break 'b59;
							}
						}
						'b69: {
							v282 = any(&v246);
							if v282 {
								'b70: {
									if v57 {
										v311 = if any(&v246) { v281 } else { v57 };
										v314 = v311;
										break 'b70;
									} else {
										v314 = v57;
										break 'b70;
									}
								}
								if v314 {
									(v284, v285, v286) = (v246, 0u32, v281);
									'l78: loop {
										v287 = v250.wrapping_add(8u64);
										v291 = (((base_on(&v284, (v287.wrapping_add(((2u32.wrapping_mul(v285) as u64))) as u64)) as u64)) as *const u16).read_unaligned();
										v292 = (v291 as u32);
										v294 = (((base_on(&v284, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
										v301 = if any(&v284) { ((v292 == ((((v294.wrapping_shr(((4u32.wrapping_mul(v285) as u64)) as u32) as u32)) & 15u32)))) } else { v286 };
										v302 = bic_r(v284, v248);
										v303 = any(&v302);
										if v303 {
											v318 = v285.wrapping_add(1u32);
											if v303 {
												'b97: {
													v321 = (v318 < v56);
													if v321 {
														v324 = if any(&v302) { v301 } else { v321 };
														v327 = v324;
														break 'b97;
													} else {
														v327 = v321;
														break 'b97;
													}
												}
												if v327 {
													(v284, v285, v286) = (v302, v318, v301);
													continue 'l78;
												} else {
													v305 = v301;
													break 'b69;
												}
											} else {
												v305 = v301;
												break 'b69;
											}
										} else {
											v305 = v301;
											break 'b69;
										}
									}
								} else {
									v305 = v281;
									break 'b69;
								}
							} else {
								v305 = v281;
								break 'b69;
							}
						}
						'b75: {
							v306 = bic_r(v246, v248);
							if ((!v305)) {
								(v334, v335) = (v248, v249);
								break 'b75;
							} else {
								v332 = any(&v306);
								if v332 {
									'b87: {
										(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(4u32);
										if ((v56 != 0u32)) {
											i37829b0b35cbe62d(cx, fp.wrapping_add(6144), v306, a0, v250);
											break 'b87;
										} else {
											v346 = (v250 as i64);
											v350 = (v346.wrapping_sub(((v49 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
											v351 = a0.wrapping_add(340u64);
											v352 = v350.wrapping_add(40u32);
											v355 = (((v352 & ((!3u32)))) as i64);
											v358 = (((v49.wrapping_add(((v352 as u64))) as u64)) as *const i32).read_unaligned();
											(((v351 as u64)) as *mut u32).write_unaligned(((v355.wrapping_add((((v358 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
											(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(0u32);
											v366 = a0.wrapping_add(332u64);
											v370 = (((v49.wrapping_add(((v352.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											(((v366 as u64)) as *mut u32).write_unaligned(v370);
											break 'b87;
										}
									}
									v373 = a0.wrapping_add(328u64);
									v374 = (((v373 as u64)) as *const u32).read_unaligned();
									v375 = a0.wrapping_add(332u64);
									v376 = (((v375 as u64)) as *const u32).read_unaligned();
									v377 = (((v375 as u64)) as *const u32).read_unaligned();
									(v379, v380, v381) = (v306, splat(v374 as u32), splat(v376 as u32));
									'l92: loop {
										'b100: {
											v382 = any(&v379);
											if v382 {
												v387 = clt_r(v380, v381);
												v388 = and_r(v379, v387);
												v389 = any(&v388);
												if v389 {
													v394 = add_r(v380, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v381, v380).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
													v396 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
													v398 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
													v400 = add_r(splat(v398 as u32), mul_r(splat(4u32 as u32), v394));
													v403 = ld_u32((0u64.wrapping_add((v396 as u64))) as *const u8, ix_on(v388, v400), 1);
													v404 = (((v50 as u64)) as *const u32).read_unaligned();
													v405 = i44e643b17bd4521f(cx, fp.wrapping_add(6144), v388, a1, v403, v404);
													v407 = (((a0.wrapping_add(368u64) as u64)) as *const i64).read_unaligned();
													v409 = lt64s(v405, splat64(v407 as u64));
													v410 = and_r(v388, v409);
													v411 = bic_r(v388, v409);
													v413 = bsl_r(v410, add_r(v394, splat(1u32 as u32)), v380);
													v414 = bsl_r(v411, v394, v381);
													v415 = bic_r(v388, v248);
													(v379, v380, v381) = (v415, v413, v414);
													continue 'l92;
												} else {
													break 'b100;
												}
											} else {
												break 'b100;
											}
										}
										(((v373 as u64)) as *mut u32).write_unaligned((words2(v380)[last(&v306)] as u32));
										(v418, v419, v420) = (v306, v380, splat(v377 as u32));
										'l103: loop {
											'b108: {
												v421 = any(&v418);
												if v421 {
													v428 = clt_r(v419, v420);
													v429 = and_r(v418, v428);
													v430 = any(&v429);
													if v430 {
														v435 = add_r(v419, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v420, v419).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
														v437 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
														v439 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
														v441 = add_r(splat(v439 as u32), mul_r(splat(4u32 as u32), v435));
														v444 = ld_u32((0u64.wrapping_add((v437 as u64))) as *const u8, ix_on(v429, v441), 1);
														v445 = (((v50 as u64)) as *const u32).read_unaligned();
														v446 = i44e643b17bd4521f(cx, fp.wrapping_add(6144), v429, a1, v444, v445);
														v448 = (((a0.wrapping_add(376u64) as u64)) as *const i64).read_unaligned();
														v450 = ge64s(splat64(v448 as u64), v446);
														v451 = and_r(v429, v450);
														v452 = bic_r(v429, v450);
														v454 = bsl_r(v451, add_r(v435, splat(1u32 as u32)), v419);
														v455 = bsl_r(v452, v435, v420);
														v456 = bic_r(v429, v248);
														(v418, v419, v420) = (v456, v454, v455);
														continue 'l103;
													} else {
														break 'b108;
													}
												} else {
													break 'b108;
												}
											}
											(((v375 as u64)) as *mut u32).write_unaligned((words2(v419)[last(&v306)] as u32));
											v424 = if any(&v306) { true } else { v249 };
											v425 = orr_r(v248, v306);
											(v334, v335) = (v425, v424);
											break 'b75;
										}
									}
								} else {
									(v334, v335) = (v248, v249);
									break 'b75;
								}
							}
						}
						v336 = bic_r(v246, v334);
						v337 = any(&v336);
						if v337 {
							v459 = v247.wrapping_add(1u32);
							if v337 {
								if ((v459 < v243)) {
									(v246, v247, v248, v249) = (v336, v459, v334, v335);
									continue 'l42;
								} else {
									(v255, v256) = (v334, v335);
									break 'b43;
								}
							} else {
								(v255, v256) = (v334, v335);
								break 'b43;
							}
						} else {
							(v255, v256) = (v334, v335);
							break 'b43;
						}
					}
				} else {
					(v255, v256) = (v16, v38);
					break 'b43;
				}
			}
			v257 = bic_r(v10, v255);
			v258 = if any(&v257) { false } else { v256 };
			v59 = v258;
			break 'b3;
		}
	}
	return v59;
}

/// `wave_retract_write_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i489f383453d6ad86(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = if4d177b29973b08b(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `runs_net_at`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i48c2111c1d6eb8ea(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v21: R<2>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64_o(add64(a0, splat64(624u64 as u64)), v1);
			v14 = add64(a0, v12);
			v18 = { let mut b = bits(&v1); let mut o = [0; 8]; if b != 0 { let a = l64(add64(v14, mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v19 = v18;
			v23 = v19;
			break 'b3;
		} else {
			v21 = ife7cbc0e779cd77a(cx, fp.wrapping_add(0), v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `claim`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i48e3baca126ce9ef(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v11 = 0u32;
	v15 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v16 = (((v15 as u64)) as *const u32).read_unaligned();
	(v18, v19, v20, v21) = (v1, splat(v16 as u32), splat(v11 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = cat_w(v19, R([vdupq_n_u32(0); 2]));
			v24 = cat_w(sub_r(a3, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
			v25 = add64(v22, v24);
			v27 = and_r(v25, mvn_r(v24));
			v29 = add64(v27, cat_w(a2, R([vdupq_n_u32(0); 2])));
			v31 = lt64(splat64(((4292870144u32 as u64)) as u64), v29);
			v32 = v31;
			v33 = bic_r(v18, v32);
			v34 = any(&v33);
			if v34 {
				v36 = i4226138c877007b4(cx, fp.wrapping_add(3072), v33, a0, a1, v29);
				v38 = bsl_r(v33, ceq_r(v36, R([vdupq_n_u32(0); 2])), v31);
				v41 = v38;
				break 'b4;
			} else {
				v41 = v31;
				break 'b4;
			}
		}
		'b7: {
			v42 = v41;
			v43 = and_r(v18, v42);
			v44 = bsl_r(v43, splat(4294967295u32 as u32), v20);
			v45 = orr_r(v21, v43);
			v46 = bic_r(v18, v45);
			v47 = any(&v46);
			if v47 {
				v49 = lo::<2, 4>(v27);
				v51 = { let mut b = bits(&v46); let mut o = [0; 8]; if b != 0 { let a = [(v15 as u64); 8]; let xs = words2(v19); let ys = words2((lo::<2, 4>(v29))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v53 = ceq_r(v51, v19);
				v54 = and_r(v46, v53);
				v55 = bsl_r(v54, v49, v44);
				v56 = orr_r(v45, v54);
				v57 = bic_r(v46, v56);
				v58 = bsl_r(v57, v51, v19);
				(v61, v62, v63) = (v56, v58, v55);
				break 'b7;
			} else {
				(v61, v62, v63) = (v45, v19, v44);
				break 'b7;
			}
		}
		v64 = bic_r(v18, v61);
		v65 = any(&v64);
		if v65 {
			(v18, v19, v20, v21) = (v64, v62, v63, v61);
			continue 'l1;
		} else {
			return v63;
		}
	}
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i49054f9f38d19005(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v22: u64;
	let mut v16: u32;
	let mut v17: R<4>;
	let mut v20: bool;
	let mut v24: u64;
	let mut v28: u32;
	let mut v32: u64;
	let mut v34: u32;
	let mut v37: bool;
	let mut v39: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	'b3: {
		v4 = k;
		if ((a3 == 0u32)) {
			v14 = (4294967295u32 as u64);
			v22 = v14;
			break 'b3;
		} else {
			v16 = a3.wrapping_sub(1u32);
			v17 = iec9cd846c58d9fbf(cx, fp.wrapping_add(4096), v4, a0, a1, a2, 0u32, v16);
			v20 = (words2(eq64(and_r(v17, splat64(1u64 as u64)), splat64(0u64 as u64)))[first(&v4) & 7] != 0);
			if v20 {
				v24 = (v16 as u64);
				v22 = v24;
				break 'b3;
			} else {
				v28 = (words2((lo::<2, 4>(shr64(v17, (2u64 as u32) % 64))))[first(&v4) & 7] as u32);
				if ((v28.wrapping_sub(1u32) >= a3)) {
					v32 = (4294967295u32 as u64);
					v22 = v32;
					break 'b3;
				} else {
					v34 = a3.wrapping_sub(v28);
					v37 = (words2(ne64(and_r(v17, splat64(2u64 as u64)), splat64(0u64 as u64)))[first(&v4) & 7] != 0);
					if v37 {
						v39 = (v34 as u64);
						v22 = v39;
						break 'b3;
					} else {
						if ((v34 == 0u32)) {
							v43 = (4294967295u32 as u64);
							v22 = v43;
							break 'b3;
						} else {
							v45 = 1u64.wrapping_shl(32u64 as u32);
							v47 = (v45 | ((v34 as u64)));
							v22 = v47;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v22;
}

/// `wave_filter_scan`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i492484e97674ee51(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i746b3d32a6cd8da5(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_place`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i494142298402f578(cx: Cx) {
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
	i6d036a936176c71c(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `wave_seed_open`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4950206a3679ec02(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i1ba1c77d822abd0c(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `seq_val`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4963855e04c6f339(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: i64;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	'b5: {
		v1 = k;
		v9 = 0i64;
		v10 = ie0d4d2312fbc6a7b(cx, fp.wrapping_add(13824), v1, a0, a1, a2);
		v11 = lda_u32(a1, v1);
		v13 = ceq_r(v11, splat(0u32 as u32));
		v14 = and_r(v1, v13);
		v15 = bic_r(v1, v13);
		v16 = any(&v14);
		if v16 {
			'b6: {
				v18 = add64(a1, splat64(8u64 as u64));
				v19 = lda_u32(v18, v14);
				v20 = lda_u32(v18, v14);
				v21 = cge_r(v20, splat(3u32 as u32));
				v22 = v21;
				v23 = and_r(v14, v22);
				v24 = lda_u32(a1, v23);
				v27 = and_r(v21, ceq_r(v24, splat(0u32 as u32)));
				v28 = and_r(v14, v27);
				v29 = bic_r(v14, v27);
				v30 = any(&v28);
				if v30 {
					v37 = lda_u32(add64(a1, splat64(16u64 as u64)), v28);
					v39 = i8739bd84fea7162e(cx, fp.wrapping_add(27648), v28, a0, add_r(v37, a2), splat(0u32 as u32));
					v42 = v39;
					break 'b6;
				} else {
					v42 = splat64(v9 as u64);
					break 'b6;
				}
			}
			v44 = iebadb80471018647(cx, fp.wrapping_add(13824), v14, v19, v10, bsl_w(v29, splat64((0i64 as i64) as u64), v42));
			v33 = v44;
			break 'b5;
		} else {
			v33 = splat64(v9 as u64);
			break 'b5;
		}
	}
	return bsl_w(v15, v10, v33);
}

/// `rr_entry`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i497bae83f47c73af(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v10 = a0.wrapping_add(8u64);
		v11 = (((v10 as u64)) as *const u64).read_unaligned();
		v12 = a0.wrapping_add(40u64);
		v13 = (((v10 as u64)) as *const u64).read_unaligned();
		v14 = i8fd327b59a05c948(cx, fp.wrapping_add(1536), v1, v11, v12, v13, a1);
		v15 = a0.wrapping_add(24u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		v18 = (((v16.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v14 < v18)) {
			v21 = (((v15 as u64)) as *const u64).read_unaligned();
			v26 = (((v21.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v14)) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = 0u32;
			break 'b3;
		}
	}
	return v29;
}

/// `sw_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4994edc55f0d4ba8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) {
	let mut v7: R<2>;
	let mut v53: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v89: u32;
	let mut v93: u32;
	let mut v94: u32;
	let mut v97: u32;
	let mut v100: u32;
	let mut v102: u32;
	let mut v104: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v108: u32;
	let mut v109: bool;
	let mut v113: u32;
	let mut v116: u32;
	let mut v123: u32;
	let mut v121: u32;
	let mut v126: u32;
	let mut v132: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v137: u32;
	let mut v142: u32;
	let mut v147: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v157: u32;
	let mut v162: u32;
	let mut v163: u32;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u64;
	'b3: {
		v7 = k;
		v53 = (((a1.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a1.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v56 = (fp as u64).wrapping_add(11520);
		v57 = (fp as u64).wrapping_add(27136);
		ibfb62eabf996964c(cx, fp.wrapping_add(17408), v7, a1, v56.wrapping_sub(v57));
		v61 = (((v56.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v56.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v56.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v67 = v61.wrapping_add(v63).wrapping_mul(a2);
		v68 = (!63u32);
		v70 = ((383u32 & v68)).wrapping_add(4194304u32);
		v73 = v53.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
		v77 = (v70.wrapping_add(8u32.wrapping_mul(v53)).wrapping_add(63u32) & v68);
		v82 = (v77.wrapping_add(8u32.wrapping_mul(v73.wrapping_add(1u32))).wrapping_add(63u32) & v68);
		v89 = (v82.wrapping_add(16u32.wrapping_mul(24u32.wrapping_mul(v53.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32)))).wrapping_add(63u32) & v68);
		v93 = (v89.wrapping_add(8u32.wrapping_mul(v67)).wrapping_add(63u32) & v68);
		v94 = 4u32.wrapping_mul(v67);
		v97 = (v93.wrapping_add(v94).wrapping_add(63u32) & v68);
		v100 = (v97.wrapping_add(v94).wrapping_add(63u32) & v68);
		v102 = (((v55.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v104 = (((v55.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v105 = a2.wrapping_add(128u32);
		v107 = v105.wrapping_sub(1u32).checked_div(128u32).unwrap_or(0);
		v108 = v105.checked_div(128u32).unwrap_or(0);
		v109 = (v104 == 2u32);
		if v109 {
			v113 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
			v116 = v113;
			break 'b3;
		} else {
			v116 = 1u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v104 == 0u32)) {
			v123 = 0u32;
			break 'b6;
		} else {
			v121 = v102.wrapping_add(2u32.wrapping_mul(v63));
			v123 = v121;
			break 'b6;
		}
	}
	'b9: {
		if v109 {
			v126 = 2u32.wrapping_mul(v102).wrapping_mul(v116);
			v132 = v126;
			break 'b9;
		} else {
			v128 = 4u32.wrapping_mul(v102);
			v130 = v128.wrapping_add(6u32.wrapping_mul(v65));
			v132 = v130;
			break 'b9;
		}
	}
	v137 = (v100.wrapping_add(384u32.wrapping_mul(v123).wrapping_mul(v107)).wrapping_add(63u32) & v68);
	v142 = (v137.wrapping_add(768u32.wrapping_mul(v123).wrapping_mul(v116)).wrapping_add(63u32) & v68);
	v147 = (v142.wrapping_add(128u32.wrapping_mul(v65).wrapping_mul(v108)).wrapping_add(63u32) & v68);
	v151 = (v147.wrapping_add(256u32.wrapping_mul(v65)).wrapping_add(63u32) & v68);
	v152 = 4u32.wrapping_mul(v63);
	v157 = (v151.wrapping_add(v152.wrapping_mul(a2.wrapping_add(1u32))).wrapping_add(63u32) & v68);
	v162 = (v157.wrapping_add(8u32.wrapping_mul(v63).wrapping_mul(a2)).wrapping_add(63u32) & v68);
	v163 = v162.wrapping_add(64u32);
	v167 = (v163.wrapping_add(32u32.wrapping_mul(v132)).wrapping_add(63u32) & v68);
	v168 = (fp as u64).wrapping_add(13824);
	v169 = a3.wrapping_add(v168);
	(((v169.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v169.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v70);
	(((v169.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(v77);
	(((v169.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v82);
	(((v169.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v89);
	(((v169.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v93);
	(((v169.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(v97);
	(((v169.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v167);
	(((v169.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(v100);
	(((v169.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v137);
	(((v169.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v142);
	(((v169.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v147);
	(((v169.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v151);
	(((v169.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v157);
	(((v169.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v162);
	(((v169.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(a2);
	(((v169.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v102);
	(((v169.wrapping_add(72u64) as u64)) as *mut u32).write_unaligned(v104);
	(((v169.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(v65);
	(((v169.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(v63);
	(((v169.wrapping_add(84u64) as u64)) as *mut u32).write_unaligned(v61);
	(((v169.wrapping_add(88u64) as u64)) as *mut u32).write_unaligned(v107);
	(((v169.wrapping_add(92u64) as u64)) as *mut u32).write_unaligned(v108);
	(((v169.wrapping_add(96u64) as u64)) as *mut u32).write_unaligned(v116);
	(((v169.wrapping_add(100u64) as u64)) as *mut u32).write_unaligned(v123);
	return ;
}

/// `wave_head_write_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i49aa2dd08613a2bb(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = if4d177b29973b08b(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `wv_pcol`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i49f5f7ddd1c9d654(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v19: u64;
	let mut v21: u32;
	let mut v31: R<2>;
	let mut v27: u64;
	let mut v28: u32;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v40: u32;
	let mut v44: u32;
	let mut v47: u32;
	let mut v48: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: u32;
	let mut v77: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v17 = (((a0.wrapping_add(260u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(276u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v31 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			'b7: {
				v27 = v19.wrapping_add(((v17.wrapping_add(8u32) as u64)));
				v28 = (((v27 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v28)) {
					(v33, v34, v35, v36) = (v0, 0u32, splat(v10 as u32), v5);
					'l6: loop {
						'b10: {
							v40 = v17.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v34))));
							v44 = (((base_on(&v33, (v19.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v47 = (((base_on(&v33, (v19.wrapping_add(((v40 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v48 = (v47 == 2u32);
							if v48 {
								v59 = bsl_r(v33, splat(if ((((v44 & 255u32)) == v21)) { u32::MAX } else { 0 }), splat(if v48 { u32::MAX } else { 0 }));
								v62 = v59;
								break 'b10;
							} else {
								v62 = splat(if v48 { u32::MAX } else { 0 });
								break 'b10;
							}
						}
						v67 = and_r(v62, ceq_r(splat(((v44.wrapping_shr(16u32 as u32) & 255u32)) as u32), a2));
						v68 = and_r(v33, v67);
						v69 = bsl_r(v68, splat(v34 as u32), v35);
						v70 = orr_r(v36, v68);
						v71 = bic_r(v33, v70);
						v72 = any(&v71);
						if v72 {
							v74 = v34.wrapping_add(1u32);
							if v72 {
								v77 = (((v27 as u64)) as *const u32).read_unaligned();
								if ((v74 < v77)) {
									(v33, v34, v35, v36) = (v71, v74, v69, v70);
									continue 'l6;
								} else {
									(v50, v51) = (v70, v69);
									break 'b7;
								}
							} else {
								(v50, v51) = (v70, v69);
								break 'b7;
							}
						} else {
							(v50, v51) = (v70, v69);
							break 'b7;
						}
					}
				} else {
					(v50, v51) = (v5, splat(v10 as u32));
					break 'b7;
				}
			}
			v52 = bic_r(v0, v50);
			v53 = bsl_r(v52, splat(4294967295u32 as u32), v51);
			v31 = v53;
			break 'b3;
		}
	}
	return v31;
}

/// `enc_region`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i49f98886da33fffa(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v0: R<2>;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v38: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v66: u32;
	v0 = k;
	v20 = (((a0 as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
	v24 = v20.wrapping_add(((v22 as u64)));
	v25 = (((v24 as u64)) as *const u32).read_unaligned();
	v26 = v22.wrapping_add(64u32);
	v28 = v26.wrapping_add(v25.wrapping_mul(32u32));
	(((v20.wrapping_add(((v28 as u64))) as u64)) as *mut u32).write_unaligned(a1);
	(((v20.wrapping_add(((v28.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a2);
	v38 = v20.wrapping_add(((v28.wrapping_add(8u32) as u64)));
	v41 = v20.wrapping_add(((v22.wrapping_add(4u32) as u64)));
	v42 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v42);
	(((v20.wrapping_add(((v28.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	(((v20.wrapping_add(((v28.wrapping_add(16u32) as u64))) as u64)) as *mut u32).write_unaligned(a4);
	(((v20.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *mut u32).write_unaligned(a5);
	(((v20.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a6);
	(((v20.wrapping_add(((v28.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(a7);
	(((v24 as u64)) as *mut u32).write_unaligned(v25.wrapping_add(1u32));
	v66 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v41 as u64)) as *mut u32).write_unaligned(v66.wrapping_add(a2));
	return ;
}

/// `clif_f17_end_stated`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4a1979a2a846bb66(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v1 = k;
		v10 = ib345f05c3d481ee2(cx, fp.wrapping_add(1536), v1, a0, a1, a2, a3);
		v11 = i9e3906336ff01df5(cx, fp.wrapping_add(3584), v1, a0, a1, a2, a3);
		v12 = lo::<2, 4>(v11);
		v14 = ceq_r(v12, splat(4294967295u32 as u32));
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v21 = i713308ca3211122f(cx, fp.wrapping_add(3584), v16, a0, a1, a2, (lo::<2, 4>(shr64(v11, (32u64 as u32) % 64))), v12, 2u32, 3u32, a3);
			v22 = bsl_r(v16, v21, splat(0u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return add_r(v10, v25);
}

/// `scan_gather`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4a1bc7e35a5bcb7f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: R<2>, a4: u32, a5: u64, a6: R<2>, a7: u32, a8: u64) -> u64 {
	let mut v2: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: u64;
	let mut v27: u32;
	let mut v34: u32;
	let mut v36: bool;
	let mut v54: bool;
	let mut v57: bool;
	let mut v38: u32;
	let mut v39: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v70: u64;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: u32;
	let mut v105: u32;
	let mut v102: u32;
	let mut v113: u32;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v130: u32;
	let mut v132: bool;
	let mut v134: bool;
	let mut v137: bool;
	let mut v140: bool;
	'b3: {
		v2 = k;
		v17 = ceq_r(a6, splat(0u32 as u32));
		v18 = and_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			(((a8.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a4);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v26 = a8.wrapping_add(0u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		if v19 {
			(((v26 as u64)) as *mut u32).write_unaligned((words2(a3)[last(&v18)] as u32));
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v34 = (((v26 as u64)) as *const u32).read_unaligned();
		v36 = (0u32 < a7);
		if v36 {
			v54 = (v27 < v34);
			v57 = v54;
			break 'b9;
		} else {
			v57 = v36;
			break 'b9;
		}
	}
	'b13: {
		if v57 {
			(v38, v39) = (v27, 0u32);
			'l12: loop {
				'b16: {
					v40 = add_r(splat(v38 as u32), a6);
					v41 = clt_r(v40, a3);
					v42 = v41;
					v43 = and_r(v2, v42);
					v44 = any(&v43);
					if v44 {
						v61 = ief06273804ff61e9(cx, fp.wrapping_add(5120), v43, a0, a1, a2, v40);
						v62 = bsl_r(v43, v61, v41);
						v65 = v62;
						break 'b16;
					} else {
						v65 = v41;
						break 'b16;
					}
				}
				'b19: {
					v66 = v65;
					v67 = bic_r(v2, v66);
					v68 = bsl_r(v67, splat(0u32 as u32), splat(1u32 as u32));
					v69 = (fp as u64).wrapping_add(3584);
					v70 = (fp as u64).wrapping_add(8192);
					i3781a9c4516f6cdc(cx, fp.wrapping_add(5120), v2, v68, a6, a7, a8, v69.wrapping_sub(v70));
					v73 = and_r(v2, v66);
					v74 = fla((fp as u64).wrapping_add(3584), 8);
					v75 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v79 = and_r(v65, clt_r(add_r(splat(v39 as u32), v75), splat(a7 as u32)));
					v80 = and_r(v2, v79);
					v81 = any(&v80);
					if v81 {
						v83 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
						v84 = add_r(splat(v39 as u32), v83);
						{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v40, v84, v80); for r in 0..2 { scatter_u32((0u64.wrapping_add((a5 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b22: {
					v91 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v95 = and_r(v65, cge_r(add_r(splat(v39 as u32), v91), splat(a7 as u32)));
					v96 = bic_r(v2, v95);
					v98 = ib34fede5257da79d(cx, fp.wrapping_add(5120), v2, bsl_r(v96, splat(4294967295u32 as u32), v40), a6, a7, a8);
					if ((v98 != 4294967295u32)) {
						v105 = v98;
						break 'b22;
					} else {
						v102 = v38.wrapping_add(a7);
						if ((v102 < v34)) {
							v105 = v102;
							break 'b22;
						} else {
							v105 = v34;
							break 'b22;
						}
					}
				}
				'b27: {
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned(v105);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v113 = (((v26 as u64)) as *const u32).read_unaligned();
					v115 = fla((fp as u64).wrapping_add(3588), 8);
					v116 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v119 = clt_r(add_r(splat(v39 as u32), v116), splat(a7 as u32));
					v120 = and_r(v2, v119);
					v121 = bic_r(v2, v119);
					v122 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v124 = bsl_r(v121, splat(a7 as u32), add_r(splat(v39 as u32), v122));
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned((words2(v124)[last(&v18)] as u32));
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v130 = (((v26 as u64)) as *const u32).read_unaligned();
				v132 = any(&v2);
				if v132 {
					'b35: {
						v134 = (v130 < a7);
						if v134 {
							v137 = (v113 < v34);
							v140 = v137;
							break 'b35;
						} else {
							v140 = v134;
							break 'b35;
						}
					}
					if v140 {
						(v38, v39) = (v113, v130);
						continue 'l12;
					} else {
						(v46, v47) = (v113, v130);
						break 'b13;
					}
				} else {
					(v46, v47) = (v113, v130);
					break 'b13;
				}
			}
		} else {
			(v46, v47) = (v27, 0u32);
			break 'b13;
		}
	}
	v50 = ((v46 as u64)).wrapping_shl(32u64 as u32);
	return ((v50 | ((v47 as u64))));
}

/// `clif_f16_width`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4a2f800bba0423f2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v11: u32;
	v0 = k;
	v11 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return ((v11.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32));
}

/// `own_len`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4a7ba45d3f1dcb46(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: u32;
	let mut v28: R<2>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	'b5: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u32(add64(a0, splat64(24u64 as u64)), v1);
			v17 = cne_r(v15, splat(0u32 as u32));
			v18 = and_r(v1, v17);
			v19 = bic_r(v1, v17);
			v21 = lda_u64(add64(a0, splat64(8u64 as u64)), v18);
			v23 = lda_u32_o(add64(v21, splat64(4u64 as u64)), v18);
			v24 = any(&v19);
			if v24 {
				v30 = lda_u64(a0, v19);
				v32 = lda_u32(add64(a0, splat64(16u64 as u64)), v19);
				v37 = lda_u32_o(add64(v30, cat_w(add_r(add_r(v32, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v19);
				v38 = bsl_r(v19, v37, v23);
				v28 = v38;
				break 'b5;
			} else {
				v28 = v23;
				break 'b5;
			}
		} else {
			v26 = icf7bab90fdd56b21(cx, fp.wrapping_add(0), v1, v8);
			v28 = splat(v26 as u32);
			break 'b5;
		}
	}
	return v28;
}

