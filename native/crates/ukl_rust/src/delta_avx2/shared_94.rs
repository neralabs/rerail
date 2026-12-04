//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_sort_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3d7bf78f2851899(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<1>;
	'b5: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a3)[first(&v1)] as u64);
		v15 = eq64(a3, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = fla(cx.fp as u64 + 7424, 208);
				v21 = fla(cx.fp as u64 + 14080, 208);
				v22 = any(&v12);
				if v22 {
					i4c302e6cdbd9fd37(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, true);
					v29 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
					break 'b6;
				} else {
					i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v9, a1, a2, true);
					v33 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v1, 208);
				v37 = fla(cx.fp as u64 + 20736, 64);
				v38 = a1.wrapping_add(4u64);
				v39 = (((v38 as u64)) as *const u32).read_unaligned();
				v40 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v39 as u32));
				v41 = fla(cx.fp as u64 + 7628, 208);
				v42 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v43 = fla(cx.fp as u64 + 22784, 64);
				v44 = (l64(v40)[first(&v1)] as u64);
				v46 = eq64(v40, splat64(v44 as u64));
				v47 = bic_r(v1, v46);
				v48 = any(&v47);
				if v48 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v40, v42);
					v51 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v44, v42);
					v55 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v1, 64);
			v59 = (((v38 as u64)) as *const u32).read_unaligned();
			v60 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v59 as u32));
			v61 = i04899f29c4251e59(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v20, v37, a5);
			v26 = v61;
			break 'b5;
		} else {
			v24 = id992a532c279f1dd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, v13, a4, a5);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `merge_passes_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie40b44e79b1c7f4a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: u64;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<2>;
	let mut v132: R<2>;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: u32;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 55296);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v54);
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
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 208);
				v108 = fla(cx.fp as u64 + 26624, 208);
				i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v62, v65, false);
				v110 = fla(cx.fp as u64 + 57856, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 57856), iota(0), 208), &v95, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v95, 208);
				v113 = fla(cx.fp as u64 + 33280, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, splat(v115 as u32));
				v117 = fla(cx.fp as u64 + 20172, 208);
				v118 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v119 = fla(cx.fp as u64 + 35328, 64);
				v120 = (l64(v116)[first(&v95)] as u64);
				v122 = eq64(v116, splat64(v120 as u64));
				v123 = bic_r(v95, v122);
				v124 = any(&v123);
				if v124 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v116, v118);
					v128 = fla(cx.fp as u64 + 41472, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 41472), iota(0), 64), &v95, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v120, v118);
					v132 = fla(cx.fp as u64 + 41472, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 41472), iota(0), 64), &v95, 64);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v95, 64);
			v136 = (((v114 as u64)) as *const u32).read_unaligned();
			v137 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, splat(v136 as u32));
			v138 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
			v139 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
			v140 = fla(cx.fp as u64 + 33296, 64);
			v141 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
			v142 = fla(cx.fp as u64 + 33300, 64);
			v143 = ld_u32(((cx.fp as u64 + 33300)) as *const u8, iota(0), 64);
			v144 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
			v145 = (((cx.fp as u64 + 33296).wrapping_add(first(&v95) as u64 * 64)) as *const u32).read_unaligned();
			i7a08215377f4aaf5(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v107, v138, 12u32, v139, v145, v143, v144, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `order_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie43a020d34237b11(cx: Cx) {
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
	i2f20d3557c31a48d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `by_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie45bc080b40ccf8a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v62: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v9 = false;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = fla(cx.fp as u64 + 0, 104);
			cpy(at((cx.fp as u64 + 0), iota(0), 104), l64(a0), &v0, 104);
			(v23, v24, v25, v26) = (v0, splat(0u32 as u32), splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				'b9: {
					v27 = any(&v23);
					if v27 {
						v35 = fla(cx.fp as u64 + 96, 104);
						v36 = ld_u32(((cx.fp as u64 + 96)) as *const u8, iota(0), 104);
						v38 = clt_r(v24, v36);
						v39 = and_r(v23, v38);
						v40 = any(&v39);
						if v40 {
							v43 = add64(v16, splat64(80u64 as u64));
							v46 = add64(v43, mul64(cat_w(v24, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v47 = lda_u32(v46, v39);
							v48 = i6c52d004f45be985(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v39, v16, a1, v47);
							v49 = lda_u32(v46, v39);
							v50 = i6c52d004f45be985(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v39, v16, a2, v49);
							v52 = ne64(v48, v50);
							v53 = and_r(v39, v52);
							v55 = bsl_r(v53, lt64s(v48, v50), v25);
							v56 = orr_r(v26, v53);
							v57 = bic_r(v39, v56);
							v58 = any(&v57);
							if v58 {
								v62 = bsl_r(v57, add_r(v24, splat(1u32 as u32)), v24);
								(v23, v24, v25, v26) = (v57, v62, v55, v56);
								continue 'l3;
							} else {
								(v29, v30) = (v56, v55);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v0, v29);
				v33 = bsl_r(v31, clt_r(a1, a2), v30);
				v21 = v33;
				break 'b4;
			}
		} else {
			v19 = ib36e24d483321627(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `wv_count_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie45c04ebab9bed53(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v1 = k;
		v20 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a9), splat(2u32 as u32))));
		v23 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v1, v20), 1);
		v24 = ib2cba673ad9fc52b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v23);
		v26 = ceq_r(v24, splat(4294967295u32 as u32));
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = add_r(a8, splat(8u32 as u32));
			v33 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v27, v30), 1);
			v34 = ib30af4d3981d3da9(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v27, a0, v23, v24, v33);
			v35 = bsl_w(v27, v34, splat64((0i64 as i64) as u64));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v38;
}

