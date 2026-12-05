//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `sk_add_shared`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a4fa1c6fd5ae66b(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<2> {
	let mut v11: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v41: R<1>;
	let mut v43: u64;
	let mut v46: R<1>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v60: u64;
	let mut v76: u64;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v89: R<1>;
	let mut v118: R<2>;
	let mut v91: u64;
	let mut v92: i64;
	let mut v93: R<2>;
	let mut v95: u64;
	let mut v96: i64;
	let mut v97: R<2>;
	let mut v98: i64;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v113: R<1>;
	let mut v116: R<2>;
	v11 = k;
	v27 = a1;
	v28 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, 0u64, 0u32, v27);
	v30 = v28;
	v32 = lo::<1, 2>(shr64(v30, (56u64 as u32) % 64));
	v34 = orr_r(shl64(v30, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v36, v37, v38) = (v11, v34, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v39 = any(&v36);
			if v39 {
				v65 = eq64(and_r(v37, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v66 = and_r(v36, v65);
				v67 = any(&v66);
				if v67 {
					v71 = bsl_w(v66, shl64(v37, (1u64 as u32) % 64), v37);
					v73 = bsl_r(v66, add_r(v38, splat(1u32 as u32)), v38);
					(v36, v37, v38) = (v66, v71, v73);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v41 = add_r(v38, splat(1u32 as u32));
			i0c65ac2b37d720bb(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v11, a0, v32, v41);
			v43 = a0.wrapping_add(336u64);
			v46 = lo::<1, 2>(and_r(shr64(v30, (8u64 as u32) % 64), splat64(255u64 as u64)));
			v49 = add64(splat64(v43 as u64), mul64(cat_w(v46, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v52 = eq64(and_r(v30, splat64(1u64 as u64)), splat64(0u64 as u64));
			v53 = bic_r(v11, v52);
			v55 = bsl_r(v53, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
			{ let a = at(0u64.wrapping_add((v43 as u64)), v46, 4); let xs = words1(v55); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v60 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v60 == 3u64)) {
				v76 = a0.wrapping_add(51536u64);
				v77 = mul_r(v32, splat(32u32 as u32));
				v79 = clt_r(v41, splat(32u32 as u32));
				v80 = bic_r(v11, v79);
				v83 = sub_r(add_r(v77, bsl_r(v80, splat(32u32 as u32), v41)), splat(1u32 as u32));
				{ let a = at(0u64.wrapping_add((v76 as u64)), v83, 4); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v118 = splat64(0u64 as u64);
				break 'b9;
			} else {
				v91 = a0.wrapping_add(2384u64);
				v92 = (a0 as i64);
				v93 = v27;
				v95 = ((v92 as u64)).wrapping_add(24u64);
				v96 = (((v95 as u64)) as *const i64).read_unaligned();
				v97 = sub64(v93, splat64(v96 as u64));
				v98 = (((v95 as u64)) as *const i64).read_unaligned();
				v99 = ge64s(v93, splat64(v98 as u64));
				v101 = and_r(v99, ge64s(v97, splat64((0i64 as i64) as u64)));
				v104 = and_r(v101, lt64s(v97, splat64((4096i64 as i64) as u64)));
				v105 = bic_r(v11, v104);
				v107 = bsl_r(v105, splat(4294967295u32 as u32), (lo::<1, 2>(v97)));
				v113 = { let a = at(0u64.wrapping_add((v91 as u64)), v107, 4); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v116 = add64(mul64(splat64(2u64 as u64), cat_w(v113, R([vdupq_n_u32(0); 1]))), splat64(1u64 as u64));
				v118 = v116;
				break 'b9;
			}
		}
		return v118;
	}
}

/// `probe_of_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a56f8b98b000119(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<2>, a5: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	v0 = k;
	v7 = fla((cx.fp as u64).wrapping_add(6912), 352);
	v8 = fla((cx.fp as u64).wrapping_add(18176), 352);
	i6c8d5584fb62984f(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v0, a0, a1);
	v10 = fla((cx.fp as u64).wrapping_add(58368), 352);
	cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(58368), &v0, 352);
	cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(18176), &v0, 352);
	v13 = fla((cx.fp as u64).wrapping_add(7212), 352);
	{ let i = words1(iota(0)); stj_u32(v0, a5, |j| (((cx.fp as u64).wrapping_add(7212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(7088), 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(7088)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(7208), 352);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64).wrapping_add(7208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(7192), 352);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(7200), 352);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64).wrapping_add(7200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(29696), 352);
	cpyb((cx.fp as u64).wrapping_add(29696), (cx.fp as u64).wrapping_add(6912), &v0, 352);
	return ;
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a725bfe41cd1764(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i931ce233f6a67b74(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i1f82e63cb0884f1c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = splat(v18 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `consolidate_rowsout_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a8a3d108c21f348(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v67: u32;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v79: u32;
	let mut v82: u32;
	let mut v86: u32;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: u32;
	'b3: {
		v2 = k;
		v16 = (cx.fp as u64).wrapping_add(7424);
		v17 = (cx.fp as u64).wrapping_add(14080);
		ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, true);
		v19 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 208);
		core::ptr::copy((v17 as u64) as *const u8, (v16 as u64) as *mut u8, 208);
		v23 = (((v17.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v17.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v26 = (cx.fp as u64).wrapping_add(20736);
		v27 = a1.wrapping_add(4u64);
		v28 = (((v27 as u64)) as *const u32).read_unaligned();
		v29 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v28);
		v30 = (cx.fp as u64).wrapping_add(22784);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v29, v25);
		v32 = (cx.fp as u64).wrapping_add(42496);
		core::ptr::copy((v32 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		core::ptr::copy((v30 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		v35 = (((v27 as u64)) as *const u32).read_unaligned();
		v36 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v35);
		v37 = (cx.fp as u64).wrapping_add(39424);
		core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
		v39 = (((v37 as u64)) as *const u64).read_unaligned();
		v41 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v41 != 0u32)) {
			v67 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v46 = (((v37 as u64)) as *const u64).read_unaligned();
				v48 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v49 = (cx.fp as u64).wrapping_add(25088);
				ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v16);
				v51 = (cx.fp as u64).wrapping_add(54784);
				core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 216);
				v53 = (((v49 as u64)) as *const u32).read_unaligned();
				v54 = (cx.fp as u64).wrapping_add(32000);
				ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v16);
				core::ptr::copy((v51 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v59 = v53.wrapping_add(v58);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v61 = (((v37 as u64)) as *const u64).read_unaligned();
				v63 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v64 = v59.wrapping_mul(v63);
				if ((v48 > v64)) {
					v71 = v48;
					break 'b6;
				} else {
					v71 = v64;
					break 'b6;
				}
			}
			'b10: {
				v72 = i7c85f44953c445eb(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v23);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v74 = (((v37 as u64)) as *const u64).read_unaligned();
				v76 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v79 = v76.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
				if ((1u32 < v79)) {
					v82 = 1u32;
					'l9: loop {
						v83 = v82.wrapping_mul(2u32);
						v84 = any(&v2);
						if v84 {
							if ((v83 < v79)) {
								v82 = v83;
								continue 'l9;
							} else {
								v86 = v83;
								break 'b10;
							}
						} else {
							v86 = v83;
							break 'b10;
						}
					}
				} else {
					v86 = 1u32;
					break 'b10;
				}
			}
			v87 = v72.wrapping_mul(v86);
			if ((v71 > v87)) {
				v67 = v71;
				break 'b3;
			} else {
				v67 = v87;
				break 'b3;
			}
		}
	}
	return v67;
}

/// `consolidate_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ac4b28cba0e4506(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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

/// `ukl_stc_window`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6adc3ba4ddb672a6(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) {
	let mut v3: R<1>;
	let mut v13: R<2>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	'b3: {
		v3 = k;
		v13 = add64(splat64(a0 as u64), a1);
		v17 = lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 1])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 1]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<1, 2>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<1, 2>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 1]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<1, 2>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<1, 2>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `consolidate_seal_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6af288bd332430cb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v151: u64;
	let mut v153: u64;
	let mut v155: R<1>;
	let mut v158: u64;
	let mut v160: u64;
	let mut v162: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v182: u64;
	let mut v188: u64;
	let mut v190: u32;
	let mut v193: u64;
	let mut v195: u32;
	v9 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v9, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v9, v101);
		v103 = bic_r(v9, v102);
		v104 = any(&v103);
		if v104 {
			v116 = cne_r(v84, splat(0u32 as u32));
			v117 = and_r(v103, v116);
			v118 = orr_r(v102, v117);
			v119 = bic_r(v103, v118);
			v120 = any(&v119);
			if v120 {
				'b15: {
					v123 = (cx.fp as u64).wrapping_add(19968);
					v124 = (cx.fp as u64).wrapping_add(26624);
					ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v56, v70, v73, true);
					v126 = (cx.fp as u64).wrapping_add(57856);
					core::ptr::copy((v126 as u64) as *const u8, (v124 as u64) as *mut u8, 208);
					core::ptr::copy((v124 as u64) as *const u8, (v123 as u64) as *mut u8, 208);
					v130 = (((v124.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
					v132 = (((v124.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v133 = (cx.fp as u64).wrapping_add(33280);
					v134 = v70.wrapping_add(4u64);
					v135 = (((v134 as u64)) as *const u32).read_unaligned();
					v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v56, v135);
					v137 = (cx.fp as u64).wrapping_add(35328);
					i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v136, v132);
					v139 = (cx.fp as u64).wrapping_add(41472);
					core::ptr::copy((v139 as u64) as *const u8, (v137 as u64) as *mut u8, 64);
					core::ptr::copy((v137 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
					v143 = (((v137.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v144 = (((v134 as u64)) as *const u32).read_unaligned();
					v145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v56, v144);
					v147 = (((v130.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
					if ((v147 != 0u32)) {
						v151 = (cx.fp as u64).wrapping_add(38400);
						core::ptr::copy((v133 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
						v153 = (((v151 as u64)) as *const u64).read_unaligned();
						{ let a = [(v153.wrapping_add(8u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v119); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v158 = (cx.fp as u64).wrapping_add(38400);
					core::ptr::copy((v133 as u64) as *const u8, (v158 as u64) as *mut u8, 64);
					v160 = (((v158 as u64)) as *const u64).read_unaligned();
					v162 = (((v160.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((!((v162 != 0u32)))) {
						ib36208e5ef4198b2(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v123, v145);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v170 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v56, v170);
					if1f8176fc39a66f4(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v123, v133, v145, v171);
					core::ptr::copy((v133 as u64) as *const u8, (v158 as u64) as *mut u8, 64);
					v174 = (((v158 as u64)) as *const u64).read_unaligned();
					v176 = (((v174.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((!((v176 != 0u32)))) {
						v180 = v81.wrapping_add(372u64);
						v182 = (((v145.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
						(((v180 as u64)) as *mut u32).write_unaligned(((v182 as u32)));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				core::ptr::copy((v133 as u64) as *const u8, (v158 as u64) as *mut u8, 64);
				v188 = (((v158 as u64)) as *const u64).read_unaligned();
				v190 = (((v188.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				if ((v190 != 0u32)) {
					v193 = v81.wrapping_add(360u64);
					v195 = (((v143.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					(((v193 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v195)));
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

/// `consolidate_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6af97d4e03997df4(cx: Cx) {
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
	id60a5d51b50201fc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `rr_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b34ac66fb0db1e6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v125: R<2>;
	let mut v129: R<1>;
	'b5: {
		v5 = k;
		v20 = i49a9dc92c136dc0b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v5, a0, a1);
		v23 = cne_r(and_r(v20, splat(65535u32 as u32)), splat(44u32 as u32));
		v24 = and_r(v5, v23);
		v25 = bic_r(v5, v24);
		v26 = any(&v25);
		if v26 {
			v28 = fla((cx.fp as u64).wrapping_add(1536), 24);
			i86e7e4f52bc0a9f8(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v25, a0, a1);
			v30 = fla((cx.fp as u64).wrapping_add(5632), 24);
			cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v25, 24);
			v33 = ld_u64(((cx.fp as u64).wrapping_add(1536).wrapping_add(0u64)) as *const u8, iota(0), 24);
			v35 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add(8u64)) as *const u8, iota(0), 24);
			v37 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add(12u64)) as *const u8, iota(0), 24);
			v38 = clt_r(v35, v37);
			v39 = v38;
			v40 = and_r(v25, v39);
			v42 = add64(v33, cat_w(v35, R([vdupq_n_u32(0); 1])));
			v43 = lda_u8(v42, v40);
			v46 = and_r(v38, ceq_r(v43, splat((45i64 as i32) as u32)));
			v47 = lda_u8(v42, v40);
			v49 = ceq_r(v47, splat((45i64 as i32) as u32));
			v50 = v49;
			v51 = bic_r(v40, v50);
			v52 = lda_u8(v42, v51);
			v57 = and_r(v38, orr_r(v49, ceq_r(v52, splat((43i64 as i32) as u32))));
			v58 = and_r(v25, v57);
			v60 = bsl_r(v58, add_r(v35, splat(1u32 as u32)), v35);
			v62 = ceq_r(v60, v37);
			v63 = and_r(v25, v62);
			v64 = orr_r(v24, v63);
			v65 = bic_r(v25, v64);
			v66 = any(&v65);
			if v66 {
				v71 = v46;
				v72 = bic_r(v65, v71);
				v73 = bsl_w(v72, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
				(v76, v77, v78, v79, v80) = (v65, v60, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v64);
				'l6: loop {
					'b11: {
						v81 = any(&v76);
						if v81 {
							v90 = clt_r(v77, v37);
							v91 = and_r(v76, v90);
							v92 = any(&v91);
							if v92 {
								v97 = lda_u8(add64(v33, cat_w(v77, R([vdupq_n_u32(0); 1]))), v91);
								v99 = sub_r(v97, splat(48u32 as u32));
								v100 = cgt_r(v99, splat(9u32 as u32));
								v101 = v100;
								v102 = bic_r(v91, v101);
								v103 = cat_w(v99, R([vdupq_n_u32(0); 1]));
								v104 = sub64(v73, v103);
								v108 = orr_r(v100, lt64(({ let w0 = l64(v104); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v78));
								v109 = and_r(v91, v108);
								v110 = bsl_r(v109, splat(if false { u32::MAX } else { 0 }), v79);
								v111 = orr_r(v80, v109);
								v112 = bic_r(v91, v111);
								v115 = bsl_w(v112, add64(mul64(v78, splat64(10u64 as u64)), v103), v78);
								v116 = any(&v112);
								if v116 {
									v120 = bsl_r(v112, add_r(v77, splat(1u32 as u32)), v77);
									(v76, v77, v78, v79, v80) = (v112, v120, v115, v110, v111);
									continue 'l6;
								} else {
									(v83, v84, v85) = (v111, v115, v110);
									break 'b11;
								}
							} else {
								(v83, v84, v85) = (v80, v78, v79);
								break 'b11;
							}
						} else {
							(v83, v84, v85) = (v80, v78, v79);
							break 'b11;
						}
					}
					v86 = bic_r(v65, v83);
					v87 = any(&v86);
					if v87 {
						v123 = bic_r(v86, v71);
						v125 = sub64(splat64(0u64 as u64), v84);
						sta_u64(a2, v86, bsl_w(v123, v84, v125));
						v129 = bsl_r(v86, splat(if true { u32::MAX } else { 0 }), v85);
						v69 = v129;
						break 'b5;
					} else {
						v69 = v85;
						break 'b5;
					}
				}
			} else {
				v69 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v69 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v69;
}

/// `wv_adder`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b5bca6f2e5b53d6(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v7: u32;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v33: R<1>;
	let mut v57: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v7 = 0u32;
	v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v15 = add_r(splat(v13 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v15), 1);
	v19 = add_r(v18, splat(24u32 as u32));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v19), 1);
	(v24, v25, v26, v27, v28) = (v1, 0u32, splat(v7 as u32), splat(v7 as u32), v5);
	'l1: loop {
		'b6: {
			v29 = any(&v24);
			if v29 {
				v37 = cle_r(splat(v25 as u32), v22);
				v38 = and_r(v24, v37);
				v39 = any(&v38);
				if v39 {
					v42 = i6266100bcb3cfb0c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v38, a0, a1, v25);
					v43 = add_r(v42, splat(24u32 as u32));
					v46 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v43), 1);
					v47 = bsl_r(v38, v46, v26);
					v49 = ceq_r(v47, a2);
					v50 = and_r(v38, v49);
					v51 = bsl_r(v50, v42, v27);
					v52 = orr_r(v28, v50);
					v53 = bic_r(v38, v52);
					v54 = any(&v53);
					if v54 {
						v57 = v25.wrapping_add(1u32);
						(v24, v25, v26, v27, v28) = (v53, v57, v47, v51, v52);
						continue 'l1;
					} else {
						(v31, v32) = (v52, v51);
						break 'b6;
					}
				} else {
					(v31, v32) = (v28, v27);
					break 'b6;
				}
			} else {
				(v31, v32) = (v28, v27);
				break 'b6;
			}
		}
		v33 = bic_r(v1, v31);
		return bsl_r(v33, splat(4294967295u32 as u32), v32);
	}
}

/// `wv_px_code`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6be7be692617f40e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v37: bool;
	let mut v35: bool;
	let mut v67: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v54: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v76: u32;
	let mut v85: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v100: u32;
	'b3: {
		v2 = k;
		v22 = (((a0.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(((v22.wrapping_add(4u32.wrapping_mul(a3)) as u64))) as u64)) as *const u32).read_unaligned();
		v28 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v27, a4);
		v31 = (((a0.wrapping_add(((v28 as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (v31 == 6u32);
		if v32 {
			v37 = v32;
			break 'b3;
		} else {
			v35 = (v31 == 8u32);
			v37 = v35;
			break 'b3;
		}
	}
	'b6: {
		if v37 {
			v67 = 0u32;
			break 'b6;
		} else {
			v42 = a0.wrapping_add(((v28.wrapping_add(12u32) as u64)));
			v43 = (((v42 as u64)) as *const u32).read_unaligned();
			if ((((v43 & 255u32)) != 255u32)) {
				v67 = 0u32;
				break 'b6;
			} else {
				if ((v31 == 7u32)) {
					v67 = 0u32;
					break 'b6;
				} else {
					if ((v31 == 5u32)) {
						v67 = 0u32;
						break 'b6;
					} else {
						v54 = (((v42 as u64)) as *const u32).read_unaligned();
						if ((((v54.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
							v67 = 0u32;
							break 'b6;
						} else {
							v63 = (((a0.wrapping_add(((v28.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v64 = i0e419b8df8be9c7b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, v63);
							if ((v64 == 4294967295u32)) {
								v67 = 0u32;
								break 'b6;
							} else {
								v76 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v64).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v76 == 4294967295u32)) {
									v67 = 0u32;
									break 'b6;
								} else {
									if ((v76.checked_div(8u32).unwrap_or(0) != a2)) {
										v67 = 0u32;
										break 'b6;
									} else {
										v85 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v91 = (((a1.wrapping_add(((v85.wrapping_add(128u32.wrapping_mul(v76)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										if ((!((v91 != 0u32)))) {
											v67 = 0u32;
											break 'b6;
										} else {
											v96 = v76.checked_rem(8u32).unwrap_or(0);
											v97 = ib208c9d62ee5ee03(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v28);
											v100 = ((v96 | v97.wrapping_shl(8u32 as u32))).wrapping_add(1u32);
											v67 = v100;
											break 'b6;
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
	return v67;
}

/// `wv_level`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bec0ad24ff07928(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v13: R<1>;
	let mut v16: u32;
	let mut v18: u64;
	let mut v25: i64;
	let mut v38: bool;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v52: u32;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v81: R<2>;
	let mut v85: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v114: R<2>;
	let mut v123: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<1>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v411: u32;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v241: u32;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: u32;
	let mut v268: R<1>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v279: R<2>;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v322: R<1>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v357: R<1>;
	let mut v361: R<1>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<2>;
	let mut v375: bool;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v381: u32;
	let mut v382: R<1>;
	let mut v387: R<1>;
	let mut v390: R<1>;
	let mut v392: R<1>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<2>;
	let mut v405: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	v5 = k;
	v13 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v18 = 0u64;
	v25 = 0i64;
	v38 = false;
	v39 = (((a3 as u64)) as *const u64).read_unaligned();
	v41 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v42 = a4.wrapping_add(324u64);
	v43 = (((v42 as u64)) as *const u32).read_unaligned();
	v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v43 as u32), a5), splat(0u32 as u32))));
	v50 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v5, v47), 1);
	v52 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v54 = add_r(splat(v52 as u32), mul_r(splat(4u32 as u32), v50));
	v57 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v54), 1);
	v58 = add_r(v57, splat(24u32 as u32));
	v61 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v58), 1);
	v62 = fla((cx.fp as u64).wrapping_add(8704), 256);
	v63 = (cx.fp as u64).wrapping_add(35840);
	core::ptr::copy((a0 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v65 = v63.wrapping_add(208u64);
	core::ptr::copy((a3 as u64) as *const u8, (v65 as u64) as *mut u8, 48);
	v67 = fla((cx.fp as u64).wrapping_add(44032), 256);
	v68 = add64(v67, splat64(0u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(44032).wrapping_add(0u64), iota(0), 256), [(v63.wrapping_add(0u64) as u64); 8], &v5, 176);
	cpy(at((cx.fp as u64).wrapping_add(44032).wrapping_add(208u64), iota(0), 256), [(v65 as u64); 8], &v5, 48);
	{ let i = words1(iota(0)); stj_u64(v5, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(44032).wrapping_add(176u64)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v5, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(44032).wrapping_add(184u64)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v5, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(44032).wrapping_add(192u64)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v5, a5, |j| (((cx.fp as u64).wrapping_add(44032).wrapping_add(200u64)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	v81 = fla((cx.fp as u64).wrapping_add(16896), 256);
	cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(44032), &v5, 256);
	cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(16896), &v5, 256);
	(v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109, v110, v111) = (v5, 0u32, splat(v16 as u32), splat(if v38 { u32::MAX } else { 0 }), v13, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(if v38 { u32::MAX } else { 0 }), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v18 as u64), splat(v16 as u32), splat64(v25 as u64), splat64(v18 as u64), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v112 = any(&v85);
			if v112 {
				v118 = clt_r(splat(v86 as u32), v61);
				v119 = and_r(v85, v118);
				v120 = any(&v119);
				if v120 {
					'b11: {
						v123 = i6266100bcb3cfb0c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v119, a1, v50, v86);
						v125 = add64(splat64(a1 as u64), cat_w(v123, R([vdupq_n_u32(0); 1])));
						v126 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v119, v123), 1);
						v127 = bsl_r(v119, v126, v87);
						v128 = ceq_r(v127, splat(6u32 as u32));
						v131 = bsl_r(v119, orr_r(v128, ceq_r(v127, splat(8u32 as u32))), v88);
						v132 = v131;
						v133 = and_r(v119, v132);
						v134 = orr_r(v89, v133);
						v135 = bic_r(v119, v134);
						v136 = any(&v135);
						if v136 {
							'b12: {
								v139 = add_r(v123, splat(24u32 as u32));
								v141 = add64(splat64(a1 as u64), cat_w(v139, R([vdupq_n_u32(0); 1])));
								v142 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v135, v139), 1);
								v143 = bsl_r(v135, v142, v90);
								v144 = ceq_r(v143, splat(4294967295u32 as u32));
								v145 = v144;
								v146 = bic_r(v135, v145);
								v147 = any(&v146);
								if v147 {
									v173 = add_r(v123, splat(12u32 as u32));
									v176 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v146, v173), 1);
									v178 = bsl_r(v146, and_r(v176, splat(255u32 as u32)), v91);
									v180 = bsl_r(v146, cne_r(v178, splat(255u32 as u32)), v144);
									(v183, v184) = (v180, v178);
									break 'b12;
								} else {
									(v183, v184) = (v144, v91);
									break 'b12;
								}
							}
							'b17: {
								v185 = v183;
								v186 = bic_r(v135, v185);
								v187 = any(&v186);
								if v187 {
									v189 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v186, v123), 1);
									v190 = bsl_r(v186, v189, v92);
									v192 = bsl_r(v186, ceq_r(v190, splat(7u32 as u32)), v183);
									(v195, v196) = (v192, v190);
									break 'b17;
								} else {
									(v195, v196) = (v183, v92);
									break 'b17;
								}
							}
							v197 = v195;
							v198 = and_r(v135, v197);
							v199 = bic_r(v135, v198);
							v200 = any(&v199);
							if v200 {
								'b22: {
									v202 = add_r(v123, splat(4u32 as u32));
									v205 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v199, v202), 1);
									v206 = bsl_r(v199, v205, v93);
									v207 = ibeb73b3ae1b882a8(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v199, a2, v206);
									v208 = ceq_r(v207, splat(4294967295u32 as u32));
									v209 = v208;
									v210 = bic_r(v199, v209);
									v211 = any(&v210);
									if v211 {
										v217 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v207), splat(4u32 as u32))));
										v220 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v210, v217), 1);
										v221 = bsl_r(v210, v220, v94);
										v223 = bsl_r(v210, ceq_r(v221, splat(4294967295u32 as u32)), v208);
										(v226, v227) = (v223, v221);
										break 'b22;
									} else {
										(v226, v227) = (v208, v94);
										break 'b22;
									}
								}
								'b25: {
									v228 = v226;
									v229 = bic_r(v199, v228);
									v230 = any(&v229);
									if v230 {
										v235 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v207), splat(4u32 as u32))));
										v238 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v229, v235), 1);
										v239 = bsl_r(v229, v238, v95);
										v241 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v244 = add_r(add_r(splat(v241 as u32), mul_r(splat(128u32 as u32), v239)), splat(8u32 as u32));
										v247 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v229, v244), 1);
										v249 = bsl_r(v229, cne_r(v247, splat(0u32 as u32)), v96);
										v251 = bsl_r(v229, ceq_r(v249, R([vdupq_n_u32(0); 1])), v226);
										(v254, v255, v256) = (v251, v239, v249);
										break 'b25;
									} else {
										(v254, v255, v256) = (v226, v95, v96);
										break 'b25;
									}
								}
								v257 = v254;
								v258 = and_r(v199, v257);
								v259 = orr_r(v198, v258);
								v260 = bic_r(v199, v134);
								v261 = bic_r(v260, v259);
								v262 = any(&v261);
								if v262 {
									'b30: {
										v264 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v261, v139), 1);
										v265 = bsl_r(v261, v264, v97);
										v266 = add_r(splat(4u32 as u32), v265);
										v267 = (((v42 as u64)) as *const u32).read_unaligned();
										v268 = bsl_r(v261, splat(v267 as u32), v98);
										v273 = bsl_r(v261, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v268, a5), v266))), v99);
										v276 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v261, v273), 1);
										v277 = add_r(v123, splat(12u32 as u32));
										v279 = add64(splat64(a1 as u64), cat_w(v277, R([vdupq_n_u32(0); 1])));
										v280 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v261, v277), 1);
										v283 = bsl_r(v261, and_r(R(core::array::from_fn(|r| vshlq_u32(v280.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v100);
										v285 = ceq_r(v283, splat(2u32 as u32));
										v286 = and_r(v261, v285);
										v287 = bic_r(v261, v285);
										v288 = any(&v286);
										if v288 {
											v291 = i8c6ce3088f4cca0c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v286, a2, a3, v207);
											v292 = bsl_r(v286, v291, v101);
											v295 = v292;
											break 'b30;
										} else {
											v295 = v101;
											break 'b30;
										}
									}
									'b33: {
										v296 = bsl_r(v287, splat(4294967295u32 as u32), v295);
										v297 = ceq_r(v296, splat(4294967295u32 as u32));
										v300 = and_r(v297, cne_r(and_r(v276, splat(2147483648u32 as u32)), splat(0u32 as u32)));
										v301 = v300;
										v302 = and_r(v261, v301);
										v303 = any(&v302);
										if v303 {
											v305 = i0d076b3d240d8f72(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v302, a2, a3, v207);
											v307 = bsl_r(v302, cne_r(v305, splat(4294967295u32 as u32)), v300);
											v310 = v307;
											break 'b33;
										} else {
											v310 = v300;
											break 'b33;
										}
									}
									'b36: {
										v311 = v310;
										v312 = and_r(v261, v311);
										v313 = bic_r(v261, v311);
										v314 = any(&v312);
										if v314 {
											v316 = i0d076b3d240d8f72(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v312, a2, a3, v207);
											v317 = i0d076b3d240d8f72(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v312, a2, a3, v207);
											v318 = add_r(splat(v41 as u32), v317);
											v322 = ld_u32((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v312, v318), 4);
											v323 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v312, a0, v322);
											v324 = bsl_w(v312, v323, v102);
											v326 = lda_u32(add64(v324, splat64(344u64 as u64)), v312);
											v327 = bsl_r(v312, v326, v103);
											v329 = i9b384d6d2416a693(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v312, a0, a3, v316, v276, sub_r(v327, splat(1u32 as u32)));
											v330 = bsl_w(v312, v329, v104);
											(v333, v334, v335) = (v330, v324, v327);
											break 'b36;
										} else {
											(v333, v334, v335) = (v104, v102, v103);
											break 'b36;
										}
									}
									'b41: {
										v336 = any(&v313);
										if v336 {
											'b42: {
												v339 = cne_r(v296, splat(4294967295u32 as u32));
												v340 = and_r(v313, v339);
												v341 = bic_r(v313, v339);
												v342 = any(&v340);
												if v342 {
													v357 = add_r(splat(v41 as u32), v296);
													v361 = ld_u32((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v340, v357), 4);
													v362 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v340, a0, v361);
													v363 = bsl_w(v340, v362, v105);
													v365 = lda_u32(add64(v363, splat64(344u64 as u64)), v340);
													v366 = bsl_r(v340, v365, v106);
													v368 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v340, v363, v276, sub_r(v366, splat(1u32 as u32)));
													v369 = bsl_w(v340, v368, v333);
													(v372, v373, v374) = (v369, v363, v366);
													break 'b42;
												} else {
													(v372, v373, v374) = (v333, v105, v106);
													break 'b42;
												}
											}
											v375 = any(&v341);
											if v375 {
												v377 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v341, v277), 1);
												v380 = bsl_r(v341, and_r(R(core::array::from_fn(|r| vshlq_u32(v377.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v107);
												v381 = (((v42 as u64)) as *const u32).read_unaligned();
												v382 = bsl_r(v341, splat(v381 as u32), v108);
												v387 = bsl_r(v341, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v382, a5), splat(2u32 as u32)))), v109);
												v390 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v341, v387), 1);
												v392 = iaad9ff894e9500f2(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v341, v62, v207, v380, v390);
												v396 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v207), splat(1u32 as u32))));
												v399 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v341, v396), 1);
												v400 = bsl_r(v341, v399, v110);
												v401 = sub_r(v400, splat(1u32 as u32));
												v402 = i83a2488fa90a9879(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v341, a0, v392, v276);
												v403 = fla((cx.fp as u64).wrapping_add(34048), 80);
												if1bdfcb72010a4c0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v341, a0, v402);
												v405 = fla((cx.fp as u64).wrapping_add(46080), 80);
												cpyb((cx.fp as u64).wrapping_add(34048), (cx.fp as u64).wrapping_add(46080), &v341, 80);
												v407 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v341, v403, v276, v401);
												v408 = bsl_w(v341, v407, v372);
												(v345, v346, v347, v348, v349, v350, v351) = (v408, v373, v374, v380, v382, v387, v400);
												break 'b41;
											} else {
												(v345, v346, v347, v348, v349, v350, v351) = (v372, v373, v374, v107, v108, v109, v110);
												break 'b41;
											}
										} else {
											(v345, v346, v347, v348, v349, v350, v351) = (v333, v105, v106, v107, v108, v109, v110);
											break 'b41;
										}
									}
									v353 = lt64s(v111, v345);
									v354 = and_r(v261, v353);
									v355 = bsl_w(v354, v345, v111);
									(v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v143, v184, v196, v206, v227, v255, v256, v265, v268, v273, v283, v296, v334, v335, v345, v346, v347, v348, v349, v350, v351, v355);
									break 'b11;
								} else {
									(v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v143, v184, v196, v206, v227, v255, v256, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109, v110, v111);
									break 'b11;
								}
							} else {
								(v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v143, v184, v196, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109, v110, v111);
								break 'b11;
							}
						} else {
							(v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109, v110, v111);
							break 'b11;
						}
					}
					if v136 {
						v411 = v86.wrapping_add(1u32);
						(v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109, v110, v111) = (v135, v411, v127, v131, v134, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165, v166, v167, v168, v169, v170, v171);
						continue 'l1;
					} else {
						v114 = v171;
						break 'b6;
					}
				} else {
					v114 = v111;
					break 'b6;
				}
			} else {
				v114 = v111;
				break 'b6;
			}
		}
		return add64(v114, splat64((1i64 as i64) as u64));
	}
}

/// `drop_parts_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bf0bc64af0e5df2(cx: Cx) {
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
	i3d07e7781f5010ad(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bf40e6ae4f82f17(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v15: i64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: u32;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v24: R<1>;
	let mut v46: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: u32;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v15 = 0i64;
	(v17, v18, v19, v20, v21) = (v1, splat(12u32 as u32), splat(v7 as u32), v8, splat64(v15 as u64));
	'l1: loop {
		'b6: {
			v22 = any(&v17);
			if v22 {
				v28 = clt_r(v18, a2);
				v29 = and_r(v17, v28);
				v30 = any(&v29);
				if v30 {
					v35 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
					v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v35), 1);
					(v41, v42, v43, v44, v45) = (v29, 0u32, v19, v20, v21);
					'l7: loop {
						'b12: {
							v46 = any(&v41);
							if v46 {
								v58 = clt_r(splat(v42 as u32), v38);
								v59 = and_r(v41, v58);
								v60 = any(&v59);
								if v60 {
									'b17: {
										v63 = add_r(v18, splat(8u32 as u32));
										v65 = add_r(v63, splat(4u32.wrapping_mul(v42) as u32));
										v67 = cge_r(v65, a2);
										v68 = and_r(v59, v67);
										v69 = bsl_r(v68, splat(4294967295u32 as u32), v43);
										v70 = orr_r(v44, v68);
										v71 = bic_r(v59, v70);
										v72 = any(&v71);
										if v72 {
											'b18: {
												v76 = add_r(a1, mul_r(splat(4u32 as u32), v65));
												v79 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v76), 1);
												v80 = ceq_r(v79, splat(1u32 as u32));
												v81 = v80;
												v82 = and_r(v71, v81);
												v83 = any(&v82);
												if v83 {
													v94 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v65, splat(2u32 as u32))));
													v97 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v94), 1);
													v98 = cat_w(v97, R([vdupq_n_u32(0); 1]));
													v99 = add_r(v94, splat(4u32 as u32));
													v102 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v99), 1);
													v107 = bsl_w(v82, orr_r(v98, shl64(cat_w(v102, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v45);
													v109 = bsl_r(v82, eq64(v107, a3), v80);
													(v112, v113) = (v109, v107);
													break 'b18;
												} else {
													(v112, v113) = (v80, v45);
													break 'b18;
												}
											}
											v114 = v112;
											v115 = and_r(v71, v114);
											v116 = bsl_r(v115, v65, v69);
											v117 = orr_r(v70, v115);
											(v86, v87, v88) = (v117, v116, v113);
											break 'b17;
										} else {
											(v86, v87, v88) = (v70, v69, v45);
											break 'b17;
										}
									}
									v89 = bic_r(v59, v86);
									v90 = any(&v89);
									if v90 {
										v119 = v42.wrapping_add(1u32);
										(v41, v42, v43, v44, v45) = (v89, v119, v87, v86, v88);
										continue 'l7;
									} else {
										(v48, v49, v50) = (v86, v87, v88);
										break 'b12;
									}
								} else {
									(v48, v49, v50) = (v44, v43, v45);
									break 'b12;
								}
							} else {
								(v48, v49, v50) = (v44, v43, v45);
								break 'b12;
							}
						}
						v51 = bic_r(v29, v48);
						v55 = bsl_r(v51, add_r(v18, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v38))), v18);
						(v17, v18, v19, v20, v21) = (v51, v55, v49, v48, v50);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v24 = bic_r(v1, v20);
		return bsl_r(v24, splat(4294967295u32 as u32), v19);
	}
}

