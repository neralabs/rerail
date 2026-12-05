//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `layer_kills`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91ace4f1fca261a5(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v41: R<1>;
	let mut v46: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v60: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v64: R<1>;
	let mut v79: R<2>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v87: R<1>;
	'b4: {
		v3 = k;
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v22 = ibea7fbe7236d0e43(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, a0, a1);
		v24 = ceq_r(v22, splat(4294967295u32 as u32));
		v25 = and_r(v3, v24);
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v30 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v31 = i575ac1b2bce2b9bc(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v26, v19, 0u32, v22, 5u32, 0u64);
			v34 = add_r(splat(v30 as u32), (lo::<1, 2>(v31)));
			v35 = i575ac1b2bce2b9bc(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v26, v19, 0u32, v22, 3u32, 0u64);
			v38 = add_r(v34, (lo::<1, 2>(v35)));
			(v43, v44, v45) = (v26, v34, v38);
			'l3: loop {
				'b9: {
					v46 = any(&v43);
					if v46 {
						v54 = clt_r(v44, v45);
						v55 = and_r(v43, v54);
						v56 = any(&v55);
						if v56 {
							'b14: {
								v60 = R(core::array::from_fn(|r| vshlq_u32(add_r(v44, v45).0[r], vdupq_n_s32(-1))));
								if ((v21 != 0u64)) {
									{ let b = bits(&v55); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v21 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v67 = i575ac1b2bce2b9bc(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v55, v17, 0u32, v60, 1u32, 0u64);
							v71 = clt_r((lo::<1, 2>(v67)), a2);
							v72 = and_r(v55, v71);
							v73 = bic_r(v55, v71);
							v75 = bsl_r(v72, add_r(v60, splat(1u32 as u32)), v44);
							v76 = bsl_r(v73, v60, v45);
							v77 = bic_r(v55, v25);
							(v43, v44, v45) = (v77, v75, v76);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b15: {
					v48 = clt_r(v44, v38);
					v49 = v48;
					v50 = and_r(v26, v49);
					v51 = any(&v50);
					if v51 {
						v79 = i575ac1b2bce2b9bc(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v50, v17, 0u32, v44, 1u32, 0u64);
						v83 = bsl_r(v50, ceq_r((lo::<1, 2>(v79)), a2), v48);
						v86 = v83;
						break 'b15;
					} else {
						v86 = v48;
						break 'b15;
					}
				}
				v87 = bsl_r(v26, v86, splat(if false { u32::MAX } else { 0 }));
				v41 = v87;
				break 'b4;
			}
		} else {
			v41 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v41;
}

/// `delta_batch_in_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91d9f29e655dc068(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v6: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v34: bool;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v56: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v105: u32;
	let mut v88: u64;
	let mut v93: u32;
	let mut v97: u32;
	v6 = k;
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0 as u64)) as *const u32).read_unaligned();
	v23 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v27 = cne_r(a3, splat(0u32 as u32));
	v28 = and_r(v6, v27);
	v29 = bic_r(v6, v28);
	v30 = any(&v29);
	if v30 {
		'b5: {
			v33 = (((a2.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v34 = (v33 != 0u32);
			if v34 {
				(((a2.wrapping_add((((8u32.wrapping_add(v20) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
				break 'b5;
			} else {
				v43 = a2.wrapping_add(8u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				(((v43 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
				break 'b5;
			}
		}
		if v30 {
			if ((0u32 < v21)) {
				v49 = 0u32;
				'l10: loop {
					'b13: {
						v56 = a1.wrapping_add((((v49.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						if v34 {
							(((v56.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
							break 'b13;
						} else {
							break 'b13;
						}
					}
					'b18: {
						if v30 {
							if ((0u32 < v23)) {
								v69 = 0u32;
								'l19: loop {
									'b26: {
										v76 = (((a2.wrapping_add((((v25.wrapping_add(v49.wrapping_mul(v23)).wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v76 != 4294967295u32)) {
											v88 = v56.wrapping_add((((60u32.wrapping_add(v69) as u64)).wrapping_mul(4u64)));
											v93 = (((a2.wrapping_add((((72u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v88 as u64)) as *mut u32).write_unaligned(v93);
											break 'b26;
										} else {
											break 'b26;
										}
									}
									if v30 {
										v97 = v69.wrapping_add(1u32);
										if v30 {
											if ((v97 < v23)) {
												v69 = v97;
												continue 'l19;
											} else {
												break 'b18;
											}
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					if v30 {
						v105 = v49.wrapping_add(1u32);
						if v30 {
							if ((v105 < v21)) {
								v49 = v105;
								continue 'l10;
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
	} else {
		return ;
	}
}

/// `probe_cmp`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i922693da69e80d55(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v12: i32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v34: u64;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: i64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v24: R<1>;
	let mut v57: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v12 = 0i32;
	(v16, v17, v18, v19) = (v1, splat(0u32 as u32), splat(v12 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, splat(a3 as u32));
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v40 = i4609d8b172c67dc7(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v29, a1, a2, and_r((lo::<1, 2>(shrv64(splat64(v34 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v17), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)));
					v41 = (words1(v17)[first(&v29) & 15] as u32);
					v42 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v29, a0, v41);
					v44 = ne64(v40, splat64(v42 as u64));
					v45 = and_r(v29, v44);
					v47 = lt64s(v40, splat64(v42 as u64));
					v48 = bic_r(v45, v47);
					v50 = bsl_r(v45, bsl_r(v48, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v18);
					v51 = orr_r(v19, v45);
					v52 = bic_r(v29, v51);
					v53 = any(&v52);
					if v53 {
						v57 = bsl_r(v52, add_r(v17, splat(1u32 as u32)), v17);
						(v16, v17, v18, v19) = (v52, v57, v50, v51);
						continue 'l1;
					} else {
						(v22, v23) = (v51, v50);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v1, v22);
		return bsl_r(v24, splat((0i64 as i32) as u32), v23);
	}
}

/// `wave_head_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92768c93c5e2ca8c(cx: Cx) {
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
	if0769b7f8b9bc0d0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_enc_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9297f4d5232f0931(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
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
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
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
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v108 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(76800), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(76800), &v95, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v95, 216);
			v113 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20180), 216);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v119 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(59904), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(59904), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(38144), 104);
			v128 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56832), 64);
			cpyb((cx.fp as u64).wrapping_add(56832), (cx.fp as u64).wrapping_add(33792), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(41472), 104);
			i95e8986639c9f3f2(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, splat64(v129 as u64), v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(82944), 104);
			cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(82944), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44800), 360);
			i8d6b7ae33dba2d0f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v107, v113, splat64(v125 as u64), v126);
			v142 = fla((cx.fp as u64).wrapping_add(89088), 360);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(89088), &v95, 360);
			i57e1c510f24dc55c(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `rr_text`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92d18bcf79116696(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v6 = fla((cx.fp as u64).wrapping_add(512), 24);
	zrob((cx.fp as u64).wrapping_add(512), &v1, 24);
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u64(v1, splat64(v8 as u64), |j| (((cx.fp as u64).wrapping_add(512)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v10 = fla((cx.fp as u64).wrapping_add(520), 24);
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(40u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = i74f6b65edc57b52c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v12, v13, v14, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64).wrapping_add(520)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(524), 24);
	v18 = (((v11 as u64)) as *const u64).read_unaligned();
	v19 = (((v11 as u64)) as *const u64).read_unaligned();
	v20 = i61ffd20d10c41cd5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v18, v13, v19, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v20, |j| (((cx.fp as u64).wrapping_add(524)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(528), 24);
	{ let i = words1(iota(0)); stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(528)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(1536), 24);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `wv_xown`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i930adda3d422e947(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v16 = add_r(a1, splat(4u32 as u32));
		v19 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v16), 1);
		v20 = i62f59a8eab5620f6(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v13, v19);
		v21 = ceq_r(v20, splat(4294967295u32 as u32));
		v22 = v21;
		v23 = bic_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v26 = add_r(a1, splat(12u32 as u32));
			v29 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v23, v26), 1);
			v33 = bsl_r(v23, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32)), v21);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v21;
			break 'b3;
		}
	}
	'b6: {
		v37 = v36;
		v38 = bic_r(v0, v37);
		v39 = any(&v38);
		if v39 {
			v42 = id299375415d3197d(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v38, v13, a0.wrapping_add(208u64), v20);
			v44 = bsl_r(v38, cne_r(v42, splat(4294967295u32 as u32)), v36);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v36;
			break 'b6;
		}
	}
	return v47;
}

/// `src_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9313bbfd2b2e72d8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: bool) {
	let mut v6: R<1>;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v52: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u32;
	let mut v66: u64;
	let mut v68: u32;
	let mut v73: u32;
	let mut v84: u32;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v88: u64;
	let mut v90: u32;
	let mut v92: R<1>;
	let mut v93: u32;
	let mut v94: u32;
	let mut v95: bool;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u64;
	let mut v108: u64;
	let mut v110: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v118: u32;
	let mut v119: u32;
	let mut v120: u32;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u32;
	let mut v97: u64;
	let mut v129: u32;
	v6 = k;
	v18 = (cx.fp as u64).wrapping_add(6400);
	core::ptr::copy((a0 as u64) as *const u8, (v18 as u64) as *mut u8, 176);
	v20 = (cx.fp as u64).wrapping_add(6584);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v22);
	(((v20 as u64)) as *mut u64).write_unaligned(v23.wrapping_add(432u64));
	if a3 {
		'b7: {
			v27 = (cx.fp as u64).wrapping_add(6576);
			v29 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v30 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v29);
			(((v27 as u64)) as *mut u64).write_unaligned(v30);
			v32 = (cx.fp as u64).wrapping_add(6592);
			v33 = (((v27 as u64)) as *const u64).read_unaligned();
			(((v32 as u64)) as *mut u64).write_unaligned(v33.wrapping_add(344u64));
			v36 = (cx.fp as u64).wrapping_add(6608);
			v37 = (((a2 as u64)) as *const u32).read_unaligned();
			(((v36 as u64)) as *mut u32).write_unaligned(v37);
			v39 = (cx.fp as u64).wrapping_add(6612);
			v40 = (((v27 as u64)) as *const u64).read_unaligned();
			v42 = (((v40.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v44 = (((v40.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v42 < v44)) {
				v73 = v42;
				break 'b7;
			} else {
				v73 = v44;
				break 'b7;
			}
		}
		(((v39 as u64)) as *mut u32).write_unaligned(v73);
		v75 = (cx.fp as u64).wrapping_add(6600);
		(((v75 as u64)) as *mut u32).write_unaligned(4294967295u32);
		v77 = (cx.fp as u64).wrapping_add(6604);
		(((v77 as u64)) as *mut u32).write_unaligned(0u32);
		v79 = (cx.fp as u64).wrapping_add(19968);
		core::ptr::copy((v18 as u64) as *const u8, (v79 as u64) as *mut u8, 216);
		return ;
	} else {
		'b8: {
			v47 = (cx.fp as u64).wrapping_add(13312);
			core::ptr::copy((a2 as u64) as *const u8, (v47 as u64) as *mut u8, 20);
			v49 = (cx.fp as u64).wrapping_add(6576);
			(((v49 as u64)) as *mut u64).write_unaligned(0u64);
			v51 = (cx.fp as u64).wrapping_add(6600);
			v52 = (((v47 as u64)) as *const u32).read_unaligned();
			(((v51 as u64)) as *mut u32).write_unaligned(v52);
			v54 = (cx.fp as u64).wrapping_add(6604);
			v55 = (cx.fp as u64).wrapping_add(13316);
			v56 = (((v55 as u64)) as *const u32).read_unaligned();
			(((v54 as u64)) as *mut u32).write_unaligned(v56);
			v58 = (cx.fp as u64).wrapping_add(6608);
			v59 = (cx.fp as u64).wrapping_add(13320);
			v60 = (((v59 as u64)) as *const u32).read_unaligned();
			(((v58 as u64)) as *mut u32).write_unaligned(v60);
			v62 = (cx.fp as u64).wrapping_add(6592);
			v63 = (((v47 as u64)) as *const u32).read_unaligned();
			v64 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v63);
			v65 = (((v47 as u64)) as *const u32).read_unaligned();
			v66 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v65);
			v68 = (((v66.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v68 == 810440018u32)) {
				v84 = 344u32;
				break 'b8;
			} else {
				v84 = 432u32;
				break 'b8;
			}
		}
		(((v62 as u64)) as *mut u64).write_unaligned(v64.wrapping_add(((v84 as u64))));
		v88 = (cx.fp as u64).wrapping_add(6612);
		(((v88 as u64)) as *mut u32).write_unaligned(0u32);
		v90 = (((v47 as u64)) as *const u32).read_unaligned();
		(v92, v93, v94) = (v6, 0u32, v90);
		'l9: loop {
			'b14: {
				v95 = any(&v92);
				if v95 {
					v100 = (((v55 as u64)) as *const u32).read_unaligned();
					v102 = splat(if ((v93 < v100)) { u32::MAX } else { 0 });
					v103 = and_r(v92, v102);
					v104 = any(&v103);
					if v104 {
						v107 = (cx.fp as u64).wrapping_add(14592);
						v108 = (cx.fp as u64).wrapping_add(17152);
						ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v103, a0, splat(v94 as u32));
						v110 = fla((cx.fp as u64).wrapping_add(35840), 80);
						{ let f = at((cx.fp as u64).wrapping_add(35840), iota(0), 80); core::ptr::copy(f[first(&v103) & 15] as *const u8, (v108 as u64) as *mut u8, 80); }
						core::ptr::copy((v108 as u64) as *const u8, (v107 as u64) as *mut u8, 80);
						v113 = (cx.fp as u64).wrapping_add(14640);
						v114 = (((v113 as u64)) as *const u32).read_unaligned();
						v115 = (cx.fp as u64).wrapping_add(14636);
						v116 = (((v115 as u64)) as *const u32).read_unaligned();
						v117 = v114.wrapping_sub(v116);
						v118 = i08c537deb3d1bd5d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v103, v107);
						v119 = v117.wrapping_add(v118);
						v120 = (((v88 as u64)) as *const u32).read_unaligned();
						(((v88 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(v119));
						v123 = (cx.fp as u64).wrapping_add(14644);
						v124 = (((v123 as u64)) as *const u32).read_unaligned();
						v125 = if any(&v103) { v124 } else { v94 };
						if v104 {
							v129 = if any(&v103) { v93.wrapping_add(1u32) } else { v93 };
							(v92, v93, v94) = (v103, v129, v125);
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
			v97 = (cx.fp as u64).wrapping_add(19968);
			core::ptr::copy((v18 as u64) as *const u8, (v97 as u64) as *mut u8, 216);
			return ;
		}
	}
}

/// `ch_mark_groups`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i937a21a4c1646933(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v1: R<1>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u32;
	let mut v53: bool;
	let mut v70: u32;
	let mut v71: u32;
	let mut v56: bool;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v209: u32;
	let mut v67: u32;
	let mut v113: u32;
	let mut v82: u32;
	let mut v203: u32;
	let mut v86: u32;
	let mut v89: u32;
	let mut v109: u32;
	let mut v117: u32;
	let mut v91: u32;
	let mut v119: u32;
	let mut v120: u32;
	let mut v121: u32;
	let mut v124: u32;
	let mut v128: u32;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v184: u32;
	let mut v188: u32;
	let mut v192: u32;
	let mut v194: u32;
	let mut v167: bool;
	let mut v174: u32;
	let mut v181: u32;
	v1 = k;
	v23 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
	v24 = a1.wrapping_add(48u32);
	if ((0u32 < v23)) {
		(v27, v28) = (v24, 0u32);
		'l3: loop {
			'b8: {
				v31 = a0.wrapping_add(((v27.wrapping_add(8u32) as u64)));
				v32 = (((v31 as u64)) as *const u32).read_unaligned();
				v36 = v27.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v32))));
				v39 = (((a0.wrapping_add(((v27 as u64))) as u64)) as *const u32).read_unaligned();
				if ((v39 == 2u32)) {
					'b11: {
						v44 = (((v31 as u64)) as *const u32).read_unaligned();
						v47 = a0.wrapping_add(((v27.wrapping_add(12u32) as u64)));
						v48 = (((v47 as u64)) as *const u32).read_unaligned();
						v52 = (((a0.wrapping_add(((v27.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
						v53 = any(&v1);
						if v53 {
							if ((0u32 < v44)) {
								(v58, v59, v60) = (0u32, 0u32, 0u32);
								'l14: loop {
									'b26: {
										v67 = (((a0.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v58)))) as u64))) as u64)) as *const u32).read_unaligned();
										if ((v67 == 6u32)) {
											v82 = 1u32;
											break 'b26;
										} else {
											v82 = v59;
											break 'b26;
										}
									}
									'b35: {
										if ((v67 == 1u32)) {
											v86 = (v60 | 1u32.wrapping_shl(v58 as u32));
											v89 = v86;
											break 'b35;
										} else {
											v89 = v60;
											break 'b35;
										}
									}
									if v53 {
										v91 = v58.wrapping_add(1u32);
										if v53 {
											if ((v91 < v44)) {
												(v58, v59, v60) = (v91, v82, v89);
												continue 'l14;
											} else {
												(v70, v71) = (v82, v89);
												break 'b11;
											}
										} else {
											(v70, v71) = (v82, v89);
											break 'b11;
										}
									} else {
										(v70, v71) = (v82, v89);
										break 'b11;
									}
								}
							} else {
								(v70, v71) = (0u32, 0u32);
								break 'b11;
							}
						} else {
							(v70, v71) = (0u32, 0u32);
							break 'b11;
						}
					}
					'b23: {
						if ((((v48 & 255u32)) == 255u32)) {
							if ((v70 == 0u32)) {
								if ((v71 != 0u32)) {
									if ((v52 != 4294967295u32)) {
										'b40: {
											v109 = v23.wrapping_sub(1u32).wrapping_sub(v28);
											if ((v109 < 8u32)) {
												v117 = v109;
												break 'b40;
											} else {
												v117 = 8u32;
												break 'b40;
											}
										}
										if v53 {
											if ((1u32 <= v117)) {
												(v119, v120, v121) = (v36, 1u32, 0u32);
												'l49: loop {
													'b54: {
														v124 = (((a0.wrapping_add(((v119 as u64))) as u64)) as *const u32).read_unaligned();
														v128 = (((a0.wrapping_add(((v119.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((v124 != 3u32)) {
															if ((v124 != 4u32)) {
																if ((v124 != 5u32)) {
																	v113 = v121;
																	break 'b23;
																} else {
																	break 'b54;
																}
															} else {
																break 'b54;
															}
														} else {
															break 'b54;
														}
													}
													'b61: {
														if v53 {
															'b64: {
																v148 = (((a0.wrapping_add(((v119.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																v149 = i042f65d905acc77c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, v119, v52, 1u32);
																v151 = (v148 & ((!v149)));
																if ((v124 == 3u32)) {
																	if ((((v128.wrapping_shr(16u32 as u32) & 1u32)) == 0u32)) {
																		if ((((v128 & 255u32)) == 255u32)) {
																			v167 = i5659b862d0c5a37a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, v119);
																			if ((!v167)) {
																				if ((v151 != 0u32)) {
																					v174 = i042f65d905acc77c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, v119, v52, 0u32);
																					if ((((v174 & v71)) == v71)) {
																						v181 = (v121 | 1u32.wrapping_shl(v120.wrapping_sub(1u32) as u32));
																						v184 = v181;
																						break 'b64;
																					} else {
																						v184 = v121;
																						break 'b64;
																					}
																				} else {
																					v184 = v121;
																					break 'b64;
																				}
																			} else {
																				v184 = v121;
																				break 'b64;
																			}
																		} else {
																			v184 = v121;
																			break 'b64;
																		}
																	} else {
																		v184 = v121;
																		break 'b64;
																	}
																} else {
																	v184 = v121;
																	break 'b64;
																}
															}
															v188 = (((a0.wrapping_add(((v119.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v192 = v119.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v188))));
															(v155, v156) = (v192, v184);
															break 'b61;
														} else {
															(v155, v156) = (v119, v121);
															break 'b61;
														}
													}
													if v53 {
														v194 = v120.wrapping_add(1u32);
														if v53 {
															if ((v194 <= v117)) {
																(v119, v120, v121) = (v155, v194, v156);
																continue 'l49;
															} else {
																v113 = v156;
																break 'b23;
															}
														} else {
															v113 = v156;
															break 'b23;
														}
													} else {
														v113 = v156;
														break 'b23;
													}
												}
											} else {
												v113 = 0u32;
												break 'b23;
											}
										} else {
											v113 = 0u32;
											break 'b23;
										}
									} else {
										v113 = 0u32;
										break 'b23;
									}
								} else {
									v113 = 0u32;
									break 'b23;
								}
							} else {
								v113 = 0u32;
								break 'b23;
							}
						} else {
							v113 = 0u32;
							break 'b23;
						}
					}
					if v53 {
						v203 = (v48 & ((!33423360u32)));
						(((v47 as u64)) as *mut u32).write_unaligned(((v203 | v113.wrapping_shl(17u32 as u32))));
						break 'b8;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v56 = any(&v1);
			if v56 {
				v209 = v28.wrapping_add(1u32);
				if v56 {
					if ((v209 < v23)) {
						(v27, v28) = (v36, v209);
						continue 'l3;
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

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9396a7b51992598c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: u64) -> R<2> {
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	v8 = eor_r(a2, splat64(a3 as u64));
	v9 = lo::<1, 2>(v8);
	v11 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v14 = orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v15 = R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v17 = orr_r(v15, R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v27 = eor_r(v23, R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v29 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v31 = eor_r(v27, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 1]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v32);
}

/// `order_passes_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9397c4adfd911bc7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
	let mut v42: u32;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v52: u32;
	let mut v56: u32;
	let mut v60: u64;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v74: R<1>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v102: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: u32;
	let mut v121: u32;
	let mut v122: u32;
	let mut v123: u32;
	v4 = k;
	v42 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (cx.fp as u64).wrapping_add(7936);
	v47 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v49 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v49 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	core::ptr::copy((v47 as u64) as *const u8, (v46 as u64) as *mut u8, 176);
	v52 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v52 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v56 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v52);
			v60 = a1.wrapping_add((((v52.wrapping_mul(v42) as u64)).wrapping_mul(4u64)));
			v63 = a2.wrapping_add(((v52.wrapping_mul(v44) as u64)));
			v69 = ((v52.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v74 = add_r(splat(a27.wrapping_sub(v56).wrapping_mul(16u32) as u32), a28);
			v79 = (((v70.wrapping_add((((0u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v80 = cge_r(v74, splat(v79 as u32));
			v81 = v80;
			v82 = bic_r(v4, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v86 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v87 = (v86 != 0u32);
					if v87 {
						v102 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v98 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v100 = bsl_r(v82, splat(if ((v98 != 0u32)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
						v102 = v100;
						break 'b8;
					}
				}
				v103 = bsl_r(v82, v102, v80);
				v90 = v103;
				break 'b7;
			} else {
				v90 = v80;
				break 'b7;
			}
		}
		v91 = v90;
		v92 = and_r(v4, v91);
		v93 = bic_r(v4, v92);
		v94 = any(&v93);
		if v94 {
			v105 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v106 = fla((cx.fp as u64).wrapping_add(24576), 144);
			i03e267de8ec0e72b(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v46, v60, v63);
			v108 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v93, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v93, 144);
			v112 = (((v60.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v113 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v46, v112);
			v114 = fla((cx.fp as u64).wrapping_add(20096), 144);
			v115 = ld_u32(((cx.fp as u64).wrapping_add(20096)) as *const u8, iota(0), 144);
			v116 = i4946b475a37ed503(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v105);
			v117 = i0b356250f9241345(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v105);
			v118 = fla((cx.fp as u64).wrapping_add(20076), 144);
			v119 = ld_u32(((cx.fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
			v120 = (((cx.fp as u64).wrapping_add(20096).wrapping_add(first(&v93) as u64 * 144)) as *const u32).read_unaligned();
			v121 = (words1(v116)[first(&v93) & 15] as u32);
			v122 = (words1(v117)[first(&v93) & 15] as u32);
			v123 = (((cx.fp as u64).wrapping_add(20076).wrapping_add(first(&v93) as u64 * 144)) as *const u32).read_unaligned();
			i6e0e882d703fc01a(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v105, v113, v120, v113, v121, v122, v123, v74);
			return ;
		} else {
			return ;
		}
	}
}

/// `intern_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93b8edd2dc2d6bc0(cx: Cx) {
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
	ieac7cd6ef98cbedd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `plan_order_order_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93f054b8e37a2099(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v125: u64;
	let mut v130: u32;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: u64;
	let mut v141: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u64;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(45568);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(16u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v10, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v10, v102);
		v104 = bic_r(v10, v103);
		v105 = any(&v104);
		if v105 {
			'b13: {
				v117 = (((v71.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v118 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v104, v57, v117);
				v120 = (((v71.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v104, v57, v120);
				v123 = (((v118.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
				v125 = (((v74.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
				if ((v125 != 0u64)) {
					v130 = 336u32.wrapping_add(1704u32.wrapping_mul(v123));
					v132 = add_r(splat(v130 as u32), mul_r(splat(4u32 as u32), v85));
					v135 = ld_u32((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v104, v132), 1);
					v138 = v135;
					break 'b13;
				} else {
					v138 = v85;
					break 'b13;
				}
			}
			v139 = (cx.fp as u64).wrapping_add(20992);
			idfdf1f21025af3ff(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v104, v57, v74);
			v141 = (cx.fp as u64).wrapping_add(44032);
			core::ptr::copy((v141 as u64) as *const u8, (v139 as u64) as *mut u8, 216);
			v144 = (((v71.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v145 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v104, v57, v144);
			v147 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v148 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v104, v57, v147);
			v150 = (((v74.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
			if76b7bc5b0356668(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v104, v139, v118, v121, v145, v148, v138, v150);
			return ;
		} else {
			return ;
		}
	}
}

/// `wave_retract_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94bc63c6679e3804(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `runs_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94bf8b222039f229(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v26: i64;
	let mut v36: i64;
	let mut v33: i32;
	let mut v34: i64;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v26 = (((a0.wrapping_add(((v13.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i64).read_unaligned();
			v36 = v26;
			break 'b3;
		} else {
			v33 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
			v34 = (v33 as i64);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `text_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i950717e343e8db35(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v91: bool;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v127: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v194: bool;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v172: bool;
	let mut v176: bool;
	let mut v184: bool;
	let mut v180: bool;
	let mut v188: bool;
	let mut v192: bool;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	'b5: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v22 = (l64(a0)[first(&v5) & 15] as u64);
		v24 = eq64(a0, splat64(v22 as u64));
		v25 = bic_r(v5, v24);
		v26 = (l64(a1)[first(&v5) & 15] as u64);
		v28 = eq64(a1, splat64(v26 as u64));
		v29 = bic_r(v5, v28);
		v30 = orr_r(v25, v29);
		v31 = (l64(a2)[first(&v5) & 15] as u64);
		v33 = eq64(a2, splat64(v31 as u64));
		v34 = bic_r(v5, v33);
		v35 = orr_r(v30, v34);
		v36 = any(&v35);
		if v36 {
			v38 = lda_u32(a1, v5);
			v39 = add64(a0, splat64(12u64 as u64));
			v40 = lda_u32(v39, v5);
			v42 = cge_r(v38, v40);
			v43 = and_r(v5, v42);
			v44 = bic_r(v5, v43);
			v45 = any(&v44);
			if v45 {
				'b9: {
					v51 = lda_u64(a0, v44);
					v52 = lda_u32(a1, v44);
					sta_u32(a1, v44, add_r(v52, splat(1u32 as u32)));
					v57 = lda_u8(add64(v51, cat_w(v52, R([vdupq_n_u32(0); 1]))), v44);
					v58 = v57;
					v60 = cne_r(lda_u8(add64(a0, splat64(16u64 as u64)), v44), R([vdupq_n_u32(0); 1]));
					v61 = ceq_r(v60, R([vdupq_n_u32(0); 1]));
					v64 = orr_r(v61, cne_r(v58, splat(92u32 as u32)));
					v65 = and_r(v44, v64);
					v66 = any(&v65);
					if v66 {
						v70 = clt_r(v58, splat(128u32 as u32));
						v71 = bic_r(v65, v70);
						v73 = clt_r(v58, splat(224u32 as u32));
						v74 = bic_r(v71, v73);
						v76 = clt_r(v58, splat(240u32 as u32));
						v77 = bic_r(v74, v76);
						v80 = bsl_r(v71, bsl_r(v74, bsl_r(v77, splat(4u32 as u32), splat(3u32 as u32)), splat(2u32 as u32)), splat(1u32 as u32));
						sta_u32(a2, v65, v58);
						(v89, v90) = (v65, splat(1u32 as u32));
						'l8: loop {
							'b16: {
								v91 = any(&v89);
								if v91 {
									v97 = clt_r(v90, v80);
									v98 = v97;
									v99 = and_r(v89, v98);
									v100 = lda_u32(a1, v99);
									v101 = lda_u32(v39, v99);
									v104 = and_r(v97, clt_r(v100, v101));
									v105 = and_r(v89, v104);
									v106 = any(&v105);
									if v106 {
										v109 = lda_u64(a0, v105);
										v110 = lda_u32(a1, v105);
										sta_u32(a1, v105, add_r(v110, splat(1u32 as u32)));
										v115 = lda_u8(add64(v109, cat_w(v110, R([vdupq_n_u32(0); 1]))), v105);
										v116 = v115;
										v118 = R(core::array::from_fn(|r| vshlq_u32(v116.0[r], vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v90).0[r], vdupq_n_u32(31))))));
										v119 = lda_u32(a2, v105);
										sta_u32(a2, v105, orr_r(v119, v118));
										v122 = bic_r(v105, v43);
										v123 = any(&v122);
										if v123 {
											v127 = bsl_r(v122, add_r(v90, splat(1u32 as u32)), v90);
											(v89, v90) = (v122, v127);
											continue 'l8;
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								} else {
									break 'b16;
								}
							}
							v93 = bic_r(v65, v43);
							v94 = bsl_r(v93, v80, splat(0u32 as u32));
							v95 = orr_r(v43, v93);
							(v84, v85) = (v95, v94);
							break 'b9;
						}
					} else {
						(v84, v85) = (v43, splat(0u32 as u32));
						break 'b9;
					}
				}
				v86 = bic_r(v44, v84);
				v87 = any(&v86);
				if v87 {
					'b21: {
						v130 = lda_u32(a1, v86);
						v131 = lda_u32(v39, v86);
						v133 = cge_r(v130, v131);
						v134 = and_r(v86, v133);
						v135 = any(&v134);
						if v135 {
							v138 = i331ab2e03d6fab9f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v134, splat(92u32 as u32), a2);
							v139 = bsl_r(v134, v138, v85);
							v140 = orr_r(v84, v134);
							(v143, v144) = (v140, v139);
							break 'b21;
						} else {
							(v143, v144) = (v84, v85);
							break 'b21;
						}
					}
					v145 = bic_r(v86, v143);
					v146 = any(&v145);
					if v146 {
						v148 = lda_u64(a0, v145);
						v149 = lda_u32(a1, v145);
						sta_u32(a1, v145, add_r(v149, splat(1u32 as u32)));
						v154 = lda_u8(add64(v148, cat_w(v149, R([vdupq_n_u32(0); 1]))), v145);
						v155 = v154;
						(v158, v159, v160) = (v145, v145, v144);
						'l24: loop {
							v161 = any(&v158);
							if v161 {
								'b41: {
									'b40: {
										'b38: {
											'b39: {
												'b37: {
													'b36: {
														v163 = (words1(v155)[first(&v158) & 15] as u32);
														v165 = ceq_r(v155, splat(v163 as u32));
														v166 = and_r(v158, v165);
														v167 = bic_r(v158, v166);
														match v163 {
															34u32 => {
																v194 = any(&v166);
																if v194 {
																	v202 = i331ab2e03d6fab9f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v166, splat(34u32 as u32), a2);
																	v203 = bsl_r(v166, v202, v160);
																	(v170, v171) = (v9, v203);
																	break 'b36;
																} else {
																	(v158, v159, v160) = (v167, v166, v160);
																	continue 'l24;
																}
															}
															92u32 => {
																(v170, v171) = (v166, v160);
																break 'b36;
															}
															110u32 => {
																(v174, v175) = (v166, v160);
																break 'b37;
															}
															114u32 => {
																(v182, v183) = (v166, v160);
																break 'b38;
															}
															116u32 => {
																(v178, v179) = (v166, v160);
																break 'b39;
															}
															117u32 => {
																(v186, v187) = (v166, v160);
																break 'b40;
															}
															_ => {
																(v190, v191) = (v166, v160);
																break 'b41;
															}
														}
													}
													v172 = any(&v170);
													if v172 {
														v206 = i331ab2e03d6fab9f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v170, splat(92u32 as u32), a2);
														v207 = bsl_r(v170, v206, v171);
														(v174, v175) = (v9, v207);
														break 'b37;
													} else {
														(v158, v159, v160) = (v167, v170, v171);
														continue 'l24;
													}
												}
												v176 = any(&v174);
												if v176 {
													v210 = i331ab2e03d6fab9f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v174, splat(10u32 as u32), a2);
													v211 = bsl_r(v174, v210, v175);
													(v178, v179) = (v9, v211);
													break 'b39;
												} else {
													(v158, v159, v160) = (v167, v174, v175);
													continue 'l24;
												}
											}
											v180 = any(&v178);
											if v180 {
												v214 = i331ab2e03d6fab9f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v178, splat(9u32 as u32), a2);
												v215 = bsl_r(v178, v214, v179);
												(v182, v183) = (v9, v215);
												break 'b38;
											} else {
												(v158, v159, v160) = (v167, v178, v179);
												continue 'l24;
											}
										}
										v184 = any(&v182);
										if v184 {
											v218 = i331ab2e03d6fab9f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v182, splat(13u32 as u32), a2);
											v219 = bsl_r(v182, v218, v183);
											(v186, v187) = (v9, v219);
											break 'b40;
										} else {
											(v158, v159, v160) = (v167, v182, v183);
											continue 'l24;
										}
									}
									v188 = any(&v186);
									if v188 {
										'b56: {
											v222 = idaf03c6295c54530(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v186, a0, a1);
											v224 = ceq_r(v222, splat(4294967295u32 as u32));
											v225 = bic_r(v186, v224);
											v226 = any(&v225);
											if v226 {
												v229 = i331ab2e03d6fab9f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v225, v222, a2);
												v230 = bsl_r(v225, v229, splat(4294967295u32 as u32));
												v233 = v230;
												break 'b56;
											} else {
												v233 = splat(4294967295u32 as u32);
												break 'b56;
											}
										}
										v234 = bsl_r(v186, v233, v187);
										(v190, v191) = (v9, v234);
										break 'b41;
									} else {
										(v158, v159, v160) = (v167, v186, v187);
										continue 'l24;
									}
								}
								v192 = any(&v190);
								if v192 {
									v236 = lda_u32(a1, v190);
									sta_u32(a1, v190, sub_r(v236, splat(1u32 as u32)));
									v239 = i331ab2e03d6fab9f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v190, splat(92u32 as u32), a2);
									v240 = bsl_r(v190, v239, v191);
									(v158, v159, v160) = (v167, v9, v240);
									continue 'l24;
								} else {
									(v158, v159, v160) = (v167, v190, v191);
									continue 'l24;
								}
							} else {
								v49 = v160;
								break 'b5;
							}
						}
					} else {
						v49 = v144;
						break 'b5;
					}
				} else {
					v49 = v85;
					break 'b5;
				}
			} else {
				v49 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v47 = i40a987ea9a5c8abd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v22, v26, v31);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `merge_ranks_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9523e791e7d8f4cb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = if7cba57f7c65a19c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i956c83ebd06087ef(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v30: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0) & 15] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = (l64(a2)[first(&v0) & 15] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = i851b63f555e227a0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v25 = cgt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v0, v25);
			v28 = bsl_r(v26, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
			v32 = v28;
			break 'b3;
		} else {
			v30 = i1739adf846f6a632(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, v11, v16, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i956f6e32a7074748(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: R<2>;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = idbfc6fb037a7bf66(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(splat(v22 as u32), mul_r(a3, splat(776u32 as u32))), v12, a2);
	return v25;
}

/// `rr_text`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i957fe7e87ad53508(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v6 = fla((cx.fp as u64).wrapping_add(512), 24);
	zrob((cx.fp as u64).wrapping_add(512), &v1, 24);
	v8 = lda_u64(a0, v1);
	{ let i = words1(iota(0)); stj_u64(v1, v8, |j| (((cx.fp as u64).wrapping_add(512)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v10 = fla((cx.fp as u64).wrapping_add(520), 24);
	v11 = add64(a0, splat64(8u64 as u64));
	v12 = lda_u64(v11, v1);
	v13 = add64(a0, splat64(40u64 as u64));
	v14 = lda_u64(v11, v1);
	v15 = i8992e1fb428eafb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v12, v13, v14, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64).wrapping_add(520)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(524), 24);
	v18 = lda_u64(v11, v1);
	v19 = lda_u64(v11, v1);
	v20 = i95f2562492dd9ceb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v18, v13, v19, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v20, |j| (((cx.fp as u64).wrapping_add(524)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(528), 24);
	{ let i = words1(iota(0)); stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(528)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(1536), 24);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95b4ee27c2e2c592(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v23: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v23 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
			v28 = cne_r(and_r(eq64(cat_w(v23, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v29 = and_r(v4, v28);
			v30 = bic_r(v4, v28);
			v31 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
			v32 = any(&v30);
			if v32 {
				v39 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
				v42 = and_r(v39, add_r(v23, splat(((18446744073709551615u64 as u32)) as u32)));
				v45 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v30);
				v47 = v45;
				v48 = add_r(a1, splat(0u32 as u32));
				v50 = and_r(v48, splat(((18446744073709551608u64 as u32)) as u32));
				v52 = add_r(v50, mul_r(v47, splat(8u32 as u32)));
				v57 = lda_u64(add64(a0, cat_w(add_r(v52, R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 1]))), v30);
				v58 = ia081d1de09991e14(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v30, a0, a1, a2);
				v63 = cne_r(and_r(eq64(and_r(v57, v58), v58), splat(1)), splat((0i64 as i32) as u32));
				v64 = bic_r(v30, v63);
				v66 = bsl_r(v30, bsl_r(v64, splat(0u32 as u32), splat(1u32 as u32)), v31);
				v36 = v66;
				break 'b5;
			} else {
				v36 = v31;
				break 'b5;
			}
		} else {
			v34 = id323151a1ca060b5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `clif_col_sealed`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95da26c7f24e3291(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v19: R<1>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: u32;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v130: R<1>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v128: R<2>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v159: bool;
	let mut v191: R<2>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v202: R<2>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v210: R<2>;
	let mut v215: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v203: R<2>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<1>;
	let mut v260: R<2>;
	let mut v242: bool;
	let mut v251: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v347: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v275: R<2>;
	let mut v276: R<1>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v310: R<2>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v319: R<2>;
	let mut v320: R<1>;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v335: R<2>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v354: R<2>;
	let mut v358: R<2>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v374: R<2>;
	let mut v375: R<1>;
	let mut v378: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v388: R<2>;
	let mut v389: R<1>;
	let mut v392: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v397: R<1>;
	let mut v398: R<2>;
	let mut v400: R<1>;
	let mut v402: R<1>;
	let mut v404: R<1>;
	let mut v407: R<2>;
	let mut v408: R<1>;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v423: R<2>;
	let mut v426: R<2>;
	let mut v348: R<2>;
	let mut v303: R<2>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v427: bool;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v433: R<2>;
	let mut v437: R<2>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<2>;
	let mut v444: R<1>;
	let mut v447: R<1>;
	let mut v448: R<2>;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v466: R<1>;
	let mut v468: R<1>;
	let mut v470: R<1>;
	let mut v473: R<2>;
	let mut v474: R<1>;
	let mut v477: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v487: R<2>;
	let mut v489: R<2>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v498: R<2>;
	let mut v499: R<1>;
	let mut v502: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v522: R<2>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v534: R<1>;
	let mut v537: R<2>;
	let mut v538: R<1>;
	let mut v541: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v551: R<2>;
	let mut v554: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	'b5: {
		v8 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v33 = cat_w(a2, R([vdupq_n_u32(0); 1]));
		v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, a1), 1);
		v37 = add_r(a1, splat(4u32 as u32));
		v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, v37), 1);
		v41 = cat_w(v40, R([vdupq_n_u32(0); 1]));
		v42 = add_r(a1, splat(24u32 as u32));
		v45 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, v42), 1);
		v49 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v40, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
		v53 = cne_r(and_r(ge64(v41, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v54 = bic_r(v8, v53);
		v55 = bsl_w(v54, v49, splat64(18446744073709551615u64 as u64));
		v59 = cne_r(and_r(ceq_r(v36, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
		v60 = and_r(v8, v59);
		v61 = bic_r(v8, v59);
		v62 = bsl_w(v60, v45, splat64(0u64 as u64));
		v63 = any(&v61);
		if v63 {
			'b6: {
				v65 = add_r(a1, splat(48u32 as u32));
				v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
				v70 = v68;
				v71 = (18446744073709551608u64 as u32);
				v72 = and_r(v65, splat(v71 as u32));
				v75 = bsl_r(v61, add_r(v72, mul_r(v70, splat(8u32 as u32))), splat(0u32 as u32));
				v79 = cne_r(and_r(ceq_r(v36, splat(1u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v80 = and_r(v61, v79);
				v81 = bic_r(v61, v79);
				v82 = any(&v80);
				if v82 {
					v87 = mul64(v33, v41);
					v89 = lo::<1, 2>(shr64(v87, (6u64 as u32) % 64));
					v91 = and_r((lo::<1, 2>(v87)), splat(63u32 as u32));
					v93 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
					v96 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v80, v93), 1);
					v97 = add_r(v93, splat(8u32 as u32));
					v100 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v80, v97), 1);
					v103 = shrv64(v96, and_r(lo::<1, 2>(cat_w(and_r(v91, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
					v104 = shl64(v100, (1u64 as u32) % 64);
					v112 = bsl_w(v80, add64(v45, and_r(orr_r(v103, shlv64(v104, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v91), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v55)), splat64(0u64 as u64));
					v115 = v112;
					break 'b6;
				} else {
					v115 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			'b11: {
				v116 = any(&v81);
				if v116 {
					'b14: {
						v121 = cne_r(and_r(ceq_r(v36, splat(3u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v122 = and_r(v81, v121);
						v123 = bic_r(v81, v121);
						v124 = any(&v122);
						if v124 {
							'b15: {
								v130 = add_r(a1, splat(32u32 as u32));
								v133 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v122, v130), 1);
								v134 = add_r(a1, splat(40u32 as u32));
								v137 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v122, v134), 1);
								v138 = bsl_w(v122, v137, splat64(0u64 as u64));
								v141 = sar64(v133, ((16i64 as i64) as u32) % 64);
								v142 = and_r(v133, splat64(65535u64 as u64));
								v143 = mul64(v33, v141);
								v147 = bsl_w(v122, add64(v143, shr64(mul64(v33, v142), (16u64 as u32) % 64)), splat64(0u64 as u64));
								v149 = and_r(eq64(v41, splat64(0u64 as u64)), splat(1));
								v151 = bsl_w(v122, mul64(v33, v41), splat64(0u64 as u64));
								v153 = cne_r(v149, splat((0i64 as i32) as u32));
								v154 = bic_r(v122, v153);
								v155 = any(&v154);
								if v155 {
									v162 = lo::<1, 2>(shr64(v151, (6u64 as u32) % 64));
									v164 = and_r((lo::<1, 2>(v151)), splat(63u32 as u32));
									v166 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v162.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
									v169 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v166), 1);
									v170 = add_r(v166, splat(8u32 as u32));
									v173 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v170), 1);
									v176 = shrv64(v169, and_r(lo::<1, 2>(cat_w(and_r(v164, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
									v177 = shl64(v173, (1u64 as u32) % 64);
									v184 = bsl_w(v154, and_r(orr_r(v176, shlv64(v177, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v164), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v55), splat64(0u64 as u64));
									v187 = v184;
									break 'b15;
								} else {
									v187 = splat64(0u64 as u64);
									break 'b15;
								}
							}
							v191 = bsl_w(v122, add64(add64(add64(v45, v147), v138), v187), splat64(0u64 as u64));
							v158 = v191;
							break 'b14;
						} else {
							v158 = splat64(0u64 as u64);
							break 'b14;
						}
					}
					'b20: {
						v159 = any(&v123);
						if v159 {
							'b23: {
								v196 = cne_r(and_r(ceq_r(v36, splat(2u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
								v197 = and_r(v123, v196);
								v198 = bic_r(v123, v196);
								v199 = any(&v197);
								if v199 {
									'b25: {
										v205 = add_r(a1, splat(12u32 as u32));
										v208 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v205), 1);
										v210 = bsl_w(v197, cat_w(v208, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
										v215 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r((lo::<1, 2>(v210)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
										v219 = cne_r(and_r(ge64(v210, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
										v220 = bic_r(v197, v219);
										v222 = bsl_w(v197, bsl_w(v220, v215, splat64(18446744073709551615u64 as u64)), splat64(0u64 as u64));
										v223 = add_r(a1, splat(16u32 as u32));
										v226 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v223), 1);
										v227 = cat_w(v226, R([vdupq_n_u32(0); 1]));
										v228 = add_r(a1, splat(56u32 as u32));
										v231 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v228), 1);
										v233 = v231;
										v234 = and_r(v228, splat(v71 as u32));
										v237 = bsl_r(v197, add_r(v234, mul_r(v233, splat(8u32 as u32))), splat(0u32 as u32));
										v238 = bsl_w(v197, v227, splat64(0u64 as u64));
										if v199 {
											(v244, v245, v246, v247, v248, v249) = (v197, v238, splat64(0u64 as u64), splat64(0u64 as u64), splat64(0u64 as u64), v19);
											'l24: loop {
												'b35: {
													v251 = bsl_w(v244, sub64(v245, v246), v247);
													v255 = cne_r(and_r(lt64(splat64(1u64 as u64), v251), splat(1)), splat((0i64 as i32) as u32));
													v256 = and_r(v244, v255);
													v257 = bic_r(v244, v255);
													v258 = any(&v256);
													if v258 {
														v265 = add64(v246, shr64(v251, (1u64 as u32) % 64));
														v266 = mul64(v265, v210);
														v268 = lo::<1, 2>(shr64(v266, (6u64 as u32) % 64));
														v270 = and_r((lo::<1, 2>(v266)), splat(63u32 as u32));
														v272 = add_r(v237, R(core::array::from_fn(|r| vshlq_u32(v268.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
														v275 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v256, v272), 1);
														v276 = add_r(v272, splat(8u32 as u32));
														v279 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v256, v276), 1);
														v282 = shrv64(v275, and_r(lo::<1, 2>(cat_w(and_r(v270, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
														v283 = shl64(v279, (1u64 as u32) % 64);
														v293 = cne_r(and_r(ge64(v33, and_r(orr_r(v282, shlv64(v283, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v270), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v222)), splat(1)), splat((0i64 as i32) as u32));
														v294 = bic_r(v256, v293);
														v295 = bsl_w(v294, v246, v265);
														v296 = bsl_w(v294, v265, v245);
														v297 = bsl_w(v256, v295, v246);
														v298 = bsl_w(v256, v296, v245);
														(v301, v302) = (v297, v298);
														break 'b35;
													} else {
														(v301, v302) = (v246, v245);
														break 'b35;
													}
												}
												v303 = bsl_w(v257, v301, v248);
												v304 = orr_r(v249, v257);
												v305 = bic_r(v244, v304);
												v306 = any(&v305);
												if v306 {
													(v244, v245, v246, v247, v248, v249) = (v305, v302, v301, v251, v303, v304);
													continue 'l24;
												} else {
													v260 = v303;
													break 'b25;
												}
											}
										} else {
											v260 = splat64(0u64 as u64);
											break 'b25;
										}
									}
									if v199 {
										v310 = mul64(v260, v41);
										v312 = lo::<1, 2>(shr64(v310, (6u64 as u32) % 64));
										v314 = and_r((lo::<1, 2>(v310)), splat(63u32 as u32));
										v316 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v312.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
										v319 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v316), 1);
										v320 = add_r(v316, splat(8u32 as u32));
										v323 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v320), 1);
										v326 = shrv64(v319, and_r(lo::<1, 2>(cat_w(and_r(v314, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
										v327 = shl64(v323, (1u64 as u32) % 64);
										v335 = bsl_w(v197, add64(v45, and_r(orr_r(v326, shlv64(v327, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v314), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v55)), splat64(0u64 as u64));
										v241 = v335;
										break 'b23;
									} else {
										v241 = splat64(0u64 as u64);
										break 'b23;
									}
								} else {
									v241 = splat64(0u64 as u64);
									break 'b23;
								}
							}
							'b34: {
								v242 = any(&v198);
								if v242 {
									'b36: {
										v341 = cne_r(and_r(ceq_r(v36, splat(5u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
										v342 = and_r(v198, v341);
										v343 = bic_r(v198, v341);
										v344 = any(&v342);
										if v344 {
											v350 = add_r(a1, splat(12u32 as u32));
											v353 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v350), 1);
											v354 = cat_w(v353, R([vdupq_n_u32(0); 1]));
											v358 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v353, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v362 = cne_r(and_r(ge64(v354, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v363 = bic_r(v342, v362);
											v364 = bsl_w(v363, v358, splat64(18446744073709551615u64 as u64));
											v365 = mul64(v33, v354);
											v367 = lo::<1, 2>(shr64(v365, (6u64 as u32) % 64));
											v369 = and_r((lo::<1, 2>(v365)), splat(63u32 as u32));
											v371 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v367.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v374 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v371), 1);
											v375 = add_r(v371, splat(8u32 as u32));
											v378 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v375), 1);
											v381 = shrv64(v374, and_r(lo::<1, 2>(cat_w(and_r(v369, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
											v382 = shl64(v378, (1u64 as u32) % 64);
											v388 = and_r(orr_r(v381, shlv64(v382, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v369), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v364);
											v389 = add_r(a1, splat(56u32 as u32));
											v392 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v389), 1);
											v394 = v392;
											v395 = and_r(v389, splat(v71 as u32));
											v397 = add_r(v395, mul_r(v394, splat(8u32 as u32)));
											v398 = mul64(v388, v41);
											v400 = lo::<1, 2>(shr64(v398, (6u64 as u32) % 64));
											v402 = and_r((lo::<1, 2>(v398)), splat(63u32 as u32));
											v404 = add_r(v397, R(core::array::from_fn(|r| vshlq_u32(v400.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v407 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v404), 1);
											v408 = add_r(v404, splat(8u32 as u32));
											v411 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v408), 1);
											v414 = shrv64(v407, and_r(lo::<1, 2>(cat_w(and_r(v402, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
											v415 = shl64(v411, (1u64 as u32) % 64);
											v423 = bsl_w(v342, add64(v45, and_r(orr_r(v414, shlv64(v415, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v402), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v55)), splat64(0u64 as u64));
											v426 = v423;
											break 'b36;
										} else {
											v426 = splat64(0u64 as u64);
											break 'b36;
										}
									}
									'b41: {
										v427 = any(&v343);
										if v427 {
											v429 = add_r(a1, splat(12u32 as u32));
											v432 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v429), 1);
											v433 = cat_w(v432, R([vdupq_n_u32(0); 1]));
											v437 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v432, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v441 = cne_r(and_r(ge64(v433, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v442 = bic_r(v343, v441);
											v443 = bsl_w(v442, v437, splat64(18446744073709551615u64 as u64));
											v444 = add_r(a1, splat(16u32 as u32));
											v447 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v444), 1);
											v448 = cat_w(v447, R([vdupq_n_u32(0); 1]));
											v449 = add_r(a1, splat(56u32 as u32));
											v452 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v449), 1);
											v454 = v452;
											v455 = and_r(v449, splat(v71 as u32));
											v457 = add_r(v455, mul_r(v454, splat(8u32 as u32)));
											v462 = shl64(add64(shr64(add64(mul64(v448, v41), splat64(63u64 as u64)), (6u64 as u32) % 64), splat64(1u64 as u64)), (6u64 as u32) % 64);
											v463 = shr64(v33, (7u64 as u32) % 64);
											v464 = mul64(v463, v41);
											v466 = lo::<1, 2>(shr64(v464, (6u64 as u32) % 64));
											v468 = and_r((lo::<1, 2>(v464)), splat(63u32 as u32));
											v470 = add_r(v457, R(core::array::from_fn(|r| vshlq_u32(v466.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v473 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v470), 1);
											v474 = add_r(v470, splat(8u32 as u32));
											v477 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v474), 1);
											v480 = shrv64(v473, and_r(lo::<1, 2>(cat_w(and_r(v468, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
											v481 = shl64(v477, (1u64 as u32) % 64);
											v487 = and_r(orr_r(v480, shlv64(v481, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v468), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v55);
											v489 = add64(v462, mul64(v463, v433));
											v491 = lo::<1, 2>(shr64(v489, (6u64 as u32) % 64));
											v493 = and_r((lo::<1, 2>(v489)), splat(63u32 as u32));
											v495 = add_r(v457, R(core::array::from_fn(|r| vshlq_u32(v491.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v498 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v495), 1);
											v499 = add_r(v495, splat(8u32 as u32));
											v502 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v499), 1);
											v505 = shrv64(v498, and_r(lo::<1, 2>(cat_w(and_r(v493, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
											v506 = shl64(v502, (1u64 as u32) % 64);
											v512 = and_r(orr_r(v505, shlv64(v506, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v493), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v443);
											v513 = and_r(v512, splat64(127u64 as u64));
											v514 = shr64(v512, (7u64 as u32) % 64);
											v517 = add64(v514, mul64(and_r(v33, splat64(127u64 as u64)), v513));
											v522 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r((lo::<1, 2>(v513)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v526 = cne_r(and_r(ge64(v513, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v527 = bic_r(v343, v526);
											v528 = bsl_w(v527, v522, splat64(18446744073709551615u64 as u64));
											v530 = lo::<1, 2>(shr64(v517, (6u64 as u32) % 64));
											v532 = and_r((lo::<1, 2>(v517)), splat(63u32 as u32));
											v534 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v530.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v537 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v534), 1);
											v538 = add_r(v534, splat(8u32 as u32));
											v541 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v538), 1);
											v544 = shrv64(v537, and_r(lo::<1, 2>(cat_w(and_r(v532, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
											v545 = shl64(v541, (1u64 as u32) % 64);
											v551 = and_r(orr_r(v544, shlv64(v545, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v532), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v528);
											v554 = bsl_w(v343, add64(add64(v45, v487), v551), v426);
											v557 = v554;
											break 'b41;
										} else {
											v557 = v426;
											break 'b41;
										}
									}
									v558 = bsl_w(v198, v557, v241);
									v347 = v558;
									break 'b34;
								} else {
									v347 = v241;
									break 'b34;
								}
							}
							v348 = bsl_w(v123, v347, v158);
							v202 = v348;
							break 'b20;
						} else {
							v202 = v158;
							break 'b20;
						}
					}
					v203 = bsl_w(v81, v202, v115);
					v127 = v203;
					break 'b11;
				} else {
					v127 = v115;
					break 'b11;
				}
			}
			v128 = bsl_w(v61, v127, v62);
			v85 = v128;
			break 'b5;
		} else {
			v85 = v62;
			break 'b5;
		}
	}
	return v85;
}

