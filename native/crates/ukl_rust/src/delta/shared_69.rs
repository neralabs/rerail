//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_is_shape`, called.
pub(super) unsafe fn if0ad53d5c99bc179(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	'b5: {
		v2 = k;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = add64(a0, splat64(200u64 as u64));
				v17 = lda_u64(v16, v2);
				v18 = eq64(v17, splat64((0i64 as i64) as u64));
				v19 = v18;
				v20 = bic_r(v2, v19);
				v21 = any(&v20);
				if v21 {
					v27 = ic75b03427a55b49a(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v20, a0, a1);
					v30 = bsl_r(v20, cne_r(and_r(v27, splat(65535u32 as u32)), splat(18u32 as u32)), v18);
					v33 = v30;
					break 'b6;
				} else {
					v33 = v18;
					break 'b6;
				}
			}
			v34 = v33;
			v35 = and_r(v2, v34);
			v36 = bic_r(v2, v35);
			v37 = any(&v36);
			if v37 {
				'b11: {
					v39 = i0c388f679918c94b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v36, a0, a1, 2u32);
					v40 = cne_r(v39, splat(4294967295u32 as u32));
					v41 = v40;
					v42 = and_r(v36, v41);
					v43 = any(&v42);
					if v43 {
						v46 = ie8a566d047beaa04(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v42, a0, v39);
						v47 = lda_u64(v16, v42);
						v49 = bsl_r(v42, eq64(v46, v47), v40);
						v52 = v49;
						break 'b11;
					} else {
						v52 = v40;
						break 'b11;
					}
				}
				v53 = bsl_r(v36, v52, splat(if false { u32::MAX } else { 0 }));
				v25 = v53;
				break 'b5;
			} else {
				v25 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v23 = ibcba914750c3a94f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, a1);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `merge_open`'s chunk of every lane.
pub(super) unsafe fn if12b769b1dc351d7(cx: Cx) {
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
	i54857bc4e5187aa6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `src_cmp`, called.
pub(super) unsafe fn if13745a3842e738a(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v10: i32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v27: R<2>;
	let mut v57: R<2>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 2]);
	v10 = 0i32;
	v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v17 = (((v15.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	(v19, v20, v21, v22) = (v1, splat(0u32 as u32), splat(v10 as u32), v6);
	'l1: loop {
		'b6: {
			v23 = any(&v19);
			if v23 {
				v31 = clt_r(v20, splat(v17 as u32));
				v32 = and_r(v19, v31);
				v33 = any(&v32);
				if v33 {
					v36 = add_r(splat(48u32 as u32), v20);
					v39 = ld_u8((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v32, v36), 1);
					v40 = v39;
					v41 = i242ca82ede4ae91b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v32, a0, a1, v40);
					v42 = i242ca82ede4ae91b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v32, a0, a2, v40);
					v44 = ne64(v41, v42);
					v45 = and_r(v32, v44);
					v47 = lt64s(v41, v42);
					v48 = bic_r(v45, v47);
					v50 = bsl_r(v45, bsl_r(v48, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v21);
					v51 = orr_r(v22, v45);
					v52 = bic_r(v32, v51);
					v53 = any(&v52);
					if v53 {
						v57 = bsl_r(v52, add_r(v20, splat(1u32 as u32)), v20);
						(v19, v20, v21, v22) = (v52, v57, v50, v51);
						continue 'l1;
					} else {
						(v25, v26) = (v51, v50);
						break 'b6;
					}
				} else {
					(v25, v26) = (v22, v21);
					break 'b6;
				}
			} else {
				(v25, v26) = (v22, v21);
				break 'b6;
			}
		}
		v27 = bic_r(v1, v25);
		return bsl_r(v27, splat((0i64 as i32) as u32), v26);
	}
}

/// `ch_arg`, called.
pub(super) unsafe fn if192d40a600a4c06(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v30: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v61: R<2>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v77: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v91: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v23 = fla((cx.fp as u64).wrapping_add(19968), 368);
			i16fc5ea172d86596(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v18, 0u32, a1, 1u32, a2);
			v25 = fla((cx.fp as u64).wrapping_add(63488), 368);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v0, 368);
			cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v0, 368);
			v28 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v22);
			(v32, v33, v34, v35) = (v0, v28, splat(v16 as u32), v9);
			'l4: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v44 = cne_r(v33, splat(4294967295u32 as u32));
						v45 = and_r(v32, v44);
						v46 = any(&v45);
						if v46 {
							'b12: {
								v49 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v45, a0, v18, v33);
								v50 = fla((cx.fp as u64).wrapping_add(39168), 80);
								ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v45, a0, v49);
								v52 = fla((cx.fp as u64).wrapping_add(51200), 80);
								cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v45, 80);
								v54 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v45, v50, v33, splat(2u32 as u32));
								v55 = eq64(v54, a3);
								v56 = v55;
								v57 = and_r(v45, v56);
								v58 = any(&v57);
								if v58 {
									v61 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v57, a0, v18, v33);
									ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v57, a0, v61);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v57, 80);
									v64 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v57, v50, v33, splat(3u32 as u32));
									v66 = bsl_r(v57, eq64(v64, a4), v55);
									v69 = v66;
									break 'b12;
								} else {
									v69 = v55;
									break 'b12;
								}
							}
							'b15: {
								v70 = v69;
								v71 = and_r(v45, v70);
								v72 = any(&v71);
								if v72 {
									v74 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v71, a0, v18, v33);
									ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v71, a0, v74);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v71, 80);
									v77 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v71, v50, v33, splat(4u32 as u32));
									v80 = bsl_r(v71, eq64(v77, splat64(((a5 as i64)) as u64)), v69);
									v83 = v80;
									break 'b15;
								} else {
									v83 = v69;
									break 'b15;
								}
							}
							'b18: {
								v84 = v83;
								v85 = and_r(v45, v84);
								v86 = any(&v85);
								if v86 {
									v88 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v85, a0, v18, v33);
									ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v85, a0, v88);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v85, 80);
									v91 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v85, v50, v33, splat(5u32 as u32));
									v93 = bsl_r(v85, (lo::<2, 4>(v91)), v34);
									v94 = orr_r(v35, v85);
									(v97, v98) = (v94, v93);
									break 'b18;
								} else {
									(v97, v98) = (v35, v34);
									break 'b18;
								}
							}
							v99 = bic_r(v45, v97);
							v100 = any(&v99);
							if v100 {
								v102 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v99, v22);
								v103 = bsl_r(v99, v102, v33);
								(v32, v33, v34, v35) = (v99, v103, v98, v97);
								continue 'l4;
							} else {
								(v38, v39) = (v97, v98);
								break 'b9;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b9;
						}
					} else {
						(v38, v39) = (v35, v34);
						break 'b9;
					}
				}
				v40 = bic_r(v0, v38);
				v41 = bsl_r(v40, splat(4294967295u32 as u32), v39);
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `member_serves`, called.
pub(super) unsafe fn if19ca3f7cfb7ab7d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	'b5: {
		v3 = k;
		v11 = (l64(a0)[first(&v3) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a2, splat(0u32 as u32));
			v19 = and_r(v3, v18);
			v20 = bic_r(v3, v19);
			v21 = any(&v20);
			if v21 {
				'b8: {
					v28 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v20), R([vdupq_n_u32(0); 2]));
					v29 = v28;
					v30 = and_r(v20, v29);
					v31 = bic_r(v20, v29);
					v32 = lda_u64(a0, v30);
					v39 = lda_u64(add64(v32, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(a1)), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v30);
					v41 = and_r(ne64(v39, splat64(0u64 as u64)), splat(1));
					v42 = any(&v31);
					if v42 {
						v45 = i09e8847cfbe10c27(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2);
						v47 = bsl_r(v31, and_r(v45, splat(1)), v41);
						v50 = v47;
						break 'b8;
					} else {
						v50 = v41;
						break 'b8;
					}
				}
				v52 = bsl_r(v20, cne_r(v50, R([vdupq_n_u32(0); 2])), splat(if false { u32::MAX } else { 0 }));
				v25 = v52;
				break 'b5;
			} else {
				v25 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v23 = ia8797fbc864aa72d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v11, a1, a2);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `merge_place_inner`, called.
pub(super) unsafe fn if1ba4e63abe5e333(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v6: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v102: R<2>;
	let mut v99: u32;
	let mut v100: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: u32;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v122: R<4>;
	let mut v125: R<4>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v133: R<4>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v116: R<2>;
	v6 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(8704);
	v51 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(56832);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a5, a3, a29);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v76 = a29.wrapping_sub(v60);
			v78 = ceq_r(a30, splat(0u32 as u32));
			v79 = and_r(v6, v78);
			v80 = any(&v79);
			if v80 {
				'b8: {
					v82 = a27.wrapping_add(0u64);
					v87 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v88 = (v76 >= v87);
					if v88 {
						v102 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v99 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v100 = (v99 != 0u32);
							if v100 {
								v115 = splat(if v100 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v111 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v113 = bsl_r(v79, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v100 { u32::MAX } else { 0 }));
								v115 = v113;
								break 'b13;
							}
						}
						v116 = bsl_r(v79, v115, splat(if v88 { u32::MAX } else { 0 }));
						v102 = v116;
						break 'b8;
					}
				}
				v103 = v102;
				v104 = bic_r(v79, v103);
				v106 = (words2(bsl_r(v104, splat(0u32 as u32), splat(1u32 as u32)))[first(&v79) & 7] as u32);
				(((v82 as u64)) as *mut u32).write_unaligned(v106);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v93 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v94 = (v93 != 0u32);
		if v94 {
			return ;
		} else {
			v119 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v120 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v50, v64, v67, false);
			v122 = fla((cx.fp as u64).wrapping_add(59904), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(59904), &v6, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v6, 216);
			v125 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v126 = v64.wrapping_add(4u64);
			v127 = (((v126 as u64)) as *const u32).read_unaligned();
			v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v50, v127);
			v129 = fla((cx.fp as u64).wrapping_add(21204), 216);
			v130 = ld_u32(((cx.fp as u64).wrapping_add(21204)) as *const u8, iota(0), 216);
			v131 = fla((cx.fp as u64).wrapping_add(36864), 64);
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v128, v130);
			v133 = fla((cx.fp as u64).wrapping_add(43008), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(43008), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v6, 64);
			v136 = (((v126 as u64)) as *const u32).read_unaligned();
			v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v50, v136);
			i3adb6ddb634939f7(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v119, v125, splat64(v137 as u64), v76, a30, a31, a27);
			return ;
		}
	}
}