/// `wv_xprobe`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4905e121fefe252(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v8: u32;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v139: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v136: R<1>;
	v2 = k;
	v8 = 0u32;
	v17 = false;
	v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v21 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v23, v24, v25, v26, v27, v28, v29, v30, v31, v32) = (v2, splat(0u32 as u32), splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(if v17 { u32::MAX } else { 0 }), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v33 = any(&v23);
			if v33 {
				v61 = add_r(a1, splat(8u32 as u32));
				v64 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v23, v61), 1);
				v65 = bsl_r(v23, v64, v25);
				v66 = clt_r(v24, v65);
				v69 = and_r(v66, clt_r(v26, splat(2u32 as u32)));
				v70 = and_r(v23, v69);
				v71 = any(&v70);
				if v71 {
					'b9: {
						v78 = bsl_r(v70, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v24)))), v27);
						v79 = i3f9fc8ac75cf5e29(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v70, v21, a2, v24);
						v80 = ceq_r(v79, splat(4294967295u32 as u32));
						v81 = v80;
						v82 = bic_r(v70, v81);
						v83 = any(&v82);
						if v83 {
							v88 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v82, v78), 1);
							v89 = ceq_r(v88, splat(2u32 as u32));
							v91 = orr_r(v89, ceq_r(v88, splat(4u32 as u32)));
							v94 = bsl_r(v82, orr_r(v91, ceq_r(v88, splat(5u32 as u32))), v28);
							v96 = bsl_r(v82, ceq_r(v94, R([vdupq_n_u32(0); 1])), v80);
							(v99, v100) = (v96, v94);
							break 'b9;
						} else {
							(v99, v100) = (v80, v28);
							break 'b9;
						}
					}
					'b14: {
						v101 = v99;
						v102 = and_r(v70, v101);
						v103 = bic_r(v70, v102);
						v104 = any(&v103);
						if v104 {
							'b15: {
								v107 = ceq_r(v26, splat(0u32 as u32));
								v108 = and_r(v103, v107);
								v109 = bic_r(v103, v107);
								v110 = any(&v108);
								if v110 {
									v119 = bsl_r(v108, v79, v29);
									v120 = ib30b85a766872a79(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v108, a0, v78);
									v121 = bsl_w(v108, v120, v30);
									(v124, v125) = (v119, v121);
									break 'b15;
								} else {
									(v124, v125) = (v29, v30);
									break 'b15;
								}
							}
							'b20: {
								v126 = any(&v109);
								if v126 {
									v128 = bsl_r(v109, v79, v31);
									v129 = ib30b85a766872a79(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v109, a0, v78);
									v130 = bsl_w(v109, v129, v32);
									(v133, v134) = (v128, v130);
									break 'b20;
								} else {
									(v133, v134) = (v31, v32);
									break 'b20;
								}
							}
							v136 = bsl_r(v103, add_r(v26, splat(1u32 as u32)), v26);
							(v113, v114, v115, v116, v117) = (v136, v124, v125, v133, v134);
							break 'b14;
						} else {
							(v113, v114, v115, v116, v117) = (v26, v29, v30, v31, v32);
							break 'b14;
						}
					}
					if v71 {
						v139 = bsl_r(v70, add_r(v24, splat(1u32 as u32)), v24);
						(v23, v24, v25, v26, v27, v28, v29, v30, v31, v32) = (v70, v139, v65, v113, v78, v100, v114, v115, v116, v117);
						continue 'l1;
					} else {
						(v35, v36, v37, v38, v39) = (v113, v114, v116, v115, v117);
						break 'b6;
					}
				} else {
					(v35, v36, v37, v38, v39) = (v26, v29, v31, v30, v32);
					break 'b6;
				}
			} else {
				(v35, v36, v37, v38, v39) = (v26, v29, v31, v30, v32);
				break 'b6;
			}
		}
		v40 = fla(cx.fp as u64 + 10240, 352);
		v41 = fla(cx.fp as u64 + 21504, 352);
		icfc16f0299d08995(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v2, a0, a3);
		v43 = fla(cx.fp as u64 + 61440, 352);
		cpy(at((cx.fp as u64 + 21504), iota(0), 352), at((cx.fp as u64 + 61440), iota(0), 352), &v2, 352);
		cpy(at((cx.fp as u64 + 10240), iota(0), 352), at((cx.fp as u64 + 21504), iota(0), 352), &v2, 352);
		v46 = fla(cx.fp as u64 + 10540, 352);
		{ let i = words1(iota(0)); stj_u32(v2, v35, |j| (((cx.fp as u64 + 10540)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
		v48 = fla(cx.fp as u64 + 10520, 352);
		v49 = cat_w(v36, R([vdupq_n_u32(0); 1]));
		{ let i = words1(iota(0)); stj_u64(v2, orr_r(v49, shl64(cat_w(v37, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64 + 10520)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
		v54 = fla(cx.fp as u64 + 10504, 352);
		{ let i = words1(iota(0)); stj_u64(v2, v38, |j| (((cx.fp as u64 + 10504)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
		v56 = fla(cx.fp as u64 + 10512, 352);
		{ let i = words1(iota(0)); stj_u64(v2, v39, |j| (((cx.fp as u64 + 10512)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
		v58 = fla(cx.fp as u64 + 32768, 352);
		cpy(at((cx.fp as u64 + 32768), iota(0), 352), at((cx.fp as u64 + 10240), iota(0), 352), &v2, 352);
		return ;
	}
}

/// `replaced_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4aa1907ce99e786(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<1>, a4: u32, a5: u32, a6: R<2>, a7: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: R<1>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: u64;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: u64;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v93: R<2>;
	let mut v97: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: u64;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: u64;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v192: bool;
	let mut v188: R<1>;
	let mut v236: R<2>;
	let mut v240: R<2>;
	let mut v106: bool;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v108: R<1>;
	let mut v211: R<2>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v194: R<1>;
	let mut v196: R<2>;
	let mut v250: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v218: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v142: bool;
	let mut v138: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v279: R<2>;
	let mut v280: u64;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: u64;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v291: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v300: R<2>;
	let mut v304: R<2>;
	let mut v382: bool;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<2>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v293: R<1>;
	let mut v170: R<1>;
	let mut v313: bool;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v402: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v455: bool;
	let mut v451: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v333: R<1>;
	let mut v413: bool;
	let mut v409: R<1>;
	let mut v445: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v475: R<1>;
	let mut v476: R<2>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v460: R<2>;
	let mut v344: bool;
	let mut v340: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v433: R<1>;
	let mut v434: R<2>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v418: R<2>;
	let mut v483: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v441: R<1>;
	let mut v364: R<1>;
	let mut v365: R<2>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v349: R<2>;
	let mut v372: R<1>;
	'b5: {
		v2 = k;
		v18 = (l64(a0)[first(&v2)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = (l64(a2)[first(&v2)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a6)[first(&v2)] as u64);
		v29 = eq64(a6, splat64(v27 as u64));
		v30 = bic_r(v2, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			v34 = add64(a2, splat64(600u64 as u64));
			v35 = lda_u64(v34, v2);
			v37 = cat_w(mul_r(splat(4u32 as u32), a3), R([vdupq_n_u32(0); 1]));
			v41 = lda_u32(add64(a2, add64(v35, v37)), v2);
			v43 = ceq_r(v41, splat((0i64 as i32) as u32));
			v44 = and_r(v2, v43);
			v45 = bic_r(v2, v44);
			v46 = any(&v45);
			if v46 {
				'b10: {
					v52 = lda_u64(v34, v45);
					v56 = lda_u32(add64(a2, add64(v52, v37)), v45);
					v58 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v56.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v59 = and_r(v45, v58);
					v60 = any(&v59);
					if v60 {
						'b11: {
							if ((a1 == 4294967295u32)) {
								break 'b11;
							} else {
								if ((a5 == 0u32)) {
									break 'b11;
								} else {
									if v60 {
										'b26: {
											v78 = fla(cx.fp as u64 + 7680, 352);
											v79 = fla(cx.fp as u64 + 18944, 352);
											v80 = (l64(a0)[first(&v59)] as u64);
											v82 = eq64(a0, splat64(v80 as u64));
											v83 = bic_r(v59, v82);
											v84 = (l64(a2)[first(&v59)] as u64);
											v86 = eq64(a2, splat64(v84 as u64));
											v87 = bic_r(v59, v86);
											v88 = orr_r(v83, v87);
											v89 = any(&v88);
											if v89 {
												i63b471503214e231(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v59, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
												v93 = fla(cx.fp as u64 + 60928, 352);
												cpy(at((cx.fp as u64 + 18944), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v59, 352);
												break 'b26;
											} else {
												i70b422a15a59a495(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v59, v80, splat(a1 as u32), v84, a3, splat(a5 as u32));
												v97 = fla(cx.fp as u64 + 60928, 352);
												cpy(at((cx.fp as u64 + 18944), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v59, 352);
												break 'b26;
											}
										}
										cpy(at((cx.fp as u64 + 7680), iota(0), 352), at((cx.fp as u64 + 18944), iota(0), 352), &v59, 352);
										v101 = idec78b0c4bfa0e25(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v59, v78);
										(v103, v104, v105) = (v59, v101, splat(0u32 as u32));
										'l31: loop {
											'b43: {
												v106 = any(&v103);
												if v106 {
													v114 = cne_r(v104, splat(4294967295u32 as u32));
													v115 = and_r(v103, v114);
													v116 = any(&v115);
													if v116 {
														'b55: {
															v119 = i5ee1c2cca0836353(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v115, a0, a1, v104, a2, a3, a5);
															v120 = v119;
															v121 = and_r(v115, v120);
															v122 = any(&v121);
															if v122 {
																'b61: {
																	v126 = ne64(a6, splat64(0u64 as u64));
																	v127 = and_r(v121, v126);
																	v128 = any(&v127);
																	if v128 {
																		(v140, v141) = (v127, splat(0u32 as u32));
																		'l60: loop {
																			'b73: {
																				v142 = any(&v140);
																				if v142 {
																					v157 = clt_r(v141, splat(a4 as u32));
																					v158 = and_r(v140, v157);
																					v159 = any(&v158);
																					if v159 {
																						v162 = add_r(a7, v105);
																						v163 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v158, a0, splat(a1 as u32), v104, v141);
																						ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v158, a6, v162, v141, v163);
																						v165 = bic_r(v158, v44);
																						v166 = any(&v165);
																						if v166 {
																							v170 = bsl_r(v165, add_r(v141, splat(1u32 as u32)), v141);
																							(v140, v141) = (v165, v170);
																							continue 'l60;
																						} else {
																							break 'b73;
																						}
																					} else {
																						break 'b73;
																					}
																				} else {
																					break 'b73;
																				}
																			}
																			v144 = bic_r(v127, v44);
																			v145 = add_r(a7, v105);
																			v147 = lda_u64(add64(a6, splat64(600u64 as u64)), v144);
																			sta_u32(add64(a6, add64(v147, cat_w(mul_r(splat(4u32 as u32), v145), R([vdupq_n_u32(0); 1])))), v144, splat((-1i64 as i32) as u32));
																			i2e943ea70600fb8e(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v144, a6, v145, splat((-1i64 as i32) as u32));
																			break 'b61;
																		}
																	} else {
																		break 'b61;
																	}
																}
																v138 = bsl_r(v121, add_r(v105, splat(1u32 as u32)), v105);
																v131 = v138;
																break 'b55;
															} else {
																v131 = v105;
																break 'b55;
															}
														}
														v132 = bic_r(v115, v44);
														v133 = any(&v132);
														if v133 {
															v173 = idec78b0c4bfa0e25(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v132, v78);
															v174 = bsl_r(v132, v173, v104);
															(v103, v104, v105) = (v132, v174, v131);
															continue 'l31;
														} else {
															v108 = v131;
															break 'b43;
														}
													} else {
														v108 = v105;
														break 'b43;
													}
												} else {
													v108 = v105;
													break 'b43;
												}
											}
											v109 = bic_r(v59, v44);
											v110 = bsl_r(v109, v108, splat(0u32 as u32));
											v111 = orr_r(v44, v109);
											(v66, v67) = (v111, v110);
											break 'b10;
										}
									} else {
										(v66, v67) = (v44, splat(0u32 as u32));
										break 'b10;
									}
								}
							}
						}
						v71 = orr_r(v44, v59);
						(v66, v67) = (v71, splat(0u32 as u32));
						break 'b10;
					} else {
						(v66, v67) = (v44, splat(0u32 as u32));
						break 'b10;
					}
				}
				v68 = bic_r(v45, v66);
				v69 = any(&v68);
				if v69 {
					if ((a1 == 4294967295u32)) {
						'b28: {
							v181 = ne64(a6, splat64(0u64 as u64));
							v182 = and_r(v68, v181);
							v183 = any(&v182);
							if v183 {
								(v190, v191) = (v182, splat(0u32 as u32));
								'l27: loop {
									'b39: {
										v192 = any(&v190);
										if v192 {
											v206 = clt_r(v191, splat(a4 as u32));
											v207 = and_r(v190, v206);
											v208 = any(&v207);
											if v208 {
												v211 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a2, a3, v191);
												ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a6, a7, v191, v211);
												v213 = bic_r(v207, v66);
												v214 = any(&v213);
												if v214 {
													v218 = bsl_r(v213, add_r(v191, splat(1u32 as u32)), v191);
													(v190, v191) = (v213, v218);
													continue 'l27;
												} else {
													break 'b39;
												}
											} else {
												break 'b39;
											}
										} else {
											break 'b39;
										}
									}
									v194 = bic_r(v182, v66);
									v196 = lda_u64(add64(a6, splat64(600u64 as u64)), v194);
									sta_u32(add64(a6, add64(v196, cat_w(mul_r(splat(4u32 as u32), a7), R([vdupq_n_u32(0); 1])))), v194, splat((1i64 as i32) as u32));
									i2e943ea70600fb8e(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v194, a6, a7, splat((1i64 as i32) as u32));
									break 'b28;
								}
							} else {
								break 'b28;
							}
						}
						v188 = bsl_r(v68, splat(1u32 as u32), v67);
						v50 = v188;
						break 'b5;
					} else {
						if v69 {
							'b34: {
								v221 = fla(cx.fp as u64 + 7424, 352);
								v222 = fla(cx.fp as u64 + 18688, 352);
								v223 = (l64(a0)[first(&v68)] as u64);
								v225 = eq64(a0, splat64(v223 as u64));
								v226 = bic_r(v68, v225);
								v227 = (l64(a2)[first(&v68)] as u64);
								v229 = eq64(a2, splat64(v227 as u64));
								v230 = bic_r(v68, v229);
								v231 = orr_r(v226, v230);
								v232 = any(&v231);
								if v232 {
									i63b471503214e231(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v68, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
									v236 = fla(cx.fp as u64 + 60928, 352);
									cpy(at((cx.fp as u64 + 18688), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v68, 352);
									break 'b34;
								} else {
									i70b422a15a59a495(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v68, v223, splat(a1 as u32), v227, a3, splat(a5 as u32));
									v240 = fla(cx.fp as u64 + 60928, 352);
									cpy(at((cx.fp as u64 + 18688), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v68, 352);
									break 'b34;
								}
							}
							cpy(at((cx.fp as u64 + 7424), iota(0), 352), at((cx.fp as u64 + 18688), iota(0), 352), &v68, 352);
							v244 = idec78b0c4bfa0e25(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v68, v221);
							(v246, v247, v248, v249) = (v68, v244, v67, v66);
							'l40: loop {
								'b52: {
									v250 = any(&v246);
									if v250 {
										v258 = cne_r(v247, splat(4294967295u32 as u32));
										v259 = and_r(v246, v258);
										v260 = any(&v259);
										if v260 {
											v263 = i5ee1c2cca0836353(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v259, a0, a1, v247, a2, a3, a4);
											v264 = v263;
											v265 = and_r(v259, v264);
											v266 = bsl_r(v265, splat(0u32 as u32), v248);
											v267 = orr_r(v249, v265);
											v268 = bic_r(v259, v267);
											v269 = any(&v268);
											if v269 {
												v272 = idec78b0c4bfa0e25(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v268, v221);
												v273 = bsl_r(v268, v272, v247);
												(v246, v247, v248, v249) = (v268, v273, v266, v267);
												continue 'l40;
											} else {
												(v252, v253) = (v267, v266);
												break 'b52;
											}
										} else {
											(v252, v253) = (v249, v248);
											break 'b52;
										}
									} else {
										(v252, v253) = (v249, v248);
										break 'b52;
									}
								}
								v254 = bic_r(v68, v252);
								v255 = any(&v254);
								if v255 {
									'b82: {
										if ((a5 > 0u32)) {
											'b74: {
												v279 = fla(cx.fp as u64 + 30208, 352);
												v280 = (l64(a0)[first(&v254)] as u64);
												v282 = eq64(a0, splat64(v280 as u64));
												v283 = bic_r(v254, v282);
												v284 = (l64(a2)[first(&v254)] as u64);
												v286 = eq64(a2, splat64(v284 as u64));
												v287 = bic_r(v254, v286);
												v288 = orr_r(v283, v287);
												v289 = any(&v288);
												if v289 {
													i63b471503214e231(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
													v300 = fla(cx.fp as u64 + 60928, 352);
													cpy(at((cx.fp as u64 + 30208), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v254, 352);
													break 'b74;
												} else {
													i70b422a15a59a495(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, v280, splat(a1 as u32), v284, a3, splat(a5 as u32));
													v304 = fla(cx.fp as u64 + 60928, 352);
													cpy(at((cx.fp as u64 + 30208), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v254, 352);
													break 'b74;
												}
											}
											cpy(at((cx.fp as u64 + 7424), iota(0), 352), at((cx.fp as u64 + 30208), iota(0), 352), &v254, 352);
											v308 = idec78b0c4bfa0e25(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, v221);
											(v310, v311, v312) = (v254, v308, splat(0u32 as u32));
											'l79: loop {
												v313 = any(&v310);
												if v313 {
													v316 = cne_r(v311, splat(4294967295u32 as u32));
													v317 = and_r(v310, v316);
													v318 = any(&v317);
													if v318 {
														'b106: {
															v321 = i5ee1c2cca0836353(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v317, a0, a1, v311, a2, a3, a5);
															v322 = v321;
															v323 = and_r(v317, v322);
															v324 = any(&v323);
															if v324 {
																'b113: {
																	v328 = ne64(a6, splat64(0u64 as u64));
																	v329 = and_r(v323, v328);
																	v330 = any(&v329);
																	if v330 {
																		(v342, v343) = (v329, splat(0u32 as u32));
																		'l112: loop {
																			'b127: {
																				v344 = any(&v342);
																				if v344 {
																					v359 = clt_r(v343, splat(a4 as u32));
																					v360 = and_r(v342, v359);
																					v361 = any(&v360);
																					if v361 {
																						v364 = add_r(a7, v312);
																						v365 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v360, a0, splat(a1 as u32), v311, v343);
																						ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v360, a6, v364, v343, v365);
																						v367 = bic_r(v360, v252);
																						v368 = any(&v367);
																						if v368 {
																							v372 = bsl_r(v367, add_r(v343, splat(1u32 as u32)), v343);
																							(v342, v343) = (v367, v372);
																							continue 'l112;
																						} else {
																							break 'b127;
																						}
																					} else {
																						break 'b127;
																					}
																				} else {
																					break 'b127;
																				}
																			}
																			v346 = bic_r(v329, v252);
																			v347 = add_r(a7, v312);
																			v349 = lda_u64(add64(a6, splat64(600u64 as u64)), v346);
																			sta_u32(add64(a6, add64(v349, cat_w(mul_r(splat(4u32 as u32), v347), R([vdupq_n_u32(0); 1])))), v346, splat((-1i64 as i32) as u32));
																			i2e943ea70600fb8e(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v346, a6, v347, splat((-1i64 as i32) as u32));
																			break 'b113;
																		}
																	} else {
																		break 'b113;
																	}
																}
																v340 = bsl_r(v323, add_r(v312, splat(1u32 as u32)), v312);
																v333 = v340;
																break 'b106;
															} else {
																v333 = v312;
																break 'b106;
															}
														}
														v334 = bic_r(v317, v252);
														v335 = any(&v334);
														if v335 {
															v375 = idec78b0c4bfa0e25(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v334, v221);
															v376 = bsl_r(v334, v375, v311);
															(v310, v311, v312) = (v334, v376, v333);
															continue 'l79;
														} else {
															v293 = v333;
															break 'b82;
														}
													} else {
														v293 = v312;
														break 'b82;
													}
												} else {
													v293 = v312;
													break 'b82;
												}
											}
										} else {
											v291 = i7210e2bd56db7272(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, a0, splat(a1 as u32));
											(v379, v380, v381) = (v254, splat(0u32 as u32), splat(0u32 as u32));
											'l70: loop {
												v382 = any(&v379);
												if v382 {
													v385 = clt_r(v380, v291);
													v386 = and_r(v379, v385);
													v387 = any(&v386);
													if v387 {
														'b93: {
															v390 = ic4775f6a8ec07e4e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v386, a0, splat(a1 as u32), v380);
															v391 = v390;
															v392 = and_r(v386, v391);
															v393 = any(&v392);
															if v393 {
																'b99: {
																	v397 = ne64(a6, splat64(0u64 as u64));
																	v398 = and_r(v392, v397);
																	v399 = any(&v398);
																	if v399 {
																		(v411, v412) = (v398, splat(0u32 as u32));
																		'l98: loop {
																			'b118: {
																				v413 = any(&v411);
																				if v413 {
																					v428 = clt_r(v412, splat(a4 as u32));
																					v429 = and_r(v411, v428);
																					v430 = any(&v429);
																					if v430 {
																						v433 = add_r(a7, v381);
																						v434 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v429, a0, splat(a1 as u32), v380, v412);
																						ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v429, a6, v433, v412, v434);
																						v436 = bic_r(v429, v252);
																						v437 = any(&v436);
																						if v437 {
																							v441 = bsl_r(v436, add_r(v412, splat(1u32 as u32)), v412);
																							(v411, v412) = (v436, v441);
																							continue 'l98;
																						} else {
																							break 'b118;
																						}
																					} else {
																						break 'b118;
																					}
																				} else {
																					break 'b118;
																				}
																			}
																			v415 = bic_r(v398, v252);
																			v416 = add_r(a7, v381);
																			v418 = lda_u64(add64(a6, splat64(600u64 as u64)), v415);
																			sta_u32(add64(a6, add64(v418, cat_w(mul_r(splat(4u32 as u32), v416), R([vdupq_n_u32(0); 1])))), v415, splat((-1i64 as i32) as u32));
																			i2e943ea70600fb8e(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v415, a6, v416, splat((-1i64 as i32) as u32));
																			break 'b99;
																		}
																	} else {
																		break 'b99;
																	}
																}
																v409 = bsl_r(v392, add_r(v381, splat(1u32 as u32)), v381);
																v402 = v409;
																break 'b93;
															} else {
																v402 = v381;
																break 'b93;
															}
														}
														v403 = bic_r(v386, v252);
														v404 = any(&v403);
														if v404 {
															v445 = bsl_r(v403, add_r(v380, splat(1u32 as u32)), v380);
															(v379, v380, v381) = (v403, v445, v402);
															continue 'l70;
														} else {
															v293 = v402;
															break 'b82;
														}
													} else {
														v293 = v381;
														break 'b82;
													}
												} else {
													v293 = v381;
													break 'b82;
												}
											}
										}
									}
									'b95: {
										v295 = ne64(a6, splat64(0u64 as u64));
										v296 = and_r(v254, v295);
										v297 = any(&v296);
										if v297 {
											(v453, v454) = (v296, splat(0u32 as u32));
											'l94: loop {
												'b111: {
													v455 = any(&v453);
													if v455 {
														v470 = clt_r(v454, splat(a4 as u32));
														v471 = and_r(v453, v470);
														v472 = any(&v471);
														if v472 {
															v475 = add_r(a7, v293);
															v476 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v471, a2, a3, v454);
															ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v471, a6, v475, v454, v476);
															v478 = bic_r(v471, v252);
															v479 = any(&v478);
															if v479 {
																v483 = bsl_r(v478, add_r(v454, splat(1u32 as u32)), v454);
																(v453, v454) = (v478, v483);
																continue 'l94;
															} else {
																break 'b111;
															}
														} else {
															break 'b111;
														}
													} else {
														break 'b111;
													}
												}
												v457 = bic_r(v296, v252);
												v458 = add_r(a7, v293);
												v460 = lda_u64(add64(a6, splat64(600u64 as u64)), v457);
												sta_u32(add64(a6, add64(v460, cat_w(mul_r(splat(4u32 as u32), v458), R([vdupq_n_u32(0); 1])))), v457, splat((1i64 as i32) as u32));
												i2e943ea70600fb8e(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v457, a6, v458, splat((1i64 as i32) as u32));
												break 'b95;
											}
										} else {
											break 'b95;
										}
									}
									v451 = bsl_r(v254, add_r(v293, splat(1u32 as u32)), v253);
									v50 = v451;
									break 'b5;
								} else {
									v50 = v253;
									break 'b5;
								}
							}
						} else {
							v50 = v67;
							break 'b5;
						}
					}
				} else {
					v50 = v67;
					break 'b5;
				}
			} else {
				v50 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v48 = i02ae3dac81bbfdb8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, v22, a3, a4, a5, v27, a7);
			v50 = v48;
			break 'b5;
		}
	}
	return v50;
}

