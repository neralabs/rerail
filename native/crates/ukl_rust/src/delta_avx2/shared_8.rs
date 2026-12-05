//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `packed_perm`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2335d2297696ed9a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: i64;
	let mut v24: R<1>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v69: u32;
	'b4: {
		v5 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v13 = 0u64;
		v14 = (l64(a0)[first(&v5) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v22 = (((40u32 & ((!7u32)))) as i64);
			v24 = lda_u32(add64(a0, splat64(40u64 as u64)), v5);
			v30 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v22 as u64), mul64(sx64(v24), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v32 = lda_u32(add64(a0, splat64(12u64 as u64)), v5);
			(v38, v39, v40, v41) = (v5, 0u32, splat64(v13 as u64), v8);
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(splat(v39 as u32), v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v57 = add64(v30, splat64(((v39.wrapping_mul(200u32) as u64)) as u64));
							v59 = lda_u32(add64(v57, splat64(0u64 as u64)), v51);
							v61 = ceq_r(v59, a1);
							v62 = and_r(v51, v61);
							v63 = bsl_w(v62, v57, v40);
							v64 = orr_r(v41, v62);
							v65 = bic_r(v51, v64);
							v66 = any(&v65);
							if v66 {
								v69 = v39.wrapping_add(1u32);
								(v38, v39, v40, v41) = (v65, v69, v63, v64);
								continue 'l3;
							} else {
								(v44, v45) = (v64, v63);
								break 'b9;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b9;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b9;
					}
				}
				v46 = bic_r(v5, v44);
				v47 = bsl_w(v46, splat64(0u64 as u64), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = i4ae3f08414c411c9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v14, a1);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i233c4be73b3041f8(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v25: R<2>;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: i64;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v5 = k;
		v10 = ief0453d77d9ac769(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = ia51f675b8403b51f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10, a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = ief0453d77d9ac769(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, 0u32);
			v18 = ia51f675b8403b51f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v17, a1);
			v20 = i3bb3f741f79fbf2b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(8u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = i3bb3f741f79fbf2b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(72u64), a1);
				v31 = (v22 as i64);
				v35 = add64(v30, and_r(v18, splat64((((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))) as u64)));
				v38 = add64(v20, sar64(v18, (v31 as u32) % 64));
				v39 = (v22 as u64);
				v40 = shl64(v38, (v39 as u32) % 64);
				v43 = orr_r(v40, v35);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `runs_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23898f968db98891(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v33: R<1>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(616u64 as u64)), v2);
			v17 = add64(a0, v15);
			v19 = lda_u64(add64(a0, splat64(608u64 as u64)), v2);
			v25 = lda_u32(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v2);
			v29 = { let a = l64(add64(v17, mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v2); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v31 = ceq_r(v29, add_r(a1, splat(1u32 as u32)));
			v35 = v31;
			break 'b3;
		} else {
			v33 = i1e6ecc623586b89d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2389bf7867e80448(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v46: R<1>;
	'b3: {
		v3 = k;
		v12 = (l64(a0)[first(&v3) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = a1.wrapping_add(112u32);
			v21 = lda_u32(add64(a0, splat64(((v18 as u64)) as u64)), v3);
			v23 = v21;
			v25 = (v18 & ((18446744073709551608u64 as u32)));
			v27 = add_r(splat(v25 as u32), mul_r(v23, splat(8u32 as u32)));
			v30 = add_r(add_r(v27, mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
			v33 = lda_u32(add64(a0, cat_w(v30, R([vdupq_n_u32(0); 1]))), v3);
			v35 = v33;
			v37 = and_r(v30, splat(((18446744073709551612u64 as u32)) as u32));
			v39 = add_r(v37, mul_r(v35, splat(4u32 as u32)));
			v44 = lda_u32(add64(a0, cat_w(add_r(v39, mul_r(a3, splat(4u32 as u32))), R([vdupq_n_u32(0); 1]))), v3);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i276d68b534486f17(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `change_rows_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i240587541699fb9c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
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
					v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v52, v119);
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
				v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v52, v137);
				v139 = (((v136 as u64)) as *const u32).read_unaligned();
				v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v52, v139);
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