/// `order_passes_items`'s chunk of every lane.
pub(super) unsafe fn if1bce0e021462fa9(cx: Cx) {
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
	i9d8770d4de8b7d5f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encplan_items_n`, called.
pub(super) unsafe fn if1cf557008c8b5f7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v15: R<4>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<4>;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	v2 = k;
	v9 = fla((cx.fp as u64).wrapping_add(7424), 216);
	v10 = fla((cx.fp as u64).wrapping_add(14336), 216);
	i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
	v12 = fla((cx.fp as u64).wrapping_add(52736), 216);
	cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(52736), &v2, 216);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
	v15 = fla((cx.fp as u64).wrapping_add(21248), 64);
	v16 = a1.wrapping_add(4u64);
	v17 = (((v16 as u64)) as *const u32).read_unaligned();
	v18 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v17);
	v19 = fla((cx.fp as u64).wrapping_add(7636), 216);
	v20 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
	v21 = fla((cx.fp as u64).wrapping_add(23296), 64);
	if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v18, v20);
	v23 = fla((cx.fp as u64).wrapping_add(35840), 64);
	cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35840), &v2, 64);
	cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
	v26 = (((v16 as u64)) as *const u32).read_unaligned();
	v27 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v26);
	v28 = fla((cx.fp as u64).wrapping_add(25600), 104);
	v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v31 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v30);
	v32 = fla((cx.fp as u64).wrapping_add(32768), 64);
	cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v2, 64);
	v34 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
	v36 = lda_u32(add64(v34, splat64(4u64 as u64)), v2);
	v37 = fla((cx.fp as u64).wrapping_add(28928), 104);
	i00c8dd84ede31406(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v31 as u64), v9, v36);
	v39 = fla((cx.fp as u64).wrapping_add(58880), 104);
	cpyb((cx.fp as u64).wrapping_add(28928), (cx.fp as u64).wrapping_add(58880), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(28928), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v2, 64);
	v43 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
	v45 = lda_u32(add64(v43, splat64(8u64 as u64)), v2);
	v47 = cne_r(v45, splat(0u32 as u32));
	v48 = bic_r(v2, v47);
	v49 = fla((cx.fp as u64).wrapping_add(25700), 104);
	v50 = ld_u32(((cx.fp as u64).wrapping_add(25700)) as *const u8, iota(0), 104);
	v52 = cne_r(v50, splat(0u32 as u32));
	v53 = bic_r(v48, v52);
	return bsl_r(v48, bsl_r(v53, splat(0u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
}

/// `merge_places_items_n`, called.
pub(super) unsafe fn if1e30ad69af2f97c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	'b3: {
		v2 = k;
		v11 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v12 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, a1, a2, false);
		v14 = fla((cx.fp as u64).wrapping_add(82432), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(82432), &v2, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
		v17 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, v19);
		v21 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v22 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v23 = fla((cx.fp as u64).wrapping_add(23296), 64);
		if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v20, v22);
		v25 = fla((cx.fp as u64).wrapping_add(65536), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(65536), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, v28);
		v30 = fla((cx.fp as u64).wrapping_add(62464), 64);
		cpyb((cx.fp as u64).wrapping_add(62464), (cx.fp as u64).wrapping_add(21248), &v2, 64);
		v32 = ld_u64(((cx.fp as u64).wrapping_add(62464)) as *const u8, iota(0), 64);
		v34 = lda_u32(add64(v32, splat64(8u64 as u64)), v2);
		v36 = cne_r(v34, splat(0u32 as u32));
		v37 = bic_r(v2, v36);
		v38 = any(&v37);
		if v38 {
			cpyb((cx.fp as u64).wrapping_add(62464), (cx.fp as u64).wrapping_add(21248), &v37, 64);
			v41 = ld_u64(((cx.fp as u64).wrapping_add(62464)) as *const u8, iota(0), 64);
			v43 = lda_u32(add64(v41, splat64(0u64 as u64)), v37);
			v44 = fla((cx.fp as u64).wrapping_add(25600), 216);
			i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v37, v11);
			v46 = fla((cx.fp as u64).wrapping_add(78336), 216);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(78336), &v37, 216);
			v48 = ld_u32(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 216);
			v49 = fla((cx.fp as u64).wrapping_add(32512), 216);
			i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v37, v11);
			cpyb((cx.fp as u64).wrapping_add(32512), (cx.fp as u64).wrapping_add(78336), &v37, 216);
			v53 = ld_u32(((cx.fp as u64).wrapping_add(32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v54 = add_r(v48, v53);
			cpyb((cx.fp as u64).wrapping_add(62464), (cx.fp as u64).wrapping_add(21248), &v37, 64);
			v56 = ld_u64(((cx.fp as u64).wrapping_add(62464)) as *const u8, iota(0), 64);
			v58 = lda_u32(add64(v56, splat64(4u64 as u64)), v37);
			v59 = mul_r(v54, v58);
			v61 = cgt_r(v43, v59);
			v62 = bic_r(v37, v61);
			v63 = bsl_r(v62, v59, v43);
			v64 = fla((cx.fp as u64).wrapping_add(39424), 216);
			i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v37, v11);
			cpyb((cx.fp as u64).wrapping_add(39424), (cx.fp as u64).wrapping_add(78336), &v37, 216);
			v67 = ld_u32(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 216);
			v68 = fla((cx.fp as u64).wrapping_add(46336), 480);
			ib5f0a2436a199448(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v37, v11, splat64(v29 as u64));
			v70 = fla((cx.fp as u64).wrapping_add(99840), 480);
			cpyb((cx.fp as u64).wrapping_add(46336), (cx.fp as u64).wrapping_add(99840), &v37, 480);
			v73 = ld_u32(((cx.fp as u64).wrapping_add(46336).wrapping_add(228u64)) as *const u8, iota(0), 480);
			v75 = mul_r(v67, add_r(v73, splat(1u32 as u32)));
			v77 = cgt_r(v63, v75);
			v78 = bic_r(v37, v77);
			v79 = bsl_r(v78, v75, v63);
			v80 = fla((cx.fp as u64).wrapping_add(7608), 216);
			v81 = ld_u64(((cx.fp as u64).wrapping_add(7608)) as *const u8, iota(0), 216);
			v82 = iaeb14eca4664f5aa(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v37, v81);
			cpyb((cx.fp as u64).wrapping_add(62464), (cx.fp as u64).wrapping_add(21248), &v37, 64);
			v84 = ld_u64(((cx.fp as u64).wrapping_add(62464)) as *const u8, iota(0), 64);
			v86 = lda_u32(add64(v84, splat64(4u64 as u64)), v37);
			v87 = mul_r(v82, v86);
			v89 = cgt_r(v79, v87);
			v90 = bic_r(v37, v89);
			v92 = bsl_r(v37, bsl_r(v90, v87, v79), splat(0u32 as u32));
			v95 = v92;
			break 'b3;
		} else {
			v95 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v95;
}

/// `wave_head_scan_inner`, called.
pub(super) unsafe fn if1ee2ef509092972(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v24: R<2>;
	let mut v81: u32;
	let mut v83: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v91: u32;
	let mut v95: u32;
	let mut v99: u64;
	let mut v102: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v113: R<2>;
	let mut v118: u32;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: u32;
	let mut v126: bool;
	let mut v129: R<2>;
	let mut v141: R<2>;
	let mut v137: u32;
	let mut v139: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v153: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v182: u64;
	let mut v184: u64;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v194: R<2>;
	let mut v210: u32;
	let mut v211: u32;
	let mut v212: bool;
	let mut v195: u32;
	let mut v196: u64;
	let mut v198: u32;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v235: u64;
	let mut v236: bool;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v228: R<2>;
	let mut v248: u32;
	let mut v249: u64;
	let mut v251: u32;
	let mut v252: bool;
	let mut v256: u32;
	let mut v257: bool;
	let mut v260: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v267: R<2>;
	let mut v275: bool;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v289: R<2>;
	let mut v291: u32;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v781: u32;
	let mut v782: R<4>;
	let mut v784: R<4>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v312: R<2>;
	let mut v313: R<4>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v339: bool;
	let mut v791: bool;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v331: R<2>;
	let mut v347: u32;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v341: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: bool;
	let mut v793: R<2>;
	let mut v957: bool;
	let mut v354: R<2>;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: bool;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: bool;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: bool;
	let mut v959: R<2>;
	let mut v373: u32;
	let mut v376: R<2>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v384: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v814: R<2>;
	let mut v818: R<2>;
	let mut v821: R<2>;
	let mut v824: R<2>;
	let mut v827: R<2>;
	let mut v850: u32;
	let mut v851: u64;
	let mut v852: u32;
	let mut v853: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: R<4>;
	let mut v860: R<4>;
	let mut v967: u32;
	let mut v968: u32;
	let mut v969: bool;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v412: bool;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: bool;
	let mut v866: bool;
	let mut v977: R<2>;
	let mut v973: R<2>;
	let mut v975: R<2>;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v400: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: bool;
	let mut v832: u32;
	let mut v833: u32;
	let mut v835: R<2>;
	let mut v838: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: bool;
	let mut v944: u32;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v980: R<2>;
	let mut v981: R<2>;
	let mut v982: bool;
	let mut v1010: u32;
	let mut v1011: R<4>;
	let mut v1013: R<4>;
	let mut v401: R<2>;
	let mut v402: bool;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v414: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v420: u32;
	let mut v422: u32;
	let mut v423: u32;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v839: R<2>;
	let mut v840: bool;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v878: bool;
	let mut v985: u32;
	let mut v989: R<2>;
	let mut v991: R<4>;
	let mut v995: R<2>;
	let mut v998: R<2>;
	let mut v1017: R<2>;
	let mut v1018: R<2>;
	let mut v1019: R<2>;
	let mut v405: R<2>;
	let mut v441: bool;
	let mut v843: R<2>;
	let mut v881: R<2>;
	let mut v885: R<2>;
	let mut v888: R<2>;
	let mut v891: R<2>;
	let mut v894: R<2>;
	let mut v999: R<2>;
	let mut v1000: bool;
	let mut v1020: bool;
	let mut v1138: u64;
	let mut v1139: u64;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v897: bool;
	let mut v1003: R<2>;
	let mut v1031: R<2>;
	let mut v1032: R<2>;
	let mut v1033: bool;
	let mut v1022: R<2>;
	let mut v453: u32;
	let mut v454: u32;
	let mut v456: u32;
	let mut v461: u32;
	let mut v465: u32;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v445: bool;
	let mut v899: u32;
	let mut v900: u32;
	let mut v902: R<2>;
	let mut v905: R<2>;
	let mut v1036: u32;
	let mut v1037: u32;
	let mut v1038: bool;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v1027: R<2>;
	let mut v1028: bool;
	let mut v472: bool;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v910: bool;
	let mut v1041: R<2>;
	let mut v1043: R<2>;
	let mut v1046: R<2>;
	let mut v1062: u32;
	let mut v1063: u64;
	let mut v1064: u32;
	let mut v1065: R<2>;
	let mut v1067: R<2>;
	let mut v1068: R<2>;
	let mut v1069: R<2>;
	let mut v1074: R<2>;
	let mut v1075: R<2>;
	let mut v1076: R<2>;
	let mut v1077: R<4>;
	let mut v1072: R<4>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: bool;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v560: R<2>;
	let mut v561: u64;
	let mut v564: R<2>;
	let mut v567: R<2>;
	let mut v915: R<2>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: bool;
	let mut v925: R<2>;
	let mut v926: R<4>;
	let mut v1047: R<2>;
	let mut v1048: R<2>;
	let mut v1050: R<2>;
	let mut v1051: R<2>;
	let mut v1052: bool;
	let mut v1078: bool;
	let mut v485: u32;
	let mut v486: u32;
	let mut v487: u32;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v930: u32;
	let mut v931: u32;
	let mut v933: R<2>;
	let mut v934: u32;
	let mut v937: R<4>;
	let mut v927: R<2>;
	let mut v928: bool;
	let mut v1055: R<2>;
	let mut v1081: R<2>;
	let mut v1082: R<2>;
	let mut v1083: bool;
	let mut v1130: u32;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v492: bool;
	let mut v550: R<2>;
	let mut v572: u64;
	let mut v573: bool;
	let mut v941: R<2>;
	let mut v1086: u32;
	let mut v1087: u32;
	let mut v1088: bool;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v577: R<2>;
	let mut v1095: R<2>;
	let mut v1092: R<2>;
	let mut v1093: R<2>;
	let mut v546: R<2>;
	let mut v508: u32;
	let mut v509: u64;
	let mut v511: u32;
	let mut v580: u32;
	let mut v581: u64;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v1096: R<2>;
	let mut v1097: R<2>;
	let mut v1098: R<2>;
	let mut v1099: R<2>;
	let mut v1100: bool;
	let mut v516: u32;
	let mut v519: u32;
	let mut v586: bool;
	let mut v1103: u32;
	let mut v1107: R<2>;
	let mut v1109: R<4>;
	let mut v1113: R<2>;
	let mut v1114: R<2>;
	let mut v1116: R<2>;
	let mut v1118: R<4>;
	let mut v1121: R<2>;
	let mut v1122: R<4>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: bool;
	let mut v1123: R<2>;
	let mut v1124: bool;
	let mut v523: bool;
	let mut v601: R<2>;
	let mut v605: R<2>;
	let mut v606: bool;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v1127: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: bool;
	let mut v610: R<2>;
	let mut v617: bool;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v525: R<2>;
	let mut v527: R<2>;
	let mut v531: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: bool;
	let mut v626: u32;
	let mut v627: u32;
	let mut v629: u32;
	let mut v634: u32;
	let mut v638: u32;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: bool;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: bool;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v658: u32;
	let mut v659: u32;
	let mut v660: u32;
	let mut v649: R<2>;
	let mut v650: bool;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v665: bool;
	let mut v772: R<2>;
	let mut v672: R<2>;
	let mut v673: bool;
	let mut v768: R<2>;
	let mut v675: u32;
	let mut v676: u32;
	let mut v678: R<2>;
	let mut v683: u32;
	let mut v684: u64;
	let mut v686: u32;
	let mut v691: u32;
	let mut v694: u32;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: bool;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: bool;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v705: R<2>;
	let mut v707: R<4>;
	let mut v710: R<2>;
	let mut v714: R<2>;
	let mut v718: R<2>;
	let mut v720: R<4>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: bool;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: bool;
	let mut v755: R<2>;
	let mut v759: R<2>;
	let mut v760: bool;
	let mut v744: R<2>;
	let mut v746: R<2>;
	let mut v764: R<2>;
	v24 = k;
	v81 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v83 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3 as u64)) as *const u32).read_unaligned();
	v85 = (cx.fp as u64).wrapping_add(7936);
	v86 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v88 = (cx.fp as u64).wrapping_add(48640);
	core::ptr::copy((v88 as u64) as *const u8, (v86 as u64) as *mut u8, 176);
	core::ptr::copy((v86 as u64) as *const u8, (v85 as u64) as *mut u8, 176);
	v91 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v91 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v95 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v91);
			v99 = a1.wrapping_add((((v91.wrapping_mul(v81) as u64)).wrapping_mul(4u64)));
			v102 = a2.wrapping_add(((v91.wrapping_mul(v83) as u64)));
			v108 = ((v91.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v109 = a4.wrapping_add(v108);
			v110 = a5.wrapping_add(v108);
			v113 = add_r(splat(a27.wrapping_sub(v95).wrapping_mul(8u32) as u32), a28);
			v118 = (((v109.wrapping_add((((0u32.wrapping_add(v84) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v119 = cge_r(v113, splat(v118 as u32));
			v120 = v119;
			v121 = bic_r(v24, v120);
			v122 = any(&v121);
			if v122 {
				'b8: {
					v125 = (((v110.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v126 = (v125 != 0u32);
					if v126 {
						v141 = splat(if v126 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v137 = (((v110.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v139 = bsl_r(v121, splat(if ((v137 != 0u32)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
						v141 = v139;
						break 'b8;
					}
				}
				v142 = bsl_r(v121, v141, v119);
				v129 = v142;
				break 'b7;
			} else {
				v129 = v119;
				break 'b7;
			}
		}
		v130 = v129;
		v131 = and_r(v24, v130);
		v132 = bic_r(v24, v131);
		v133 = any(&v132);
		if v133 {
			v145 = cne_r(v113, splat(0u32 as u32));
			v146 = and_r(v132, v145);
			v147 = orr_r(v131, v146);
			v148 = bic_r(v132, v147);
			v149 = any(&v148);
			if v149 {
				v153 = (((v99.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v154 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v148, v85, v153);
				v156 = (((v99.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v157 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v148, v85, v156);
				v159 = (((v99.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v160 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v148, v85, v159);
				v162 = (((v99.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v163 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v148, v85, v162);
				v165 = (((v99.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v166 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v148, v85, v165);
				v168 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v169 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v148, v85, v168);
				v170 = (((v102 as u64)) as *const u32).read_unaligned();
				v172 = (((v102.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v174 = (((v166.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v175 = (cx.fp as u64).wrapping_add(22528);
				v176 = v99.wrapping_add(56u64);
				v177 = (((v176 as u64)) as *const u32).read_unaligned();
				v178 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v148, v85, v177);
				v179 = v99.wrapping_add(60u64);
				v180 = (((v179 as u64)) as *const u32).read_unaligned();
				v181 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v148, v85, v180);
				v182 = (cx.fp as u64).wrapping_add(24064);
				i5cb6d132dbf65f77(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v148, v99, v178, v181, 5u32, v172, 2u32);
				v184 = (cx.fp as u64).wrapping_add(34816);
				core::ptr::copy((v184 as u64) as *const u8, (v182 as u64) as *mut u8, 48);
				core::ptr::copy((v182 as u64) as *const u8, (v175 as u64) as *mut u8, 48);
				(v189, v190, v191) = (v148, splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v192 = any(&v189);
						if v192 {
							v205 = clt_r(v190, splat(v174 as u32));
							v206 = and_r(v189, v205);
							v207 = any(&v206);
							if v207 {
								'b23: {
									v210 = (words2(v190)[first(&v206) & 7] as u32);
									v211 = ic3af75f240802f9a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v206, v154, v163, v166, v210, v170, v172);
									v212 = (v211 != 4294967295u32);
									if v212 {
										v215 = i03c284fcdfa0a3d3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v206, v154, v163, v166, v210, v170);
										v216 = bsl_r(v206, v215, splat(if v212 { u32::MAX } else { 0 }));
										v219 = v216;
										break 'b23;
									} else {
										v219 = splat(if v212 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								v220 = v219;
								v221 = and_r(v206, v220);
								v223 = bsl_r(v221, add_r(v191, splat(1u32 as u32)), v191);
								v224 = bic_r(v206, v147);
								v225 = any(&v224);
								if v225 {
									v228 = bsl_r(v224, add_r(v190, splat(1u32 as u32)), v190);
									(v189, v190, v191) = (v224, v228, v223);
									continue 'l13;
								} else {
									v194 = v223;
									break 'b18;
								}
							} else {
								v194 = v191;
								break 'b18;
							}
						} else {
							v194 = v191;
							break 'b18;
						}
					}
					'b24: {
						v195 = (((v176 as u64)) as *const u32).read_unaligned();
						v196 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v148, v85, v195);
						v198 = (((v196.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v199 = cgt_r(v194, splat(0u32 as u32));
						v200 = v199;
						v201 = and_r(v148, v200);
						v202 = any(&v201);
						if v202 {
							v235 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v198 as u32), v194))), R([vdupq_n_u32(0); 2])))[first(&v201) & 7] as u64);
							v236 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v201, v110, 14u32, v235);
							v238 = bsl_r(v201, splat(if ((!v236)) { u32::MAX } else { 0 }), v199);
							v241 = v238;
							break 'b24;
						} else {
							v241 = v199;
							break 'b24;
						}
					}
					v242 = v241;
					v243 = and_r(v148, v242);
					v244 = orr_r(v147, v243);
					v245 = bic_r(v148, v244);
					v246 = any(&v245);
					if v246 {
						'b31: {
							v248 = (((v176 as u64)) as *const u32).read_unaligned();
							v249 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v245, v85, v248);
							v251 = (((v249.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v252 = (v251 != 0u32);
							if v252 {
								v256 = (((v249.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v257 = (v256 == 0u32);
								v260 = v257;
								break 'b31;
							} else {
								v260 = v252;
								break 'b31;
							}
						}
						'b35: {
							v261 = splat(if v260 { u32::MAX } else { 0 });
							v262 = and_r(v245, v261);
							v263 = any(&v262);
							if v263 {
								(v271, v272, v273, v274) = (v262, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
								'l34: loop {
									'b42: {
										v275 = any(&v271);
										if v275 {
											v283 = clt_r(v272, splat(8u32 as u32));
											v284 = and_r(v271, v283);
											v285 = any(&v284);
											if v285 {
												'b51: {
													v289 = add_r(splat(v172.wrapping_mul(8u32) as u32), v272);
													v291 = (((v163.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
													v294 = add_r(add_r(splat(v291 as u32), mul_r(splat(128u32 as u32), v289)), splat(8u32 as u32));
													v297 = ld_u32((0u64.wrapping_add((v163 as u64))) as *const u8, ix_on(v284, v294), 1);
													v300 = ceq_r(cne_r(v297, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
													v301 = and_r(v284, v300);
													v302 = bic_r(v284, v301);
													v303 = bic_r(v302, v244);
													v304 = any(&v303);
													if v304 {
														v307 = bsl_r(v303, splat(if true { u32::MAX } else { 0 }), v273);
														v308 = add_r(splat(5u32 as u32), v272);
														v312 = ld_u32((0u64.wrapping_add((v99 as u64))) as *const u8, ix_on(v303, v308), 4);
														v313 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v303, v85, v312);
														v315 = lda_u32(add64(v313, splat64(328u64 as u64)), v303);
														v317 = ceq_r(v315, splat(810440018u32 as u32));
														v318 = and_r(v303, v317);
														v320 = lda_u32(add64(v313, splat64(332u64 as u64)), v318);
														v322 = bsl_r(v318, add_r(v274, v320), v274);
														(v325, v326) = (v307, v322);
														break 'b51;
													} else {
														(v325, v326) = (v273, v274);
														break 'b51;
													}
												}
												v327 = bic_r(v284, v244);
												v328 = any(&v327);
												if v328 {
													v331 = bsl_r(v327, add_r(v272, splat(1u32 as u32)), v272);
													(v271, v272, v273, v274) = (v327, v331, v325, v326);
													continue 'l34;
												} else {
													(v277, v278) = (v326, v325);
													break 'b42;
												}
											} else {
												(v277, v278) = (v274, v273);
												break 'b42;
											}
										} else {
											(v277, v278) = (v274, v273);
											break 'b42;
										}
									}
									v279 = bic_r(v262, v244);
									v280 = any(&v279);
									if v280 {
										(v336, v337, v338) = (v279, splat(0u32 as u32), v277);
										'l52: loop {
											'b65: {
												v339 = any(&v336);
												if v339 {
													v347 = (((v163.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
													v349 = clt_r(v337, splat(v347 as u32));
													v350 = and_r(v336, v349);
													v351 = any(&v350);
													if v351 {
														'b82: {
															v354 = mul_r(splat(8u32 as u32), v337);
															v357 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v354, splat(4u32 as u32))));
															v360 = ld_u32((0u64.wrapping_add((v163 as u64))) as *const u8, ix_on(v350, v357), 1);
															v361 = cne_r(v360, splat(4294967295u32 as u32));
															v362 = v361;
															v363 = and_r(v350, v362);
															v366 = and_r(v361, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v360.0[r], vdupq_n_s32(-3)))), splat(v172 as u32)));
															v367 = v366;
															v368 = and_r(v350, v367);
															v369 = any(&v368);
															if v369 {
																v373 = (((v163.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v376 = add_r(add_r(splat(v373 as u32), mul_r(splat(128u32 as u32), v360)), splat(8u32 as u32));
																v379 = ld_u32((0u64.wrapping_add((v163 as u64))) as *const u8, ix_on(v368, v376), 1);
																v381 = bsl_r(v368, cne_r(v379, splat(0u32 as u32)), v366);
																v384 = v381;
																break 'b82;
															} else {
																v384 = v366;
																break 'b82;
															}
														}
														'b104: {
															v385 = v384;
															v386 = and_r(v350, v385);
															v387 = any(&v386);
															if v387 {
																v391 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v354, splat(2u32 as u32))));
																v394 = ld_u32((0u64.wrapping_add((v163 as u64))) as *const u8, ix_on(v386, v391), 1);
																v395 = ie97e584a0d4606ad(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v386, v85, v394);
																v397 = bsl_r(v386, add_r(v338, v395), v338);
																v400 = v397;
																break 'b104;
															} else {
																v400 = v338;
																break 'b104;
															}
														}
														v401 = bic_r(v350, v244);
														v402 = any(&v401);
														if v402 {
															v405 = bsl_r(v401, add_r(v337, splat(1u32 as u32)), v337);
															(v336, v337, v338) = (v401, v405, v400);
															continue 'l52;
														} else {
															v341 = v400;
															break 'b65;
														}
													} else {
														v341 = v338;
														break 'b65;
													}
												} else {
													v341 = v338;
													break 'b65;
												}
											}
											v342 = v278;
											v343 = and_r(v279, v342);
											v344 = any(&v343);
											if v344 {
												(v410, v411) = (v343, splat(16u32 as u32));
												'l83: loop {
													'b107: {
														v412 = any(&v410);
														if v412 {
															v427 = clt_r(v411, mul_r(splat(2u32 as u32), v341));
															v428 = and_r(v410, v427);
															v429 = any(&v428);
															if v429 {
																v433 = bsl_r(v428, mul_r(v411, splat(2u32 as u32)), v411);
																v434 = bic_r(v428, v244);
																(v410, v411) = (v434, v433);
																continue 'l83;
															} else {
																break 'b107;
															}
														} else {
															break 'b107;
														}
													}
													v414 = bic_r(v343, v244);
													v416 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v411));
													v417 = add_r(v416, splat(4u32 as u32));
													v418 = add_r(v417, splat(160u32 as u32));
													v420 = (((base_on(&v414, (v154.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													v422 = (((base_on(&v414, (v154.wrapping_add(528u64) as u64)) as u64)) as *const u32).read_unaligned();
													v423 = v420.wrapping_add(v422);
													(v437, v438, v439, v440) = (v414, splat(0u32 as u32), splat(0u32 as u32), v418);
													'l119: loop {
														'b139: {
															v441 = any(&v437);
															if v441 {
																v448 = clt_r(v438, splat(v423 as u32));
																v449 = and_r(v437, v448);
																v450 = any(&v449);
																if v450 {
																	v453 = (words2(v438)[first(&v449) & 7] as u32);
																	v454 = i7af7547b0a3ef9cb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v449, v154, v453);
																	v456 = (((v154.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																	v461 = (((v154.wrapping_add(((v456.wrapping_add(4u32.wrapping_mul(v454)) as u64))) as u64)) as *const u32).read_unaligned();
																	v465 = (((v154.wrapping_add(((v461.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(v468, v469, v470, v471) = (v449, splat(1u32 as u32), v439, v440);
																	'l145: loop {
																		'b164: {
																			v472 = any(&v468);
																			if v472 {
																				v480 = clt_r(v469, splat(v465 as u32));
																				v481 = and_r(v468, v480);
																				v482 = any(&v481);
																				if v482 {
																					'b187: {
																						v485 = (words2(v438)[first(&v481) & 7] as u32);
																						v486 = (words2(v469)[first(&v481) & 7] as u32);
																						v487 = ifb0ea354471bf9a1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v481, v154, v163, v172, v485, v486);
																						if ((v487 == 0u32)) {
																							(v497, v498) = (v470, v471);
																							break 'b187;
																						} else {
																							v492 = idaf05a27777c9a2f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v481, v154, v163, v172, v485, v486, v487);
																							if ((!v492)) {
																								(v497, v498) = (v470, v471);
																								break 'b187;
																							} else {
																								if v482 {
																									'b208: {
																										v508 = (((v99.wrapping_add((((5u32.wrapping_add(((v487.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v509 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v481, v85, v508);
																										v511 = (((v509.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																										if ((v511 == 810440018u32)) {
																											v516 = (((v509.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																											v519 = v516;
																											break 'b208;
																										} else {
																											v519 = 0u32;
																											break 'b208;
																										}
																									}
																									(v521, v522) = (v481, splat(16u32 as u32));
																									'l212: loop {
																										'b225: {
																											v523 = any(&v521);
																											if v523 {
																												v535 = clt_r(v522, splat(2u32.wrapping_mul(v519) as u32));
																												v536 = and_r(v521, v535);
																												v537 = any(&v536);
																												if v537 {
																													v541 = bsl_r(v536, mul_r(v522, splat(2u32 as u32)), v522);
																													v542 = bic_r(v536, v244);
																													(v521, v522) = (v542, v541);
																													continue 'l212;
																												} else {
																													break 'b225;
																												}
																											} else {
																												break 'b225;
																											}
																										}
																										v525 = bic_r(v481, v244);
																										v527 = bsl_r(v525, add_r(v470, splat(1u32 as u32)), v470);
																										v531 = bsl_r(v525, add_r(v471, mul_r(splat(4u32 as u32), add_r(v522, splat(v519 as u32)))), v471);
																										(v497, v498) = (v527, v531);
																										break 'b187;
																									}
																								} else {
																									(v497, v498) = (v470, v471);
																									break 'b187;
																								}
																							}
																						}
																					}
																					v499 = bic_r(v481, v244);
																					v500 = any(&v499);
																					if v500 {
																						v546 = bsl_r(v499, add_r(v469, splat(1u32 as u32)), v469);
																						(v468, v469, v470, v471) = (v499, v546, v497, v498);
																						continue 'l145;
																					} else {
																						(v474, v475) = (v497, v498);
																						break 'b164;
																					}
																				} else {
																					(v474, v475) = (v470, v471);
																					break 'b164;
																				}
																			} else {
																				(v474, v475) = (v470, v471);
																				break 'b164;
																			}
																		}
																		v476 = bic_r(v449, v244);
																		v477 = any(&v476);
																		if v477 {
																			v550 = bsl_r(v476, add_r(v438, splat(1u32 as u32)), v438);
																			(v437, v438, v439, v440) = (v476, v550, v474, v475);
																			continue 'l119;
																		} else {
																			(v443, v444) = (v474, v475);
																			break 'b139;
																		}
																	}
																} else {
																	(v443, v444) = (v439, v440);
																	break 'b139;
																}
															} else {
																(v443, v444) = (v439, v440);
																break 'b139;
															}
														}
														v445 = any(&v414);
														if v445 {
															'b165: {
																v554 = cgt_r(v443, splat(8u32 as u32));
																v555 = and_r(v414, v554);
																v556 = any(&v555);
																if v556 {
																	{ let a = [(v249.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v555); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
																	v561 = v110.wrapping_add(360u64);
																	(((v561 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v564 = orr_r(v244, v555);
																	v567 = v564;
																	break 'b165;
																} else {
																	v567 = v244;
																	break 'b165;
																}
															}
															v568 = bic_r(v414, v567);
															v569 = any(&v568);
															if v569 {
																v572 = (l64(cat_w(v444, R([vdupq_n_u32(0); 2])))[first(&v568) & 7] as u64);
																v573 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v568, v110, 15u32, v572);
																if ((!v573)) {
																	v577 = orr_r(v567, v568);
																	v267 = v577;
																	break 'b35;
																} else {
																	if v569 {
																		v580 = (((v179 as u64)) as *const u32).read_unaligned();
																		v581 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v568, v85, v580);
																		(v584, v585) = (v568, splat(0u32 as u32));
																		'l205: loop {
																			'b215: {
																				v586 = any(&v584);
																				if v586 {
																					v595 = clt_r(v585, v411);
																					v596 = and_r(v584, v595);
																					v597 = any(&v596);
																					if v597 {
																						v601 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v585));
																						{ let i = words2(v601); stj_u32(v596, splat(0u32 as u32), |j| ((0u64.wrapping_add((v581 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v605 = bic_r(v596, v567);
																						v606 = any(&v605);
																						if v606 {
																							v610 = bsl_r(v605, add_r(v585, splat(1u32 as u32)), v585);
																							(v584, v585) = (v605, v610);
																							continue 'l205;
																						} else {
																							break 'b215;
																						}
																					} else {
																						break 'b215;
																					}
																				} else {
																					break 'b215;
																				}
																			}
																			(((v581.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v411)[last(&v568)] as u32));
																			{ let i = words2(v416); stj_u32(v568, v443, |j| ((0u64.wrapping_add((v581 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			(v613, v614, v615, v616) = (v568, splat(0u32 as u32), splat(0u32 as u32), v418);
																			'l222: loop {
																				'b230: {
																					v617 = any(&v613);
																					if v617 {
																						v621 = clt_r(v614, splat(v423 as u32));
																						v622 = and_r(v613, v621);
																						v623 = any(&v622);
																						if v623 {
																							v626 = (words2(v614)[first(&v622) & 7] as u32);
																							v627 = i7af7547b0a3ef9cb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v622, v154, v626);
																							v629 = (((v154.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																							v634 = (((v154.wrapping_add(((v629.wrapping_add(4u32.wrapping_mul(v627)) as u64))) as u64)) as *const u32).read_unaligned();
																							v638 = (((v154.wrapping_add(((v634.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																							(v641, v642, v643, v644) = (v622, splat(1u32 as u32), v615, v616);
																							'l231: loop {
																								'b238: {
																									v645 = any(&v641);
																									if v645 {
																										v653 = clt_r(v642, splat(v638 as u32));
																										v654 = and_r(v641, v653);
																										v655 = any(&v654);
																										if v655 {
																											'b243: {
																												v658 = (words2(v614)[first(&v654) & 7] as u32);
																												v659 = (words2(v642)[first(&v654) & 7] as u32);
																												v660 = ifb0ea354471bf9a1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v654, v154, v163, v172, v658, v659);
																												if ((v660 == 0u32)) {
																													(v670, v671) = (v643, v644);
																													break 'b243;
																												} else {
																													v665 = idaf05a27777c9a2f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v654, v154, v163, v172, v658, v659, v660);
																													if ((!v665)) {
																														(v670, v671) = (v643, v644);
																														break 'b243;
																													} else {
																														if v655 {
																															'b252: {
																																v675 = v660.wrapping_sub(1u32);
																																v676 = (v675 & 255u32);
																																v678 = add_r(v417, mul_r(splat(20u32 as u32), v643));
																																v683 = (((v99.wrapping_add((((5u32.wrapping_add(v676) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																																v684 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v654, v85, v683);
																																v686 = (((v684.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																																if ((v686 == 810440018u32)) {
																																	v691 = (((v684.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																	v694 = v691;
																																	break 'b252;
																																} else {
																																	v694 = 0u32;
																																	break 'b252;
																																}
																															}
																															(v696, v697) = (v654, splat(16u32 as u32));
																															'l253: loop {
																																'b258: {
																																	v698 = any(&v696);
																																	if v698 {
																																		v727 = clt_r(v697, splat(2u32.wrapping_mul(v694) as u32));
																																		v728 = and_r(v696, v727);
																																		v729 = any(&v728);
																																		if v729 {
																																			v733 = bsl_r(v728, mul_r(v697, splat(2u32 as u32)), v697);
																																			v734 = bic_r(v728, v567);
																																			(v696, v697) = (v734, v733);
																																			continue 'l253;
																																		} else {
																																			break 'b258;
																																		}
																																	} else {
																																		break 'b258;
																																	}
																																}
																																v700 = bic_r(v654, v567);
																																v701 = add_r(v678, splat(0u32 as u32));
																																{ let i = words2(v701); stj_u32(v700, splat(v676 as u32), |j| ((0u64.wrapping_add((v581 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v705 = add_r(v678, splat(4u32 as u32));
																																v707 = add64(splat64(v581 as u64), cat_w(v705, R([vdupq_n_u32(0); 2])));
																																{ let i = words2(v705); stj_u32(v700, splat(v675.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v581 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v710 = add_r(v678, splat(8u32 as u32));
																																{ let i = words2(v710); stj_u32(v700, v697, |j| ((0u64.wrapping_add((v581 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v714 = add_r(v678, splat(12u32 as u32));
																																{ let i = words2(v714); stj_u32(v700, v644, |j| ((0u64.wrapping_add((v581 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v718 = add_r(v678, splat(16u32 as u32));
																																v720 = add64(splat64(v581 as u64), cat_w(v718, R([vdupq_n_u32(0); 2])));
																																{ let i = words2(v718); stj_u32(v700, add_r(v644, mul_r(splat(4u32 as u32), v697)), |j| ((0u64.wrapping_add((v581 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																(v737, v738) = (v700, splat(0u32 as u32));
																																'l259: loop {
																																	'b264: {
																																		v739 = any(&v737);
																																		if v739 {
																																			v749 = clt_r(v738, v697);
																																			v750 = and_r(v737, v749);
																																			v751 = any(&v750);
																																			if v751 {
																																				v755 = add_r(v644, mul_r(splat(4u32 as u32), v738));
																																				{ let i = words2(v755); stj_u32(v750, splat(0u32 as u32), |j| ((0u64.wrapping_add((v581 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																				v759 = bic_r(v750, v567);
																																				v760 = any(&v759);
																																				if v760 {
																																					v764 = bsl_r(v759, add_r(v738, splat(1u32 as u32)), v738);
																																					(v737, v738) = (v759, v764);
																																					continue 'l259;
																																				} else {
																																					break 'b264;
																																				}
																																			} else {
																																				break 'b264;
																																			}
																																		} else {
																																			break 'b264;
																																		}
																																	}
																																	v744 = bsl_r(v700, add_r(v644, mul_r(splat(4u32 as u32), add_r(v697, splat(v694 as u32)))), v644);
																																	v746 = bsl_r(v700, add_r(v643, splat(1u32 as u32)), v643);
																																	(v670, v671) = (v746, v744);
																																	break 'b243;
																																}
																															}
																														} else {
																															(v670, v671) = (v643, v644);
																															break 'b243;
																														}
																													}
																												}
																											}
																											v672 = bic_r(v654, v567);
																											v673 = any(&v672);
																											if v673 {
																												v768 = bsl_r(v672, add_r(v642, splat(1u32 as u32)), v642);
																												(v641, v642, v643, v644) = (v672, v768, v670, v671);
																												continue 'l231;
																											} else {
																												(v647, v648) = (v670, v671);
																												break 'b238;
																											}
																										} else {
																											(v647, v648) = (v643, v644);
																											break 'b238;
																										}
																									} else {
																										(v647, v648) = (v643, v644);
																										break 'b238;
																									}
																								}
																								v649 = bic_r(v622, v567);
																								v650 = any(&v649);
																								if v650 {
																									v772 = bsl_r(v649, add_r(v614, splat(1u32 as u32)), v614);
																									(v613, v614, v615, v616) = (v649, v772, v647, v648);
																									continue 'l222;
																								} else {
																									break 'b230;
																								}
																							}
																						} else {
																							break 'b230;
																						}
																					} else {
																						break 'b230;
																					}
																				}
																				if v569 {
																					(((v249.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words2(v411)[last(&v568)] as u32));
																					v267 = v567;
																					break 'b35;
																				} else {
																					v267 = v567;
																					break 'b35;
																				}
																			}
																		}
																	} else {
																		v267 = v567;
																		break 'b35;
																	}
																}
															} else {
																v267 = v567;
																break 'b35;
															}
														} else {
															v267 = v244;
															break 'b35;
														}
													}
												}
											} else {
												v267 = v244;
												break 'b35;
											}
										}
									} else {
										v267 = v244;
										break 'b35;
									}
								}
							} else {
								v267 = v244;
								break 'b35;
							}
						}
						v268 = bic_r(v245, v267);
						v269 = any(&v268);
						if v269 {
							'b50: {
								if v269 {
									(v781, v782) = (0u32, splat64(0u64 as u64));
									'l49: loop {
										(v788, v789, v790) = (v268, splat(0u32 as u32), splat(0u32 as u32));
										'l53: loop {
											'b68: {
												v791 = any(&v788);
												if v791 {
													v802 = clt_r(v789, splat(v174 as u32));
													v803 = and_r(v788, v802);
													v804 = any(&v803);
													if v804 {
														'b84: {
															v807 = ifc20eb709d09ef0c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v803, v85, v154, v157, v160, v163, v175, v166, v169, v789, v170, v172);
															v808 = cne_r(v807, splat(4294967295u32 as u32));
															v809 = v808;
															v810 = and_r(v803, v809);
															v811 = any(&v810);
															if v811 {
																v814 = i96547ff8d674253c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v810, v154, v163, v166, v789, v170);
																v818 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v814), splat(4u32 as u32))));
																v821 = ld_u32((0u64.wrapping_add((v163 as u64))) as *const u8, ix_on(v810, v818), 1);
																v824 = bsl_r(v810, ceq_r(and_r(v821, splat(7)), splat(v781 as u32)), v808);
																v827 = v824;
																break 'b84;
															} else {
																v827 = v808;
																break 'b84;
															}
														}
														'b108: {
															v828 = v827;
															v829 = and_r(v803, v828);
															v830 = any(&v829);
															if v830 {
																v832 = (words2(v807)[first(&v829) & 7] as u32);
																v833 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v829, v169, v832);
																v835 = bsl_r(v829, add_r(v790, splat(v833 as u32)), v790);
																v838 = v835;
																break 'b108;
															} else {
																v838 = v790;
																break 'b108;
															}
														}
														v839 = bic_r(v803, v267);
														v840 = any(&v839);
														if v840 {
															v843 = bsl_r(v839, add_r(v789, splat(1u32 as u32)), v789);
															(v788, v789, v790) = (v839, v843, v838);
															continue 'l53;
														} else {
															v793 = v838;
															break 'b68;
														}
													} else {
														v793 = v790;
														break 'b68;
													}
												} else {
													v793 = v790;
													break 'b68;
												}
											}
											'b86: {
												v795 = ceq_r(v793, splat(0u32 as u32));
												v796 = and_r(v268, v795);
												v797 = bic_r(v268, v796);
												v798 = bic_r(v797, v267);
												v799 = any(&v798);
												if v799 {
													v850 = (((v99.wrapping_add((((5u32.wrapping_add(v781) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v851 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v798, v85, v850);
													v852 = (words2(v793)[first(&v798) & 7] as u32);
													v853 = i792c6eec1cd60777(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v798, v851, v852);
													v855 = ceq_r(v853, splat(4294967295u32 as u32));
													v856 = bic_r(v798, v855);
													v857 = bsl_r(v856, v853, splat(268435455u32 as u32));
													(v862, v863, v864, v865) = (v798, splat(0u32 as u32), v857, v782);
													'l85: loop {
														v866 = any(&v862);
														if v866 {
															v869 = clt_r(v863, splat(v174 as u32));
															v870 = and_r(v862, v869);
															v871 = any(&v870);
															if v871 {
																'b132: {
																	v874 = ifc20eb709d09ef0c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v870, v85, v154, v157, v160, v163, v175, v166, v169, v863, v170, v172);
																	v875 = ceq_r(v874, splat(4294967295u32 as u32));
																	v876 = v875;
																	v877 = bic_r(v870, v876);
																	v878 = any(&v877);
																	if v878 {
																		v881 = i96547ff8d674253c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v877, v154, v163, v166, v863, v170);
																		v885 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v881), splat(4u32 as u32))));
																		v888 = ld_u32((0u64.wrapping_add((v163 as u64))) as *const u8, ix_on(v877, v885), 1);
																		v891 = bsl_r(v877, cne_r(and_r(v888, splat(7)), splat(v781 as u32)), v875);
																		v894 = v891;
																		break 'b132;
																	} else {
																		v894 = v875;
																		break 'b132;
																	}
																}
																'b148: {
																	v895 = v894;
																	v896 = bic_r(v870, v895);
																	v897 = any(&v896);
																	if v897 {
																		v899 = (words2(v874)[first(&v896) & 7] as u32);
																		v900 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v896, v169, v899);
																		v902 = bsl_r(v896, splat(if ((v900 == 0u32)) { u32::MAX } else { 0 }), v894);
																		v905 = v902;
																		break 'b148;
																	} else {
																		v905 = v894;
																		break 'b148;
																	}
																}
																'b168: {
																	v906 = v905;
																	v907 = and_r(v870, v906);
																	v908 = bic_r(v870, v907);
																	v909 = bic_r(v908, v267);
																	v910 = any(&v909);
																	if v910 {
																		v915 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v874), splat(3u32 as u32))));
																		{ let i = words2(v915); stj_u32(v909, v864, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v920 = cne_r(v864, splat(268435455u32 as u32));
																		v921 = and_r(v909, v920);
																		v922 = any(&v921);
																		if v922 {
																			v930 = (words2(v874)[first(&v921) & 7] as u32);
																			v931 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v921, v169, v930);
																			v933 = bsl_r(v921, add_r(v864, splat(v931 as u32)), v864);
																			v934 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v921, v169, v930);
																			v937 = bsl_w(v921, add64(v865, splat64(((v934 as u64)) as u64)), v865);
																			(v925, v926) = (v933, v937);
																			break 'b168;
																		} else {
																			(v925, v926) = (v864, v865);
																			break 'b168;
																		}
																	} else {
																		(v925, v926) = (v864, v865);
																		break 'b168;
																	}
																}
																v927 = bic_r(v870, v267);
																v928 = any(&v927);
																if v928 {
																	v941 = bsl_r(v927, add_r(v863, splat(1u32 as u32)), v863);
																	(v862, v863, v864, v865) = (v927, v941, v925, v926);
																	continue 'l85;
																} else {
																	v860 = v926;
																	break 'b86;
																}
															} else {
																v860 = v865;
																break 'b86;
															}
														} else {
															v860 = v865;
															break 'b86;
														}
													}
												} else {
													v860 = v782;
													break 'b86;
												}
											}
											if v269 {
												v944 = v781.wrapping_add(1u32);
												if v269 {
													if ((v944 < 8u32)) {
														(v781, v782) = (v944, v860);
														continue 'l49;
													} else {
														v784 = v860;
														break 'b50;
													}
												} else {
													v784 = v860;
													break 'b50;
												}
											} else {
												v784 = v860;
												break 'b50;
											}
										}
									}
								} else {
									v784 = splat64(0u64 as u64);
									break 'b50;
								}
							}
							if v269 {
								(v954, v955, v956) = (v268, splat(0u32 as u32), splat(v198 as u32));
								'l62: loop {
									'b81: {
										v957 = any(&v954);
										if v957 {
											v962 = clt_r(v955, splat(v174 as u32));
											v963 = and_r(v954, v962);
											v964 = any(&v963);
											if v964 {
												'b101: {
													v967 = (words2(v955)[first(&v963) & 7] as u32);
													v968 = ic3af75f240802f9a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v963, v154, v163, v166, v967, v170, v172);
													v969 = (v968 == 4294967295u32);
													if v969 {
														v977 = splat(if v969 { u32::MAX } else { 0 });
														break 'b101;
													} else {
														v973 = i03c284fcdfa0a3d3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v963, v154, v163, v166, v967, v170);
														v975 = bsl_r(v963, ceq_r(v973, R([vdupq_n_u32(0); 2])), splat(if v969 { u32::MAX } else { 0 }));
														v977 = v975;
														break 'b101;
													}
												}
												'b126: {
													v978 = v977;
													v979 = and_r(v963, v978);
													v980 = bic_r(v963, v979);
													v981 = bic_r(v980, v267);
													v982 = any(&v981);
													if v982 {
														v985 = (((v166.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
														v989 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v985 as u32), v955), splat(3u32 as u32))));
														v991 = add64(splat64(v166 as u64), cat_w(v989, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v989); stj_u32(v981, orr_r(splat(1610612736u32 as u32), v956), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v995 = bsl_r(v981, add_r(v956, splat(1u32 as u32)), v956);
														v998 = v995;
														break 'b126;
													} else {
														v998 = v956;
														break 'b126;
													}
												}
												v999 = bic_r(v963, v267);
												v1000 = any(&v999);
												if v1000 {
													v1003 = bsl_r(v999, add_r(v955, splat(1u32 as u32)), v955);
													(v954, v955, v956) = (v999, v1003, v998);
													continue 'l62;
												} else {
													v959 = v998;
													break 'b81;
												}
											} else {
												v959 = v956;
												break 'b81;
											}
										} else {
											v959 = v956;
											break 'b81;
										}
									}
									if v269 {
										'b116: {
											(((v249.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v959)[last(&v268)] as u32));
											if v269 {
												(v1010, v1011) = (0u32, v784);
												'l115: loop {
													(v1017, v1018, v1019) = (v268, splat(0u32 as u32), splat(0u32 as u32));
													'l127: loop {
														'b144: {
															v1020 = any(&v1017);
															if v1020 {
																v1031 = clt_r(v1018, splat(v174 as u32));
																v1032 = and_r(v1017, v1031);
																v1033 = any(&v1032);
																if v1033 {
																	'b159: {
																		v1036 = (words2(v1018)[first(&v1032) & 7] as u32);
																		v1037 = ic3af75f240802f9a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1032, v154, v163, v166, v1036, v170, v172);
																		v1038 = (v1037 == v1010);
																		if v1038 {
																			v1041 = i03c284fcdfa0a3d3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1032, v154, v163, v166, v1036, v170);
																			v1043 = bsl_r(v1032, ceq_r(v1041, R([vdupq_n_u32(0); 2])), splat(if v1038 { u32::MAX } else { 0 }));
																			v1046 = v1043;
																			break 'b159;
																		} else {
																			v1046 = splat(if v1038 { u32::MAX } else { 0 });
																			break 'b159;
																		}
																	}
																	v1047 = v1046;
																	v1048 = and_r(v1032, v1047);
																	v1050 = bsl_r(v1048, add_r(v1019, splat(1u32 as u32)), v1019);
																	v1051 = bic_r(v1032, v267);
																	v1052 = any(&v1051);
																	if v1052 {
																		v1055 = bsl_r(v1051, add_r(v1018, splat(1u32 as u32)), v1018);
																		(v1017, v1018, v1019) = (v1051, v1055, v1050);
																		continue 'l127;
																	} else {
																		v1022 = v1050;
																		break 'b144;
																	}
																} else {
																	v1022 = v1019;
																	break 'b144;
																}
															} else {
																v1022 = v1019;
																break 'b144;
															}
														}
														'b161: {
															v1024 = ceq_r(v1022, splat(0u32 as u32));
															v1025 = and_r(v268, v1024);
															v1026 = bic_r(v268, v1025);
															v1027 = bic_r(v1026, v267);
															v1028 = any(&v1027);
															if v1028 {
																v1062 = (((v99.wrapping_add((((5u32.wrapping_add(v1010) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																v1063 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1027, v85, v1062);
																v1064 = (words2(v1022)[first(&v1027) & 7] as u32);
																v1065 = i792c6eec1cd60777(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1027, v1063, v1064);
																v1067 = ceq_r(v1065, splat(4294967295u32 as u32));
																v1068 = bic_r(v1027, v1067);
																v1069 = bsl_r(v1068, v1065, splat(268435455u32 as u32));
																(v1074, v1075, v1076, v1077) = (v1027, splat(0u32 as u32), v1069, v1011);
																'l160: loop {
																	v1078 = any(&v1074);
																	if v1078 {
																		v1081 = clt_r(v1075, splat(v174 as u32));
																		v1082 = and_r(v1074, v1081);
																		v1083 = any(&v1082);
																		if v1083 {
																			'b202: {
																				v1086 = (words2(v1075)[first(&v1082) & 7] as u32);
																				v1087 = ic3af75f240802f9a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1082, v154, v163, v166, v1086, v170, v172);
																				v1088 = (v1087 != v1010);
																				if v1088 {
																					v1095 = splat(if v1088 { u32::MAX } else { 0 });
																					break 'b202;
																				} else {
																					v1092 = i03c284fcdfa0a3d3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1082, v154, v163, v166, v1086, v170);
																					v1093 = bsl_r(v1082, v1092, splat(if v1088 { u32::MAX } else { 0 }));
																					v1095 = v1093;
																					break 'b202;
																				}
																			}
																			'b211: {
																				v1096 = v1095;
																				v1097 = and_r(v1082, v1096);
																				v1098 = bic_r(v1082, v1097);
																				v1099 = bic_r(v1098, v267);
																				v1100 = any(&v1099);
																				if v1100 {
																					v1103 = (((v166.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1107 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v1103 as u32), v1075), splat(3u32 as u32))));
																					v1109 = add64(splat64(v166 as u64), cat_w(v1107, R([vdupq_n_u32(0); 2])));
																					{ let i = words2(v1107); stj_u32(v1099, orr_r(splat(1610612736u32 as u32), v1076), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v1113 = cne_r(v1076, splat(268435455u32 as u32));
																					v1114 = and_r(v1099, v1113);
																					v1116 = bsl_r(v1114, add_r(v1076, splat(1u32 as u32)), v1076);
																					v1118 = bsl_w(v1114, add64(v1077, splat64(1u64 as u64)), v1077);
																					(v1121, v1122) = (v1116, v1118);
																					break 'b211;
																				} else {
																					(v1121, v1122) = (v1076, v1077);
																					break 'b211;
																				}
																			}
																			v1123 = bic_r(v1082, v267);
																			v1124 = any(&v1123);
																			if v1124 {
																				v1127 = bsl_r(v1123, add_r(v1075, splat(1u32 as u32)), v1075);
																				(v1074, v1075, v1076, v1077) = (v1123, v1127, v1121, v1122);
																				continue 'l160;
																			} else {
																				v1072 = v1122;
																				break 'b161;
																			}
																		} else {
																			v1072 = v1077;
																			break 'b161;
																		}
																	} else {
																		v1072 = v1077;
																		break 'b161;
																	}
																}
															} else {
																v1072 = v1011;
																break 'b161;
															}
														}
														if v269 {
															v1130 = v1010.wrapping_add(1u32);
															if v269 {
																if ((v1130 < 8u32)) {
																	(v1010, v1011) = (v1130, v1072);
																	continue 'l115;
																} else {
																	v1013 = v1072;
																	break 'b116;
																}
															} else {
																v1013 = v1072;
																break 'b116;
															}
														} else {
															v1013 = v1072;
															break 'b116;
														}
													}
												}
											} else {
												v1013 = v784;
												break 'b116;
											}
										}
										if v269 {
											v1138 = v249.wrapping_add(344u64);
											v1139 = (((v1138 as u64)) as *const u64).read_unaligned();
											(((v1138 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1139 as u64), v1013))[last(&v268)] as u64));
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
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `anti_rows_clear`'s chunk of every lane.
pub(super) unsafe fn if21193d92f8ef8ef(cx: Cx) {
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
	i867e45dcdca54084(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_rowsout_items_n`, called.
pub(super) unsafe fn if232bc09f26fa21f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v20: R<4>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v79: R<2>;
	let mut v83: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v99: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	'b4: {
		v2 = k;
		v14 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v15 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, false);
		v17 = fla((cx.fp as u64).wrapping_add(59904), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(59904), &v2, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
		v20 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v22);
		v24 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v25 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v26 = fla((cx.fp as u64).wrapping_add(23296), 64);
		if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v23, v25);
		v28 = fla((cx.fp as u64).wrapping_add(43008), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(43008), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
		v31 = (((v21 as u64)) as *const u32).read_unaligned();
		v32 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v31);
		v33 = fla((cx.fp as u64).wrapping_add(39936), 64);
		cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v2, 64);
		v35 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
		v37 = lda_u32(add64(v35, splat64(8u64 as u64)), v2);
		v39 = cne_r(v37, splat(0u32 as u32));
		v40 = bic_r(v2, v39);
		v41 = any(&v40);
		if v41 {
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v40, 64);
			v44 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v46 = lda_u32(add64(v44, splat64(0u64 as u64)), v40);
			v47 = fla((cx.fp as u64).wrapping_add(25600), 216);
			i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v40, v14);
			v49 = fla((cx.fp as u64).wrapping_add(55808), 216);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(55808), &v40, 216);
			v51 = ld_u32(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 216);
			v52 = fla((cx.fp as u64).wrapping_add(32512), 216);
			i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v40, v14);
			cpyb((cx.fp as u64).wrapping_add(32512), (cx.fp as u64).wrapping_add(55808), &v40, 216);
			v56 = ld_u32(((cx.fp as u64).wrapping_add(32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v57 = add_r(v51, v56);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v40, 64);
			v59 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v61 = lda_u32(add64(v59, splat64(4u64 as u64)), v40);
			v62 = mul_r(v57, v61);
			v64 = cgt_r(v46, v62);
			v65 = bic_r(v40, v64);
			v66 = bsl_r(v65, v62, v46);
			v67 = fla((cx.fp as u64).wrapping_add(7608), 216);
			v68 = ld_u64(((cx.fp as u64).wrapping_add(7608)) as *const u8, iota(0), 216);
			v69 = iaeb14eca4664f5aa(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v40, v68);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v40, 64);
			v71 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v73 = lda_u32(add64(v71, splat64(4u64 as u64)), v40);
			v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v73, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v81, v82) = (v40, splat(1u32 as u32));
			'l3: loop {
				'b9: {
					v83 = any(&v81);
					if v83 {
						v93 = clt_r(v82, v76);
						v94 = and_r(v81, v93);
						v95 = any(&v94);
						if v95 {
							v99 = bsl_r(v94, mul_r(v82, splat(2u32 as u32)), v82);
							(v81, v82) = (v94, v99);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v85 = mul_r(v69, v82);
				v87 = cgt_r(v66, v85);
				v88 = bic_r(v40, v87);
				v90 = bsl_r(v40, bsl_r(v88, v85, v66), splat(0u32 as u32));
				v79 = v90;
				break 'b4;
			}
		} else {
			v79 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v79;
}

