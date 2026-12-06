//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80860005638c8526(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i61eb9f4ecf81e333(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i176878efc117b710(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i708cbc3577f408ac(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `ch_rule_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i809844974eacd83e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v46: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			'b8: {
				v13 = add64(a0, splat64(176u64 as u64));
				v14 = lda_u32(v13, v0);
				v15 = ceq_r(v14, splat(4294967295u32 as u32));
				v16 = v15;
				v17 = bic_r(v0, v16);
				v18 = any(&v17);
				if v18 {
					'b11: {
						v24 = lda_u32(v13, v17);
						v26 = ceq_r(v24, splat(4294967295u32 as u32));
						v27 = bic_r(v17, v26);
						v28 = any(&v27);
						if v28 {
							'b14: {
								v36 = fla((cx.fp as u64).wrapping_add(13568), 80);
								v37 = (l64(a0)[first(&v27) & 15] as u64);
								v39 = eq64(a0, splat64(v37 as u64));
								v40 = bic_r(v27, v39);
								v41 = any(&v40);
								if v41 {
									i2916a8746e4c6ca6(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v27, a0, v24);
									v49 = fla((cx.fp as u64).wrapping_add(25600), 80);
									cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(25600), &v27, 80);
									break 'b14;
								} else {
									i39d7be5fef05c30c(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v27, v37, v24);
									v53 = fla((cx.fp as u64).wrapping_add(25600), 80);
									cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(25600), &v27, 80);
									break 'b14;
								}
							}
							v57 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(48u64)) as *const u8, iota(0), 80);
							v58 = bsl_r(v27, v57, splat(0u32 as u32));
							v44 = v58;
							break 'b11;
						} else {
							v44 = splat(0u32 as u32);
							break 'b11;
						}
					}
					v46 = bsl_r(v17, cge_r(a1, v44), v15);
					v31 = v46;
					break 'b8;
				} else {
					v31 = v15;
					break 'b8;
				}
			}
			'b15: {
				v32 = v31;
				v33 = bic_r(v0, v32);
				v34 = any(&v33);
				if v34 {
					v60 = lda_u32(v13, v33);
					v61 = i0d79113a791c869e(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v33, a0, v60, a1);
					v63 = bsl_r(v33, ceq_r(v61, R([vdupq_n_u32(0); 1])), v31);
					v66 = v63;
					break 'b15;
				} else {
					v66 = v31;
					break 'b15;
				}
			}
			v67 = v66;
			v68 = and_r(v0, v67);
			v69 = bic_r(v0, v68);
			v70 = bsl_r(v69, a1, splat(4294967295u32 as u32));
			v22 = v70;
			break 'b5;
		} else {
			v20 = ie76449f99aad6275(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1);
			v22 = v20;
			break 'b5;
		}
	}
	return v22;
}

