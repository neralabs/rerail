//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_encruns_inner`, called.
pub(super) unsafe fn ic2883d9393b5ed57(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<2>;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v112: R<4>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<4>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 73216);
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			'b13: {
				v106 = fla(cx.fp as u64 + 19968, 208);
				v107 = fla(cx.fp as u64 + 26624, 208);
				i250a55ad7b21dd60(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v61, v64, true);
				v109 = fla(cx.fp as u64 + 75776, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 75776), &v94, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v94, 208);
				v112 = fla(cx.fp as u64 + 33280, 64);
				v113 = v61.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v114);
				v116 = fla(cx.fp as u64 + 20172, 208);
				v117 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v118 = fla(cx.fp as u64 + 35328, 64);
				v120 = splat(if ((v115 == v115)) { u32::MAX } else { 0 });
				v121 = bic_r(v94, v120);
				v122 = any(&v121);
				if v122 {
					ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, splat64(v115 as u64), v117);
					v126 = fla(cx.fp as u64 + 59392, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v94, 64);
					break 'b13;
				} else {
					ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v115, v117);
					v130 = fla(cx.fp as u64 + 59392, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v94, 64);
					break 'b13;
				}
			}
			cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v94, 64);
			v134 = (((v113 as u64)) as *const u32).read_unaligned();
			v135 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v134);
			v136 = fla(cx.fp as u64 + 37632, 104);
			v138 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v138);
			v140 = fla(cx.fp as u64 + 56320, 64);
			cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 33280), &v94, 64);
			v142 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
			v144 = lda_u32(add64(v142, splat64(4u64 as u64)), v94);
			v145 = fla(cx.fp as u64 + 40960, 104);
			i6f1a1859c848851d(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, splat64(v139 as u64), v106, v144);
			v147 = fla(cx.fp as u64 + 81920, 104);
			cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v94, 104);
			cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v94, 104);
			v150 = fla(cx.fp as u64 + 44288, 352);
			i71eac554bf0876c4(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v106, v112, splat64(v135 as u64), v136);
			v152 = fla(cx.fp as u64 + 87552, 352);
			cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 87552), &v94, 352);
			i7e38dcd37a89cee9(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v150, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `layer_part`, called.
pub(super) unsafe fn ic2bd5be335be9a57(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: i64;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v47: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	v1 = k;
	v8 = 0i64;
	v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v13 = (((v11.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v14 = id59c7ae05c93466d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v11);
	(v16, v17, v18, v19) = (v1, splat(v13 as u32), splat(v14 as u32), splat64(v8 as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v18);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = R(core::array::from_fn(|r| vshlq_u32(add_r(v17, v18).0[r], vdupq_n_s32(-1))));
					v35 = i4e3e239e65b9109c(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, v11, 0u32, v34, 0u32, 0u64);
					v37 = bsl_w(v29, v35, v19);
					v39 = lt64s(v37, a1);
					v40 = and_r(v29, v39);
					v41 = bic_r(v29, v39);
					v43 = bsl_r(v40, add_r(v34, splat(1u32 as u32)), v17);
					v44 = bsl_r(v41, v34, v18);
					(v16, v17, v18, v19) = (v29, v43, v44, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v22 = clt_r(v17, splat(v14 as u32));
			v23 = v22;
			v24 = and_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v47 = i4e3e239e65b9109c(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v24, v11, 0u32, v17, 0u32, 0u64);
				v50 = bsl_r(v24, eq64(v47, a1), v22);
				v53 = v50;
				break 'b9;
			} else {
				v53 = v22;
				break 'b9;
			}
		}
		v54 = v53;
		v55 = bic_r(v1, v54);
		return bsl_r(v55, splat(4294967295u32 as u32), v17);
	}
}

/// `anti_rows_clear`'s chunk of every lane.
pub(super) unsafe fn ic300739e453daf87(cx: Cx) {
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
	iec7b76eb40fff3d9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ukl_stc_window`, called.
pub(super) unsafe fn ic3092915afdacaf5(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: u32) {
	let mut v3: R<2>;
	let mut v13: R<4>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v53: R<4>;
	'b3: {
		v3 = k;
		v13 = add64(splat64(a0 as u64), a1);
		v17 = lo::<2, 4>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 2])));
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
	v32 = cat_w(v20, R([vdupq_n_u32(0); 2]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<2, 4>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<2, 4>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 2]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<2, 4>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<2, 4>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `gone_one`, called.
pub(super) unsafe fn ic30a0a88defdf614(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v18: R<2>;
	let mut v16: R<2>;
	'b3: {
		v0 = k;
		if ((a5 != 0u32)) {
			v14 = ic642b9013fa8f480(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a5.wrapping_sub(1u32), a6, a7);
			v18 = v14;
			break 'b3;
		} else {
			v16 = i412813346616250d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a6, a7);
			v18 = v16;
			break 'b3;
		}
	}
	return v18;
}

/// `ic_data`, called.
pub(super) unsafe fn ic330d909a49618de(cx: Cx, k: R<2>, a0: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<2>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((48u32 & ((!7u32)))) as i64);
			v16 = lda_u32(add64(a0, splat64(48u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `kill_less`, called.
pub(super) unsafe fn ic370314e0f440792(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = lda_u64(a0, v0);
			v14 = add64(a0, splat64(8u64 as u64));
			v15 = lda_u32(v14, v0);
			v16 = mul_r(splat(4u32 as u32), a1);
			v20 = lda_u32(add64(v13, cat_w(add_r(v15, v16), R([vdupq_n_u32(0); 2]))), v0);
			v21 = lda_u64(a0, v0);
			v22 = lda_u32(v14, v0);
			v23 = mul_r(splat(4u32 as u32), a2);
			v27 = lda_u32(add64(v21, cat_w(add_r(v22, v23), R([vdupq_n_u32(0); 2]))), v0);
			v29 = cne_r(v20, v27);
			v30 = and_r(v0, v29);
			v31 = clt_r(v20, v27);
			v32 = bic_r(v0, v30);
			v33 = any(&v32);
			if v33 {
				v39 = lda_u64(a0, v32);
				v40 = add64(a0, splat64(12u64 as u64));
				v41 = lda_u32(v40, v32);
				v45 = lda_u32(add64(v39, cat_w(add_r(v41, v16), R([vdupq_n_u32(0); 2]))), v32);
				v46 = lda_u64(a0, v32);
				v47 = lda_u32(v40, v32);
				v51 = lda_u32(add64(v46, cat_w(add_r(v47, v23), R([vdupq_n_u32(0); 2]))), v32);
				v53 = cne_r(v45, v51);
				v54 = and_r(v32, v53);
				v56 = bsl_r(v54, clt_r(v45, v51), v31);
				v57 = orr_r(v30, v54);
				v58 = bic_r(v32, v57);
				v60 = bsl_r(v58, clt_r(a1, a2), v56);
				v37 = v60;
				break 'b5;
			} else {
				v37 = v31;
				break 'b5;
			}
		} else {
			v35 = i62230c9b63899235(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v37 = v35;
			break 'b5;
		}
	}
	return v37;
}

/// `wv_key_lowest`, called.
pub(super) unsafe fn ic37451dd242f99b9(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v14: i64;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<4>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v148: u64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v156: R<4>;
	let mut v160: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v172: R<4>;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<4>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v184: bool;
	let mut v129: bool;
	let mut v143: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v186: R<2>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v187: R<2>;
	let mut v140: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v218: bool;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<4>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v246: R<2>;
	let mut v247: R<4>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v258: R<4>;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v261: R<4>;
	let mut v262: R<4>;
	let mut v266: R<2>;
	let mut v269: R<4>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v286: R<2>;
	let mut v287: R<4>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v298: R<2>;
	let mut v299: R<4>;
	let mut v303: R<2>;
	let mut v308: R<4>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v314: R<4>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v315: bool;
	let mut v333: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v323: R<4>;
	let mut v324: R<4>;
	let mut v325: R<4>;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v329: R<2>;
	'b5: {
		v4 = k;
		v12 = 0u32;
		v14 = 0i64;
		v26 = (l64(a0)[first(&v4)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v4, v28);
		v30 = any(&v29);
		if v30 {
			v33 = ceq_r(a5, splat(4294967295u32 as u32));
			v34 = and_r(v4, v33);
			v35 = bic_r(v4, v34);
			v36 = any(&v35);
			if v36 {
				(v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v35, splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
				'l6: loop {
					'b11: {
						v53 = any(&v44);
						if v53 {
							v61 = add64(a0, splat64(176u64 as u64));
							v62 = lda_u64(v61, v44);
							v66 = lda_u32(add64(v62, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v44);
							v67 = bsl_r(v44, v66, v46);
							v68 = clt_r(v45, v67);
							v71 = and_r(v68, clt_r(v47, splat(2u32 as u32)));
							v72 = and_r(v44, v71);
							v73 = any(&v72);
							if v73 {
								'b16: {
									v76 = add64(a0, splat64(184u64 as u64));
									v77 = lda_u64(v76, v72);
									v78 = i23e58c204f74e21a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v72, v77, a2, v45);
									v79 = ceq_r(v78, splat(4294967295u32 as u32));
									v80 = v79;
									v81 = bic_r(v72, v80);
									v82 = any(&v81);
									if v82 {
										v85 = lda_u64(v61, v81);
										v90 = bsl_r(v81, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v45)))), v48);
										v93 = lda_u32(add64(v85, cat_w(v90, R([vdupq_n_u32(0); 2]))), v81);
										v95 = bsl_r(v81, cne_r(v93, splat(1u32 as u32)), v79);
										(v98, v99) = (v95, v90);
										break 'b16;
									} else {
										(v98, v99) = (v79, v48);
										break 'b16;
									}
								}
								'b24: {
									v100 = v98;
									v101 = and_r(v72, v100);
									v102 = bic_r(v72, v101);
									v103 = bic_r(v102, v34);
									v104 = any(&v103);
									if v104 {
										'b26: {
											v107 = ceq_r(v47, splat(0u32 as u32));
											v108 = and_r(v103, v107);
											v109 = bic_r(v103, v107);
											v110 = any(&v108);
											if v110 {
												v121 = bsl_r(v108, v78, v49);
												v122 = lda_u64(v76, v108);
												v123 = ibbfc7b1c0cc3dd18(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v108, a0, v122, a2, a3, a4, v45);
												v124 = bsl_w(v108, v123, v50);
												(v127, v128) = (v121, v124);
												break 'b26;
											} else {
												(v127, v128) = (v49, v50);
												break 'b26;
											}
										}
										'b36: {
											v129 = any(&v109);
											if v129 {
												v131 = bsl_r(v109, v78, v51);
												v132 = lda_u64(v76, v109);
												v133 = ibbfc7b1c0cc3dd18(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v109, a0, v132, a2, a3, a4, v45);
												v134 = bsl_w(v109, v133, v52);
												(v137, v138) = (v131, v134);
												break 'b36;
											} else {
												(v137, v138) = (v51, v52);
												break 'b36;
											}
										}
										v140 = bsl_r(v103, add_r(v47, splat(1u32 as u32)), v47);
										(v113, v114, v115, v116, v117) = (v140, v127, v128, v137, v138);
										break 'b24;
									} else {
										(v113, v114, v115, v116, v117) = (v47, v49, v50, v51, v52);
										break 'b24;
									}
								}
								v118 = bic_r(v72, v34);
								v119 = any(&v118);
								if v119 {
									v143 = bsl_r(v118, add_r(v45, splat(1u32 as u32)), v45);
									(v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v118, v143, v67, v113, v99, v114, v115, v116, v117);
									continue 'l6;
								} else {
									(v55, v56, v57, v58, v59) = (v113, v114, v116, v115, v117);
									break 'b11;
								}
							} else {
								(v55, v56, v57, v58, v59) = (v47, v49, v51, v50, v52);
								break 'b11;
							}
						} else {
							(v55, v56, v57, v58, v59) = (v47, v49, v51, v50, v52);
							break 'b11;
						}
					}
					if v36 {
						'b21: {
							v146 = fla(cx.fp as u64 + 10752, 352);
							v147 = fla(cx.fp as u64 + 22016, 352);
							v148 = (l64(a0)[first(&v35)] as u64);
							v150 = eq64(a0, splat64(v148 as u64));
							v151 = bic_r(v35, v150);
							v152 = any(&v151);
							if v152 {
								i07963f1896fde1c1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v35, a0, a5);
								v156 = fla(cx.fp as u64 + 52736, 352);
								cpyb((cx.fp as u64 + 22016), (cx.fp as u64 + 52736), &v35, 352);
								break 'b21;
							} else {
								i8267b0ce0565af18(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v35, v148, a5);
								v160 = fla(cx.fp as u64 + 52736, 352);
								cpyb((cx.fp as u64 + 22016), (cx.fp as u64 + 52736), &v35, 352);
								break 'b21;
							}
						}
						cpyb((cx.fp as u64 + 10752), (cx.fp as u64 + 22016), &v35, 352);
						v164 = fla(cx.fp as u64 + 11052, 352);
						{ let i = words2(iota(0)); stj_u32(v35, v55, |j| (((cx.fp as u64 + 11052)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v166 = fla(cx.fp as u64 + 11032, 352);
						v167 = cat_w(v56, R([vdupq_n_u32(0); 2]));
						{ let i = words2(iota(0)); stj_u64(v35, orr_r(v167, shl64(cat_w(v57, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((cx.fp as u64 + 11032)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v172 = fla(cx.fp as u64 + 11016, 352);
						{ let i = words2(iota(0)); stj_u64(v35, v58, |j| (((cx.fp as u64 + 11016)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v174 = fla(cx.fp as u64 + 11024, 352);
						{ let i = words2(iota(0)); stj_u64(v35, v59, |j| (((cx.fp as u64 + 11024)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v176 = i7ca55b47c938be8d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v35, v146);
						(v178, v179, v180, v181, v182, v183) = (v35, v176, splat(4294967295u32 as u32), splat(v12 as u32), splat(v12 as u32), splat64(v14 as u64));
						'l25: loop {
							'b35: {
								v184 = any(&v178);
								if v184 {
									v190 = cne_r(v179, splat(4294967295u32 as u32));
									v191 = and_r(v178, v190);
									v192 = any(&v191);
									if v192 {
										'b40: {
											v196 = cge_r(v179, v180);
											v197 = and_r(v191, v196);
											v198 = bic_r(v191, v197);
											v199 = bic_r(v198, v34);
											v200 = any(&v199);
											if v200 {
												(v212, v213, v214, v215, v216, v217) = (v199, splat(0u32 as u32), v181, splat(if true { u32::MAX } else { 0 }), v182, v183);
												'l39: loop {
													'b47: {
														v218 = any(&v212);
														if v218 {
															v228 = add64(a0, splat64(176u64 as u64));
															v229 = lda_u64(v228, v212);
															v233 = lda_u32(add64(v229, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v212);
															v234 = bsl_r(v212, v233, v214);
															v237 = and_r(clt_r(v213, v234), v215);
															v238 = and_r(v212, v237);
															v239 = any(&v238);
															if v239 {
																'b50: {
																	v246 = bsl_r(v238, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v213)))), v216);
																	v247 = lda_u64(v228, v238);
																	v250 = lda_u32(add64(v247, cat_w(v246, R([vdupq_n_u32(0); 2]))), v238);
																	v252 = ceq_r(v250, splat(3u32 as u32));
																	v253 = and_r(v238, v252);
																	v254 = bic_r(v238, v252);
																	v255 = any(&v253);
																	if v255 {
																		v258 = add64(a0, splat64(184u64 as u64));
																		v259 = lda_u64(v258, v253);
																		v260 = ibbfc7b1c0cc3dd18(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v253, a0, v259, a2, a5, v179, v213);
																		v261 = lda_u64(v258, v253);
																		v262 = lda_u64(v228, v253);
																		v266 = lda_u32(add64(v262, cat_w(add_r(v246, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v253);
																		v269 = ibbfc7b1c0cc3dd18(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v253, a0, v261, a2, a5, v179, and_r(R(core::array::from_fn(|r| vshlq_u32(v266.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																		v271 = bsl_r(v253, eq64(v260, v269), v215);
																		v274 = v271;
																		break 'b50;
																	} else {
																		v274 = v215;
																		break 'b50;
																	}
																}
																'b55: {
																	v275 = any(&v254);
																	if v275 {
																		'b56: {
																			v277 = ceq_r(v250, splat(4u32 as u32));
																			v280 = orr_r(v277, ceq_r(v250, splat(5u32 as u32)));
																			v281 = and_r(v254, v280);
																			v282 = bic_r(v254, v280);
																			v283 = any(&v281);
																			if v283 {
																				v292 = lda_u64(add64(a0, splat64(184u64 as u64)), v281);
																				v293 = ibbfc7b1c0cc3dd18(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v281, a0, v292, a2, a5, v179, v213);
																				v294 = lda_u64(v228, v281);
																				v298 = lda_u32(add64(v294, cat_w(add_r(v246, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v281);
																				v299 = cat_w(v298, R([vdupq_n_u32(0); 2]));
																				v303 = lda_u32(add64(v294, cat_w(add_r(v246, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v281);
																				v308 = bsl_w(v281, orr_r(v299, shl64(cat_w(v303, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v217);
																				v310 = bsl_r(v281, eq64(v293, v308), v274);
																				(v313, v314) = (v310, v308);
																				break 'b56;
																			} else {
																				(v313, v314) = (v274, v217);
																				break 'b56;
																			}
																		}
																		v315 = any(&v282);
																		if v315 {
																			v318 = ceq_r(v250, splat(1u32 as u32));
																			v319 = and_r(v282, v318);
																			v320 = any(&v319);
																			if v320 {
																				v323 = add64(a0, splat64(184u64 as u64));
																				v324 = lda_u64(v323, v319);
																				v325 = ibbfc7b1c0cc3dd18(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v319, a0, v324, a2, a5, v179, v213);
																				v326 = lda_u64(v323, v319);
																				v327 = ibbfc7b1c0cc3dd18(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v319, a0, v326, a2, a3, a4, v213);
																				v329 = bsl_r(v319, eq64(v325, v327), v313);
																				(v286, v287) = (v329, v314);
																				break 'b55;
																			} else {
																				(v286, v287) = (v313, v314);
																				break 'b55;
																			}
																		} else {
																			(v286, v287) = (v313, v314);
																			break 'b55;
																		}
																	} else {
																		(v286, v287) = (v274, v217);
																		break 'b55;
																	}
																}
																v288 = bic_r(v238, v34);
																v289 = any(&v288);
																if v289 {
																	v333 = bsl_r(v288, add_r(v213, splat(1u32 as u32)), v213);
																	(v212, v213, v214, v215, v216, v217) = (v288, v333, v234, v286, v246, v287);
																	continue 'l39;
																} else {
																	(v220, v221, v222, v223) = (v286, v234, v246, v287);
																	break 'b47;
																}
															} else {
																(v220, v221, v222, v223) = (v215, v234, v216, v217);
																break 'b47;
															}
														} else {
															(v220, v221, v222, v223) = (v215, v214, v216, v217);
															break 'b47;
														}
													}
													v224 = v220;
													v225 = and_r(v199, v224);
													v226 = bsl_r(v225, v179, v180);
													(v205, v206, v207, v208) = (v226, v221, v222, v223);
													break 'b40;
												}
											} else {
												(v205, v206, v207, v208) = (v180, v181, v182, v183);
												break 'b40;
											}
										}
										v209 = bic_r(v191, v34);
										v210 = any(&v209);
										if v210 {
											v336 = i7ca55b47c938be8d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v209, v146);
											v337 = bsl_r(v209, v336, v179);
											(v178, v179, v180, v181, v182, v183) = (v209, v337, v205, v206, v207, v208);
											continue 'l25;
										} else {
											v186 = v205;
											break 'b35;
										}
									} else {
										v186 = v180;
										break 'b35;
									}
								} else {
									v186 = v180;
									break 'b35;
								}
							}
							v187 = bsl_r(v35, v186, splat(4294967295u32 as u32));
							v40 = v187;
							break 'b5;
						}
					} else {
						v40 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v40 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v38 = i5345a61af54604ce(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v26, a1, a2, a3, a4, a5);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `delta_work`, called.
pub(super) unsafe fn ic3b32de089684936(cx: Cx, k: R<2>, a0: R<4>) -> R<4> {
	let mut v24: R<2>;
	let mut v27: u64;
	let mut v51: u64;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: u64;
	let mut v78: R<4>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v101: R<4>;
	let mut v104: R<4>;
	let mut v105: bool;
	let mut v107: R<4>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<4>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v127: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<4>;
	let mut v117: R<4>;
	let mut v122: R<4>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v138: R<4>;
	let mut v150: bool;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v161: R<4>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v177: R<4>;
	let mut v162: R<4>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v186: R<4>;
	let mut v189: R<4>;
	let mut v178: R<4>;
	let mut v190: bool;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v201: R<4>;
	let mut v204: R<4>;
	let mut v206: R<2>;
	let mut v207: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v217: R<4>;
	let mut v202: R<4>;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v224: R<2>;
	let mut v226: R<4>;
	let mut v229: R<4>;
	let mut v218: R<4>;
	let mut v230: bool;
	let mut v232: R<4>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v241: R<4>;
	let mut v244: R<4>;
	let mut v246: R<2>;
	let mut v247: R<4>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v257: R<4>;
	let mut v242: R<4>;
	let mut v261: R<4>;
	let mut v262: R<4>;
	let mut v264: R<2>;
	let mut v266: R<4>;
	let mut v269: R<4>;
	let mut v258: R<4>;
	let mut v270: bool;
	let mut v272: R<4>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v281: R<4>;
	let mut v284: R<4>;
	let mut v286: R<2>;
	let mut v287: R<4>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v297: R<4>;
	let mut v282: R<4>;
	let mut v301: R<4>;
	let mut v302: R<4>;
	let mut v304: R<2>;
	let mut v306: R<4>;
	let mut v309: R<4>;
	let mut v298: R<4>;
	let mut v310: bool;
	let mut v312: R<4>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v321: R<4>;
	let mut v324: R<4>;
	let mut v326: R<2>;
	let mut v327: R<4>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v337: R<4>;
	let mut v322: R<4>;
	let mut v341: R<4>;
	let mut v342: R<4>;
	let mut v344: R<2>;
	let mut v346: R<4>;
	let mut v349: R<4>;
	let mut v338: R<4>;
	let mut v350: bool;
	let mut v352: R<4>;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v361: R<4>;
	let mut v364: R<4>;
	let mut v366: R<2>;
	let mut v367: R<4>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: bool;
	let mut v377: R<4>;
	let mut v362: R<4>;
	let mut v381: R<4>;
	let mut v382: R<4>;
	let mut v384: R<2>;
	let mut v386: R<4>;
	let mut v389: R<4>;
	let mut v378: R<4>;
	let mut v390: bool;
	let mut v392: R<4>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v401: R<4>;
	let mut v404: R<4>;
	let mut v406: R<2>;
	let mut v407: R<4>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v417: R<4>;
	let mut v402: R<4>;
	let mut v421: R<4>;
	let mut v422: R<4>;
	let mut v424: R<2>;
	let mut v426: R<4>;
	let mut v429: R<4>;
	let mut v418: R<4>;
	let mut v430: bool;
	let mut v432: R<4>;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: bool;
	let mut v441: R<4>;
	let mut v444: R<4>;
	let mut v446: R<2>;
	let mut v447: R<4>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v457: R<4>;
	let mut v442: R<4>;
	let mut v461: R<4>;
	let mut v462: R<4>;
	let mut v464: R<2>;
	let mut v466: R<4>;
	let mut v469: R<4>;
	let mut v458: R<4>;
	let mut v470: bool;
	let mut v472: R<4>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: bool;
	let mut v481: R<4>;
	let mut v484: R<4>;
	let mut v486: R<2>;
	let mut v487: R<4>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: bool;
	let mut v497: R<4>;
	let mut v482: R<4>;
	let mut v501: R<4>;
	let mut v502: R<4>;
	let mut v504: R<2>;
	let mut v506: R<4>;
	let mut v509: R<4>;
	let mut v498: R<4>;
	let mut v510: bool;
	let mut v512: R<4>;
	let mut v514: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: bool;
	let mut v521: R<4>;
	let mut v524: R<4>;
	let mut v526: R<2>;
	let mut v527: R<4>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: bool;
	let mut v537: R<4>;
	let mut v522: R<4>;
	let mut v541: R<4>;
	let mut v542: R<4>;
	let mut v544: R<2>;
	let mut v546: R<4>;
	let mut v549: R<4>;
	let mut v538: R<4>;
	let mut v550: bool;
	let mut v552: R<4>;
	let mut v554: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: bool;
	let mut v561: R<4>;
	let mut v564: R<4>;
	let mut v566: R<2>;
	let mut v567: R<4>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: bool;
	let mut v577: R<4>;
	let mut v562: R<4>;
	let mut v581: R<4>;
	let mut v582: R<4>;
	let mut v584: R<2>;
	let mut v586: R<4>;
	let mut v589: R<4>;
	let mut v578: R<4>;
	let mut v590: bool;
	let mut v592: R<4>;
	let mut v594: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: bool;
	let mut v601: R<4>;
	let mut v604: R<4>;
	let mut v606: R<2>;
	let mut v607: R<4>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: bool;
	let mut v617: R<4>;
	let mut v602: R<4>;
	let mut v621: R<4>;
	let mut v622: R<4>;
	let mut v624: R<2>;
	let mut v626: R<4>;
	let mut v629: R<4>;
	let mut v618: R<4>;
	let mut v630: bool;
	let mut v632: R<4>;
	let mut v634: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: bool;
	let mut v641: R<4>;
	let mut v644: R<4>;
	let mut v646: R<2>;
	let mut v647: R<4>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: bool;
	let mut v657: R<4>;
	let mut v642: R<4>;
	let mut v661: R<4>;
	let mut v662: R<4>;
	let mut v664: R<2>;
	let mut v666: R<4>;
	let mut v669: R<4>;
	let mut v658: R<4>;
	let mut v670: bool;
	let mut v672: R<4>;
	let mut v674: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: bool;
	let mut v681: R<4>;
	let mut v684: R<4>;
	let mut v686: R<2>;
	let mut v687: R<4>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: bool;
	let mut v697: R<4>;
	let mut v682: R<4>;
	let mut v701: R<4>;
	let mut v702: R<4>;
	let mut v704: R<2>;
	let mut v706: R<4>;
	let mut v709: R<4>;
	let mut v698: R<4>;
	let mut v710: bool;
	let mut v712: R<4>;
	let mut v714: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: bool;
	let mut v721: R<4>;
	let mut v724: R<4>;
	let mut v726: R<2>;
	let mut v727: R<4>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: bool;
	let mut v737: R<4>;
	let mut v722: R<4>;
	let mut v741: R<4>;
	let mut v742: R<4>;
	let mut v744: R<2>;
	let mut v746: R<4>;
	let mut v749: R<4>;
	let mut v738: R<4>;
	let mut v750: bool;
	let mut v752: R<4>;
	let mut v754: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: bool;
	let mut v761: R<4>;
	let mut v764: R<4>;
	let mut v766: R<2>;
	let mut v767: R<4>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: bool;
	let mut v777: R<4>;
	let mut v762: R<4>;
	let mut v781: R<4>;
	let mut v782: R<4>;
	let mut v784: R<2>;
	let mut v786: R<4>;
	let mut v789: R<4>;
	let mut v778: R<4>;
	let mut v790: bool;
	let mut v792: R<4>;
	let mut v794: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: bool;
	let mut v801: R<4>;
	let mut v804: R<4>;
	let mut v806: R<2>;
	let mut v807: R<4>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: bool;
	let mut v817: R<4>;
	let mut v802: R<4>;
	let mut v821: R<4>;
	let mut v822: R<4>;
	let mut v824: R<2>;
	let mut v826: R<4>;
	let mut v829: R<4>;
	let mut v818: R<4>;
	let mut v830: bool;
	let mut v832: R<4>;
	let mut v834: R<2>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v838: bool;
	let mut v841: R<4>;
	let mut v844: R<4>;
	let mut v846: R<2>;
	let mut v847: R<4>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: bool;
	let mut v857: R<4>;
	let mut v842: R<4>;
	let mut v861: R<4>;
	let mut v862: R<4>;
	let mut v864: R<2>;
	let mut v866: R<4>;
	let mut v869: R<4>;
	let mut v858: R<4>;
	let mut v870: bool;
	let mut v872: R<4>;
	let mut v875: R<4>;
	let mut v876: R<4>;
	'b5: {
		v24 = k;
		v27 = 0u64;
		v51 = (l64(a0)[first(&v24)] as u64);
		v53 = eq64(a0, splat64(v51 as u64));
		v54 = bic_r(v24, v53);
		v55 = any(&v54);
		if v55 {
			v57 = lda_u64(a0, v24);
			v58 = lda_u64(v57, v24);
			v59 = lda_u64(a0, v24);
			v60 = add64(v59, splat64(8u64 as u64));
			v64 = add64(v60, mul64(sub64(v58, splat64(1u64 as u64)), splat64(32u64 as u64)));
			v65 = eq64(v58, splat64(0u64 as u64));
			v66 = v65;
			v67 = bic_r(v24, v66);
			v68 = lda_u32(v64, v67);
			v71 = orr_r(v65, cne_r(v68, splat(4294967295u32 as u32)));
			v72 = and_r(v24, v71);
			v73 = bic_r(v24, v72);
			v74 = any(&v73);
			if v74 {
				'b8: {
					v80 = add64(a0, splat64(168u64 as u64));
					v81 = lda_u64(v80, v73);
					v83 = lda_u32(add64(v81, splat64(0u64 as u64)), v73);
					v84 = add64(v64, splat64(16u64 as u64));
					v85 = lda_u64(v84, v73);
					v89 = ceq_r(v83, (lo::<2, 4>(shr64(v85, (32u64 as u32) % 64))));
					v90 = and_r(v73, v89);
					v91 = bic_r(v73, v89);
					v92 = any(&v90);
					if v92 {
						v96 = lda_u64(add64(a0, splat64(8u64 as u64)), v90);
						v97 = lda_u64(v80, v90);
						v99 = lda_u32(add64(v97, splat64(4u64 as u64)), v90);
						v101 = sub64(v96, cat_w(v99, R([vdupq_n_u32(0); 2])));
						v104 = v101;
						break 'b8;
					} else {
						v104 = splat64(v27 as u64);
						break 'b8;
					}
				}
				'b13: {
					v105 = any(&v91);
					if v105 {
						'b16: {
							v107 = lda_u64(v80, v91);
							v109 = lda_u32(add64(v107, splat64(0u64 as u64)), v91);
							v111 = ceq_r(v109, splat(0u32 as u32));
							v112 = bic_r(v91, v111);
							v113 = any(&v112);
							if v113 {
								'b17: {
									v124 = lda_u64(v80, v112);
									v126 = lda_u32(add64(v124, splat64(8u64 as u64)), v112);
									v127 = lda_u64(v84, v112);
									v131 = ceq_r(v126, (lo::<2, 4>(shr64(v127, (32u64 as u32) % 64))));
									v132 = and_r(v112, v131);
									v133 = bic_r(v112, v131);
									v134 = any(&v132);
									if v134 {
										v141 = lda_u64(add64(a0, splat64(16u64 as u64)), v132);
										v142 = lda_u64(v80, v132);
										v144 = lda_u32(add64(v142, splat64(12u64 as u64)), v132);
										v146 = sub64(v141, cat_w(v144, R([vdupq_n_u32(0); 2])));
										v149 = v146;
										break 'b17;
									} else {
										v149 = splat64(v27 as u64);
										break 'b17;
									}
								}
								'b22: {
									v150 = any(&v133);
									if v150 {
										'b25: {
											v152 = lda_u64(v80, v133);
											v154 = lda_u32(add64(v152, splat64(8u64 as u64)), v133);
											v156 = ceq_r(v154, splat(0u32 as u32));
											v157 = bic_r(v133, v156);
											v158 = any(&v157);
											if v158 {
												'b26: {
													v164 = lda_u64(v80, v157);
													v166 = lda_u32(add64(v164, splat64(16u64 as u64)), v157);
													v167 = lda_u64(v84, v157);
													v171 = ceq_r(v166, (lo::<2, 4>(shr64(v167, (32u64 as u32) % 64))));
													v172 = and_r(v157, v171);
													v173 = bic_r(v157, v171);
													v174 = any(&v172);
													if v174 {
														v181 = lda_u64(add64(a0, splat64(24u64 as u64)), v172);
														v182 = lda_u64(v80, v172);
														v184 = lda_u32(add64(v182, splat64(20u64 as u64)), v172);
														v186 = sub64(v181, cat_w(v184, R([vdupq_n_u32(0); 2])));
														v189 = v186;
														break 'b26;
													} else {
														v189 = splat64(v27 as u64);
														break 'b26;
													}
												}
												'b31: {
													v190 = any(&v173);
													if v190 {
														'b34: {
															v192 = lda_u64(v80, v173);
															v194 = lda_u32(add64(v192, splat64(16u64 as u64)), v173);
															v196 = ceq_r(v194, splat(0u32 as u32));
															v197 = bic_r(v173, v196);
															v198 = any(&v197);
															if v198 {
																'b35: {
																	v204 = lda_u64(v80, v197);
																	v206 = lda_u32(add64(v204, splat64(24u64 as u64)), v197);
																	v207 = lda_u64(v84, v197);
																	v211 = ceq_r(v206, (lo::<2, 4>(shr64(v207, (32u64 as u32) % 64))));
																	v212 = and_r(v197, v211);
																	v213 = bic_r(v197, v211);
																	v214 = any(&v212);
																	if v214 {
																		v221 = lda_u64(add64(a0, splat64(32u64 as u64)), v212);
																		v222 = lda_u64(v80, v212);
																		v224 = lda_u32(add64(v222, splat64(28u64 as u64)), v212);
																		v226 = sub64(v221, cat_w(v224, R([vdupq_n_u32(0); 2])));
																		v229 = v226;
																		break 'b35;
																	} else {
																		v229 = splat64(v27 as u64);
																		break 'b35;
																	}
																}
																'b40: {
																	v230 = any(&v213);
																	if v230 {
																		'b43: {
																			v232 = lda_u64(v80, v213);
																			v234 = lda_u32(add64(v232, splat64(24u64 as u64)), v213);
																			v236 = ceq_r(v234, splat(0u32 as u32));
																			v237 = bic_r(v213, v236);
																			v238 = any(&v237);
																			if v238 {
																				'b44: {
																					v244 = lda_u64(v80, v237);
																					v246 = lda_u32(add64(v244, splat64(32u64 as u64)), v237);
																					v247 = lda_u64(v84, v237);
																					v251 = ceq_r(v246, (lo::<2, 4>(shr64(v247, (32u64 as u32) % 64))));
																					v252 = and_r(v237, v251);
																					v253 = bic_r(v237, v251);
																					v254 = any(&v252);
																					if v254 {
																						v261 = lda_u64(add64(a0, splat64(40u64 as u64)), v252);
																						v262 = lda_u64(v80, v252);
																						v264 = lda_u32(add64(v262, splat64(36u64 as u64)), v252);
																						v266 = sub64(v261, cat_w(v264, R([vdupq_n_u32(0); 2])));
																						v269 = v266;
																						break 'b44;
																					} else {
																						v269 = splat64(v27 as u64);
																						break 'b44;
																					}
																				}
																				'b49: {
																					v270 = any(&v253);
																					if v270 {
																						'b52: {
																							v272 = lda_u64(v80, v253);
																							v274 = lda_u32(add64(v272, splat64(32u64 as u64)), v253);
																							v276 = ceq_r(v274, splat(0u32 as u32));
																							v277 = bic_r(v253, v276);
																							v278 = any(&v277);
																							if v278 {
																								'b53: {
																									v284 = lda_u64(v80, v277);
																									v286 = lda_u32(add64(v284, splat64(40u64 as u64)), v277);
																									v287 = lda_u64(v84, v277);
																									v291 = ceq_r(v286, (lo::<2, 4>(shr64(v287, (32u64 as u32) % 64))));
																									v292 = and_r(v277, v291);
																									v293 = bic_r(v277, v291);
																									v294 = any(&v292);
																									if v294 {
																										v301 = lda_u64(add64(a0, splat64(48u64 as u64)), v292);
																										v302 = lda_u64(v80, v292);
																										v304 = lda_u32(add64(v302, splat64(44u64 as u64)), v292);
																										v306 = sub64(v301, cat_w(v304, R([vdupq_n_u32(0); 2])));
																										v309 = v306;
																										break 'b53;
																									} else {
																										v309 = splat64(v27 as u64);
																										break 'b53;
																									}
																								}
																								'b58: {
																									v310 = any(&v293);
																									if v310 {
																										'b61: {
																											v312 = lda_u64(v80, v293);
																											v314 = lda_u32(add64(v312, splat64(40u64 as u64)), v293);
																											v316 = ceq_r(v314, splat(0u32 as u32));
																											v317 = bic_r(v293, v316);
																											v318 = any(&v317);
																											if v318 {
																												'b62: {
																													v324 = lda_u64(v80, v317);
																													v326 = lda_u32(add64(v324, splat64(48u64 as u64)), v317);
																													v327 = lda_u64(v84, v317);
																													v331 = ceq_r(v326, (lo::<2, 4>(shr64(v327, (32u64 as u32) % 64))));
																													v332 = and_r(v317, v331);
																													v333 = bic_r(v317, v331);
																													v334 = any(&v332);
																													if v334 {
																														v341 = lda_u64(add64(a0, splat64(56u64 as u64)), v332);
																														v342 = lda_u64(v80, v332);
																														v344 = lda_u32(add64(v342, splat64(52u64 as u64)), v332);
																														v346 = sub64(v341, cat_w(v344, R([vdupq_n_u32(0); 2])));
																														v349 = v346;
																														break 'b62;
																													} else {
																														v349 = splat64(v27 as u64);
																														break 'b62;
																													}
																												}
																												'b67: {
																													v350 = any(&v333);
																													if v350 {
																														'b70: {
																															v352 = lda_u64(v80, v333);
																															v354 = lda_u32(add64(v352, splat64(48u64 as u64)), v333);
																															v356 = ceq_r(v354, splat(0u32 as u32));
																															v357 = bic_r(v333, v356);
																															v358 = any(&v357);
																															if v358 {
																																'b71: {
																																	v364 = lda_u64(v80, v357);
																																	v366 = lda_u32(add64(v364, splat64(56u64 as u64)), v357);
																																	v367 = lda_u64(v84, v357);
																																	v371 = ceq_r(v366, (lo::<2, 4>(shr64(v367, (32u64 as u32) % 64))));
																																	v372 = and_r(v357, v371);
																																	v373 = bic_r(v357, v371);
																																	v374 = any(&v372);
																																	if v374 {
																																		v381 = lda_u64(add64(a0, splat64(64u64 as u64)), v372);
																																		v382 = lda_u64(v80, v372);
																																		v384 = lda_u32(add64(v382, splat64(60u64 as u64)), v372);
																																		v386 = sub64(v381, cat_w(v384, R([vdupq_n_u32(0); 2])));
																																		v389 = v386;
																																		break 'b71;
																																	} else {
																																		v389 = splat64(v27 as u64);
																																		break 'b71;
																																	}
																																}
																																'b76: {
																																	v390 = any(&v373);
																																	if v390 {
																																		'b79: {
																																			v392 = lda_u64(v80, v373);
																																			v394 = lda_u32(add64(v392, splat64(56u64 as u64)), v373);
																																			v396 = ceq_r(v394, splat(0u32 as u32));
																																			v397 = bic_r(v373, v396);
																																			v398 = any(&v397);
																																			if v398 {
																																				'b80: {
																																					v404 = lda_u64(v80, v397);
																																					v406 = lda_u32(add64(v404, splat64(64u64 as u64)), v397);
																																					v407 = lda_u64(v84, v397);
																																					v411 = ceq_r(v406, (lo::<2, 4>(shr64(v407, (32u64 as u32) % 64))));
																																					v412 = and_r(v397, v411);
																																					v413 = bic_r(v397, v411);
																																					v414 = any(&v412);
																																					if v414 {
																																						v421 = lda_u64(add64(a0, splat64(72u64 as u64)), v412);
																																						v422 = lda_u64(v80, v412);
																																						v424 = lda_u32(add64(v422, splat64(68u64 as u64)), v412);
																																						v426 = sub64(v421, cat_w(v424, R([vdupq_n_u32(0); 2])));
																																						v429 = v426;
																																						break 'b80;
																																					} else {
																																						v429 = splat64(v27 as u64);
																																						break 'b80;
																																					}
																																				}
																																				'b85: {
																																					v430 = any(&v413);
																																					if v430 {
																																						'b88: {
																																							v432 = lda_u64(v80, v413);
																																							v434 = lda_u32(add64(v432, splat64(64u64 as u64)), v413);
																																							v436 = ceq_r(v434, splat(0u32 as u32));
																																							v437 = bic_r(v413, v436);
																																							v438 = any(&v437);
																																							if v438 {
																																								'b89: {
																																									v444 = lda_u64(v80, v437);
																																									v446 = lda_u32(add64(v444, splat64(72u64 as u64)), v437);
																																									v447 = lda_u64(v84, v437);
																																									v451 = ceq_r(v446, (lo::<2, 4>(shr64(v447, (32u64 as u32) % 64))));
																																									v452 = and_r(v437, v451);
																																									v453 = bic_r(v437, v451);
																																									v454 = any(&v452);
																																									if v454 {
																																										v461 = lda_u64(add64(a0, splat64(80u64 as u64)), v452);
																																										v462 = lda_u64(v80, v452);
																																										v464 = lda_u32(add64(v462, splat64(76u64 as u64)), v452);
																																										v466 = sub64(v461, cat_w(v464, R([vdupq_n_u32(0); 2])));
																																										v469 = v466;
																																										break 'b89;
																																									} else {
																																										v469 = splat64(v27 as u64);
																																										break 'b89;
																																									}
																																								}
																																								'b94: {
																																									v470 = any(&v453);
																																									if v470 {
																																										'b97: {
																																											v472 = lda_u64(v80, v453);
																																											v474 = lda_u32(add64(v472, splat64(72u64 as u64)), v453);
																																											v476 = ceq_r(v474, splat(0u32 as u32));
																																											v477 = bic_r(v453, v476);
																																											v478 = any(&v477);
																																											if v478 {
																																												'b98: {
																																													v484 = lda_u64(v80, v477);
																																													v486 = lda_u32(add64(v484, splat64(80u64 as u64)), v477);
																																													v487 = lda_u64(v84, v477);
																																													v491 = ceq_r(v486, (lo::<2, 4>(shr64(v487, (32u64 as u32) % 64))));
																																													v492 = and_r(v477, v491);
																																													v493 = bic_r(v477, v491);
																																													v494 = any(&v492);
																																													if v494 {
																																														v501 = lda_u64(add64(a0, splat64(88u64 as u64)), v492);
																																														v502 = lda_u64(v80, v492);
																																														v504 = lda_u32(add64(v502, splat64(84u64 as u64)), v492);
																																														v506 = sub64(v501, cat_w(v504, R([vdupq_n_u32(0); 2])));
																																														v509 = v506;
																																														break 'b98;
																																													} else {
																																														v509 = splat64(v27 as u64);
																																														break 'b98;
																																													}
																																												}
																																												'b103: {
																																													v510 = any(&v493);
																																													if v510 {
																																														'b106: {
																																															v512 = lda_u64(v80, v493);
																																															v514 = lda_u32(add64(v512, splat64(80u64 as u64)), v493);
																																															v516 = ceq_r(v514, splat(0u32 as u32));
																																															v517 = bic_r(v493, v516);
																																															v518 = any(&v517);
																																															if v518 {
																																																'b107: {
																																																	v524 = lda_u64(v80, v517);
																																																	v526 = lda_u32(add64(v524, splat64(88u64 as u64)), v517);
																																																	v527 = lda_u64(v84, v517);
																																																	v531 = ceq_r(v526, (lo::<2, 4>(shr64(v527, (32u64 as u32) % 64))));
																																																	v532 = and_r(v517, v531);
																																																	v533 = bic_r(v517, v531);
																																																	v534 = any(&v532);
																																																	if v534 {
																																																		v541 = lda_u64(add64(a0, splat64(96u64 as u64)), v532);
																																																		v542 = lda_u64(v80, v532);
																																																		v544 = lda_u32(add64(v542, splat64(92u64 as u64)), v532);
																																																		v546 = sub64(v541, cat_w(v544, R([vdupq_n_u32(0); 2])));
																																																		v549 = v546;
																																																		break 'b107;
																																																	} else {
																																																		v549 = splat64(v27 as u64);
																																																		break 'b107;
																																																	}
																																																}
																																																'b112: {
																																																	v550 = any(&v533);
																																																	if v550 {
																																																		'b115: {
																																																			v552 = lda_u64(v80, v533);
																																																			v554 = lda_u32(add64(v552, splat64(88u64 as u64)), v533);
																																																			v556 = ceq_r(v554, splat(0u32 as u32));
																																																			v557 = bic_r(v533, v556);
																																																			v558 = any(&v557);
																																																			if v558 {
																																																				'b116: {
																																																					v564 = lda_u64(v80, v557);
																																																					v566 = lda_u32(add64(v564, splat64(96u64 as u64)), v557);
																																																					v567 = lda_u64(v84, v557);
																																																					v571 = ceq_r(v566, (lo::<2, 4>(shr64(v567, (32u64 as u32) % 64))));
																																																					v572 = and_r(v557, v571);
																																																					v573 = bic_r(v557, v571);
																																																					v574 = any(&v572);
																																																					if v574 {
																																																						v581 = lda_u64(add64(a0, splat64(104u64 as u64)), v572);
																																																						v582 = lda_u64(v80, v572);
																																																						v584 = lda_u32(add64(v582, splat64(100u64 as u64)), v572);
																																																						v586 = sub64(v581, cat_w(v584, R([vdupq_n_u32(0); 2])));
																																																						v589 = v586;
																																																						break 'b116;
																																																					} else {
																																																						v589 = splat64(v27 as u64);
																																																						break 'b116;
																																																					}
																																																				}
																																																				'b121: {
																																																					v590 = any(&v573);
																																																					if v590 {
																																																						'b124: {
																																																							v592 = lda_u64(v80, v573);
																																																							v594 = lda_u32(add64(v592, splat64(96u64 as u64)), v573);
																																																							v596 = ceq_r(v594, splat(0u32 as u32));
																																																							v597 = bic_r(v573, v596);
																																																							v598 = any(&v597);
																																																							if v598 {
																																																								'b125: {
																																																									v604 = lda_u64(v80, v597);
																																																									v606 = lda_u32(add64(v604, splat64(104u64 as u64)), v597);
																																																									v607 = lda_u64(v84, v597);
																																																									v611 = ceq_r(v606, (lo::<2, 4>(shr64(v607, (32u64 as u32) % 64))));
																																																									v612 = and_r(v597, v611);
																																																									v613 = bic_r(v597, v611);
																																																									v614 = any(&v612);
																																																									if v614 {
																																																										v621 = lda_u64(add64(a0, splat64(112u64 as u64)), v612);
																																																										v622 = lda_u64(v80, v612);
																																																										v624 = lda_u32(add64(v622, splat64(108u64 as u64)), v612);
																																																										v626 = sub64(v621, cat_w(v624, R([vdupq_n_u32(0); 2])));
																																																										v629 = v626;
																																																										break 'b125;
																																																									} else {
																																																										v629 = splat64(v27 as u64);
																																																										break 'b125;
																																																									}
																																																								}
																																																								'b130: {
																																																									v630 = any(&v613);
																																																									if v630 {
																																																										'b133: {
																																																											v632 = lda_u64(v80, v613);
																																																											v634 = lda_u32(add64(v632, splat64(104u64 as u64)), v613);
																																																											v636 = ceq_r(v634, splat(0u32 as u32));
																																																											v637 = bic_r(v613, v636);
																																																											v638 = any(&v637);
																																																											if v638 {
																																																												'b134: {
																																																													v644 = lda_u64(v80, v637);
																																																													v646 = lda_u32(add64(v644, splat64(112u64 as u64)), v637);
																																																													v647 = lda_u64(v84, v637);
																																																													v651 = ceq_r(v646, (lo::<2, 4>(shr64(v647, (32u64 as u32) % 64))));
																																																													v652 = and_r(v637, v651);
																																																													v653 = bic_r(v637, v651);
																																																													v654 = any(&v652);
																																																													if v654 {
																																																														v661 = lda_u64(add64(a0, splat64(120u64 as u64)), v652);
																																																														v662 = lda_u64(v80, v652);
																																																														v664 = lda_u32(add64(v662, splat64(116u64 as u64)), v652);
																																																														v666 = sub64(v661, cat_w(v664, R([vdupq_n_u32(0); 2])));
																																																														v669 = v666;
																																																														break 'b134;
																																																													} else {
																																																														v669 = splat64(v27 as u64);
																																																														break 'b134;
																																																													}
																																																												}
																																																												'b139: {
																																																													v670 = any(&v653);
																																																													if v670 {
																																																														'b142: {
																																																															v672 = lda_u64(v80, v653);
																																																															v674 = lda_u32(add64(v672, splat64(112u64 as u64)), v653);
																																																															v676 = ceq_r(v674, splat(0u32 as u32));
																																																															v677 = bic_r(v653, v676);
																																																															v678 = any(&v677);
																																																															if v678 {
																																																																'b143: {
																																																																	v684 = lda_u64(v80, v677);
																																																																	v686 = lda_u32(add64(v684, splat64(120u64 as u64)), v677);
																																																																	v687 = lda_u64(v84, v677);
																																																																	v691 = ceq_r(v686, (lo::<2, 4>(shr64(v687, (32u64 as u32) % 64))));
																																																																	v692 = and_r(v677, v691);
																																																																	v693 = bic_r(v677, v691);
																																																																	v694 = any(&v692);
																																																																	if v694 {
																																																																		v701 = lda_u64(add64(a0, splat64(128u64 as u64)), v692);
																																																																		v702 = lda_u64(v80, v692);
																																																																		v704 = lda_u32(add64(v702, splat64(124u64 as u64)), v692);
																																																																		v706 = sub64(v701, cat_w(v704, R([vdupq_n_u32(0); 2])));
																																																																		v709 = v706;
																																																																		break 'b143;
																																																																	} else {
																																																																		v709 = splat64(v27 as u64);
																																																																		break 'b143;
																																																																	}
																																																																}
																																																																'b148: {
																																																																	v710 = any(&v693);
																																																																	if v710 {
																																																																		'b151: {
																																																																			v712 = lda_u64(v80, v693);
																																																																			v714 = lda_u32(add64(v712, splat64(120u64 as u64)), v693);
																																																																			v716 = ceq_r(v714, splat(0u32 as u32));
																																																																			v717 = bic_r(v693, v716);
																																																																			v718 = any(&v717);
																																																																			if v718 {
																																																																				'b152: {
																																																																					v724 = lda_u64(v80, v717);
																																																																					v726 = lda_u32(add64(v724, splat64(128u64 as u64)), v717);
																																																																					v727 = lda_u64(v84, v717);
																																																																					v731 = ceq_r(v726, (lo::<2, 4>(shr64(v727, (32u64 as u32) % 64))));
																																																																					v732 = and_r(v717, v731);
																																																																					v733 = bic_r(v717, v731);
																																																																					v734 = any(&v732);
																																																																					if v734 {
																																																																						v741 = lda_u64(add64(a0, splat64(136u64 as u64)), v732);
																																																																						v742 = lda_u64(v80, v732);
																																																																						v744 = lda_u32(add64(v742, splat64(132u64 as u64)), v732);
																																																																						v746 = sub64(v741, cat_w(v744, R([vdupq_n_u32(0); 2])));
																																																																						v749 = v746;
																																																																						break 'b152;
																																																																					} else {
																																																																						v749 = splat64(v27 as u64);
																																																																						break 'b152;
																																																																					}
																																																																				}
																																																																				'b157: {
																																																																					v750 = any(&v733);
																																																																					if v750 {
																																																																						'b160: {
																																																																							v752 = lda_u64(v80, v733);
																																																																							v754 = lda_u32(add64(v752, splat64(128u64 as u64)), v733);
																																																																							v756 = ceq_r(v754, splat(0u32 as u32));
																																																																							v757 = bic_r(v733, v756);
																																																																							v758 = any(&v757);
																																																																							if v758 {
																																																																								'b161: {
																																																																									v764 = lda_u64(v80, v757);
																																																																									v766 = lda_u32(add64(v764, splat64(136u64 as u64)), v757);
																																																																									v767 = lda_u64(v84, v757);
																																																																									v771 = ceq_r(v766, (lo::<2, 4>(shr64(v767, (32u64 as u32) % 64))));
																																																																									v772 = and_r(v757, v771);
																																																																									v773 = bic_r(v757, v771);
																																																																									v774 = any(&v772);
																																																																									if v774 {
																																																																										v781 = lda_u64(add64(a0, splat64(144u64 as u64)), v772);
																																																																										v782 = lda_u64(v80, v772);
																																																																										v784 = lda_u32(add64(v782, splat64(140u64 as u64)), v772);
																																																																										v786 = sub64(v781, cat_w(v784, R([vdupq_n_u32(0); 2])));
																																																																										v789 = v786;
																																																																										break 'b161;
																																																																									} else {
																																																																										v789 = splat64(v27 as u64);
																																																																										break 'b161;
																																																																									}
																																																																								}
																																																																								'b166: {
																																																																									v790 = any(&v773);
																																																																									if v790 {
																																																																										'b169: {
																																																																											v792 = lda_u64(v80, v773);
																																																																											v794 = lda_u32(add64(v792, splat64(136u64 as u64)), v773);
																																																																											v796 = ceq_r(v794, splat(0u32 as u32));
																																																																											v797 = bic_r(v773, v796);
																																																																											v798 = any(&v797);
																																																																											if v798 {
																																																																												'b170: {
																																																																													v804 = lda_u64(v80, v797);
																																																																													v806 = lda_u32(add64(v804, splat64(144u64 as u64)), v797);
																																																																													v807 = lda_u64(v84, v797);
																																																																													v811 = ceq_r(v806, (lo::<2, 4>(shr64(v807, (32u64 as u32) % 64))));
																																																																													v812 = and_r(v797, v811);
																																																																													v813 = bic_r(v797, v811);
																																																																													v814 = any(&v812);
																																																																													if v814 {
																																																																														v821 = lda_u64(add64(a0, splat64(152u64 as u64)), v812);
																																																																														v822 = lda_u64(v80, v812);
																																																																														v824 = lda_u32(add64(v822, splat64(148u64 as u64)), v812);
																																																																														v826 = sub64(v821, cat_w(v824, R([vdupq_n_u32(0); 2])));
																																																																														v829 = v826;
																																																																														break 'b170;
																																																																													} else {
																																																																														v829 = splat64(v27 as u64);
																																																																														break 'b170;
																																																																													}
																																																																												}
																																																																												'b175: {
																																																																													v830 = any(&v813);
																																																																													if v830 {
																																																																														'b178: {
																																																																															v832 = lda_u64(v80, v813);
																																																																															v834 = lda_u32(add64(v832, splat64(144u64 as u64)), v813);
																																																																															v836 = ceq_r(v834, splat(0u32 as u32));
																																																																															v837 = bic_r(v813, v836);
																																																																															v838 = any(&v837);
																																																																															if v838 {
																																																																																'b179: {
																																																																																	v844 = lda_u64(v80, v837);
																																																																																	v846 = lda_u32(add64(v844, splat64(152u64 as u64)), v837);
																																																																																	v847 = lda_u64(v84, v837);
																																																																																	v851 = ceq_r(v846, (lo::<2, 4>(shr64(v847, (32u64 as u32) % 64))));
																																																																																	v852 = and_r(v837, v851);
																																																																																	v853 = bic_r(v837, v851);
																																																																																	v854 = any(&v852);
																																																																																	if v854 {
																																																																																		v861 = lda_u64(add64(a0, splat64(160u64 as u64)), v852);
																																																																																		v862 = lda_u64(v80, v852);
																																																																																		v864 = lda_u32(add64(v862, splat64(156u64 as u64)), v852);
																																																																																		v866 = sub64(v861, cat_w(v864, R([vdupq_n_u32(0); 2])));
																																																																																		v869 = v866;
																																																																																		break 'b179;
																																																																																	} else {
																																																																																		v869 = splat64(v27 as u64);
																																																																																		break 'b179;
																																																																																	}
																																																																																}
																																																																																'b182: {
																																																																																	v870 = any(&v853);
																																																																																	if v870 {
																																																																																		v872 = bsl_w(v853, splat64(0u64 as u64), v869);
																																																																																		v875 = v872;
																																																																																		break 'b182;
																																																																																	} else {
																																																																																		v875 = v869;
																																																																																		break 'b182;
																																																																																	}
																																																																																}
																																																																																v876 = bsl_w(v837, v875, splat64(0u64 as u64));
																																																																																v857 = v876;
																																																																																break 'b178;
																																																																															} else {
																																																																																v857 = splat64(0u64 as u64);
																																																																																break 'b178;
																																																																															}
																																																																														}
																																																																														v858 = bsl_w(v813, v857, v829);
																																																																														v841 = v858;
																																																																														break 'b175;
																																																																													} else {
																																																																														v841 = v829;
																																																																														break 'b175;
																																																																													}
																																																																												}
																																																																												v842 = bsl_w(v797, v841, splat64(0u64 as u64));
																																																																												v817 = v842;
																																																																												break 'b169;
																																																																											} else {
																																																																												v817 = splat64(0u64 as u64);
																																																																												break 'b169;
																																																																											}
																																																																										}
																																																																										v818 = bsl_w(v773, v817, v789);
																																																																										v801 = v818;
																																																																										break 'b166;
																																																																									} else {
																																																																										v801 = v789;
																																																																										break 'b166;
																																																																									}
																																																																								}
																																																																								v802 = bsl_w(v757, v801, splat64(0u64 as u64));
																																																																								v777 = v802;
																																																																								break 'b160;
																																																																							} else {
																																																																								v777 = splat64(0u64 as u64);
																																																																								break 'b160;
																																																																							}
																																																																						}
																																																																						v778 = bsl_w(v733, v777, v749);
																																																																						v761 = v778;
																																																																						break 'b157;
																																																																					} else {
																																																																						v761 = v749;
																																																																						break 'b157;
																																																																					}
																																																																				}
																																																																				v762 = bsl_w(v717, v761, splat64(0u64 as u64));
																																																																				v737 = v762;
																																																																				break 'b151;
																																																																			} else {
																																																																				v737 = splat64(0u64 as u64);
																																																																				break 'b151;
																																																																			}
																																																																		}
																																																																		v738 = bsl_w(v693, v737, v709);
																																																																		v721 = v738;
																																																																		break 'b148;
																																																																	} else {
																																																																		v721 = v709;
																																																																		break 'b148;
																																																																	}
																																																																}
																																																																v722 = bsl_w(v677, v721, splat64(0u64 as u64));
																																																																v697 = v722;
																																																																break 'b142;
																																																															} else {
																																																																v697 = splat64(0u64 as u64);
																																																																break 'b142;
																																																															}
																																																														}
																																																														v698 = bsl_w(v653, v697, v669);
																																																														v681 = v698;
																																																														break 'b139;
																																																													} else {
																																																														v681 = v669;
																																																														break 'b139;
																																																													}
																																																												}
																																																												v682 = bsl_w(v637, v681, splat64(0u64 as u64));
																																																												v657 = v682;
																																																												break 'b133;
																																																											} else {
																																																												v657 = splat64(0u64 as u64);
																																																												break 'b133;
																																																											}
																																																										}
																																																										v658 = bsl_w(v613, v657, v629);
																																																										v641 = v658;
																																																										break 'b130;
																																																									} else {
																																																										v641 = v629;
																																																										break 'b130;
																																																									}
																																																								}
																																																								v642 = bsl_w(v597, v641, splat64(0u64 as u64));
																																																								v617 = v642;
																																																								break 'b124;
																																																							} else {
																																																								v617 = splat64(0u64 as u64);
																																																								break 'b124;
																																																							}
																																																						}
																																																						v618 = bsl_w(v573, v617, v589);
																																																						v601 = v618;
																																																						break 'b121;
																																																					} else {
																																																						v601 = v589;
																																																						break 'b121;
																																																					}
																																																				}
																																																				v602 = bsl_w(v557, v601, splat64(0u64 as u64));
																																																				v577 = v602;
																																																				break 'b115;
																																																			} else {
																																																				v577 = splat64(0u64 as u64);
																																																				break 'b115;
																																																			}
																																																		}
																																																		v578 = bsl_w(v533, v577, v549);
																																																		v561 = v578;
																																																		break 'b112;
																																																	} else {
																																																		v561 = v549;
																																																		break 'b112;
																																																	}
																																																}
																																																v562 = bsl_w(v517, v561, splat64(0u64 as u64));
																																																v537 = v562;
																																																break 'b106;
																																															} else {
																																																v537 = splat64(0u64 as u64);
																																																break 'b106;
																																															}
																																														}
																																														v538 = bsl_w(v493, v537, v509);
																																														v521 = v538;
																																														break 'b103;
																																													} else {
																																														v521 = v509;
																																														break 'b103;
																																													}
																																												}
																																												v522 = bsl_w(v477, v521, splat64(0u64 as u64));
																																												v497 = v522;
																																												break 'b97;
																																											} else {
																																												v497 = splat64(0u64 as u64);
																																												break 'b97;
																																											}
																																										}
																																										v498 = bsl_w(v453, v497, v469);
																																										v481 = v498;
																																										break 'b94;
																																									} else {
																																										v481 = v469;
																																										break 'b94;
																																									}
																																								}
																																								v482 = bsl_w(v437, v481, splat64(0u64 as u64));
																																								v457 = v482;
																																								break 'b88;
																																							} else {
																																								v457 = splat64(0u64 as u64);
																																								break 'b88;
																																							}
																																						}
																																						v458 = bsl_w(v413, v457, v429);
																																						v441 = v458;
																																						break 'b85;
																																					} else {
																																						v441 = v429;
																																						break 'b85;
																																					}
																																				}
																																				v442 = bsl_w(v397, v441, splat64(0u64 as u64));
																																				v417 = v442;
																																				break 'b79;
																																			} else {
																																				v417 = splat64(0u64 as u64);
																																				break 'b79;
																																			}
																																		}
																																		v418 = bsl_w(v373, v417, v389);
																																		v401 = v418;
																																		break 'b76;
																																	} else {
																																		v401 = v389;
																																		break 'b76;
																																	}
																																}
																																v402 = bsl_w(v357, v401, splat64(0u64 as u64));
																																v377 = v402;
																																break 'b70;
																															} else {
																																v377 = splat64(0u64 as u64);
																																break 'b70;
																															}
																														}
																														v378 = bsl_w(v333, v377, v349);
																														v361 = v378;
																														break 'b67;
																													} else {
																														v361 = v349;
																														break 'b67;
																													}
																												}
																												v362 = bsl_w(v317, v361, splat64(0u64 as u64));
																												v337 = v362;
																												break 'b61;
																											} else {
																												v337 = splat64(0u64 as u64);
																												break 'b61;
																											}
																										}
																										v338 = bsl_w(v293, v337, v309);
																										v321 = v338;
																										break 'b58;
																									} else {
																										v321 = v309;
																										break 'b58;
																									}
																								}
																								v322 = bsl_w(v277, v321, splat64(0u64 as u64));
																								v297 = v322;
																								break 'b52;
																							} else {
																								v297 = splat64(0u64 as u64);
																								break 'b52;
																							}
																						}
																						v298 = bsl_w(v253, v297, v269);
																						v281 = v298;
																						break 'b49;
																					} else {
																						v281 = v269;
																						break 'b49;
																					}
																				}
																				v282 = bsl_w(v237, v281, splat64(0u64 as u64));
																				v257 = v282;
																				break 'b43;
																			} else {
																				v257 = splat64(0u64 as u64);
																				break 'b43;
																			}
																		}
																		v258 = bsl_w(v213, v257, v229);
																		v241 = v258;
																		break 'b40;
																	} else {
																		v241 = v229;
																		break 'b40;
																	}
																}
																v242 = bsl_w(v197, v241, splat64(0u64 as u64));
																v217 = v242;
																break 'b34;
															} else {
																v217 = splat64(0u64 as u64);
																break 'b34;
															}
														}
														v218 = bsl_w(v173, v217, v189);
														v201 = v218;
														break 'b31;
													} else {
														v201 = v189;
														break 'b31;
													}
												}
												v202 = bsl_w(v157, v201, splat64(0u64 as u64));
												v177 = v202;
												break 'b25;
											} else {
												v177 = splat64(0u64 as u64);
												break 'b25;
											}
										}
										v178 = bsl_w(v133, v177, v149);
										v161 = v178;
										break 'b22;
									} else {
										v161 = v149;
										break 'b22;
									}
								}
								v162 = bsl_w(v112, v161, splat64(0u64 as u64));
								v137 = v162;
								break 'b16;
							} else {
								v137 = splat64(0u64 as u64);
								break 'b16;
							}
						}
						v138 = bsl_w(v91, v137, v104);
						v116 = v138;
						break 'b13;
					} else {
						v116 = v104;
						break 'b13;
					}
				}
				v117 = lda_u64(v84, v73);
				v122 = bsl_w(v73, add64(add64(v116, cat_w((lo::<2, 4>(v117)), R([vdupq_n_u32(0); 2]))), splat64(320u64 as u64)), splat64(0u64 as u64));
				v78 = v122;
				break 'b5;
			} else {
				v78 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v76 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v51);
			v78 = splat64(v76 as u64);
			break 'b5;
		}
	}
	return v78;
}