/// `house_hash`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4adbac7c864bd8d(cx: Cx) {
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
	ic3d48ca19dfd08b0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_sort_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4dc30d9129e527c(cx: Cx) {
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
	i4f02a87755330346(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_sort_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4f1fc47f0c02c90(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<1>;
	'b5: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a3)[first(&v1)] as u64);
		v15 = eq64(a3, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = fla(cx.fp as u64 + 7424, 208);
				v21 = fla(cx.fp as u64 + 14080, 208);
				v22 = any(&v12);
				if v22 {
					i4c302e6cdbd9fd37(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
					v29 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
					break 'b6;
				} else {
					i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v9, a1, a2, false);
					v33 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v1, 208);
				v37 = fla(cx.fp as u64 + 20736, 64);
				v38 = a1.wrapping_add(4u64);
				v39 = (((v38 as u64)) as *const u32).read_unaligned();
				v40 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v39 as u32));
				v41 = fla(cx.fp as u64 + 7628, 208);
				v42 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v43 = fla(cx.fp as u64 + 22784, 64);
				v44 = (l64(v40)[first(&v1)] as u64);
				v46 = eq64(v40, splat64(v44 as u64));
				v47 = bic_r(v1, v46);
				v48 = any(&v47);
				if v48 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v40, v42);
					v51 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v44, v42);
					v55 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v1, 64);
			v59 = (((v38 as u64)) as *const u32).read_unaligned();
			v60 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v59 as u32));
			v61 = i04899f29c4251e59(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v20, v37, a5);
			v26 = v61;
			break 'b5;
		} else {
			v24 = icc039973972a4083(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, v13, a4, a5);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `wave_head_size_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie577c0f36db3d0e8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v37: u32;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v81: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v139: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v172: R<1>;
	let mut v177: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v231: R<1>;
	v7 = k;
	v37 = 0u32;
	v52 = (l64(a3)[first(&v7)] as u64);
	v54 = eq64(a3, splat64(v52 as u64));
	v55 = bic_r(v7, v54);
	v56 = any(&v55);
	if v56 {
		v58 = (cx.fp as u64 + 7936);
		v59 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v61 = (cx.fp as u64 + 38912);
		{ let f = [(v61 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v59 as u64) as *mut u8, 176); }
		{ let f = [(v59 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v58 as u64) as *mut u8, 176); }
		v64 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v7, a5, a3, a27);
		v66 = ceq_r(v64, splat(4294967295u32 as u32));
		v67 = and_r(v7, v66);
		v68 = bic_r(v7, v67);
		v69 = any(&v68);
		if v69 {
			'b7: {
				v73 = (words1(v64)[first(&v68)] as u32);
				v74 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v68, a5, a3, v73);
				v76 = lda_u32(add64(a3, splat64(12u64 as u64)), v68);
				v81 = bsl_w(v68, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v64, v76), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v87 = mul64(cat_w(mul_r(v64, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v89 = bsl_w(v68, add64(splat64(a4 as u64), v87), splat64(a4 as u64));
				v91 = bsl_w(v68, add64(splat64(a5 as u64), v87), splat64(a5 as u64));
				v94 = add_r(mul_r(sub_r(splat(a27 as u32), v74), splat(8u32 as u32)), a28);
				v95 = lda_u32(a3, v68);
				v100 = lda_u32(add64(v89, mul64(cat_w(add_r(splat(0u32 as u32), v95), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v68);
				v101 = cge_r(v94, v100);
				v102 = v101;
				v103 = bic_r(v68, v102);
				v104 = any(&v103);
				if v104 {
					v108 = lda_u32(add64(v91, splat64(360u64 as u64)), v103);
					v109 = cne_r(v108, splat(0u32 as u32));
					v110 = v109;
					v111 = bic_r(v103, v110);
					v113 = lda_u32(add64(v91, splat64(364u64 as u64)), v111);
					v116 = bsl_r(v103, orr_r(v109, cne_r(v113, splat(0u32 as u32))), v101);
					v119 = v116;
					break 'b7;
				} else {
					v119 = v101;
					break 'b7;
				}
			}
			v120 = v119;
			v121 = and_r(v68, v120);
			v122 = orr_r(v67, v121);
			v123 = bic_r(v68, v122);
			v124 = any(&v123);
			if v124 {
				v127 = lda_u32(add64(v81, splat64(4u64 as u64)), v123);
				v128 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v123, v58, v127);
				(v131, v132, v133, v134, v135, v136) = (v123, splat(0u32 as u32), splat(v37 as u32), splat(v37 as u32), splat(v37 as u32), splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v137 = any(&v131);
						if v137 {
							v142 = lda_u32(add64(v128, splat64(320u64 as u64)), v131);
							v143 = bsl_r(v131, v142, v133);
							v145 = clt_r(v132, v143);
							v146 = and_r(v131, v145);
							v147 = any(&v146);
							if v147 {
								v151 = lda_u32(add64(v128, splat64(324u64 as u64)), v146);
								v152 = bsl_r(v146, v151, v134);
								v157 = bsl_r(v146, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v152, v132), splat(3u32 as u32)))), v135);
								v160 = lda_u32(add64(v128, cat_w(v157, R([vdupq_n_u32(0); 1]))), v146);
								v163 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
								v164 = and_r(v146, v163);
								v166 = bsl_r(v164, add_r(v136, splat(1u32 as u32)), v136);
								v167 = bic_r(v146, v122);
								v168 = any(&v167);
								if v168 {
									v172 = bsl_r(v167, add_r(v132, splat(1u32 as u32)), v132);
									(v131, v132, v133, v134, v135, v136) = (v167, v172, v143, v152, v157, v166);
									continue 'l10;
								} else {
									v139 = v166;
									break 'b15;
								}
							} else {
								v139 = v136;
								break 'b15;
							}
						} else {
							v139 = v136;
							break 'b15;
						}
					}
					(v175, v176) = (v123, splat(16u32 as u32));
					'l18: loop {
						'b23: {
							v177 = any(&v175);
							if v177 {
								v193 = clt_r(v176, mul_r(splat(2u32 as u32), v139));
								v194 = and_r(v175, v193);
								v195 = any(&v194);
								if v195 {
									v199 = bsl_r(v194, mul_r(v176, splat(2u32 as u32)), v176);
									v200 = bic_r(v194, v122);
									(v175, v176) = (v200, v199);
									continue 'l18;
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						}
						v181 = cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v176)), R([vdupq_n_u32(0); 1]));
						v182 = (l64(v91)[first(&v123)] as u64);
						v183 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v123, v182, 4u32, v181);
						v185 = ceq_r(v183, R([vdupq_n_u32(0); 1]));
						v186 = and_r(v123, v185);
						v187 = orr_r(v122, v186);
						v188 = bic_r(v123, v187);
						v189 = any(&v188);
						if v189 {
							v204 = lda_u32(add64(v81, splat64(16u64 as u64)), v188);
							v205 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v188, v58, v204);
							sta_u32(add64(v205, splat64(320u64 as u64)), v188, v176);
							(v210, v211) = (v188, splat(0u32 as u32));
							'l26: loop {
								v212 = any(&v210);
								if v212 {
									v216 = clt_r(v211, mul_r(splat(4u32 as u32), v176));
									v217 = and_r(v210, v216);
									v218 = any(&v217);
									if v218 {
										sta_u32(add64(v205, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v211)), R([vdupq_n_u32(0); 1]))), v217, splat(0u32 as u32));
										v226 = bic_r(v217, v187);
										v227 = any(&v226);
										if v227 {
											v231 = bsl_r(v226, add_r(v211, splat(1u32 as u32)), v211);
											(v210, v211) = (v226, v231);
											continue 'l26;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		ia02f7133ba5fe2f0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v52, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5ce425b82d8122f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v17: R<1>;
	let mut v47: R<1>;
	let mut v48: u32;
	let mut v61: bool;
	let mut v70: u64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v105: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: u32;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: u64;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v223: u64;
	let mut v224: u32;
	let mut v226: R<2>;
	let mut v229: u64;
	let mut v230: u32;
	let mut v232: u64;
	let mut v236: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: u32;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v326: R<2>;
	let mut v331: R<2>;
	let mut v333: R<1>;
	let mut v336: R<1>;
	let mut v296: R<1>;
	let mut v297: u32;
	let mut v298: u32;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v337: bool;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v356: R<1>;
	let mut v317: R<1>;
	let mut v362: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v371: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v482: R<1>;
	let mut v381: R<1>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v392: R<2>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v401: R<1>;
	let mut v404: R<1>;
	let mut v406: R<1>;
	let mut v409: R<1>;
	let mut v402: bool;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v476: R<1>;
	let mut v479: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v480: R<1>;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<1>;
	let mut v445: R<1>;
	let mut v446: R<2>;
	let mut v448: R<1>;
	let mut v450: R<2>;
	let mut v456: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	v17 = k;
	v47 = R([vdupq_n_u32(0); 1]);
	v48 = 0u32;
	v61 = false;
	v70 = (l64(a3)[first(&v17)] as u64);
	v72 = eq64(a3, splat64(v70 as u64));
	v73 = bic_r(v17, v72);
	v74 = any(&v73);
	if v74 {
		v76 = (cx.fp as u64 + 7936);
		v77 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v79 = (cx.fp as u64 + 50176);
		{ let f = [(v79 as u64); 8]; core::ptr::copy(f[first(&v17)] as *const u8, (v77 as u64) as *mut u8, 176); }
		{ let f = [(v77 as u64); 8]; core::ptr::copy(f[first(&v17)] as *const u8, (v76 as u64) as *mut u8, 176); }
		v82 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, a27);
		v84 = ceq_r(v82, splat(4294967295u32 as u32));
		v85 = and_r(v17, v84);
		v86 = bic_r(v17, v85);
		v87 = any(&v86);
		if v87 {
			'b7: {
				v91 = (words1(v82)[first(&v86)] as u32);
				v92 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v86, a5, a3, v91);
				v94 = lda_u32(add64(a3, splat64(12u64 as u64)), v86);
				v99 = bsl_w(v86, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v82, v94), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v101 = lda_u32(add64(a3, splat64(16u64 as u64)), v86);
				v105 = bsl_w(v86, add64(splat64(a2 as u64), cat_w(mul_r(v82, v101), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v111 = mul64(cat_w(mul_r(v82, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v113 = bsl_w(v86, add64(splat64(a4 as u64), v111), splat64(a4 as u64));
				v115 = bsl_w(v86, add64(splat64(a5 as u64), v111), splat64(a5 as u64));
				v118 = add_r(mul_r(sub_r(splat(a27 as u32), v92), splat(8u32 as u32)), a28);
				v119 = lda_u32(a3, v86);
				v124 = lda_u32(add64(v113, mul64(cat_w(add_r(splat(0u32 as u32), v119), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v86);
				v125 = cge_r(v118, v124);
				v126 = v125;
				v127 = bic_r(v86, v126);
				v128 = any(&v127);
				if v128 {
					v132 = lda_u32(add64(v115, splat64(360u64 as u64)), v127);
					v133 = cne_r(v132, splat(0u32 as u32));
					v134 = v133;
					v135 = bic_r(v127, v134);
					v137 = lda_u32(add64(v115, splat64(364u64 as u64)), v135);
					v140 = bsl_r(v127, orr_r(v133, cne_r(v137, splat(0u32 as u32))), v125);
					v143 = v140;
					break 'b7;
				} else {
					v143 = v125;
					break 'b7;
				}
			}
			v144 = v143;
			v145 = and_r(v86, v144);
			v146 = orr_r(v85, v145);
			v147 = bic_r(v86, v146);
			v148 = any(&v147);
			if v148 {
				v151 = lda_u32(add64(v99, splat64(0u64 as u64)), v147);
				v152 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v151);
				v154 = lda_u32(add64(v99, splat64(8u64 as u64)), v147);
				v155 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v154);
				v157 = lda_u32(add64(v99, splat64(12u64 as u64)), v147);
				v158 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v157);
				v160 = lda_u32(add64(v99, splat64(52u64 as u64)), v147);
				v161 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v160);
				v163 = lda_u32(add64(v99, splat64(4u64 as u64)), v147);
				v164 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v163);
				v166 = lda_u32(add64(v99, splat64(16u64 as u64)), v147);
				v167 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v166);
				v168 = add64(v164, splat64(324u64 as u64));
				v169 = lda_u32(v168, v147);
				v176 = lda_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v169, v118), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v147);
				v179 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v180 = and_r(v147, v179);
				v181 = orr_r(v146, v180);
				v182 = bic_r(v147, v181);
				v183 = any(&v182);
				if v183 {
					'b14: {
						v186 = lda_u32(v105, v182);
						v188 = lda_u32(add64(v105, splat64(12u64 as u64)), v182);
						v189 = (words1(v186)[first(&v182)] as u32);
						v190 = i6a67fd23d2f14696(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v152, v161, v164, v118, v189);
						v191 = lda_u32(v168, v182);
						v198 = lda_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v191, v118), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v182);
						v199 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v152, v198, v186);
						v201 = lda_u32(add64(v167, splat64(320u64 as u64)), v182);
						v202 = sub_r(v201, splat(1u32 as u32));
						v203 = fla(cx.fp as u64 + 22784, 48);
						v205 = lda_u32(add64(v99, splat64(56u64 as u64)), v182);
						v206 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v76, v205);
						v208 = lda_u32(add64(v99, splat64(60u64 as u64)), v182);
						v209 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v76, v208);
						v210 = fla(cx.fp as u64 + 24320, 48);
						v211 = (l64(v206)[first(&v182)] as u64);
						v213 = eq64(v206, splat64(v211 as u64));
						v214 = bic_r(v182, v213);
						v215 = (l64(v209)[first(&v182)] as u64);
						v217 = eq64(v209, splat64(v215 as u64));
						v218 = bic_r(v182, v217);
						v219 = orr_r(v214, v218);
						v220 = any(&v219);
						if v220 {
							v223 = (l64(v99)[first(&v182)] as u64);
							v224 = (words1(v188)[first(&v182)] as u32);
							i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v223, v206, v209, 5u32, v224, 2u32);
							v226 = fla(cx.fp as u64 + 36352, 48);
							cpy(at((cx.fp as u64 + 24320), iota(0), 48), at((cx.fp as u64 + 36352), iota(0), 48), &v182, 48);
							break 'b14;
						} else {
							v229 = (l64(v99)[first(&v182)] as u64);
							v230 = (words1(v188)[first(&v182)] as u32);
							ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v229, v211, v215, 5u32, v230, 2u32);
							v232 = (cx.fp as u64 + 36352);
							cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v232 as u64); 8], &v182, 48);
							break 'b14;
						}
					}
					cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 24320), iota(0), 48), &v182, 48);
					v236 = lda_u32(v168, v182);
					v243 = lda_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v236, v118), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v182);
					v244 = v243;
					v245 = i0ba82dfc0a0b17f6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v152, v161, v164, v118, v189);
					v246 = cne_r(v245, splat(4294967295u32 as u32));
					v247 = (words1(v188)[first(&v182)] as u32);
					v248 = ia0869937e60829e7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v152, v161, v164, v118, v189, v247);
					v249 = ic2fbf250e0ed226a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v248);
					v250 = and_r(v249, v202);
					(v252, v253, v254, v255, v256, v257) = (v182, splat(0u32 as u32), v250, splat(v48 as u32), splat(if false { u32::MAX } else { 0 }), v47);
					'l15: loop {
						'b20: {
							v258 = any(&v252);
							if v258 {
								v264 = cle_r(v253, v202);
								v265 = and_r(v252, v264);
								v266 = any(&v265);
								if v266 {
									'b25: {
										v269 = add64(v167, splat64(384u64 as u64));
										v272 = add64(v269, cat_w(mul_r(splat(16u32 as u32), v254), R([vdupq_n_u32(0); 1])));
										v273 = { let a = l64(v272); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v265); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v274 = bsl_r(v265, v273, v255);
										v276 = ceq_r(v274, splat(0u32 as u32));
										v277 = and_r(v265, v276);
										v278 = any(&v277);
										if v278 {
											v282 = { let a = l64(v272); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v118, splat(1u32 as u32))); let b = bits(&v277); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
											v283 = bsl_r(v277, v282, v274);
											v286 = v283;
											break 'b25;
										} else {
											v286 = v274;
											break 'b25;
										}
									}
									'b31: {
										v288 = ceq_r(v286, splat(0u32 as u32));
										v289 = and_r(v265, v288);
										v290 = bsl_r(v289, splat(if true { u32::MAX } else { 0 }), v256);
										v291 = orr_r(v257, v289);
										v292 = bic_r(v265, v291);
										v293 = bic_r(v292, v181);
										v294 = any(&v293);
										if v294 {
											v296 = sub_r(v286, splat(1u32 as u32));
											v297 = (words1(v186)[first(&v293)] as u32);
											v298 = (words1(v188)[first(&v293)] as u32);
											v299 = ib1d646bacff44359(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v293, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v248, v296, v297, v298);
											v300 = v299;
											v301 = and_r(v293, v300);
											v302 = orr_r(v291, v301);
											v303 = bic_r(v293, v302);
											v304 = bic_r(v303, v181);
											v307 = bsl_r(v304, and_r(add_r(v254, splat(1u32 as u32)), v202), v254);
											(v310, v311) = (v302, v307);
											break 'b31;
										} else {
											(v310, v311) = (v291, v254);
											break 'b31;
										}
									}
									v312 = bic_r(v265, v310);
									v313 = bic_r(v312, v181);
									v314 = any(&v313);
									if v314 {
										v317 = bsl_r(v313, add_r(v253, splat(1u32 as u32)), v253);
										(v252, v253, v254, v255, v256, v257) = (v313, v317, v311, v274, v290, v310);
										continue 'l15;
									} else {
										(v260, v261) = (v311, v290);
										break 'b20;
									}
								} else {
									(v260, v261) = (v254, v256);
									break 'b20;
								}
							} else {
								(v260, v261) = (v254, v256);
								break 'b20;
							}
						}
						if v183 {
							'b30: {
								v320 = v246;
								v321 = and_r(v182, v320);
								v322 = bic_r(v182, v320);
								v323 = any(&v321);
								if v323 {
									v326 = add64(v167, splat64(384u64 as u64));
									v331 = add64(v326, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v260), splat(1u32 as u32))), R([vdupq_n_u32(0); 1])));
									{ let a = l64(v331); let xs = words1(v244); let ys = [0; 8]; let b = bits(&v321); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									v336 = v261;
									break 'b30;
								} else {
									v336 = splat(if v61 { u32::MAX } else { 0 });
									break 'b30;
								}
							}
							'b38: {
								v337 = any(&v322);
								if v337 {
									'b39: {
										v339 = and_r(v248, splat(2147483647u32 as u32));
										v341 = add_r(mul_r(v188, splat(8u32 as u32)), v339);
										v343 = lda_u32(add64(v161, splat64(324u64 as u64)), v322);
										v349 = lda_u32(add64(v161, cat_w(add_r(add_r(v343, mul_r(splat(128u32 as u32), v341)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v322);
										v350 = cne_r(v349, splat(0u32 as u32));
										v351 = v350;
										v352 = and_r(v322, v351);
										v353 = any(&v352);
										if v353 {
											v362 = add64(v167, splat64(384u64 as u64));
											v367 = add64(v362, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v260), splat(2u32 as u32))), R([vdupq_n_u32(0); 1])));
											v368 = ide3ff16867a8b432(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v352, splat64(v76 as u64), v152, v161, v203, v164, v118);
											{ let a = l64(v367); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v368)))); let ys = [0; 8]; let b = bits(&v352); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b39;
										} else {
											break 'b39;
										}
									}
									v375 = ceq_r(v261, R([vdupq_n_u32(0); 1]));
									v376 = and_r(v322, v375);
									v377 = bic_r(v322, v375);
									v378 = bsl_r(v376, splat(if false { u32::MAX } else { 0 }), v336);
									v379 = any(&v377);
									if v379 {
										'b48: {
											v381 = and_r(v377, v351);
											v382 = fla(cx.fp as u64 + 22816, 48);
											v383 = ld_u32(((cx.fp as u64 + 22816)) as *const u8, iota(0), 48);
											v386 = and_r(v350, cne_r(v383, splat(0u32 as u32)));
											v387 = and_r(v377, v386);
											v388 = bic_r(v377, v386);
											v389 = any(&v387);
											if v389 {
												'b49: {
													v392 = fla(cx.fp as u64 + 27904, 128);
													v393 = ie0a33b57f772c29a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v387, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v392);
													v394 = i9814c1ecdf2c456b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v387, splat64(v76 as u64), v161, v203, v339, v392, v393);
													v395 = cne_r(v190, splat(4294967295u32 as u32));
													v396 = v395;
													v397 = and_r(v387, v396);
													v398 = any(&v397);
													if v398 {
														v404 = ic8f60690081eb90e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v397, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v190);
														v406 = bsl_r(v397, cne_r(v404, splat(4294967295u32 as u32)), v395);
														v409 = v406;
														break 'b49;
													} else {
														v409 = v395;
														break 'b49;
													}
												}
												v411 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v244.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v412 = and_r(v387, v411);
												v413 = bic_r(v387, v411);
												v414 = ceq_r(v394, splat(0u32 as u32));
												v416 = bsl_r(v412, and_r(v414, v409), v378);
												v417 = any(&v413);
												if v417 {
													v419 = v414;
													v420 = and_r(v413, v419);
													v421 = bic_r(v413, v419);
													v423 = bsl_r(v420, ceq_r(v409, R([vdupq_n_u32(0); 1])), v416);
													v424 = any(&v421);
													if v424 {
														'b61: {
															v428 = ceq_r(and_r(v394, splat(2147483648u32 as u32)), splat(0u32 as u32));
															v429 = v428;
															v430 = and_r(v421, v429);
															v431 = any(&v430);
															if v431 {
																v434 = fla(cx.fp as u64 + 33280, 176);
																cpy(at((cx.fp as u64 + 33280), iota(0), 176), [(v76 as u64); 8], &v430, 176);
																v436 = fla(cx.fp as u64 + 38912, 48);
																cpy(at((cx.fp as u64 + 38912), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v430, 48);
																v438 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 48);
																v439 = fla(cx.fp as u64 + 38936, 48);
																v440 = ld_u32(((cx.fp as u64 + 38936)) as *const u8, iota(0), 48);
																v445 = lda_u32(add64(v438, mul64(cat_w(add_r(v440, v339), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v430);
																v446 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v430, v434, v445);
																v448 = sub_r(and_r(v394, splat(268435455u32 as u32)), splat(1u32 as u32));
																v450 = lda_u64(add64(v446, splat64(600u64 as u64)), v430);
																v456 = lda_u32(add64(v446, add64(v450, cat_w(mul_r(splat(4u32 as u32), v448), R([vdupq_n_u32(0); 1])))), v430);
																v458 = bsl_r(v430, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v456.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v428);
																v461 = v458;
																break 'b61;
															} else {
																v461 = v428;
																break 'b61;
															}
														}
														v462 = bsl_r(v421, v461, v423);
														v401 = v462;
														break 'b48;
													} else {
														v401 = v423;
														break 'b48;
													}
												} else {
													v401 = v416;
													break 'b48;
												}
											} else {
												v401 = v378;
												break 'b48;
											}
										}
										v402 = any(&v388);
										if v402 {
											'b58: {
												v464 = ceq_r(v190, splat(4294967295u32 as u32));
												v465 = v464;
												v466 = bic_r(v388, v465);
												v467 = any(&v466);
												if v467 {
													v470 = ic8f60690081eb90e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v466, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v190);
													v471 = cne_r(v470, splat(4294967295u32 as u32));
													v472 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v244.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
													v473 = and_r(v471, splat(1));
													v476 = bsl_r(v466, ceq_r(v473, and_r(v472, splat(1))), v464);
													v479 = v476;
													break 'b58;
												} else {
													v479 = v464;
													break 'b58;
												}
											}
											v480 = bsl_r(v388, v479, v401);
											v356 = v480;
											break 'b38;
										} else {
											v356 = v401;
											break 'b38;
										}
									} else {
										v356 = v378;
										break 'b38;
									}
								} else {
									v356 = v336;
									break 'b38;
								}
							}
							v358 = ceq_r(v356, R([vdupq_n_u32(0); 1]));
							v359 = and_r(v182, v358);
							v360 = any(&v359);
							if v360 {
								v482 = lda_u32(v168, v359);
								sta_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v482, v118), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v359, splat(1879048191u32 as u32));
								return ;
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
	} else {
		i4df986e8241a019e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v17, a0, a1, a2, v70, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `sk_varint`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie604df8e229baa9f(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v7: R<1>;
	let mut v16: u8;
	let mut v18: R<1>;
	let mut v19: u8;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v35: u8;
	let mut v39: u8;
	let mut v37: bool;
	let mut v40: u32;
	let mut v42: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v50: u64;
	let mut v51: u32;
	let mut v56: u8;
	let mut v57: u8;
	let mut v60: u64;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: u64;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: u32;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v80: u64;
	let mut v83: u64;
	v3 = k;
	v6 = 0u64;
	v7 = R([vdupq_n_u32(0); 1]);
	v16 = 0u8;
	(v18, v19, v20, v21, v22, v23) = (v3, v16, 0u32, 0u64, v6, v7);
	'l1: loop {
		'b4: {
			v24 = a0.wrapping_add(8u64);
			v25 = (((base_on(&v18, (v24 as u64)) as u64)) as *const u32).read_unaligned();
			v27 = (((base_on(&v18, (a0.wrapping_add(12u64) as u64)) as u64)) as *const u32).read_unaligned();
			if ((v25 >= v27)) {
				if any(&v18) { (((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8)); }
				v35 = if any(&v18) { 0u8 } else { v19 };
				v39 = v35;
				break 'b4;
			} else {
				v37 = any(&v18);
				if v37 {
					v50 = (((a0 as u64)) as *const u64).read_unaligned();
					v51 = (((v24 as u64)) as *const u32).read_unaligned();
					(((v24 as u64)) as *mut u32).write_unaligned(v51.wrapping_add(1u32));
					v56 = (((v50.wrapping_add(((v51 as u64))) as u64)) as *const u8).read_unaligned();
					v57 = if any(&v18) { v56 } else { v19 };
					v39 = v57;
					break 'b4;
				} else {
					v39 = v19;
					break 'b4;
				}
			}
		}
		'b9: {
			v40 = (v39 as u32);
			v42 = (((v40 & 127u32)) as u64);
			v45 = (v21 | v42.wrapping_shl(((v20 as u64)) as u32));
			v46 = if any(&v18) { v45 } else { v21 };
			if ((((v40 & 128u32)) == 0u32)) {
				v60 = if any(&v18) { v45 } else { v22 };
				v61 = orr_r(v23, v18);
				(v64, v65) = (v61, v60);
				break 'b9;
			} else {
				(v64, v65) = (v23, v22);
				break 'b9;
			}
		}
		'b14: {
			v66 = bic_r(v18, v64);
			v67 = any(&v66);
			if v67 {
				v70 = if any(&v66) { v20.wrapping_add(7u32) } else { v20 };
				if v67 {
					if ((v70 < 64u32)) {
						(v18, v19, v20, v21, v22, v23) = (v66, v39, v70, v46, v65, v64);
						continue 'l1;
					} else {
						break 'b14;
					}
				} else {
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		'b19: {
			v30 = bic_r(v3, v64);
			v31 = any(&v30);
			if v31 {
				(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
				v80 = if any(&v30) { 0u64 } else { v65 };
				v83 = v80;
				break 'b19;
			} else {
				v83 = v65;
				break 'b19;
			}
		}
		return v83;
	}
}

/// `wv_holds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie60cfde2131caea8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	'b5: {
		v2 = k;
		v17 = if6a37cb3f02866cb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(32u32 as u32)));
		v19 = if6a37cb3f02866cb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(48u32 as u32)));
		v20 = add_r(a5, splat(12u32 as u32));
		v23 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v20), 1);
		v24 = and_r(v23, splat(255u32 as u32));
		v26 = ceq_r(v24, splat(0u32 as u32));
		v27 = and_r(v2, v26);
		v28 = eq64(v17, v19);
		v29 = bic_r(v2, v27);
		v30 = any(&v29);
		if v30 {
			v33 = ceq_r(v24, splat(1u32 as u32));
			v34 = and_r(v29, v33);
			v36 = bsl_r(v34, ne64(v17, v19), v28);
			v37 = orr_r(v27, v34);
			v38 = bic_r(v29, v37);
			v39 = any(&v38);
			if v39 {
				v45 = ceq_r(v24, splat(2u32 as u32));
				v46 = and_r(v38, v45);
				v48 = bsl_r(v46, lt64s(v17, v19), v36);
				v49 = orr_r(v37, v46);
				v50 = bic_r(v38, v49);
				v52 = ceq_r(v24, splat(3u32 as u32));
				v53 = and_r(v50, v52);
				v55 = bsl_r(v53, ge64s(v19, v17), v48);
				v56 = orr_r(v49, v53);
				v57 = bic_r(v50, v56);
				v59 = ceq_r(v24, splat(4u32 as u32));
				v60 = and_r(v57, v59);
				v62 = bsl_r(v60, lt64s(v19, v17), v55);
				v63 = orr_r(v56, v60);
				v64 = bic_r(v57, v63);
				v66 = bsl_r(v64, ge64s(v17, v19), v62);
				v42 = v66;
				break 'b5;
			} else {
				v42 = v36;
				break 'b5;
			}
		} else {
			v42 = v28;
			break 'b5;
		}
	}
	return v42;
}

