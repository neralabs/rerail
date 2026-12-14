//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `delta_batch_out`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a50cb5cf3b9012d(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<1>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i62e6ec39c651dc13(cx, fp.wrapping_add(1536), v1, v40);
	return;
}

/// `wv_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a51ad1b64346ac4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b5: {
		v0 = k;
		v12 = ceq_r(a1, splat(1u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = ceq_r(a1, splat(2u32 as u32));
				v19 = and_r(v14, v18);
				v20 = any(&v19);
				if v20 {
					v25 = add64(a0, splat64(8u64 as u64));
					v26 = lda_u64(v25, v19);
					v27 = add64(a0, splat64(40u64 as u64));
					v28 = lda_u64(v25, v19);
					v29 = i9e8849058cc88756(cx, fp.wrapping_add(2560), v19, v26, v27, v28, a2);
					v30 = bsl_r(v19, v29, a2);
					v31 = orr_r(v13, v19);
					(v34, v35) = (v31, v30);
					break 'b6;
				} else {
					(v34, v35) = (v13, a2);
					break 'b6;
				}
			}
			v36 = bic_r(v14, v34);
			v38 = ceq_r(a1, splat(3u32 as u32));
			v39 = and_r(v36, v38);
			v40 = bsl_r(v39, splat(0u32 as u32), v35);
			v41 = orr_r(v34, v39);
			v42 = bic_r(v36, v41);
			v43 = bsl_r(v42, splat(4294967295u32 as u32), v40);
			v23 = v43;
			break 'b5;
		} else {
			v23 = a2;
			break 'b5;
		}
	}
	return v23;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a8758219f01828e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<1>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v28: R<2>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v11 = i3ca4b635ed8634c5(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
				v12 = fla((fp as u64).wrapping_add(6400), 80);
				if v9 {
					v18 = (fp as u64).wrapping_add(6400);
					v19 = (fp as u64).wrapping_add(18432);
					i84ce7911960dc407(cx, fp.wrapping_add(9728), v0, a0, v11, v18.wrapping_sub(v19));
					break 'b6;
				} else {
					v23 = (fp as u64).wrapping_add(6400);
					v24 = (fp as u64).wrapping_add(18432);
					ib98c7d81f1ec0611(cx, fp.wrapping_add(9728), v0, v5, v11, v23.wrapping_sub(v24));
					break 'b6;
				}
			}
			v28 = iaeac84f1e04a0895(cx, fp.wrapping_add(9728), v0, v12, a2, a3);
			v16 = v28;
			break 'b5;
		} else {
			v14 = i39a77b21ccc7692f(cx, fp.wrapping_add(0), v0, v5, a1, a2, a3);
			v16 = v14;
			break 'b5;
		}
	}
	return v16;
}