/// `wave_head_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2432e0140b38155c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v110: R<1>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v121: R<1>;
	let mut v123: R<2>;
	let mut v127: u32;
	let mut v129: u32;
	let mut v132: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
			if v53 {
				if ((0u32 < v42)) {
					v69 = 0u32;
					'l13: loop {
						'b18: {
							v75 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v76 = a4.wrapping_add(v75);
							v77 = a5.wrapping_add(v75);
							v82 = (((v76.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v83 = (v82 != 0u32);
							if v83 {
								'b19: {
									v93 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v94 = (v93 != 0u32);
									if v94 {
										v108 = splat(if v94 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v106 = bsl_r(v52, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
										v108 = v106;
										break 'b19;
									}
								}
								v110 = bsl_r(v52, ceq_r(v108, R([vdupq_n_u32(0); 1])), splat(if v83 { u32::MAX } else { 0 }));
								v97 = v110;
								break 'b18;
							} else {
								v97 = splat(if v83 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v98 = v97;
							v99 = and_r(v52, v98);
							v100 = any(&v99);
							if v100 {
								v115 = v76.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v116 = (((v115 as u64)) as *const u32).read_unaligned();
								(((v115 as u64)) as *mut u32).write_unaligned(v116.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v121 = bic_r(v52, v98);
							if v100 {
								v123 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v99, 176);
								v127 = 1u32;
								break 'b25;
							} else {
								v127 = v39;
								break 'b25;
							}
						}
						v129 = (words1(bsl_r(v121, splat(0u32 as u32), splat(v127 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v76, a3, v129);
						if v53 {
							v132 = v69.wrapping_add(1u32);
							if v53 {
								if ((v132 < v42)) {
									v69 = v132;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `perm_span`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24b9d1c835c8b5d1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v2: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v16: R<1>;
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
		v7 = add64(a0, splat64(8u64 as u64));
		v8 = add64(a0, splat64(72u64 as u64));
		v9 = ia5af45c90a0ee775(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = lda_u32(add64(v7, splat64(8u64 as u64)), v2);
		v17 = clt_r(v9, v16);
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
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
			v32 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `wave_gate_pick_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i250da63042d151e6(cx: Cx) {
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
	i48631504b345f78f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_of_stratum`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2517d294bafcf67e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v11: bool;
	let mut v27: R<1>;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	'b3: {
		v2 = k;
		v10 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v11 = (v10 == 4294967295u32);
		if v11 {
			v27 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v17 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a2));
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v17), 1);
			v21 = add_r(v20, splat(12u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v21), 1);
			v25 = ceq_r(v24, splat(v10 as u32));
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `same_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25a8b0390c53079d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: bool;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: i64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v36: R<1>;
	let mut v41: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		if ((0u32 < a5)) {
			(v15, v16, v17, v18) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v19 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v15, a0, a1, a2);
				v20 = fla((cx.fp as u64).wrapping_add(14080), 80);
				ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v15, a0, v19);
				v22 = fla((cx.fp as u64).wrapping_add(26112), 80);
				cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v15, 80);
				v24 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v15, v20, a2, splat(v16 as u32));
				v25 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v15, a3, a4, v16);
				v27 = ne64(v24, splat64(v25 as u64));
				v28 = and_r(v15, v27);
				v29 = bsl_r(v28, splat(if false { u32::MAX } else { 0 }), v17);
				v30 = orr_r(v18, v28);
				v31 = bic_r(v15, v30);
				v32 = any(&v31);
				if v32 {
					v41 = v16.wrapping_add(1u32);
					if v32 {
						if ((v41 < a5)) {
							(v15, v16, v17, v18) = (v31, v41, v29, v30);
							continue 'l3;
						} else {
							(v34, v35) = (v30, v29);
							break 'b4;
						}
					} else {
						(v34, v35) = (v30, v29);
						break 'b4;
					}
				} else {
					(v34, v35) = (v30, v29);
					break 'b4;
				}
			}
		} else {
			(v34, v35) = (v10, splat(if v12 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v36 = bic_r(v2, v34);
	return bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v35);
}

/// `src_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25b368668a91eb47(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u32;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v82: R<1>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: u64;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v105: R<2>;
	let mut v109: R<2>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v13 = fla((cx.fp as u64).wrapping_add(7424), 80);
		v15 = lda_u32(add64(a0, splat64(192u64 as u64)), v2);
		v16 = fla((cx.fp as u64).wrapping_add(9984), 80);
		v17 = (l64(a0)[first(&v2) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, v15);
			v24 = fla((cx.fp as u64).wrapping_add(27136), 80);
			cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(27136), &v2, 80);
			break 'b3;
		} else {
			ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v17, v15);
			v28 = fla((cx.fp as u64).wrapping_add(27136), 80);
			cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(27136), &v2, 80);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(9984), &v2, 80);
	(v33, v34, v35, v36) = (v2, a1, 0u32, v8);
	'l4: loop {
		'b9: {
			v37 = fla((cx.fp as u64).wrapping_add(7472), 80);
			v38 = ld_u32(((cx.fp as u64).wrapping_add(7472)) as *const u8, iota(0), 80);
			v39 = fla((cx.fp as u64).wrapping_add(7468), 80);
			v40 = ld_u32(((cx.fp as u64).wrapping_add(7468)) as *const u8, iota(0), 80);
			v41 = sub_r(v38, v40);
			v42 = i21d3b81b8b3750b8(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v33, v13);
			v43 = add_r(v41, v42);
			v44 = clt_r(v34, v43);
			v45 = v44;
			v46 = bic_r(v33, v45);
			v47 = v35.wrapping_add(1u32);
			v49 = lda_u32(add64(a0, splat64(196u64 as u64)), v46);
			v52 = orr_r(v44, ceq_r(splat(v47 as u32), v49));
			v53 = and_r(v33, v52);
			v54 = any(&v53);
			if v54 {
				'b10: {
					sta_u8(a3, v53, and_r(cge_r(v34, v41), splat(1)));
					v58 = cne_r(lda_u8(a3, v53), R([vdupq_n_u32(0); 1]));
					v59 = v58;
					v60 = and_r(v53, v59);
					v61 = bic_r(v53, v59);
					v62 = any(&v60);
					if v62 {
						v69 = fla((cx.fp as u64).wrapping_add(7440), 80);
						v70 = ld_u64(((cx.fp as u64).wrapping_add(7440)) as *const u8, iota(0), 80);
						v71 = ld_u64(((cx.fp as u64).wrapping_add(7440)) as *const u8, iota(0), 80);
						v73 = lda_u32(add64(v71, splat64(8u64 as u64)), v60);
						v76 = i55f78b1e73e4946f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v60, v70, 0u32, sub_r(add_r(v73, v34), v41), splat(1u32 as u32), 0u64);
						v78 = lo::<1, 2>(v76);
						v81 = v78;
						break 'b10;
					} else {
						v81 = splat(v12 as u32);
						break 'b10;
					}
				}
				v82 = ld_u32(((cx.fp as u64).wrapping_add(7468)) as *const u8, iota(0), 80);
				sta_u32(a2, v53, bsl_r(v61, add_r(v82, v34), v81));
				v86 = fla((cx.fp as u64).wrapping_add(15872), 80);
				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(7424), &v53, 80);
				v88 = orr_r(v36, v53);
				v65 = v88;
				break 'b9;
			} else {
				v65 = v36;
				break 'b9;
			}
		}
		'b15: {
			v66 = bic_r(v33, v65);
			v67 = any(&v66);
			if v67 {
				'b16: {
					v91 = bsl_r(v66, sub_r(v34, v43), v34);
					v92 = fla((cx.fp as u64).wrapping_add(7476), 80);
					v93 = ld_u32(((cx.fp as u64).wrapping_add(7476)) as *const u8, iota(0), 80);
					v94 = fla((cx.fp as u64).wrapping_add(13312), 80);
					v95 = (l64(a0)[first(&v66) & 7] as u64);
					v97 = eq64(a0, splat64(v95 as u64));
					v98 = bic_r(v66, v97);
					v99 = any(&v98);
					if v99 {
						if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v66, a0, v93);
						v105 = fla((cx.fp as u64).wrapping_add(27136), 80);
						cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(27136), &v66, 80);
						break 'b16;
					} else {
						ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v66, v95, v93);
						v109 = fla((cx.fp as u64).wrapping_add(27136), 80);
						cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(27136), &v66, 80);
						break 'b16;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(13312), &v66, 80);
				v102 = v91;
				break 'b15;
			} else {
				v102 = v34;
				break 'b15;
			}
		}
		if v67 {
			if v67 {
				(v33, v34, v35, v36) = (v66, v102, v47, v65);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `phase_enc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25ec3abdd4fc9b1f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v6: R<1>;
	let mut v18: i64;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v152: R<2>;
	let mut v163: R<1>;
	let mut v164: u32;
	let mut v161: R<2>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v173: R<2>;
	let mut v174: u64;
	let mut v175: u64;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: i64;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v225: bool;
	let mut v218: u32;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v227: R<1>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v379: R<1>;
	let mut v380: u32;
	let mut v247: R<2>;
	let mut v248: R<1>;
	let mut v250: R<2>;
	let mut v253: R<2>;
	let mut v381: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v269: bool;
	let mut v389: R<2>;
	let mut v391: R<2>;
	let mut v392: R<1>;
	let mut v393: R<2>;
	let mut v394: R<1>;
	let mut v400: R<1>;
	let mut v401: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: u64;
	let mut v406: u64;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v416: R<2>;
	let mut v418: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v424: R<2>;
	let mut v426: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v440: R<2>;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v448: R<2>;
	let mut v450: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: u64;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v461: R<1>;
	let mut v464: R<1>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: u64;
	let mut v284: u64;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: u64;
	let mut v304: R<2>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v357: R<2>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v367: R<2>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v373: u32;
	let mut v376: R<1>;
	let mut v473: u32;
	v6 = k;
	v18 = 0i64;
	v31 = add64(a0, splat64(328u64 as u64));
	v32 = lda_u32(v31, v6);
	v33 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v32); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v34 = lda_u32(v31, v6);
	v35 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v34); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v36 = add64(a0, splat64(240u64 as u64));
	v38 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v39 = ibf59442ce718de9c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v6, v36, v38, v33);
	v41 = ceq_r(v39, splat(0u32 as u32));
	v42 = and_r(v6, v41);
	v43 = bic_r(v6, v42);
	v44 = any(&v43);
	if v44 {
		'b5: {
			v46 = fla((cx.fp as u64).wrapping_add(12288), 32);
			v48 = lda_u32(add64(a0, splat64(312u64 as u64)), v43);
			v50 = ceq_r(v48, splat(2u32 as u32));
			v51 = bic_r(v43, v50);
			v52 = mul_r(v35, splat(128u32 as u32));
			v54 = bsl_r(v51, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
			v55 = fla((cx.fp as u64).wrapping_add(13312), 32);
			v56 = (l64(v36)[first(&v43) & 7] as u64);
			v58 = eq64(v36, splat64(v56 as u64));
			v59 = bic_r(v43, v58);
			v60 = any(&v59);
			if v60 {
				ic560e69ceaad8712(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v43, v36, v33, splat(0u32 as u32), v54);
				v64 = fla((cx.fp as u64).wrapping_add(41984), 32);
				cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(41984), &v43, 32);
				break 'b5;
			} else {
				i11e89440366a5550(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v43, v56, v33, splat(0u32 as u32), v54);
				v68 = fla((cx.fp as u64).wrapping_add(41984), 32);
				cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(41984), &v43, 32);
				break 'b5;
			}
		}
		'b8: {
			cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(13312), &v43, 32);
			v72 = fla((cx.fp as u64).wrapping_add(12304), 32);
			v73 = ld_u32(((cx.fp as u64).wrapping_add(12304)) as *const u8, iota(0), 32);
			v74 = sub_r(v52, v73);
			v75 = fla((cx.fp as u64).wrapping_add(12308), 32);
			v76 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v77 = add_r(v74, splat(128u32 as u32));
			v79 = clt_r(v76, v77);
			v80 = bic_r(v43, v79);
			v81 = bsl_r(v80, v77, v76);
			v82 = ceq_r(v39, splat(6u32 as u32));
			v83 = i1a81050a9d852f9f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v43, a0, v46, splat(0u32 as u32));
			v84 = fla((cx.fp as u64).wrapping_add(48128), 32);
			cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(12288), &v43, 32);
			v86 = v82;
			v87 = and_r(v43, v86);
			v88 = ld_u32(((cx.fp as u64).wrapping_add(48128)) as *const u8, iota(0), 32);
			v91 = and_r(v82, ceq_r(v88, splat(0u32 as u32)));
			v92 = and_r(v43, v91);
			v93 = bic_r(v43, v91);
			v94 = any(&v92);
			if v94 {
				v96 = fla((cx.fp as u64).wrapping_add(48144), 32);
				v97 = ld_u32(((cx.fp as u64).wrapping_add(48144)) as *const u8, iota(0), 32);
				v99 = id25332c0ef08b1f6(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v92, a0, add_r(v97, splat(0u32 as u32)), splat(0u32 as u32));
				v102 = v99;
				break 'b8;
			} else {
				v102 = splat64(v18 as u64);
				break 'b8;
			}
		}
		'b11: {
			v103 = bsl_w(v93, splat64((0i64 as i64) as u64), v102);
			v104 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v106 = i1a81050a9d852f9f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v43, a0, v46, sub_r(v104, splat(1u32 as u32)));
			v107 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v108 = sub_r(v107, splat(1u32 as u32));
			cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(12288), &v43, 32);
			v110 = ld_u32(((cx.fp as u64).wrapping_add(48128)) as *const u8, iota(0), 32);
			v113 = and_r(v82, ceq_r(v110, splat(0u32 as u32)));
			v114 = and_r(v43, v113);
			v115 = bic_r(v43, v113);
			v116 = any(&v114);
			if v116 {
				v118 = fla((cx.fp as u64).wrapping_add(48144), 32);
				v119 = ld_u32(((cx.fp as u64).wrapping_add(48144)) as *const u8, iota(0), 32);
				v121 = id25332c0ef08b1f6(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v114, a0, add_r(v119, v108), splat(0u32 as u32));
				v124 = v121;
				break 'b11;
			} else {
				v124 = splat64(v18 as u64);
				break 'b11;
			}
		}
		'b14: {
			v125 = bsl_w(v115, splat64((0i64 as i64) as u64), v124);
			v126 = cgt_r(v74, splat(0u32 as u32));
			v127 = v126;
			v128 = and_r(v43, v127);
			v129 = bic_r(v43, v127);
			v130 = any(&v128);
			if v130 {
				v133 = i1a81050a9d852f9f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v128, a0, v46, sub_r(v74, splat(1u32 as u32)));
				v136 = v133;
				break 'b14;
			} else {
				v136 = splat64(v18 as u64);
				break 'b14;
			}
		}
		'b19: {
			v137 = bsl_w(v129, splat64((0i64 as i64) as u64), v136);
			if v130 {
				'b20: {
					v139 = sub_r(v74, splat(1u32 as u32));
					cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(12288), &v128, 32);
					v141 = and_r(v128, v86);
					v142 = ld_u32(((cx.fp as u64).wrapping_add(48128)) as *const u8, iota(0), 32);
					v145 = and_r(v82, ceq_r(v142, splat(0u32 as u32)));
					v146 = and_r(v128, v145);
					v147 = bic_r(v128, v145);
					v148 = any(&v146);
					if v148 {
						v154 = fla((cx.fp as u64).wrapping_add(48144), 32);
						v155 = ld_u32(((cx.fp as u64).wrapping_add(48144)) as *const u8, iota(0), 32);
						v157 = id25332c0ef08b1f6(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v146, a0, add_r(v155, v139), splat(0u32 as u32));
						v160 = v157;
						break 'b20;
					} else {
						v160 = splat64(v18 as u64);
						break 'b20;
					}
				}
				v161 = bsl_w(v147, splat64((0i64 as i64) as u64), v160);
				v151 = v161;
				break 'b19;
			} else {
				v151 = splat64(v18 as u64);
				break 'b19;
			}
		}
		v152 = bsl_w(v129, splat64((0i64 as i64) as u64), v151);
		(v163, v164) = (v43, 0u32);
		'l21: loop {
			'b26: {
				v165 = any(&v163);
				if v165 {
					v168 = clt_r(splat(v164 as u32), v39);
					v169 = and_r(v163, v168);
					v170 = any(&v169);
					if v170 {
						v173 = fla((cx.fp as u64).wrapping_add(15104), 48);
						v174 = (v164 as u64);
						v175 = v174.wrapping_mul(8u64);
						v176 = add64(v173, splat64(v175 as u64));
						v177 = i3111462fb6eaa0d4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v169, v164, v83, v103);
						{ let i = words1(iota(0)); stj_u64(v169, v177, |j| (((cx.fp as u64).wrapping_add(15104).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v179 = fla((cx.fp as u64).wrapping_add(16640), 48);
						v180 = add64(v179, splat64(v175 as u64));
						v181 = ld_u64(((cx.fp as u64).wrapping_add(15104).wrapping_add((v175 as u64))) as *const u8, iota(0), 48);
						v182 = i3111462fb6eaa0d4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v169, v164, v106, v125);
						v183 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
						v184 = iecaa55c08abd065e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v169, v181, v182, v183);
						{ let i = words1(iota(0)); stj_u64(v169, v184, |j| (((cx.fp as u64).wrapping_add(16640).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v186 = fla((cx.fp as u64).wrapping_add(18176), 48);
						{ let i = words1(iota(0)); stj_u64(v169, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(18176).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v189 = fla((cx.fp as u64).wrapping_add(19712), 48);
						v190 = add64(v189, splat64(v175 as u64));
						v191 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						{ let i = words1(iota(0)); stj_u64(v169, splat64(v191 as u64), |j| (((cx.fp as u64).wrapping_add(19712).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v193 = fla((cx.fp as u64).wrapping_add(21248), 48);
						v194 = add64(v193, splat64(v175 as u64));
						v195 = i3111462fb6eaa0d4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v169, v164, v137, v152);
						{ let i = words1(iota(0)); stj_u64(v169, v195, |j| (((cx.fp as u64).wrapping_add(21248).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v197 = fla((cx.fp as u64).wrapping_add(22784), 48);
						v198 = add64(v197, splat64(v175 as u64));
						{ let i = words1(iota(0)); stj_u64(v169, splat64(((!0u64)) as u64), |j| (((cx.fp as u64).wrapping_add(22784).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v201 = fla((cx.fp as u64).wrapping_add(25856), 48);
						{ let i = words1(iota(0)); stj_u64(v169, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(25856).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v204 = fla((cx.fp as u64).wrapping_add(24320), 48);
						{ let i = words1(iota(0)); stj_u64(v169, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(24320).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v207 = fla((cx.fp as u64).wrapping_add(27392), 48);
						{ let i = words1(iota(0)); stj_u64(v169, splat64(v191 as u64), |j| (((cx.fp as u64).wrapping_add(27392).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v210 = fla((cx.fp as u64).wrapping_add(28928), 24);
						v211 = v174.wrapping_mul(4u64);
						{ let i = words1(iota(0)); stj_u32(v169, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(28928).wrapping_add((v211 as u64))).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v214 = bic_r(v169, v42);
						v215 = any(&v214);
						if v215 {
							v218 = v164.wrapping_add(1u32);
							(v163, v164) = (v214, v218);
							continue 'l21;
						} else {
							(v221, v222, v223, v224) = (v43, v74, splat(if false { u32::MAX } else { 0 }), v126);
							break 'b26;
						}
					} else {
						(v221, v222, v223, v224) = (v43, v74, splat(if false { u32::MAX } else { 0 }), v126);
						break 'b26;
					}
				} else {
					(v221, v222, v223, v224) = (v43, v74, splat(if false { u32::MAX } else { 0 }), v126);
					break 'b26;
				}
			}
			'l26: loop {
				'b33: {
					v225 = any(&v221);
					if v225 {
						v230 = clt_r(v222, v81);
						v231 = and_r(v221, v230);
						v232 = any(&v231);
						if v232 {
							'b37: {
								v235 = i1a81050a9d852f9f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v231, a0, v46, v222);
								cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(12288), &v231, 32);
								v237 = and_r(v231, v86);
								v238 = ld_u32(((cx.fp as u64).wrapping_add(48128)) as *const u8, iota(0), 32);
								v241 = and_r(v82, ceq_r(v238, splat(0u32 as u32)));
								v242 = and_r(v231, v241);
								v243 = bic_r(v231, v241);
								v244 = any(&v242);
								if v244 {
									v247 = fla((cx.fp as u64).wrapping_add(48144), 32);
									v248 = ld_u32(((cx.fp as u64).wrapping_add(48144)) as *const u8, iota(0), 32);
									v250 = id25332c0ef08b1f6(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v242, a0, add_r(v248, v222), splat(0u32 as u32));
									v253 = v250;
									break 'b37;
								} else {
									v253 = splat64(v18 as u64);
									break 'b37;
								}
							}
							v254 = bsl_w(v243, splat64((0i64 as i64) as u64), v253);
							v255 = v235;
							v258 = sub64(v255, v254);
							v259 = eor_r(v235, v254);
							v265 = bsl_r(v231, orr_r(v223, and_r(v82, lt64s(and_r(v259, eor_r(v235, v258)), splat64((0i64 as i64) as u64)))), v223);
							(v267, v268) = (v231, 0u32);
							'l40: loop {
								'b49: {
									v269 = any(&v267);
									if v269 {
										v276 = clt_r(splat(v268 as u32), v39);
										v277 = and_r(v267, v276);
										v278 = any(&v277);
										if v278 {
											v281 = i3111462fb6eaa0d4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v277, v268, v235, v254);
											v282 = fla((cx.fp as u64).wrapping_add(18176), 48);
											v283 = (v268 as u64);
											v284 = v283.wrapping_mul(8u64);
											v285 = add64(v282, splat64(v284 as u64));
											v286 = ld_u64(((cx.fp as u64).wrapping_add(18176).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											v288 = lt64s(v281, v286);
											v289 = bic_r(v277, v288);
											v290 = ld_u64(((cx.fp as u64).wrapping_add(18176).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v277, bsl_w(v289, v290, v281), |j| (((cx.fp as u64).wrapping_add(18176).wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v293 = fla((cx.fp as u64).wrapping_add(19712), 48);
											v294 = add64(v293, splat64(v284 as u64));
											v295 = ld_u64(((cx.fp as u64).wrapping_add(19712).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											v297 = lt64s(v295, v281);
											v298 = bic_r(v277, v297);
											v299 = ld_u64(((cx.fp as u64).wrapping_add(19712).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v277, bsl_w(v298, v299, v281), |j| (((cx.fp as u64).wrapping_add(19712).wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v302 = fla((cx.fp as u64).wrapping_add(28928), 24);
											v303 = v283.wrapping_mul(4u64);
											v304 = add64(v302, splat64(v303 as u64));
											v305 = ceq_r(v224, R([vdupq_n_u32(0); 1]));
											v306 = v305;
											v307 = bic_r(v277, v306);
											v308 = fla((cx.fp as u64).wrapping_add(21248), 48);
											v309 = add64(v308, splat64(v284 as u64));
											v310 = ld_u64(((cx.fp as u64).wrapping_add(21248).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											v313 = orr_r(v305, ne64(v281, v310));
											v314 = bic_r(v277, v313);
											v315 = bsl_r(v314, splat(0u32 as u32), splat(1u32 as u32));
											v316 = ld_u32(((cx.fp as u64).wrapping_add(28928).wrapping_add((v303 as u64))) as *const u8, iota(0), 24);
											{ let i = words1(iota(0)); stj_u32(v277, add_r(v316, v315), |j| (((cx.fp as u64).wrapping_add(28928).wrapping_add((v303 as u64))).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
											{ let i = words1(iota(0)); stj_u64(v277, v281, |j| (((cx.fp as u64).wrapping_add(21248).wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v320 = fla((cx.fp as u64).wrapping_add(33280), 16);
											v321 = fla((cx.fp as u64).wrapping_add(15104), 48);
											v323 = ld_u64(((cx.fp as u64).wrapping_add(15104).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											v324 = fla((cx.fp as u64).wrapping_add(16640), 48);
											v326 = ld_u64(((cx.fp as u64).wrapping_add(16640).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											v327 = fla((cx.fp as u64).wrapping_add(33792), 16);
											ibea618a69efb74bd(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v277, v281, v323, v222, v326);
											v329 = fla((cx.fp as u64).wrapping_add(41472), 16);
											cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(41472), &v277, 16);
											cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(33792), &v277, 16);
											v332 = fla((cx.fp as u64).wrapping_add(34304), 16);
											v333 = fla((cx.fp as u64).wrapping_add(22784), 48);
											v334 = add64(v333, splat64(v284 as u64));
											v335 = ld_u64(((cx.fp as u64).wrapping_add(22784).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v277, v335, |j| (((cx.fp as u64).wrapping_add(34304)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v337 = fla((cx.fp as u64).wrapping_add(34312), 16);
											v338 = fla((cx.fp as u64).wrapping_add(25856), 48);
											v339 = add64(v338, splat64(v284 as u64));
											v340 = ld_u64(((cx.fp as u64).wrapping_add(25856).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v277, v340, |j| (((cx.fp as u64).wrapping_add(34312)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v342 = fla((cx.fp as u64).wrapping_add(34816), 16);
											v343 = fla((cx.fp as u64).wrapping_add(24320), 48);
											v344 = add64(v343, splat64(v284 as u64));
											v345 = ld_u64(((cx.fp as u64).wrapping_add(24320).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v277, v345, |j| (((cx.fp as u64).wrapping_add(34816)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v347 = fla((cx.fp as u64).wrapping_add(34824), 16);
											v348 = fla((cx.fp as u64).wrapping_add(27392), 48);
											v349 = add64(v348, splat64(v284 as u64));
											v350 = ld_u64(((cx.fp as u64).wrapping_add(27392).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v277, v350, |j| (((cx.fp as u64).wrapping_add(34824)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v352 = fla((cx.fp as u64).wrapping_add(35328), 16);
											i4703cd2a0ded8678(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v277, v332, v320);
											v354 = fla((cx.fp as u64).wrapping_add(38400), 16);
											cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(38400), &v277, 16);
											cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(35328), &v277, 16);
											v357 = fla((cx.fp as u64).wrapping_add(35840), 16);
											i153bdae4b9c9d3f8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v277, v342, v320);
											cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(38400), &v277, 16);
											cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(35840), &v277, 16);
											v361 = ld_u64(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 16);
											{ let i = words1(iota(0)); stj_u64(v277, v361, |j| (((cx.fp as u64).wrapping_add(22784).wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v363 = ld_u64(((cx.fp as u64).wrapping_add(34312)) as *const u8, iota(0), 16);
											{ let i = words1(iota(0)); stj_u64(v277, v363, |j| (((cx.fp as u64).wrapping_add(25856).wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v365 = ld_u64(((cx.fp as u64).wrapping_add(34816)) as *const u8, iota(0), 16);
											{ let i = words1(iota(0)); stj_u64(v277, v365, |j| (((cx.fp as u64).wrapping_add(24320).wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v367 = ld_u64(((cx.fp as u64).wrapping_add(34824)) as *const u8, iota(0), 16);
											{ let i = words1(iota(0)); stj_u64(v277, v367, |j| (((cx.fp as u64).wrapping_add(27392).wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v369 = bic_r(v277, v42);
											v370 = any(&v369);
											if v370 {
												v373 = v268.wrapping_add(1u32);
												(v267, v268) = (v369, v373);
												continue 'l40;
											} else {
												break 'b49;
											}
										} else {
											break 'b49;
										}
									} else {
										break 'b49;
									}
								}
								v271 = bic_r(v231, v42);
								v272 = bsl_r(v271, splat(if true { u32::MAX } else { 0 }), v224);
								v273 = any(&v271);
								if v273 {
									v376 = add_r(v222, splat(1u32 as u32));
									(v221, v222, v223, v224) = (v271, v376, v265, v272);
									continue 'l26;
								} else {
									v227 = v265;
									break 'b33;
								}
							}
						} else {
							v227 = v223;
							break 'b33;
						}
					} else {
						v227 = v223;
						break 'b33;
					}
				}
				(v379, v380) = (v43, 0u32);
				'l36: loop {
					v381 = any(&v379);
					if v381 {
						v384 = clt_r(splat(v380 as u32), v39);
						v385 = and_r(v379, v384);
						v386 = any(&v385);
						if v386 {
							'b50: {
								v389 = fla((cx.fp as u64).wrapping_add(36864), 104);
								cpy(at((cx.fp as u64).wrapping_add(36864), iota(0), 104), l64(v36), &v385, 104);
								v391 = fla((cx.fp as u64).wrapping_add(36900), 104);
								v392 = ld_u32(((cx.fp as u64).wrapping_add(36900)) as *const u8, iota(0), 104);
								v393 = fla((cx.fp as u64).wrapping_add(36952), 104);
								v394 = ld_u32(((cx.fp as u64).wrapping_add(36952)) as *const u8, iota(0), 104);
								v400 = add_r(v392, mul_r(add_r(mul_r(add_r(mul_r(v33, v394), v35), splat(6u32 as u32)), splat(v380 as u32)), splat(64u32 as u32)));
								v401 = lda_u64(v36, v385);
								v403 = add64(v401, cat_w(v400, R([vdupq_n_u32(0); 1])));
								v404 = fla((cx.fp as u64).wrapping_add(18176), 48);
								v405 = (v380 as u64);
								v406 = v405.wrapping_mul(8u64);
								v408 = ld_u64(((cx.fp as u64).wrapping_add(18176).wrapping_add((v406 as u64))) as *const u8, iota(0), 48);
								sta_u64(v403, v385, v408);
								v410 = lda_u64(v36, v385);
								v413 = add64(v410, cat_w(add_r(v400, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
								v414 = fla((cx.fp as u64).wrapping_add(19712), 48);
								v416 = ld_u64(((cx.fp as u64).wrapping_add(19712).wrapping_add((v406 as u64))) as *const u8, iota(0), 48);
								sta_u64(v413, v385, v416);
								v418 = lda_u64(v36, v385);
								v421 = add64(v418, cat_w(add_r(v400, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
								v422 = fla((cx.fp as u64).wrapping_add(22784), 48);
								v424 = ld_u64(((cx.fp as u64).wrapping_add(22784).wrapping_add((v406 as u64))) as *const u8, iota(0), 48);
								sta_u64(v421, v385, v424);
								v426 = lda_u64(v36, v385);
								v429 = add64(v426, cat_w(add_r(v400, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
								v430 = fla((cx.fp as u64).wrapping_add(25856), 48);
								v432 = ld_u64(((cx.fp as u64).wrapping_add(25856).wrapping_add((v406 as u64))) as *const u8, iota(0), 48);
								sta_u64(v429, v385, v432);
								v434 = lda_u64(v36, v385);
								v437 = add64(v434, cat_w(add_r(v400, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
								v438 = fla((cx.fp as u64).wrapping_add(24320), 48);
								v440 = ld_u64(((cx.fp as u64).wrapping_add(24320).wrapping_add((v406 as u64))) as *const u8, iota(0), 48);
								sta_u64(v437, v385, v440);
								v442 = lda_u64(v36, v385);
								v445 = add64(v442, cat_w(add_r(v400, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
								v446 = fla((cx.fp as u64).wrapping_add(27392), 48);
								v448 = ld_u64(((cx.fp as u64).wrapping_add(27392).wrapping_add((v406 as u64))) as *const u8, iota(0), 48);
								sta_u64(v445, v385, v448);
								v450 = lda_u64(v36, v385);
								v453 = add64(v450, cat_w(add_r(v400, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
								v454 = fla((cx.fp as u64).wrapping_add(28928), 24);
								v455 = v405.wrapping_mul(4u64);
								v457 = ld_u32(((cx.fp as u64).wrapping_add(28928).wrapping_add((v455 as u64))) as *const u8, iota(0), 24);
								v458 = (v380 == 0u32);
								if v458 {
									v461 = bsl_r(v385, v227, splat(if v458 { u32::MAX } else { 0 }));
									v464 = v461;
									break 'b50;
								} else {
									v464 = splat(if v458 { u32::MAX } else { 0 });
									break 'b50;
								}
							}
							v465 = v464;
							v466 = bic_r(v385, v465);
							sta_u32(v453, v385, orr_r(v457, bsl_r(v466, splat(0u32 as u32), splat(65536u32 as u32))));
							v470 = bic_r(v385, v42);
							v471 = any(&v470);
							if v471 {
								v473 = v380.wrapping_add(1u32);
								(v379, v380) = (v470, v473);
								continue 'l36;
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
	} else {
		return ;
	}
}

