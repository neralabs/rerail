//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `probe_none`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96ffa2f04516754e(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	v3 = k;
	v9 = fla(cx.fp as u64 + 5888, 352);
	cpy(at((cx.fp as u64 + 5888), iota(0), 352), [(a0 as u64); 16], &v3, 176);
	v11 = fla(cx.fp as u64 + 6192, 352);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v13 = fla(cx.fp as u64 + 6196, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 6200, 352);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 6188, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 6204, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 6208, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 6212, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 6216, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6216)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 6220, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6220)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 6224, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6224)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v31 = fla(cx.fp as u64 + 6232, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6232)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v33 = fla(cx.fp as u64 + 6064, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6064)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 6184, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 6152, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 6160, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v41 = fla(cx.fp as u64 + 6168, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v43 = fla(cx.fp as u64 + 6176, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v45 = fla(cx.fp as u64 + 17408, 352);
	cpy(at((cx.fp as u64 + 17408), iota(0), 352), at((cx.fp as u64 + 5888), iota(0), 352), &v3, 352);
	return ;
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i974d3c2388322481(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v10: bool;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v20: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	v0 = k;
	v4 = 0u32;
	v10 = false;
	(v12, v13, v14, v15, v16, v17) = (v0, splat(0u32 as u32), splat(v4 as u32), splat(v4 as u32), splat(if v10 { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v18 = any(&v12);
			if v18 {
				v22 = add_r(a1, splat(8u32 as u32));
				v25 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v12, v22), 1);
				v26 = bsl_r(v12, v25, v14);
				v28 = clt_r(v13, v26);
				v29 = and_r(v12, v28);
				v30 = any(&v29);
				if v30 {
					v37 = bsl_r(v29, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v13)))), v15);
					v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v37), 1);
					v41 = ceq_r(v40, splat(2u32 as u32));
					v43 = orr_r(v41, ceq_r(v40, splat(4u32 as u32)));
					v46 = bsl_r(v29, orr_r(v43, ceq_r(v40, splat(5u32 as u32))), v16);
					v47 = v46;
					v48 = and_r(v29, v47);
					v51 = bsl_r(v48, orr_r(v17, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v13.0[r], vdupq_n_u32(31))))))), v17);
					if v30 {
						v55 = bsl_r(v29, add_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14, v15, v16, v17) = (v29, v55, v26, v37, v46, v51);
						continue 'l1;
					} else {
						v20 = v51;
						break 'b6;
					}
				} else {
					v20 = v17;
					break 'b6;
				}
			} else {
				v20 = v17;
				break 'b6;
			}
		}
		return v20;
	}
}

/// `merge_xpasses_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i974dda81cd495e6f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	'b3: {
		v6 = k;
		v15 = fla(cx.fp as u64 + 7424, 208);
		v16 = fla(cx.fp as u64 + 14080, 208);
		i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, a1, a2, false);
		v18 = fla(cx.fp as u64 + 59392, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 59392), iota(0), 208), &v6, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v6, 208);
		v21 = fla(cx.fp as u64 + 20736, 64);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, splat(v23 as u32));
		v25 = fla(cx.fp as u64 + 7628, 208);
		v26 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v27 = fla(cx.fp as u64 + 22784, 64);
		v28 = (l64(v24)[first(&v6)] as u64);
		v30 = eq64(v24, splat64(v28 as u64));
		v31 = bic_r(v6, v30);
		v32 = any(&v31);
		if v32 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v24, v26);
			v35 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v6, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v28, v26);
			v39 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v6, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v6, 64);
		v43 = (((v22 as u64)) as *const u32).read_unaligned();
		v44 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, splat(v43 as u32));
		v45 = fla(cx.fp as u64 + 39936, 64);
		cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v6, 64);
		v47 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
		v49 = lda_u32(add64(v47, splat64(8u64 as u64)), v6);
		v51 = cne_r(v49, splat(0u32 as u32));
		v52 = and_r(v6, v51);
		v53 = bic_r(v6, v52);
		v54 = any(&v53);
		if v54 {
			'b9: {
				v56 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
				cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v53, 64);
				v58 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
				v60 = lda_u32(add64(v58, splat64(0u64 as u64)), v53);
				v61 = add64(v56, splat64(24u64 as u64));
				v62 = lda_u32(v61, v53);
				v64 = cge_r(v62, v60);
				v65 = and_r(v53, v64);
				v66 = bic_r(v53, v65);
				v67 = any(&v66);
				if v67 {
					v72 = mul_r(splat(16u32 as u32), v62);
					sta_u32(v61, v66, v72);
					v74 = add64(v56, splat64(28u64 as u64));
					v75 = lda_u32(v74, v66);
					sta_u32(v74, v66, eor_r(v75, splat(1u32 as u32)));
					v79 = bsl_r(v66, clt_r(v72, v60), splat(if false { u32::MAX } else { 0 }));
					v82 = v79;
					break 'b9;
				} else {
					v82 = splat(if false { u32::MAX } else { 0 });
					break 'b9;
				}
			}
			'b12: {
				v83 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
				v84 = fla(cx.fp as u64 + 25600, 216);
				v85 = (l64(v15)[first(&v53)] as u64);
				v87 = eq64(v15, splat64(v85 as u64));
				v88 = bic_r(v53, v87);
				v89 = any(&v88);
				if v89 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v53, v15);
					v92 = fla(cx.fp as u64 + 55296, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v53, 216);
					break 'b12;
				} else {
					ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v53, v85);
					v96 = fla(cx.fp as u64 + 55296, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v53, 216);
					break 'b12;
				}
			}
			'b15: {
				v99 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
				v100 = fla(cx.fp as u64 + 32512, 216);
				if v89 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v53, v15);
					v103 = fla(cx.fp as u64 + 55296, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v53, 216);
					break 'b15;
				} else {
					ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v53, v85);
					v107 = fla(cx.fp as u64 + 55296, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v53, 216);
					break 'b15;
				}
			}
			'b18: {
				v111 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v112 = add_r(v99, v111);
				cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v53, 64);
				v114 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
				v116 = lda_u32(add64(v114, splat64(4u64 as u64)), v53);
				v117 = mul_r(v112, v116);
				v118 = add64(v83, splat64(32u64 as u64));
				v119 = lda_u32(v118, v53);
				v121 = cge_r(v119, v117);
				v122 = and_r(v53, v121);
				v123 = bic_r(v53, v122);
				v124 = any(&v123);
				if v124 {
					v126 = mul_r(splat(16u32 as u32), v119);
					sta_u32(v118, v123, v126);
					v128 = add64(v83, splat64(36u64 as u64));
					v129 = lda_u32(v128, v123);
					sta_u32(v128, v123, eor_r(v129, splat(1u32 as u32)));
					v133 = bsl_r(v123, clt_r(v126, v117), splat(if false { u32::MAX } else { 0 }));
					v136 = v133;
					break 'b18;
				} else {
					v136 = splat(if false { u32::MAX } else { 0 });
					break 'b18;
				}
			}
			v138 = bsl_r(v53, orr_r(v82, v136), splat(if false { u32::MAX } else { 0 }));
			v70 = v138;
			break 'b8;
		} else {
			v70 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v70;
}