/// `house_probe`'s chunk of every lane.
pub(super) unsafe fn if25c298b1ed95b93(cx: Cx) {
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
	ida7d19ebd3d06aa0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `clif_f17_side`, called.
#[inline(never)]
pub(super) unsafe fn if274e5701373538c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v13: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v64: u32;
	let mut v65: u64;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v78: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v85: R<2>;
	v1 = k;
	v11 = R([vdupq_n_u32(0); 2]);
	v13 = 0u32;
	v18 = (((a1.wrapping_add((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = v18.wrapping_add(8u32.wrapping_mul(a3));
	v21 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v20, 0u32, 4u32);
	v22 = (v21 as u32);
	v23 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v20, 4u32, 4u32);
	v24 = (v23 as u32);
	v26 = 4u32.wrapping_mul(a4.checked_div(1024u32).unwrap_or(0));
	v27 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, v26, 4u32);
	v28 = (v27 as u32);
	v30 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, v26.wrapping_add(4u32), 4u32);
	v31 = (v30 as u32);
	(v33, v34, v35) = (v1, splat(v28 as u32), splat(v31 as u32));
	'l1: loop {
		'b6: {
			v36 = any(&v33);
			if v36 {
				v44 = clt_r(v34, v35);
				v45 = and_r(v33, v44);
				v46 = any(&v45);
				if v46 {
					v50 = R(core::array::from_fn(|r| vshlq_u32(add_r(v34, v35).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
					v52 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v45, a0, v24, mul_r(splat(8u32 as u32), v50), 4u32);
					v55 = clt_r((lo::<2, 4>(v52)), splat(a4 as u32));
					v56 = and_r(v45, v55);
					v57 = bic_r(v45, v55);
					v59 = bsl_r(v56, add_r(v50, splat(1u32 as u32)), v34);
					v60 = bsl_r(v57, v50, v35);
					(v33, v34, v35) = (v45, v59, v60);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v38 = clt_r(v34, splat(v31 as u32));
			v39 = v38;
			v40 = and_r(v1, v39);
			v41 = any(&v40);
			if v41 {
				v64 = (words2(mul_r(splat(8u32 as u32), v34))[first(&v40) & 7] as u32);
				v65 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v40, a0, v24, v64, 4u32);
				v68 = bsl_r(v40, splat(if ((((v65 as u32)) == a4)) { u32::MAX } else { 0 }), v38);
				v71 = v68;
				break 'b9;
			} else {
				v71 = v38;
				break 'b9;
			}
		}
		'b12: {
			v72 = v71;
			v73 = and_r(v1, v72);
			v74 = any(&v73);
			if v74 {
				v78 = (words2(add_r(mul_r(splat(8u32 as u32), v34), splat(4u32 as u32)))[first(&v73) & 7] as u32);
				v79 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v73, a0, v24, v78, 4u32);
				v80 = (v79 as u32);
				(v83, v84) = (v73, v80);
				break 'b12;
			} else {
				(v83, v84) = (v11, v13);
				break 'b12;
			}
		}
		v85 = bic_r(v1, v83);
		return bsl_r(v85, splat(0u32 as u32), splat(v84 as u32));
	}
}