/// `k0_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i809c62700d66a6be(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v29: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	v1 = k;
	v15 = 8u32.wrapping_mul(a3);
	v21 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v23 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, ((v21 as u32)));
	v29 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v35 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, ((v35 as u32)));
	v43 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v55 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, ((v55 as u32)));
	v58 = (cx.fp as u64).wrapping_add(19712);
	(((v58 as u64)) as *mut u64).write_unaligned(v23.wrapping_add(((v29 as u64))));
	v62 = (cx.fp as u64).wrapping_add(19720);
	(((v62 as u64)) as *mut u64).write_unaligned(v37.wrapping_add(((v43 as u64))));
	v66 = (cx.fp as u64).wrapping_add(19728);
	(((v66 as u64)) as *mut u64).write_unaligned(v57);
	v68 = (cx.fp as u64).wrapping_add(19736);
	(((v68 as u64)) as *mut u64).write_unaligned(a2);
	v70 = (cx.fp as u64).wrapping_add(19744);
	(((v70 as u64)) as *mut u64).write_unaligned(0u64);
	v72 = (((v62 as u64)) as *const u64).read_unaligned();
	i20aa398df72222ea(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v1, v72, v49, v58.wrapping_add(40u64));
	v75 = (cx.fp as u64).wrapping_add(25600);
	core::ptr::copy((v58 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v77 = (cx.fp as u64).wrapping_add(6400);
	core::ptr::copy((v75 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v79 = (cx.fp as u64).wrapping_add(12288);
	core::ptr::copy((v77 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	return ;
}

/// `wave_seed_open`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80d42f776106ffcb(cx: Cx) {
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
	i49acb809e06eb78f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `digest_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8117134b3bce97b0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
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

/// `sk_sat_mul`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8138009e0c9e266c(cx: Cx, k: R<1>, a0: R<2>, a1: u64) -> R<2> {
	let mut v2: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	v2 = k;
	v7 = shr64(a0, (32u64 as u32) % 64);
	v8 = and_r(a0, splat64(4294967295u64 as u64));
	v9 = a1.wrapping_shr(32u64 as u32);
	v10 = (a1 & 4294967295u64);
	v11 = ne64(v7, splat64(0u64 as u64));
	v14 = and_r(v11, splat(if ((v9 != 0u64)) { u32::MAX } else { 0 }));
	v15 = and_r(v2, v14);
	v16 = bic_r(v2, v15);
	v17 = mul64(v7, splat64(v10 as u64));
	v19 = add64(v17, mul64(v8, splat64(v9 as u64)));
	v21 = lt64(splat64(4294967295u64 as u64), v19);
	v22 = and_r(v16, v21);
	v23 = orr_r(v15, v22);
	v24 = bic_r(v16, v23);
	v25 = mul64(v8, splat64(v10 as u64));
	v27 = add64(v25, shl64(v19, (32u64 as u32) % 64));
	v29 = lt64(v27, v25);
	v30 = bic_r(v24, v29);
	return bsl_w(v24, bsl_w(v30, v27, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81512ac59792c70b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v40: R<1>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = v23.wrapping_add(a3.wrapping_mul(776u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 15] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words1(a2)[first(&v36) & 15] as u32);
			v38 = i1794b5914ca40e6b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v25, v13, v37);
			v39 = bsl_w(v36, splat64(v38 as u64), v29);
			v40 = bic_r(v27, v36);
			(v27, v28, v29) = (v40, v36, v39);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `consolidate_encsum_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8156295f3f81f0a9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u64;
	let mut v51: u32;
	let mut v58: u32;
	let mut v56: u32;
	'b3: {
		v3 = k;
		v13 = (cx.fp as u64).wrapping_add(7424);
		v14 = (cx.fp as u64).wrapping_add(14336);
		ie5aef0c15d16c696(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v16 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v23);
		v25 = (cx.fp as u64).wrapping_add(23296);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v24, v20);
		v27 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v30);
		v33 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v33);
		v35 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (cx.fp as u64).wrapping_add(28928);
		i09229bc91a2b5b03(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v34, v13, v39);
		v42 = (cx.fp as u64).wrapping_add(46592);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v40.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v49 = (((v35 as u64)) as *const u64).read_unaligned();
		v51 = (((v49.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v51 != 0u32)) {
			v58 = 0u32;
			break 'b3;
		} else {
			v56 = v47.wrapping_mul(v45).wrapping_mul(6u32);
			v58 = v56;
			break 'b3;
		}
	}
	return v58;
}

/// `merge_sort_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8197c78ead8f08f2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v40: bool;
	v3 = k;
	v12 = (cx.fp as u64).wrapping_add(7424);
	v13 = (cx.fp as u64).wrapping_add(14336);
	ie5aef0c15d16c696(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, a1, a2, false);
	v15 = (cx.fp as u64).wrapping_add(46592);
	core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
	core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
	v19 = (((v13.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v22 = (cx.fp as u64).wrapping_add(21248);
	v23 = a1.wrapping_add(4u64);
	v24 = (((v23 as u64)) as *const u32).read_unaligned();
	v25 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v24);
	v26 = (cx.fp as u64).wrapping_add(23296);
	idef47040e179673a(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v25, v21);
	v28 = (cx.fp as u64).wrapping_add(29696);
	core::ptr::copy((v28 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
	core::ptr::copy((v26 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
	v31 = (((v23 as u64)) as *const u32).read_unaligned();
	v32 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v31);
	v33 = i1a55896e7f2b2002(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v12, v22, a5);
	v35 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v36 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v35);
	v38 = (((a2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v40 = idc8a386de00afdc0(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v19, v36, v38, v32.wrapping_add(432u64));
	return v33;
}

/// `wv_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81ba93e7905a0a14(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32) -> bool {
	let mut v1: R<1>;
	let mut v21: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: bool;
	let mut v36: u32;
	let mut v40: u32;
	let mut v41: bool;
	let mut v44: bool;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: bool;
	let mut v61: bool;
	let mut v51: u32;
	let mut v57: bool;
	let mut v52: i64;
	let mut v53: i64;
	let mut v54: bool;
	let mut v55: bool;
	let mut v65: u32;
	let mut v68: u32;
	let mut v69: bool;
	let mut v74: bool;
	'b3: {
		v1 = k;
		v21 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v21.wrapping_mul(a10).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = ie44c73a2d1fb6cbc(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a1, v28, a11);
		v30 = ica9360b2efac517e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a1, a4, a6, a10, a11, a12);
		v31 = (v30 == a9);
		if v31 {
			v36 = (((a1.wrapping_add(((v29.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v40 = (((a1.wrapping_add(((a8.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v41 = (v36 == v40);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v31;
			break 'b3;
		}
	}
	'b6: {
		v47 = a1.wrapping_add(((a8.wrapping_add(8u32) as u64)));
		v48 = (((v47 as u64)) as *const u32).read_unaligned();
		v49 = (0u32 < v48);
		if v49 {
			v61 = v44;
			break 'b6;
		} else {
			v61 = v49;
			break 'b6;
		}
	}
	'b10: {
		if v61 {
			v51 = 0u32;
			'l9: loop {
				v52 = ie32657fe81770973(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v51);
				v53 = ie32657fe81770973(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a10, v29, v51);
				v54 = (v52 == v53);
				v55 = any(&v1);
				if v55 {
					v65 = v51.wrapping_add(1u32);
					if v55 {
						'b17: {
							v68 = (((v47 as u64)) as *const u32).read_unaligned();
							v69 = (v65 < v68);
							if v69 {
								v74 = v54;
								break 'b17;
							} else {
								v74 = v69;
								break 'b17;
							}
						}
						if v74 {
							v51 = v65;
							continue 'l9;
						} else {
							v57 = v54;
							break 'b10;
						}
					} else {
						v57 = v54;
						break 'b10;
					}
				} else {
					v57 = v54;
					break 'b10;
				}
			}
		} else {
			v57 = v44;
			break 'b10;
		}
	}
	return v57;
}

/// `ch_fn_pattern`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81e3de12b61ed2c1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v48: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v86: u32;
	let mut v118: R<1>;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v122: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v154: u32;
	'b5: {
		v0 = k;
		sta_u32(a5, v0, splat(4294967295u32 as u32));
		v18 = ceq_r(a2, splat(0u32 as u32));
		v19 = and_r(v0, v18);
		v20 = bic_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			v23 = sub_r(a2, splat(1u32 as u32));
			v24 = ibebbcfe7652c3bed(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v20, a0, a1, v23);
			sta_u32(a5, v20, v24);
			v26 = lda_u32(a5, v20);
			v28 = ceq_r(v26, splat(4294967295u32 as u32));
			v29 = and_r(v20, v28);
			v30 = orr_r(v19, v29);
			v31 = bic_r(v20, v30);
			v32 = any(&v31);
			if v32 {
				v37 = lda_u32(a5, v31);
				v38 = i60209e486a40856e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v31, a0, v37);
				v40 = sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32));
				(v43, v44, v45) = (v31, 0u32, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v46 = any(&v43);
						if v46 {
							v58 = clt_r(splat(v44 as u32), v23);
							v59 = and_r(v43, v58);
							v60 = any(&v59);
							if v60 {
								'b16: {
									v66 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v44 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
									v67 = and_r(v59, v66);
									v68 = any(&v67);
									if v68 {
										v73 = and_r(v38, splat(if ((v44 < 2u32)) { u32::MAX } else { 0 }));
										v74 = bic_r(v67, v73);
										v79 = bsl_r(v67, orr_r(v45, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(bsl_r(v74, splat(v44 as u32), splat(1u32.wrapping_sub(v44) as u32)).0[r], vdupq_n_u32(31))))))), v45);
										v82 = v79;
										break 'b16;
									} else {
										v82 = v45;
										break 'b16;
									}
								}
								v83 = bic_r(v59, v30);
								v84 = any(&v83);
								if v84 {
									v86 = v44.wrapping_add(1u32);
									(v43, v44, v45) = (v83, v86, v82);
									continue 'l6;
								} else {
									v48 = v82;
									break 'b11;
								}
							} else {
								v48 = v45;
								break 'b11;
							}
						} else {
							v48 = v45;
							break 'b11;
						}
					}
					v51 = cne_r(and_r(a4, v40), splat(0u32 as u32));
					v52 = and_r(v31, v51);
					v53 = orr_r(v30, v52);
					v54 = bic_r(v31, v53);
					v55 = any(&v54);
					if v55 {
						v89 = and_r(v48, v40);
						v91 = ceq_r(v89, v40);
						v92 = and_r(v54, v91);
						v93 = bsl_r(v92, splat(0u32 as u32), splat(4294967295u32 as u32));
						v94 = orr_r(v53, v92);
						v95 = bic_r(v54, v94);
						v96 = any(&v95);
						if v96 {
							v100 = and_r(v40, mvn_r(v48));
							v103 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
							v108 = orr_r(v103, cne_r(and_r(v100, sub_r(v100, splat(1u32 as u32))), splat(0u32 as u32)));
							v109 = and_r(v95, v108);
							v110 = bsl_r(v109, splat(4294967295u32 as u32), v93);
							v111 = orr_r(v94, v109);
							v112 = bic_r(v95, v111);
							v113 = any(&v112);
							if v113 {
								'b26: {
									if v113 {
										(v118, v119, v120, v121) = (v112, 1u32, v110, v111);
										'l25: loop {
											v122 = lda_u32(a5, v118);
											v123 = 1u32.wrapping_add(v119);
											v125 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v122));
											v130 = lda_u32(add64(a0, cat_w(add_r(v125, splat(4u32.wrapping_mul(v123) as u32)), R([vdupq_n_u32(0); 1]))), v118);
											v131 = cne_r(v130, splat(0u32 as u32));
											v134 = and_r(v131, ceq_r(and_r(v130, splat(15u32 as u32)), v89));
											v140 = and_r(v134, ceq_r(v100, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v130.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(15u32 as u32)).0[r], vdupq_n_u32(31))))))));
											v141 = and_r(v118, v140);
											v142 = bsl_r(v141, splat(v119 as u32), v120);
											v143 = orr_r(v121, v141);
											v144 = bic_r(v118, v143);
											v145 = any(&v144);
											if v145 {
												v154 = v119.wrapping_add(1u32);
												if v145 {
													if ((v154 < 3u32)) {
														(v118, v119, v120, v121) = (v144, v154, v142, v143);
														continue 'l25;
													} else {
														(v147, v148) = (v143, v142);
														break 'b26;
													}
												} else {
													(v147, v148) = (v143, v142);
													break 'b26;
												}
											} else {
												(v147, v148) = (v143, v142);
												break 'b26;
											}
										}
									} else {
										(v147, v148) = (v111, v110);
										break 'b26;
									}
								}
								v149 = bic_r(v112, v147);
								v150 = bsl_r(v149, splat(4294967295u32 as u32), v148);
								v35 = v150;
								break 'b5;
							} else {
								v35 = v110;
								break 'b5;
							}
						} else {
							v35 = v93;
							break 'b5;
						}
					} else {
						v35 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v35 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8249137251e8697e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: u32;
	v1 = k;
	v10 = ifeb2945ae28a2716(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
	v12 = lo::<1, 2>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<1, 2>(v10);
	v14 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, splat(0u32 as u32), 4u32);
	v15 = lo::<1, 2>(v14);
	(v17, v18, v19) = (v1, 1u32, v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(splat(v18 as u32), v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i3fcebc7e08d59c37(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, a0, a1, a2, v12, splat(v18 as u32), 1u32, 2u32, add_r(sub_r(a3, v13), splat(v18 as u32)));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v37 = v18.wrapping_add(1u32);
						(v17, v18, v19) = (v26, v37, v34);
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

/// `clif_tape_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8259c147aea45c79(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
		v11 = (l64(a0)[first(&v0) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 15] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 15] as u64);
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
					v41 = ic3661f555a610605(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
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
				v49 = ic29d81c795428f97(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = iac998899706940dc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `text_ok`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82a16875af7da7d8(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v8 = 0u32;
	v9 = false;
	v10 = fla((cx.fp as u64).wrapping_add(768), 4);
	v12 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v12, |j| (((cx.fp as u64).wrapping_add(768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v15, v16, v17, v18) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v24 = fla((cx.fp as u64).wrapping_add(1024), 4);
				v25 = i9cfd7a22d99963b6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, a0, v10, v24);
				v26 = bsl_r(v15, v25, v16);
				v28 = cne_r(v25, splat(0u32 as u32));
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					v34 = ceq_r(v26, splat(4294967295u32 as u32));
					v35 = and_r(v29, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v17);
					v37 = orr_r(v18, v35);
					v38 = bic_r(v29, v37);
					(v15, v16, v17, v18) = (v38, v26, v36, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v2, v18);
		return bsl_r(v21, splat(if true { u32::MAX } else { 0 }), v17);
	}
}

/// `runs_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83065181902e7d68(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v34: R<2>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v44: R<2>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v19 = lda_u64(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v0);
			v23 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 1]))), v0);
			v26 = cne_r(v23, splat(0u32 as u32));
			v27 = and_r(v0, v26);
			v28 = bic_r(v0, v26);
			v34 = lda_u64(add64(a0, add64(v19, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v27);
			v40 = lda_u32(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v28);
			v42 = bsl_w(v28, sx64(v40), v34);
			v46 = v42;
			break 'b3;
		} else {
			v44 = i157d8000cbf044be(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, a2);
			v46 = v44;
			break 'b3;
		}
	}
	return v46;
}