/// `intern_made_hash_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a9a8b2607c71d00(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v8: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v65: u64;
	let mut v67: u64;
	let mut v80: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v152: u32;
	let mut v154: u32;
	let mut v157: u32;
	v8 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7680);
	v50 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v8, v49.wrapping_sub(v50));
	v53 = fla((fp as u64).wrapping_add(7680), 176);
	v54 = (l64(v53)[first(&v8) & 7] as u64);
	core::ptr::copy((v54 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v57 = cne_r(a27, splat(0u32 as u32));
	v58 = and_r(v8, v57);
	v59 = bic_r(v8, v58);
	v60 = any(&v59);
	if v60 {
		'b7: {
			if ((v44 == 0u32)) {
				v65 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
				v67 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v59, v65);
				if ((v67 != 0u64)) {
					(((v67.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v67.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v67.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v60 {
				if ((0u32 < v46)) {
					v80 = 0u32;
					'l13: loop {
						'b18: {
							v86 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v87 = a4.wrapping_add(v86);
							v88 = a5.wrapping_add(v86);
							v93 = (((v87.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v94 = (v93 != 0u32);
							if v94 {
								'b19: {
									v104 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v105 = (v104 != 0u32);
									if v105 {
										v119 = splat(if v105 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v59, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v121 = bsl_r(v59, ceq_r(v119, R([vdupq_n_u32(0); 1])), splat(if v94 { u32::MAX } else { 0 }));
								v108 = v121;
								break 'b18;
							} else {
								v108 = splat(if v94 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v109 = v108;
							v110 = and_r(v59, v109);
							v111 = any(&v110);
							if v111 {
								v126 = v87.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v59, v109);
							if v111 {
								v137 = a1.wrapping_add((((v80.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v140 = v137.wrapping_add(0u64);
								v141 = (((v140 as u64)) as *const u32).read_unaligned();
								v142 = i3da52405010071fc(cx, fp.wrapping_add(28672), v110, v138, v141);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = (((v140 as u64)) as *const u32).read_unaligned();
								v146 = i3da52405010071fc(cx, fp.wrapping_add(28672), v110, v138, v145);
								v148 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v149 = v144.wrapping_sub(v148);
								v152 = v149;
								break 'b25;
							} else {
								v152 = v43;
								break 'b25;
							}
						}
						v154 = (words1(bsl_r(v132, splat(0u32 as u32), splat(v152 as u32)))[first(&v59) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v59, v87, v154);
						if v60 {
							v157 = v80.wrapping_add(1u32);
							if v60 {
								if ((v157 < v46)) {
									v80 = v157;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v59);
		return ;
	} else {
		return ;
	}
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2aa807e9e9caceba(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v26: R<2>;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: u32;
	let mut v28: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v41: R<2>;
	let mut v42: i64;
	let mut v46: R<2>;
	let mut v49: R<2>;
	'b3: {
		v4 = k;
		v11 = if9e48d189e19fa0e(cx, fp.wrapping_add(2560), v4, a0, a2);
		v13 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 0u32)) {
			v16 = iad1601979c523e9f(cx, fp.wrapping_add(2560), v4, v11, a1);
			v26 = v16;
			break 'b3;
		} else {
			'b6: {
				v18 = if9e48d189e19fa0e(cx, fp.wrapping_add(2560), v4, a0, 0u32);
				v19 = iad1601979c523e9f(cx, fp.wrapping_add(2560), v4, v18, a1);
				v21 = i21d173e42572675a(cx, fp.wrapping_add(2560), v4, v11.wrapping_add(8u64), a1);
				v23 = (((v11.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v23 == 0u32)) {
					break 'b6;
				} else {
					if ((v23 >= 63u32)) {
						break 'b6;
					} else {
						v35 = i21d173e42572675a(cx, fp.wrapping_add(2560), v4, v11.wrapping_add(72u64), a1);
						v36 = (v23 as u64);
						v41 = add64(v35, and_r(v19, splat64(((1u64.wrapping_shl(v36 as u32).wrapping_sub(1u64) as i64)) as u64)));
						v42 = (v23 as i64);
						v46 = shl64(add64(v21, sar64(v19, (v42 as u32) % 64)), (v36 as u32) % 64);
						v49 = orr_r(v46, v41);
						v26 = v49;
						break 'b3;
					}
				}
			}
			v28 = add64(v21, v19);
			v26 = v28;
			break 'b3;
		}
	}
	return v26;
}

/// `k0_pass_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ae353e92f00b1d5(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i9ad6a1f46aa60d6e(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `merge_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ae6f60dc9aae613(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i5d80df03e96ed2f5(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_head_groups_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b1d056cdadbd2e6(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i828b36405cb10e6c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_tape_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b37bab424807029(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i877fa3e9911c46d7(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = id3f9e30eb03d39c9(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `layer_kills`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b3ce1fe8039789b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v77: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v81: R<1>;
	let mut v96: R<2>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v84: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v104: R<1>;
	'b5: {
		v3 = k;
		v16 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v21 = ieffb2881003a196f(cx, fp.wrapping_add(6144), v3, a0, a1);
		v23 = ceq_r(v21, splat(4294967295u32 as u32));
		v24 = and_r(v3, v23);
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			v29 = (((v16.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = i25373c793e61d841(cx, fp.wrapping_add(6144), v25, v16);
			v31 = (v29 as u64);
			v32 = ica071c308dd8474e(cx, fp.wrapping_add(7680), v25, v18, 0u32, v21, splat(5u32 as u32), 0u64);
			v36 = add64(splat64(v31 as u64), cat_w((lo::<1, 2>(v32)), R([vdupq_n_u32(0); 1])));
			v37 = ica071c308dd8474e(cx, fp.wrapping_add(7680), v25, v18, 0u32, v21, splat(3u32 as u32), 0u64);
			v41 = add64(v36, cat_w((lo::<1, 2>(v37)), R([vdupq_n_u32(0); 1])));
			v42 = (v30 as u64);
			v43 = lt64(splat64(v42 as u64), v36);
			v46 = orr_r(v43, lt64(splat64(v42 as u64), v41));
			v47 = and_r(v25, v46);
			v48 = orr_r(v24, v47);
			v49 = bic_r(v25, v48);
			v50 = any(&v49);
			if v50 {
				v55 = lo::<1, 2>(v36);
				v56 = lo::<1, 2>(v41);
				(v59, v60, v61) = (v49, v55, v56);
				'l6: loop {
					'b11: {
						v62 = any(&v59);
						if v62 {
							v70 = clt_r(v60, v61);
							v71 = and_r(v59, v70);
							v72 = any(&v71);
							if v72 {
								'b16: {
									v77 = add_r(v60, R([{ let r = 0usize; vshlq_u32(sub_r(v61, v60).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
									if ((v20 != 0u64)) {
										{ let b = bits(&v71); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v20 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										break 'b16;
									} else {
										break 'b16;
									}
								}
								v84 = ica071c308dd8474e(cx, fp.wrapping_add(7680), v71, v16, 0u32, v77, splat(1u32 as u32), 0u64);
								v88 = clt_r((lo::<1, 2>(v84)), a2);
								v89 = and_r(v71, v88);
								v90 = bic_r(v71, v88);
								v92 = bsl_r(v89, add_r(v77, splat(1u32 as u32)), v60);
								v93 = bsl_r(v90, v77, v61);
								v94 = bic_r(v71, v48);
								(v59, v60, v61) = (v94, v92, v93);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b17: {
						v64 = clt_r(v60, v56);
						v65 = v64;
						v66 = and_r(v49, v65);
						v67 = any(&v66);
						if v67 {
							v96 = ica071c308dd8474e(cx, fp.wrapping_add(7680), v66, v16, 0u32, v60, splat(1u32 as u32), 0u64);
							v100 = bsl_r(v66, ceq_r((lo::<1, 2>(v96)), a2), v64);
							v103 = v100;
							break 'b17;
						} else {
							v103 = v64;
							break 'b17;
						}
					}
					v104 = bsl_r(v49, v103, splat(if false { u32::MAX } else { 0 }));
					v53 = v104;
					break 'b5;
				}
			} else {
				v53 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v53 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v53;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b41e3984ba6548a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = iee0c76236fa44502(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ic68fc8fcad2d51ad(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `clif_f16_size`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b6b697210f79797(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	'b3: {
		v2 = k;
		v9 = ibefeb5bb0cc90dd5(cx, fp.wrapping_add(3584), v2, a0, a1, a2, 0u32, a3);
		v12 = ne64(and_r(v9, splat64(1u64 as u64)), splat64(0u64 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lo::<1, 2>(shr64(v9, (1u64 as u32) % 64));
			v19 = clt_r(v17, splat(1u32 as u32));
			v20 = bic_r(v13, v19);
			v22 = bsl_r(v13, bsl_r(v20, v17, splat(1u32 as u32)), splat(1u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(1u32 as u32);
			break 'b3;
		}
	}
	return v25;
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b73013bfe3368e7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: u64;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v11 = 0u32;
	v15 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v16 = (((v15 as u64)) as *const u32).read_unaligned();
	(v18, v19, v20, v21) = (v1, splat(v16 as u32), splat(v11 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = cat_w(v19, R([vdupq_n_u32(0); 1]));
			v24 = (a3.wrapping_sub(1u32) as u64);
			v25 = add64(v22, splat64(v24 as u64));
			v27 = and_r(v25, splat64(((!v24)) as u64));
			v29 = add64(v27, cat_w(a2, R([vdupq_n_u32(0); 1])));
			v31 = lt64(splat64(((4292870144u32 as u64)) as u64), v29);
			v32 = v31;
			v33 = bic_r(v18, v32);
			v34 = any(&v33);
			if v34 {
				v36 = ie356d700214043d6(cx, fp.wrapping_add(3072), v33, a0, a1, v29);
				v38 = bsl_r(v33, ceq_r(v36, R([vdupq_n_u32(0); 1])), v31);
				v41 = v38;
				break 'b4;
			} else {
				v41 = v31;
				break 'b4;
			}
		}
		'b7: {
			v42 = v41;
			v43 = and_r(v18, v42);
			v44 = bsl_r(v43, splat(4294967295u32 as u32), v20);
			v45 = orr_r(v21, v43);
			v46 = bic_r(v18, v45);
			v47 = any(&v46);
			if v47 {
				v49 = lo::<1, 2>(v27);
				v51 = { let mut b = bits(&v46); let mut o = [0; 8]; if b != 0 { let a = [(v15 as u64); 8]; let xs = words1(v19); let ys = words1((lo::<1, 2>(v29))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v53 = ceq_r(v51, v19);
				v54 = and_r(v46, v53);
				v55 = bsl_r(v54, v49, v44);
				v56 = orr_r(v45, v54);
				v57 = bic_r(v46, v56);
				v58 = bsl_r(v57, v51, v19);
				(v61, v62, v63) = (v56, v58, v55);
				break 'b7;
			} else {
				(v61, v62, v63) = (v45, v19, v44);
				break 'b7;
			}
		}
		v64 = bic_r(v18, v61);
		v65 = any(&v64);
		if v65 {
			(v18, v19, v20, v21) = (v64, v62, v63, v61);
			continue 'l1;
		} else {
			return v63;
		}
	}
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b8d60e01dd3b74a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v6: R<1>;
	let mut v13: R<1>;
	let mut v22: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v54: u32;
	let mut v58: u64;
	let mut v63: R<1>;
	let mut v64: u64;
	let mut v65: R<1>;
	let mut v66: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v68: bool;
	let mut v77: u32;
	let mut v86: u32;
	let mut v89: u64;
	let mut v91: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v101: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v109: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u32;
	let mut v126: u32;
	let mut v123: u64;
	let mut v129: u64;
	let mut v134: u64;
	let mut v141: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v143: u64;
	let mut v144: u32;
	let mut v147: u64;
	let mut v150: u64;
	let mut v159: u32;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v154: u32;
	let mut v160: R<1>;
	let mut v161: u32;
	let mut v166: u32;
	let mut v170: u32;
	let mut v174: u64;
	let mut v156: u64;
	let mut v227: u64;
	let mut v184: u64;
	let mut v229: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v236: u64;
	let mut v186: u64;
	let mut v187: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v198: u64;
	let mut v199: u32;
	let mut v241: u64;
	let mut v209: u64;
	let mut v207: u64;
	let mut v243: u64;
	let mut v210: u64;
	let mut v213: u32;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v246: u64;
	let mut v253: u64;
	let mut v251: u64;
	let mut v217: u32;
	let mut v255: u64;
	'b5: {
		v6 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v22 = 0u64;
		v30 = 4u32.wrapping_mul(a3);
		v36 = (((a1.wrapping_add((((44u32.wrapping_add(v30).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v42 = (((a1.wrapping_add((((60u32.wrapping_add(v30).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v43 = a4.wrapping_shr(10u32 as u32);
		v44 = v43.wrapping_mul(4u32);
		v45 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(10240), v6, a0, v42, v44, 4u32);
		v46 = (v45 as u32);
		v48 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(10240), v6, a0, v42, v44.wrapping_add(4u32), 4u32);
		v49 = (v48 as u32);
		v54 = (((a1.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v54 != 0u32)) {
			v58 = ((v36 as u64)).wrapping_add(8u64);
			if ((v58 > ((v54 as u64)))) {
				(v63, v64, v65, v66, v67) = (v13, 0u64, v6, v46, v49);
				break 'b5;
			} else {
				'b10: {
					v72 = v54.wrapping_sub(v36).wrapping_sub(8u32);
					if ((v49 < v72)) {
						v77 = v49;
						break 'b10;
					} else {
						v77 = v72;
						break 'b10;
					}
				}
				if ((v46 < v77)) {
					(v63, v64, v65, v66, v67) = (v6, v22, v13, v46, v77);
					break 'b5;
				} else {
					(v63, v64, v65, v66, v67) = (v6, v22, v13, v77, v77);
					break 'b5;
				}
			}
		} else {
			(v63, v64, v65, v66, v67) = (v6, v22, v13, v46, v49);
			break 'b5;
		}
	}
	'b13: {
		v68 = any(&v63);
		if v68 {
			'b18: {
				v86 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v89 = (((v86 as u64)).wrapping_add(255u64)).wrapping_shr(8u64 as u32);
				v91 = ((v43 as u64)).wrapping_mul(4u64);
				if ((v89 > v91)) {
					'b19: {
						v97 = v89.wrapping_sub(v91);
						if ((4u64 < v97)) {
							v106 = 4u64;
							break 'b19;
						} else {
							v106 = v97;
							break 'b19;
						}
					}
					v107 = (v106 as u32);
					v101 = v107;
					break 'b18;
				} else {
					v101 = 0u32;
					break 'b18;
				}
			}
			if ((v101 == 0u32)) {
				v109 = if any(&v63) { 0u64 } else { v64 };
				v95 = v109;
				break 'b13;
			} else {
				if v68 {
					'b26: {
						v112 = (v66 as u64);
						v113 = (v67 as u64);
						v115 = (a4.wrapping_shr(8u32 as u32) & 3u32);
						if ((v115 == 0u32)) {
							v126 = 0u32;
							break 'b26;
						} else {
							'b31: {
								v123 = v112.wrapping_add(2u64.wrapping_mul(((v115.wrapping_sub(1u32) as u64))));
								if ((v123 < v113)) {
									v134 = v123;
									break 'b31;
								} else {
									v134 = v113;
									break 'b31;
								}
							}
							v136 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(10240), v63, a0, v36, ((v134 as u32)), 2u32);
							v137 = (v136 as u32);
							v126 = v137;
							break 'b26;
						}
					}
					'b32: {
						v129 = v112.wrapping_add(2u64.wrapping_mul(((v115 as u64))));
						if ((v129 < v113)) {
							v141 = v129;
							break 'b32;
						} else {
							v141 = v113;
							break 'b32;
						}
					}
					'b37: {
						v143 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(10240), v63, a0, v36, ((v141 as u32)), 2u32);
						v144 = (v143 as u32);
						v147 = v112.wrapping_add(2u64.wrapping_mul(((v101 as u64))));
						v150 = ((((a4 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
						if v68 {
							if ((v126 < v144)) {
								(v152, v153, v154) = (v63, v126, v126);
								'l38: loop {
									'b44: {
										v156 = v147.wrapping_add(((v153 as u64)));
										if ((v156 < v113)) {
											v184 = v156;
											break 'b44;
										} else {
											v184 = v113;
											break 'b44;
										}
									}
									'b50: {
										v186 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(10240), v152, a0, v36, ((v184 as u32)), 8u32);
										v187 = (v186 | 9259542123273814144u64);
										v190 = v187.wrapping_sub(((v150 & ((!9259542123273814144u64)))));
										v192 = (((!v186)) & v150);
										v194 = (!((v186 ^ v150)));
										v198 = (9259542123273814144u64 & ((v192 | ((v194 & ((!v190)))))));
										v199 = v144.wrapping_sub(v153);
										if ((v199 >= 8u32)) {
											v209 = v198;
											break 'b50;
										} else {
											v207 = (v198 & 1u64.wrapping_shl(((8u32.wrapping_mul(v199) as u64)) as u32).wrapping_sub(1u64));
											v209 = v207;
											break 'b50;
										}
									}
									v210 = (v209.count_ones() as u64);
									v213 = if any(&v152) { v154.wrapping_add(((v210 as u32))) } else { v154 };
									v214 = bic_r(v152, v65);
									v215 = any(&v214);
									if v215 {
										v217 = v153.wrapping_add(8u32);
										if v215 {
											if ((v217 < v144)) {
												(v152, v153, v154) = (v214, v217, v213);
												continue 'l38;
											} else {
												v159 = v213;
												break 'b37;
											}
										} else {
											v159 = v213;
											break 'b37;
										}
									} else {
										v159 = v213;
										break 'b37;
									}
								}
							} else {
								v159 = v126;
								break 'b37;
							}
						} else {
							v159 = v126;
							break 'b37;
						}
					}
					'b43: {
						v160 = bic_r(v63, v65);
						v161 = if any(&v160) { v159 } else { v126 };
						v166 = (((base_on(&v160, (a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
						v170 = (v166.wrapping_shr(((v30.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
						v174 = v112.wrapping_add(2u64.wrapping_mul(((v101.wrapping_sub(1u32) as u64))));
						if ((v174 < v113)) {
							v227 = v174;
							break 'b43;
						} else {
							v227 = v113;
							break 'b43;
						}
					}
					'b49: {
						v229 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(10240), v160, a0, v36, ((v227 as u32)), 2u32);
						v232 = v147.wrapping_add(((((v229 as u32)) as u64)));
						v233 = (v161 as u64);
						v236 = v232.wrapping_add(v233.wrapping_mul(((v170 as u64))));
						if ((v236 < v113)) {
							v241 = v236;
							break 'b49;
						} else {
							v241 = v113;
							break 'b49;
						}
					}
					'b55: {
						v243 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(10240), v160, a0, v36, ((v241 as u32)), 8u32);
						if ((v170 >= 8u32)) {
							v246 = (!0u64);
							v253 = v246;
							break 'b55;
						} else {
							v251 = 1u64.wrapping_shl(((v170.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
							v253 = v251;
							break 'b55;
						}
					}
					v255 = if any(&v160) { ((v243 & v253)) } else { v64 };
					v95 = v255;
					break 'b13;
				} else {
					v95 = v64;
					break 'b13;
				}
			}
		} else {
			v95 = v64;
			break 'b13;
		}
	}
	return v95;
}

/// `drop_parts_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bc069ec240f4d9c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i9ed987b40c6e9962(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_present`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bce1d126e478fe1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: bool;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: R<1>;
	let mut v72: bool;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: u32;
	let mut v85: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v105: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v113: u32;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v163: bool;
	let mut v166: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v167: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v180: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	'b3: {
		v3 = k;
		v30 = (((a2.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a2.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a2.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a2.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a2 as u64)) as *const u64).read_unaligned();
		v41 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v45 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32))));
		v48 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v45), 1);
		v49 = sub_r(v48, splat(1u32 as u32));
		v50 = i51703446e5a1ccb5(cx, fp.wrapping_add(14848), v3, a0, a1, a3, a5, a6, v49);
		v51 = (v30 == 4u32);
		if v51 {
			v53 = (v32 == 1u32);
			v56 = v53;
			break 'b3;
		} else {
			v56 = v51;
			break 'b3;
		}
	}
	'b6: {
		if v56 {
			v59 = lt64s(splat64(((v34 as i64)) as u64), v50);
			v62 = v59;
			break 'b6;
		} else {
			v62 = splat(if v56 { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	'b11: {
		v63 = v62;
		v64 = and_r(v3, v63);
		v65 = bic_r(v3, v64);
		v66 = any(&v65);
		if v66 {
			'b12: {
				if v51 {
					v72 = (v32 == 1u32);
					v75 = v72;
					break 'b12;
				} else {
					v75 = v51;
					break 'b12;
				}
			}
			'b15: {
				if v75 {
					v78 = eq64(v50, splat64(((v34 as i64)) as u64));
					v81 = v78;
					break 'b15;
				} else {
					v81 = splat(if v75 { u32::MAX } else { 0 });
					break 'b15;
				}
			}
			(v83, v84) = (v65, 0u32);
			'l16: loop {
				'b21: {
					v85 = any(&v83);
					if v85 {
						v98 = clt_r(splat(v84 as u32), v49);
						v99 = and_r(v83, v98);
						v100 = any(&v99);
						if v100 {
							v103 = fla((fp as u64).wrapping_add(9728), 128);
							v105 = ((v84 as u64)).wrapping_mul(8u64);
							v106 = add64(v103, splat64(v105 as u64));
							v107 = i0fb63423ff161ce3(cx, fp.wrapping_add(14848), v99, a0, a1, a3, a5, a6, v84);
							stj_u64(v99, v107, |j| (((fp as u64).wrapping_add(9728).wrapping_add((v105 as u64))).wrapping_add(j as u64 * 128)) as *mut u8);
							v109 = bic_r(v99, v64);
							v110 = any(&v109);
							if v110 {
								v113 = v84.wrapping_add(1u32);
								(v83, v84) = (v109, v113);
								continue 'l16;
							} else {
								break 'b21;
							}
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				}
				v87 = fla((fp as u64).wrapping_add(9728), 128);
				v88 = ib8f5301a29079498(cx, fp.wrapping_add(14848), v65, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a4, v87, v49);
				v90 = ceq_r(v88, splat(0u32 as u32));
				v91 = and_r(v65, v90);
				v92 = bsl_r(v91, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v93 = orr_r(v64, v91);
				v94 = bic_r(v65, v93);
				v95 = any(&v94);
				if v95 {
					v118 = cne_r(and_r(v88, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v119 = and_r(v94, v118);
					v121 = bsl_r(v119, ceq_r(v81, R([vdupq_n_u32(0); 1])), v92);
					v122 = orr_r(v93, v119);
					v123 = bic_r(v94, v122);
					v124 = any(&v123);
					if v124 {
						'b30: {
							v128 = sub_r(and_r(v88, splat(268435455u32 as u32)), splat(1u32 as u32));
							v129 = a7;
							v130 = and_r(v123, v129);
							v131 = any(&v130);
							if v131 {
								v135 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4));
								v138 = ldg_u32_o((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v130, v135), 1);
								v140 = bsl_r(v130, cge_r(v128, v138), a7);
								v143 = v140;
								break 'b30;
							} else {
								v143 = a7;
								break 'b30;
							}
						}
						'b33: {
							v144 = v143;
							v145 = and_r(v123, v144);
							v146 = any(&v145);
							if v146 {
								v150 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32));
								v153 = ldg_u32_o((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v145, v150), 1);
								v155 = bsl_r(v145, clt_r(v128, v153), v143);
								v158 = v155;
								break 'b33;
							} else {
								v158 = v143;
								break 'b33;
							}
						}
						'b38: {
							v159 = v158;
							v160 = and_r(v123, v159);
							v161 = any(&v160);
							if v161 {
								'b39: {
									v163 = (v30 == 2u32);
									if v163 {
										v170 = bsl_r(v160, splat(if ((v32 == 1u32)) { u32::MAX } else { 0 }), splat(if v163 { u32::MAX } else { 0 }));
										v173 = v170;
										break 'b39;
									} else {
										v173 = splat(if v163 { u32::MAX } else { 0 });
										break 'b39;
									}
								}
								'b42: {
									v175 = and_r(v173, splat(if ((v38 != 0u32)) { u32::MAX } else { 0 }));
									v176 = v175;
									v177 = bic_r(v160, v176);
									v178 = any(&v177);
									if v178 {
										v180 = add_r(splat(v41 as u32), a4);
										v184 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v39 as u64))) as *const u32, v180.0[r], v177.0[r]) }]);
										v185 = i6c2029adf23c09f0(cx, fp.wrapping_add(23040), v177, a0, v184);
										v187 = lda_u64_o(add64(v185, splat64(600u64 as u64)), v177);
										v193 = lda_u32_o(add64(v185, add64(v187, mul64(splat64(4u64 as u64), cat_w(v128, R([vdupq_n_u32(0); 1]))))), v177);
										v195 = bsl_r(v177, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v193.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v175);
										v198 = v195;
										break 'b42;
									} else {
										v198 = v175;
										break 'b42;
									}
								}
								v199 = bsl_r(v160, v198, v158);
								v166 = v199;
								break 'b38;
							} else {
								v166 = v158;
								break 'b38;
							}
						}
						v167 = bsl_r(v123, v166, v121);
						v70 = v167;
						break 'b11;
					} else {
						v70 = v121;
						break 'b11;
					}
				} else {
					v70 = v92;
					break 'b11;
				}
			}
		} else {
			v70 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v70;
}

/// `wave_head_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2be26e4d4ba8b848(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v12: R<1>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v100: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v105: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u32;
	let mut v132: R<1>;
	let mut v133: u64;
	let mut v134: u32;
	let mut v138: R<1>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v169: u64;
	let mut v170: u32;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<1>;
	let mut v190: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v200: R<1>;
	let mut v205: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v214: R<1>;
	v12 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(43008);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(26112), v12, v64.wrapping_sub(v65));
	v68 = fla((fp as u64).wrapping_add(7936), 176);
	v69 = (l64(v68)[first(&v12) & 7] as u64);
	core::ptr::copy((v69 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v71 = i1589d6829c219f01(cx, fp.wrapping_add(26112), v12, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v75 = i31c96e1c255d59d3(cx, fp.wrapping_add(26112), v12, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v62) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v91 = v90.wrapping_add(360u64);
			v92 = (((v91 as u64)) as *const u32).read_unaligned();
			v93 = (v92 != 0u32);
			if v93 {
				v100 = v93;
				break 'b5;
			} else {
				v97 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v98 = (v97 != 0u32);
				v100 = v98;
				break 'b5;
			}
		}
		if v100 {
			return ;
		} else {
			v105 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v110 = (((v89.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v112 = cge_r(v105, splat(v110 as u32));
			v113 = and_r(v12, v112);
			v114 = bic_r(v12, v113);
			v115 = any(&v114);
			if v115 {
				'b12: {
					v118 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v119 = i3da52405010071fc(cx, fp.wrapping_add(26112), v114, v64, v118);
					v121 = (((v79.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v122 = i3da52405010071fc(cx, fp.wrapping_add(26112), v114, v64, v121);
					v124 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v125 = i3da52405010071fc(cx, fp.wrapping_add(26112), v114, v64, v124);
					v127 = (((v79.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v128 = i3da52405010071fc(cx, fp.wrapping_add(26112), v114, v64, v127);
					v130 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v131 = (((v82 as u64)) as *const u32).read_unaligned();
					v132 = i56c308da97715012(cx, fp.wrapping_add(26112), v114, v125, v128, v119, v105, v131, v130);
					v133 = v119.wrapping_add(324u64);
					v134 = (((v133 as u64)) as *const u32).read_unaligned();
					v138 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v134 as u32), v105), splat(3u32 as u32))));
					v140 = add64(splat64(v119 as u64), cat_w(v138, R([vdupq_n_u32(0); 1])));
					v141 = cne_r(v132, splat(4294967295u32 as u32));
					v143 = and_r(v141, cne_r(v132, splat(4294967294u32 as u32)));
					v145 = and_r(v143, cne_r(v132, splat(4294967293u32 as u32)));
					v148 = and_r(v145, cne_r(v132, splat(4294967292u32 as u32)));
					v149 = bic_r(v114, v148);
					stg_u32_o((0u64.wrapping_add((v119 as u64))) as *mut u8, v138, 1, v114, bsl_r(v149, splat(0u32 as u32), splat(1610612737u32 as u32)));
					v153 = ceq_r(v132, splat(4294967294u32 as u32));
					v154 = and_r(v114, v153);
					v155 = bic_r(v114, v153);
					v156 = any(&v154);
					if v156 {
						v160 = (((v79.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v161 = i3da52405010071fc(cx, fp.wrapping_add(26112), v154, v64, v160);
						v163 = (((v79.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v164 = i3da52405010071fc(cx, fp.wrapping_add(26112), v154, v64, v163);
						v165 = (fp as u64).wrapping_add(21504);
						v166 = (fp as u64).wrapping_add(29696);
						i457f0031d8d30ec0(cx, fp.wrapping_add(26112), v154, v79, v122, v161, 5u32, v130, 2u32, v164, v165.wrapping_sub(v166));
						v169 = v122.wrapping_add(480u64);
						v170 = (((v133 as u64)) as *const u32).read_unaligned();
						v174 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v170 as u32), v105), splat(1u32 as u32))));
						v177 = ldg_u32_o((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v154, v174), 1);
						v180 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v177), splat(2u32 as u32)));
						v182 = add64(splat64(v169 as u64), cat_w(v180, R([vdupq_n_u32(0); 1])));
						v183 = fla((fp as u64).wrapping_add(21504), 56);
						v184 = i96e2f4dd7a919949(cx, fp.wrapping_add(26112), v154, splat64(v64 as u64), splat64(v125 as u64), splat64(v128 as u64), v183, splat64(v119 as u64), v105);
						{ let mut b = bits(&v154); if b != 0 { let _ix = words1(v180); let _ab: u64 = 0u64.wrapping_add((v169 as u64)); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v184))));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v190 = any(&v155);
				if v190 {
					'b17: {
						v193 = ceq_r(v132, splat(4294967293u32 as u32));
						v194 = and_r(v155, v193);
						v195 = bic_r(v155, v193);
						v196 = any(&v194);
						if v196 {
							{ let mut b = bits(&v194); if b != 0 { let a = [(v122.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(1u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
							(((v91 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 1u32)));
							break 'b17;
						} else {
							break 'b17;
						}
					}
					v205 = any(&v195);
					if v205 {
						v208 = ceq_r(v132, splat(4294967292u32 as u32));
						v209 = and_r(v195, v208);
						v210 = any(&v209);
						if v210 {
							{ let mut b = bits(&v209); if b != 0 { let a = [(v122.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
							(((v91 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 4u32)));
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
}

/// `k0_is_statement`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2be9dd32111755cd(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v6 = cne_r(a1, splat(0u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = add64(a0, splat64(8u64 as u64));
			v12 = lda_u64(v11, v8);
			v13 = add64(a0, splat64(40u64 as u64));
			v14 = lda_u64(v11, v8);
			v15 = if629b8601696ff68(cx, fp.wrapping_add(1024), v8, v12, v13, v14, a1);
			v17 = bsl_r(v8, ceq_r(v15, splat(0u32 as u32)), v6);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v6;
			break 'b3;
		}
	}
	'b6: {
		v21 = v20;
		v22 = and_r(v0, v21);
		v23 = any(&v22);
		if v23 {
			v25 = ic040827c30589f7b(cx, fp.wrapping_add(1024), v22, a0, a1);
			v26 = bsl_r(v22, v25, v20);
			v29 = v26;
			break 'b6;
		} else {
			v29 = v20;
			break 'b6;
		}
	}
	return v29;
}

/// `ch_rank_of`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bf7821b6ab7dc9e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>, a4: R<2>, a5: R<1>, a6: R<1>, a7: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v95: R<1>;
	let mut v101: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: u32;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v176: R<2>;
	let mut v179: R<1>;
	let mut v180: u32;
	let mut v181: R<1>;
	let mut v148: R<1>;
	let mut v182: bool;
	let mut v194: bool;
	let mut v184: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v210: u64;
	let mut v211: u32;
	let mut v213: bool;
	let mut v246: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v216: u32;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v277: R<1>;
	let mut v278: u32;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v281: bool;
	let mut v229: u32;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v294: u32;
	let mut v295: R<1>;
	let mut v298: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v308: u32;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v334: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v325: R<1>;
	let mut v342: R<2>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v349: R<2>;
	let mut v351: R<1>;
	let mut v354: R<1>;
	let mut v373: R<2>;
	let mut v376: R<2>;
	let mut v379: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v385: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v365: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v387: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v395: R<2>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v370: R<1>;
	let mut v402: R<2>;
	let mut v404: R<1>;
	let mut v407: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: bool;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v550: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v560: R<1>;
	let mut v562: R<1>;
	let mut v565: R<1>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<1>;
	let mut v425: R<1>;
	let mut v426: u32;
	let mut v427: R<1>;
	let mut v421: R<1>;
	let mut v428: bool;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v537: R<1>;
	let mut v436: R<2>;
	let mut v437: R<1>;
	let mut v440: R<1>;
	let mut v441: u32;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v445: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: bool;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v463: u32;
	let mut v464: R<1>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v482: u32;
	let mut v485: R<1>;
	let mut v488: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v494: bool;
	let mut v478: u32;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<2>;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v509: R<1>;
	let mut v512: R<2>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v510: bool;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v534: u32;
	let mut v522: R<2>;
	let mut v523: R<1>;
	let mut v525: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	'b3: {
		v6 = k;
		v33 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v34 = add_r(a2, splat(0u32 as u32));
		v37 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v6, v34), 1);
		v39 = sx64(v37);
		v40 = add_r(a2, splat(4u32 as u32));
		v43 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v6, v40), 1);
		v44 = cne_r(v43, splat(1u32 as u32));
		v45 = v44;
		v46 = bic_r(v6, v45);
		v47 = any(&v46);
		if v47 {
			v49 = R([{ let r = 0usize; vpopcntq_u32(a6.0[r]) }]);
			v51 = bsl_r(v46, cne_r(v49, splat(1u32 as u32)), v44);
			v54 = v51;
			break 'b3;
		} else {
			v54 = v44;
			break 'b3;
		}
	}
	'b7: {
		v58 = orr_r(v54, cne_r(a7, sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(a5.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32))));
		v62 = orr_r(v58, cge_r(add_r(a5, splat(1u32 as u32)), splat(16u32 as u32)));
		v63 = and_r(v6, v62);
		v64 = bic_r(v6, v63);
		v65 = any(&v64);
		if v65 {
			v68 = ceq_r(a6, splat(0u32 as u32));
			v69 = bic_r(v64, v68);
			v72 = R([{ let r = 0usize; vclzq_u32(and_r(a6, sub_r(splat(0u32 as u32), a6)).0[r]) }]);
			v74 = bsl_r(v69, sub_r(splat(31u32 as u32), v72), splat(32u32 as u32));
			v75 = add_r(a2, splat(56u32 as u32));
			v77 = add_r(v75, mul_r(splat(8u32 as u32), v74));
			v80 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v64, v77), 1);
			v81 = fla((fp as u64).wrapping_add(9984), 384);
			v82 = fla((fp as u64).wrapping_add(96512), 384);
			v83 = (fp as u64).wrapping_add(96512);
			v84 = (fp as u64).wrapping_add(153088);
			v85 = v83.wrapping_sub(v84);
			i5141742507aeb56d(cx, fp.wrapping_add(121344), v64, a0, v33, 0u32, a3, 1u32, a4, v85);
			v87 = fla((fp as u64).wrapping_add(109056), 384);
			cpyb((fp as u64).wrapping_add(109056), (fp as u64).wrapping_add(96512), &v64, 384);
			v89 = fla((fp as u64).wrapping_add(22272), 4);
			cpyb((fp as u64).wrapping_add(9984), (fp as u64).wrapping_add(96512), &v64, 384);
			v92 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(89088), v64, v81);
			(v97, v98, v99, v100) = (v64, v92, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v101 = any(&v97);
					if v101 {
						v113 = cne_r(v98, splat(4294967295u32 as u32));
						v114 = and_r(v97, v113);
						v115 = any(&v114);
						if v115 {
							'b17: {
								v118 = i39a77b21ccc7692f(cx, fp.wrapping_add(96768), v114, a0, splat(v33 as u32), v98, splat(2u32 as u32));
								v119 = eq64(v118, v39);
								v120 = v119;
								v121 = and_r(v114, v120);
								v122 = any(&v121);
								if v122 {
									v125 = i39a77b21ccc7692f(cx, fp.wrapping_add(96768), v121, a0, splat(v33 as u32), v98, splat(3u32 as u32));
									v127 = bsl_r(v121, ge64s(v125, splat64((0i64 as i64) as u64)), v119);
									v130 = v127;
									break 'b17;
								} else {
									v130 = v119;
									break 'b17;
								}
							}
							'b23: {
								v131 = v130;
								v132 = and_r(v114, v131);
								v133 = any(&v132);
								if v133 {
									v135 = i648756be79e5ca03(cx, fp.wrapping_add(89088), v132, a0, a1, a3, a4, v98, v80);
									v136 = bsl_r(v132, v135, v130);
									v139 = v136;
									break 'b23;
								} else {
									v139 = v130;
									break 'b23;
								}
							}
							v140 = v139;
							v141 = and_r(v114, v140);
							v143 = bsl_r(v141, add_r(v99, splat(1u32 as u32)), v99);
							v144 = bsl_r(v141, v98, v100);
							v145 = bic_r(v114, v63);
							v146 = any(&v145);
							if v146 {
								v148 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(89088), v145, v81);
								(v97, v98, v99, v100) = (v145, v148, v143, v144);
								continue 'l6;
							} else {
								(v103, v104) = (v143, v144);
								break 'b12;
							}
						} else {
							(v103, v104) = (v99, v100);
							break 'b12;
						}
					} else {
						(v103, v104) = (v99, v100);
						break 'b12;
					}
				}
				v106 = cne_r(v103, splat(1u32 as u32));
				v107 = and_r(v64, v106);
				v108 = orr_r(v63, v107);
				v109 = bic_r(v64, v108);
				v110 = any(&v109);
				if v110 {
					'b22: {
						v151 = i39a77b21ccc7692f(cx, fp.wrapping_add(96768), v109, a0, splat(v33 as u32), v104, splat(3u32 as u32));
						v152 = ia3704515e25cf298(cx, fp.wrapping_add(89088), v109, a0, v33, v104, 4u32);
						v154 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
						v156 = ne64(v152, splat64(((v154 as i64)) as u64));
						v157 = v156;
						v158 = bic_r(v109, v157);
						v159 = any(&v158);
						if v159 {
							v162 = i3e03084596fe6114(cx, fp.wrapping_add(89088), v158, a0, a3, a4, v39, v151);
							v164 = bsl_r(v158, cne_r(v162, splat(2u32 as u32)), v156);
							v167 = v164;
							break 'b22;
						} else {
							v167 = v156;
							break 'b22;
						}
					}
					v170 = orr_r(v167, ge64s(v151, splat64((64i64 as i64) as u64)));
					v171 = and_r(v109, v170);
					v172 = orr_r(v108, v171);
					v173 = bic_r(v109, v172);
					v174 = any(&v173);
					if v174 {
						v176 = ia3704515e25cf298(cx, fp.wrapping_add(89088), v173, a0, v33, v104, 5u32);
						(v179, v180, v181) = (v173, 0u32, splat(4294967295u32 as u32));
						'l28: loop {
							'b33: {
								v182 = any(&v179);
								if v182 {
									'b34: {
										v194 = (v180 < 6u32);
										if v194 {
											v198 = bsl_r(v179, ceq_r(v181, splat(4294967295u32 as u32)), splat(if v194 { u32::MAX } else { 0 }));
											v201 = v198;
											break 'b34;
										} else {
											v201 = splat(if v194 { u32::MAX } else { 0 });
											break 'b34;
										}
									}
									v202 = v201;
									v203 = and_r(v179, v202);
									v204 = any(&v203);
									if v204 {
										'b45: {
											v210 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v180))) as u64)));
											v211 = (((v210 as u64)) as *const u32).read_unaligned();
											v213 = (((v211 as i64)) != (0i64 as i64));
											if v213 {
												v216 = (((v210 as u64)) as *const u32).read_unaligned();
												v219 = bsl_r(v203, eq64(splat64(((v216 as i64)) as u64), v176), splat(if v213 { u32::MAX } else { 0 }));
												v222 = v219;
												break 'b45;
											} else {
												v222 = splat(if v213 { u32::MAX } else { 0 });
												break 'b45;
											}
										}
										v223 = v222;
										v224 = and_r(v203, v223);
										v225 = bsl_r(v224, splat(v180 as u32), v181);
										v226 = bic_r(v203, v172);
										v227 = any(&v226);
										if v227 {
											v229 = v180.wrapping_add(1u32);
											(v179, v180, v181) = (v226, v229, v225);
											continue 'l28;
										} else {
											v184 = v225;
											break 'b33;
										}
									} else {
										v184 = v181;
										break 'b33;
									}
								} else {
									v184 = v181;
									break 'b33;
								}
							}
							v185 = clt_r(v184, splat(2u32 as u32));
							v188 = orr_r(v185, cgt_r(v184, splat(5u32 as u32)));
							v189 = and_r(v173, v188);
							v190 = orr_r(v172, v189);
							v191 = bic_r(v173, v190);
							v192 = any(&v191);
							if v192 {
								v232 = fla((fp as u64).wrapping_add(35072), 8);
								v233 = i771149c48bbe91de(cx, fp.wrapping_add(89088), v191, splat64(a0 as u64), splat64(a1 as u64), a3, a4, v104, splat(0u32 as u32), v232);
								v234 = fla((fp as u64).wrapping_add(35328), 8);
								v235 = i771149c48bbe91de(cx, fp.wrapping_add(89088), v191, splat64(a0 as u64), splat64(a1 as u64), a3, a4, v104, splat(1u32 as u32), v234);
								v236 = cne_r(v233, splat(1u32 as u32));
								v239 = orr_r(v236, cne_r(v235, splat(1u32 as u32)));
								v240 = and_r(v191, v239);
								v241 = orr_r(v190, v240);
								v242 = bic_r(v191, v241);
								v243 = any(&v242);
								if v243 {
									v246 = ld64n((fp as u64).wrapping_add(35328) as u64);
									v247 = eq64(v246, v80);
									v248 = v247;
									v249 = and_r(v242, v248);
									v250 = ld64n((fp as u64).wrapping_add(35072) as u64);
									v253 = and_r(v247, ne64(v250, v80));
									v254 = and_r(v242, v253);
									v255 = bic_r(v242, v253);
									v256 = ld64n((fp as u64).wrapping_add(35072) as u64);
									v257 = ld64n((fp as u64).wrapping_add(35072) as u64);
									v258 = eq64(v257, v80);
									v259 = v258;
									v260 = and_r(v255, v259);
									v261 = ld64n((fp as u64).wrapping_add(35328) as u64);
									v264 = and_r(v258, ne64(v261, v80));
									v265 = and_r(v255, v264);
									v266 = bic_r(v255, v264);
									v267 = bsl_r(v265, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									v268 = ld64n((fp as u64).wrapping_add(35328) as u64);
									v269 = bsl_w(v265, v268, v256);
									v270 = orr_r(v241, v266);
									v271 = bic_r(v242, v270);
									v272 = any(&v271);
									if v272 {
										(v277, v278, v279, v280) = (v271, 0u32, splat(0u32 as u32), v270);
										'l46: loop {
											'b53: {
												v281 = any(&v277);
												if v281 {
													v289 = clt_r(splat(v278 as u32), a5);
													v290 = and_r(v277, v289);
													v291 = any(&v290);
													if v291 {
														v294 = 8u32.wrapping_mul(v278);
														v295 = add_r(v75, splat(v294 as u32));
														v298 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v290, v295), 1);
														v300 = eq64(v298, v269);
														v301 = and_r(v290, v300);
														v302 = bsl_r(v301, splat(0u32 as u32), v279);
														v303 = orr_r(v280, v301);
														v304 = bic_r(v290, v303);
														v305 = any(&v304);
														if v305 {
															v308 = v278.wrapping_add(1u32);
															(v277, v278, v279, v280) = (v304, v308, v302, v303);
															continue 'l46;
														} else {
															(v283, v284) = (v303, v302);
															break 'b53;
														}
													} else {
														(v283, v284) = (v280, v279);
														break 'b53;
													}
												} else {
													(v283, v284) = (v280, v279);
													break 'b53;
												}
											}
											v285 = bic_r(v271, v283);
											v286 = any(&v285);
											if v286 {
												v311 = fla((fp as u64).wrapping_add(37120), 384);
												i5141742507aeb56d(cx, fp.wrapping_add(121344), v285, a0, v33, 0u32, a3, 1u32, a4, v85);
												cpyb((fp as u64).wrapping_add(109056), (fp as u64).wrapping_add(96512), &v285, 384);
												v314 = fla((fp as u64).wrapping_add(49408), 4);
												cpyb((fp as u64).wrapping_add(37120), (fp as u64).wrapping_add(96512), &v285, 384);
												v317 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(89088), v285, v311);
												(v320, v321, v322) = (v285, v317, splat(if false { u32::MAX } else { 0 }));
												'l58: loop {
													'b63: {
														v323 = any(&v320);
														if v323 {
															v334 = cne_r(v321, splat(4294967295u32 as u32));
															v337 = and_r(v334, ceq_r(v322, R([vdupq_n_u32(0); 1])));
															v338 = and_r(v320, v337);
															v339 = any(&v338);
															if v339 {
																'b68: {
																	v342 = i39a77b21ccc7692f(cx, fp.wrapping_add(96768), v338, a0, splat(v33 as u32), v321, splat(2u32 as u32));
																	v343 = eq64(v342, v39);
																	v344 = v343;
																	v345 = and_r(v338, v344);
																	v346 = any(&v345);
																	if v346 {
																		v349 = i39a77b21ccc7692f(cx, fp.wrapping_add(96768), v345, a0, splat(v33 as u32), v321, splat(3u32 as u32));
																		v351 = bsl_r(v345, ge64s(v349, splat64((0i64 as i64) as u64)), v343);
																		v354 = v351;
																		break 'b68;
																	} else {
																		v354 = v343;
																		break 'b68;
																	}
																}
																'b74: {
																	v356 = and_r(v354, cne_r(v321, v104));
																	v357 = v356;
																	v358 = and_r(v338, v357);
																	v359 = any(&v358);
																	if v359 {
																		v361 = i461224b8b6369f63(cx, fp.wrapping_add(89088), v358, a0, a1, a3, a4, v321, v269);
																		v362 = bsl_r(v358, v361, v356);
																		v365 = v362;
																		break 'b74;
																	} else {
																		v365 = v356;
																		break 'b74;
																	}
																}
																v366 = bsl_r(v338, v365, v322);
																v367 = bic_r(v338, v283);
																v368 = any(&v367);
																if v368 {
																	v370 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(89088), v367, v311);
																	(v320, v321, v322) = (v367, v370, v366);
																	continue 'l58;
																} else {
																	v325 = v366;
																	break 'b63;
																}
															} else {
																v325 = v322;
																break 'b63;
															}
														} else {
															v325 = v322;
															break 'b63;
														}
													}
													v327 = ceq_r(v325, R([vdupq_n_u32(0); 1]));
													v328 = and_r(v285, v327);
													v329 = bsl_r(v328, splat(0u32 as u32), v284);
													v330 = orr_r(v283, v328);
													v331 = bic_r(v285, v330);
													v332 = any(&v331);
													if v332 {
														v373 = fla((fp as u64).wrapping_add(61952), 384);
														i5141742507aeb56d(cx, fp.wrapping_add(121344), v331, a0, v33, 0u32, a3, 1u32, a4, v85);
														cpyb((fp as u64).wrapping_add(109056), (fp as u64).wrapping_add(96512), &v331, 384);
														v376 = fla((fp as u64).wrapping_add(74240), 4);
														cpyb((fp as u64).wrapping_add(61952), (fp as u64).wrapping_add(96512), &v331, 384);
														v379 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(89088), v331, v373);
														(v382, v383, v384) = (v331, v379, a5);
														'l69: loop {
															'b77: {
																v385 = any(&v382);
																if v385 {
																	v390 = cne_r(v383, splat(4294967295u32 as u32));
																	v391 = and_r(v382, v390);
																	v392 = any(&v391);
																	if v392 {
																		'b84: {
																			v395 = i39a77b21ccc7692f(cx, fp.wrapping_add(96768), v391, a0, splat(v33 as u32), v383, splat(2u32 as u32));
																			v396 = ne64(v395, v39);
																			v397 = v396;
																			v398 = bic_r(v391, v397);
																			v399 = any(&v398);
																			if v399 {
																				v402 = i39a77b21ccc7692f(cx, fp.wrapping_add(96768), v398, a0, splat(v33 as u32), v383, splat(3u32 as u32));
																				v404 = bsl_r(v398, lt64s(v402, splat64((0i64 as i64) as u64)), v396);
																				v407 = v404;
																				break 'b84;
																			} else {
																				v407 = v396;
																				break 'b84;
																			}
																		}
																		'b90: {
																			v410 = orr_r(v407, ceq_r(v383, v104));
																			v411 = and_r(v391, v410);
																			v412 = bic_r(v391, v411);
																			v413 = bic_r(v412, v330);
																			v414 = any(&v413);
																			if v414 {
																				v416 = ia3704515e25cf298(cx, fp.wrapping_add(89088), v413, a0, v33, v383, 4u32);
																				v417 = i39a77b21ccc7692f(cx, fp.wrapping_add(96768), v413, a0, splat(v33 as u32), v383, splat(3u32 as u32));
																				v418 = i3e03084596fe6114(cx, fp.wrapping_add(89088), v413, a0, a3, a4, v39, v417);
																				(v425, v426, v427) = (v413, 0u32, v384);
																				'l89: loop {
																					v428 = any(&v425);
																					if v428 {
																						v431 = clt_r(splat(v426 as u32), v418);
																						v432 = and_r(v425, v431);
																						v433 = any(&v432);
																						if v433 {
																							v436 = fla((fp as u64).wrapping_add(87552), 8);
																							v437 = i771149c48bbe91de(cx, fp.wrapping_add(89088), v432, splat64(a0 as u64), splat64(a1 as u64), a3, a4, v383, splat(v426 as u32), v436);
																							(v440, v441, v442) = (v432, 0u32, splat(if false { u32::MAX } else { 0 }));
																							'l97: loop {
																								'b102: {
																									v443 = any(&v440);
																									if v443 {
																										v453 = clt_r(splat(v441 as u32), a5);
																										v454 = and_r(v440, v453);
																										v455 = any(&v454);
																										if v455 {
																											'b107: {
																												v458 = v442;
																												v459 = bic_r(v454, v458);
																												v460 = any(&v459);
																												if v460 {
																													v463 = 8u32.wrapping_mul(v441);
																													v464 = add_r(v75, splat(v463 as u32));
																													v467 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v459, v464), 1);
																													v468 = ld64n((fp as u64).wrapping_add(87552) as u64);
																													v470 = bsl_r(v459, eq64(v467, v468), v442);
																													v473 = v470;
																													break 'b107;
																												} else {
																													v473 = v442;
																													break 'b107;
																												}
																											}
																											v474 = bsl_r(v454, v473, v442);
																											v475 = bic_r(v454, v330);
																											v476 = any(&v475);
																											if v476 {
																												v478 = v441.wrapping_add(1u32);
																												(v440, v441, v442) = (v475, v478, v474);
																												continue 'l97;
																											} else {
																												v445 = v474;
																												break 'b102;
																											}
																										} else {
																											v445 = v442;
																											break 'b102;
																										}
																									} else {
																										v445 = v442;
																										break 'b102;
																									}
																								}
																								'b108: {
																									v446 = bic_r(v432, v330);
																									v447 = ceq_r(v437, splat(6u32 as u32));
																									v448 = v447;
																									v449 = and_r(v446, v448);
																									v450 = any(&v449);
																									if v450 {
																										v482 = (((a1.wrapping_add(416u64) as u64)) as *const u32).read_unaligned();
																										v485 = bsl_r(v449, eq64(v416, splat64(((v482 as i64)) as u64)), v447);
																										v488 = v485;
																										break 'b108;
																									} else {
																										v488 = v447;
																										break 'b108;
																									}
																								}
																								'b115: {
																									v489 = v488;
																									v490 = and_r(v446, v489);
																									v491 = bic_r(v446, v489);
																									v493 = bsl_r(v490, add_r(v427, splat(1u32 as u32)), v427);
																									v494 = any(&v491);
																									if v494 {
																										'b116: {
																											v496 = ceq_r(v437, splat(1u32 as u32));
																											v497 = v496;
																											v498 = and_r(v491, v497);
																											v499 = ld64n((fp as u64).wrapping_add(87552) as u64);
																											v501 = and_r(v496, ne64(v499, v269));
																											v503 = and_r(v501, ceq_r(v445, R([vdupq_n_u32(0); 1])));
																											v504 = v503;
																											v505 = and_r(v491, v504);
																											v506 = any(&v505);
																											if v506 {
																												v512 = ld64n((fp as u64).wrapping_add(87552) as u64);
																												v513 = i461224b8b6369f63(cx, fp.wrapping_add(89088), v505, a0, a1, a3, a4, v383, v512);
																												v514 = bsl_r(v505, v513, v503);
																												v517 = v514;
																												break 'b116;
																											} else {
																												v517 = v503;
																												break 'b116;
																											}
																										}
																										'b121: {
																											v518 = v517;
																											v519 = and_r(v491, v518);
																											v520 = any(&v519);
																											if v520 {
																												v522 = ld64n((fp as u64).wrapping_add(87552) as u64);
																												v523 = i8f2b507d78d7f220(cx, fp.wrapping_add(89088), v519, a0, a1, a3, a4, v39, v104, v383, v426, v522);
																												v525 = bsl_r(v519, ceq_r(v523, R([vdupq_n_u32(0); 1])), v517);
																												v528 = v525;
																												break 'b121;
																											} else {
																												v528 = v517;
																												break 'b121;
																											}
																										}
																										v529 = v528;
																										v530 = and_r(v491, v529);
																										v532 = bsl_r(v530, add_r(v493, splat(1u32 as u32)), v493);
																										v509 = v532;
																										break 'b115;
																									} else {
																										v509 = v493;
																										break 'b115;
																									}
																								}
																								v510 = any(&v446);
																								if v510 {
																									v534 = v426.wrapping_add(1u32);
																									(v425, v426, v427) = (v446, v534, v509);
																									continue 'l89;
																								} else {
																									v421 = v509;
																									break 'b90;
																								}
																							}
																						} else {
																							v421 = v427;
																							break 'b90;
																						}
																					} else {
																						v421 = v427;
																						break 'b90;
																					}
																				}
																			} else {
																				v421 = v384;
																				break 'b90;
																			}
																		}
																		v422 = bic_r(v391, v330);
																		v423 = any(&v422);
																		if v423 {
																			v537 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(89088), v422, v373);
																			(v382, v383, v384) = (v422, v537, v421);
																			continue 'l69;
																		} else {
																			v387 = v421;
																			break 'b77;
																		}
																	} else {
																		v387 = v384;
																		break 'b77;
																	}
																} else {
																	v387 = v384;
																	break 'b77;
																}
															}
															if v332 {
																v541 = cgt_r(v387, splat(16u32 as u32));
																v542 = and_r(v331, v541);
																v543 = bsl_r(v542, splat(0u32 as u32), v329);
																v544 = orr_r(v330, v542);
																v545 = bic_r(v331, v544);
																v546 = any(&v545);
																if v546 {
																	v550 = add_r(v75, mul_r(splat(8u32 as u32), a5));
																	stg_u64_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v550, 1, v545, v269);
																	v554 = v267;
																	v555 = bic_r(v545, v554);
																	v557 = orr_r(v184, bsl_r(v555, splat(0u32 as u32), splat(8u32 as u32)));
																	v560 = orr_r(v557, R([{ let r = 0usize; vshlq_u32((lo::<1, 2>(v151)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]));
																	v562 = orr_r(v560, R([{ let r = 0usize; vshlq_u32(v74.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))) }]));
																	v565 = bsl_r(v545, orr_r(v562, R([{ let r = 0usize; vshlq_u32(v387.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), v543);
																	v95 = v565;
																	break 'b7;
																} else {
																	v95 = v543;
																	break 'b7;
																}
															} else {
																v95 = v329;
																break 'b7;
															}
														}
													} else {
														v95 = v329;
														break 'b7;
													}
												}
											} else {
												v95 = v284;
												break 'b7;
											}
										}
									} else {
										v95 = splat(0u32 as u32);
										break 'b7;
									}
								} else {
									v95 = splat(0u32 as u32);
									break 'b7;
								}
							} else {
								v95 = splat(0u32 as u32);
								break 'b7;
							}
						}
					} else {
						v95 = splat(0u32 as u32);
						break 'b7;
					}
				} else {
					v95 = splat(0u32 as u32);
					break 'b7;
				}
			}
		} else {
			v95 = splat(0u32 as u32);
			break 'b7;
		}
	}
	return v95;
}