/// `consolidate_encwords_items_n`, called.
pub(super) unsafe fn if27abb0353f20a51(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: R<4>;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	'b3: {
		v3 = k;
		v10 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v11 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v13 = fla((cx.fp as u64).wrapping_add(52736), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(52736), &v3, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v3, 216);
		v16 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v18);
		v20 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v21 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v22 = fla((cx.fp as u64).wrapping_add(23296), 64);
		if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v19, v21);
		v24 = fla((cx.fp as u64).wrapping_add(35840), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35840), &v3, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v3, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v27);
		v29 = fla((cx.fp as u64).wrapping_add(25600), 104);
		v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v32 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v31);
		v33 = fla((cx.fp as u64).wrapping_add(32768), 64);
		cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v3, 64);
		v35 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
		v37 = lda_u32(add64(v35, splat64(4u64 as u64)), v3);
		v38 = fla((cx.fp as u64).wrapping_add(28928), 104);
		i00c8dd84ede31406(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v32 as u64), v10, v37);
		v40 = fla((cx.fp as u64).wrapping_add(58880), 104);
		cpyb((cx.fp as u64).wrapping_add(28928), (cx.fp as u64).wrapping_add(58880), &v3, 104);
		cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(28928), &v3, 104);
		cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v3, 64);
		v44 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
		v46 = lda_u32(add64(v44, splat64(8u64 as u64)), v3);
		v48 = cne_r(v46, splat(0u32 as u32));
		v49 = bic_r(v3, v48);
		v50 = any(&v49);
		if v50 {
			v52 = fla((cx.fp as u64).wrapping_add(25700), 104);
			v53 = ld_u32(((cx.fp as u64).wrapping_add(25700)) as *const u8, iota(0), 104);
			v55 = cne_r(v53, splat(0u32 as u32));
			v56 = and_r(v49, v55);
			v57 = bic_r(v49, v55);
			v58 = ld_u64(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 104);
			v59 = fla((cx.fp as u64).wrapping_add(25660), 104);
			v60 = ld_u32(((cx.fp as u64).wrapping_add(25660)) as *const u8, iota(0), 104);
			v64 = lda_u32(add64(v58, cat_w(add_r(v60, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v56);
			v66 = bsl_r(v49, bsl_r(v57, splat(0u32 as u32), v64), splat(0u32 as u32));
			v69 = v66;
			break 'b3;
		} else {
			v69 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v69;
}

/// `runs_get`, called.
pub(super) unsafe fn if338e60b710b9b91(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v21: R<2>;
	let mut v26: R<4>;
	let mut v36: R<4>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v21 = mul_r(splat(8u32 as u32), a1);
			v26 = ld_u64((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v21), 1);
			v36 = v26;
			break 'b3;
		} else {
			v28 = mul_r(splat(4u32 as u32), a1);
			v33 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
			v34 = sx64(v33);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