/// `semi_change_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i838f1129f8951b38(cx: Cx) {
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
	i5e61197338b5c8a7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `order_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8390cac1fb306ccc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v41: bool;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v68: R<2>;
	let mut v70: u64;
	let mut v71: u64;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v126: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<1>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: u64;
	let mut v151: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: bool;
	let mut v162: u32;
	let mut v163: R<1>;
	let mut v165: u32;
	let mut v170: u32;
	v6 = k;
	v41 = false;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7680);
	v54 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v6, v60);
	v62 = bic_r(v6, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v46 == 0u32)) {
				v68 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 16], &v62, 176);
				v70 = (l64(v68)[first(&v62) & 15] as u64);
				v71 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v62, v70);
				if ((v71 != 0u64)) {
					(((v71.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v48)) {
					(v84, v85) = (0u32, splat(if v41 { u32::MAX } else { 0 }));
					'l13: loop {
						'b18: {
							v91 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v62, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v62, ceq_r(v124, R([vdupq_n_u32(0); 1])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v62, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v137 = bic_r(v62, v114);
							if v116 {
								v142 = a1.wrapping_add((((v84.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v84.wrapping_mul(v52) as u64)));
								v146 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 16], &v115, 176);
								v148 = fla((cx.fp as u64).wrapping_add(32512), 144);
								v149 = (l64(v146)[first(&v115) & 15] as u64);
								if39097b8ab2f928b(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v115, v149, v142, v145);
								v151 = (cx.fp as u64).wrapping_add(52224);
								cpy(at((cx.fp as u64).wrapping_add(32512), iota(0), 144), [(v151 as u64); 16], &v115, 144);
								v154 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(32512).wrapping_add(136u64)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
								v155 = bsl_r(v115, v154, v85);
								v157 = (((v142.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v158 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v115, v149, v157);
								v159 = (words1(v155)[first(&v115) & 15] != 0);
								if v159 {
									(v162, v163) = (0u32, v155);
									break 'b27;
								} else {
									(v162, v163) = (1u32, v155);
									break 'b27;
								}
							} else {
								(v162, v163) = (v45, v85);
								break 'b27;
							}
						}
						v165 = (words1(bsl_r(v137, splat(0u32 as u32), splat(v162 as u32)))[first(&v62) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, v92, a3, v165);
						if v63 {
							v170 = v84.wrapping_add(1u32);
							if v63 {
								if ((v170 < v48)) {
									(v84, v85) = (v170, v163);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `px_insert`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i839150ee747cbbc7(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) {
	let mut v0: R<1>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v56: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v78: R<1>;
	let mut v87: u32;
	v0 = k;
	v15 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = lda_u32(add64(a0, cat_w(v15, R([vdupq_n_u32(0); 1]))), v0);
	(v20, v21) = (v0, 0u32);
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(splat(v21 as u32), v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v30 = add_r(v15, splat(4u32 as u32));
					v31 = 5u32.wrapping_mul(v21);
					v37 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(0u32)) as u32)), R([vdupq_n_u32(0); 1]))), v26);
					v39 = cne_r(v37, a2);
					v40 = and_r(v26, v39);
					v41 = bic_r(v26, v40);
					v42 = any(&v41);
					if v42 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 1]))), v41);
						v56 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 1]))), v41);
						v62 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 1]))), v41);
						v63 = i522740938ad2b404(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v41, a3, a4, a2, v50);
						v70 = add64(a0, cat_w(add_r(v62, mul_r(splat(4u32 as u32), and_r(and_r(v63, sub_r(v56, splat(1u32 as u32))), splat(536870911u32 as u32)))), R([vdupq_n_u32(0); 1])));
						v72 = { let a = l64(v70); let xs = words1(add_r(a4, splat(1u32 as u32))); let ys = [0; 16]; let b = bits(&v41); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						v78 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(4u32)) as u32)), R([vdupq_n_u32(0); 1]))), v41);
						sta_u32(add64(a0, cat_w(add_r(v78, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v41, v72);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				if v27 {
					v87 = v21.wrapping_add(1u32);
					(v20, v21) = (v26, v87);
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

/// `wv_ends_here`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83989d6e7c58ca01(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32) -> bool {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v29: bool;
	let mut v27: bool;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v12.wrapping_mul(a2).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = ie44c73a2d1fb6cbc(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, a0, v19, a3);
		v23 = (((a0.wrapping_add(((v20 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (v23 == 6u32);
		if v24 {
			v29 = v24;
			break 'b3;
		} else {
			v27 = (v23 == 8u32);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `extra_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83ea8b95532b6d2c(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v30: R<1>;
	let mut v35: u32;
	let mut v47: R<1>;
	let mut v48: u32;
	let mut v49: u32;
	let mut v42: u8;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: u32;
	let mut v56: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19) = (0u32, a1, v5, v11);
			'l3: loop {
				'b9: {
					v21 = 64u32.wrapping_add(v16.wrapping_mul(16u32));
					v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v24 == 32u32)) {
						v35 = v17.wrapping_sub(1u32);
						if ((v17 == 0u32)) {
							v42 = (((a0.wrapping_add(((v21.wrapping_add(8u32) as u64))) as u64)) as *const u8).read_unaligned();
							v43 = (v42 as u32);
							v44 = orr_r(v18, v1);
							(v47, v48, v49) = (v44, v35, v43);
							break 'b9;
						} else {
							(v47, v48, v49) = (v18, v35, v19);
							break 'b9;
						}
					} else {
						(v47, v48, v49) = (v18, v17, v19);
						break 'b9;
					}
				}
				v50 = bic_r(v1, v47);
				v51 = any(&v50);
				if v51 {
					v53 = v16.wrapping_add(1u32);
					if v51 {
						v56 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v53 < v56)) {
							(v16, v17, v18, v19) = (v53, v48, v47, v49);
							continue 'l3;
						} else {
							(v27, v28, v29) = (v47, v48, v49);
							break 'b4;
						}
					} else {
						(v27, v28, v29) = (v47, v48, v49);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v47, v48, v49);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v5, a1, v11);
			break 'b4;
		}
	}
	v30 = bic_r(v1, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `wave_source_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83ef98d1341c3810(cx: Cx) {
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
	i707049256bb10214(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_runs_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83f82a30fe216fa2(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v6: R<1>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u32;
	let mut v28: u64;
	let mut v24: u8;
	let mut v29: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v45: u32;
	let mut v62: u64;
	let mut v66: u64;
	let mut v51: u64;
	let mut v52: bool;
	let mut v63: u64;
	let mut v64: bool;
	let mut v67: u64;
	let mut v75: u64;
	let mut v54: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v88: u64;
	let mut v86: bool;
	let mut v99: u64;
	let mut v102: u64;
	let mut v103: bool;
	let mut v105: u32;
	'b4: {
		v6 = k;
		v16 = 1103u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v17 = (0u32 < a1);
		if v17 {
			(v19, v20) = (v16, 0u32);
			'l3: loop {
				'b9: {
					v24 = (((a0.wrapping_add(((376u32.wrapping_add(v20) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v24 as u32)) == 1u32)) {
						v45 = 8u32;
						break 'b9;
					} else {
						v45 = 4u32;
						break 'b9;
					}
				}
				v51 = v19.wrapping_add((((v45 as u64)).wrapping_mul(a2))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v52 = any(&v6);
				if v52 {
					v54 = v20.wrapping_add(1u32);
					if v52 {
						if ((v54 < a1)) {
							(v19, v20) = (v51, v54);
							continue 'l3;
						} else {
							v28 = v51;
							break 'b4;
						}
					} else {
						v28 = v51;
						break 'b4;
					}
				} else {
					v28 = v51;
					break 'b4;
				}
			}
		} else {
			v28 = v16;
			break 'b4;
		}
	}
	'b11: {
		v29 = 4u64.wrapping_mul(a2);
		v37 = v28.wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v38 = 2u64.wrapping_mul(a2);
		if ((16u64 < v38)) {
			v62 = 16u64;
			'l10: loop {
				v63 = v62.wrapping_mul(2u64);
				v64 = any(&v6);
				if v64 {
					if ((v63 < v38)) {
						v62 = v63;
						continue 'l10;
					} else {
						v66 = v63;
						break 'b11;
					}
				} else {
					v66 = v63;
					break 'b11;
				}
			}
		} else {
			v66 = 16u64;
			break 'b11;
		}
	}
	'b23: {
		v67 = 4u64.wrapping_mul(v66);
		v75 = v37.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		if v17 {
			(v84, v85) = (0u32, v75);
			'l22: loop {
				'b28: {
					v86 = i46eb5d9c93178902(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v6, a0, v84);
					if v86 {
						v99 = v85.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
						v102 = v99;
						break 'b28;
					} else {
						v102 = v85;
						break 'b28;
					}
				}
				v103 = any(&v6);
				if v103 {
					v105 = v84.wrapping_add(1u32);
					if v103 {
						if ((v105 < a1)) {
							(v84, v85) = (v105, v102);
							continue 'l22;
						} else {
							v88 = v102;
							break 'b23;
						}
					} else {
						v88 = v102;
						break 'b23;
					}
				} else {
					v88 = v102;
					break 'b23;
				}
			}
		} else {
			v88 = v75;
			break 'b23;
		}
	}
	return v88;
}

/// `clif_t_hop`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i840f804e51114fdd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<1> {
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

/// `sk_label_remove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i841adfa69b499063(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v4: R<1>;
	let mut v15: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: u64;
	let mut v68: u64;
	v4 = k;
	v15 = ge64s(a1, splat64((0i64 as i64) as u64));
	v20 = ceq_r(and_r(v15, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 1]));
	v21 = and_r(v4, v20);
	v22 = bic_r(v4, v21);
	v23 = any(&v22);
	if v23 {
		v25 = if0c6b6f72458a80c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v22, a0, a1);
		v26 = a0.wrapping_add(18768u64);
		v29 = add64(splat64(v26 as u64), mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
		v30 = add64(v29, splat64(8u64 as u64));
		v31 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v22, v25), 16);
		v32 = v31;
		v34 = lt64(splat64(a2 as u64), v32);
		v35 = bic_r(v22, v34);
		v36 = bsl_w(v35, v32, splat64(a2 as u64));
		v38 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v22, v25), 16);
		v39 = ne64(v38, a1);
		v42 = orr_r(v39, eq64(v36, splat64(0u64 as u64)));
		v43 = and_r(v22, v42);
		v44 = orr_r(v21, v43);
		v45 = bic_r(v22, v44);
		v46 = any(&v45);
		if v46 {
			v49 = a0.wrapping_add(64u64);
			v51 = mul64(mul64(splat64(2u64 as u64), v32), v36);
			v53 = sub64(v51, mul64(v36, v36));
			v54 = (((v49 as u64)) as *const u64).read_unaligned();
			(((v49 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v54 as u64), v53))[last(&v45)] as u64));
			v57 = v36;
			v58 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v45, v25), 16);
			{ let i = words1(v25); stj_u64(v45, sub64(v58, v57), |j| ((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v62 = eq64(v32, v36);
			v63 = and_r(v45, v62);
			v64 = any(&v63);
			if v64 {
				v67 = a0.wrapping_add(72u64);
				v68 = (((v67 as u64)) as *const u64).read_unaligned();
				(((v67 as u64)) as *mut u64).write_unaligned(v68.wrapping_add(1u64));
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

/// `consolidate_sort`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i842018c6765101d9(cx: Cx) {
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
	i7f0d9ab8a864a620(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `house_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8433f2bfd1ad2320(cx: Cx) {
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
	ic653e6b5b3a5d10c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `po_cols`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84418c2535c1cbd3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v123: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	v1 = k;
	v15 = id14571a94b03db4f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, a0, a1, a2);
	sta_u32(a4, v1, splat(1u32 as u32));
	v17 = fla((cx.fp as u64).wrapping_add(10752), 4);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v20, v21, v22, v23) = (v1, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v42 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(16 * r))));
				v43 = clt_r(v42, v15);
				v44 = v43;
				v45 = and_r(v20, v44);
				v46 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(16 * r))));
				v49 = and_r(v43, clt_r(v46, splat(16u32 as u32)));
				v50 = and_r(v20, v49);
				v51 = any(&v50);
				if v51 {
					'b13: {
						v54 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(16 * r))));
						v55 = fla((cx.fp as u64).wrapping_add(11008), 8);
						v56 = (((cx.fp as u64).wrapping_add(10752).wrapping_add(first(&v50) as u64 * 4)) as *const u32).read_unaligned();
						v57 = i0df53d728654b852(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v50, a0, a1, a2, v56, v55);
						v58 = ceq_r(v57, splat(4u32 as u32));
						v61 = orr_r(v58, ceq_r(v57, splat(5u32 as u32)));
						v62 = and_r(v50, v61);
						v63 = bic_r(v50, v61);
						v64 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(16 * r))));
						v67 = bsl_r(v62, orr_r(v21, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v64.0[r], vdupq_n_u32(31))))))), v21);
						v68 = any(&v63);
						if v68 {
							'b16: {
								v71 = ceq_r(v57, splat(1u32 as u32));
								v72 = v71;
								v73 = and_r(v63, v72);
								v74 = any(&v73);
								if v74 {
									v81 = ld64n((cx.fp as u64).wrapping_add(11008) as u64);
									v82 = i7ac234075ddb026a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v73, a0, a1, v81, a3);
									v83 = bsl_r(v73, v82, v71);
									v86 = v83;
									break 'b16;
								} else {
									v86 = v71;
									break 'b16;
								}
							}
							v87 = v86;
							v88 = and_r(v63, v87);
							v89 = bic_r(v63, v87);
							v90 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(16 * r))));
							v93 = bsl_r(v88, orr_r(v67, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v90.0[r], vdupq_n_u32(31))))))), v67);
							v94 = any(&v89);
							if v94 {
								'b24: {
									v96 = and_r(v89, v72);
									v97 = bic_r(v89, v72);
									v98 = any(&v96);
									if v98 {
										sta_u32(a4, v96, splat(0u32 as u32));
										break 'b24;
									} else {
										break 'b24;
									}
								}
								v105 = ceq_r(v57, splat(6u32 as u32));
								v106 = and_r(v97, v105);
								v107 = bic_r(v97, v105);
								v108 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(16 * r))));
								v111 = bsl_r(v106, orr_r(v22, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v108.0[r], vdupq_n_u32(31))))))), v22);
								v112 = ceq_r(v57, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v107, v113);
								v115 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(16 * r))));
								v119 = and_r(v112, clt_r(add_r(v115, splat(1u32 as u32)), v15));
								v120 = and_r(v107, v119);
								v121 = bsl_r(v120, splat(1u32 as u32), v23);
								(v77, v78, v79) = (v93, v111, v121);
								break 'b13;
							} else {
								(v77, v78, v79) = (v93, v22, v23);
								break 'b13;
							}
						} else {
							(v77, v78, v79) = (v67, v22, v23);
							break 'b13;
						}
					}
					if v51 {
						v123 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(16 * r))));
						{ let i = words1(iota(0)); stj_u32(v50, add_r(v123, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						(v20, v21, v22, v23) = (v50, v77, v78, v79);
						continue 'l1;
					} else {
						(v26, v27, v28) = (v79, v77, v78);
						break 'b6;
					}
				} else {
					(v26, v27, v28) = (v23, v21, v22);
					break 'b6;
				}
			} else {
				(v26, v27, v28) = (v23, v21, v22);
				break 'b6;
			}
		}
		v29 = add64(a0, splat64(180u64 as u64));
		v30 = lda_u32(v29, v1);
		v31 = if33233e8c3b5a6b2(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v1, a0, a1, a2);
		v32 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v1, a0, v30, v31, splat(4u32 as u32));
		v33 = lda_u64(a1, v1);
		v35 = lda_u32(add64(v33, splat64(440u64 as u64)), v1);
		v38 = eq64(v32, cat_w(v35, R([vdupq_n_u32(0); 1])));
		v39 = and_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			'b19: {
				v128 = ceq_r(v26, splat(0u32 as u32));
				v129 = v128;
				v130 = and_r(v39, v129);
				v131 = any(&v130);
				if v131 {
					v134 = lda_u64(a1, v130);
					v135 = lda_u32(v29, v130);
					v136 = if33233e8c3b5a6b2(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v130, a0, a1, a2);
					v137 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v130, a0, v135, v136, splat(5u32 as u32));
					v138 = i81e3de12b61ed2c1(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v130, v134, v137, v15, v27, v28, v17);
					v140 = bsl_r(v130, cne_r(v138, splat(4294967295u32 as u32)), v128);
					v143 = v140;
					break 'b19;
				} else {
					v143 = v128;
					break 'b19;
				}
			}
			v144 = v143;
			v145 = bic_r(v39, v144);
			sta_u32(a4, v39, bsl_r(v145, splat(0u32 as u32), splat(1u32 as u32)));
			return v27;
		} else {
			return v27;
		}
	}
}

/// `layer_kills`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8499cdad2a733b00(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v40: R<1>;
	let mut v45: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: R<1>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v68: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v93: R<1>;
	'b4: {
		v3 = k;
		v16 = i6de0de7815439ef6(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, a0, a1);
		v18 = ceq_r(v16, splat(4294967295u32 as u32));
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v23 = add64(a0, splat64(16u64 as u64));
			v24 = lda_u64(v23, v20);
			v26 = lda_u32(add64(v24, splat64(8u64 as u64)), v20);
			v27 = add64(a0, splat64(8u64 as u64));
			v28 = lda_u64(v27, v20);
			v29 = ibb8375981666d472(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v20, v28, 0u32, v16, splat(5u32 as u32), 0u64);
			v32 = add_r(v26, (lo::<1, 2>(v29)));
			v33 = lda_u64(v27, v20);
			v34 = ibb8375981666d472(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v20, v33, 0u32, v16, splat(3u32 as u32), 0u64);
			v37 = add_r(v32, (lo::<1, 2>(v34)));
			(v42, v43, v44) = (v20, v32, v37);
			'l3: loop {
				'b9: {
					v45 = any(&v42);
					if v45 {
						v53 = clt_r(v43, v44);
						v54 = and_r(v42, v53);
						v55 = any(&v54);
						if v55 {
							'b14: {
								v59 = R(core::array::from_fn(|r| vshlq_u32(add_r(v43, v44).0[r], vdupq_n_s32(-1))));
								v61 = lda_u64(add64(a0, splat64(72u64 as u64)), v54);
								v63 = ne64(v61, splat64(0u64 as u64));
								v64 = and_r(v54, v63);
								v65 = any(&v64);
								if v65 {
									{ let a = l64(v61); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v64); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v71 = lda_u64(v23, v54);
							v72 = ibb8375981666d472(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v54, v71, 0u32, v59, splat(1u32 as u32), 0u64);
							v76 = clt_r((lo::<1, 2>(v72)), a2);
							v77 = and_r(v54, v76);
							v78 = bic_r(v54, v76);
							v80 = bsl_r(v77, add_r(v59, splat(1u32 as u32)), v43);
							v81 = bsl_r(v78, v59, v44);
							v82 = bic_r(v54, v19);
							(v42, v43, v44) = (v82, v80, v81);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b15: {
					v47 = clt_r(v43, v37);
					v48 = v47;
					v49 = and_r(v20, v48);
					v50 = any(&v49);
					if v50 {
						v84 = lda_u64(v23, v49);
						v85 = ibb8375981666d472(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v49, v84, 0u32, v43, splat(1u32 as u32), 0u64);
						v89 = bsl_r(v49, ceq_r((lo::<1, 2>(v85)), a2), v47);
						v92 = v89;
						break 'b15;
					} else {
						v92 = v47;
						break 'b15;
					}
				}
				v93 = bsl_r(v20, v92, splat(if false { u32::MAX } else { 0 }));
				v40 = v93;
				break 'b4;
			}
		} else {
			v40 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v40;
}

/// `key_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i849a8d662f6c1a6a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v36: u64;
	let mut v39: R<2>;
	let mut v42: u32;
	'b4: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			(v19, v20, v21) = (v1, 0u32, splat64(0u64 as u64));
			'l3: loop {
				v22 = any(&v19);
				if v22 {
					v25 = clt_r(splat(v20 as u32), a1);
					v26 = and_r(v19, v25);
					v27 = any(&v26);
					if v27 {
						v33 = lda_u8(add64(a0, splat64(((48u32.wrapping_add(v20) as u64)) as u64)), v26);
						v34 = cat_w(v33, R([vdupq_n_u32(0); 1]));
						v36 = (4u32.wrapping_mul(v20) as u64);
						v39 = bsl_w(v26, orr_r(v21, shl64(v34, (v36 as u32) % 64)), v21);
						if v27 {
							v42 = v20.wrapping_add(1u32);
							(v19, v20, v21) = (v26, v42, v39);
							continue 'l3;
						} else {
							v17 = v39;
							break 'b4;
						}
					} else {
						v17 = v21;
						break 'b4;
					}
				} else {
					v17 = v21;
					break 'b4;
				}
			}
		} else {
			v15 = ia0807a825ebffc3d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, a1);
			v17 = v15;
			break 'b4;
		}
	}
	return v17;
}

/// `chains_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84cf88d942fde3da(cx: Cx) {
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
	ie3e7f67926a00a25(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ix_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84d73ce44863b458(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v21: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	v1 = k;
	v9 = and_r(a2, splat(((!63u32)) as u32));
	v10 = add_r(v9, splat(64u32 as u32));
	v12 = clt_r(v10, a1);
	v13 = bic_r(v1, v12);
	v14 = bsl_r(v13, a1, v10);
	(v16, v17, v18) = (v1, v9, v9);
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v24 = clt_r(v17, v14);
				v25 = and_r(v16, v24);
				v26 = any(&v25);
				if v26 {
					'b9: {
						v29 = cne_r(v17, a2);
						v30 = v29;
						v31 = and_r(v25, v30);
						v32 = any(&v31);
						if v32 {
							v35 = i91073f07a80d7446(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v31, a0, v17, a2);
							v36 = bsl_r(v31, v35, v29);
							v39 = v36;
							break 'b9;
						} else {
							v39 = v29;
							break 'b9;
						}
					}
					v40 = v39;
					v41 = bic_r(v25, v40);
					v44 = bsl_r(v25, add_r(v18, bsl_r(v41, splat(0u32 as u32), splat(1u32 as u32))), v18);
					if v26 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18) = (v25, v46, v44);
						continue 'l1;
					} else {
						v21 = v44;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		return v21;
	}
}