/// `clif_f17_size`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i979175603b141912(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: R<1>;
	'b3: {
		v1 = k;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a1)[first(&v1)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v1)] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = ief709f31211f362a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
			v26 = lo::<1, 2>(shr64(v24, (32u64 as u32) % 64));
			v28 = i3271b6397848cf55(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v26, (lo::<1, 2>(v24)), 0u32, 1u32, a3);
			v30 = clt_r(v28, splat(1u32 as u32));
			v31 = bic_r(v1, v30);
			v32 = bsl_r(v31, v28, splat(1u32 as u32));
			v36 = v32;
			break 'b3;
		} else {
			v34 = i1f994e6a2edb3740(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, v12, v17, a3);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97b671bb7ad4c279(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	v1 = k;
	v10 = icb311cbd66d6183c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
	v12 = lo::<1, 2>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<1, 2>(v10);
	v14 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, splat(0u32 as u32), 4u32);
	v15 = lo::<1, 2>(v14);
	(v17, v18, v19) = (v1, splat(1u32 as u32), v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(v18, v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i3271b6397848cf55(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), v12, v18, 1u32, 2u32, add_r(sub_r(a3, v13), v18));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v38 = bsl_r(v26, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19) = (v26, v38, v34);
						continue 'l1;
					} else {
						v22 = v34;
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

/// `px_insert`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9806f06f1950e29d(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: R<1>) {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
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
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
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
	let mut v124: R<1>;
	v0 = k;
	v7 = 0u32;
	v16 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
	v19 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v16), 1);
	(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33) = (v0, splat(0u32 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32));
	'l1: loop {
		v34 = any(&v21);
		if v34 {
			v37 = clt_r(v22, v19);
			v38 = and_r(v21, v37);
			v39 = any(&v38);
			if v39 {
				'b8: {
					v42 = bsl_r(v38, v16, v23);
					v43 = add_r(v42, splat(4u32 as u32));
					v44 = mul_r(splat(5u32 as u32), v22);
					v47 = add_r(v43, mul_r(splat(4u32 as u32), add_r(v44, splat(0u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v24);
					v53 = cne_r(v51, a2);
					v54 = and_r(v38, v53);
					v55 = bic_r(v38, v54);
					v56 = any(&v55);
					if v56 {
						v59 = bsl_r(v55, v16, v25);
						v60 = add_r(v59, splat(4u32 as u32));
						v63 = add_r(v60, mul_r(splat(4u32 as u32), add_r(v44, splat(1u32 as u32))));
						v66 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v63), 1);
						v67 = bsl_r(v55, v66, v26);
						v68 = bsl_r(v55, v16, v27);
						v69 = add_r(v68, splat(4u32 as u32));
						v72 = add_r(v69, mul_r(splat(4u32 as u32), add_r(v44, splat(2u32 as u32))));
						v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v72), 1);
						v76 = bsl_r(v55, v75, v28);
						v77 = bsl_r(v55, v16, v29);
						v78 = add_r(v77, splat(4u32 as u32));
						v81 = add_r(v78, mul_r(splat(4u32 as u32), add_r(v44, splat(3u32 as u32))));
						v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v81), 1);
						v85 = bsl_r(v55, v84, v30);
						v86 = i8e364a0a524962eb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v55, splat64(a3 as u64), a4, a2, v67);
						v91 = add_r(v85, mul_r(splat(4u32 as u32), and_r(and_r(v86, sub_r(v76, splat(1u32 as u32))), splat(536870911u32 as u32))));
						v93 = add64(splat64(a0 as u64), cat_w(v91, R([vdupq_n_u32(0); 1])));
						v95 = { let a = at(0u64.wrapping_add((a0 as u64)), v91, 1); let xs = words1(add_r(a4, splat(1u32 as u32))); let ys = [0; 16]; let b = bits(&v55); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						v96 = bsl_r(v55, v95, v31);
						v97 = bsl_r(v55, v16, v32);
						v98 = add_r(v97, splat(4u32 as u32));
						v101 = add_r(v98, mul_r(splat(4u32 as u32), add_r(v44, splat(4u32 as u32))));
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
					v124 = bsl_r(v38, add_r(v22, splat(1u32 as u32)), v22);
					(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33) = (v38, v124, v42, v51, v113, v114, v115, v116, v117, v118, v119, v120, v121);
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

/// `seq_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i980db000d105f057(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	'b3: {
		v2 = k;
		v9 = 0u32;
		v21 = fla(cx.fp as u64 + 4096, 32);
		v22 = add64(a0, splat64(68u64 as u64));
		v23 = lda_u32(v22, v2);
		v25 = clt_r(a1, v23);
		v26 = bic_r(v2, v25);
		v27 = lda_u32(v22, v26);
		v28 = add64(a0, splat64(80u64 as u64));
		v29 = lda_u32(v28, v26);
		v32 = clt_r(a1, add_r(v27, v29));
		v33 = bic_r(v26, v32);
		{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v26, bsl_r(v33, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v37 = fla(cx.fp as u64 + 4100, 32);
		{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64 + 4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v39 = fla(cx.fp as u64 + 4104, 32);
		{ let i = words1(iota(0)); stj_u32(v2, a2, |j| (((cx.fp as u64 + 4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v41 = fla(cx.fp as u64 + 4108, 32);
		v42 = lda_u32(v22, v2);
		v44 = clt_r(a1, v42);
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			v48 = lda_u32(v22, v45);
			v49 = lda_u32(v28, v45);
			v52 = clt_r(a1, add_r(v48, v49));
			v53 = and_r(v45, v52);
			v54 = bic_r(v45, v52);
			v55 = lda_u32(v22, v53);
			v56 = sub_r(a1, v55);
			v57 = lda_u32(v22, v54);
			v58 = sub_r(a1, v57);
			v59 = lda_u32(v28, v54);
			v62 = bsl_r(v45, bsl_r(v54, sub_r(v58, v59), v56), splat(0u32 as u32));
			v65 = v62;
			break 'b3;
		} else {
			v65 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words1(iota(0)); stj_u32(v2, v65, |j| (((cx.fp as u64 + 4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v67 = fla(cx.fp as u64 + 4112, 32);
		v68 = add64(a0, splat64(72u64 as u64));
		v69 = lda_u32(v68, v2);
		v71 = ceq_r(v69, splat(2u32 as u32));
		v72 = bic_r(v2, v71);
		{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v72, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64 + 4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v76 = fla(cx.fp as u64 + 4116, 32);
		v77 = lda_u32(v68, v2);
		v79 = ceq_r(v77, splat(2u32 as u32));
		v80 = and_r(v2, v79);
		v81 = bic_r(v2, v79);
		v82 = any(&v80);
		if v82 {
			v85 = lda_u32(add64(a0, splat64(64u64 as u64)), v80);
			v86 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
			v87 = sub_r(v85, v86);
			v89 = clt_r(splat(4096u32 as u32), v87);
			v90 = bic_r(v80, v89);
			v91 = bsl_r(v90, v87, splat(4096u32 as u32));
			v94 = v91;
			break 'b6;
		} else {
			v94 = splat(v9 as u32);
			break 'b6;
		}
	}
	v96 = lda_u32(add64(a0, splat64(64u64 as u64)), v81);
	{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v81, v96, v94), |j| (((cx.fp as u64 + 4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v99 = fla(cx.fp as u64 + 4120, 32);
	v100 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
	v101 = R(core::array::from_fn(|r| vshlq_u32(v100.0[r], vdupq_n_s32(-7))));
	v103 = lda_u32(add64(a0, splat64(36u64 as u64)), v2);
	v105 = lda_u32(add64(a0, splat64(88u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, add_r(v103, mul_r(add_r(mul_r(add_r(mul_r(a1, v105), v101), splat(6u32 as u32)), a2), splat(64u32 as u32))), |j| (((cx.fp as u64 + 4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v113 = fla(cx.fp as u64 + 4124, 32);
	{ let i = words1(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64 + 4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v115 = fla(cx.fp as u64 + 5120, 32);
	cpy(at((cx.fp as u64 + 5120), iota(0), 32), at((cx.fp as u64 + 4096), iota(0), 32), &v2, 32);
	return ;
}

/// `chains_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9824f2959046a2ae(cx: Cx) {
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
	ia686a1dd9494059f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i985c5da37faf2a20(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v16 = (l64(a0)[first(&v0)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a0, splat64(184u64 as u64));
				v23 = lda_u64(v22, v0);
				v24 = mul_r(splat(8u32 as u32), a1);
				v30 = lda_u32(add64(v23, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
				v32 = cne_r(v30, splat(4294967295u32 as u32));
				v33 = and_r(v0, v32);
				v34 = any(&v33);
				if v34 {
					v40 = lda_u64(v22, v33);
					v46 = lda_u32(add64(v40, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v33);
					(v49, v50) = (v33, v46);
					break 'b6;
				} else {
					(v49, v50) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v51 = bic_r(v0, v49);
			v52 = any(&v51);
			if v52 {
				'b11: {
					v54 = add64(a0, splat64(208u64 as u64));
					v55 = fla(cx.fp as u64 + 9728, 48);
					cpy(at((cx.fp as u64 + 9728), iota(0), 48), l64(v54), &v51, 48);
					v57 = fla(cx.fp as u64 + 9760, 48);
					v58 = ld_u32(((cx.fp as u64 + 9760)) as *const u8, iota(0), 48);
					v59 = cle_r(v58, splat(1u32 as u32));
					v60 = v59;
					v61 = bic_r(v51, v60);
					v62 = fla(cx.fp as u64 + 9764, 48);
					v63 = ld_u32(((cx.fp as u64 + 9764)) as *const u8, iota(0), 48);
					v67 = ceq_r(orr_r(v59, ceq_r(v63, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v68 = and_r(v51, v67);
					v69 = any(&v68);
					if v69 {
						v72 = lda_u64(v22, v68);
						v78 = lda_u32(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v68);
						v79 = bsl_r(v68, v78, v50);
						v80 = orr_r(v49, v68);
						(v83, v84) = (v80, v79);
						break 'b11;
					} else {
						(v83, v84) = (v49, v50);
						break 'b11;
					}
				}
				v85 = bic_r(v51, v83);
				v86 = any(&v85);
				if v86 {
					v88 = lda_u64(v22, v85);
					v89 = i8af909a1615c495b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v85, v88, a1, a2, a3);
					v90 = bsl_r(v85, v89, v84);
					v38 = v90;
					break 'b5;
				} else {
					v38 = v84;
					break 'b5;
				}
			} else {
				v38 = v50;
				break 'b5;
			}
		} else {
			v36 = i15ee4eb8baefc9e6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v16, a1, a2, a3);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9873c623b742452b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v62: R<2>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v83: R<1>;
	'b5: {
		v3 = k;
		v11 = 0u32;
		v15 = (l64(a4)[first(&v3)] as u64);
		v17 = eq64(a4, splat64(v15 as u64));
		v18 = bic_r(v3, v17);
		v19 = any(&v18);
		if v19 {
			v22 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
			v23 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
			v24 = cne_r(v23, a2);
			v25 = v24;
			v26 = bic_r(v3, v25);
			v27 = add_r(a1, splat(4u32 as u32));
			v30 = ld_u32(base_on(&v26, 0u64.wrapping_add((a0 as u64))), ix_on(v26, v27), 1);
			v33 = orr_r(v24, cne_r(v30, splat(a3 as u32)));
			v34 = and_r(v3, v33);
			v35 = bic_r(v3, v34);
			v36 = any(&v35);
			if v36 {
				(v44, v45, v46, v47, v48) = (v35, splat(0u32 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v34);
				'l6: loop {
					'b11: {
						v49 = any(&v44);
						if v49 {
							v57 = clt_r(v45, splat(a3 as u32));
							v58 = and_r(v44, v57);
							v59 = any(&v58);
							if v59 {
								v62 = add64(v22, splat64(8u64 as u64));
								v66 = lda_u16(add64(v62, cat_w(mul_r(splat(2u32 as u32), v45), R([vdupq_n_u32(0); 1]))), v58);
								v68 = bsl_r(v58, v66, v46);
								v72 = lda_u32(add64(a4, mul64(cat_w(v45, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v58);
								v74 = cne_r(v68, v72);
								v75 = and_r(v58, v74);
								v76 = bsl_r(v75, splat(if false { u32::MAX } else { 0 }), v47);
								v77 = orr_r(v48, v75);
								v78 = bic_r(v58, v77);
								v79 = any(&v78);
								if v79 {
									v83 = bsl_r(v78, add_r(v45, splat(1u32 as u32)), v45);
									(v44, v45, v46, v47, v48) = (v78, v83, v68, v76, v77);
									continue 'l6;
								} else {
									(v51, v52) = (v77, v76);
									break 'b11;
								}
							} else {
								(v51, v52) = (v48, v47);
								break 'b11;
							}
						} else {
							(v51, v52) = (v48, v47);
							break 'b11;
						}
					}
					v53 = bic_r(v35, v51);
					v54 = bsl_r(v53, splat(if true { u32::MAX } else { 0 }), v52);
					v40 = v54;
					break 'b5;
				}
			} else {
				v40 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v38 = i248f9523d9d4ffae(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, a0, a1, a2, a3, v15);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `consolidate_sort_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98752d8960e82817(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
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
					i6daeba1c0a4be76b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, true);
					v29 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
					break 'b6;
				} else {
					i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v9, a1, a2, true);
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
				v40 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v39 as u32));
				v41 = fla(cx.fp as u64 + 7628, 208);
				v42 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v43 = fla(cx.fp as u64 + 22784, 64);
				v44 = (l64(v40)[first(&v1)] as u64);
				v46 = eq64(v40, splat64(v44 as u64));
				v47 = bic_r(v1, v46);
				v48 = any(&v47);
				if v48 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v40, v42);
					v51 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v44, v42);
					v55 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v1, 64);
			v59 = (((v38 as u64)) as *const u32).read_unaligned();
			v60 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v59 as u32));
			v61 = i2fa6dcc9a8281d10(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v20, v37, a5);
			v26 = v61;
			break 'b5;
		} else {
			v24 = i57676cb8d4e7cac4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, v13, a4, a5);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `phase_freeze`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i988983d593ca08d3(cx: Cx, k: R<1>, a0: R<2>, a1: u64) {
	let mut v4: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v40: u64;
	let mut v44: u64;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v55: R<1>;
	let mut v58: u64;
	let mut v62: u64;
	v4 = k;
	v10 = (l64(a0)[first(&v4)] as u64);
	v12 = eq64(a0, splat64(v10 as u64));
	v13 = bic_r(v4, v12);
	v14 = any(&v13);
	if v14 {
		'b5: {
			v16 = a1.wrapping_add(336u64);
			v17 = (((v16 as u64)) as *const u64).read_unaligned();
			v18 = (v17 as u32);
			v20 = lda_u64(add64(a0, splat64(184u64 as u64)), v4);
			v22 = lda_u8(add64(v20, splat64(48u64 as u64)), v4);
			v23 = v22;
			v24 = fla(cx.fp as u64 + 6912, 216);
			if v14 {
				id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a0);
				v29 = fla(cx.fp as u64 + 37376, 216);
				cpy(at((cx.fp as u64 + 6912), iota(0), 216), at((cx.fp as u64 + 37376), iota(0), 216), &v4, 216);
				break 'b5;
			} else {
				ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, v10);
				v33 = fla(cx.fp as u64 + 37376, 216);
				cpy(at((cx.fp as u64 + 6912), iota(0), 216), at((cx.fp as u64 + 37376), iota(0), 216), &v4, 216);
				break 'b5;
			}
		}
		'b8: {
			v36 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
			v37 = (words1(v23)[first(&v4)] as u32);
			v38 = (((cx.fp as u64 + 6912).wrapping_add(first(&v4) as u64 * 216)) as *const u32).read_unaligned();
			i6dce802a5926271e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a1, v18, v37, v38);
			v40 = (((v16 as u64)) as *const u64).read_unaligned();
			v44 = a1.wrapping_add((((((v40 as u32)).wrapping_add(12u32)) as u64)));
			v45 = fla(cx.fp as u64 + 13824, 240);
			if v14 {
				i9f373e2bf202afdc(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a0, splat64(a1 as u64));
				v48 = fla(cx.fp as u64 + 38912, 240);
				cpy(at((cx.fp as u64 + 13824), iota(0), 240), at((cx.fp as u64 + 38912), iota(0), 240), &v4, 240);
				break 'b8;
			} else {
				i6b6eb541b950bbcd(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, v10, a1);
				v52 = fla(cx.fp as u64 + 38912, 240);
				cpy(at((cx.fp as u64 + 13824), iota(0), 240), at((cx.fp as u64 + 38912), iota(0), 240), &v4, 240);
				break 'b8;
			}
		}
		v55 = ie726af1051036fdd(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, v45);
		(((v44 as u64)) as *mut u32).write_unaligned((words1(v55)[last(&v4)] as u32));
		v58 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
		i6dce802a5926271e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a1, ((v58 as u32)), 0u32, 0u32);
		v62 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		i6dce802a5926271e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a1, ((v62 as u32)), 0u32, 0u32);
		return ;
	} else {
		i5d0b98b41a012752(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v10, a1);
		return ;
	}
}

/// `clif_f16_end_stated`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9895c58a9ceaab91(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = (l64(a1)[first(&v0)] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = orr_r(v9, v13);
		v15 = (l64(a2)[first(&v0)] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i3710d34b606c6438(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v23 = ic2b25cea6ba77dd9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, 2u32, a3);
			v25 = add_r(v22, (lo::<1, 2>(v23)));
			v29 = v25;
			break 'b3;
		} else {
			v27 = ie7dbf89c75a6b759(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, v10, v15, a3);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `merge_place`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i989fb38da3724fbc(cx: Cx) {
	let mut v7: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v52: i32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v60: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v88: u32;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v101: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: u64;
	let mut v127: u32;
	let mut v128: bool;
	let mut v142: R<1>;
	let mut v139: u32;
	let mut v140: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v143: bool;
	let mut v151: R<1>;
	let mut v147: u32;
	let mut v149: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: u64;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v159: u32;
	let mut v153: i32;
	let mut v155: R<1>;
	let mut v183: R<2>;
	let mut v187: R<2>;
	let mut v191: u32;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v200: u32;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<1>;
	let mut v211: R<1>;
	let mut v213: u32;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<2>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: u32;
	let mut v263: bool;
	let mut v265: R<2>;
	let mut v270: R<1>;
	let mut v271: u32;
	let mut v272: R<1>;
	let mut v268: R<2>;
	let mut v315: R<1>;
	let mut v316: u32;
	let mut v317: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: u32;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v329: u32;
	let mut v288: R<1>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v294: R<1>;
	let mut v295: u32;
	let mut v297: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v308: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v340: R<2>;
	let mut v341: R<1>;
	let mut v442: R<2>;
	let mut v447: R<1>;
	let mut v448: u32;
	let mut v449: R<1>;
	let mut v445: R<2>;
	let mut v485: R<1>;
	let mut v486: u32;
	let mut v487: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v456: R<1>;
	let mut v458: R<1>;
	let mut v460: R<1>;
	let mut v461: u32;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v499: u32;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v366: R<1>;
	let mut v367: u32;
	let mut v368: R<1>;
	let mut v465: R<1>;
	let mut v467: R<2>;
	let mut v470: R<2>;
	let mut v471: R<1>;
	let mut v472: u32;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v374: R<1>;
	let mut v376: R<1>;
	let mut v378: R<1>;
	let mut v379: u32;
	let mut v480: R<2>;
	let mut v483: bool;
	let mut v510: R<2>;
	let mut v511: R<1>;
	let mut v383: R<2>;
	let mut v384: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v391: R<2>;
	let mut v392: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v423: u32;
	let mut v398: R<2>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v407: R<2>;
	let mut v411: u32;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<1>;
	let mut v619: u32;
	let mut v620: R<2>;
	let mut v621: R<1>;
	let mut v623: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v634: R<1>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<1>;
	let mut v648: R<2>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v652: R<1>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<1>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v664: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: bool;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v414: u32;
	let mut v415: u32;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<1>;
	let mut v678: R<2>;
	let mut v679: R<1>;
	let mut v680: u32;
	let mut v681: R<1>;
	let mut v682: R<2>;
	let mut v683: R<1>;
	let mut v684: u32;
	let mut v685: R<1>;
	let mut v686: u32;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v524: R<1>;
	let mut v526: R<1>;
	let mut v535: R<1>;
	let mut v536: u32;
	let mut v537: R<1>;
	let mut v418: u64;
	let mut v419: u32;
	let mut v421: u32;
	let mut v699: bool;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v545: R<1>;
	let mut v547: R<1>;
	let mut v548: u32;
	let mut v434: u32;
	let mut v701: R<1>;
	let mut v702: bool;
	let mut v552: R<2>;
	let mut v553: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v560: R<2>;
	let mut v561: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v592: u32;
	let mut v567: R<2>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v576: R<2>;
	let mut v580: u32;
	let mut v705: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v532: R<2>;
	let mut v583: u32;
	let mut v584: u32;
	let mut v717: bool;
	let mut v587: u64;
	let mut v588: u32;
	let mut v590: u32;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: bool;
	let mut v603: u32;
	let mut v726: R<2>;
	let mut v728: R<1>;
	let mut v729: u32;
	let mut v730: R<2>;
	let mut v731: R<1>;
	let mut v733: R<1>;
	let mut v737: R<1>;
	'b5: {
		v7 = R([vdupq_n_u32(u32::MAX); 1]);
		v8 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as u64);
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v41 = (cx.tg as u64 + 0);
		v42 = 0u32;
		v52 = 0i32;
		v54 = (((v11.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v11.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((v35 != 0)) {
			v60 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v64 = (((v35.wrapping_add((((v36 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v60 >= v64)) {
				return;
			} else {
				v69 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v74 = (((v35.wrapping_add((((v36.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v69 >= v74)) {
					return;
				} else {
					v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v83 = (((v35.wrapping_add((((v36.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v78 >= v83)) {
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
	v88 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v89 = iota(cx.lid0);
	v90 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v91 = (cx.fp as u64 + 16896);
	v92 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v8, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34);
	v94 = (cx.fp as u64 + 64512);
	{ let f = [(v94 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v92 as u64) as *mut u8, 176); }
	{ let f = [(v92 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v91 as u64) as *mut u8, 176); }
	v97 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v13, v11, v88);
	if ((v97 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v101 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v13, v11, v97);
			v105 = v9.wrapping_add((((v97.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v108 = v10.wrapping_add(((v97.wrapping_mul(v56) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = v12.wrapping_add(v114);
			v116 = v13.wrapping_add(v114);
			v117 = v88.wrapping_sub(v101);
			v119 = ceq_r(v89, splat(0u32 as u32));
			v120 = any(&v119);
			if v120 {
				'b17: {
					v122 = v41.wrapping_add(0u64);
					v127 = (((v115.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v128 = (v117 >= v127);
					if v128 {
						v142 = splat(if v128 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v139 = (((v116.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v140 = (v139 != 0u32);
							if v140 {
								v151 = splat(if v140 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v147 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v149 = bsl_r(v119, splat(if ((v147 != 0u32)) { u32::MAX } else { 0 }), splat(if v140 { u32::MAX } else { 0 }));
								v151 = v149;
								break 'b24;
							}
						}
						v153 = (words1(and_r(v151, splat(1)))[first(&v119)] as i32);
						v155 = bsl_r(v119, splat(if ((v153 != 0)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v142 = v155;
						break 'b17;
					}
				}
				'b27: {
					v143 = (words1(v142)[first(&v119)] != 0);
					if v143 {
						v159 = 1u32;
						break 'b27;
					} else {
						v159 = 0u32;
						break 'b27;
					}
				}
				(((v122 as u64)) as *mut u32).write_unaligned(v159);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v133 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v134 = (v133 != 0u32);
		if v134 {
			return;
		} else {
			'b28: {
				v163 = fla(cx.fp as u64 + 29184, 208);
				v164 = fla(cx.fp as u64 + 35840, 208);
				i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v91, v105, v108, false);
				v166 = fla(cx.fp as u64 + 67072, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 67072), iota(0), 208), &v7, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v7, 208);
				v169 = fla(cx.fp as u64 + 42496, 64);
				v170 = v105.wrapping_add(4u64);
				v171 = (((v170 as u64)) as *const u32).read_unaligned();
				v172 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v91, splat(v171 as u32));
				v173 = fla(cx.fp as u64 + 29388, 208);
				v174 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v175 = fla(cx.fp as u64 + 44544, 64);
				v176 = (l64(v172)[first(&v7)] as u64);
				v178 = eq64(v172, splat64(v176 as u64));
				v179 = bic_r(v7, v178);
				v180 = any(&v179);
				if v180 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v172, v174);
					v183 = fla(cx.fp as u64 + 50688, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 50688), iota(0), 64), &v7, 64);
					break 'b28;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v176, v174);
					v187 = fla(cx.fp as u64 + 50688, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 50688), iota(0), 64), &v7, 64);
					break 'b28;
				}
			}
			cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v7, 64);
			v191 = (((v170 as u64)) as *const u32).read_unaligned();
			v192 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v91, splat(v191 as u32));
			v193 = fla(cx.fp as u64 + 47616, 208);
			cpy(at((cx.fp as u64 + 47616), iota(0), 208), at((cx.fp as u64 + 29184), iota(0), 208), &v7, 208);
			v195 = fla(cx.fp as u64 + 54272, 64);
			cpy(at((cx.fp as u64 + 54272), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v7, 64);
			v197 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
			v198 = fla(cx.fp as u64 + 54300, 64);
			v199 = ld_u32(((cx.fp as u64 + 54300)) as *const u8, iota(0), 64);
			v200 = 4u32.wrapping_mul(v117);
			v204 = lda_u32(add64(v197, cat_w(add_r(v199, splat(v200 as u32)), R([vdupq_n_u32(0); 1]))), R([vdupq_n_u32(u32::MAX); 1]));
			v205 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
			v206 = fla(cx.fp as u64 + 54304, 64);
			v207 = ld_u32(((cx.fp as u64 + 54304)) as *const u8, iota(0), 64);
			v211 = lda_u32(add64(v205, cat_w(add_r(v207, splat(v200 as u32)), R([vdupq_n_u32(0); 1]))), R([vdupq_n_u32(u32::MAX); 1]));
			(v213, v214, v215, v216, v217, v218, v219, v220, v221, v222, v223, v224, v225, v226, v227, v228, v229, v230, v231) = (0u32, splat(v52 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), v204, v211, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32));
			'l29: loop {
				'b38: {
					v234 = add_r(splat(v117.wrapping_mul(64u32).wrapping_add(v213) as u32), v89);
					v236 = clt_r(add_r(splat(v213 as u32), v89), splat(64u32 as u32));
					v237 = v236;
					v238 = fla(cx.fp as u64 + 47820, 208);
					v239 = ld_u32(((cx.fp as u64 + 47820)) as *const u8, iota(0), 208);
					v242 = and_r(v236, clt_r(v234, v239));
					v243 = bic_r(v7, v242);
					v244 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
					v245 = fla(cx.fp as u64 + 54296, 64);
					v246 = ld_u32(((cx.fp as u64 + 54296)) as *const u8, iota(0), 64);
					v247 = mul_r(splat(4u32 as u32), v234);
					v251 = lda_u32(add64(v244, cat_w(add_r(v246, v247), R([vdupq_n_u32(0); 1]))), v242);
					v253 = bsl_r(v243, splat((0i64 as i32) as u32), bsl_r(v242, v251, v214));
					v254 = fla(cx.fp as u64 + 58880, 8);
					v256 = cne_r(v253, splat((0i64 as i32) as u32));
					v257 = bic_r(v7, v256);
					v259 = bsl_r(v257, splat(0u32 as u32), bsl_r(v256, splat(1u32 as u32), v215));
					v260 = and_r(v89, splat(15));
					v261 = R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32(-4))));
					v262 = v90.checked_div(16u32).unwrap_or(0);
					v263 = (v262 <= 1u32);
					if v263 {
						v265 = fla(cx.fp as u64 + 64000, 4);
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(16 * r), v.0[r]); } }
						(v270, v271, v272) = (v259, 1u32, v216);
						'l32: loop {
							v273 = { let v = words1(v270); let l = words1(splat(v271 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v274 = iota(cx.lid0 % 32);
							v276 = cge_r(v274, splat(v271 as u32));
							v277 = bic_r(v7, v276);
							v279 = bsl_r(v277, v270, bsl_r(v276, v273, v272));
							v281 = cge_r(v260, splat(v271 as u32));
							v283 = bsl_r(v281, add_r(v270, v279), v270);
							v284 = v271.wrapping_shl(1u32 as u32);
							if ((v284 < 16u32)) {
								(v270, v271, v272) = (v283, v284, v279);
								continue 'l32;
							} else {
								v288 = { let v = words1(v283); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v288; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(16 * r), v.0[r]); } }
								v290 = fla(cx.fp as u64 + 63744, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v283, v259), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v293 = fla(cx.fp as u64 + 63748, 8);
								v294 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
								v295 = (((cx.fp as u64 + 64000).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v295 as u32), |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v297 = fla(cx.fp as u64 + 65024, 8);
								cpy(at((cx.fp as u64 + 65024), iota(0), 8), at((cx.fp as u64 + 63744), iota(0), 8), &v7, 8);
								(v300, v301, v302, v303) = (v279, v217, v218, v219);
								break 'b38;
							}
						}
					} else {
						v268 = fla(cx.fp as u64 + 64000, 4);
						(v315, v316, v317) = (v259, 1u32, v217);
						'l33: loop {
							v318 = { let v = words1(v315); let l = words1(splat(v316 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v319 = iota(cx.lid0 % 32);
							v321 = cge_r(v319, splat(v316 as u32));
							v322 = bic_r(v7, v321);
							v324 = bsl_r(v322, v315, bsl_r(v321, v318, v317));
							v326 = cge_r(v260, splat(v316 as u32));
							v328 = bsl_r(v326, add_r(v315, v324), v315);
							v329 = v316.wrapping_shl(1u32 as u32);
							if ((v329 < 16u32)) {
								(v315, v316, v317) = (v328, v329, v324);
								continue 'l33;
							} else {
								'b43: {
									{ let v: R<1> = v328; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(16 * r), v.0[r]); } }
									v335 = ceq_r(v260, splat(15u32 as u32));
									v336 = any(&v335);
									if v336 {
										v340 = add64(splat64(v41 as u64), mul64(cat_w(v261, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v341 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
										{ let i = words1(v261); stj_u32(v335, v341, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b43;
									} else {
										break 'b43;
									}
								}
								'b66: {
									if ((v262 <= 16u32)) {
										v349 = clt_r(v260, splat(v262 as u32));
										v350 = bic_r(v7, v349);
										v354 = ld_u32(base_on(&v349, 0u64.wrapping_add((v41 as u64))), ix_on(v349, v260), 4);
										v356 = bsl_r(v350, splat(0u32 as u32), bsl_r(v349, v354, v218));
										(v366, v367, v368) = (v356, 1u32, v219);
										'l52: loop {
											v369 = { let v = words1(v366); let l = words1(splat(v367 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v371 = cge_r(v319, splat(v367 as u32));
											v372 = bic_r(v7, v371);
											v374 = bsl_r(v372, v366, bsl_r(v371, v369, v368));
											v376 = cge_r(v260, splat(v367 as u32));
											v378 = bsl_r(v376, add_r(v366, v374), v366);
											v379 = v367.wrapping_shl(1u32 as u32);
											if ((v379 < 16u32)) {
												(v366, v367, v368) = (v378, v379, v374);
												continue 'l52;
											} else {
												v383 = fla(cx.fp as u64 + 63744, 8);
												v384 = sub_r(v378, v356);
												v386 = { let v = words1(v384); let l = words1(and_r(v261, splat(15u32 as u32))); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												v387 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v386, v387), v259), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v391 = fla(cx.fp as u64 + 63748, 8);
												v392 = { let v = words1(v378); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												{ let i = words1(iota(0)); stjf_u32(v392, |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v359, v360) = (v356, v374);
												break 'b66;
											}
										}
									} else {
										'b62: {
											if v120 {
												'b69: {
													if v120 {
														if ((0u32 < v262)) {
															(v414, v415) = (0u32, 0u32);
															'l75: loop {
																v418 = v41.wrapping_add((((v414 as u64)).wrapping_mul(4u64)));
																v419 = (((v418 as u64)) as *const u32).read_unaligned();
																(((v418 as u64)) as *mut u32).write_unaligned(v415);
																v421 = v415.wrapping_add(v419);
																if v120 {
																	v434 = v414.wrapping_add(1u32);
																	if v120 {
																		if ((v434 < v262)) {
																			(v414, v415) = (v434, v421);
																			continue 'l75;
																		} else {
																			v423 = v421;
																			break 'b69;
																		}
																	} else {
																		v423 = v421;
																		break 'b69;
																	}
																} else {
																	v423 = v421;
																	break 'b69;
																}
															}
														} else {
															v423 = 0u32;
															break 'b69;
														}
													} else {
														v423 = 0u32;
														break 'b69;
													}
												}
												(((v41.wrapping_add((((v262 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v423);
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v398 = fla(cx.fp as u64 + 63744, 8);
										v402 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v261, 4);
										v403 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
										{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v402, v403), v259), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v407 = fla(cx.fp as u64 + 63748, 8);
										v411 = (((v41.wrapping_add((((v262 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v411 as u32), |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										(v359, v360) = (v218, v219);
										break 'b66;
									}
								}
								v362 = fla(cx.fp as u64 + 63744, 8);
								v363 = fla(cx.fp as u64 + 65024, 8);
								cpy(at((cx.fp as u64 + 65024), iota(0), 8), at((cx.fp as u64 + 63744), iota(0), 8), &v7, 8);
								(v300, v301, v302, v303) = (v216, v324, v359, v360);
								break 'b38;
							}
						}
					}
				}
				'b55: {
					v304 = fla(cx.fp as u64 + 65024, 8);
					v305 = fla(cx.fp as u64 + 59136, 8);
					cpy(at((cx.fp as u64 + 59136), iota(0), 8), at((cx.fp as u64 + 65024), iota(0), 8), &v7, 8);
					cpy(at((cx.fp as u64 + 58880), iota(0), 8), at((cx.fp as u64 + 59136), iota(0), 8), &v7, 8);
					v308 = fla(cx.fp as u64 + 59392, 8);
					v309 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v253.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v310 = v309;
					v311 = bic_r(v7, v310);
					v313 = bsl_r(v311, splat(0u32 as u32), bsl_r(v310, splat(1u32 as u32), v220));
					if v263 {
						v442 = fla(cx.fp as u64 + 64000, 4);
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(16 * r), v.0[r]); } }
						(v447, v448, v449) = (v313, 1u32, v221);
						'l44: loop {
							v450 = { let v = words1(v447); let l = words1(splat(v448 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v451 = iota(cx.lid0 % 32);
							v453 = cge_r(v451, splat(v448 as u32));
							v454 = bic_r(v7, v453);
							v456 = bsl_r(v454, v447, bsl_r(v453, v450, v449));
							v458 = cge_r(v260, splat(v448 as u32));
							v460 = bsl_r(v458, add_r(v447, v456), v447);
							v461 = v448.wrapping_shl(1u32 as u32);
							if ((v461 < 16u32)) {
								(v447, v448, v449) = (v460, v461, v456);
								continue 'l44;
							} else {
								v465 = { let v = words1(v460); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v465; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(16 * r), v.0[r]); } }
								v467 = fla(cx.fp as u64 + 63744, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v460, v313), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v470 = fla(cx.fp as u64 + 63748, 8);
								v471 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
								v472 = (((cx.fp as u64 + 64000).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v472 as u32), |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								cpy(at((cx.fp as u64 + 65024), iota(0), 8), at((cx.fp as u64 + 63744), iota(0), 8), &v7, 8);
								(v476, v477, v478, v479) = (v456, v222, v223, v224);
								break 'b55;
							}
						}
					} else {
						v445 = fla(cx.fp as u64 + 64000, 4);
						(v485, v486, v487) = (v313, 1u32, v222);
						'l45: loop {
							v488 = { let v = words1(v485); let l = words1(splat(v486 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v489 = iota(cx.lid0 % 32);
							v491 = cge_r(v489, splat(v486 as u32));
							v492 = bic_r(v7, v491);
							v494 = bsl_r(v492, v485, bsl_r(v491, v488, v487));
							v496 = cge_r(v260, splat(v486 as u32));
							v498 = bsl_r(v496, add_r(v485, v494), v485);
							v499 = v486.wrapping_shl(1u32 as u32);
							if ((v499 < 16u32)) {
								(v485, v486, v487) = (v498, v499, v494);
								continue 'l45;
							} else {
								'b65: {
									{ let v: R<1> = v498; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(16 * r), v.0[r]); } }
									v505 = ceq_r(v260, splat(15u32 as u32));
									v506 = any(&v505);
									if v506 {
										v510 = add64(splat64(v41 as u64), mul64(cat_w(v261, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v511 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
										{ let i = words1(v261); stj_u32(v505, v511, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								'b95: {
									if ((v262 <= 16u32)) {
										v519 = clt_r(v260, splat(v262 as u32));
										v520 = bic_r(v7, v519);
										v524 = ld_u32(base_on(&v519, 0u64.wrapping_add((v41 as u64))), ix_on(v519, v260), 4);
										v526 = bsl_r(v520, splat(0u32 as u32), bsl_r(v519, v524, v223));
										(v535, v536, v537) = (v526, 1u32, v224);
										'l79: loop {
											v538 = { let v = words1(v535); let l = words1(splat(v536 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v540 = cge_r(v489, splat(v536 as u32));
											v541 = bic_r(v7, v540);
											v543 = bsl_r(v541, v535, bsl_r(v540, v538, v537));
											v545 = cge_r(v260, splat(v536 as u32));
											v547 = bsl_r(v545, add_r(v535, v543), v535);
											v548 = v536.wrapping_shl(1u32 as u32);
											if ((v548 < 16u32)) {
												(v535, v536, v537) = (v547, v548, v543);
												continue 'l79;
											} else {
												v552 = fla(cx.fp as u64 + 63744, 8);
												v553 = sub_r(v547, v526);
												v555 = { let v = words1(v553); let l = words1(and_r(v261, splat(15u32 as u32))); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												v556 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v555, v556), v313), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v560 = fla(cx.fp as u64 + 63748, 8);
												v561 = { let v = words1(v547); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												{ let i = words1(iota(0)); stjf_u32(v561, |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v529, v530) = (v526, v543);
												break 'b95;
											}
										}
									} else {
										'b90: {
											if v120 {
												'b98: {
													if v120 {
														if ((0u32 < v262)) {
															(v583, v584) = (0u32, 0u32);
															'l102: loop {
																v587 = v41.wrapping_add((((v583 as u64)).wrapping_mul(4u64)));
																v588 = (((v587 as u64)) as *const u32).read_unaligned();
																(((v587 as u64)) as *mut u32).write_unaligned(v584);
																v590 = v584.wrapping_add(v588);
																if v120 {
																	v603 = v583.wrapping_add(1u32);
																	if v120 {
																		if ((v603 < v262)) {
																			(v583, v584) = (v603, v590);
																			continue 'l102;
																		} else {
																			v592 = v590;
																			break 'b98;
																		}
																	} else {
																		v592 = v590;
																		break 'b98;
																	}
																} else {
																	v592 = v590;
																	break 'b98;
																}
															}
														} else {
															v592 = 0u32;
															break 'b98;
														}
													} else {
														v592 = 0u32;
														break 'b98;
													}
												}
												(((v41.wrapping_add((((v262 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v592);
												break 'b90;
											} else {
												break 'b90;
											}
										}
										v567 = fla(cx.fp as u64 + 63744, 8);
										v571 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v261, 4);
										v572 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
										{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v571, v572), v313), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v576 = fla(cx.fp as u64 + 63748, 8);
										v580 = (((v41.wrapping_add((((v262 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v580 as u32), |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										(v529, v530) = (v223, v224);
										break 'b95;
									}
								}
								v532 = fla(cx.fp as u64 + 63744, 8);
								cpy(at((cx.fp as u64 + 65024), iota(0), 8), at((cx.fp as u64 + 63744), iota(0), 8), &v7, 8);
								(v476, v477, v478, v479) = (v221, v494, v529, v530);
								break 'b55;
							}
						}
					}
				}
				'b72: {
					v480 = fla(cx.fp as u64 + 59648, 8);
					cpy(at((cx.fp as u64 + 59648), iota(0), 8), at((cx.fp as u64 + 65024), iota(0), 8), &v7, 8);
					cpy(at((cx.fp as u64 + 59392), iota(0), 8), at((cx.fp as u64 + 59648), iota(0), 8), &v7, 8);
					v483 = any(&v256);
					if v483 {
						'b76: {
							v611 = ld_u32(((cx.fp as u64 + 58880)) as *const u8, iota(0), 8);
							v612 = add_r(v225, v611);
							v613 = ld_u32(((cx.fp as u64 + 59392)) as *const u8, iota(0), 8);
							v614 = add_r(v226, v613);
							v615 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v616 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v617 = fla(cx.fp as u64 + 54288, 64);
							v618 = ld_u32(((cx.fp as u64 + 54288)) as *const u8, iota(0), 64);
							v619 = (((cx.fp as u64 + 54288).wrapping_add(first(&v256) as u64 * 64)) as *const u32).read_unaligned();
							v620 = fla(cx.fp as u64 + 54292, 64);
							v621 = ld_u32(((cx.fp as u64 + 54292)) as *const u8, iota(0), 64);
							v623 = lda_u32(add64(v616, splat64(16u64 as u64)), v256);
							v625 = cne_r(v623, splat(0u32 as u32));
							v626 = and_r(v256, v625);
							v627 = bic_r(v256, v625);
							v629 = bsl_r(v627, splat(v619 as u32), bsl_r(v626, v621, v227));
							v630 = bsl_r(v256, v629, v228);
							v634 = lda_u32(add64(v615, cat_w(add_r(v630, v247), R([vdupq_n_u32(0); 1]))), v256);
							v635 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v636 = fla(cx.fp as u64 + 54308, 64);
							v637 = ld_u32(((cx.fp as u64 + 54308)) as *const u8, iota(0), 64);
							v638 = mul_r(splat(4u32 as u32), v612);
							sta_u32(add64(v635, cat_w(add_r(v637, v638), R([vdupq_n_u32(0); 1]))), v256, v634);
							v643 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v644 = fla(cx.fp as u64 + 54312, 64);
							v645 = ld_u32(((cx.fp as u64 + 54312)) as *const u8, iota(0), 64);
							v648 = add64(v643, cat_w(add_r(v645, v638), R([vdupq_n_u32(0); 1])));
							v649 = and_r(v256, v310);
							v650 = bic_r(v256, v310);
							v652 = bsl_r(v650, splat(4294967295u32 as u32), bsl_r(v649, splat(1u32 as u32), v229));
							sta_u32(v648, v256, v652);
							v654 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v655 = fla(cx.fp as u64 + 54320, 64);
							v656 = ld_u32(((cx.fp as u64 + 54320)) as *const u8, iota(0), 64);
							sta_u32(add64(v654, cat_w(add_r(v656, v638), R([vdupq_n_u32(0); 1]))), v256, v614);
							v661 = fla(cx.fp as u64 + 47800, 208);
							v662 = ld_u64(((cx.fp as u64 + 47800)) as *const u8, iota(0), 208);
							v664 = lda_u32(add64(v662, splat64(12u64 as u64)), v649);
							v667 = and_r(v309, cne_r(v664, splat(0u32 as u32)));
							v668 = and_r(v256, v667);
							v669 = bic_r(v256, v667);
							v670 = any(&v668);
							if v670 {
								v689 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
								v690 = fla(cx.fp as u64 + 54332, 64);
								v691 = ld_u32(((cx.fp as u64 + 54332)) as *const u8, iota(0), 64);
								sta_u32(add64(v689, cat_w(add_r(v691, mul_r(splat(4u32 as u32), v614)), R([vdupq_n_u32(0); 1]))), v668, v634);
								break 'b76;
							} else {
								break 'b76;
							}
						}
						v699 = any(&v669);
						if v699 {
							v701 = and_r(v669, v310);
							v702 = any(&v701);
							if v702 {
								v705 = fla(cx.fp as u64 + 61952, 208);
								cpy(at((cx.fp as u64 + 61952), iota(0), 208), at((cx.fp as u64 + 47616), iota(0), 208), &v701, 208);
								v707 = fla(cx.fp as u64 + 62136, 208);
								v708 = ld_u64(((cx.fp as u64 + 62136)) as *const u8, iota(0), 208);
								v710 = lda_u32(add64(v708, splat64(0u64 as u64)), v701);
								v711 = bsl_r(v701, v710, v230);
								(v714, v715, v716) = (v701, splat(0u32 as u32), v231);
								'l101: loop {
									v717 = any(&v714);
									if v717 {
										v720 = clt_r(v715, v711);
										v721 = and_r(v714, v720);
										v722 = any(&v721);
										if v722 {
											v726 = lda_u64(add64(v192, splat64(336u64 as u64)), v721);
											v728 = bsl_r(v721, (lo::<1, 2>(v726)), v716);
											v729 = (words1(v715)[first(&v721)] as u32);
											v730 = i95fd0e223133f2a8(Cx { fp: cx.fp.wrapping_add(61952), ..cx }, v721, v193, v634, splat(v729 as u32));
											v731 = add_r(v728, splat(40u32 as u32));
											v733 = iea608c86bb6d0027(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v721, v192, v731, v614, v729, v730);
											if v722 {
												v737 = bsl_r(v721, add_r(v715, splat(1u32 as u32)), v715);
												(v714, v715, v716) = (v721, v737, v728);
												continue 'l101;
											} else {
												(v673, v674, v675, v676, v677) = (v629, v630, v652, v711, v728);
												break 'b72;
											}
										} else {
											(v673, v674, v675, v676, v677) = (v629, v630, v652, v711, v716);
											break 'b72;
										}
									} else {
										(v673, v674, v675, v676, v677) = (v629, v630, v652, v711, v716);
										break 'b72;
									}
								}
							} else {
								(v673, v674, v675, v676, v677) = (v629, v630, v652, v230, v231);
								break 'b72;
							}
						} else {
							(v673, v674, v675, v676, v677) = (v629, v630, v652, v230, v231);
							break 'b72;
						}
					} else {
						(v673, v674, v675, v676, v677) = (v227, v228, v229, v230, v231);
						break 'b72;
					}
				}
				v678 = fla(cx.fp as u64 + 58884, 8);
				v679 = ld_u32(((cx.fp as u64 + 58884)) as *const u8, iota(0), 8);
				v680 = (((cx.fp as u64 + 58884).wrapping_add(first(&v7) as u64 * 8)) as *const u32).read_unaligned();
				v681 = add_r(v225, splat(v680 as u32));
				v682 = fla(cx.fp as u64 + 59396, 8);
				v683 = ld_u32(((cx.fp as u64 + 59396)) as *const u8, iota(0), 8);
				v684 = (((cx.fp as u64 + 59396).wrapping_add(first(&v7) as u64 * 8)) as *const u32).read_unaligned();
				v685 = add_r(v226, splat(v684 as u32));
				v686 = v213.wrapping_add(v90);
				if ((v686 < 64u32)) {
					(v213, v214, v215, v216, v217, v218, v219, v220, v221, v222, v223, v224, v225, v226, v227, v228, v229, v230, v231) = (v686, v253, v259, v300, v301, v302, v303, v313, v476, v477, v478, v479, v681, v685, v673, v674, v675, v676, v677);
					continue 'l29;
				} else {
					return;
				}
			}
		}
	}
}

/// `rr_leaf`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98b86b30b3ea1c60(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	'b5: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v14 = i747f1a55178382c6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
			v17 = ceq_r(cne_r(and_r(v14, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
			v18 = v17;
			v19 = and_r(v0, v18);
			v20 = any(&v19);
			if v20 {
				v26 = add64(a0, splat64(8u64 as u64));
				v27 = lda_u64(v26, v19);
				v28 = add64(a0, splat64(32u64 as u64));
				v29 = lda_u64(v26, v19);
				v30 = i9f909af927b9a5b0(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v19, v27, v28, v29, a1);
				v32 = bsl_r(v19, ceq_r(v30, splat(4294967295u32 as u32)), v17);
				v24 = v32;
				break 'b5;
			} else {
				v24 = v17;
				break 'b5;
			}
		} else {
			v22 = ia5e63cfebde688dd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `xctx`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98ce5c6c4580df03(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v46: i64;
	let mut v49: i32;
	let mut v55: u64;
	let mut v58: u64;
	v2 = k;
	v15 = (((a0 as u64)) as *const u64).read_unaligned();
	v17 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v19 = (((a1.wrapping_add(220u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a1.wrapping_add(228u64) as u64)) as *const u32).read_unaligned();
	v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a1 as u64)) as *const u32).read_unaligned();
	v26 = (((a1.wrapping_add(216u64) as u64)) as *const u32).read_unaligned();
	v27 = (cx.fp as u64 + 18688);
	(((v27 as u64)) as *mut u64).write_unaligned(v15);
	v29 = (cx.fp as u64 + 18696);
	(((v29 as u64)) as *mut u64).write_unaligned(a2);
	v31 = (cx.fp as u64 + 18704);
	(((v31 as u64)) as *mut u32).write_unaligned(v17);
	v33 = (cx.fp as u64 + 18708);
	(((v33 as u64)) as *mut u32).write_unaligned(v19);
	v35 = (cx.fp as u64 + 18712);
	(((v35 as u64)) as *mut u32).write_unaligned(v21.wrapping_sub(1u32));
	v38 = (cx.fp as u64 + 18716);
	(((v38 as u64)) as *mut u32).write_unaligned(v23);
	v40 = (cx.fp as u64 + 18720);
	(((v40 as u64)) as *mut u32).write_unaligned(v24);
	v42 = (cx.fp as u64 + 18724);
	v43 = v26.wrapping_add(112u32);
	v46 = (((v43 & ((!7u32)))) as i64);
	v49 = (((a2.wrapping_add(((v43 as u64))) as u64)) as *const i32).read_unaligned();
	(((v42 as u64)) as *mut u32).write_unaligned(((v46.wrapping_add((((v49 as i64)).wrapping_mul((8i64 as i64)))) as u32)));
	v55 = v27.wrapping_add(40u64);
	{ let f = [(a1.wrapping_add(232u64) as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v55 as u64) as *mut u8, 240); }
	v58 = (cx.fp as u64 + 27648);
	{ let f = [(v27 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v58 as u64) as *mut u8, 280); }
	return ;
}

/// `k0_atom`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i990185d08cb25cfb(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: R<2>) -> R<1> {
	let mut v0: R<1>;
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
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: i64;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	'b5: {
		v0 = k;
		v13 = (l64(a0)[first(&v0)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = (l64(a1)[first(&v0)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a6)[first(&v0)] as u64);
		v24 = eq64(a6, splat64(v22 as u64));
		v25 = bic_r(v0, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = fla(cx.fp as u64 + 1792, 8);
			v30 = i2952470cd06ca9a9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a5, v29, a6);
			v32 = cne_r(v30, splat(4294967295u32 as u32));
			v33 = and_r(v0, v32);
			v34 = bic_r(v0, v33);
			v35 = any(&v34);
			if v35 {
				'b8: {
					v42 = lda_u64(add64(a0, splat64(168u64 as u64)), v34);
					v43 = cat_w(a2, R([vdupq_n_u32(0); 1]));
					v44 = sx64(a3);
					v45 = ((-1i64 as i32) as i64);
					v46 = ld64n((cx.fp as u64 + 1792) as u64);
					i1dfa0729c7bf9129(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v34, a1, 1u32, v42, v43, v44, v45, a4, v46);
					v48 = i66d9d6540d64797d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v34, a0, a5, 30u32);
					v50 = ceq_r(v48, splat(4294967295u32 as u32));
					v51 = bic_r(v34, v50);
					v52 = any(&v51);
					if v52 {
						v55 = i744cb9d3629737ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v51, a0, a1, a2, a3, v48, a6);
						v56 = bsl_r(v51, v55, splat(4294967295u32 as u32));
						v59 = v56;
						break 'b8;
					} else {
						v59 = splat(4294967295u32 as u32);
						break 'b8;
					}
				}
				v60 = bsl_r(v34, v59, v30);
				v39 = v60;
				break 'b5;
			} else {
				v39 = v30;
				break 'b5;
			}
		} else {
			v37 = i958355adf1efa03d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v13, v17, a2, a3, a4, a5, v22);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `square_map`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9903e5ab56180956(cx: Cx) {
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
	ib9f6db994eb736aa(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

