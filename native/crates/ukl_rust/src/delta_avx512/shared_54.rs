//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8df23f6c98be6b4b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 16], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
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

/// `house_probe_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e2f8d5889a3bdfd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 16], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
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

/// `wv_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e3211e560709fda(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v29: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v51: R<1>;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, splat(0u32 as u32), v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(v25, splat(a2 as u32));
				v34 = and_r(v31, clt_r(v25, v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v51 = bsl_r(v35, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26) = (v35, v51, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `px_hash_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e364a0a524962eb(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v45: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: u32;
	let mut v38: R<1>;
	'b4: {
		v1 = k;
		v14 = (l64(a0)[first(&v1)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v22 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
			(v28, v29) = (0u32, v22);
			'l3: loop {
				'b7: {
					v33 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v28 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v34 = and_r(v1, v33);
					v35 = any(&v34);
					if v35 {
						v40 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, a1, splat(v28 as u32));
						v41 = v40;
						v45 = bsl_r(v34, mul_r(eor_r(v29, (lo::<1, 2>(v41))), splat(2246822519u32 as u32)), v29);
						v50 = bsl_r(v34, mul_r(eor_r(v45, (lo::<1, 2>(shr64(v41, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v29);
						v53 = v50;
						break 'b7;
					} else {
						v53 = v29;
						break 'b7;
					}
				}
				'b12: {
					v54 = any(&v1);
					if v54 {
						v56 = v28.wrapping_add(1u32);
						if v54 {
							if ((v56 < 16u32)) {
								(v28, v29) = (v56, v53);
								continue 'l3;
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
				v38 = eor_r(v53, R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
				v26 = v38;
				break 'b4;
			}
		} else {
			v24 = ibc6fe5492e944c72(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, a1, a2, a3);
			v26 = v24;
			break 'b4;
		}
	}
	return v26;
}

/// `po_group_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e4153074fa5f89c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v261: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v132: bool;
	let mut v241: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v134: R<1>;
	let mut v149: R<2>;
	let mut v151: u32;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v170: R<2>;
	let mut v171: u32;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v16 = (l64(a0)[first(&v4)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v4, v18);
		v20 = (l64(a1)[first(&v4)] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v4, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = if90f2959d444c8de(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
			v28 = if130a0c625683621(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
			v29 = v28;
			v30 = and_r(v4, v29);
			v31 = bic_r(v4, v30);
			v32 = any(&v31);
			if v32 {
				v40 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(a2, R([vdupq_n_u32(0); 1]))), splat(63))));
				(v43, v44, v45, v46, v47) = (v31, splat(0u32 as u32), a4, splat64(0u64 as u64), splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v48 = any(&v43);
						if v48 {
							v55 = lda_u32(add64(a1, splat64(52u64 as u64)), v43);
							v57 = clt_r(v44, v55);
							v58 = and_r(v43, v57);
							v59 = any(&v58);
							if v59 {
								'b16: {
									v62 = fla(cx.fp as u64 + 11264, 4);
									{ let i = words1(iota(0)); stj_u32(v58, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 11264)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v64 = fla(cx.fp as u64 + 11520, 4);
									{ let i = words1(iota(0)); stj_u32(v58, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 11520)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v66 = fla(cx.fp as u64 + 11776, 4);
									{ let i = words1(iota(0)); stj_u32(v58, splat(0u32 as u32), |j| (((cx.fp as u64 + 11776)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v68 = ceq_r(v44, a2);
									v73 = orr_r(v68, ne64(and_r(shrv64(a3, and_r(lo::<1, 2>(cat_w(v44, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
									v74 = v73;
									v75 = bic_r(v58, v74);
									v76 = any(&v75);
									if v76 {
										v79 = ibfda3fd9cd8cfe9f(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v75, a0, a1, v44);
										v81 = bsl_r(v75, ceq_r(v79, R([vdupq_n_u32(0); 1])), v73);
										v84 = v81;
										break 'b16;
									} else {
										v84 = v73;
										break 'b16;
									}
								}
								'b22: {
									v85 = v84;
									v86 = bic_r(v58, v85);
									v87 = any(&v86);
									if v87 {
										v89 = if130a0c625683621(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v86, a0, a1, v44);
										v90 = bsl_r(v86, v89, v84);
										v93 = v90;
										break 'b22;
									} else {
										v93 = v84;
										break 'b22;
									}
								}
								'b25: {
									v94 = v93;
									v95 = bic_r(v58, v94);
									v96 = any(&v95);
									if v96 {
										v98 = i8c8d62d33648623e(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v95, a0, a1, v44, v62, v64);
										v100 = bsl_r(v95, ceq_r(v98, splat(4294967295u32 as u32)), v93);
										v103 = v100;
										break 'b25;
									} else {
										v103 = v93;
										break 'b25;
									}
								}
								'b30: {
									v104 = v103;
									v105 = and_r(v58, v104);
									v106 = bic_r(v58, v105);
									v107 = bic_r(v106, v30);
									v108 = any(&v107);
									if v108 {
										v110 = id0034213450905ef(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v107, a0, a1, v44, v40, v66);
										v111 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11776)) as *const u32).add(16 * r))));
										v113 = ceq_r(v111, splat(0u32 as u32));
										v114 = and_r(v107, v113);
										v115 = orr_r(v105, v114);
										v116 = bic_r(v107, v115);
										v117 = bic_r(v116, v30);
										v118 = any(&v117);
										if v118 {
											(v129, v130, v131) = (v117, splat(0u32 as u32), splat(0u32 as u32));
											'l31: loop {
												'b38: {
													v132 = any(&v129);
													if v132 {
														v144 = clt_r(v130, v27);
														v145 = and_r(v129, v144);
														v146 = any(&v145);
														if v146 {
															'b43: {
																v149 = fla(cx.fp as u64 + 12544, 8);
																{ let i = words1(iota(0)); stj_u64(v145, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 12544)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v151 = (words1(v130)[first(&v145)] as u32);
																v152 = if34094f45fe0076b(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v145, a0, a1, a2, v151, v149);
																v153 = ceq_r(v152, splat(1u32 as u32));
																v154 = v153;
																v155 = and_r(v145, v154);
																v156 = any(&v155);
																if v156 {
																	v159 = ld64n((cx.fp as u64 + 12544) as u64);
																	v160 = i0dcd28752a55bab7(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v155, a0, a1, v159, a3);
																	v162 = bsl_r(v155, ceq_r(v160, R([vdupq_n_u32(0); 1])), v153);
																	v165 = v162;
																	break 'b43;
																} else {
																	v165 = v153;
																	break 'b43;
																}
															}
															'b50: {
																v166 = v165;
																v167 = and_r(v145, v166);
																v168 = any(&v167);
																if v168 {
																	v170 = ld64n((cx.fp as u64 + 12544) as u64);
																	v171 = (words1(v44)[first(&v167)] as u32);
																	v172 = i14fdb2b9e2930f8c(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v167, a0, a1, v171, v170);
																	v174 = bsl_r(v167, ceq_r(v172, R([vdupq_n_u32(0); 1])), v165);
																	v177 = v174;
																	break 'b50;
																} else {
																	v177 = v165;
																	break 'b50;
																}
															}
															v178 = v177;
															v179 = and_r(v145, v178);
															v180 = bsl_r(v179, splat(1u32 as u32), v131);
															v181 = bic_r(v145, v30);
															v182 = any(&v181);
															if v182 {
																v185 = bsl_r(v181, add_r(v130, splat(1u32 as u32)), v130);
																(v129, v130, v131) = (v181, v185, v180);
																continue 'l31;
															} else {
																v134 = v180;
																break 'b38;
															}
														} else {
															v134 = v131;
															break 'b38;
														}
													} else {
														v134 = v131;
														break 'b38;
													}
												}
												v136 = cne_r(v134, splat(0u32 as u32));
												v137 = and_r(v117, v136);
												v138 = orr_r(v115, v137);
												v139 = bic_r(v117, v138);
												v140 = bic_r(v139, v30);
												v141 = any(&v140);
												if v141 {
													v188 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11520)) as *const u32).add(16 * r))));
													v190 = cne_r(v188, splat(4294967295u32 as u32));
													v191 = and_r(v140, v190);
													v192 = bic_r(v140, v190);
													v193 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11520)) as *const u32).add(16 * r))));
													v194 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11264)) as *const u32).add(16 * r))));
													v195 = bsl_r(v192, v194, v193);
													v197 = ceq_r(v195, splat(4294967295u32 as u32));
													v198 = and_r(v140, v197);
													v199 = orr_r(v138, v198);
													v200 = bic_r(v140, v199);
													v201 = bic_r(v200, v30);
													v202 = any(&v201);
													if v202 {
														v205 = id0034213450905ef(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v201, a0, a1, v44, a3, v66);
														v207 = ceq_r(v205, splat(0u32 as u32));
														v208 = and_r(v201, v207);
														v209 = orr_r(v199, v208);
														v210 = bic_r(v201, v209);
														v211 = bic_r(v210, v30);
														v212 = any(&v211);
														if v212 {
															v215 = fla(cx.fp as u64 + 12800, 4);
															{ let i = words1(iota(0)); stj_u32(v211, splat(0u32 as u32), |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v217 = fla(cx.fp as u64 + 13056, 4);
															{ let i = words1(iota(0)); stj_u32(v211, splat(0u32 as u32), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v219 = fla(cx.fp as u64 + 13312, 8);
															{ let i = words1(iota(0)); stj_u64(v211, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v221 = if90f2959d444c8de(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v211, a0, a1, v44);
															v222 = ic540a76b22ef250e(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v211, v221, v205, v215);
															v223 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12800)) as *const u32).add(16 * r))));
															v224 = id87c3e4dc6f87ae5(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v211, a0, v195, v222, v223, v219);
															v225 = i43efed88dc229c2b(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v211, a0, v195, splat64(0u64 as u64), splat(0u32 as u32));
															v226 = ia419b438d294804d(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v211, a0, a1, v44, v195, v205, v225, v217);
															v228 = lt64(v226, v45);
															v229 = and_r(v211, v228);
															v230 = bsl_w(v229, v226, v45);
															v231 = add64(v46, v224);
															v233 = lt64(v231, v46);
															v234 = bic_r(v211, v233);
															v236 = bsl_w(v211, bsl_w(v234, v231, splat64(18446744073709551615u64 as u64)), v46);
															v237 = bsl_r(v211, splat(1u32 as u32), v47);
															(v121, v122, v123) = (v230, v236, v237);
															break 'b30;
														} else {
															(v121, v122, v123) = (v45, v46, v47);
															break 'b30;
														}
													} else {
														(v121, v122, v123) = (v45, v46, v47);
														break 'b30;
													}
												} else {
													(v121, v122, v123) = (v45, v46, v47);
													break 'b30;
												}
											}
										} else {
											(v121, v122, v123) = (v45, v46, v47);
											break 'b30;
										}
									} else {
										(v121, v122, v123) = (v45, v46, v47);
										break 'b30;
									}
								}
								v124 = bic_r(v58, v30);
								v125 = any(&v124);
								if v125 {
									v241 = bsl_r(v124, add_r(v44, splat(1u32 as u32)), v44);
									(v43, v44, v45, v46, v47) = (v124, v241, v121, v122, v123);
									continue 'l6;
								} else {
									(v50, v51, v52) = (v123, v121, v122);
									break 'b11;
								}
							} else {
								(v50, v51, v52) = (v47, v45, v46);
								break 'b11;
							}
						} else {
							(v50, v51, v52) = (v47, v45, v46);
							break 'b11;
						}
					}
					if v32 {
						'b21: {
							v245 = cne_r(v50, splat(0u32 as u32));
							v246 = and_r(v31, v245);
							v247 = bic_r(v31, v245);
							v248 = any(&v246);
							if v248 {
								v251 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v246, v52, 65536u64);
								v252 = add64(v51, v251);
								v254 = lt64(v252, v51);
								v255 = bic_r(v246, v254);
								v256 = bsl_w(v255, v252, splat64(18446744073709551615u64 as u64));
								v259 = v256;
								break 'b21;
							} else {
								v259 = splat64(v12 as u64);
								break 'b21;
							}
						}
						v261 = bsl_w(v31, bsl_w(v247, splat64(18446744073709551615u64 as u64), v259), splat64(18446744073709551615u64 as u64));
						v36 = v261;
						break 'b5;
					} else {
						v36 = splat64(18446744073709551615u64 as u64);
						break 'b5;
					}
				}
			} else {
				v36 = splat64(18446744073709551615u64 as u64);
				break 'b5;
			}
		} else {
			v34 = ic747e601b0dc39b9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v16, v20, a2, a3, a4);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `cache_commit_commit`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e5fa1fe0fb1efa0(cx: Cx) {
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
	iaf5f174ff4cf4366(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

