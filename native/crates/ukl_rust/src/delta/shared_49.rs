//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `part_at`, called.
pub(super) unsafe fn ia06bf9be81d9b53b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v0: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<2>;
	let mut v15: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v25: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	v0 = k;
	v7 = fla((cx.fp as u64).wrapping_add(2304), 24);
	v8 = lda_u64(a0, v0);
	v9 = add64(a0, splat64(56u64 as u64));
	v10 = lda_u32(v9, v0);
	v15 = lda_u32(add64(v8, cat_w(add_r(v10, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v0);
	{ let i = words2(iota(0)); stj_u32(v0, v15, |j| (((cx.fp as u64).wrapping_add(2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(2308), 24);
	v18 = lda_u64(a0, v0);
	v19 = lda_u32(v9, v0);
	v25 = lda_u32(add64(v18, cat_w(add_r(v19, mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	{ let i = words2(iota(0)); stj_u32(v0, v25, |j| (((cx.fp as u64).wrapping_add(2308)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(2312), 24);
	v28 = lda_u64(a0, v0);
	v29 = add64(a0, splat64(48u64 as u64));
	v30 = lda_u32(v29, v0);
	v31 = ld_u32(((cx.fp as u64).wrapping_add(2304)) as *const u8, iota(0), 24);
	v36 = lda_u32(add64(v28, cat_w(add_r(v30, mul_r(splat(4u32 as u32), v31)), R([vdupq_n_u32(0); 2]))), v0);
	{ let i = words2(iota(0)); stj_u32(v0, v36, |j| (((cx.fp as u64).wrapping_add(2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(2316), 24);
	v39 = lda_u64(a0, v0);
	v40 = lda_u32(v29, v0);
	v41 = ld_u32(((cx.fp as u64).wrapping_add(2308)) as *const u8, iota(0), 24);
	v46 = lda_u32(add64(v39, cat_w(add_r(v40, mul_r(splat(4u32 as u32), v41)), R([vdupq_n_u32(0); 2]))), v0);
	v47 = ld_u32(((cx.fp as u64).wrapping_add(2312)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u32(v0, sub_r(v46, v47), |j| (((cx.fp as u64).wrapping_add(2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v50 = fla((cx.fp as u64).wrapping_add(2320), 24);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(2308)) as *const u8, iota(0), 24);
	v52 = ld_u32(((cx.fp as u64).wrapping_add(2304)) as *const u8, iota(0), 24);
	v53 = sub_r(v51, v52);
	v54 = ld_u32(((cx.fp as u64).wrapping_add(2316)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u32(v0, sub_r(v53, v54), |j| (((cx.fp as u64).wrapping_add(2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v57 = fla((cx.fp as u64).wrapping_add(2324), 24);
	v58 = ld_u32(((cx.fp as u64).wrapping_add(2304)) as *const u8, iota(0), 24);
	v59 = ld_u32(((cx.fp as u64).wrapping_add(2312)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u32(v0, sub_r(v58, v59), |j| (((cx.fp as u64).wrapping_add(2324)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(3072), 24);
	cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(2304), &v0, 24);
	return ;
}

/// `phase_kill`, called.
pub(super) unsafe fn ia0815d452a9d9aae(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v107: R<4>;
	let mut v109: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	v2 = k;
	v18 = (l64(a0)[first(&v2) & 7] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v2, v20);
	v22 = (l64(a1)[first(&v2) & 7] as u64);
	v24 = eq64(a1, splat64(v22 as u64));
	v25 = bic_r(v2, v24);
	v26 = orr_r(v21, v25);
	v27 = any(&v26);
	if v27 {
		'b5: {
			v29 = lda_u64(a1, v2);
			v31 = lda_u32(add64(a1, splat64(36u64 as u64)), v2);
			v32 = mul_r(splat(4u32 as u32), a2);
			v36 = lda_u32(add64(v29, cat_w(add_r(v31, v32), R([vdupq_n_u32(0); 2]))), v2);
			v38 = lda_u32(add64(a0, splat64(208u64 as u64)), v2);
			v39 = (words2(v38)[first(&v2) & 7] as u32);
			v40 = i6d7d507c2086f68a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v2, a0, v39, v36);
			v41 = lda_u64(a1, v2);
			v43 = lda_u32(add64(a1, splat64(40u64 as u64)), v2);
			v47 = lda_u32(add64(v41, cat_w(add_r(v43, v32), R([vdupq_n_u32(0); 2]))), v2);
			v48 = cne_r(v47, splat(1u32 as u32));
			v51 = and_r(v48, ceq_r(v40, splat(4294967295u32 as u32)));
			v52 = and_r(v2, v51);
			v53 = any(&v52);
			if v53 {
				v57 = lda_u64(a1, v52);
				{ let a = l64(add64(v57, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(2u32 as u32)); let b = bits(&v52); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			v62 = ceq_r(v48, R([vdupq_n_u32(0); 2]));
			v65 = and_r(v62, cne_r(v40, splat(4294967295u32 as u32)));
			v66 = and_r(v2, v65);
			v67 = any(&v66);
			if v67 {
				v69 = lda_u64(a1, v66);
				{ let a = l64(add64(v69, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(3u32 as u32)); let b = bits(&v66); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				break 'b8;
			} else {
				break 'b8;
			}
		}
		'b11: {
			v74 = v62;
			v75 = and_r(v2, v74);
			v77 = lda_u64(add64(a0, splat64(176u64 as u64)), v75);
			v79 = and_r(v62, ne64(v77, splat64(0u64 as u64)));
			v80 = v79;
			v81 = and_r(v2, v80);
			v83 = lda_u64(add64(a0, splat64(184u64 as u64)), v81);
			v85 = lda_u32(add64(v83, splat64(8u64 as u64)), v81);
			v87 = and_r(v79, cne_r(v85, splat(0u32 as u32)));
			v88 = v87;
			v89 = and_r(v2, v88);
			v90 = any(&v89);
			if v90 {
				v92 = i142dcef0c825c3d8(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v89, a0, a1, a2);
				v94 = bsl_r(v89, ceq_r(v92, R([vdupq_n_u32(0); 2])), v87);
				v97 = v94;
				break 'b11;
			} else {
				v97 = v87;
				break 'b11;
			}
		}
		'b14: {
			v98 = v97;
			v99 = and_r(v2, v98);
			v100 = any(&v99);
			if v100 {
				v102 = lda_u64(a1, v99);
				{ let a = l64(add64(v102, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(4u32 as u32)); let b = bits(&v99); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				break 'b14;
			} else {
				break 'b14;
			}
		}
		v107 = lda_u64(a1, v2);
		v109 = lda_u32(add64(a1, splat64(44u64 as u64)), v2);
		v112 = add64(v107, cat_w(add_r(v109, v32), R([vdupq_n_u32(0); 2])));
		v113 = v48;
		v114 = bic_r(v2, v113);
		sta_u32(v112, v2, bsl_r(v114, splat(4294967295u32 as u32), v40));
		return ;
	} else {
		i06479e2481c00162(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, v22, a2);
		return ;
	}
}

/// `ch_next_step`, called.
pub(super) unsafe fn ia0867e30c7c0f04f(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: bool, a4: i64, a5: i64) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v27: R<2>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v51: R<4>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v15 == 4294967295u32)) {
			v27 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v19 = fla((cx.fp as u64).wrapping_add(8960), 368);
			v20 = fla((cx.fp as u64).wrapping_add(20736), 368);
			i16fc5ea172d86596(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, a0, v15, 0u32, a1, 1u32, a2);
			v22 = fla((cx.fp as u64).wrapping_add(64512), 368);
			cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(64512), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20736), &v1, 368);
			v25 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, v19);
			(v29, v30, v31, v32, v33) = (v1, v25, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v34 = any(&v29);
				if v34 {
					v37 = cne_r(v30, splat(4294967295u32 as u32));
					v38 = and_r(v29, v37);
					v39 = any(&v38);
					if v39 {
						'b11: {
							v42 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, a0, v15, v30);
							v43 = fla((cx.fp as u64).wrapping_add(40192), 80);
							ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, a0, v42);
							v45 = fla((cx.fp as u64).wrapping_add(52224), 80);
							cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v38, 80);
							v47 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, v43, v30, splat(2u32 as u32));
							v48 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, a0, v15, v30);
							ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, a0, v48);
							cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v38, 80);
							v51 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, v43, v30, splat(3u32 as u32));
							v52 = (!a3);
							if v52 {
								v55 = lt64s(splat64(a4 as u64), v47);
								v56 = eq64(splat64(a4 as u64), v47);
								v61 = bsl_r(v38, ceq_r(orr_r(v55, and_r(v56, lt64s(splat64(a5 as u64), v51))), R([vdupq_n_u32(0); 2])), splat(if v52 { u32::MAX } else { 0 }));
								v64 = v61;
								break 'b11;
							} else {
								v64 = splat(if v52 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v65 = v64;
							v66 = and_r(v38, v65);
							v67 = bic_r(v38, v66);
							v68 = any(&v67);
							if v68 {
								'b17: {
									v70 = ceq_r(v31, splat(4294967295u32 as u32));
									v71 = v70;
									v72 = bic_r(v67, v71);
									v73 = any(&v72);
									if v73 {
										v80 = lt64s(v47, v32);
										v81 = eq64(v47, v32);
										v85 = bsl_r(v72, orr_r(v80, and_r(v81, lt64s(v51, v33))), v70);
										v88 = v85;
										break 'b17;
									} else {
										v88 = v70;
										break 'b17;
									}
								}
								v89 = v88;
								v90 = and_r(v67, v89);
								v91 = bsl_r(v90, v30, v31);
								v92 = bsl_w(v90, v47, v32);
								v93 = bsl_w(v90, v51, v33);
								(v76, v77, v78) = (v91, v92, v93);
								break 'b16;
							} else {
								(v76, v77, v78) = (v31, v32, v33);
								break 'b16;
							}
						}
						if v39 {
							v95 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, v19);
							v96 = bsl_r(v38, v95, v30);
							(v29, v30, v31, v32, v33) = (v38, v96, v76, v77, v78);
							continue 'l4;
						} else {
							v27 = v76;
							break 'b3;
						}
					} else {
						v27 = v31;
						break 'b3;
					}
				} else {
					v27 = v31;
					break 'b3;
				}
			}
		}
	}
	return v27;
}

/// `plan_order_order`'s chunk of every lane.
pub(super) unsafe fn ia0bcae6b2a1c2686(cx: Cx) {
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
	if6faa933e7789b2d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_run_bucket`, called.
pub(super) unsafe fn ia0eff0ef54cd30fc(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v41: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v39: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v48: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v104: bool;
	let mut v93: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v106: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v108: R<2>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v134: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v163: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v176: R<2>;
	'b3: {
		v2 = k;
		v24 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v30 = (((v24.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
		if ((v30 == 0u32)) {
			v41 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v34 = iebc7af6948950cc6(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v2, v28, a1);
			v36 = 328u32.wrapping_add(4u32.wrapping_mul(v30));
			v39 = (((v26.wrapping_add(((v36 as u64))) as u64)) as *const u32).read_unaligned();
			(v43, v44, v45) = (v2, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l4: loop {
				'b9: {
					v46 = any(&v43);
					if v46 {
						v55 = clt_r(v44, splat(v39 as u32));
						v58 = and_r(v55, ceq_r(v45, splat(4294967295u32 as u32)));
						v59 = and_r(v43, v58);
						v60 = any(&v59);
						if v60 {
							'b14: {
								v63 = v36.wrapping_add(4u32);
								v64 = mul_r(splat(5u32 as u32), v44);
								v67 = add_r(splat(v63 as u32), mul_r(splat(4u32 as u32), add_r(v64, splat(0u32 as u32))));
								v70 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v59, v67), 1);
								v71 = ceq_r(v70, a2);
								v72 = v71;
								v73 = and_r(v59, v72);
								v74 = any(&v73);
								if v74 {
									v79 = add_r(splat(v63 as u32), mul_r(splat(4u32 as u32), add_r(v64, splat(1u32 as u32))));
									v82 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v73, v79), 1);
									v84 = bsl_r(v73, ceq_r(v82, v34), v71);
									v87 = v84;
									break 'b14;
								} else {
									v87 = v71;
									break 'b14;
								}
							}
							v88 = v87;
							v89 = and_r(v59, v88);
							v90 = bsl_r(v89, v44, v45);
							if v60 {
								v93 = bsl_r(v59, add_r(v44, splat(1u32 as u32)), v44);
								(v43, v44, v45) = (v59, v93, v90);
								continue 'l4;
							} else {
								v48 = v90;
								break 'b9;
							}
						} else {
							v48 = v45;
							break 'b9;
						}
					} else {
						v48 = v45;
						break 'b9;
					}
				}
				v50 = ceq_r(v48, splat(4294967295u32 as u32));
				v51 = and_r(v2, v50);
				v52 = bic_r(v2, v51);
				v53 = any(&v52);
				if v53 {
					v98 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
					(v101, v102, v103) = (v52, splat(0u32 as u32), v98);
					'l15: loop {
						'b22: {
							v104 = any(&v101);
							if v104 {
								v136 = add_r(a1, splat(8u32 as u32));
								v139 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v101, v136), 1);
								v141 = clt_r(v102, v139);
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									'b25: {
										v149 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v102.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
										v150 = and_r(v142, v149);
										v151 = any(&v150);
										if v151 {
											v158 = i1376e2de3d476374(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v150, a0, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v102)))));
											v159 = v158;
											v163 = bsl_r(v150, mul_r(eor_r(v103, (lo::<2, 4>(v159))), splat(2246822519u32 as u32)), v103);
											v168 = bsl_r(v150, mul_r(eor_r(v163, (lo::<2, 4>(shr64(v159, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v103);
											v171 = v168;
											break 'b25;
										} else {
											v171 = v103;
											break 'b25;
										}
									}
									v172 = bic_r(v142, v51);
									v173 = any(&v172);
									if v173 {
										v176 = bsl_r(v172, add_r(v102, splat(1u32 as u32)), v102);
										(v101, v102, v103) = (v172, v176, v171);
										continue 'l15;
									} else {
										v106 = v171;
										break 'b22;
									}
								} else {
									v106 = v103;
									break 'b22;
								}
							} else {
								v106 = v103;
								break 'b22;
							}
						}
						v108 = eor_r(v106, R(core::array::from_fn(|r| vshlq_u32(v106.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
						v109 = v36.wrapping_add(4u32);
						v110 = mul_r(splat(5u32 as u32), v48);
						v113 = add_r(splat(v109 as u32), mul_r(splat(4u32 as u32), add_r(v110, splat(4u32 as u32))));
						v116 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v52, v113), 1);
						(((a3 as u64)) as *mut u32).write_unaligned((words2(v116)[last(&v52)] as u32));
						v120 = add_r(splat(v109 as u32), mul_r(splat(4u32 as u32), add_r(v110, splat(3u32 as u32))));
						v123 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v52, v120), 1);
						v126 = add_r(splat(v109 as u32), mul_r(splat(4u32 as u32), add_r(v110, splat(2u32 as u32))));
						v129 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v52, v126), 1);
						v134 = bsl_r(v52, add_r(v123, mul_r(splat(4u32 as u32), and_r(v108, sub_r(v129, splat(1u32 as u32))))), splat(4294967295u32 as u32));
						v41 = v134;
						break 'b3;
					}
				} else {
					v41 = splat(4294967295u32 as u32);
					break 'b3;
				}
			}
		}
	}
	return v41;
}

/// `wv_settled`, called.
pub(super) unsafe fn ia0f7e05dc79ddf6e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32, a4: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v91: R<2>;
	'b5: {
		v0 = k;
		v13 = 0u32;
		v18 = mul_r(splat(8u32 as u32), a2);
		v21 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(0u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v21), 1);
		v28 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v24), splat(4u32 as u32))));
		v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
		v34 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(5u32 as u32))));
		v37 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v34), 1);
		v38 = ceq_r(v31, splat(4294967295u32 as u32));
		v39 = v38;
		v40 = bic_r(v0, v39);
		v44 = orr_r(v38, cne_r(R(core::array::from_fn(|r| vshlq_u32(v31.0[r], vdupq_n_s32(-3)))), splat(a3 as u32)));
		v45 = and_r(v0, v44);
		v46 = bic_r(v0, v45);
		v47 = any(&v46);
		if v47 {
			'b6: {
				if ((a4 == 4u32)) {
					v54 = ceq_r(v37, splat(5u32 as u32));
					v56 = orr_r(v54, ceq_r(v37, splat(6u32 as u32)));
					v59 = and_r(orr_r(v56, ceq_r(v37, splat(7u32 as u32))), splat(1));
					v63 = v59;
					break 'b6;
				} else {
					'b11: {
						v61 = (a4 == 3u32);
						if v61 {
							v70 = ceq_r(v37, splat(0u32 as u32));
							v73 = v70;
							break 'b11;
						} else {
							v73 = splat(if v61 { u32::MAX } else { 0 });
							break 'b11;
						}
					}
					v74 = v73;
					v75 = and_r(v46, v74);
					v78 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
					v81 = ld_u32(base_on(&v75, 0u64.wrapping_add((a1 as u64))), ix_on(v75, v78), 1);
					v84 = and_r(and_r(v73, ceq_r(v81, splat(0u32 as u32))), splat(1));
					v63 = v84;
					break 'b6;
				}
			}
			'b12: {
				v65 = cne_r(v63, R([vdupq_n_u32(0); 2]));
				v66 = and_r(v46, v65);
				v67 = bic_r(v46, v65);
				v68 = any(&v66);
				if v68 {
					v86 = and_r(v31, splat(7));
					v89 = v86;
					break 'b12;
				} else {
					v89 = splat(v13 as u32);
					break 'b12;
				}
			}
			v91 = bsl_r(v46, bsl_r(v67, splat(4294967295u32 as u32), v89), splat(4294967295u32 as u32));
			v52 = v91;
			break 'b5;
		} else {
			v52 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v52;
}

/// `wave_head_write`'s chunk of every lane.
pub(super) unsafe fn ia0fe07d9a9a383c4(cx: Cx) {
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
	id7d052388bd9c849(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `kept_of`, called.
pub(super) unsafe fn ia12fd60ddd1f8a0c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<4>, a5: R<2>, a6: u64, a7: R<2>, a8: u64, a9: R<2>, a10: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v37: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v65: R<2>;
	let mut v69: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v71: u32;
	let mut v81: R<2>;
	let mut v83: u64;
	let mut v84: R<2>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v97: u32;
	let mut v117: R<2>;
	let mut v124: R<2>;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = (((a1 as u64)) as *const u32).read_unaligned();
	v24 = fla((cx.fp as u64).wrapping_add(8192), 368);
	v25 = fla((cx.fp as u64).wrapping_add(19968), 368);
	i0291ad1482718732(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, a0, v22, a2, a4);
	v27 = fla((cx.fp as u64).wrapping_add(63488), 368);
	cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v2, 368);
	cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v2, 368);
	v30 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, v24);
	(v32, v33, v34) = (v2, v30, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v35 = any(&v32);
			if v35 {
				v40 = cne_r(v33, splat(4294967295u32 as u32));
				v41 = and_r(v32, v40);
				v42 = any(&v41);
				if v42 {
					'b9: {
						v45 = id22d9cdad8cf4eb8(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v41, a0, v23, v33);
						v46 = v45;
						v47 = and_r(v41, v46);
						v48 = any(&v47);
						if v48 {
							v51 = id22d9cdad8cf4eb8(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, a0, v22, v33);
							v52 = bsl_r(v47, v51, v45);
							v55 = v52;
							break 'b9;
						} else {
							v55 = v45;
							break 'b9;
						}
					}
					'b14: {
						v57 = ceq_r(v55, R([vdupq_n_u32(0); 2]));
						v58 = and_r(v41, v57);
						v59 = bic_r(v41, v58);
						v60 = any(&v59);
						if v60 {
							'b17: {
								if ((a6 != 0u64)) {
									'b22: {
										if v60 {
											if ((0u32 < a3)) {
												v71 = 0u32;
												'l25: loop {
													v72 = add_r(a7, v34);
													v73 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v59, a0, v22, v33);
													v74 = fla((cx.fp as u64).wrapping_add(39680), 80);
													ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v59, a0, v73);
													v76 = fla((cx.fp as u64).wrapping_add(51712), 80);
													cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51712), &v59, 80);
													v78 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v59, v74, v33, splat(v71 as u32));
													i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v59, a6, v72, v71, v78);
													if v60 {
														v97 = v71.wrapping_add(1u32);
														if v60 {
															if ((v97 < a3)) {
																v71 = v97;
																continue 'l25;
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
											} else {
												break 'b22;
											}
										} else {
											break 'b22;
										}
									}
									v81 = add_r(a7, v34);
									v83 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v84 = mul_r(splat(4u32 as u32), v81);
									{ let i = words2(v84); stj_u32(v59, a5, |j| ((0u64.wrapping_add((v83 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i3b3e4f5c4b8c163e(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v59, a6, v81, a5);
									break 'b17;
								} else {
									break 'b17;
								}
							}
							'b26: {
								v69 = (a8 != 0u64);
								if v69 {
									v107 = bsl_r(v59, ceq_r(a5, splat(a10 as u32)), splat(if v69 { u32::MAX } else { 0 }));
									v110 = v107;
									break 'b26;
								} else {
									v110 = splat(if v69 { u32::MAX } else { 0 });
									break 'b26;
								}
							}
							'b33: {
								v111 = v110;
								v112 = and_r(v59, v111);
								v113 = any(&v112);
								if v113 {
									v117 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(a9, v34)));
									{ let i = words2(v117); stj_u64(v112, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b33;
								} else {
									break 'b33;
								}
							}
							v124 = bsl_r(v59, add_r(v34, splat(1u32 as u32)), v34);
							v65 = v124;
							break 'b14;
						} else {
							v65 = v34;
							break 'b14;
						}
					}
					if v42 {
						v126 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v41, v24);
						v127 = bsl_r(v41, v126, v33);
						(v32, v33, v34) = (v41, v127, v65);
						continue 'l1;
					} else {
						v37 = v65;
						break 'b6;
					}
				} else {
					v37 = v34;
					break 'b6;
				}
			} else {
				v37 = v34;
				break 'b6;
			}
		}
		return v37;
	}
}

/// `wv_rhead`, called.
pub(super) unsafe fn ia13a88043d93b9b8(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v12: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v58: bool;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v12 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = (cx.fp as u64).wrapping_add(10240);
				core::ptr::copy((v43 as u64) as *const u8, (v44 as u64) as *mut u8, 48);
				v46 = (cx.fp as u64).wrapping_add(10272);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = (v47 <= 1u32);
				if v48 {
					v58 = v48;
					break 'b9;
				} else {
					v54 = (cx.fp as u64).wrapping_add(10276);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					v56 = (v55 == 2u32);
					v58 = v56;
					break 'b9;
				}
			}
			'b12: {
				v60 = splat(if ((!v58)) { u32::MAX } else { 0 });
				v61 = and_r(v40, v60);
				v62 = any(&v61);
				if v62 {
					v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
					v69 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v61, v66), 1);
					v70 = bsl_r(v61, v69, v39);
					v71 = orr_r(v38, v61);
					(v74, v75) = (v71, v70);
					break 'b12;
				} else {
					(v74, v75) = (v38, v39);
					break 'b12;
				}
			}
			v76 = bic_r(v40, v74);
			v77 = any(&v76);
			if v77 {
				v79 = i621eb1366089a0b3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v76, v17, a1, a2, a3);
				v80 = bsl_r(v76, v79, v75);
				v51 = v80;
				break 'b8;
			} else {
				v51 = v75;
				break 'b8;
			}
		} else {
			v51 = v39;
			break 'b8;
		}
	}
	return v51;
}

/// `clif_bloom_hash`, called.
pub(super) unsafe fn ia185c6e68c528fa5(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v9: u32;
	let mut v11: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u64;
	v9 = (a2 as u32);
	v11 = (a2.wrapping_shr(32u64 as u32) as u32);
	v14 = (v9 ^ v11.wrapping_mul(((18446744072069020081u64 as u32))));
	v16 = (v14 ^ v14.wrapping_shr(16u32 as u32));
	v18 = v16.wrapping_mul(((18446744071661406827u64 as u32)));
	v20 = (v18 ^ v18.wrapping_shr(13u32 as u32));
	v22 = v20.wrapping_mul(((18446744072681074229u64 as u32)));
	v24 = (v22 ^ v22.wrapping_shr(16u32 as u32));
	v25 = v24.wrapping_mul(668265263u32);
	v27 = (v25 ^ v25.wrapping_shr(15u32 as u32));
	v28 = (v24 as u64);
	return (((((v27 as u64)).wrapping_shl(32u64 as u32)) | v28));
}

/// `po_holds`, called.
pub(super) unsafe fn ia186110f0eaecb22(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v11: bool;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v31: R<4>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v22: R<2>;
	let mut v50: R<2>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v11 = false;
	v12 = idf54cab85b659963(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, a0, a1, splat(a2 as u32));
	(v14, v15, v16, v17) = (v3, splat(0u32 as u32), splat(if v11 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(v15, v12);
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = fla((cx.fp as u64).wrapping_add(9984), 8);
					{ let i = words2(iota(0)); stj_u64(v27, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(9984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v33 = (words2(v15)[first(&v27) & 7] as u32);
					v34 = i49b7896d8f5301cf(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v27, a0, a1, splat(a2 as u32), v33, v31);
					v35 = ceq_r(v34, splat(1u32 as u32));
					v36 = v35;
					v37 = and_r(v27, v36);
					v38 = ld64n((cx.fp as u64).wrapping_add(9984) as u64);
					v41 = and_r(v35, eq64(v38, a3));
					v42 = and_r(v27, v41);
					v43 = bsl_r(v42, splat(if true { u32::MAX } else { 0 }), v16);
					v44 = orr_r(v17, v42);
					v45 = bic_r(v27, v44);
					v46 = any(&v45);
					if v46 {
						v50 = bsl_r(v45, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16, v17) = (v45, v50, v43, v44);
						continue 'l1;
					} else {
						(v20, v21) = (v44, v43);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v3, v20);
		return bsl_r(v22, splat(if false { u32::MAX } else { 0 }), v21);
	}
}

/// `src_place`, called.
pub(super) unsafe fn ia190b81cdea7c9b2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v49: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v72: R<2>;
	let mut v77: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v111: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v81: R<2>;
	'b4: {
		v0 = k;
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = (l64(a1)[first(&v0) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = mul_r(a4, splat(16u32 as u32));
			v25 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(v23); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v23);
			v27 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(a4); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), a4);
			v32 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 2]))), v0);
			v34 = add_r(v25, sub_r(a5, v27));
			v37 = clt_r(sub_r(a3, v25), v23);
			v38 = bic_r(v0, v37);
			v40 = bsl_r(v38, add_r(v25, v23), a3);
			(v46, v47, v48) = (v0, v25, v34);
			'l3: loop {
				v49 = any(&v46);
				if v49 {
					v52 = clt_r(v47, v40);
					v53 = and_r(v46, v52);
					v54 = any(&v53);
					if v54 {
						'b12: {
							v58 = ceq_r(v47, v27);
							v59 = and_r(v53, v58);
							v60 = bic_r(v53, v59);
							v61 = any(&v60);
							if v61 {
								v66 = clt_r(sub_r(v40, v47), a4);
								v67 = bic_r(v60, v66);
								v69 = bsl_r(v67, add_r(v47, a4), v40);
								(v74, v75, v76) = (v60, v47, v69);
								'l11: loop {
									'b19: {
										v77 = any(&v74);
										if v77 {
											v84 = clt_r(v75, v76);
											v85 = and_r(v74, v84);
											v86 = any(&v85);
											if v86 {
												v90 = R(core::array::from_fn(|r| vshlq_u32(add_r(v75, v76).0[r], vdupq_n_s32(-1))));
												v95 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v90)), R([vdupq_n_u32(0); 2]))), v85);
												v96 = ic0cf6cca5b0e6f4e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v85, a0, v95, v32);
												v97 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v96.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v98 = ceq_r(v96, splat((0i64 as i32) as u32));
												v102 = orr_r(v97, and_r(v98, clt_r(v95, v32)));
												v103 = and_r(v85, v102);
												v104 = bic_r(v85, v102);
												v106 = bsl_r(v103, add_r(v90, splat(1u32 as u32)), v75);
												v107 = bsl_r(v104, v90, v76);
												(v74, v75, v76) = (v85, v106, v107);
												continue 'l11;
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v81 = bsl_r(v60, add_r(v48, sub_r(v75, v47)), v48);
									v72 = v81;
									break 'b12;
								}
							} else {
								v72 = v48;
								break 'b12;
							}
						}
						if v54 {
							v111 = bsl_r(v53, add_r(v47, a4), v47);
							(v46, v47, v48) = (v53, v111, v72);
							continue 'l3;
						} else {
							v44 = v72;
							break 'b4;
						}
					} else {
						v44 = v48;
						break 'b4;
					}
				} else {
					v44 = v48;
					break 'b4;
				}
			}
		} else {
			v42 = i8cd18b0184da294d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, v16, a2, a3, a4, a5);
			v44 = v42;
			break 'b4;
		}
	}
	return v44;
}

/// `uglycl_gate_run`'s chunk of every lane.
pub(super) unsafe fn ia1918954116faf15(cx: Cx) {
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
	i5e6e5c119c6cc815(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_put`, called.
pub(super) unsafe fn ia2316f296939f2f9(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: i64, a3: i64, a4: R<4>, a5: i64, a6: i64, a7: R<4>) {
	let mut v1: R<2>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v70: u64;
	let mut v71: u32;
	let mut v75: u64;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: u64;
	let mut v86: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: i32;
	let mut v98: u64;
	let mut v106: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(144u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(36u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64).wrapping_add(3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 36);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64).wrapping_add(3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64).wrapping_add(3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64).wrapping_add(3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64).wrapping_add(3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64).wrapping_add(3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64).wrapping_add(3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64).wrapping_add(3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v52 = (cx.fp as u64).wrapping_add(3360);
					(((v52 as u64)) as *mut u32).write_unaligned(6u32);
					v55 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v56 = a0.wrapping_add(72u64);
					v58 = v56.wrapping_add(v28.wrapping_mul(8u64));
					v59 = (((v58 as u64)) as *const u64).read_unaligned();
					v60 = (((v30 as u64)) as *const u32).read_unaligned();
					if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v59, splat(v60 as u32), splat(0u32 as u32), splat64(a2 as u64));
					v62 = (((v58 as u64)) as *const u64).read_unaligned();
					v63 = (((v30 as u64)) as *const u32).read_unaligned();
					if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v62, splat(v63 as u32), splat(1u32 as u32), splat64(a3 as u64));
					if ((v55 > 2u32)) {
						v75 = (((v58 as u64)) as *const u64).read_unaligned();
						v76 = (((v30 as u64)) as *const u32).read_unaligned();
						if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v75, splat(v76 as u32), splat(2u32 as u32), a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v55 > 3u32)) {
						v82 = (((v58 as u64)) as *const u64).read_unaligned();
						v83 = (((v30 as u64)) as *const u32).read_unaligned();
						if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v82, splat(v83 as u32), splat(3u32 as u32), splat64(a5 as u64));
						v85 = (((v58 as u64)) as *const u64).read_unaligned();
						v86 = (((v30 as u64)) as *const u32).read_unaligned();
						if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v85, splat(v86 as u32), splat(4u32 as u32), splat64(a6 as u64));
						v88 = (((v58 as u64)) as *const u64).read_unaligned();
						v89 = (((v30 as u64)) as *const u32).read_unaligned();
						if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v88, splat(v89 as u32), splat(5u32 as u32), a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v93 = (((v58 as u64)) as *const u64).read_unaligned();
				v94 = (((v30 as u64)) as *const u32).read_unaligned();
				v96 = (((a0.wrapping_add(148u64) as u64)) as *const i32).read_unaligned();
				v98 = (((v93.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v93.wrapping_add(((v98.wrapping_add(((4u32.wrapping_mul(v94) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v96);
				i3b3e4f5c4b8c163e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v93, splat(v94 as u32), splat(v96 as u32));
				v106 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v106.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v70 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v71 = (((v70 as u64)) as *const u32).read_unaligned();
	(((v70 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
	return ;
}

/// `state_end`, called.
pub(super) unsafe fn ia28861ce82a7fdd3(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v16: R<2>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v14: R<2>;
	'b3: {
		v0 = k;
		if ((a1 == 4294967295u32)) {
			v16 = splat(0u32 as u32);
			break 'b3;
		} else {
			v9 = fla((cx.fp as u64).wrapping_add(5888), 80);
			id913bd590f64a2f4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, a0, a1);
			v11 = fla((cx.fp as u64).wrapping_add(17920), 80);
			cpyb((cx.fp as u64).wrapping_add(5888), (cx.fp as u64).wrapping_add(17920), &v0, 80);
			v14 = ld_u32(((cx.fp as u64).wrapping_add(5888).wrapping_add(48u64)) as *const u8, iota(0), 80);
			v16 = v14;
			break 'b3;
		}
	}
	return v16;
}

/// `plan_lines_list_items`'s chunk of every lane.
pub(super) unsafe fn ia2a074dded90b488(cx: Cx) {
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
	let mut v64: R<2>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i726eec04ebf24ac0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `replaced_one`, called.
pub(super) unsafe fn ia320119e876c884b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: u32, a5: u32, a6: u64, a7: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: u64;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v74: R<2>;
	let mut v154: R<2>;
	let mut v196: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v156: u32;
	let mut v161: u64;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v94: R<2>;
	let mut v157: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v100: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v175: u32;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v106: bool;
	let mut v102: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v225: R<4>;
	let mut v229: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v231: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v239: bool;
	let mut v311: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: u64;
	let mut v112: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v233: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v139: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v256: R<2>;
	let mut v328: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v262: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v383: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v334: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v268: bool;
	let mut v264: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v385: u32;
	let mut v390: R<2>;
	let mut v392: u64;
	let mut v393: R<2>;
	let mut v340: bool;
	let mut v336: R<2>;
	let mut v377: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v386: R<2>;
	let mut v387: R<4>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<4>;
	let mut v292: R<4>;
	let mut v294: R<4>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v273: u64;
	let mut v274: R<2>;
	let mut v406: u32;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<4>;
	let mut v364: R<4>;
	let mut v366: R<4>;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v345: u64;
	let mut v346: R<2>;
	let mut v301: R<2>;
	let mut v373: R<2>;
	'b5: {
		v2 = k;
		v18 = a2.wrapping_add(600u64);
		v19 = (((v18 as u64)) as *const u64).read_unaligned();
		v20 = mul_r(splat(4u32 as u32), a3);
		v21 = cat_w(v20, R([vdupq_n_u32(0); 2]));
		v25 = ld_u32((0u64.wrapping_add((v19 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v20), 1);
		v27 = ceq_r(v25, splat((0i64 as i32) as u32));
		v28 = and_r(v2, v27);
		v29 = bic_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			'b8: {
				v32 = (((v18 as u64)) as *const u64).read_unaligned();
				v36 = ld_u32((0u64.wrapping_add((v32 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v29, v20), 1);
				v38 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v39 = and_r(v29, v38);
				v40 = any(&v39);
				if v40 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v40 {
									v60 = fla((cx.fp as u64).wrapping_add(7680), 368);
									v61 = fla((cx.fp as u64).wrapping_add(19456), 368);
									i5e311af68d4aa602(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v39, a0, a1, a2, a3, a5);
									v63 = fla((cx.fp as u64).wrapping_add(62976), 368);
									cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(62976), &v39, 368);
									cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(19456), &v39, 368);
									v66 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v39, v60);
									(v69, v70, v71) = (v39, v66, splat(0u32 as u32));
									'l18: loop {
										'b31: {
											v72 = any(&v69);
											if v72 {
												v80 = cne_r(v70, splat(4294967295u32 as u32));
												v81 = and_r(v69, v80);
												v82 = any(&v81);
												if v82 {
													'b45: {
														v85 = i5850891c159d2203(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v81, a0, a1, v70, a2, a3, a5);
														v86 = v85;
														v87 = and_r(v81, v86);
														v88 = any(&v87);
														if v88 {
															'b53: {
																if ((a6 != 0u64)) {
																	(v104, v105) = (v87, splat(0u32 as u32));
																	'l52: loop {
																		'b68: {
																			v106 = any(&v104);
																			if v106 {
																				v121 = clt_r(v105, splat(a4 as u32));
																				v122 = and_r(v104, v121);
																				v123 = any(&v122);
																				if v123 {
																					v126 = add_r(splat(a7 as u32), v71);
																					v127 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v122, a0, a1, v70);
																					v128 = fla((cx.fp as u64).wrapping_add(50432), 80);
																					ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v122, a0, v127);
																					v130 = fla((cx.fp as u64).wrapping_add(62464), 80);
																					cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v122, 80);
																					v132 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v122, v128, v70, v105);
																					if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v122, a6, v126, v105, v132);
																					v134 = bic_r(v122, v28);
																					v135 = any(&v134);
																					if v135 {
																						v139 = bsl_r(v134, add_r(v105, splat(1u32 as u32)), v105);
																						(v104, v105) = (v134, v139);
																						continue 'l52;
																					} else {
																						break 'b68;
																					}
																				} else {
																					break 'b68;
																				}
																			} else {
																				break 'b68;
																			}
																		}
																		v108 = bic_r(v87, v28);
																		v109 = add_r(splat(a7 as u32), v71);
																		v111 = (((base_on(&v108, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v112 = mul_r(splat(4u32 as u32), v109);
																		{ let i = words2(v112); stj_u32(v108, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v111 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i3b3e4f5c4b8c163e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v108, a6, v109, splat((-1i64 as i32) as u32));
																		v100 = v108;
																		break 'b53;
																	}
																} else {
																	v100 = v87;
																	break 'b53;
																}
															}
															v102 = bsl_r(v100, add_r(v71, splat(1u32 as u32)), v71);
															v94 = v102;
															break 'b45;
														} else {
															v94 = v71;
															break 'b45;
														}
													}
													v95 = bic_r(v81, v28);
													v96 = any(&v95);
													if v96 {
														v142 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v95, v60);
														v143 = bsl_r(v95, v142, v70);
														(v69, v70, v71) = (v95, v143, v94);
														continue 'l18;
													} else {
														v74 = v94;
														break 'b31;
													}
												} else {
													v74 = v71;
													break 'b31;
												}
											} else {
												v74 = v71;
												break 'b31;
											}
										}
										v75 = bic_r(v39, v28);
										v76 = bsl_r(v75, v74, splat(0u32 as u32));
										v77 = orr_r(v28, v75);
										(v48, v49) = (v77, v76);
										break 'b8;
									}
								} else {
									(v48, v49) = (v28, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v53 = orr_r(v28, v39);
					(v48, v49) = (v53, splat(0u32 as u32));
					break 'b8;
				} else {
					(v48, v49) = (v28, splat(0u32 as u32));
					break 'b8;
				}
			}
			v50 = bic_r(v29, v48);
			v51 = any(&v50);
			if v51 {
				if ((a1 == 4294967295u32)) {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v51 {
									if ((0u32 < a4)) {
										v156 = 0u32;
										'l39: loop {
											v157 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, a2, a3, v156);
											i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, a6, a7, v156, v157);
											if v51 {
												v175 = v156.wrapping_add(1u32);
												if v51 {
													if ((v175 < a4)) {
														v156 = v175;
														continue 'l39;
													} else {
														break 'b34;
													}
												} else {
													break 'b34;
												}
											} else {
												break 'b34;
											}
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v161 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							(((a6.wrapping_add(((v161.wrapping_add(((4u32.wrapping_mul(a7) as u64))) as u64))) as u64)) as *mut i32).write_unaligned((1i64 as i32));
							i3b3e4f5c4b8c163e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v50, a6, splat(a7 as u32), splat((1i64 as i32) as u32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v154 = bsl_r(v50, splat(1u32 as u32), v49);
					v43 = v154;
					break 'b5;
				} else {
					if v51 {
						v183 = fla((cx.fp as u64).wrapping_add(7424), 368);
						v184 = fla((cx.fp as u64).wrapping_add(19200), 368);
						i5e311af68d4aa602(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, a0, a1, a2, a3, a5);
						v186 = fla((cx.fp as u64).wrapping_add(62976), 368);
						cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(62976), &v50, 368);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(19200), &v50, 368);
						v189 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, v183);
						(v192, v193, v194, v195) = (v50, v189, v49, v48);
						'l28: loop {
							'b42: {
								v196 = any(&v192);
								if v196 {
									v204 = cne_r(v193, splat(4294967295u32 as u32));
									v205 = and_r(v192, v204);
									v206 = any(&v205);
									if v206 {
										v209 = i5850891c159d2203(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v205, a0, a1, v193, a2, a3, a4);
										v210 = v209;
										v211 = and_r(v205, v210);
										v212 = bsl_r(v211, splat(0u32 as u32), v194);
										v213 = orr_r(v195, v211);
										v214 = bic_r(v205, v213);
										v215 = any(&v214);
										if v215 {
											v218 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v214, v183);
											v219 = bsl_r(v214, v218, v193);
											(v192, v193, v194, v195) = (v214, v219, v212, v213);
											continue 'l28;
										} else {
											(v198, v199) = (v213, v212);
											break 'b42;
										}
									} else {
										(v198, v199) = (v195, v194);
										break 'b42;
									}
								} else {
									(v198, v199) = (v195, v194);
									break 'b42;
								}
							}
							v200 = bic_r(v50, v198);
							v201 = any(&v200);
							if v201 {
								'b77: {
									if ((a5 > 0u32)) {
										v225 = fla((cx.fp as u64).wrapping_add(31232), 368);
										i5e311af68d4aa602(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a0, a1, a2, a3, a5);
										cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(62976), &v200, 368);
										cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(31232), &v200, 368);
										v229 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, v183);
										(v236, v237, v238) = (v200, v229, splat(0u32 as u32));
										'l64: loop {
											v239 = any(&v236);
											if v239 {
												v242 = cne_r(v237, splat(4294967295u32 as u32));
												v243 = and_r(v236, v242);
												v244 = any(&v243);
												if v244 {
													'b88: {
														v247 = i5850891c159d2203(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v243, a0, a1, v237, a2, a3, a5);
														v248 = v247;
														v249 = and_r(v243, v248);
														v250 = any(&v249);
														if v250 {
															'b96: {
																if ((a6 != 0u64)) {
																	(v266, v267) = (v249, splat(0u32 as u32));
																	'l95: loop {
																		'b113: {
																			v268 = any(&v266);
																			if v268 {
																				v283 = clt_r(v267, splat(a4 as u32));
																				v284 = and_r(v266, v283);
																				v285 = any(&v284);
																				if v285 {
																					v288 = add_r(splat(a7 as u32), v238);
																					v289 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v284, a0, a1, v237);
																					v290 = fla((cx.fp as u64).wrapping_add(50432), 80);
																					ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v284, a0, v289);
																					v292 = fla((cx.fp as u64).wrapping_add(62464), 80);
																					cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v284, 80);
																					v294 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v284, v290, v237, v267);
																					if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v284, a6, v288, v267, v294);
																					v296 = bic_r(v284, v198);
																					v297 = any(&v296);
																					if v297 {
																						v301 = bsl_r(v296, add_r(v267, splat(1u32 as u32)), v267);
																						(v266, v267) = (v296, v301);
																						continue 'l95;
																					} else {
																						break 'b113;
																					}
																				} else {
																					break 'b113;
																				}
																			} else {
																				break 'b113;
																			}
																		}
																		v270 = bic_r(v249, v198);
																		v271 = add_r(splat(a7 as u32), v238);
																		v273 = (((base_on(&v270, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v274 = mul_r(splat(4u32 as u32), v271);
																		{ let i = words2(v274); stj_u32(v270, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v273 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i3b3e4f5c4b8c163e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v270, a6, v271, splat((-1i64 as i32) as u32));
																		v262 = v270;
																		break 'b96;
																	}
																} else {
																	v262 = v249;
																	break 'b96;
																}
															}
															v264 = bsl_r(v262, add_r(v238, splat(1u32 as u32)), v238);
															v256 = v264;
															break 'b88;
														} else {
															v256 = v238;
															break 'b88;
														}
													}
													v257 = bic_r(v243, v198);
													v258 = any(&v257);
													if v258 {
														v304 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v257, v183);
														v305 = bsl_r(v257, v304, v237);
														(v236, v237, v238) = (v257, v305, v256);
														continue 'l64;
													} else {
														v233 = v256;
														break 'b77;
													}
												} else {
													v233 = v238;
													break 'b77;
												}
											} else {
												v233 = v238;
												break 'b77;
											}
										}
									} else {
										v231 = i43ae2ce8a0ee6715(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a0, a1);
										(v308, v309, v310) = (v200, splat(0u32 as u32), splat(0u32 as u32));
										'l65: loop {
											v311 = any(&v308);
											if v311 {
												v314 = clt_r(v309, v231);
												v315 = and_r(v308, v314);
												v316 = any(&v315);
												if v316 {
													'b94: {
														v319 = id22d9cdad8cf4eb8(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v315, a0, a1, v309);
														v320 = v319;
														v321 = and_r(v315, v320);
														v322 = any(&v321);
														if v322 {
															'b103: {
																if ((a6 != 0u64)) {
																	(v338, v339) = (v321, splat(0u32 as u32));
																	'l102: loop {
																		'b118: {
																			v340 = any(&v338);
																			if v340 {
																				v355 = clt_r(v339, splat(a4 as u32));
																				v356 = and_r(v338, v355);
																				v357 = any(&v356);
																				if v357 {
																					v360 = add_r(splat(a7 as u32), v310);
																					v361 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v356, a0, a1, v309);
																					v362 = fla((cx.fp as u64).wrapping_add(50432), 80);
																					ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v356, a0, v361);
																					v364 = fla((cx.fp as u64).wrapping_add(62464), 80);
																					cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v356, 80);
																					v366 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v356, v362, v309, v339);
																					if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v356, a6, v360, v339, v366);
																					v368 = bic_r(v356, v198);
																					v369 = any(&v368);
																					if v369 {
																						v373 = bsl_r(v368, add_r(v339, splat(1u32 as u32)), v339);
																						(v338, v339) = (v368, v373);
																						continue 'l102;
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
																		v342 = bic_r(v321, v198);
																		v343 = add_r(splat(a7 as u32), v310);
																		v345 = (((base_on(&v342, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v346 = mul_r(splat(4u32 as u32), v343);
																		{ let i = words2(v346); stj_u32(v342, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v345 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i3b3e4f5c4b8c163e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v342, a6, v343, splat((-1i64 as i32) as u32));
																		v334 = v342;
																		break 'b103;
																	}
																} else {
																	v334 = v321;
																	break 'b103;
																}
															}
															v336 = bsl_r(v334, add_r(v310, splat(1u32 as u32)), v310);
															v328 = v336;
															break 'b94;
														} else {
															v328 = v310;
															break 'b94;
														}
													}
													v329 = bic_r(v315, v198);
													v330 = any(&v329);
													if v330 {
														v377 = bsl_r(v329, add_r(v309, splat(1u32 as u32)), v309);
														(v308, v309, v310) = (v329, v377, v328);
														continue 'l65;
													} else {
														v233 = v328;
														break 'b77;
													}
												} else {
													v233 = v310;
													break 'b77;
												}
											} else {
												v233 = v310;
												break 'b77;
											}
										}
									}
								}
								'b91: {
									if ((a6 != 0u64)) {
										'b101: {
											if v201 {
												if ((0u32 < a4)) {
													v385 = 0u32;
													'l108: loop {
														v386 = add_r(splat(a7 as u32), v233);
														v387 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a2, a3, v385);
														i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a6, v386, v385, v387);
														if v201 {
															v406 = v385.wrapping_add(1u32);
															if v201 {
																if ((v406 < a4)) {
																	v385 = v406;
																	continue 'l108;
																} else {
																	break 'b101;
																}
															} else {
																break 'b101;
															}
														} else {
															break 'b101;
														}
													}
												} else {
													break 'b101;
												}
											} else {
												break 'b101;
											}
										}
										v390 = add_r(splat(a7 as u32), v233);
										v392 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v393 = mul_r(splat(4u32 as u32), v390);
										{ let i = words2(v393); stj_u32(v200, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v392 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i3b3e4f5c4b8c163e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v200, a6, v390, splat((1i64 as i32) as u32));
										break 'b91;
									} else {
										break 'b91;
									}
								}
								v383 = bsl_r(v200, add_r(v233, splat(1u32 as u32)), v199);
								v43 = v383;
								break 'b5;
							} else {
								v43 = v199;
								break 'b5;
							}
						}
					} else {
						v43 = v49;
						break 'b5;
					}
				}
			} else {
				v43 = v49;
				break 'b5;
			}
		} else {
			v43 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v43;
}

