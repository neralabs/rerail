//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `src_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a385651ab7ef82e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: bool) {
	let mut v6: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: u32;
	let mut v26: u64;
	let mut v30: R<2>;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v60: u64;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v71: R<2>;
	let mut v72: u64;
	let mut v73: u32;
	let mut v75: R<2>;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v86: u32;
	let mut v90: R<2>;
	let mut v92: u32;
	let mut v93: u32;
	let mut v96: R<1>;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: bool;
	let mut v118: R<2>;
	let mut v123: u32;
	let mut v126: u32;
	v6 = k;
	v21 = fla((cx.fp as u64).wrapping_add(6400), 216);
	cpy(at((cx.fp as u64).wrapping_add(6400), iota(0), 216), [(a0 as u64); 8], &v6, 176);
	v23 = fla((cx.fp as u64).wrapping_add(6584), 216);
	v25 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v26 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v25);
	{ let i = words1(iota(0)); stj_u64(v6, splat64(v26.wrapping_add(432u64) as u64), |j| (((cx.fp as u64).wrapping_add(6584)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	if a3 {
		v30 = fla((cx.fp as u64).wrapping_add(6576), 216);
		v32 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v33 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v32);
		{ let i = words1(iota(0)); stj_u64(v6, splat64(v33 as u64), |j| (((cx.fp as u64).wrapping_add(6576)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v35 = fla((cx.fp as u64).wrapping_add(6592), 216);
		v36 = ld_u64(((cx.fp as u64).wrapping_add(6576)) as *const u8, iota(0), 216);
		{ let i = words1(iota(0)); stj_u64(v6, add64(v36, splat64(344u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6592)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v39 = fla((cx.fp as u64).wrapping_add(6608), 216);
		v40 = (((a2 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v6, splat(v40 as u32), |j| (((cx.fp as u64).wrapping_add(6608)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v42 = fla((cx.fp as u64).wrapping_add(6612), 216);
		v43 = ld_u64(((cx.fp as u64).wrapping_add(6576)) as *const u8, iota(0), 216);
		v45 = lda_u32(add64(v43, splat64(336u64 as u64)), v6);
		v47 = lda_u32(add64(v43, splat64(332u64 as u64)), v6);
		v49 = clt_r(v45, v47);
		v50 = bic_r(v6, v49);
		{ let i = words1(iota(0)); stj_u32(v6, bsl_r(v50, v47, v45), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v53 = fla((cx.fp as u64).wrapping_add(6600), 216);
		{ let i = words1(iota(0)); stj_u32(v6, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6600)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v55 = fla((cx.fp as u64).wrapping_add(6604), 216);
		{ let i = words1(iota(0)); stj_u32(v6, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6604)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v57 = fla((cx.fp as u64).wrapping_add(19968), 216);
		cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(6400), &v6, 216);
		return ;
	} else {
		'b5: {
			v60 = (cx.fp as u64).wrapping_add(13312);
			core::ptr::copy((a2 as u64) as *const u8, (v60 as u64) as *mut u8, 20);
			v62 = fla((cx.fp as u64).wrapping_add(6576), 216);
			{ let i = words1(iota(0)); stj_u64(v6, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6576)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v64 = fla((cx.fp as u64).wrapping_add(6600), 216);
			v65 = (((v60 as u64)) as *const u32).read_unaligned();
			{ let i = words1(iota(0)); stj_u32(v6, splat(v65 as u32), |j| (((cx.fp as u64).wrapping_add(6600)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v67 = fla((cx.fp as u64).wrapping_add(6604), 216);
			v68 = (cx.fp as u64).wrapping_add(13316);
			v69 = (((v68 as u64)) as *const u32).read_unaligned();
			{ let i = words1(iota(0)); stj_u32(v6, splat(v69 as u32), |j| (((cx.fp as u64).wrapping_add(6604)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v71 = fla((cx.fp as u64).wrapping_add(6608), 216);
			v72 = (cx.fp as u64).wrapping_add(13320);
			v73 = (((v72 as u64)) as *const u32).read_unaligned();
			{ let i = words1(iota(0)); stj_u32(v6, splat(v73 as u32), |j| (((cx.fp as u64).wrapping_add(6608)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v75 = fla((cx.fp as u64).wrapping_add(6592), 216);
			v76 = (((v60 as u64)) as *const u32).read_unaligned();
			v77 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v76);
			v78 = (((v60 as u64)) as *const u32).read_unaligned();
			v79 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v78);
			v81 = (((v79.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v81 == 810440018u32)) {
				v86 = 344u32;
				break 'b5;
			} else {
				v86 = 432u32;
				break 'b5;
			}
		}
		'b9: {
			{ let i = words1(iota(0)); stj_u64(v6, splat64(v77.wrapping_add(((v86 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(6592)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v90 = fla((cx.fp as u64).wrapping_add(6612), 216);
			{ let i = words1(iota(0)); stj_u32(v6, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v92 = (((v60 as u64)) as *const u32).read_unaligned();
			v93 = (((v68 as u64)) as *const u32).read_unaligned();
			if ((0u32 < v93)) {
				(v96, v97) = (splat(v92 as u32), 0u32);
				'l8: loop {
					v98 = fla((cx.fp as u64).wrapping_add(14592), 80);
					v99 = fla((cx.fp as u64).wrapping_add(17152), 80);
					ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v96);
					v101 = fla((cx.fp as u64).wrapping_add(35840), 80);
					cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(35840), &v6, 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(17152), &v6, 80);
					v105 = ld_u32(((cx.fp as u64).wrapping_add(17152).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v107 = ld_u32(((cx.fp as u64).wrapping_add(17152).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v109 = ld_u32(((cx.fp as u64).wrapping_add(17152).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v110 = sub_r(v107, v105);
					v111 = i21d3b81b8b3750b8(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, v98);
					v112 = add_r(v110, v111);
					v113 = ld_u32(((cx.fp as u64).wrapping_add(6612)) as *const u8, iota(0), 216);
					{ let i = words1(iota(0)); stj_u32(v6, add_r(v113, v112), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
					v116 = any(&v6);
					if v116 {
						v123 = v97.wrapping_add(1u32);
						if v116 {
							v126 = (((v68 as u64)) as *const u32).read_unaligned();
							if ((v123 < v126)) {
								(v96, v97) = (v109, v123);
								continue 'l8;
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
			} else {
				break 'b9;
			}
		}
		v118 = fla((cx.fp as u64).wrapping_add(19968), 216);
		cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(6400), &v6, 216);
		return ;
	}
}

/// `ukl_blocks`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a45b1a36411de31(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64) {
	let mut v0: R<1>;
	let mut v43: u64;
	v0 = k;
	v43 = (cx.fp as u64).wrapping_add(10752);
	(((v43.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v43.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v43.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v43.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(a3);
	(((v43.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(a4);
	(((v43.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(a5);
	(((v43.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(a6);
	(((v43.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(a7);
	(((v43.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(a8);
	(((v43.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(a9);
	(((v43.wrapping_add(80u64) as u64)) as *mut u64).write_unaligned(a10);
	(((v43.wrapping_add(88u64) as u64)) as *mut u64).write_unaligned(a11);
	(((v43.wrapping_add(96u64) as u64)) as *mut u64).write_unaligned(a12);
	(((v43.wrapping_add(104u64) as u64)) as *mut u64).write_unaligned(a13);
	(((v43.wrapping_add(112u64) as u64)) as *mut u64).write_unaligned(a14);
	(((v43.wrapping_add(120u64) as u64)) as *mut u64).write_unaligned(a15);
	(((v43.wrapping_add(128u64) as u64)) as *mut u64).write_unaligned(a16);
	(((v43.wrapping_add(136u64) as u64)) as *mut u64).write_unaligned(a17);
	(((v43.wrapping_add(144u64) as u64)) as *mut u64).write_unaligned(a18);
	(((v43.wrapping_add(152u64) as u64)) as *mut u64).write_unaligned(a19);
	(((v43.wrapping_add(160u64) as u64)) as *mut u64).write_unaligned(a20);
	return ;
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a7541f60362b280(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v25 = and_r(v22, splat(((!a3.wrapping_sub(1u32))) as u32));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 1]));
			v29 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v26, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words1(v18); let ys = words1(add_r(v25, a2)); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `ord_place_pass`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a927beec5b08641(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = a4;
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = a4;
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = i8ee1ceb9629f4c25(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 1])));
	v35 = add_r(splat(v19 as u32), mul_r(splat(4u32 as u32), a7));
	v38 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	{ let i = words1(v31); stj_u32(v0, v38, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ada18c0469cf26e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v29: R<2>;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	'b3: {
		v4 = k;
		v20 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v22 = (v20.wrapping_shr(12u32 as u32) & 15u32);
		v24 = i14bcbca13287e772(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v4, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
		v29 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a0, v24, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), splat(v22 as u32)), 8u32);
		if ((v22 >= 8u32)) {
			v32 = (!0u64);
			v39 = v32;
			break 'b3;
		} else {
			v37 = 1u64.wrapping_shl(((v22.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v39 = v37;
			break 'b3;
		}
	}
	return and_r(v29, splat64(v39 as u64));
}

/// `packed_perm`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ae3f08414c411c9(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v13: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v48: R<1>;
	let mut v53: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v5, 0u32, splat64(v13 as u64), v9);
			'l3: loop {
				v35 = v24.wrapping_add(((v30.wrapping_mul(200u32) as u64)));
				v37 = (((base_on(&v29, (v35.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
				v39 = ceq_r(splat(v37 as u32), a1);
				v40 = and_r(v29, v39);
				v41 = bsl_w(v40, splat64(v35 as u64), v31);
				v42 = orr_r(v32, v40);
				v43 = bic_r(v29, v42);
				v44 = any(&v43);
				if v44 {
					v53 = v30.wrapping_add(1u32);
					if v44 {
						if ((v53 < v26)) {
							(v29, v30, v31, v32) = (v43, v53, v41, v42);
							continue 'l3;
						} else {
							(v46, v47) = (v42, v41);
							break 'b4;
						}
					} else {
						(v46, v47) = (v42, v41);
						break 'b4;
					}
				} else {
					(v46, v47) = (v42, v41);
					break 'b4;
				}
			}
		} else {
			(v46, v47) = (v9, splat64(v13 as u64));
			break 'b4;
		}
	}
	v48 = bic_r(v5, v46);
	return bsl_w(v48, splat64(0u64 as u64), v47);
}

/// `wv_index`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b034d7dde47fd12(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = add64(a0, splat64(8u64 as u64));
	v11 = lda_u64(v10, v1);
	v12 = add64(a0, splat64(40u64 as u64));
	v13 = lda_u64(v10, v1);
	v14 = i41de265baa496b53(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v11, v12, v13, a1);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = ic33c0990f38c0725(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, v17);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = lda_u64(v10, v34);
						v48 = lda_u64(v10, v34);
						v49 = ide20462cd7d445ba(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v34, v47, v12, v48, v17);
						v50 = lda_u64(v10, v34);
						v51 = lda_u64(v10, v34);
						v52 = ide20462cd7d445ba(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v34, v50, v12, v51, a1);
						v54 = clt_r(v49, v52);
						v55 = bic_r(v34, v54);
						v56 = bsl_r(v55, splat(4294967295u32 as u32), v49);
						(v16, v17, v18, v19) = (v34, v56, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `clif_f17_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b391fa458426475(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v39: u32;
	'b3: {
		v1 = k;
		v11 = i0c9371a990e05f0b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
		v15 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		if ((v11 < v16)) {
			v21 = v11;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	'b6: {
		v22 = i0c9371a990e05f0b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
		v23 = ie2aaa09841fb0879(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v1, a0, a1, a2, a3);
		v25 = (v23.wrapping_shr(32u64 as u32) as u32);
		v27 = if8b8850b062a057c(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v1, a0, a1, a2, v25, ((v23 as u32)), 2u32, 3u32, a3);
		v28 = v22.wrapping_add(v27);
		if ((v28 < v21)) {
			v33 = v21;
			break 'b6;
		} else {
			v33 = v28;
			break 'b6;
		}
	}
	'b9: {
		v34 = (((v15 as u64)) as *const u32).read_unaligned();
		if ((v33 < v34)) {
			v39 = v33;
			break 'b9;
		} else {
			v39 = v34;
			break 'b9;
		}
	}
	return v39;
}

/// `anti_rows_anti`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b6a0d7b44035973(cx: Cx) {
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
	i78e9d6f8a79f9296(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `consolidate_encsum_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b7f484368eb6183(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v108 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i4a385651ab7ef82e(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v62, v65, true);
			v110 = fla((cx.fp as u64).wrapping_add(76800), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(76800), &v95, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v95, 216);
			v114 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v115 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v116 = v62.wrapping_add(4u64);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v118 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v117);
			v119 = fla((cx.fp as u64).wrapping_add(35840), 64);
			icf65332207aff7f6(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v118, v114);
			v121 = fla((cx.fp as u64).wrapping_add(59904), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(59904), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v95, 64);
			v124 = (((v116 as u64)) as *const u32).read_unaligned();
			v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(38144), 104);
			v128 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56832), 64);
			cpyb((cx.fp as u64).wrapping_add(56832), (cx.fp as u64).wrapping_add(33792), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(41472), 104);
			ic37377137f88882b(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, splat64(v129 as u64), v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(82944), 104);
			cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(82944), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44800), 360);
			i5939849402d4d8d3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v107, v115, splat64(v125 as u64), v126);
			v142 = fla((cx.fp as u64).wrapping_add(89088), 360);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(89088), &v95, 360);
			i779c47f1e1024582(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_encwords`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b988378387ebbe2(cx: Cx) {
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
	ia469e54f1b3de96a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `rel_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bad80d6ea230943(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: bool) -> R<1> {
	let mut v4: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v48: R<1>;
	let mut v52: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: u32;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: u32;
	let mut v78: u32;
	let mut v79: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v94: u32;
	let mut v117: R<1>;
	let mut v118: u32;
	let mut v113: R<1>;
	let mut v119: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v121: R<1>;
	let mut v140: u32;
	'b3: {
		v4 = k;
		v21 = add_r(a3, splat(0u32 as u32));
		v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v21), 1);
		v26 = cgt_r(v24, splat(1u32 as u32));
		v27 = bic_r(v4, v26);
		v28 = bsl_r(v27, splat(1u32 as u32), v24);
		if ((a4 > 16u32)) {
			v33 = a4;
			break 'b3;
		} else {
			v33 = 16u32;
			break 'b3;
		}
	}
	'b7: {
		v35 = i4a7541f60362b280(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, mul_r(splat(16u32 as u32), v28), 8u32);
		v36 = 120u32.wrapping_mul(v33);
		v37 = i6c1ccd8afc557e80(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, v36, 8u32);
		v38 = ceq_r(v35, splat(4294967295u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(4294967295u32 as u32)));
		v42 = and_r(v4, v41);
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			(v50, v51) = (v43, 0u32);
			'l6: loop {
				'b12: {
					v52 = any(&v50);
					if v52 {
						v56 = clt_r(splat(v51 as u32), v24);
						v57 = and_r(v50, v56);
						v58 = any(&v57);
						if v58 {
							v61 = 16u32.wrapping_mul(v51);
							v62 = add_r(v35, splat(v61 as u32));
							{ let i = words1(v62); stj_u64(v57, splat64((9223372036854775807i64 as i64) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v66 = add_r(v62, splat(8u32 as u32));
							v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v66); stj_u64(v57, splat64(((-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64))) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v71 = bic_r(v57, v42);
							v72 = any(&v71);
							if v72 {
								v75 = v51.wrapping_add(1u32);
								(v50, v51) = (v71, v75);
								continue 'l6;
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
				'b19: {
					if v44 {
						if ((0u32 < v36)) {
							v78 = 0u32;
							'l20: loop {
								v79 = add_r(v37, splat(v78 as u32));
								{ let i = words1(v79); stj_u64(v43, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v44 {
									v94 = v78.wrapping_add(8u32);
									if v44 {
										if ((v94 < v36)) {
											v78 = v94;
											continue 'l20;
										} else {
											break 'b19;
										}
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				'b27: {
					i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(120u32 as u32)), v35, v24, 8u32);
					ia73195ae9b9a53b5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(112u32 as u32)), v37, v33, 8u32);
					if a5 {
						v103 = i4a7541f60362b280(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a1, a2, mul_r(splat(8u32 as u32), v28), 8u32);
						v105 = ceq_r(v103, splat(4294967295u32 as u32));
						v106 = and_r(v43, v105);
						v107 = orr_r(v42, v106);
						v108 = bic_r(v43, v107);
						v109 = any(&v108);
						if v109 {
							(v117, v118) = (v108, 0u32);
							'l30: loop {
								'b37: {
									v119 = any(&v117);
									if v119 {
										v126 = clt_r(splat(v118 as u32), v28);
										v127 = and_r(v117, v126);
										v128 = any(&v127);
										if v128 {
											v131 = 8u32.wrapping_mul(v118);
											v132 = add_r(v103, splat(v131 as u32));
											{ let i = words1(v132); stj_u64(v127, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v136 = bic_r(v127, v107);
											v137 = any(&v136);
											if v137 {
												v140 = v118.wrapping_add(1u32);
												(v117, v118) = (v136, v140);
												continue 'l30;
											} else {
												break 'b37;
											}
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								}
								v121 = add_r(a3, splat(216u32 as u32));
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v108, a0, v121, v103, mul_r(splat(8u32 as u32), v24), 1u32);
								v112 = v108;
								break 'b27;
							}
						} else {
							v112 = v108;
							break 'b27;
						}
					} else {
						v112 = v43;
						break 'b27;
					}
				}
				v113 = bsl_r(v112, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v48 = v113;
				break 'b7;
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v48;
}

/// `semi_change_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c52b158370ebbbd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
			if v53 {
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
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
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
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `one_chunk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c72cdd3d56186bc(cx: Cx, k: R<1>, a0: u32) -> u32 {
	let mut v0: R<1>;
	let mut v6: bool;
	let mut v18: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v10: bool;
	let mut v13: u32;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v6 = (a0 > 1u32);
		if v6 {
			v18 = a0;
			break 'b3;
		} else {
			v18 = 1u32;
			break 'b3;
		}
	}
	'b7: {
		if ((1u32 < v18)) {
			v8 = 0u32;
			'l6: loop {
				v9 = v8.wrapping_add(1u32);
				v10 = any(&v0);
				if v10 {
					'b15: {
						v23 = 1u32.wrapping_shl(v9 as u32);
						if v6 {
							v28 = a0;
							break 'b15;
						} else {
							v28 = 1u32;
							break 'b15;
						}
					}
					if ((v23 < v28)) {
						v8 = v9;
						continue 'l6;
					} else {
						v12 = v9;
						break 'b7;
					}
				} else {
					v12 = v9;
					break 'b7;
				}
			}
		} else {
			v12 = 0u32;
			break 'b7;
		}
	}
	'b14: {
		v13 = v12.wrapping_add(2u32);
		if ((v13 > 4u32)) {
			v35 = v13;
			break 'b14;
		} else {
			v35 = 4u32;
			break 'b14;
		}
	}
	return v35;
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c93c0f708fbe780(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v15: i64;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v15 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, v14);
				v17 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, ((v15 as u64)));
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v21 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `consolidate_pscan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cd51cbc67dc07de(cx: Cx) {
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
	ife5c7379c94390f0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `phase_encwords`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cf6f69a39c459d0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v2: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: u64;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v142: R<2>;
	let mut v145: R<1>;
	let mut v149: R<1>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	v2 = k;
	v21 = add64(a0, splat64(248u64 as u64));
	v22 = lda_u64(v21, v2);
	v23 = add64(a0, splat64(308u64 as u64));
	v24 = lda_u32(v23, v2);
	v27 = lda_u32(add64(v22, cat_w(v24, R([vdupq_n_u32(0); 1]))), v2);
	(v29, v30, v31) = (v2, v27, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v91 = cgt_r(sub_r(v30, v31), splat(1u32 as u32));
				v92 = and_r(v29, v91);
				v93 = any(&v92);
				if v93 {
					v97 = R(core::array::from_fn(|r| vshlq_u32(add_r(v31, v30).0[r], vdupq_n_s32(-1))));
					v98 = lda_u64(v21, v92);
					v99 = lda_u32(v23, v92);
					v100 = add_r(v99, splat(64u32 as u32));
					v106 = lda_u32(add64(v98, cat_w(add_r(add_r(v100, mul_r(v97, splat(32u32 as u32))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
					v108 = cle_r(v106, a2);
					v109 = and_r(v92, v108);
					v110 = bic_r(v92, v108);
					v111 = bsl_r(v109, v97, v31);
					v112 = bsl_r(v110, v97, v30);
					(v29, v30, v31) = (v92, v112, v111);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v34 = lda_u32(v23, v2);
			v35 = add_r(v34, splat(64u32 as u32));
			v37 = add_r(v35, mul_r(v31, splat(32u32 as u32)));
			v38 = lda_u64(v21, v2);
			v41 = lda_u32(add64(v38, cat_w(v37, R([vdupq_n_u32(0); 1]))), v2);
			v42 = lda_u64(v21, v2);
			v46 = lda_u32(add64(v42, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v47 = lda_u64(v21, v2);
			v51 = lda_u32(add64(v47, cat_w(add_r(v37, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v52 = lda_u64(v21, v2);
			v56 = lda_u32(add64(v52, cat_w(add_r(v37, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v57 = lda_u64(v21, v2);
			v61 = lda_u32(add64(v57, cat_w(add_r(v37, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v62 = lda_u64(v21, v2);
			v66 = lda_u32(add64(v62, cat_w(add_r(v37, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v67 = lda_u64(v21, v2);
			v71 = lda_u32(add64(v67, cat_w(add_r(v37, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v72 = sub_r(a2, v71);
			v73 = fla((cx.fp as u64).wrapping_add(14592), 32);
			v75 = ceq_r(v51, splat(1u32 as u32));
			v76 = bic_r(v2, v75);
			v77 = bsl_r(v76, v56, splat(0u32 as u32));
			v79 = ceq_r(v51, splat(2u32 as u32));
			v80 = bic_r(v2, v79);
			v81 = bsl_r(v80, v61, splat(0u32 as u32));
			v82 = fla((cx.fp as u64).wrapping_add(15616), 32);
			v83 = (l64(v21)[first(&v2) & 7] as u64);
			v85 = eq64(v21, splat64(v83 as u64));
			v86 = bic_r(v2, v85);
			v87 = any(&v86);
			if v87 {
				ib710c4f73934147c(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v21, v77, v81, v66);
				v116 = fla((cx.fp as u64).wrapping_add(23552), 32);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			} else {
				i64ecbc8aa47b2531(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v83, v77, v81, v66);
				v120 = fla((cx.fp as u64).wrapping_add(23552), 32);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			}
		}
		'b14: {
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(15616), &v2, 32);
			v124 = and_r(v2, v75);
			v125 = any(&v124);
			if v125 {
				'b15: {
					v127 = fla((cx.fp as u64).wrapping_add(16640), 32);
					v128 = (l64(v21)[first(&v124) & 7] as u64);
					v130 = eq64(v21, splat64(v128 as u64));
					v131 = bic_r(v124, v130);
					v132 = any(&v131);
					if v132 {
						ia87caa339fd1ec17(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v124, v21, v56, v61);
						v159 = fla((cx.fp as u64).wrapping_add(23552), 32);
						cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					} else {
						i5775a9328d50cf16(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v124, v128, v56, v61);
						v163 = fla((cx.fp as u64).wrapping_add(23552), 32);
						cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(16640), &v124, 32);
				break 'b14;
			} else {
				break 'b14;
			}
		}
		v136 = ceq_r(v46, splat(0u32 as u32));
		v137 = bic_r(v2, v136);
		v139 = add_r(v41, bsl_r(v137, splat(56u32 as u32), splat(48u32 as u32)));
		v142 = cat_w(and_r(v139, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
		v145 = lda_u32(add64(a1, cat_w(v139, R([vdupq_n_u32(0); 1]))), v2);
		v149 = lo::<1, 2>(add64(v142, mul64(sx64(v145), splat64((8i64 as i64) as u64))));
		v153 = add64(a1, cat_w(add_r(v149, mul_r(splat(8u32 as u32), v72)), R([vdupq_n_u32(0); 1])));
		v155 = i5b74dd92a4876913(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, a1, v41, v73, v46, bsl_r(v80, splat(0u32 as u32), v61), v72);
		sta_u64(v153, v2, v155);
		return ;
	}
}

/// `phase_freeze`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d6d1cab8ffe5e3e(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v16: u8;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v36: u64;
	let mut v40: u64;
	v4 = k;
	v11 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v12 = a1.wrapping_add(336u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = (v13 as u32);
	v16 = (((v11.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v17 = (v16 as u32);
	v18 = (cx.fp as u64).wrapping_add(7168);
	ifd950ddf34382993(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a0);
	v20 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 216);
	v22 = (((v18 as u64)) as *const u32).read_unaligned();
	ib20f3f7631bf609e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a1, v14, v17, v22);
	v24 = (((v12 as u64)) as *const u64).read_unaligned();
	v28 = a1.wrapping_add((((((v24 as u32)).wrapping_add(12u32)) as u64)));
	v29 = (cx.fp as u64).wrapping_add(14080);
	ib89871481d1d4053(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a0, a1);
	v31 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v31 as u64) as *const u8, (v29 as u64) as *mut u8, 248);
	v33 = i6501c27f84d4eb11(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v29);
	(((v28 as u64)) as *mut u32).write_unaligned(v33);
	v36 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	ib20f3f7631bf609e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a1, ((v36 as u32)), 0u32, 0u32);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	ib20f3f7631bf609e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a1, ((v40 as u32)), 0u32, 0u32);
	return ;
}

/// `wv_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d74ce7babb3fd65(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v20: u32;
	let mut v26: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: bool;
	let mut v43: bool;
	let mut v41: bool;
	let mut v50: u32;
	let mut v47: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u32;
	let mut v83: R<1>;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v87: bool;
	let mut v95: u64;
	let mut v96: u32;
	let mut v100: u32;
	let mut v105: u32;
	let mut v119: u32;
	let mut v130: u32;
	let mut v144: u32;
	let mut v142: u32;
	let mut v156: u32;
	let mut v147: u32;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v20 = 0u32;
		v26 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v26.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v33, a4);
		v36 = a0.wrapping_add(((v34 as u64)));
		v37 = (((v36 as u64)) as *const u32).read_unaligned();
		v38 = (v37 == 6u32);
		if v38 {
			v43 = v38;
			break 'b3;
		} else {
			v41 = (v37 == 8u32);
			v43 = v41;
			break 'b3;
		}
	}
	'b6: {
		if ((!v43)) {
			v50 = 4294967295u32;
			break 'b6;
		} else {
			v47 = (((v36 as u64)) as *const u32).read_unaligned();
			if ((v47 == 8u32)) {
				v50 = 4294967294u32;
				break 'b6;
			} else {
				'b11: {
					v53 = a0.wrapping_add(488u64);
					v54 = (((v53 as u64)) as *const u32).read_unaligned();
					v55 = 4u32.wrapping_mul(v33);
					v59 = (((a0.wrapping_add(((v54.wrapping_add(v55) as u64))) as u64)) as *const u32).read_unaligned();
					v63 = (((a0.wrapping_add(((v59.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v63 == 0u32)) {
						v66 = (((v53 as u64)) as *const u32).read_unaligned();
						v70 = (((a0.wrapping_add(((v66.wrapping_add(v55) as u64))) as u64)) as *const u32).read_unaligned();
						v74 = (((a0.wrapping_add(((v70.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
						(v83, v84, v85, v86) = (v2, v74, v20, 4294967295u32);
						break 'b11;
					} else {
						v79 = (((a0.wrapping_add(((v34.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v80 = ie1467d4ba78b96b0(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v79);
						if ((v80 == 4294967295u32)) {
							(v83, v84, v85, v86) = (v10, v20, 4294967293u32, v80);
							break 'b11;
						} else {
							v95 = a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v80).wrapping_add(4u32))) as u64)));
							v96 = (((v95 as u64)) as *const u32).read_unaligned();
							if ((v96 == 4294967295u32)) {
								(v83, v84, v85, v86) = (v10, v20, 4294967293u32, v80);
								break 'b11;
							} else {
								v100 = (((v95 as u64)) as *const u32).read_unaligned();
								(v83, v84, v85, v86) = (v2, v100, v20, v80);
								break 'b11;
							}
						}
					}
				}
				v87 = any(&v83);
				if v87 {
					'b20: {
						if ((v84 == 4294967295u32)) {
							break 'b20;
						} else {
							if ((v84.checked_div(8u32).unwrap_or(0) != a5)) {
								break 'b20;
							} else {
								if v87 {
									'b29: {
										if ((v86 != 4294967295u32)) {
											v119 = (((a0.wrapping_add(((v34.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											if ((((v119 & 16777216u32)) != 0u32)) {
												'b34: {
													v130 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v86).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v130 == 4294967295u32)) {
														v144 = 4294967295u32;
														break 'b34;
													} else {
														v142 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v130).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v144 = v142;
														break 'b34;
													}
												}
												'b37: {
													if ((v144 == 4294967295u32)) {
														break 'b37;
													} else {
														if ((v144.checked_div(8u32).unwrap_or(0) != a5)) {
															break 'b37;
														} else {
															break 'b29;
														}
													}
												}
												v147 = if any(&v83) { 4294967292u32 } else { v85 };
												v50 = v147;
												break 'b6;
											} else {
												break 'b29;
											}
										} else {
											break 'b29;
										}
									}
									if v87 {
										v156 = if any(&v83) { v84.checked_rem(8u32).unwrap_or(0) } else { v85 };
										v50 = v156;
										break 'b6;
									} else {
										v50 = v85;
										break 'b6;
									}
								} else {
									v50 = v85;
									break 'b6;
								}
							}
						}
					}
					v105 = if any(&v83) { 4294967295u32 } else { v85 };
					v50 = v105;
					break 'b6;
				} else {
					v50 = v85;
					break 'b6;
				}
			}
		}
	}
	return v50;
}

/// `ic_runs`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d81e59d69a1dbb6(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((56u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(56u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `clif_f17_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e11b528e272a16f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v2: R<1>;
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
	let mut v29: R<2>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v43: R<1>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v58: R<2>;
	'b3: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = cat_w(a3, R([vdupq_n_u32(0); 1]));
			v34 = lda_u32(add64(a1, splat64((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v38 = lo::<1, 2>(shr64(mul64(v29, cat_w(v34, R([vdupq_n_u32(0); 1]))), (35u64 as u32) % 64));
			v43 = lda_u32(add64(a1, splat64((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v47 = shl64(cat_w(add_r(v43, mul_r(v38, splat(64u32 as u32))), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
			v52 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v56 = orr_r(v47, cat_w(sub_r(a3, mul_r(v38, v52)), R([vdupq_n_u32(0); 1])));
			v60 = v56;
			break 'b3;
		} else {
			v58 = i7b0799f45714a1dc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, v17, v22, a3);
			v60 = v58;
			break 'b3;
		}
	}
	return v60;
}

/// `wave_filter_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e1f5b71982c4429(cx: Cx) {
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
	ib13a567bc6210383(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_head_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e341169180ce5ee(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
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
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u32;
	let mut v138: R<1>;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: R<1>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v174: u64;
	let mut v177: u64;
	let mut v178: u32;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v194: R<1>;
	let mut v197: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v207: R<1>;
	let mut v208: u64;
	let mut v213: bool;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v222: R<1>;
	let mut v223: u64;
	v12 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(43008);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v12, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v12, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v12, v99);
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
		v110 = and_r(v12, v109);
		v111 = bic_r(v12, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v124 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v111, v64, v124);
				v127 = (((v78.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v111, v64, v127);
				v130 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v111, v64, v130);
				v133 = (((v78.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v134 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v111, v64, v133);
				v136 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v137 = (((v81 as u64)) as *const u32).read_unaligned();
				v138 = i28358d729d894fa6(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v111, v131, v134, v125, v92, v137, v136);
				v139 = v125.wrapping_add(324u64);
				v140 = (((v139 as u64)) as *const u32).read_unaligned();
				v144 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v140 as u32), v92), splat(3u32 as u32))));
				v146 = add64(splat64(v125 as u64), cat_w(v144, R([vdupq_n_u32(0); 1])));
				v147 = cne_r(v138, splat(4294967295u32 as u32));
				v149 = and_r(v147, cne_r(v138, splat(4294967294u32 as u32)));
				v151 = and_r(v149, cne_r(v138, splat(4294967293u32 as u32)));
				v154 = and_r(v151, cne_r(v138, splat(4294967292u32 as u32)));
				v155 = bic_r(v111, v154);
				{ let i = words1(v144); stj_u32(v111, bsl_r(v155, splat(0u32 as u32), splat(1610612737u32 as u32)), |j| ((0u64.wrapping_add((v125 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v159 = ceq_r(v138, splat(4294967294u32 as u32));
				v160 = and_r(v111, v159);
				v161 = bic_r(v111, v159);
				v162 = any(&v160);
				if v162 {
					v165 = fla((cx.fp as u64).wrapping_add(21504), 56);
					v167 = (((v78.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v168 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v160, v64, v167);
					v170 = (((v78.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v160, v64, v170);
					v172 = fla((cx.fp as u64).wrapping_add(23296), 56);
					i0ec8fdd2d15a0caa(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v160, v78, v128, v168, 5u32, v136, 2u32, v171);
					v174 = (cx.fp as u64).wrapping_add(29696);
					cpy(at((cx.fp as u64).wrapping_add(23296), iota(0), 56), [(v174 as u64); 8], &v160, 56);
					cpyb((cx.fp as u64).wrapping_add(21504), (cx.fp as u64).wrapping_add(23296), &v160, 56);
					v177 = v128.wrapping_add(480u64);
					v178 = (((v139 as u64)) as *const u32).read_unaligned();
					v182 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v178 as u32), v92), splat(1u32 as u32))));
					v185 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v160, v182), 1);
					v188 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v185), splat(2u32 as u32)));
					v190 = add64(splat64(v177 as u64), cat_w(v188, R([vdupq_n_u32(0); 1])));
					v191 = i8d222864ff85b92f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v160, splat64(v64 as u64), splat64(v131 as u64), splat64(v134 as u64), v165, splat64(v125 as u64), v92);
					{ let a = at(0u64.wrapping_add((v177 as u64)), v188, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v191)))); let ys = [0; 8]; let b = bits(&v160); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v197 = any(&v161);
			if v197 {
				'b18: {
					v200 = ceq_r(v138, splat(4294967293u32 as u32));
					v201 = and_r(v161, v200);
					v202 = bic_r(v161, v200);
					v203 = any(&v201);
					if v203 {
						{ let a = [(v128.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(1u32 as u32)); let b = bits(&v201); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						v208 = v89.wrapping_add(360u64);
						(((v208 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 1u32)));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v213 = any(&v202);
				if v213 {
					v216 = ceq_r(v138, splat(4294967292u32 as u32));
					v217 = and_r(v202, v216);
					v218 = any(&v217);
					if v218 {
						{ let a = [(v128.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v217); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						v223 = v89.wrapping_add(360u64);
						(((v223 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 4u32)));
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

/// `sk_page_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e4c1fbce5c63ea2(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v4: R<1>;
	let mut v16: u64;
	let mut v17: i64;
	let mut v18: R<2>;
	let mut v19: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: u64;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: u64;
	let mut v73: u64;
	v4 = k;
	v16 = a0.wrapping_add(24u64);
	v17 = (((v16 as u64)) as *const i64).read_unaligned();
	v18 = sub64(a1, splat64(v17 as u64));
	v19 = (((v16 as u64)) as *const i64).read_unaligned();
	v20 = ge64s(a1, splat64(v19 as u64));
	v22 = and_r(v20, ge64s(v18, splat64((0i64 as i64) as u64)));
	v25 = and_r(v22, lt64s(v18, splat64((4096i64 as i64) as u64)));
	v26 = bic_r(v4, v25);
	v28 = bsl_r(v26, splat(4294967295u32 as u32), (lo::<1, 2>(v18)));
	v30 = ceq_r(v28, splat(4294967295u32 as u32));
	v31 = and_r(v4, v30);
	v32 = bic_r(v4, v31);
	v33 = any(&v32);
	if v33 {
		v35 = a0.wrapping_add(2384u64);
		v38 = add64(splat64(v35 as u64), mul64(cat_w(v28, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v39 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v35 as u64))) as *const u32, v28.0[r], v32.0[r])));
		v40 = cat_w(v39, R([vdupq_n_u32(0); 1]));
		v42 = lt64(splat64(a2 as u64), v40);
		v43 = bic_r(v32, v42);
		v44 = bsl_w(v43, v40, splat64(a2 as u64));
		v46 = eq64(v44, splat64(0u64 as u64));
		v47 = and_r(v32, v46);
		v48 = orr_r(v31, v47);
		v49 = bic_r(v32, v48);
		v50 = any(&v49);
		if v50 {
			v53 = a0.wrapping_add(40u64);
			v55 = mul64(mul64(splat64(2u64 as u64), v40), v44);
			v57 = sub64(v55, mul64(v44, v44));
			v58 = (((v53 as u64)) as *const u64).read_unaligned();
			(((v53 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v58 as u64), v57))[last(&v49)] as u64));
			v61 = lo::<1, 2>(v44);
			v62 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v35 as u64))) as *const u32, v28.0[r], v49.0[r])));
			{ let i = words1(v28); stj_u32(v49, sub_r(v62, v61), |j| ((0u64.wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v65 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v35 as u64))) as *const u32, v28.0[r], v49.0[r])));
			v67 = ceq_r(v65, splat(0u32 as u32));
			v68 = and_r(v49, v67);
			v69 = any(&v68);
			if v69 {
				v72 = a0.wrapping_add(32u64);
				v73 = (((v72 as u64)) as *const u64).read_unaligned();
				(((v72 as u64)) as *mut u64).write_unaligned(v73.wrapping_sub(1u64));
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

/// `merge_place_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e51a62bc3ff312c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v38: u32;
	'b3: {
		v2 = k;
		v10 = (cx.fp as u64).wrapping_add(14336);
		i06384c6d80f73bdf(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (cx.fp as u64).wrapping_add(21248);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(23296);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v19, v15);
		v22 = (cx.fp as u64).wrapping_add(29184);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v26 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(26112);
		core::ptr::copy((v16 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v38 = 0u32;
			break 'b3;
		} else {
			v38 = v26;
			break 'b3;
		}
	}
	return v38;
}

/// `house_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ecd3bff3736786f(cx: Cx) {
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
	ia14c9599ce99097e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `po_line_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f058e168c63cdeb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: R<1>) {
	let mut v3: R<1>;
	let mut v31: u32;
	let mut v33: u32;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v50: R<1>;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v83: R<1>;
	let mut v111: R<1>;
	let mut v84: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	'b3: {
		v3 = k;
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v36 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, a5), 1);
		v38 = sx64(v36);
		v39 = add_r(a5, splat(4u32 as u32));
		v42 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v39), 1);
		v44 = sx64(v42);
		if ((v31 == 4294967295u32)) {
			v50 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v48 = iafe827c21bf125e1(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v3, a0, v31, v38, v44);
			v50 = v48;
			break 'b3;
		}
	}
	'b6: {
		v52 = ceq_r(v50, splat(4294967295u32 as u32));
		v53 = bic_r(v3, v52);
		v54 = any(&v53);
		if v54 {
			v56 = i210345fb0079933c(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v53, a0, v31, v50);
			v57 = fla((cx.fp as u64).wrapping_add(19200), 80);
			ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v53, a0, v56);
			v59 = fla((cx.fp as u64).wrapping_add(31232), 80);
			cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(31232), &v53, 80);
			v61 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v53, v57, v50, splat(2u32 as u32));
			v62 = bsl_w(v53, v61, splat64((0i64 as i64) as u64));
			v65 = v62;
			break 'b6;
		} else {
			v65 = splat64((0i64 as i64) as u64);
			break 'b6;
		}
	}
	v66 = add_r(a5, splat(20u32 as u32));
	v69 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v66), 1);
	v71 = ceq_r(v69, splat(2u32 as u32));
	v72 = bic_r(v3, v71);
	v73 = bsl_r(v72, splat(0u32 as u32), splat(1u32 as u32));
	v75 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v76 = ia51ef6a97d253194(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v3, a0, v38, v44, true, (0i64 as i64), (0i64 as i64));
	(v78, v79, v80) = (v3, v76, splat(0u32 as u32));
	'l7: loop {
		'b12: {
			v81 = any(&v78);
			if v81 {
				v105 = cne_r(v79, splat(4294967295u32 as u32));
				v106 = and_r(v78, v105);
				v107 = any(&v106);
				if v107 {
					v111 = bsl_r(v106, add_r(v80, splat(1u32 as u32)), v80);
					if v107 {
						v114 = i210345fb0079933c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v106, a0, v33, v79);
						v115 = fla((cx.fp as u64).wrapping_add(26880), 80);
						ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v106, a0, v114);
						v117 = fla((cx.fp as u64).wrapping_add(38912), 80);
						cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v106, 80);
						v119 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v106, v115, v79, splat(2u32 as u32));
						v120 = i210345fb0079933c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v106, a0, v33, v79);
						ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v106, a0, v120);
						cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v106, 80);
						v123 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v106, v115, v79, splat(3u32 as u32));
						v124 = i9a292e6db3e42924(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v106, a0, v38, v44, false, v119, v123);
						(v78, v79, v80) = (v106, v124, v111);
						continue 'l7;
					} else {
						v83 = v111;
						break 'b12;
					}
				} else {
					v83 = v80;
					break 'b12;
				}
			} else {
				v83 = v80;
				break 'b12;
			}
		}
		v84 = fla((cx.fp as u64).wrapping_add(10752), 64);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v3, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v3, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v3, v38, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v3, v44, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v3, v65, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v3, v73, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v3, v83, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v3, v75, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		return ;
	}
}

/// `uglycl_gate_run_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f06148614f4c517(cx: Cx) {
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
	ieb7658983f9f7cf4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_gate_lowest_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f1361aef1d86ad2(cx: Cx) {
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
	i62b70b3d536d2ce1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rows_init`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f25a093db680dc9(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>, a4: u32, a5: u32) {
	let mut v0: R<1>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v58: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a4)) {
			v21 = 0u32;
			'l3: loop {
				v22 = v21.wrapping_mul(776u32);
				v23 = add_r(a2, splat(v22 as u32));
				v24 = add_r(v23, splat(0u32 as u32));
				v26 = add64(splat64(a0 as u64), cat_w(v24, R([vdupq_n_u32(0); 1])));
				v29 = add64(a3, splat64((((v21 as u64)).wrapping_mul(4u64)) as u64));
				v30 = lda_u32(v29, v0);
				{ let i = words1(v24); stj_u32(v0, and_r(v30, splat(255u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v33 = add_r(v23, splat(4u32 as u32));
				v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 1])));
				v36 = lda_u32(v29, v0);
				v38 = ceq_r(v36, splat(65540u32 as u32));
				v39 = bic_r(v0, v38);
				{ let i = words1(v33); stj_u32(v0, bsl_r(v39, splat((0i64 as i32) as u32), splat(((2147483648u32 as i32)) as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v43 = any(&v0);
				if v43 {
					v58 = v21.wrapping_add(1u32);
					if v43 {
						if ((v58 < a4)) {
							v21 = v58;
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
	v45 = add_r(a1, splat(8u32 as u32));
	{ let i = words1(v45); stj_u32(v0, splat(a5 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v49 = add_r(a1, splat(20u32 as u32));
	{ let i = words1(v49); stj_u32(v0, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	ia73195ae9b9a53b5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

/// `k0_pass_place`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f756e7fc33fbfaf(cx: Cx) {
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
	iaa23c78f4ba0b02d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `replace_rows_replace_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f7be385e4e59418(cx: Cx) {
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
	i464d0d889cbc23e3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `intern_made_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f8060bcffca9c08(cx: Cx) {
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
	i5cbf86ccde8836e9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