/// `merge_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c57770304cd48fb(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i5487f2a19b785a9c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `layer_kept`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c5cf71bc0325c8f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: u64, a3: u64) -> R<1> {
	let mut v5: R<1>;
	let mut v82: R<2>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v70: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	'b5: {
		v5 = k;
		v82 = fla((fp as u64).wrapping_add(0), 4);
		v83 = (fp as u64).wrapping_add(0);
		v84 = a2.wrapping_sub(v83);
		v85 = add64(v82, splat64(v84 as u64));
		v86 = fla((fp as u64).wrapping_add(0), 4);
		v87 = (fp as u64).wrapping_add(0);
		v88 = a3.wrapping_sub(v87);
		v89 = add64(v86, splat64(v88 as u64));
		v16 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v5), R([vdupq_n_u32(0); 1]));
		v17 = v16;
		v18 = and_r(v5, v17);
		v19 = bic_r(v5, v18);
		v20 = any(&v19);
		if v20 {
			v22 = lda_u64(a0, v19);
			v24 = lda_u32_o(add64(v22, splat64(220u64 as u64)), v19);
			v25 = ceq_r(v24, splat(0u32 as u32));
			v26 = v25;
			v27 = bic_r(v19, v26);
			v31 = orr_r(v25, cge_r(splat(a1 as u32), R([{ let r = 0usize; vshlq_u32(v24.0[r], vdupq_n_s32(-3)) }])));
			v32 = and_r(v19, v31);
			v33 = orr_r(v18, v32);
			v34 = bic_r(v19, v33);
			v35 = any(&v34);
			if v35 {
				v40 = lda_u64(a0, v34);
				v41 = (!0u32);
				v43 = (((216u32 & v41)) as i64);
				v45 = lda_u32_o(add64(v40, splat64(216u64 as u64)), v34);
				v49 = lo::<1, 2>(add64(splat64(v43 as u64), mul64(sx64(v45), splat64((1i64 as i64) as u64))));
				v51 = add_r(v49, splat(8u32.wrapping_mul(a1) as u32));
				v52 = lda_u64(a0, v34);
				v56 = lda_u32_o(add64(v52, cat_w(add_r(v51, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v34);
				v58 = ceq_r(v56, splat(0u32 as u32));
				v59 = and_r(v34, v58);
				v60 = orr_r(v33, v59);
				v61 = bic_r(v34, v60);
				v62 = any(&v61);
				if v62 {
					v65 = lda_u64(a0, v61);
					v67 = cat_w(and_r(v51, splat(v41 as u32)), R([vdupq_n_u32(0); 1]));
					v70 = lda_u32_o(add64(v65, cat_w(v51, R([vdupq_n_u32(0); 1]))), v61);
					{ let v = (lo::<1, 2>(add64(v67, mul64(sx64(v70), splat64((1i64 as i64) as u64))))); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v84 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v61, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v84 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v76 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v84 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
					{ let v = add_r(v76, v56); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v88 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v61, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v88 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v79 = bsl_r(v61, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v38 = v79;
					break 'b5;
				} else {
					v38 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v38 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v38 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v38;
}

/// `consolidate_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c9523691d393a88(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i9808354999e6d80e(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_enckeys_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c96f461b6c98cdc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v53: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(52736);
		ic1330ad1bec6ca81(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(35840);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(32768), v2, v20, v17, v21.wrapping_sub(v22));
		v25 = (((v18 as u64)) as *const u32).read_unaligned();
		v26 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v25);
		v28 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v29 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v35 = (fp as u64).wrapping_add(28928);
		v36 = (fp as u64).wrapping_add(46592);
		i6f16174e505e7481(cx, fp.wrapping_add(32768), v2, v29, v12, v34, v35.wrapping_sub(v36));
		v40 = (((v35.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v42 = (((v35.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v44 = (((v30 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v53 = 0u32;
			break 'b3;
		} else {
			v51 = 2u32.wrapping_mul(v40).wrapping_mul(v42);
			v53 = v51;
			break 'b3;
		}
	}
	return v53;
}

/// `rr_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2caf7406455e8e5a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64) {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v15: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u64;
	let mut v29: u64;
	v1 = k;
	v11 = (fp as u64).wrapping_add(1792);
	(((v11 as u64)) as *mut u64).write_unaligned(a0.wrapping_add(((a1 as u64))));
	v15 = (fp as u64).wrapping_add(1800);
	(((v15 as u64)) as *mut u64).write_unaligned(a2.wrapping_add(((a3 as u64))));
	v19 = (fp as u64).wrapping_add(1808);
	(((v19 as u64)) as *mut u64).write_unaligned(a5);
	v21 = (fp as u64).wrapping_add(1816);
	(((v21 as u64)) as *mut u64).write_unaligned(a6);
	v23 = (fp as u64).wrapping_add(1824);
	(((v23 as u64)) as *mut u64).write_unaligned(0u64);
	v25 = (((v15 as u64)) as *const u64).read_unaligned();
	ib69fef84ef757afb(cx, fp.wrapping_add(13824), v1, v25, a4, v11.wrapping_add(40u64));
	v28 = (fp as u64).wrapping_add(7680);
	v29 = a7.wrapping_add(v28);
	core::ptr::copy((v11 as u64) as *const u8, (v29 as u64) as *mut u8, 184);
	return ;
}

/// `ch_step_arg`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cf3c45afcc53ada(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: i64;
	let mut v56: R<1>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a1)[first(&v1) & 7] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = add64(a0, splat64(180u64 as u64));
				v26 = lda_u32(v25, v1);
				v27 = i2a8758219f01828e(cx, fp.wrapping_add(17408), v1, a0, v26, a4, splat(2u32 as u32));
				v28 = lda_u32(v25, v1);
				v29 = i2a8758219f01828e(cx, fp.wrapping_add(17408), v1, a0, v28, a4, splat(3u32 as u32));
				v30 = lda_u32(v25, v1);
				v31 = i2a8758219f01828e(cx, fp.wrapping_add(9728), v1, a0, v30, a4, splat(4u32 as u32));
				v33 = lda_u32_o(add64(a1, splat64(428u64 as u64)), v1);
				v35 = eq64(v31, cat_w(v33, R([vdupq_n_u32(0); 1])));
				v36 = v35;
				v37 = and_r(v1, v36);
				v38 = any(&v37);
				if v38 {
					v44 = add_r(a5, splat(1u32 as u32));
					v45 = i5b2156cf2fa26ed3(cx, fp.wrapping_add(9728), v37, a0, a2, a3, v27, v29);
					v47 = bsl_r(v37, ceq_r(v44, v45), v35);
					v50 = v47;
					break 'b6;
				} else {
					v50 = v35;
					break 'b6;
				}
			}
			v51 = v50;
			v52 = bic_r(v1, v51);
			v53 = ((-1i64 as i32) as i64);
			v56 = i22ec4aaf287efcfc(cx, fp.wrapping_add(9728), v1, a0, a2, a3, v27, v29, bsl_w(v52, cat_w(a5, R([vdupq_n_u32(0); 1])), splat64(v53 as u64)));
			v42 = v56;
			break 'b5;
		} else {
			v40 = i07fa3276f37b5067(cx, fp.wrapping_add(0), v1, v14, v18, a2, a3, a4, a5);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