/// `runs_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85083f27229e644e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v11: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v34: bool;
	let mut v40: R<2>;
	'b3: {
		v0 = k;
		v11 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v14 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
		v15 = add_r(splat(376u32 as u32), a2);
		v18 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v21 = cne_r(v18, splat(0u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			sta_u64(add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v22, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v34 = any(&v23);
	if v34 {
		v40 = add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]))));
		sta_u32(v40, v23, (lo::<1, 2>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `consolidate_places_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85126f285ed33049(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v83: R<1>;
	let mut v88: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v99: R<1>;
	let mut v111: R<1>;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v187: R<2>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	v6 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (cx.fp as u64).wrapping_add(7936);
	v56 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v58 = (cx.fp as u64).wrapping_add(80896);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	core::ptr::copy((v56 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v61 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v6, a5, a3, a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v65 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v6, a5, a3, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v53) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v83 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(16u32) as u32), a28);
			v88 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v89 = cge_r(v83, splat(v88 as u32));
			v90 = v89;
			v91 = bic_r(v6, v90);
			v92 = any(&v91);
			if v92 {
				'b8: {
					v95 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v96 = (v95 != 0u32);
					if v96 {
						v111 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v107 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v109 = bsl_r(v91, splat(if ((v107 != 0u32)) { u32::MAX } else { 0 }), splat(if v96 { u32::MAX } else { 0 }));
						v111 = v109;
						break 'b8;
					}
				}
				v112 = bsl_r(v91, v111, v89);
				v99 = v112;
				break 'b7;
			} else {
				v99 = v89;
				break 'b7;
			}
		}
		v100 = v99;
		v101 = and_r(v6, v100);
		v102 = bic_r(v6, v101);
		v103 = any(&v102);
		if v103 {
			'b13: {
				v114 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v115 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i730500f4f1d11f52(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v102, v55, v69, v72, true);
				v117 = fla((cx.fp as u64).wrapping_add(83968), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(83968), &v102, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v102, 216);
				v121 = ld_u64(((cx.fp as u64).wrapping_add(26880).wrapping_add(184u64)) as *const u8, iota(0), 216);
				v123 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v124 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v125 = v69.wrapping_add(4u64);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				v127 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v102, v55, v126);
				v128 = fla((cx.fp as u64).wrapping_add(35840), 64);
				i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v102, v127, v123);
				v130 = fla((cx.fp as u64).wrapping_add(67072), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(67072), &v102, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v102, 64);
				v134 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v135 = (((v125 as u64)) as *const u32).read_unaligned();
				v136 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v102, v55, v135);
				v137 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v139 = (((v69.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v140 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v102, v55, v139);
				v141 = fla((cx.fp as u64).wrapping_add(64000), 64);
				cpyb((cx.fp as u64).wrapping_add(64000), (cx.fp as u64).wrapping_add(33792), &v102, 64);
				v143 = ld_u64(((cx.fp as u64).wrapping_add(64000)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(4u64 as u64)), v102);
				v146 = fla((cx.fp as u64).wrapping_add(41472), 104);
				ifc44fb08a716a83f(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v102, splat64(v140 as u64), v114, v145);
				v148 = fla((cx.fp as u64).wrapping_add(77824), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(77824), &v102, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v102, 104);
				v152 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v154 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
				v156 = lda_u32(add64(v134, splat64(36u64 as u64)), v102);
				v158 = cne_r(v156, splat(0u32 as u32));
				v159 = bic_r(v102, v158);
				v160 = bsl_r(v159, v152, v154);
				v161 = fla((cx.fp as u64).wrapping_add(45056), 288);
				v162 = fla((cx.fp as u64).wrapping_add(54272), 288);
				i5a5705ab8b3b03c6(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v102, v114, splat64(v136 as u64));
				v164 = fla((cx.fp as u64).wrapping_add(89088), 288);
				cpyb((cx.fp as u64).wrapping_add(54272), (cx.fp as u64).wrapping_add(89088), &v102, 288);
				cpyb((cx.fp as u64).wrapping_add(45056), (cx.fp as u64).wrapping_add(54272), &v102, 288);
				v168 = ld_u32(((cx.fp as u64).wrapping_add(54272).wrapping_add(0u64)) as *const u8, iota(0), 288);
				v170 = ld_u32(((cx.fp as u64).wrapping_add(54272).wrapping_add(32u64)) as *const u8, iota(0), 288);
				v171 = ic3e1e94f4623193a(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v102, v121);
				cpyb((cx.fp as u64).wrapping_add(64000), (cx.fp as u64).wrapping_add(33792), &v102, 64);
				v173 = ld_u64(((cx.fp as u64).wrapping_add(64000)) as *const u8, iota(0), 64);
				v175 = lda_u32(add64(v173, splat64(4u64 as u64)), v102);
				v178 = clt_r(v83, mul_r(v171, v175));
				v179 = and_r(v102, v178);
				v180 = any(&v179);
				if v180 {
					i6288989c1e1d58bb(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v179, v114, splat64(v136 as u64), v161, v83);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64).wrapping_add(64000), (cx.fp as u64).wrapping_add(33792), &v102, 64);
				v187 = ld_u64(((cx.fp as u64).wrapping_add(64000)) as *const u8, iota(0), 64);
				v189 = lda_u32(add64(v187, splat64(0u64 as u64)), v102);
				v191 = clt_r(v83, v189);
				v192 = and_r(v102, v191);
				v193 = any(&v192);
				if v193 {
					ie0709f4d31fddab2(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v192, v114, v124, splat64(v136 as u64), v83);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v201 = clt_r(v83, mul_r(v168, add_r(v170, splat(1u32 as u32))));
			v202 = and_r(v102, v201);
			v203 = any(&v202);
			if v203 {
				i801344c7fc94bcda(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v202, splat64(v136 as u64), v137, v161, v160, v83);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_ours`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i851cf85990411c7e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: u32;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v46: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u32;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	'b5: {
		v1 = k;
		v13 = a2.wrapping_add(324u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v14 as u32), a3), splat(0u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v18), 1);
		v23 = ceq_r(v21, splat(4294967295u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = (((v13 as u64)) as *const u32).read_unaligned();
				v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v28 as u32), a3), splat(0u32 as u32))));
				v35 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v25, v32), 1);
				v36 = i390a73179e845c56(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, v35, a4);
				v37 = (a5 == 6u32);
				if v37 {
					v46 = splat(if v37 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v43 = i5b43cad45b912764(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, v36);
					v44 = cne_r(v43, splat(a5 as u32));
					v46 = v44;
					break 'b6;
				}
			}
			'b9: {
				v47 = v46;
				v48 = bic_r(v25, v47);
				v49 = any(&v48);
				if v49 {
					v51 = (((v13 as u64)) as *const u32).read_unaligned();
					v55 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v51 as u32), a3), splat(0u32 as u32))));
					v58 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v48, v55), 1);
					v59 = idd0228e56226f6a4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v48, a0, a1, v58);
					v61 = bsl_r(v48, ceq_r(v59, R([vdupq_n_u32(0); 1])), v46);
					v64 = v61;
					break 'b9;
				} else {
					v64 = v46;
					break 'b9;
				}
			}
			v65 = v64;
			v66 = and_r(v25, v65);
			v67 = orr_r(v24, v66);
			v68 = bic_r(v25, v67);
			v69 = bsl_r(v68, v36, splat(4294967295u32 as u32));
			v40 = v69;
			break 'b5;
		} else {
			v40 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v40;
}

/// `plan_lines_fold_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i856f2cd64454087a(cx: Cx) {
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
	icd5de44578d301ef(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `key_len`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8577ce6ea46f0191(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v25: R<1>;
	let mut v17: R<2>;
	let mut v23: R<1>;
	'b3: {
		v1 = k;
		if ((a1 == 4294967295u32)) {
			v12 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
			v14 = lda_u32(add64(v12, splat64(0u64 as u64)), v1);
			v25 = v14;
			break 'b3;
		} else {
			v17 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
			v23 = lda_u32(add64(v17, splat64(((64u32.wrapping_add(a1.wrapping_mul(16u32)).wrapping_add(4u32) as u64)) as u64)), v1);
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `docs_of_docs_of_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85941888d6f0aff0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 15] as u64);
				v61 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

