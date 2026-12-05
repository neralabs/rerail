//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icefe79576e56d5b9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: i64;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: u32;
	let mut v43: R<2>;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v61: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: u64;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v62: R<1>;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: u64;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v114: R<2>;
	let mut v118: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	'b5: {
		v0 = k;
		v12 = 0i64;
		v13 = (l64(a0)[first(&v0) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			v19 = add64(a0, splat64(184u64 as u64));
			v20 = lda_u32(v19, v0);
			v22 = ceq_r(v20, splat(4294967295u32 as u32));
			v23 = and_r(v0, v22);
			v24 = bic_r(v0, v23);
			v25 = any(&v24);
			if v25 {
				'b8: {
					v31 = fla((cx.fp as u64).wrapping_add(7936), 352);
					v32 = lda_u32(v19, v24);
					v33 = fla((cx.fp as u64).wrapping_add(19200), 352);
					v34 = (l64(a0)[first(&v24) & 15] as u64);
					v36 = eq64(a0, splat64(v34 as u64));
					v37 = bic_r(v24, v36);
					v38 = any(&v37);
					if v38 {
						v41 = (words1(v32)[first(&v24) & 15] as u32);
						ida8639cf908cad58(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v24, a0, v41, 0u32, a1, 1u32, a2);
						v43 = fla((cx.fp as u64).wrapping_add(60928), 352);
						cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(60928), &v24, 352);
						break 'b8;
					} else {
						v46 = (words1(v32)[first(&v24) & 15] as u32);
						i37ec507b748b6fd4(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v24, v34, v46, 0u32, a1, 1u32, a2);
						v48 = fla((cx.fp as u64).wrapping_add(60928), 352);
						cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(60928), &v24, 352);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(19200), &v24, 352);
				v52 = i0ff3566d64cd3f9e(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v24, v31);
				(v54, v55, v56, v57, v58) = (v24, v52, splat64(v12 as u64), splat64(v12 as u64), splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v59 = any(&v54);
						if v59 {
							v65 = cne_r(v55, splat(4294967295u32 as u32));
							v66 = and_r(v54, v65);
							v67 = any(&v66);
							if v67 {
								'b17: {
									v70 = lda_u32(v19, v66);
									v71 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v66, a0, v70, v55);
									v72 = fla((cx.fp as u64).wrapping_add(37632), 80);
									v73 = (l64(a0)[first(&v66) & 15] as u64);
									v75 = eq64(a0, splat64(v73 as u64));
									v76 = bic_r(v66, v75);
									v77 = any(&v76);
									if v77 {
										i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v66, a0, v71);
										v81 = fla((cx.fp as u64).wrapping_add(49664), 80);
										cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v66, 80);
										break 'b17;
									} else {
										idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v66, v73, v71);
										v85 = fla((cx.fp as u64).wrapping_add(49664), 80);
										cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v66, 80);
										break 'b17;
									}
								}
								'b22: {
									v88 = i16a33f2fff56d770(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v66, v72, v55, splat(2u32 as u32));
									v89 = bsl_w(v66, v88, v56);
									v90 = eq64(v89, a3);
									v91 = v90;
									v92 = and_r(v66, v91);
									v93 = any(&v92);
									if v93 {
										'b23: {
											v95 = lda_u32(v19, v92);
											v96 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v92, a0, v95, v55);
											v97 = (l64(a0)[first(&v92) & 15] as u64);
											v99 = eq64(a0, splat64(v97 as u64));
											v100 = bic_r(v92, v99);
											v101 = any(&v100);
											if v101 {
												i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v92, a0, v96);
												v114 = fla((cx.fp as u64).wrapping_add(49664), 80);
												cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v92, 80);
												break 'b23;
											} else {
												idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v92, v97, v96);
												v118 = fla((cx.fp as u64).wrapping_add(49664), 80);
												cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v92, 80);
												break 'b23;
											}
										}
										v121 = i16a33f2fff56d770(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v92, v72, v55, splat(3u32 as u32));
										v122 = bsl_w(v92, v121, v57);
										v124 = bsl_r(v92, eq64(v122, a4), v90);
										(v104, v105) = (v124, v122);
										break 'b22;
									} else {
										(v104, v105) = (v90, v57);
										break 'b22;
									}
								}
								v106 = v104;
								v107 = and_r(v66, v106);
								v109 = bsl_r(v107, add_r(v58, splat(1u32 as u32)), v58);
								v110 = bic_r(v66, v23);
								v111 = any(&v110);
								if v111 {
									v126 = i0ff3566d64cd3f9e(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v110, v31);
									v127 = bsl_r(v110, v126, v55);
									(v54, v55, v56, v57, v58) = (v110, v127, v89, v105, v109);
									continue 'l9;
								} else {
									v61 = v109;
									break 'b14;
								}
							} else {
								v61 = v58;
								break 'b14;
							}
						} else {
							v61 = v58;
							break 'b14;
						}
					}
					v62 = bsl_r(v24, v61, splat(0u32 as u32));
					v29 = v62;
					break 'b5;
				}
			} else {
				v29 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v27 = i0cb56bef664d3517(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v13, a1, a2, a3, a4);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `sk_atomic_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf001404fbc6709e(cx: Cx, k: R<1>, a0: R<2>) {
	let mut v0: R<1>;
	let mut v2: R<1>;
	let mut v3: u32;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 1]);
	v3 = 0u32;
	v6 = (l64(a0)[first(&v0) & 15] as u64);
	v8 = eq64(a0, splat64(v6 as u64));
	v9 = bic_r(v0, v8);
	v10 = any(&v9);
	if v10 {
		v12 = lda_u32(a0, v0);
		(v16, v17, v18, v19) = (v0, v12, splat(v3 as u32), v2);
		'l3: loop {
			v20 = any(&v16);
			if v20 {
				v23 = cne_r(v17, splat(0u32 as u32));
				v24 = and_r(v16, v23);
				v25 = any(&v24);
				if v25 {
					v29 = { let a = l64(a0); let xs = words1(v17); let ys = words1(sub_r(v17, splat(1u32 as u32))); let b = bits(&v24); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					v30 = bsl_r(v24, v29, v18);
					v32 = ceq_r(v30, v17);
					v33 = and_r(v24, v32);
					v34 = orr_r(v19, v33);
					v35 = bic_r(v24, v34);
					v36 = bsl_r(v35, v30, v17);
					(v16, v17, v18, v19) = (v35, v36, v30, v34);
					continue 'l3;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	} else {
		i51355a7becee6073(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6);
		return ;
	}
}

/// `wv_value`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf33de1d39fe8857(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v38: u32;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	'b5: {
		v1 = k;
		v15 = and_r(a5, splat(255u32 as u32));
		v17 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v19 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v21 = ceq_r(v17, splat(255u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v26 = ceq_r(v17, splat(6u32 as u32));
				v29 = orr_r(v26, ceq_r(v15, splat(255u32 as u32)));
				v30 = bic_r(v23, v29);
				v31 = any(&v30);
				if v31 {
					v36 = add_r(splat(4u32 as u32), v15);
					v38 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v42 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v38 as u32), a4), v36)));
					v45 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v30, v42), 1);
					v46 = bsl_r(v30, v45, splat(0u32 as u32));
					v49 = v46;
					break 'b6;
				} else {
					v49 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v50 = ib8d3963a95eb9075(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v23, a0, a1, a2, v17, v49, v19);
			v51 = bsl_w(v23, v50, a2);
			v34 = v51;
			break 'b5;
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `names_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf35508b6c3edc1c(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v47: R<1>;
	'b5: {
		v0 = k;
		v8 = i2db9bc256314591a(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla((cx.fp as u64).wrapping_add(768), 56);
		v11 = fla((cx.fp as u64).wrapping_add(2560), 24);
		i8fee159dca4fb25f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
		v13 = fla((cx.fp as u64).wrapping_add(7168), 24);
		cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(7168), &v0, 24);
		cpy(at((cx.fp as u64).wrapping_add(768), iota(0), 56), at((cx.fp as u64).wrapping_add(2560), iota(0), 24), &v0, 24);
		v16 = fla((cx.fp as u64).wrapping_add(817), 56);
		v17 = ceq_r(v9, splat(41u32 as u32));
		{ let i = words1(iota(0)); stj_u8(v0, and_r(orr_r(v17, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64).wrapping_add(817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v21 = fla((cx.fp as u64).wrapping_add(816), 56);
		v22 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
		v23 = v22;
		v24 = bic_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = cge_r(v9, splat(51u32 as u32));
				v28 = v27;
				v29 = and_r(v24, v28);
				v30 = any(&v29);
				if v30 {
					v42 = ic3ec7e927cb9dead(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v29, a0, a1);
					v43 = bsl_r(v29, v42, v27);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v27;
					break 'b6;
				}
			}
			v47 = bsl_r(v24, v46, v22);
			v33 = v47;
			break 'b5;
		} else {
			v33 = v22;
			break 'b5;
		}
	}
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v33, splat(1)), |j| (((cx.fp as u64).wrapping_add(816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(818), 56);
	v37 = i6d1a3aba0ff1c00a(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, splat64(a0 as u64), a1, add64(v10, splat64(24u64 as u64)));
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v37, splat(1)), |j| (((cx.fp as u64).wrapping_add(818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(3584), 56);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

/// `rl_head`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf4b386c694f1739(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = (l64(a0)[first(&v0) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = ceq_r(a2, splat(0u32 as u32));
				v24 = orr_r(v21, ceq_r(a2, splat(4u32 as u32)));
				v25 = and_r(v0, v24);
				v26 = any(&v25);
				if v26 {
					v38 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v25);
					(v41, v42) = (v25, v38);
					break 'b6;
				} else {
					(v41, v42) = (v5, splat(v11 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v0, v41);
			v44 = any(&v43);
			if v44 {
				'b11: {
					v47 = ceq_r(a2, splat(1u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v58 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v48);
						v59 = bsl_r(v48, v58, v42);
						v60 = orr_r(v41, v48);
						(v63, v64) = (v60, v59);
						break 'b11;
					} else {
						(v63, v64) = (v41, v42);
						break 'b11;
					}
				}
				v65 = bic_r(v43, v63);
				v66 = any(&v65);
				if v66 {
					'b16: {
						v69 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v70 = and_r(v65, v69);
						v71 = bic_r(v65, v69);
						v72 = any(&v70);
						if v72 {
							v81 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v70);
							v84 = v81;
							break 'b16;
						} else {
							v84 = splat(v11 as u32);
							break 'b16;
						}
					}
					'b19: {
						v85 = any(&v71);
						if v85 {
							v93 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v71);
							v94 = bsl_r(v71, v93, v84);
							v97 = v94;
							break 'b19;
						} else {
							v97 = v84;
							break 'b19;
						}
					}
					v98 = bsl_r(v65, v97, v64);
					v30 = v98;
					break 'b5;
				} else {
					v30 = v64;
					break 'b5;
				}
			} else {
				v30 = v42;
				break 'b5;
			}
		} else {
			v28 = if76ff275e43a7095(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, a3);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `src_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icff1a7ba29e8f6e1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: bool) {
	let mut v5: R<1>;
	let mut v16: u64;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v36: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u32;
	let mut v58: u64;
	let mut v60: u32;
	let mut v65: u32;
	let mut v76: u32;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v80: u64;
	let mut v82: u32;
	let mut v84: R<1>;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: bool;
	let mut v92: u32;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: R<2>;
	let mut v105: u64;
	let mut v106: u32;
	let mut v107: u64;
	let mut v108: u32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v111: u32;
	let mut v112: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v89: u64;
	let mut v121: u32;
	v5 = k;
	v16 = (cx.fp as u64).wrapping_add(6400);
	core::ptr::copy((a0 as u64) as *const u8, (v16 as u64) as *mut u8, 176);
	if a3 {
		'b7: {
			v19 = (cx.fp as u64).wrapping_add(6576);
			v21 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v22 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v5, a0, v21);
			(((v19 as u64)) as *mut u64).write_unaligned(v22);
			v24 = (cx.fp as u64).wrapping_add(6584);
			v25 = (((v19 as u64)) as *const u64).read_unaligned();
			(((v24 as u64)) as *mut u64).write_unaligned(v25.wrapping_add(344u64));
			v28 = (cx.fp as u64).wrapping_add(6600);
			v29 = (((a2 as u64)) as *const u32).read_unaligned();
			(((v28 as u64)) as *mut u32).write_unaligned(v29);
			v31 = (cx.fp as u64).wrapping_add(6604);
			v32 = (((v19 as u64)) as *const u64).read_unaligned();
			v34 = (((v32.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v36 = (((v32.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v34 < v36)) {
				v65 = v34;
				break 'b7;
			} else {
				v65 = v36;
				break 'b7;
			}
		}
		(((v31 as u64)) as *mut u32).write_unaligned(v65);
		v67 = (cx.fp as u64).wrapping_add(6592);
		(((v67 as u64)) as *mut u32).write_unaligned(4294967295u32);
		v69 = (cx.fp as u64).wrapping_add(6596);
		(((v69 as u64)) as *mut u32).write_unaligned(0u32);
		v71 = (cx.fp as u64).wrapping_add(19456);
		core::ptr::copy((v16 as u64) as *const u8, (v71 as u64) as *mut u8, 208);
		return ;
	} else {
		'b8: {
			v39 = (cx.fp as u64).wrapping_add(13056);
			core::ptr::copy((a2 as u64) as *const u8, (v39 as u64) as *mut u8, 16);
			v41 = (cx.fp as u64).wrapping_add(6576);
			(((v41 as u64)) as *mut u64).write_unaligned(0u64);
			v43 = (cx.fp as u64).wrapping_add(6592);
			v44 = (((v39 as u64)) as *const u32).read_unaligned();
			(((v43 as u64)) as *mut u32).write_unaligned(v44);
			v46 = (cx.fp as u64).wrapping_add(6596);
			v47 = (cx.fp as u64).wrapping_add(13060);
			v48 = (((v47 as u64)) as *const u32).read_unaligned();
			(((v46 as u64)) as *mut u32).write_unaligned(v48);
			v50 = (cx.fp as u64).wrapping_add(6600);
			v51 = (cx.fp as u64).wrapping_add(13064);
			v52 = (((v51 as u64)) as *const u32).read_unaligned();
			(((v50 as u64)) as *mut u32).write_unaligned(v52);
			v54 = (cx.fp as u64).wrapping_add(6584);
			v55 = (((v39 as u64)) as *const u32).read_unaligned();
			v56 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v5, a0, v55);
			v57 = (((v39 as u64)) as *const u32).read_unaligned();
			v58 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v5, a0, v57);
			v60 = (((v58.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v60 == 810440018u32)) {
				v76 = 344u32;
				break 'b8;
			} else {
				v76 = 432u32;
				break 'b8;
			}
		}
		(((v54 as u64)) as *mut u64).write_unaligned(v56.wrapping_add(((v76 as u64))));
		v80 = (cx.fp as u64).wrapping_add(6604);
		(((v80 as u64)) as *mut u32).write_unaligned(0u32);
		v82 = (((v39 as u64)) as *const u32).read_unaligned();
		(v84, v85, v86) = (v5, 0u32, v82);
		'l9: loop {
			'b14: {
				v87 = any(&v84);
				if v87 {
					v92 = (((v47 as u64)) as *const u32).read_unaligned();
					v94 = splat(if ((v85 < v92)) { u32::MAX } else { 0 });
					v95 = and_r(v84, v94);
					v96 = any(&v95);
					if v96 {
						v99 = (cx.fp as u64).wrapping_add(14080);
						v100 = (cx.fp as u64).wrapping_add(16640);
						idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v95, a0, splat(v86 as u32));
						v102 = fla((cx.fp as u64).wrapping_add(34816), 80);
						{ let f = at((cx.fp as u64).wrapping_add(34816), iota(0), 80); core::ptr::copy(f[first(&v95) & 15] as *const u8, (v100 as u64) as *mut u8, 80); }
						core::ptr::copy((v100 as u64) as *const u8, (v99 as u64) as *mut u8, 80);
						v105 = (cx.fp as u64).wrapping_add(14128);
						v106 = (((v105 as u64)) as *const u32).read_unaligned();
						v107 = (cx.fp as u64).wrapping_add(14124);
						v108 = (((v107 as u64)) as *const u32).read_unaligned();
						v109 = v106.wrapping_sub(v108);
						v110 = i08c537deb3d1bd5d(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v95, v99);
						v111 = v109.wrapping_add(v110);
						v112 = (((v80 as u64)) as *const u32).read_unaligned();
						(((v80 as u64)) as *mut u32).write_unaligned(v112.wrapping_add(v111));
						v115 = (cx.fp as u64).wrapping_add(14132);
						v116 = (((v115 as u64)) as *const u32).read_unaligned();
						v117 = if any(&v95) { v116 } else { v86 };
						if v96 {
							v121 = if any(&v95) { v85.wrapping_add(1u32) } else { v85 };
							(v84, v85, v86) = (v95, v121, v117);
							continue 'l9;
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
			v89 = (cx.fp as u64).wrapping_add(19456);
			core::ptr::copy((v16 as u64) as *const u8, (v89 as u64) as *mut u8, 208);
			return ;
		}
	}
}

/// `ukl_stc_u64`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icff97454a5c344f5(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: bool;
	'b3: {
		v1 = k;
		v12 = ceq_r((lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(0u32 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v15 = any(&v13);
		if v15 {
			sta_u64(add64(splat64(a0 as u64), a1), v13, a2);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v22 = any(&v14);
	if v22 {
		i00aaa0637410a674(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v14, a0, a1, a2, 64u32);
		return ;
	} else {
		return ;
	}
}

/// `runs_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id06f5cd2c346a518(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: i32) {
	let mut v18: R<1>;
	let mut v22: u64;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v40: R<2>;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v106: u64;
	let mut v108: u64;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v189: u32;
	let mut v137: R<1>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v226: u32;
	let mut v194: u64;
	let mut v196: u64;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v158: R<1>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v173: R<2>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v232: u8;
	let mut v234: bool;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v307: u64;
	let mut v309: R<1>;
	let mut v243: R<1>;
	let mut v249: R<1>;
	let mut v247: R<1>;
	let mut v313: R<2>;
	let mut v314: u64;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: u64;
	let mut v326: R<1>;
	let mut v185: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v256: u64;
	let mut v259: u64;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v266: R<1>;
	let mut v269: u64;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v276: R<1>;
	let mut v279: u64;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v286: R<1>;
	let mut v289: u64;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v296: R<1>;
	let mut v241: bool;
	let mut v299: u32;
	v18 = k;
	v22 = 0u64;
	v23 = R([vdupq_n_u32(0); 1]);
	v24 = 0u32;
	v40 = id48a21726e1a31d5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v42 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v44 = a0.wrapping_add(((v42 as u64)));
	v46 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v48 = and_r((lo::<1, 2>(v40)), splat(v46 as u32));
	(v50, v51, v52, v53, v54) = (v18, v48, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v23);
	'l1: loop {
		'b4: {
			v57 = add64(splat64(v44 as u64), mul64(cat_w(v51, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v58 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v50); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v59 = bsl_r(v50, v58, v52);
			v61 = ceq_r(v59, splat(0u32 as u32));
			v62 = and_r(v50, v61);
			v63 = any(&v62);
			if v63 {
				v66 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(a1.wrapping_add(1u32) as u32)); let b = bits(&v62); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v67 = bsl_r(v62, v66, v59);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v62, v69);
				v71 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v53);
				v72 = orr_r(v54, v70);
				v73 = bic_r(v62, v72);
				v75 = ceq_r(v67, splat(4294967295u32 as u32));
				v76 = and_r(v73, v75);
				(v79, v80, v81, v82) = (v72, v76, v67, v71);
				break 'b4;
			} else {
				(v79, v80, v81, v82) = (v54, v23, v59, v53);
				break 'b4;
			}
		}
		'b7: {
			v83 = bic_r(v50, v79);
			v84 = bic_r(v83, v80);
			v85 = any(&v84);
			if v85 {
				v88 = ia21a83d9c86aa1e1(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v84, splat64(a0 as u64), sub_r(v81, splat(1u32 as u32)), splat(a1 as u32));
				v89 = v88;
				v90 = and_r(v84, v89);
				v91 = orr_r(v79, v90);
				v92 = bic_r(v84, v91);
				v93 = bic_r(v92, v80);
				v96 = bsl_r(v93, and_r(add_r(v51, splat(1u32 as u32)), splat(v46 as u32)), v51);
				(v99, v100) = (v91, v96);
				break 'b7;
			} else {
				(v99, v100) = (v79, v51);
				break 'b7;
			}
		}
		v101 = bic_r(v50, v99);
		v102 = any(&v101);
		if v102 {
			(v50, v51, v52, v53, v54) = (v101, v100, v59, v82, v99);
			continue 'l1;
		} else {
			'b13: {
				v106 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v108 = (4u32.wrapping_mul(a1) as u64);
				(((a0.wrapping_add(((v106.wrapping_add(v108) as u64))) as u64)) as *mut u32).write_unaligned((words1(v100)[last(&v18)] as u32));
				v113 = v82;
				v114 = and_r(v18, v113);
				v115 = any(&v114);
				if v115 {
					v118 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					(v123, v124, v125, v126, v127) = (v114, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat64(v22 as u64));
					'l12: loop {
						v128 = any(&v123);
						if v128 {
							v131 = clt_r(v124, splat(v118 as u32));
							v132 = and_r(v123, v131);
							v133 = any(&v132);
							if v133 {
								'b28: {
									v137 = add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v124));
									v140 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v132, v137), 1);
									v142 = eq64(v140, splat64(0u64 as u64));
									v143 = and_r(v132, v142);
									v144 = bic_r(v132, v143);
									v145 = any(&v144);
									if v145 {
										v148 = v140;
										v149 = add64(splat64(a0 as u64), v148);
										v150 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v144, splat64(a0 as u64), splat(a1 as u32), v124);
										v158 = bsl_r(v144, and_r((lo::<1, 2>(shr64(mul64(v150, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v46 as u32)), v125);
										v161 = add64(v149, mul64(cat_w(v158, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v163 = { let a = l64(v161); let xs = words1(splat(a1.wrapping_add(1u32) as u32)); let ys = [0; 16]; let b = bits(&v144); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										v164 = bsl_r(v144, v163, v126);
										v165 = v148;
										v173 = bsl_w(v144, mul64(shr64(add64(add64(v165, splat64(4u64.wrapping_mul((((v46 as u64)).wrapping_add(1u64))) as u64)), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v127);
										sta_u32(add64(splat64(a0 as u64), add64(v173, splat64(v108 as u64))), v144, v164);
										(v180, v181, v182) = (v158, v164, v173);
										break 'b28;
									} else {
										(v180, v181, v182) = (v125, v126, v127);
										break 'b28;
									}
								}
								if v133 {
									v185 = bsl_r(v132, add_r(v124, splat(1u32 as u32)), v124);
									(v123, v124, v125, v126, v127) = (v132, v185, v180, v181, v182);
									continue 'l12;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						} else {
							break 'b13;
						}
					}
				} else {
					break 'b13;
				}
			}
			'b22: {
				if ((a2 > (0i64 as i32))) {
					v189 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v189)) {
						v226 = 0u32;
						'l25: loop {
							'b34: {
								v227 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, splat64(a0 as u64), splat(a1 as u32), splat(v226 as u32));
								v228 = v227;
								v232 = (((a0.wrapping_add(((376u32.wrapping_add(v226) as u64))) as u64)) as *const u8).read_unaligned();
								v234 = (((v232 as u32)) == 1u32);
								v235 = v228;
								v237 = eor_r(v235, splat64(9223372036854775808u64 as u64));
								if v234 {
									v243 = lo::<1, 2>(v237);
									v249 = v243;
									break 'b34;
								} else {
									v247 = eor_r(((lo::<1, 2>(v235))), splat(2147483648u32 as u32));
									v249 = v247;
									break 'b34;
								}
							}
							'b37: {
								if v234 {
									v252 = lo::<1, 2>(shr64(v237, (32u64 as u32) % 64));
									v255 = v252;
									break 'b37;
								} else {
									v255 = splat(0u32 as u32);
									break 'b37;
								}
							}
							'b40: {
								v256 = a0.wrapping_add(776u64);
								v259 = v256.wrapping_add(((16u32.wrapping_mul(v226) as u64)));
								v260 = { let a = [(v259 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
								v262 = clt_r(v249, v260);
								v263 = and_r(v18, v262);
								v264 = any(&v263);
								if v264 {
									{ let b = bits(&v263); let xs = words1(v249); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v259 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
									break 'b40;
								} else {
									break 'b40;
								}
							}
							'b43: {
								v269 = v259.wrapping_add(4u64);
								v270 = { let a = [(v269 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
								v272 = cgt_r(v249, v270);
								v273 = and_r(v18, v272);
								v274 = any(&v273);
								if v274 {
									{ let b = bits(&v273); let xs = words1(v249); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v269 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
									break 'b43;
								} else {
									break 'b43;
								}
							}
							'b46: {
								v279 = v259.wrapping_add(8u64);
								v280 = { let a = [(v279 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
								v282 = clt_r(v255, v280);
								v283 = and_r(v18, v282);
								v284 = any(&v283);
								if v284 {
									{ let b = bits(&v283); let xs = words1(v255); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v279 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
									break 'b46;
								} else {
									break 'b46;
								}
							}
							'b49: {
								v289 = v259.wrapping_add(12u64);
								v290 = { let a = [(v289 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
								v292 = cgt_r(v255, v290);
								v293 = and_r(v18, v292);
								v294 = any(&v293);
								if v294 {
									{ let b = bits(&v293); let xs = words1(v255); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v289 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
									break 'b49;
								} else {
									break 'b49;
								}
							}
							v241 = any(&v18);
							if v241 {
								v299 = v226.wrapping_add(1u32);
								if v241 {
									if ((v299 < v189)) {
										v226 = v299;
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
			'b31: {
				v194 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
				v196 = a0.wrapping_add(((v194 as u64)));
				v199 = add64(splat64(v196 as u64), mul64(cat_w(v100, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v201 = { let a = at(0u64.wrapping_add((v196 as u64)), v100, 4); let xs = words1(splat(((a2 as u32)) as u32)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v204 = v201;
				v205 = ceq_r(v204, splat((0i64 as i32) as u32));
				v208 = and_r(v205, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
				v209 = bic_r(v18, v208);
				v210 = bsl_r(v209, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
				v211 = cne_r(v204, splat((0i64 as i32) as u32));
				v215 = and_r(v211, ceq_r(add_r(v204, splat(a2 as u32)), splat((0i64 as i32) as u32)));
				v216 = bic_r(v18, v215);
				v220 = sub_r(v210, bsl_r(v216, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
				v222 = cne_r(v220, splat((0i64 as i32) as u32));
				v223 = and_r(v18, v222);
				v224 = any(&v223);
				if v224 {
					v307 = a0.wrapping_add(644u64);
					{ let a = [(v307 as u64); 16]; let xs = words1(v220); let ys = [0; 16]; let b = bits(&v223); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b31;
				} else {
					break 'b31;
				}
			}
			v313 = mul64(v40, splat64(((a2 as u64)) as u64));
			v314 = a0.wrapping_add(636u64);
			v315 = lo::<1, 2>(v313);
			v316 = { let a = [(v314 as u64); 16]; let xs = words1(v315); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v319 = clt_r(add_r(v316, v315), v316);
			v320 = bic_r(v18, v319);
			v321 = bsl_r(v320, splat(0u32 as u32), splat(1u32 as u32));
			v322 = a0.wrapping_add(640u64);
			{ let a = [(v322 as u64); 16]; let xs = words1(add_r((lo::<1, 2>(shr64(v313, (32u64 as u32) % 64))), v321)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			return ;
		}
	}
}

/// `k0_pass_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0a41d7e80b12036(cx: Cx) {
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
	ie58c20a188be2673(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `order_fences`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0af611a8040b47e(cx: Cx) {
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
	i350eeb7bdcbe918d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0dabcf5dbefb521(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: i64;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v34: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v45: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v2 = k;
		v12 = (l64(a0)[first(&v2) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = add64(a0, splat64(176u64 as u64));
				v19 = lda_u64(v18, v2);
				v21 = eq64(v19, splat64(0u64 as u64));
				v22 = and_r(v2, v21);
				v23 = bic_r(v2, v21);
				if ((a1 == 0u32)) {
					v31 = lda_u64(add64(a0, splat64(264u64 as u64)), v22);
					v36 = v31;
					break 'b6;
				} else {
					v34 = lda_u64(add64(a0, splat64(272u64 as u64)), v22);
					v36 = v34;
					break 'b6;
				}
			}
			v37 = any(&v23);
			if v37 {
				v39 = lda_u64(v18, v23);
				v41 = lda_u32(add64(a0, splat64(296u64 as u64)), v23);
				v43 = lda_u64(add64(a0, splat64(288u64 as u64)), v23);
				v45 = (4u32.wrapping_mul(a1) as u64);
				v49 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v23, v39, v41, and_r((lo::<1, 2>(shr64(v43, (v45 as u32) % 64))), splat(15u32 as u32)));
				v50 = bsl_w(v23, v49, v36);
				v28 = v50;
				break 'b5;
			} else {
				v28 = v36;
				break 'b5;
			}
		} else {
			v26 = ieff710029ae68919(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1);
			v28 = splat64(v26 as u64);
			break 'b5;
		}
	}
	return v28;
}

/// `wave_gate_pick_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1164ad8e8e2f48e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: bool;
	let mut v23: u32;
	let mut v24: bool;
	let mut v27: bool;
	let mut v28: bool;
	let mut v33: bool;
	let mut v31: bool;
	let mut v36: u32;
	let mut v37: bool;
	let mut v42: bool;
	let mut v45: u32;
	let mut v48: u32;
	'b3: {
		v4 = k;
		v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v15 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v14);
		v17 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v19 = (((v15.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v20 = (v19 != 0u32);
		if v20 {
			v23 = (((v15.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v24 = (v23 == 0u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v20;
			break 'b3;
		}
	}
	'b6: {
		v28 = (v17 == 3u32);
		if v28 {
			v33 = v28;
			break 'b6;
		} else {
			v31 = (v17 == 4u32);
			if v31 {
				v36 = (((v15.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v37 = (v36 != 0u32);
				v33 = v37;
				break 'b6;
			} else {
				v33 = v31;
				break 'b6;
			}
		}
	}
	'b11: {
		if v27 {
			v42 = v33;
			break 'b11;
		} else {
			v42 = v27;
			break 'b11;
		}
	}
	'b14: {
		if v42 {
			v45 = (((v15.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v48 = v45;
			break 'b14;
		} else {
			v48 = 0u32;
			break 'b14;
		}
	}
	return v48;
}

/// `probe_order`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id12d83156549107e(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v29: u64;
	let mut v30: i64;
	let mut v34: u32;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v48: i64;
	let mut v51: i32;
	let mut v61: i64;
	let mut v64: i32;
	let mut v68: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v84: bool;
	let mut v74: u32;
	let mut v75: u32;
	let mut v79: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v153: u32;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v93: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v113: bool;
	let mut v299: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v160: R<2>;
	let mut v161: u32;
	let mut v168: R<2>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v108: R<1>;
	let mut v134: R<1>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v171: i64;
	let mut v174: i32;
	let mut v178: u32;
	let mut v180: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v308: R<1>;
	let mut v310: u32;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v323: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v184: u32;
	let mut v196: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v149: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v198: R<1>;
	let mut v337: u32;
	let mut v338: R<1>;
	let mut v340: R<1>;
	let mut v343: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v242: R<1>;
	let mut v349: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v250: bool;
	let mut v235: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v268: R<1>;
	let mut v273: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v293: R<1>;
	'b4: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (a1 as i64);
		v34 = (v30.wrapping_sub(((v29 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
		v35 = v34.wrapping_add(40u32);
		v39 = (((v29.wrapping_add(((v35.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = v34.wrapping_add(56u32);
		v44 = (((v29.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v45 = a0.wrapping_add(336u64);
		v48 = (((v35 & ((!3u32)))) as i64);
		v51 = (((v29.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(((v48.wrapping_add((((v51 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
		if ((v44 != 0u32)) {
			v61 = (((v40 & ((!7u32)))) as i64);
			v64 = (((v29.wrapping_add(((v40 as u64))) as u64)) as *const i32).read_unaligned();
			v68 = (v61.wrapping_add((((v64 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			(v82, v83) = (v6, splat(0u32 as u32));
			'l3: loop {
				'b11: {
					v84 = any(&v82);
					if v84 {
						'b15: {
							v86 = clt_r(v83, splat(v44 as u32));
							v87 = v86;
							v88 = and_r(v82, v87);
							v89 = any(&v88);
							if v89 {
								v93 = add_r(splat(v68 as u32), mul_r(splat(8u32 as u32), v83));
								v96 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v88, v93), 1);
								v97 = id0dabcf5dbefb521(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v88, splat64(a0 as u64), 0u32);
								v99 = bsl_r(v88, lt64s(v96, v97), v86);
								v102 = v99;
								break 'b15;
							} else {
								v102 = v86;
								break 'b15;
							}
						}
						v103 = v102;
						v104 = and_r(v82, v103);
						v105 = any(&v104);
						if v105 {
							v108 = bsl_r(v104, add_r(v83, splat(1u32 as u32)), v83);
							(v82, v83) = (v104, v108);
							continue 'l3;
						} else {
							(v111, v112) = (v6, v83);
							break 'b11;
						}
					} else {
						(v111, v112) = (v6, v83);
						break 'b11;
					}
				}
				'l11: loop {
					'b26: {
						v113 = any(&v111);
						if v113 {
							'b32: {
								v127 = clt_r(v112, splat(v44 as u32));
								v128 = v127;
								v129 = and_r(v111, v128);
								v130 = any(&v129);
								if v130 {
									v134 = add_r(splat(v68 as u32), mul_r(splat(8u32 as u32), v112));
									v137 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v129, v134), 1);
									v138 = id0dabcf5dbefb521(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v129, splat64(a0 as u64), 0u32);
									v140 = bsl_r(v129, eq64(v137, v138), v127);
									v143 = v140;
									break 'b32;
								} else {
									v143 = v127;
									break 'b32;
								}
							}
							v144 = v143;
							v145 = and_r(v111, v144);
							v146 = any(&v145);
							if v146 {
								v149 = bsl_r(v145, add_r(v112, splat(1u32 as u32)), v112);
								(v111, v112) = (v145, v149);
								continue 'l11;
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					}
					v116 = cgt_r(v83, splat(0u32 as u32));
					v117 = bic_r(v6, v116);
					v120 = mul_r(bsl_r(v117, splat(0u32 as u32), sub_r(v83, splat(1u32 as u32))), splat(64u32 as u32));
					v121 = mul_r(v112, splat(64u32 as u32));
					v123 = clt_r(v121, splat(v39 as u32));
					v124 = bic_r(v6, v123);
					v125 = bsl_r(v124, splat(v39 as u32), v121);
					(v71, v72) = (v125, v120);
					break 'b4;
				}
			}
		} else {
			(v71, v72) = (splat(v39 as u32), splat(0u32 as u32));
			break 'b4;
		}
	}
	'b14: {
		v74 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v75 = v34.wrapping_add(72u32);
		v79 = (((v29.wrapping_add(((v75.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v79 != 0u32)) {
			v153 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
			if ((v153 >= v74)) {
				'b28: {
					if ((0u32 < v74)) {
						(v160, v161) = (splat64(2685821657736338717u64 as u64), 0u32);
						'l27: loop {
							v162 = id0dabcf5dbefb521(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, splat64(a0 as u64), v161);
							v165 = mul64(eor_r(v160, v162), splat64(15485907386658061715u64 as u64));
							v166 = any(&v6);
							if v166 {
								v184 = v161.wrapping_add(1u32);
								if v166 {
									if ((v184 < v74)) {
										(v160, v161) = (v165, v184);
										continue 'l27;
									} else {
										v168 = v165;
										break 'b28;
									}
								} else {
									v168 = v165;
									break 'b28;
								}
							} else {
								v168 = v165;
								break 'b28;
							}
						}
					} else {
						v168 = splat64(2685821657736338717u64 as u64);
						break 'b28;
					}
				}
				v171 = (((v75 & ((!0u32)))) as i64);
				v174 = (((v29.wrapping_add(((v75 as u64))) as u64)) as *const i32).read_unaligned();
				v178 = (v171.wrapping_add((((v174 as i64)).wrapping_mul((1i64 as i64)))) as u32);
				v180 = lo::<1, 2>(shr64(v168, (56u64 as u32) % 64));
				(v192, v193, v194, v195) = (v6, v72, v71, v12);
				'l35: loop {
					'b51: {
						v196 = any(&v192);
						if v196 {
							v205 = clt_r(v193, v71);
							v206 = and_r(v192, v205);
							v207 = any(&v206);
							if v207 {
								'b59: {
									v210 = add_r(splat(v178 as u32), v193);
									v213 = ld_u8((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v206, v210), 1);
									v215 = ceq_r(v213, v180);
									v216 = v215;
									v217 = and_r(v206, v216);
									v218 = any(&v217);
									if v218 {
										v221 = i3f85fb63d9002d4b(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v217, splat64(a0 as u64), v193, splat(v74 as u32));
										v223 = bsl_r(v217, ceq_r(v221, splat((0i64 as i32) as u32)), v215);
										v226 = v223;
										break 'b59;
									} else {
										v226 = v215;
										break 'b59;
									}
								}
								v227 = v226;
								v228 = and_r(v206, v227);
								v229 = bsl_r(v228, v193, v194);
								v230 = orr_r(v195, v228);
								v231 = bic_r(v206, v230);
								v232 = any(&v231);
								if v232 {
									v235 = bsl_r(v231, add_r(v193, splat(1u32 as u32)), v193);
									(v192, v193, v194, v195) = (v231, v235, v229, v230);
									continue 'l35;
								} else {
									v198 = v229;
									break 'b51;
								}
							} else {
								v198 = v194;
								break 'b51;
							}
						} else {
							v198 = v194;
							break 'b51;
						}
					}
					'b61: {
						v200 = clt_r(v198, v71);
						v201 = and_r(v6, v200);
						v202 = any(&v201);
						if v202 {
							v238 = add_r(v198, splat(1u32 as u32));
							v239 = bsl_r(v201, v238, v198);
							(v248, v249) = (v201, v239);
							'l60: loop {
								'b68: {
									v250 = any(&v248);
									if v250 {
										v252 = clt_r(v249, v71);
										v253 = v252;
										v254 = and_r(v248, v253);
										v255 = add_r(splat(v178 as u32), v249);
										v258 = ld_u8(base_on(&v254, 0u64.wrapping_add((v29 as u64))), ix_on(v254, v255), 1);
										v262 = and_r(v252, ceq_r(v258, v180));
										v263 = and_r(v248, v262);
										v264 = any(&v263);
										if v264 {
											v268 = bsl_r(v263, add_r(v249, splat(1u32 as u32)), v249);
											(v248, v249) = (v263, v268);
											continue 'l60;
										} else {
											(v271, v272) = (v201, v249);
											break 'b68;
										}
									} else {
										(v271, v272) = (v201, v249);
										break 'b68;
									}
								}
								'l68: loop {
									v273 = any(&v271);
									if v273 {
										'b73: {
											v275 = cgt_r(v272, v238);
											v276 = v275;
											v277 = and_r(v271, v276);
											v278 = any(&v277);
											if v278 {
												v282 = i3f85fb63d9002d4b(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v277, splat64(a0 as u64), sub_r(v272, splat(1u32 as u32)), splat(v74 as u32));
												v284 = bsl_r(v277, cne_r(v282, splat((0i64 as i32) as u32)), v275);
												v287 = v284;
												break 'b73;
											} else {
												v287 = v275;
												break 'b73;
											}
										}
										v288 = v287;
										v289 = and_r(v271, v288);
										v290 = any(&v289);
										if v290 {
											v293 = bsl_r(v289, sub_r(v272, splat(1u32 as u32)), v272);
											(v271, v272) = (v289, v293);
											continue 'l68;
										} else {
											v242 = v272;
											break 'b61;
										}
									} else {
										v242 = v272;
										break 'b61;
									}
								}
							}
						} else {
							v242 = v198;
							break 'b61;
						}
					}
					(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words1(v198)[last(&v6)] as u32));
					(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words1(v242)[last(&v6)] as u32));
					return ;
				}
			} else {
				(v296, v297, v298) = (v6, v72, v71);
				break 'b14;
			}
		} else {
			(v296, v297, v298) = (v6, v72, v71);
			break 'b14;
		}
	}
	'l14: loop {
		'b31: {
			v299 = any(&v296);
			if v299 {
				v302 = clt_r(v297, v298);
				v303 = and_r(v296, v302);
				v304 = any(&v303);
				if v304 {
					v308 = R(core::array::from_fn(|r| vshlq_u32(add_r(v297, v298).0[r], vdupq_n_s32(-1))));
					v310 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
					v311 = i3f85fb63d9002d4b(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v303, splat64(a0 as u64), v308, splat(v310 as u32));
					v313 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v311.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v314 = and_r(v303, v313);
					v315 = bic_r(v303, v313);
					v317 = bsl_r(v314, add_r(v308, splat(1u32 as u32)), v297);
					v318 = bsl_r(v315, v308, v298);
					(v296, v297, v298) = (v303, v317, v318);
					continue 'l14;
				} else {
					(v321, v322) = (v6, v297);
					break 'b31;
				}
			} else {
				(v321, v322) = (v6, v297);
				break 'b31;
			}
		}
		'l31: loop {
			'b46: {
				v323 = any(&v321);
				if v323 {
					'b52: {
						v330 = clt_r(v322, splat(v39 as u32));
						v331 = v330;
						v332 = and_r(v321, v331);
						v333 = any(&v332);
						if v333 {
							v337 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
							v338 = i3f85fb63d9002d4b(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v332, splat64(a0 as u64), v322, splat(v337 as u32));
							v340 = bsl_r(v332, ceq_r(v338, splat((0i64 as i32) as u32)), v330);
							v343 = v340;
							break 'b52;
						} else {
							v343 = v330;
							break 'b52;
						}
					}
					v344 = v343;
					v345 = and_r(v321, v344);
					v346 = any(&v345);
					if v346 {
						v349 = bsl_r(v345, add_r(v322, splat(1u32 as u32)), v322);
						(v321, v322) = (v345, v349);
						continue 'l31;
					} else {
						break 'b46;
					}
				} else {
					break 'b46;
				}
			}
			(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words1(v297)[last(&v6)] as u32));
			(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words1(v322)[last(&v6)] as u32));
			return ;
		}
	}
}

/// `enc_for_reads`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1319b2ccc464a8f(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: u64;
	let mut v14: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v32: R<1>;
	let mut v36: u64;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	'b5: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v7 = (cx.fp as u64).wrapping_add(3072);
		v8 = (cx.fp as u64).wrapping_add(11008);
		i9f1df5046302c1cd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, 32u32);
		v10 = (cx.fp as u64).wrapping_add(40960);
		core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 248);
		core::ptr::copy((v8 as u64) as *const u8, (v7 as u64) as *mut u8, 248);
		v13 = i5c687eefac105b19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7);
		v14 = (v13 >= 2u64);
		v18 = splat(if ((v14 & ((((a1 as u64)) <= v13)))) { u32::MAX } else { 0 });
		v19 = and_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			v22 = (cx.fp as u64).wrapping_add(19200);
			v23 = (cx.fp as u64).wrapping_add(21248);
			i1755e7fe17d6c244(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v19, v7, a1);
			v25 = (cx.fp as u64).wrapping_add(38912);
			core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
			core::ptr::copy((v23 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
			v28 = (((v22 as u64)) as *const u32).read_unaligned();
			if ((v28 == 5u32)) {
				v36 = (cx.fp as u64).wrapping_add(23552);
				core::ptr::copy((v22 as u64) as *const u8, (v36 as u64) as *mut u8, 64);
				v32 = v19;
				break 'b5;
			} else {
				v32 = v5;
				break 'b5;
			}
		} else {
			v32 = v5;
			break 'b5;
		}
	}
	v33 = bic_r(v1, v32);
	v34 = any(&v33);
	if v34 {
		v40 = (cx.fp as u64).wrapping_add(19200);
		i4576de0adcf05087(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v33, v7);
		v42 = (cx.fp as u64).wrapping_add(38400);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 64);
		v44 = (cx.fp as u64).wrapping_add(23552);
		core::ptr::copy((v40 as u64) as *const u8, (v44 as u64) as *mut u8, 64);
		return ;
	} else {
		return ;
	}
}

/// `drop_parts_drop_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id13202b299702966(cx: Cx) {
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
	i163e319f6d2ca0f1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_seeds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id13e494baf48569e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32) -> u32 {
	let mut v10: R<1>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v51: bool;
	let mut v57: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u32;
	let mut v78: u32;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v99: u32;
	'b10: {
		'b5: {
			v10 = k;
			v21 = a2.wrapping_add(352u64);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			if ((a4 != 3u32)) {
				if ((v22 != 0u32)) {
					v29 = (((a2.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
					if ((v29 != 0u32)) {
						v37 = 0u32;
						break 'b10;
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if ((a4 == 0u32)) {
			v40 = (((a0.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
			v42 = (((a1.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v44 = v40.wrapping_mul(((v42 as u32)));
			v37 = v44;
			break 'b10;
		} else {
			if ((a4 == 1u32)) {
				v49 = (((a0.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
				v37 = v49;
				break 'b10;
			} else {
				'b17: {
					v51 = (a4 == 2u32);
					if v51 {
						if ((v22 >= 2u32)) {
							v57 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v57 != 2u32)) {
								v62 = (((a0.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
								v37 = v62;
								break 'b10;
							} else {
								break 'b17;
							}
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				if v51 {
					'b26: {
						v67 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
						v68 = (((v21 as u64)) as *const u32).read_unaligned();
						if ((v68 == 1u32)) {
							v74 = (((a0.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
							v77 = v74;
							break 'b26;
						} else {
							v77 = 0u32;
							break 'b26;
						}
					}
					v78 = v67.wrapping_sub(v77);
					v37 = v78;
					break 'b10;
				} else {
					'b29: {
						if ((a4 == 4u32)) {
							v81 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v81 == 0u32)) {
								v37 = 0u32;
								break 'b10;
							} else {
								break 'b29;
							}
						} else {
							break 'b29;
						}
					}
					if ((v22 != 0u32)) {
						v90 = (((a0.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
						v92 = (((a3.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v93 = v90.wrapping_mul(v92);
						v37 = v93;
						break 'b10;
					} else {
						v96 = (((a0.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
						v98 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v99 = v96.wrapping_mul(v98);
						v37 = v99;
						break 'b10;
					}
				}
			}
		}
	}
	return v37;
}

/// `text_hex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id14dd3f02abf6d83(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v22: u8;
	let mut v30: u32;
	let mut v27: u32;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v54: u32;
	let mut v47: u8;
	let mut v48: u32;
	let mut v49: u32;
	let mut v55: R<1>;
	let mut v57: u32;
	let mut v61: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v64: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v90: u64;
	let mut v82: u64;
	let mut v85: u64;
	let mut v77: u32;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v99: u32;
	'b5: {
		v4 = k;
		v11 = 0u32;
		v12 = R([vdupq_n_u32(0); 1]);
		if ((a1 < a2)) {
			v22 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
			if ((((v22 as i32)) == (43i64 as i32))) {
				v27 = a1.wrapping_add(1u32);
				v30 = v27;
				break 'b5;
			} else {
				v30 = a1;
				break 'b5;
			}
		} else {
			v30 = a1;
			break 'b5;
		}
	}
	'b8: {
		if ((v30 == a2)) {
			v36 = 4294967295u32;
			break 'b8;
		} else {
			'b12: {
				if ((v30 < a2)) {
					(v38, v39, v40, v41, v42, v43, v44) = (v4, v30, v11, v11, v11, v12, 0u64);
					'l11: loop {
						'b15: {
							v47 = (((base_on(&v38, (a0.wrapping_add(((v39 as u64))) as u64)) as u64)) as *const u8).read_unaligned();
							v48 = (v47 as u32);
							v49 = v48.wrapping_sub(48u32);
							if ((v49 < 10u32)) {
								v61 = if any(&v38) { v49 } else { v40 };
								(v67, v68) = (v61, v41);
								break 'b15;
							} else {
								'b20: {
									v64 = ((v48 | 32u32)).wrapping_sub(97u32);
									if ((v64 < 6u32)) {
										v72 = if any(&v38) { v64.wrapping_add(10u32) } else { v41 };
										v76 = v72;
										break 'b20;
									} else {
										v74 = if any(&v38) { 16u32 } else { v41 };
										v76 = v74;
										break 'b20;
									}
								}
								v77 = if any(&v38) { v76 } else { v40 };
								(v67, v68) = (v77, v76);
								break 'b15;
							}
						}
						'b21: {
							if ((v67 == 16u32)) {
								v79 = if any(&v38) { 4294967295u32 } else { v42 };
								v80 = orr_r(v43, v38);
								(v88, v89, v90) = (v80, v79, v44);
								break 'b21;
							} else {
								v82 = v44.wrapping_mul(16u64);
								v85 = if any(&v38) { v82.wrapping_add(((v67 as u64))) } else { v44 };
								if ((v85 > 4294967295u64)) {
									v94 = if any(&v38) { 4294967295u32 } else { v42 };
									v95 = orr_r(v43, v38);
									(v88, v89, v90) = (v95, v94, v85);
									break 'b21;
								} else {
									(v88, v89, v90) = (v43, v42, v85);
									break 'b21;
								}
							}
						}
						v91 = bic_r(v38, v88);
						v92 = any(&v91);
						if v92 {
							v99 = if any(&v91) { v39.wrapping_add(1u32) } else { v39 };
							if v92 {
								if ((v99 < a2)) {
									(v38, v39, v40, v41, v42, v43, v44) = (v91, v99, v67, v68, v89, v88, v90);
									continue 'l11;
								} else {
									(v52, v53, v54) = (v88, v90, v89);
									break 'b12;
								}
							} else {
								(v52, v53, v54) = (v88, v90, v89);
								break 'b12;
							}
						} else {
							(v52, v53, v54) = (v88, v90, v89);
							break 'b12;
						}
					}
				} else {
					(v52, v53, v54) = (v12, 0u64, v11);
					break 'b12;
				}
			}
			v55 = bic_r(v4, v52);
			v57 = if any(&v55) { ((v53 as u32)) } else { v54 };
			v36 = v57;
			break 'b8;
		}
	}
	return v36;
}

/// `sk_register`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id159069fb927d55b(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u8;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v14: u8;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v23: u32;
	let mut v30: u8;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: u8;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: u32;
	let mut v26: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = 0u8;
	(v12, v13, v14, v15) = (v1, 32u32, v10, v5);
	'l1: loop {
		'b4: {
			v16 = a0.wrapping_add(51536u64);
			v23 = (((base_on(&v12, (v16.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v13).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
			if ((v23 > 0u32)) {
				v30 = if any(&v12) { ((v13 as u8)) } else { v14 };
				v31 = orr_r(v15, v12);
				(v34, v35) = (v31, v30);
				break 'b4;
			} else {
				(v34, v35) = (v15, v14);
				break 'b4;
			}
		}
		'b9: {
			v36 = bic_r(v12, v34);
			v37 = any(&v36);
			if v37 {
				v40 = if any(&v36) { v13.wrapping_sub(1u32) } else { v13 };
				if v37 {
					if ((v40 > 0u32)) {
						(v12, v13, v14, v15) = (v36, v40, v35, v34);
						continue 'l1;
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
		v26 = bic_r(v1, v34);
		return (if any(&v26) { 0u8 } else { v35 });
	}
}

/// `state_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id16fd08e41e6cb1f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v13 = ceq_r(a1, splat(4294967295u32 as u32));
			v14 = bic_r(v0, v13);
			v15 = any(&v14);
			if v15 {
				'b8: {
					v21 = fla((cx.fp as u64).wrapping_add(5888), 80);
					v22 = (l64(a0)[first(&v14) & 15] as u64);
					v24 = eq64(a0, splat64(v22 as u64));
					v25 = bic_r(v14, v24);
					v26 = any(&v25);
					if v26 {
						i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v14, a0, a1);
						v30 = fla((cx.fp as u64).wrapping_add(17920), 80);
						cpyb((cx.fp as u64).wrapping_add(5888), (cx.fp as u64).wrapping_add(17920), &v14, 80);
						break 'b8;
					} else {
						idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v14, v22, a1);
						v34 = fla((cx.fp as u64).wrapping_add(17920), 80);
						cpyb((cx.fp as u64).wrapping_add(5888), (cx.fp as u64).wrapping_add(17920), &v14, 80);
						break 'b8;
					}
				}
				v38 = ld_u32(((cx.fp as u64).wrapping_add(5888).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v39 = bsl_r(v14, v38, splat(0u32 as u32));
				v19 = v39;
				break 'b5;
			} else {
				v19 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v17 = i802d65a46430d49e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `parts_seal`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1fbcd43484ba5e2(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v16: i64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v29: u32;
	let mut v33: u32;
	let mut v37: u32;
	let mut v34: u32;
	let mut v35: bool;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: bool;
	let mut v158: u32;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v55: u32;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v166: bool;
	let mut v163: R<1>;
	let mut v58: u32;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v189: R<2>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v205: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v155: u32;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v225: u64;
	let mut v230: u64;
	let mut v75: bool;
	let mut v217: R<2>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v222: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v94: R<1>;
	let mut v101: R<1>;
	let mut v99: R<1>;
	let mut v107: R<1>;
	let mut v112: R<1>;
	let mut v110: R<1>;
	let mut v147: u32;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v141: R<1>;
	'b3: {
		v4 = k;
		v11 = 0u32;
		v16 = 0i64;
		v19 = ceq_r(a2, splat(0u32 as u32));
		v20 = and_r(v4, v19);
		v21 = any(&v20);
		if v21 {
			(((a4.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a1);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b7: {
		v29 = (((a4.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((1u32 < v29)) {
			v33 = 1u32;
			'l6: loop {
				v34 = v33.wrapping_shl(1u32 as u32);
				v35 = any(&v4);
				if v35 {
					if ((v34 < v29)) {
						v33 = v34;
						continue 'l6;
					} else {
						v37 = v34;
						break 'b7;
					}
				} else {
					v37 = v34;
					break 'b7;
				}
			}
		} else {
			v37 = 1u32;
			break 'b7;
		}
	}
	(v46, v47, v48) = (2u32, splat(v11 as u32), splat(v11 as u32));
	'l10: loop {
		'b17: {
			v49 = any(&v4);
			if v49 {
				v52 = ((v46 <= v37));
				if v52 {
					'b24: {
						v55 = v46.wrapping_shr(1u32 as u32);
						if v49 {
							if ((v55 > 0u32)) {
								(v58, v59, v60) = (v55, v47, v48);
								'l28: loop {
									(v71, v72, v73, v74) = (v4, a2, v59, v60);
									'l35: loop {
										'b43: {
											v75 = any(&v71);
											if v75 {
												v82 = clt_r(v72, splat(v37.checked_div(2u32).unwrap_or(0) as u32));
												v83 = and_r(v71, v82);
												v84 = any(&v83);
												if v84 {
													'b48: {
														v87 = bsl_r(v83, { let w0 = words1(v72); let w1 = words1(splat(v58 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
														v88 = bsl_r(v83, { let w0 = words1(v72); let w1 = words1(splat(v58 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
														v89 = (v58 == v55);
														if v89 {
															v94 = bsl_r(v83, add_r(mul_r(v87, splat(v46 as u32)), v88), v73);
															v101 = v94;
															break 'b48;
														} else {
															v99 = bsl_r(v83, add_r(mul_r(mul_r(v87, splat(2u32 as u32)), splat(v58 as u32)), v88), v73);
															v101 = v99;
															break 'b48;
														}
													}
													'b54: {
														if v89 {
															v107 = bsl_r(v83, sub_r(sub_r(add_r(mul_r(v87, splat(v46 as u32)), splat(v46 as u32)), splat(1u32 as u32)), v88), v74);
															v112 = v107;
															break 'b54;
														} else {
															v110 = bsl_r(v83, add_r(v101, splat(v58 as u32)), v74);
															v112 = v110;
															break 'b54;
														}
													}
													'b63: {
														v114 = cge_r(v112, splat(v29 as u32));
														v115 = and_r(v83, v114);
														v116 = bic_r(v83, v115);
														v117 = any(&v116);
														if v117 {
															v120 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v101));
															v122 = add64(splat64(a0 as u64), cat_w(v120, R([vdupq_n_u32(0); 1])));
															v123 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v116, v120), 1);
															v125 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v112));
															v127 = add64(splat64(a0 as u64), cat_w(v125, R([vdupq_n_u32(0); 1])));
															v128 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v116, v125), 1);
															v130 = lt64s(v128, v123);
															v131 = and_r(v116, v130);
															v132 = any(&v131);
															if v132 {
																{ let i = words1(v120); stj_u64(v131, v128, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																{ let i = words1(v125); stj_u64(v131, v123, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																break 'b63;
															} else {
																break 'b63;
															}
														} else {
															break 'b63;
														}
													}
													if v84 {
														v141 = bsl_r(v83, add_r(v72, splat(a3 as u32)), v72);
														(v71, v72, v73, v74) = (v83, v141, v101, v112);
														continue 'l35;
													} else {
														(v77, v78) = (v101, v112);
														break 'b43;
													}
												} else {
													(v77, v78) = (v73, v74);
													break 'b43;
												}
											} else {
												(v77, v78) = (v73, v74);
												break 'b43;
											}
										}
										'b49: {
											if v49 {
												break 'b49;
											} else {
												break 'b49;
											}
										}
										if v49 {
											v147 = v58.wrapping_shr(1u32 as u32);
											if v49 {
												if ((v147 > 0u32)) {
													(v58, v59, v60) = (v147, v77, v78);
													continue 'l28;
												} else {
													(v62, v63) = (v77, v78);
													break 'b24;
												}
											} else {
												(v62, v63) = (v77, v78);
												break 'b24;
											}
										} else {
											(v62, v63) = (v77, v78);
											break 'b24;
										}
									}
								}
							} else {
								(v62, v63) = (v47, v48);
								break 'b24;
							}
						} else {
							(v62, v63) = (v47, v48);
							break 'b24;
						}
					}
					if v49 {
						v155 = v46.wrapping_shl(1u32 as u32);
						(v46, v47, v48) = (v155, v62, v63);
						continue 'l10;
					} else {
						(v158, v159, v160, v161) = (0u32, splat64(v16 as u64), splat(v11 as u32), splat(0u32 as u32));
						break 'b17;
					}
				} else {
					(v158, v159, v160, v161) = (0u32, splat64(v16 as u64), splat(v11 as u32), splat(0u32 as u32));
					break 'b17;
				}
			} else {
				(v158, v159, v160, v161) = (0u32, splat64(v16 as u64), splat(v11 as u32), splat(0u32 as u32));
				break 'b17;
			}
		}
		'l17: loop {
			'b27: {
				if v49 {
					v166 = ((v158 < v29));
					if v166 {
						'b36: {
							v169 = add_r(splat(v158 as u32), a2);
							v170 = clt_r(v169, splat(v29 as u32));
							v171 = v170;
							v172 = and_r(v4, v171);
							v173 = bic_r(v4, v171);
							v175 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v169));
							v178 = ld_u64(base_on(&v172, 0u64.wrapping_add((a0 as u64))), ix_on(v172, v175), 1);
							v180 = bsl_w(v173, splat64((0i64 as i64) as u64), bsl_w(v172, v178, v159));
							v181 = ceq_r(v169, splat(0u32 as u32));
							v182 = v181;
							v183 = bic_r(v172, v182);
							v186 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v169, splat(1u32 as u32))));
							v189 = ld_u64(base_on(&v183, 0u64.wrapping_add((a0 as u64))), ix_on(v183, v186), 1);
							v192 = and_r(v170, orr_r(v181, ne64(v189, v180)));
							v193 = fla((cx.fp as u64).wrapping_add(2816), 8);
							v194 = v192;
							v195 = and_r(v4, v194);
							v196 = bic_r(v4, v194);
							v198 = bsl_r(v196, splat(0u32 as u32), bsl_r(v195, splat(1u32 as u32), v160));
							v199 = fla((cx.fp as u64).wrapping_add(3072), 8);
							iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v4, v198, a2, a3, a4);
							v201 = fla((cx.fp as u64).wrapping_add(7680), 8);
							cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(7680), &v4, 8);
							cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(3072), &v4, 8);
							v205 = any(&v195);
							if v205 {
								v208 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
								v211 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(v161, v208)));
								{ let i = words1(v211); stj_u64(v195, v180, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b36;
							} else {
								break 'b36;
							}
						}
						v217 = fla((cx.fp as u64).wrapping_add(2820), 8);
						v218 = ld_u32(((cx.fp as u64).wrapping_add(2820)) as *const u8, iota(0), 8);
						v219 = add_r(v161, v218);
						if v49 {
							v222 = v158.wrapping_add(a3);
							(v158, v159, v160, v161) = (v222, v180, v198, v219);
							continue 'l17;
						} else {
							v163 = v219;
							break 'b27;
						}
					} else {
						v163 = v161;
						break 'b27;
					}
				} else {
					v163 = v161;
					break 'b27;
				}
			}
			if v21 {
				v225 = a0.wrapping_add(320u64);
				(((v225 as u64)) as *mut u64).write_unaligned((l64(cat_w(add_r(splat(16u32 as u32), mul_r(splat(8u32 as u32), v163)), R([vdupq_n_u32(0); 1])))[last(&v20)] as u64));
				v230 = a0.wrapping_add(328u64);
				(((v230 as u64)) as *mut u64).write_unaligned((l64(cat_w(v163, R([vdupq_n_u32(0); 1])))[last(&v20)] as u64));
				return v163;
			} else {
				return v163;
			}
		}
	}
}

/// `wv_ends_here`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1fcd42635dfde85(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	v1 = k;
	v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a2), splat(0u32 as u32))));
	v19 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
	v20 = i8e3211e560709fda(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, a0, v19, a3);
	v23 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v20), 1);
	v24 = ceq_r(v23, splat(6u32 as u32));
	return orr_r(v24, ceq_r(v23, splat(8u32 as u32)));
}

/// `replaced_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id20d3b6060e0feb2(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v17: i64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v76: R<1>;
	let mut v161: R<1>;
	let mut v203: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v163: u32;
	let mut v168: u64;
	let mut v169: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v164: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v182: u32;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v111: bool;
	let mut v106: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v232: R<2>;
	let mut v236: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v238: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v113: R<2>;
	let mut v247: bool;
	let mut v325: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: u64;
	let mut v118: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v240: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v146: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v264: R<1>;
	let mut v265: R<2>;
	let mut v342: R<1>;
	let mut v343: R<2>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v271: R<1>;
	let mut v272: R<2>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v402: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<2>;
	let mut v349: R<1>;
	let mut v350: R<2>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v279: bool;
	let mut v274: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v404: u32;
	let mut v409: R<1>;
	let mut v411: u64;
	let mut v412: R<1>;
	let mut v357: bool;
	let mut v352: R<1>;
	let mut v396: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v281: R<2>;
	let mut v405: R<1>;
	let mut v406: R<2>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v359: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: u64;
	let mut v286: R<1>;
	let mut v425: u32;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v363: u64;
	let mut v364: R<1>;
	let mut v314: R<1>;
	let mut v392: R<1>;
	'b5: {
		v2 = k;
		v17 = 0i64;
		v19 = a2.wrapping_add(600u64);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v21 = mul_r(splat(4u32 as u32), a3);
		v22 = cat_w(v21, R([vdupq_n_u32(0); 1]));
		v26 = ld_u32((0u64.wrapping_add((v20 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v21), 1);
		v28 = ceq_r(v26, splat((0i64 as i32) as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (((v19 as u64)) as *const u64).read_unaligned();
				v37 = ld_u32((0u64.wrapping_add((v33 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v30, v21), 1);
				v39 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v37.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v40 = and_r(v30, v39);
				v41 = any(&v40);
				if v41 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v41 {
									v61 = fla((cx.fp as u64).wrapping_add(7680), 352);
									v62 = fla((cx.fp as u64).wrapping_add(18944), 352);
									i83e16fe55ae62ffb(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v40, a0, a1, a2, a3, a5);
									v64 = fla((cx.fp as u64).wrapping_add(60928), 352);
									cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(60928), &v40, 352);
									cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(18944), &v40, 352);
									v67 = i0ff3566d64cd3f9e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v40, v61);
									(v70, v71, v72, v73) = (v40, v67, splat(0u32 as u32), splat64(v17 as u64));
									'l18: loop {
										'b31: {
											v74 = any(&v70);
											if v74 {
												v82 = cne_r(v71, splat(4294967295u32 as u32));
												v83 = and_r(v70, v82);
												v84 = any(&v83);
												if v84 {
													'b45: {
														v87 = i4797fff40c73e46d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v83, splat64(a0 as u64), a1, v71, splat64(a2 as u64), a3, a5);
														v88 = v87;
														v89 = and_r(v83, v88);
														v90 = any(&v89);
														if v90 {
															'b53: {
																if ((a6 != 0u64)) {
																	(v108, v109, v110) = (v89, splat(0u32 as u32), v73);
																	'l52: loop {
																		'b68: {
																			v111 = any(&v108);
																			if v111 {
																				v127 = clt_r(v109, splat(a4 as u32));
																				v128 = and_r(v108, v127);
																				v129 = any(&v128);
																				if v129 {
																					v132 = add_r(a7, v72);
																					v133 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v128, a0, a1, v71);
																					v134 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v128, a0, v133);
																					v136 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v128, 80);
																					v138 = i16a33f2fff56d770(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v128, v134, v71, v109);
																					v139 = bsl_w(v128, v138, v110);
																					iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v128, splat64(a6 as u64), v132, v109, v139);
																					v141 = bic_r(v128, v29);
																					v142 = any(&v141);
																					if v142 {
																						v146 = bsl_r(v141, add_r(v109, splat(1u32 as u32)), v109);
																						(v108, v109, v110) = (v141, v146, v139);
																						continue 'l52;
																					} else {
																						v113 = v139;
																						break 'b68;
																					}
																				} else {
																					v113 = v110;
																					break 'b68;
																				}
																			} else {
																				v113 = v110;
																				break 'b68;
																			}
																		}
																		v114 = bic_r(v89, v29);
																		v115 = add_r(a7, v72);
																		v117 = (((base_on(&v114, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v118 = mul_r(splat(4u32 as u32), v115);
																		{ let i = words1(v118); stj_u32(v114, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v117 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i574ac517d3e85929(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v114, splat64(a6 as u64), v115, splat((-1i64 as i32) as u32));
																		(v103, v104) = (v114, v113);
																		break 'b53;
																	}
																} else {
																	(v103, v104) = (v89, v73);
																	break 'b53;
																}
															}
															v106 = bsl_r(v103, add_r(v72, splat(1u32 as u32)), v72);
															(v96, v97) = (v106, v104);
															break 'b45;
														} else {
															(v96, v97) = (v72, v73);
															break 'b45;
														}
													}
													v98 = bic_r(v83, v29);
													v99 = any(&v98);
													if v99 {
														v149 = i0ff3566d64cd3f9e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v98, v61);
														v150 = bsl_r(v98, v149, v71);
														(v70, v71, v72, v73) = (v98, v150, v96, v97);
														continue 'l18;
													} else {
														v76 = v96;
														break 'b31;
													}
												} else {
													v76 = v72;
													break 'b31;
												}
											} else {
												v76 = v72;
												break 'b31;
											}
										}
										v77 = bic_r(v40, v29);
										v78 = bsl_r(v77, v76, splat(0u32 as u32));
										v79 = orr_r(v29, v77);
										(v49, v50) = (v79, v78);
										break 'b8;
									}
								} else {
									(v49, v50) = (v29, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v54 = orr_r(v29, v40);
					(v49, v50) = (v54, splat(0u32 as u32));
					break 'b8;
				} else {
					(v49, v50) = (v29, splat(0u32 as u32));
					break 'b8;
				}
			}
			v51 = bic_r(v30, v49);
			v52 = any(&v51);
			if v52 {
				if ((a1 == 4294967295u32)) {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v52 {
									if ((0u32 < a4)) {
										v163 = 0u32;
										'l39: loop {
											v164 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, splat64(a2 as u64), a3, splat(v163 as u32));
											iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, splat64(a6 as u64), a7, splat(v163 as u32), v164);
											if v52 {
												v182 = v163.wrapping_add(1u32);
												if v52 {
													if ((v182 < a4)) {
														v163 = v182;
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
							v168 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v169 = mul_r(splat(4u32 as u32), a7);
							{ let i = words1(v169); stj_u32(v51, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							idc61994958541a1c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v51, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v161 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v161;
					break 'b5;
				} else {
					if v52 {
						v190 = fla((cx.fp as u64).wrapping_add(7424), 352);
						v191 = fla((cx.fp as u64).wrapping_add(18688), 352);
						i83e16fe55ae62ffb(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a0, a1, a2, a3, a5);
						v193 = fla((cx.fp as u64).wrapping_add(60928), 352);
						cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(60928), &v51, 352);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(18688), &v51, 352);
						v196 = i0ff3566d64cd3f9e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, v190);
						(v199, v200, v201, v202) = (v51, v196, v50, v49);
						'l28: loop {
							'b42: {
								v203 = any(&v199);
								if v203 {
									v211 = cne_r(v200, splat(4294967295u32 as u32));
									v212 = and_r(v199, v211);
									v213 = any(&v212);
									if v213 {
										v216 = i4797fff40c73e46d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v212, splat64(a0 as u64), a1, v200, splat64(a2 as u64), a3, a4);
										v217 = v216;
										v218 = and_r(v212, v217);
										v219 = bsl_r(v218, splat(0u32 as u32), v201);
										v220 = orr_r(v202, v218);
										v221 = bic_r(v212, v220);
										v222 = any(&v221);
										if v222 {
											v225 = i0ff3566d64cd3f9e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v221, v190);
											v226 = bsl_r(v221, v225, v200);
											(v199, v200, v201, v202) = (v221, v226, v219, v220);
											continue 'l28;
										} else {
											(v205, v206) = (v220, v219);
											break 'b42;
										}
									} else {
										(v205, v206) = (v202, v201);
										break 'b42;
									}
								} else {
									(v205, v206) = (v202, v201);
									break 'b42;
								}
							}
							v207 = bic_r(v51, v205);
							v208 = any(&v207);
							if v208 {
								'b77: {
									if ((a5 > 0u32)) {
										v232 = fla((cx.fp as u64).wrapping_add(30208), 352);
										i83e16fe55ae62ffb(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a0, a1, a2, a3, a5);
										cpyb((cx.fp as u64).wrapping_add(30208), (cx.fp as u64).wrapping_add(60928), &v207, 352);
										cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(30208), &v207, 352);
										v236 = i0ff3566d64cd3f9e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, v190);
										(v243, v244, v245, v246) = (v207, v236, splat(0u32 as u32), splat64(v17 as u64));
										'l64: loop {
											v247 = any(&v243);
											if v247 {
												v250 = cne_r(v244, splat(4294967295u32 as u32));
												v251 = and_r(v243, v250);
												v252 = any(&v251);
												if v252 {
													'b88: {
														v255 = i4797fff40c73e46d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v251, splat64(a0 as u64), a1, v244, splat64(a2 as u64), a3, a5);
														v256 = v255;
														v257 = and_r(v251, v256);
														v258 = any(&v257);
														if v258 {
															'b96: {
																if ((a6 != 0u64)) {
																	(v276, v277, v278) = (v257, splat(0u32 as u32), v246);
																	'l95: loop {
																		'b113: {
																			v279 = any(&v276);
																			if v279 {
																				v295 = clt_r(v277, splat(a4 as u32));
																				v296 = and_r(v276, v295);
																				v297 = any(&v296);
																				if v297 {
																					v300 = add_r(a7, v245);
																					v301 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v296, a0, a1, v244);
																					v302 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v296, a0, v301);
																					v304 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v296, 80);
																					v306 = i16a33f2fff56d770(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v296, v302, v244, v277);
																					v307 = bsl_w(v296, v306, v278);
																					iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v296, splat64(a6 as u64), v300, v277, v307);
																					v309 = bic_r(v296, v205);
																					v310 = any(&v309);
																					if v310 {
																						v314 = bsl_r(v309, add_r(v277, splat(1u32 as u32)), v277);
																						(v276, v277, v278) = (v309, v314, v307);
																						continue 'l95;
																					} else {
																						v281 = v307;
																						break 'b113;
																					}
																				} else {
																					v281 = v278;
																					break 'b113;
																				}
																			} else {
																				v281 = v278;
																				break 'b113;
																			}
																		}
																		v282 = bic_r(v257, v205);
																		v283 = add_r(a7, v245);
																		v285 = (((base_on(&v282, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v286 = mul_r(splat(4u32 as u32), v283);
																		{ let i = words1(v286); stj_u32(v282, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v285 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i574ac517d3e85929(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v282, splat64(a6 as u64), v283, splat((-1i64 as i32) as u32));
																		(v271, v272) = (v282, v281);
																		break 'b96;
																	}
																} else {
																	(v271, v272) = (v257, v246);
																	break 'b96;
																}
															}
															v274 = bsl_r(v271, add_r(v245, splat(1u32 as u32)), v245);
															(v264, v265) = (v274, v272);
															break 'b88;
														} else {
															(v264, v265) = (v245, v246);
															break 'b88;
														}
													}
													v266 = bic_r(v251, v205);
													v267 = any(&v266);
													if v267 {
														v317 = i0ff3566d64cd3f9e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v266, v190);
														v318 = bsl_r(v266, v317, v244);
														(v243, v244, v245, v246) = (v266, v318, v264, v265);
														continue 'l64;
													} else {
														v240 = v264;
														break 'b77;
													}
												} else {
													v240 = v245;
													break 'b77;
												}
											} else {
												v240 = v245;
												break 'b77;
											}
										}
									} else {
										v238 = i1a80d8778065b712(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a0, a1);
										(v321, v322, v323, v324) = (v207, splat(0u32 as u32), splat(0u32 as u32), splat64(v17 as u64));
										'l65: loop {
											v325 = any(&v321);
											if v325 {
												v328 = clt_r(v322, v238);
												v329 = and_r(v321, v328);
												v330 = any(&v329);
												if v330 {
													'b94: {
														v333 = ie0fd432986720e59(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v329, a0, a1, v322);
														v334 = v333;
														v335 = and_r(v329, v334);
														v336 = any(&v335);
														if v336 {
															'b103: {
																if ((a6 != 0u64)) {
																	(v354, v355, v356) = (v335, splat(0u32 as u32), v324);
																	'l102: loop {
																		'b118: {
																			v357 = any(&v354);
																			if v357 {
																				v373 = clt_r(v355, splat(a4 as u32));
																				v374 = and_r(v354, v373);
																				v375 = any(&v374);
																				if v375 {
																					v378 = add_r(a7, v323);
																					v379 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v374, a0, a1, v322);
																					v380 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v374, a0, v379);
																					v382 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v374, 80);
																					v384 = i16a33f2fff56d770(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v374, v380, v322, v355);
																					v385 = bsl_w(v374, v384, v356);
																					iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v374, splat64(a6 as u64), v378, v355, v385);
																					v387 = bic_r(v374, v205);
																					v388 = any(&v387);
																					if v388 {
																						v392 = bsl_r(v387, add_r(v355, splat(1u32 as u32)), v355);
																						(v354, v355, v356) = (v387, v392, v385);
																						continue 'l102;
																					} else {
																						v359 = v385;
																						break 'b118;
																					}
																				} else {
																					v359 = v356;
																					break 'b118;
																				}
																			} else {
																				v359 = v356;
																				break 'b118;
																			}
																		}
																		v360 = bic_r(v335, v205);
																		v361 = add_r(a7, v323);
																		v363 = (((base_on(&v360, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v364 = mul_r(splat(4u32 as u32), v361);
																		{ let i = words1(v364); stj_u32(v360, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v363 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i574ac517d3e85929(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v360, splat64(a6 as u64), v361, splat((-1i64 as i32) as u32));
																		(v349, v350) = (v360, v359);
																		break 'b103;
																	}
																} else {
																	(v349, v350) = (v335, v324);
																	break 'b103;
																}
															}
															v352 = bsl_r(v349, add_r(v323, splat(1u32 as u32)), v323);
															(v342, v343) = (v352, v350);
															break 'b94;
														} else {
															(v342, v343) = (v323, v324);
															break 'b94;
														}
													}
													v344 = bic_r(v329, v205);
													v345 = any(&v344);
													if v345 {
														v396 = bsl_r(v344, add_r(v322, splat(1u32 as u32)), v322);
														(v321, v322, v323, v324) = (v344, v396, v342, v343);
														continue 'l65;
													} else {
														v240 = v342;
														break 'b77;
													}
												} else {
													v240 = v323;
													break 'b77;
												}
											} else {
												v240 = v323;
												break 'b77;
											}
										}
									}
								}
								'b91: {
									if ((a6 != 0u64)) {
										'b101: {
											if v208 {
												if ((0u32 < a4)) {
													v404 = 0u32;
													'l108: loop {
														v405 = add_r(a7, v240);
														v406 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, splat64(a2 as u64), a3, splat(v404 as u32));
														iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, splat64(a6 as u64), v405, splat(v404 as u32), v406);
														if v208 {
															v425 = v404.wrapping_add(1u32);
															if v208 {
																if ((v425 < a4)) {
																	v404 = v425;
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
										v409 = add_r(a7, v240);
										v411 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v412 = mul_r(splat(4u32 as u32), v409);
										{ let i = words1(v412); stj_u32(v207, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v411 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										idc61994958541a1c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v207, a6, v409, (1i64 as i32));
										break 'b91;
									} else {
										break 'b91;
									}
								}
								v402 = bsl_r(v207, add_r(v240, splat(1u32 as u32)), v206);
								v44 = v402;
								break 'b5;
							} else {
								v44 = v206;
								break 'b5;
							}
						}
					} else {
						v44 = v50;
						break 'b5;
					}
				}
			} else {
				v44 = v50;
				break 'b5;
			}
		} else {
			v44 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v44;
}