/// `change_rows_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie622a47bdd345059(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	'b5: {
		v3 = k;
		v15 = (l64(a0)[first(&v3)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v3, v17);
		v19 = (l64(a3)[first(&v3)] as u64);
		v21 = eq64(a3, splat64(v19 as u64));
		v22 = bic_r(v3, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = (((a2.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				if ((((v27.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v37 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v38 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, splat(v37 as u32));
					v40 = lda_u32(add64(v38, splat64(320u64 as u64)), v3);
					v41 = add_r(splat(320u32 as u32), v40);
					v43 = lda_u32(add64(v38, splat64(616u64 as u64)), v3);
					v45 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v41, v43).0[r], vdupq_n_s32(-2))));
					v48 = v45;
					break 'b6;
				} else {
					v48 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v50 = cgt_r(v48, splat(0u32 as u32));
			v51 = and_r(v3, v50);
			v52 = bsl_r(v51, v48, splat(0u32 as u32));
			v34 = v52;
			break 'b5;
		} else {
			v32 = idc2d802ff1c84109(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v15, a1, a2, v19, a4, a5);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `chains_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6555c6f48d31d27(cx: Cx) {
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
	if081af233fe98cb9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `semi_flipped`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie65be64fb5bb5f30(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: bool, a4: R<1>, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: i64;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v50: i64;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b3: {
		v1 = k;
		v11 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v12 = (((a1 as u64)) as *const u32).read_unaligned();
		if a3 {
			v16 = v11;
			break 'b3;
		} else {
			v16 = v12;
			break 'b3;
		}
	}
	'b6: {
		if a3 {
			v20 = v12;
			break 'b6;
		} else {
			v20 = v11;
			break 'b6;
		}
	}
	'b9: {
		v21 = ic4d7a9eb9d6c43ec(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, splat(v16 as u32), a4);
		v22 = ceq_r(v21, R([vdupq_n_u32(0); 1]));
		v23 = v22;
		v24 = bic_r(v1, v23);
		v25 = any(&v24);
		if v25 {
			v27 = ic4d7a9eb9d6c43ec(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v24, a0, splat(v20 as u32), a4);
			v28 = bsl_r(v24, v27, v22);
			v31 = v28;
			break 'b9;
		} else {
			v31 = v22;
			break 'b9;
		}
	}
	'b14: {
		v32 = v31;
		v33 = and_r(v1, v32);
		v34 = bic_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			'b15: {
				v37 = ib30af4d3981d3da9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v34, a0, splat(v16 as u32), a4, splat(a2 as u32));
				(((a5 as u64)) as *mut i64).write_unaligned((l64(v37)[last(&v34)] as i64));
				v39 = (((a5 as u64)) as *const i64).read_unaligned();
				v40 = id0cdd541ef3aaf99(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v34, a0, v20, a2, splat64(v39 as u64));
				v42 = ceq_r(cne_r(v40, splat(4294967295u32 as u32)), R([vdupq_n_u32(0); 1]));
				v43 = v42;
				v44 = and_r(v34, v43);
				v45 = any(&v44);
				if v45 {
					v50 = (((a5 as u64)) as *const i64).read_unaligned();
					v51 = id0cdd541ef3aaf99(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v44, a0, v16, a2, splat64(v50 as u64));
					v53 = bsl_r(v44, ceq_r(v51, a4), v42);
					v56 = v53;
					break 'b15;
				} else {
					v56 = v42;
					break 'b15;
				}
			}
			v57 = bsl_r(v34, v56, splat(if false { u32::MAX } else { 0 }));
			v48 = v57;
			break 'b14;
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b14;
		}
	}
	return v48;
}

/// `phase_encruns`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6797171c828c612(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v19: i64;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	'b3: {
		v1 = k;
		v19 = 0i64;
		v21 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(292u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v30 = a0.wrapping_add(240u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		if ((v21 > 1u32)) {
			v36 = v21;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	'b6: {
		v37 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(splat(v36 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v38 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(splat(v36 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v39 = fla(cx.fp as u64 + 12288, 32);
		v40 = add_r(splat(v23 as u32), v37);
		v41 = fla(cx.fp as u64 + 13312, 32);
		i66604cb0bad80cfb(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, v30, v40, splat(0u32 as u32), splat(0u32 as u32));
		v43 = fla(cx.fp as u64 + 22016, 32);
		cpy(at((cx.fp as u64 + 13312), iota(0), 32), at((cx.fp as u64 + 22016), iota(0), 32), &v1, 32);
		cpy(at((cx.fp as u64 + 12288), iota(0), 32), at((cx.fp as u64 + 13312), iota(0), 32), &v1, 32);
		v46 = mul_r(splat(4u32 as u32), v37);
		v49 = add_r(splat(v25 as u32), mul_r(v46, splat(v27.wrapping_add(1u32) as u32)));
		v52 = add_r(splat(v29 as u32), mul_r(mul_r(splat(8u32 as u32), v37), splat(v27 as u32)));
		v54 = ceq_r(v38, splat(0u32 as u32));
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			v58 = fla(cx.fp as u64 + 16896, 104);
			cpy(at((cx.fp as u64 + 16896), iota(0), 104), [(v30 as u64); 8], &v55, 104);
			v60 = fla(cx.fp as u64 + 16936, 104);
			v61 = ld_u32(((cx.fp as u64 + 16936)) as *const u8, iota(0), 104);
			v62 = fla(cx.fp as u64 + 16992, 104);
			v63 = ld_u32(((cx.fp as u64 + 16992)) as *const u8, iota(0), 104);
			v70 = add_r(add_r(v61, mul_r(add_r(mul_r(add_r(mul_r(v40, v63), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
			v73 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v55, v70), 1);
			v75 = add_r(v49, mul_r(splat(4u32 as u32), v73));
			{ let i = words1(v75); stj_u32(v55, splat(v27 as u32), |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v81 = mul_r(v38, splat(128u32 as u32));
	v82 = add_r(v81, splat(128u32 as u32));
	v84 = clt_r(splat(v27 as u32), v82);
	v85 = bic_r(v1, v84);
	v86 = bsl_r(v85, v82, splat(v27 as u32));
	v88 = cge_r(v81, v86);
	v89 = and_r(v1, v88);
	v90 = bic_r(v1, v89);
	v91 = any(&v90);
	if v91 {
		'b11: {
			v93 = fla(cx.fp as u64 + 16896, 104);
			cpy(at((cx.fp as u64 + 16896), iota(0), 104), [(v30 as u64); 8], &v90, 104);
			v95 = fla(cx.fp as u64 + 16932, 104);
			v96 = ld_u32(((cx.fp as u64 + 16932)) as *const u8, iota(0), 104);
			v97 = fla(cx.fp as u64 + 16984, 104);
			v98 = ld_u32(((cx.fp as u64 + 16984)) as *const u8, iota(0), 104);
			v105 = add_r(add_r(v96, mul_r(add_r(mul_r(add_r(mul_r(v40, v98), v38), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32));
			v108 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v90, v105), 1);
			v110 = cgt_r(v81, splat(0u32 as u32));
			v111 = and_r(v90, v110);
			v112 = bic_r(v90, v110);
			v113 = any(&v111);
			if v113 {
				v117 = iacef3bb303496c64(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v111, splat64(a0 as u64), v39, sub_r(v81, splat(1u32 as u32)));
				v120 = v117;
				break 'b11;
			} else {
				v120 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v121 = bsl_w(v112, splat64((0i64 as i64) as u64), v120);
		(v123, v124, v125, v126) = (v90, v81, v121, v108);
		'l12: loop {
			v127 = any(&v123);
			if v127 {
				v130 = clt_r(v124, v86);
				v131 = and_r(v123, v130);
				v132 = any(&v131);
				if v132 {
					'b19: {
						v135 = iacef3bb303496c64(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v131, splat64(a0 as u64), v39, v124);
						v136 = ceq_r(v124, splat(0u32 as u32));
						v139 = orr_r(v136, ne64(v135, v125));
						v140 = and_r(v131, v139);
						v141 = any(&v140);
						if v141 {
							v145 = add_r(v49, mul_r(splat(4u32 as u32), v126));
							{ let i = words1(v145); stj_u32(v140, v124, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v150 = add_r(v52, mul_r(splat(8u32 as u32), v126));
							{ let i = words1(v150); stj_u64(v140, v135, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v155 = bsl_r(v140, add_r(v126, splat(1u32 as u32)), v126);
							v158 = v155;
							break 'b19;
						} else {
							v158 = v126;
							break 'b19;
						}
					}
					v159 = bsl_w(v131, v135, v125);
					v160 = bic_r(v131, v89);
					v161 = any(&v160);
					if v161 {
						v164 = bsl_r(v160, add_r(v124, splat(1u32 as u32)), v124);
						(v123, v124, v125, v126) = (v160, v164, v159, v158);
						continue 'l12;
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