/// `rows_init`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c0b778c984c9a95(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>, a4: u32, a5: u32) {
	let mut v0: R<1>;
	let mut v16: i32;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v53: R<1>;
	let mut v62: u32;
	'b4: {
		v0 = k;
		v16 = 0i32;
		if ((0u32 < a4)) {
			(v22, v23) = (0u32, splat(v16 as u32));
			'l3: loop {
				v24 = v22.wrapping_mul(776u32);
				v25 = add_r(a2, splat(v24 as u32));
				v26 = add_r(v25, splat(0u32 as u32));
				v28 = add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 1])));
				v31 = add64(a3, splat64((((v22 as u64)).wrapping_mul(4u64)) as u64));
				v32 = lda_u32(v31, v0);
				{ let i = words1(v26); stj_u32(v0, and_r(v32, splat(255u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v35 = add_r(v25, splat(4u32 as u32));
				v37 = add64(splat64(a0 as u64), cat_w(v35, R([vdupq_n_u32(0); 1])));
				v38 = lda_u32(v31, v0);
				v40 = ceq_r(v38, splat(65540u32 as u32));
				v41 = and_r(v0, v40);
				v42 = bic_r(v0, v40);
				v45 = bsl_r(v42, splat((0i64 as i32) as u32), bsl_r(v41, splat(((2147483648u32 as i32)) as u32), v23));
				{ let i = words1(v35); stj_u32(v0, v45, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v47 = any(&v0);
				if v47 {
					v62 = v22.wrapping_add(1u32);
					if v47 {
						if ((v62 < a4)) {
							(v22, v23) = (v62, v45);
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
	v49 = add_r(a1, splat(8u32 as u32));
	{ let i = words1(v49); stj_u32(v0, splat(a5 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v53 = add_r(a1, splat(20u32 as u32));
	{ let i = words1(v53); stj_u32(v0, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	ia73195ae9b9a53b5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c7829308e4dc971(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19) = (v15, v7, v8);
	'l1: loop {
		'b4: {
			v21 = v17.wrapping_add(a3).wrapping_sub(1u32);
			v24 = (v21 & ((!a3.wrapping_sub(1u32))));
			v25 = (v24 as u64);
			v28 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, v25.wrapping_add(((a2 as u64))));
			if ((!v28)) {
				v31 = orr_r(v19, v1);
				(v38, v39, v40) = (v31, v17, 4294967295u32);
				break 'b4;
			} else {
				v34 = { let a = [(v14 as u64); 8]; let xs = words1(splat(v17 as u32)); let ys = words1(splat(v24.wrapping_add(a2) as u32)); let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v35 = (words1(v34)[first(&v1) & 7] as u32);
				if ((v35 == v17)) {
					v44 = orr_r(v19, v1);
					(v38, v39, v40) = (v44, v17, v24);
					break 'b4;
				} else {
					(v38, v39, v40) = (v19, v35, v18);
					break 'b4;
				}
			}
		}
		v41 = bic_r(v1, v38);
		v42 = any(&v41);
		if v42 {
			(v17, v18, v19) = (v39, v40, v38);
			continue 'l1;
		} else {
			return v40;
		}
	}
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c8d5584fb62984f(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v2: R<1>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	v2 = k;
	v26 = (cx.fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v26 as u64) as *mut u8, 176);
	v28 = fla((cx.fp as u64).wrapping_add(17408), 352);
	v29 = add64(v28, splat64(0u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(17408).wrapping_add(0u64), iota(0), 352), [(v26.wrapping_add(0u64) as u64); 8], &v2, 176);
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

/// `order_fences_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c955a49bdf40976(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i7c03b18c9264909f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d172889f9969cdc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i9878a2428fbc1c96(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ie7cdf49ead116a37(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `merge_ranges_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d351b69aa3126a6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v63: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v60: u32;
	'b3: {
		v2 = k;
		v11 = (cx.fp as u64).wrapping_add(7424);
		v12 = (cx.fp as u64).wrapping_add(14080);
		ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, false);
		v14 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		v18 = (((v12.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v19 = (cx.fp as u64).wrapping_add(20736);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v21);
		v23 = (cx.fp as u64).wrapping_add(22784);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v22, v18);
		v25 = (cx.fp as u64).wrapping_add(42496);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v28 = (((v20 as u64)) as *const u32).read_unaligned();
		v29 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v28);
		v30 = (cx.fp as u64).wrapping_add(39424);
		core::ptr::copy((v19 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0u32)) {
			v63 = 0u32;
			break 'b3;
		} else {
			v38 = (cx.fp as u64).wrapping_add(39424);
			core::ptr::copy((v11 as u64) as *const u8, (v38 as u64) as *mut u8, 208);
			v40 = (cx.fp as u64).wrapping_add(39608);
			v41 = (((v40 as u64)) as *const u64).read_unaligned();
			v43 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v44 = v43.wrapping_add(8u32);
			v45 = (cx.fp as u64).wrapping_add(25088);
			ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v11);
			v47 = (cx.fp as u64).wrapping_add(54784);
			core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 216);
			v49 = (((v45 as u64)) as *const u32).read_unaligned();
			v50 = (cx.fp as u64).wrapping_add(32000);
			ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v11);
			core::ptr::copy((v47 as u64) as *const u8, (v50 as u64) as *mut u8, 216);
			v54 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v55 = v49.wrapping_add(v54);
			core::ptr::copy((v19 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
			v57 = (((v30 as u64)) as *const u64).read_unaligned();
			v59 = (((v57.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v60 = v55.wrapping_mul(v59);
			if ((v44 > v60)) {
				v63 = v44;
				break 'b3;
			} else {
				v63 = v60;
				break 'b3;
			}
		}
	}
	return v63;
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d588046934a5d80(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = ic563ab86ad1ba2d8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 3u32);
		v15 = i9db702c17d04c86a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
		v20 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v15, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), splat(v13 as u32)), 8u32);
		if ((v13 >= 8u32)) {
			v23 = (!0u64);
			v30 = v23;
			break 'b3;
		} else {
			v28 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v30 = v28;
			break 'b3;
		}
	}
	return and_r(v20, splat64(v30 as u64));
}

/// `wv_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d802f69d4afd977(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v42: R<2>;
	let mut v48: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	v0 = k;
	v14 = mul_r(splat(8u32 as u32), a2);
	v20 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v22 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v20)));
	v28 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v34 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v36 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v34)));
	v42 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v48 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v54 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v56 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v54)));
	v57 = fla((cx.fp as u64).wrapping_add(19200), 168);
	{ let i = words1(iota(0)); stj_u64(v0, add64(v22, v28), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(19208), 168);
	{ let i = words1(iota(0)); stj_u64(v0, add64(v36, v42), |j| (((cx.fp as u64).wrapping_add(19208)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v65 = fla((cx.fp as u64).wrapping_add(19216), 168);
	{ let i = words1(iota(0)); stj_u64(v0, v56, |j| (((cx.fp as u64).wrapping_add(19216)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(19224), 168);
	{ let i = words1(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(19224)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v69 = ld_u64(((cx.fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	i52f1e1b1defc0b4c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, v48, add64(v57, splat64(32u64 as u64)));
	v72 = fla((cx.fp as u64).wrapping_add(24576), 168);
	cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((cx.fp as u64).wrapping_add(6400), 168);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((cx.fp as u64).wrapping_add(11776), 168);
	cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}

/// `phase_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e3dfdf923a6ff90(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: R<2>, a4: u32, a5: u64) {
	let mut v13: R<1>;
	let mut v22: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: u32;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v107: u64;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v58: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v74: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: u32;
	let mut v82: u32;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v124: u32;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v152: R<1>;
	let mut v156: R<1>;
	let mut v158: R<2>;
	let mut v161: R<1>;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v174: u32;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v213: u32;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v224: u32;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v243: u64;
	let mut v246: u64;
	let mut v249: u64;
	let mut v254: u32;
	let mut v262: u32;
	let mut v270: u32;
	let mut v273: u64;
	let mut v274: R<2>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v286: u32;
	let mut v294: u32;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v304: R<1>;
	let mut v308: u64;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v314: R<1>;
	let mut v316: R<1>;
	v13 = k;
	v22 = 0u32;
	v41 = add64(a0, splat64(184u64 as u64));
	v42 = lda_u64(v41, v13);
	v44 = lda_u32(add64(v42, splat64(0u64 as u64)), v13);
	v45 = lda_u64(a1, v13);
	v47 = lda_u32(add64(v45, splat64(0u64 as u64)), v13);
	v48 = lda_u64(a1, v13);
	v50 = lda_u32(add64(v48, splat64(4u64 as u64)), v13);
	v51 = sub_r(v47, v50);
	(v53, v54, v55) = (v13, 0u32, splat(v22 as u32));
	'l1: loop {
		'b6: {
			v56 = any(&v53);
			if v56 {
				v100 = clt_r(splat(v54 as u32), v44);
				v101 = and_r(v53, v100);
				v102 = any(&v101);
				if v102 {
					v105 = fla((cx.fp as u64).wrapping_add(13824), 64);
					v107 = ((v54 as u64)).wrapping_mul(4u64);
					v108 = add64(v105, splat64(v107 as u64));
					v109 = lda_u64(v41, v101);
					v113 = lda_u8(add64(v109, splat64(((32u32.wrapping_add(v54) as u64)) as u64)), v101);
					v116 = ceq_r(v113, splat(1u32 as u32));
					v117 = and_r(v101, v116);
					v118 = bic_r(v101, v116);
					v120 = bsl_r(v118, splat(65540u32 as u32), bsl_r(v117, splat(8u32 as u32), v55));
					{ let i = words1(iota(0)); stj_u32(v101, v120, |j| (((cx.fp as u64).wrapping_add(13824).wrapping_add((v107 as u64))).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					if v102 {
						v124 = v54.wrapping_add(1u32);
						(v53, v54, v55) = (v101, v124, v120);
						continue 'l1;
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
		v58 = (cx.fp as u64).wrapping_add(15872);
		core::ptr::write_bytes((v58 as u64) as *mut u8, 0, 24);
		(((v58 as u64)) as *mut u32).write_unaligned(65540u32);
		v61 = (cx.fp as u64).wrapping_add(15876);
		(((v61 as u64)) as *mut u32).write_unaligned(8u32);
		v63 = (cx.fp as u64).wrapping_add(15880);
		(((v63 as u64)) as *mut u32).write_unaligned(4u32);
		v65 = (cx.fp as u64).wrapping_add(15884);
		(((v65 as u64)) as *mut u32).write_unaligned(4u32);
		v67 = (cx.fp as u64).wrapping_add(15888);
		(((v67 as u64)) as *mut u32).write_unaligned(4u32);
		v69 = (cx.fp as u64).wrapping_add(15892);
		(((v69 as u64)) as *mut u32).write_unaligned(4u32);
		v71 = (cx.fp as u64).wrapping_add(16640);
		core::ptr::write_bytes((v71 as u64) as *mut u8, 0, 8);
		(((v71 as u64)) as *mut u32).write_unaligned(65540u32);
		v74 = (cx.fp as u64).wrapping_add(16644);
		(((v74 as u64)) as *mut u32).write_unaligned(4u32);
		v76 = fla((cx.fp as u64).wrapping_add(13824), 64);
		v77 = lda_u64(v41, v13);
		v79 = lda_u8(add64(v77, splat64(48u64 as u64)), v13);
		v80 = v79;
		v81 = (words1(v44)[first(&v13) & 7] as u32);
		v82 = (words1(v80)[first(&v13) & 7] as u32);
		v83 = (words1(v50)[first(&v13) & 7] as u32);
		v84 = i1b3b3c90fdff975c(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a2, a5, 1u32, v76, v81, v82, v83);
		v85 = (words1(v47)[first(&v13) & 7] as u32);
		v86 = i4ef2359381e28a20(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a2, a5, 1u32, v58, 6u32, 0u32, v85);
		v87 = (words1(v51)[first(&v13) & 7] as u32);
		v88 = i4ef2359381e28a20(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a2, a5, 1u32, v71, 2u32, 0u32, v87);
		v89 = ceq_r(v84, splat(4294967295u32 as u32));
		v91 = orr_r(v89, ceq_r(v86, splat(4294967295u32 as u32)));
		v94 = orr_r(v91, ceq_r(v88, splat(4294967295u32 as u32)));
		v95 = and_r(v13, v94);
		v96 = bic_r(v13, v95);
		v97 = any(&v96);
		if v97 {
			'b13: {
				v127 = add64(a0, splat64(200u64 as u64));
				v128 = lda_u32(v127, v96);
				v130 = cne_r(v128, splat(4294967295u32 as u32));
				v131 = and_r(v96, v130);
				v132 = any(&v131);
				if v132 {
					v135 = lda_u32(v127, v131);
					v136 = fla((cx.fp as u64).wrapping_add(20224), 80);
					i440a965f15109a5e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v131, a0, v135);
					v138 = fla((cx.fp as u64).wrapping_add(34304), 80);
					cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(34304), &v131, 80);
					v141 = ld_u32(((cx.fp as u64).wrapping_add(20224).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v142 = lda_u32(v127, v131);
					v143 = lda_u32(v127, v131);
					v144 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v131, a0, v143);
					v146 = lda_u64(add64(v144, splat64(336u64 as u64)), v131);
					v147 = lo::<1, 2>(v146);
					v148 = add_r(v84, splat(8u32 as u32));
					{ let i = words1(v148); stj_u32(v131, v141, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v152 = add_r(v84, splat(208u32 as u32));
					{ let i = words1(v152); stj_u32(v131, v142, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v156 = add_r(v84, splat(144u32 as u32));
					v158 = add64(splat64(a2 as u64), cat_w(v156, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v156); stj_u64(v131, cat_w(v147, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v161 = add_r(v84, splat(4u32 as u32));
					v163 = add64(splat64(a2 as u64), cat_w(v161, R([vdupq_n_u32(0); 1])));
					v164 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v131, v161), 1);
					{ let i = words1(v161); stj_u32(v131, orr_r(v164, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v169 = fla((cx.fp as u64).wrapping_add(17664), 216);
				i4977d39d6a90cef3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v96, a0);
				v171 = fla((cx.fp as u64).wrapping_add(40960), 216);
				cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(40960), &v96, 216);
				v173 = ld_u32(((cx.fp as u64).wrapping_add(17664)) as *const u8, iota(0), 216);
				v174 = (((cx.fp as u64).wrapping_add(17664).wrapping_add(first(&v96) as u64 * 216)) as *const u32).read_unaligned();
				v175 = i8536e15a512dc000(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v96, a2, a5, 1u32, v84, v174, true);
				v176 = ceq_r(v175, R([vdupq_n_u32(0); 1]));
				v177 = v176;
				v178 = bic_r(v96, v177);
				v179 = any(&v178);
				if v179 {
					v181 = i8536e15a512dc000(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v178, a2, a5, 1u32, v86, 0u32, false);
					v183 = bsl_r(v178, ceq_r(v181, R([vdupq_n_u32(0); 1])), v176);
					v186 = v183;
					break 'b16;
				} else {
					v186 = v176;
					break 'b16;
				}
			}
			'b19: {
				v187 = v186;
				v188 = bic_r(v96, v187);
				v189 = any(&v188);
				if v189 {
					v191 = i8536e15a512dc000(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v188, a2, a5, 1u32, v88, 0u32, false);
					v193 = bsl_r(v188, ceq_r(v191, R([vdupq_n_u32(0); 1])), v186);
					v196 = v193;
					break 'b19;
				} else {
					v196 = v186;
					break 'b19;
				}
			}
			v197 = v196;
			v198 = and_r(v96, v197);
			v199 = orr_r(v95, v198);
			v200 = bic_r(v96, v199);
			v201 = any(&v200);
			if v201 {
				'b24: {
					v203 = lda_u64(v41, v200);
					v205 = lda_u32(add64(v203, splat64(12u64 as u64)), v200);
					v206 = cne_r(v205, splat(0u32 as u32));
					v207 = ceq_r(v206, R([vdupq_n_u32(0); 1]));
					v208 = v207;
					v209 = and_r(v200, v208);
					v210 = any(&v209);
					if v210 {
						v213 = (words1(v50)[first(&v209) & 7] as u32);
						v214 = ia3824d8f3e0a4565(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v209, a2, a5, 1u32, v84, v213);
						v216 = bsl_r(v209, ceq_r(v214, R([vdupq_n_u32(0); 1])), v207);
						v219 = v216;
						break 'b24;
					} else {
						v219 = v207;
						break 'b24;
					}
				}
				'b27: {
					v220 = v219;
					v221 = bic_r(v200, v220);
					v222 = any(&v221);
					if v222 {
						v224 = (words1(v51)[first(&v221) & 7] as u32);
						v225 = ia3824d8f3e0a4565(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v221, a2, a5, 1u32, v88, v224);
						v227 = bsl_r(v221, ceq_r(v225, R([vdupq_n_u32(0); 1])), v219);
						v230 = v227;
						break 'b27;
					} else {
						v230 = v219;
						break 'b27;
					}
				}
				v231 = v230;
				v232 = and_r(v200, v231);
				v233 = orr_r(v199, v232);
				v234 = bic_r(v200, v233);
				v235 = any(&v234);
				if v235 {
					'b33: {
						(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
						(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
						(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
						v243 = a2.wrapping_add(336u64);
						(((v243 as u64)) as *mut u64).write_unaligned((l64(cat_w(v84, R([vdupq_n_u32(0); 1])))[last(&v234)] as u64));
						v246 = a2.wrapping_add(344u64);
						(((v246 as u64)) as *mut u64).write_unaligned((l64(cat_w(v86, R([vdupq_n_u32(0); 1])))[last(&v234)] as u64));
						v249 = a2.wrapping_add(352u64);
						(((v249 as u64)) as *mut u64).write_unaligned((l64(cat_w(v88, R([vdupq_n_u32(0); 1])))[last(&v234)] as u64));
						if v235 {
							v254 = 360u32;
							'l32: loop {
								(((a2.wrapping_add(((v254 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v235 {
									v262 = v254.wrapping_add(4u32);
									if v235 {
										if ((v262 < 432u32)) {
											v254 = v262;
											continue 'l32;
										} else {
											break 'b33;
										}
									} else {
										break 'b33;
									}
								} else {
									break 'b33;
								}
							}
						} else {
							break 'b33;
						}
					}
					'b41: {
						if v235 {
							v270 = 0u32;
							'l40: loop {
								v273 = a2.wrapping_add(((432u32.wrapping_add(v270) as u64)));
								v274 = lda_u64(v41, v234);
								v277 = lda_u32(add64(v274, splat64(((v270 as u64)) as u64)), v234);
								(((v273 as u64)) as *mut u32).write_unaligned((words1(v277)[last(&v234)] as u32));
								if v235 {
									v286 = v270.wrapping_add(4u32);
									if v235 {
										if ((v286 < 128u32)) {
											v270 = v286;
											continue 'l40;
										} else {
											break 'b41;
										}
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
						} else {
							break 'b41;
						}
					}
					'b52: {
						v280 = v206;
						v281 = and_r(v234, v280);
						v282 = any(&v281);
						if v282 {
							v294 = (words1(v50)[first(&v281) & 7] as u32);
							v295 = ibeea7b12bb8fb056(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v281, a0, a2, v294, a5);
							v297 = ceq_r(v295, splat(4294967295u32 as u32));
							v298 = and_r(v281, v297);
							v299 = orr_r(v233, v298);
							v300 = bic_r(v281, v299);
							v301 = any(&v300);
							if v301 {
								v308 = a2.wrapping_add(392u64);
								(((v308 as u64)) as *mut u64).write_unaligned((l64(cat_w(v295, R([vdupq_n_u32(0); 1])))[last(&v300)] as u64));
								v304 = v299;
								break 'b52;
							} else {
								v304 = v299;
								break 'b52;
							}
						} else {
							v304 = v233;
							break 'b52;
						}
					}
					v305 = bic_r(v234, v304);
					v306 = any(&v305);
					if v306 {
						v314 = lda_u32(add64(a3, splat64(32u64 as u64)), v305);
						v316 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v305, a5, a4, cat_w(v314, R([vdupq_n_u32(0); 1])));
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

/// `merge_sketch`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e98ba83dc68103d(cx: Cx) {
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
	i158826ff769cbb1b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `px_insert`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e9ba0854130a2e6(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: R<1>) {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: u32;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: u32;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v91: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: u32;
	v0 = k;
	v7 = 0u32;
	v16 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
	v19 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v16), 1);
	(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33) = (v0, 0u32, splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32));
	'l1: loop {
		v34 = any(&v21);
		if v34 {
			v37 = clt_r(splat(v22 as u32), v19);
			v38 = and_r(v21, v37);
			v39 = any(&v38);
			if v39 {
				'b8: {
					v42 = bsl_r(v38, v16, v23);
					v43 = add_r(v42, splat(4u32 as u32));
					v44 = 5u32.wrapping_mul(v22);
					v46 = 4u32.wrapping_mul(v44.wrapping_add(0u32));
					v47 = add_r(v43, splat(v46 as u32));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v24);
					v53 = cne_r(v51, a2);
					v54 = and_r(v38, v53);
					v55 = bic_r(v38, v54);
					v56 = any(&v55);
					if v56 {
						v59 = bsl_r(v55, v16, v25);
						v60 = add_r(v59, splat(4u32 as u32));
						v62 = 4u32.wrapping_mul(v44.wrapping_add(1u32));
						v63 = add_r(v60, splat(v62 as u32));
						v66 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v63), 1);
						v67 = bsl_r(v55, v66, v26);
						v68 = bsl_r(v55, v16, v27);
						v69 = add_r(v68, splat(4u32 as u32));
						v71 = 4u32.wrapping_mul(v44.wrapping_add(2u32));
						v72 = add_r(v69, splat(v71 as u32));
						v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v72), 1);
						v76 = bsl_r(v55, v75, v28);
						v77 = bsl_r(v55, v16, v29);
						v78 = add_r(v77, splat(4u32 as u32));
						v80 = 4u32.wrapping_mul(v44.wrapping_add(3u32));
						v81 = add_r(v78, splat(v80 as u32));
						v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v81), 1);
						v85 = bsl_r(v55, v84, v30);
						v86 = i7eb3e04f5e9024aa(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v55, a3, a4, a2, v67);
						v91 = add_r(v85, mul_r(splat(4u32 as u32), and_r(and_r(v86, sub_r(v76, splat(1u32 as u32))), splat(536870911u32 as u32))));
						v93 = add64(splat64(a0 as u64), cat_w(v91, R([vdupq_n_u32(0); 1])));
						v95 = { let a = at(0u64.wrapping_add((a0 as u64)), v91, 1); let xs = words1(add_r(a4, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v55); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						v96 = bsl_r(v55, v95, v31);
						v97 = bsl_r(v55, v16, v32);
						v98 = add_r(v97, splat(4u32 as u32));
						v100 = 4u32.wrapping_mul(v44.wrapping_add(4u32));
						v101 = add_r(v98, splat(v100 as u32));
						v104 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v101), 1);
						v105 = bsl_r(v55, v104, v33);
						v107 = add_r(v105, mul_r(splat(4u32 as u32), a4));
						{ let i = words1(v107); stj_u32(v55, v96, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v113, v114, v115, v116, v117, v118, v119, v120, v121) = (v59, v67, v68, v76, v77, v85, v96, v97, v105);
						break 'b8;
					} else {
						(v113, v114, v115, v116, v117, v118, v119, v120, v121) = (v25, v26, v27, v28, v29, v30, v31, v32, v33);
						break 'b8;
					}
				}
				if v39 {
					v123 = v22.wrapping_add(1u32);
					(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33) = (v38, v123, v42, v51, v113, v114, v115, v116, v117, v118, v119, v120, v121);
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

/// `wv_known_mask`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ea7c462167a1809(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v10: bool;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v28: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v62: u32;
	'b4: {
		v0 = k;
		v4 = 0u32;
		v10 = false;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26, v27) = (v0, 0u32, splat(v4 as u32), splat(v4 as u32), splat(if v10 { u32::MAX } else { 0 }), splat(0u32 as u32));
			'l3: loop {
				v28 = any(&v22);
				if v28 {
					v33 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v22);
					v34 = bsl_r(v22, v33, v24);
					v36 = clt_r(splat(v23 as u32), v34);
					v37 = and_r(v22, v36);
					v38 = any(&v37);
					if v38 {
						v45 = bsl_r(v37, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v23))) as u32)), v25);
						v48 = lda_u32(add64(a0, cat_w(v45, R([vdupq_n_u32(0); 1]))), v37);
						v49 = ceq_r(v48, splat(2u32 as u32));
						v51 = orr_r(v49, ceq_r(v48, splat(4u32 as u32)));
						v54 = bsl_r(v37, orr_r(v51, ceq_r(v48, splat(5u32 as u32))), v26);
						v55 = v54;
						v56 = and_r(v37, v55);
						v59 = bsl_r(v56, orr_r(v27, splat(1u32.wrapping_shl(v23 as u32) as u32)), v27);
						if v38 {
							v62 = v23.wrapping_add(1u32);
							(v22, v23, v24, v25, v26, v27) = (v37, v62, v34, v45, v54, v59);
							continue 'l3;
						} else {
							v20 = v59;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v18 = i71ab23c18793e1a0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