/// `wave_head_write_items_inner`, called.
pub(super) unsafe fn ia335e534d7815a49(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_for_reads`, called.
pub(super) unsafe fn ia37d3c245088312f(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: u64;
	let mut v14: bool;
	let mut v17: bool;
	let mut v20: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v35: R<2>;
	let mut v39: u64;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v7 = (cx.fp as u64).wrapping_add(3072);
		v8 = (cx.fp as u64).wrapping_add(11008);
		i6ed44480cb31df22(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, 32u32);
		v10 = (cx.fp as u64).wrapping_add(40960);
		core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 248);
		core::ptr::copy((v8 as u64) as *const u8, (v7 as u64) as *mut u8, 248);
		v13 = iabd8c604bbff4745(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7);
		v14 = (v13 >= 2u64);
		if v14 {
			v17 = (((a1 as u64)) <= v13);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v14;
			break 'b3;
		}
	}
	'b8: {
		v21 = splat(if v20 { u32::MAX } else { 0 });
		v22 = and_r(v1, v21);
		v23 = any(&v22);
		if v23 {
			v25 = (cx.fp as u64).wrapping_add(19200);
			v26 = (cx.fp as u64).wrapping_add(21248);
			i4736b12ffae2c791(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v22, v7, a1);
			v28 = (cx.fp as u64).wrapping_add(38912);
			core::ptr::copy((v28 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
			core::ptr::copy((v26 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
			v31 = (((v25 as u64)) as *const u32).read_unaligned();
			if ((v31 == 5u32)) {
				v39 = (cx.fp as u64).wrapping_add(23552);
				core::ptr::copy((v25 as u64) as *const u8, (v39 as u64) as *mut u8, 64);
				v35 = v22;
				break 'b8;
			} else {
				v35 = v5;
				break 'b8;
			}
		} else {
			v35 = v5;
			break 'b8;
		}
	}
	v36 = bic_r(v1, v35);
	v37 = any(&v36);
	if v37 {
		v43 = (cx.fp as u64).wrapping_add(19200);
		i58c0dbe0bcd269c4(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v36, v7);
		v45 = (cx.fp as u64).wrapping_add(38400);
		core::ptr::copy((v45 as u64) as *const u8, (v43 as u64) as *mut u8, 64);
		v47 = (cx.fp as u64).wrapping_add(23552);
		core::ptr::copy((v43 as u64) as *const u8, (v47 as u64) as *mut u8, 64);
		return ;
	} else {
		return ;
	}
}

/// `wave_gate_pick_items`'s chunk of every lane.
pub(super) unsafe fn ia3d2ed67c109e52c(cx: Cx) {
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
	let mut v64: R<2>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i5535fe4f4307152e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_xemit`, called.
pub(super) unsafe fn ia3d990f34a1b4a15(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a4)[first(&v1) & 7] as u64);
		v20 = eq64(a4, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v26 = ne64(a4, splat64(0u64 as u64));
				v27 = and_r(v1, v26);
				v28 = any(&v27);
				if v28 {
					v35 = lda_u64(add64(a0, splat64(192u64 as u64)), v27);
					v37 = lda_u32(add64(a0, splat64(200u64 as u64)), v27);
					v38 = add_r(a5, a6);
					v40 = lda_u64(add64(a0, splat64(176u64 as u64)), v27);
					v44 = lda_u32(add64(v40, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v27);
					iff995f5623992ec0(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v27, v35, v37, a4, v38, a3, v44, a2);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v48 = add_r(a6, splat(1u32 as u32));
			v32 = v48;
			break 'b5;
		} else {
			v30 = i78d866f7e710e917(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, a1, a2, a3, v18, a5, a6);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `clif_tape_start`, called.
pub(super) unsafe fn ia3fd3b67369d143b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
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
					v41 = i140d9bba02c0dde4(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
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
				v49 = ieb02bd6eb773d1ac(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = ica737b0b2a7a7f16(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `merge_rowsout_items`'s chunk of every lane.
pub(super) unsafe fn ia44ff652ca3b576a(cx: Cx) {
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
	let mut v64: R<2>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i9b85058289ab77ea(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `phase_encruns`, called.
pub(super) unsafe fn ia450f4269ddacc1d(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v19: i64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<4>;
	let mut v47: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v89: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<4>;
	let mut v171: R<4>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<2>;
	'b3: {
		v1 = k;
		v19 = 0i64;
		v20 = add64(a0, splat64(336u64 as u64));
		v21 = lda_u32(v20, v1);
		v23 = cgt_r(v21, splat(1u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v23);
		v26 = lda_u32(v20, v24);
		v27 = bsl_r(v25, splat(1u32 as u32), v26);
		v28 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(v27); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v29 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(v27); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v30 = fla((cx.fp as u64).wrapping_add(12544), 32);
		v31 = add64(a0, splat64(248u64 as u64));
		v32 = add64(a0, splat64(316u64 as u64));
		v33 = lda_u32(v32, v1);
		v34 = add_r(v33, v28);
		v35 = fla((cx.fp as u64).wrapping_add(13568), 32);
		v36 = (l64(v31)[first(&v1) & 7] as u64);
		v38 = eq64(v31, splat64(v36 as u64));
		v39 = bic_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			i188e6830dfb1bddf(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v31, v34, splat(0u32 as u32), splat(0u32 as u32));
			v43 = fla((cx.fp as u64).wrapping_add(22528), 32);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(22528), &v1, 32);
			break 'b3;
		} else {
			i3356a902cba1bfbd(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v36, v34, 0u32, 0u32);
			v47 = fla((cx.fp as u64).wrapping_add(22528), 32);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(22528), &v1, 32);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13568), &v1, 32);
		v52 = lda_u32(add64(a0, splat64(300u64 as u64)), v1);
		v53 = mul_r(splat(4u32 as u32), v28);
		v54 = add64(a0, splat64(312u64 as u64));
		v55 = lda_u32(v54, v1);
		v58 = add_r(v52, mul_r(v53, add_r(v55, splat(1u32 as u32))));
		v60 = lda_u32(add64(a0, splat64(304u64 as u64)), v1);
		v61 = mul_r(splat(8u32 as u32), v28);
		v62 = lda_u32(v54, v1);
		v64 = add_r(v60, mul_r(v61, v62));
		v66 = ceq_r(v29, splat(0u32 as u32));
		v67 = and_r(v1, v66);
		v68 = any(&v67);
		if v68 {
			v70 = lda_u64(v31, v67);
			v71 = lda_u64(v31, v67);
			v72 = lda_u32(v32, v67);
			v73 = add_r(v72, v28);
			v74 = fla((cx.fp as u64).wrapping_add(17408), 104);
			cpy(at((cx.fp as u64).wrapping_add(17408), iota(0), 104), l64(v31), &v67, 104);
			v76 = fla((cx.fp as u64).wrapping_add(17448), 104);
			v77 = ld_u32(((cx.fp as u64).wrapping_add(17448)) as *const u8, iota(0), 104);
			v78 = fla((cx.fp as u64).wrapping_add(17504), 104);
			v79 = ld_u32(((cx.fp as u64).wrapping_add(17504)) as *const u8, iota(0), 104);
			v89 = lda_u32(add64(v71, cat_w(add_r(add_r(v77, mul_r(add_r(mul_r(add_r(mul_r(v73, v79), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v67);
			v93 = add64(v70, cat_w(add_r(v58, mul_r(splat(4u32 as u32), v89)), R([vdupq_n_u32(0); 2])));
			v94 = lda_u32(v54, v67);
			sta_u32(v93, v67, v94);
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v98 = mul_r(v29, splat(128u32 as u32));
	v99 = lda_u32(v54, v1);
	v100 = add_r(v98, splat(128u32 as u32));
	v102 = clt_r(v99, v100);
	v103 = bic_r(v1, v102);
	v104 = bsl_r(v103, v100, v99);
	v106 = cge_r(v98, v104);
	v107 = and_r(v1, v106);
	v108 = bic_r(v1, v107);
	v109 = any(&v108);
	if v109 {
		'b11: {
			v111 = lda_u64(v31, v108);
			v112 = lda_u32(v32, v108);
			v113 = add_r(v112, v28);
			v114 = fla((cx.fp as u64).wrapping_add(17408), 104);
			cpy(at((cx.fp as u64).wrapping_add(17408), iota(0), 104), l64(v31), &v108, 104);
			v116 = fla((cx.fp as u64).wrapping_add(17444), 104);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(17444)) as *const u8, iota(0), 104);
			v118 = fla((cx.fp as u64).wrapping_add(17496), 104);
			v119 = ld_u32(((cx.fp as u64).wrapping_add(17496)) as *const u8, iota(0), 104);
			v129 = lda_u32(add64(v111, cat_w(add_r(add_r(v117, mul_r(add_r(mul_r(add_r(mul_r(v113, v119), v29), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v108);
			v131 = cgt_r(v98, splat(0u32 as u32));
			v132 = and_r(v108, v131);
			v133 = bic_r(v108, v131);
			v134 = any(&v132);
			if v134 {
				v138 = ic8b1138b2e8f039c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v132, a0, v30, sub_r(v98, splat(1u32 as u32)));
				v141 = v138;
				break 'b11;
			} else {
				v141 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v142 = bsl_w(v133, splat64((0i64 as i64) as u64), v141);
		(v144, v145, v146, v147) = (v108, v98, v142, v129);
		'l12: loop {
			v148 = any(&v144);
			if v148 {
				v151 = clt_r(v145, v104);
				v152 = and_r(v144, v151);
				v153 = any(&v152);
				if v153 {
					'b19: {
						v156 = ic8b1138b2e8f039c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v152, a0, v30, v145);
						v157 = ceq_r(v145, splat(0u32 as u32));
						v160 = orr_r(v157, ne64(v156, v146));
						v161 = and_r(v152, v160);
						v162 = any(&v161);
						if v162 {
							v165 = lda_u64(v31, v161);
							sta_u32(add64(v165, cat_w(add_r(v58, mul_r(splat(4u32 as u32), v147)), R([vdupq_n_u32(0); 2]))), v161, v145);
							v171 = lda_u64(v31, v161);
							sta_u64(add64(v171, cat_w(add_r(v64, mul_r(splat(8u32 as u32), v147)), R([vdupq_n_u32(0); 2]))), v161, v156);
							v178 = bsl_r(v161, add_r(v147, splat(1u32 as u32)), v147);
							v181 = v178;
							break 'b19;
						} else {
							v181 = v147;
							break 'b19;
						}
					}
					v182 = bsl_w(v152, v156, v146);
					v183 = bic_r(v152, v107);
					v184 = any(&v183);
					if v184 {
						v187 = bsl_r(v183, add_r(v145, splat(1u32 as u32)), v145);
						(v144, v145, v146, v147) = (v183, v187, v182, v181);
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

/// `own_alive`, called.
pub(super) unsafe fn ia48004150b2f0934(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
			v16 = ceq_r(v14, R([vdupq_n_u32(0); 2]));
			v17 = and_r(v1, v16);
			v18 = bic_r(v1, v17);
			v19 = any(&v18);
			if v19 {
				'b8: {
					v26 = lda_u32(add64(a0, splat64(44u64 as u64)), v18);
					v27 = sub_r(a1, v26);
					v28 = lda_u64(a0, v18);
					v29 = i4aaca7a011ea7b06(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v18, v28, v27);
					v30 = v29;
					v31 = and_r(v18, v30);
					v32 = any(&v31);
					if v32 {
						v35 = lda_u64(a0, v31);
						v36 = ic8c40edbe40d4550(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, v35, v27);
						v38 = bsl_r(v31, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v29);
						v41 = v38;
						break 'b8;
					} else {
						v41 = v29;
						break 'b8;
					}
				}
				v42 = bsl_r(v18, v41, splat(if true { u32::MAX } else { 0 }));
				v23 = v42;
				break 'b5;
			} else {
				v23 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v21 = i243469d0ca89aa6d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `change_rows_header_items_inner`, called.
pub(super) unsafe fn ia4bebd56b2c3b158(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

