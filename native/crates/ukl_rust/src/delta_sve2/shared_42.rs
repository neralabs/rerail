//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `wave_head_size_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9f87108c5455102c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = i8705ef85dd07be1f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i426fca0a437b39bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `cache_commit_commit_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9fbf9677db4cce72(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = i8705ef85dd07be1f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i426fca0a437b39bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_xval`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9fc3d6bc82b8d9db(cx: Cx, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: i64;
	let mut v36: i64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v30: u32;
	let mut v34: i64;
	'b3: {
		v1 = k;
		v10 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v13 = (((v10.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 2u32)) {
			v19 = (((v10.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v20 = ide16b29f9e282e93(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, a0, v19);
			v36 = v20;
			break 'b3;
		} else {
			v25 = (((v10.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v26 = (v25 as u64);
			v30 = (((v10.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v34 = (((v26 | (((v30 as u64)).wrapping_shl(32u64 as u32)))) as i64);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `state_owner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9fd98015540eb686(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v9: u32;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v20: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v9 = 0u32;
	(v11, v12, v13, v14, v15, v16, v17) = (v0, a1, splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), v4);
	'l1: loop {
		'b6: {
			v18 = any(&v11);
			if v18 {
				v24 = cne_r(v12, splat(4294967295u32 as u32));
				v25 = and_r(v11, v24);
				v26 = any(&v25);
				if v26 {
					v29 = fla((cx.fp as u64).wrapping_add(8960), 80);
					ieacd5a3a946e6f12(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v25, a0, v12);
					v31 = fla((cx.fp as u64).wrapping_add(20992), 80);
					cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v25, 80);
					v34 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v36 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v38 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v39 = bsl_r(v25, v34, v13);
					v40 = bsl_r(v25, v36, v14);
					v41 = bsl_r(v25, v38, v15);
					v43 = cge_r(a2, v39);
					v44 = and_r(v25, v43);
					v46 = clt_r(a2, v40);
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat(4294967295u32 as u32), v12), v16);
					v50 = orr_r(v17, v44);
					v51 = bic_r(v25, v50);
					v52 = bsl_r(v51, v41, v12);
					(v11, v12, v13, v14, v15, v16, v17) = (v51, v52, v39, v40, v41, v49, v50);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v20 = bic_r(v0, v17);
		return bsl_r(v20, splat(4294967295u32 as u32), v16);
	}
}

/// `sk_page_remove`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia061b000d49c986f(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v4: R<2>;
	let mut v16: u64;
	let mut v17: i64;
	let mut v18: R<4>;
	let mut v19: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: u64;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: u64;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: u64;
	let mut v73: u64;
	v4 = k;
	v16 = a0.wrapping_add(24u64);
	v17 = (((v16 as u64)) as *const i64).read_unaligned();
	v18 = sub64(a1, splat64(v17 as u64));
	v19 = (((v16 as u64)) as *const i64).read_unaligned();
	v20 = ge64s(a1, splat64(v19 as u64));
	v22 = and_r(v20, ge64s(v18, splat64((0i64 as i64) as u64)));
	v25 = and_r(v22, lt64s(v18, splat64((4096i64 as i64) as u64)));
	v26 = bic_r(v4, v25);
	v28 = bsl_r(v26, splat(4294967295u32 as u32), (lo::<2, 4>(v18)));
	v30 = ceq_r(v28, splat(4294967295u32 as u32));
	v31 = and_r(v4, v30);
	v32 = bic_r(v4, v31);
	v33 = any(&v32);
	if v33 {
		v35 = a0.wrapping_add(2384u64);
		v38 = add64(splat64(v35 as u64), mul64(cat_w(v28, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
		v39 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v35 as u64))) as *const u32, v28.0[r], v32.0[r])));
		v40 = cat_w(v39, R([vdupq_n_u32(0); 2]));
		v42 = lt64(splat64(a2 as u64), v40);
		v43 = bic_r(v32, v42);
		v44 = bsl_w(v43, v40, splat64(a2 as u64));
		v46 = eq64(v44, splat64(0u64 as u64));
		v47 = and_r(v32, v46);
		v48 = orr_r(v31, v47);
		v49 = bic_r(v32, v48);
		v50 = any(&v49);
		if v50 {
			v53 = a0.wrapping_add(40u64);
			v55 = mul64(mul64(splat64(2u64 as u64), v40), v44);
			v57 = sub64(v55, mul64(v44, v44));
			v58 = (((v53 as u64)) as *const u64).read_unaligned();
			(((v53 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v58 as u64), v57))[last(&v49)] as u64));
			v61 = lo::<2, 4>(v44);
			v62 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v35 as u64))) as *const u32, v28.0[r], v49.0[r])));
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (sub_r(v62, v61), v28, v49); for r in 0..2 { scatter_u32((0u64.wrapping_add((v35 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v65 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v35 as u64))) as *const u32, v28.0[r], v49.0[r])));
			v67 = ceq_r(v65, splat(0u32 as u32));
			v68 = and_r(v49, v67);
			v69 = any(&v68);
			if v69 {
				v72 = a0.wrapping_add(32u64);
				v73 = (((v72 as u64)) as *const u64).read_unaligned();
				(((v72 as u64)) as *mut u64).write_unaligned(v73.wrapping_sub(1u64));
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

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia0677f5c7490efc3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v16: u64;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v30: u64;
	let mut v37: u64;
	let mut v35: u64;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<4>;
	let mut v52: R<4>;
	'b3: {
		v4 = k;
		v16 = 0u64;
		v21 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v24 = (v21.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v25 = 1u32.wrapping_add(a3);
		v27 = i728bffab8a70fecb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v25, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		if ((v24 >= 8u32)) {
			v30 = (!0u64);
			v37 = v30;
			break 'b3;
		} else {
			v35 = 1u64.wrapping_shl(((v24.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v37 = v35;
			break 'b3;
		}
	}
	'b6: {
		v40 = i8eeb048c7fa63875(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v27, mul_r(and_r(a4, splat(1023u32 as u32)), splat(v24 as u32)), 8u32);
		v41 = and_r(v40, splat64(v37 as u64));
		v43 = eq64(v41, splat64(v37 as u64));
		v44 = and_r(v4, v43);
		v45 = bic_r(v4, v43);
		v46 = any(&v44);
		if v46 {
			v49 = i865e468ad7d39176(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v44, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v52 = v49;
			break 'b6;
		} else {
			v52 = splat64(v16 as u64);
			break 'b6;
		}
	}
	return bsl_w(v45, v41, v52);
}

/// `merge_encruns_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia081b22ade1edcf6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v56: u32;
	let mut v60: u32;
	let mut v61: u32;
	'b3: {
		v2 = k;
		v12 = (cx.fp as u64).wrapping_add(7424);
		v13 = (cx.fp as u64).wrapping_add(14336);
		i6eb42981a14047f8(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v15 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v22);
		v24 = (cx.fp as u64).wrapping_add(23296);
		i59fafcefee8646fd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v23, v19);
		v26 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v29);
		v32 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v33 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v32);
		v34 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (cx.fp as u64).wrapping_add(28928);
		i638a9541bfbd86ae(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v33, v12, v38);
		v41 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v46 > 1u32)) {
					v60 = v46;
					break 'b6;
				} else {
					v60 = 1u32;
					break 'b6;
				}
			}
			v61 = v44.wrapping_mul(v60);
			v56 = v61;
			break 'b3;
		}
	}
	return v56;
}

/// `ch_fn_swap`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia0b08a011ff97e9a(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v19 = lda_u32(add64(a0, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a1)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
			v22 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v26 = v22;
			break 'b3;
		} else {
			v24 = iafcee4763c9c737d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `wave_head_count_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia105efcf7a52e986(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v12: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: R<2>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<4>;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: R<4>;
	let mut v174: u64;
	let mut v177: u64;
	let mut v178: u32;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v190: R<4>;
	let mut v191: R<4>;
	let mut v194: R<2>;
	let mut v197: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v207: R<2>;
	let mut v208: u64;
	let mut v213: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v222: R<2>;
	let mut v223: u64;
	v12 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(43008);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v12, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v12, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v12, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v12, v109);
		v111 = bic_r(v12, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v124 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v125 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v111, v64, v124);
				v127 = (((v78.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v128 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v111, v64, v127);
				v130 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v111, v64, v130);
				v133 = (((v78.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v134 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v111, v64, v133);
				v136 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v137 = (((v81 as u64)) as *const u32).read_unaligned();
				v138 = i91c8a19505a4c70d(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v111, v131, v134, v125, v92, v137, v136);
				v139 = v125.wrapping_add(324u64);
				v140 = (((v139 as u64)) as *const u32).read_unaligned();
				v144 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v140 as u32), v92), splat(3u32 as u32))));
				v146 = add64(splat64(v125 as u64), cat_w(v144, R([vdupq_n_u32(0); 2])));
				v147 = cne_r(v138, splat(4294967295u32 as u32));
				v149 = and_r(v147, cne_r(v138, splat(4294967294u32 as u32)));
				v151 = and_r(v149, cne_r(v138, splat(4294967293u32 as u32)));
				v154 = and_r(v151, cne_r(v138, splat(4294967292u32 as u32)));
				v155 = bic_r(v111, v154);
				{ let i = words2(v144); stj_u32(v111, bsl_r(v155, splat(0u32 as u32), splat(1610612737u32 as u32)), |j| ((0u64.wrapping_add((v125 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v159 = ceq_r(v138, splat(4294967294u32 as u32));
				v160 = and_r(v111, v159);
				v161 = bic_r(v111, v159);
				v162 = any(&v160);
				if v162 {
					v165 = fla((cx.fp as u64).wrapping_add(21504), 56);
					v167 = (((v78.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v168 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v160, v64, v167);
					v170 = (((v78.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v171 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v160, v64, v170);
					v172 = fla((cx.fp as u64).wrapping_add(23296), 56);
					ifa8d67ca11f4601d(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v160, v78, v128, v168, 5u32, v136, 2u32, v171);
					v174 = (cx.fp as u64).wrapping_add(29696);
					cpy(at((cx.fp as u64).wrapping_add(23296), iota(0), 56), [(v174 as u64); 8], &v160, 56);
					cpyb((cx.fp as u64).wrapping_add(21504), (cx.fp as u64).wrapping_add(23296), &v160, 56);
					v177 = v128.wrapping_add(480u64);
					v178 = (((v139 as u64)) as *const u32).read_unaligned();
					v182 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v178 as u32), v92), splat(1u32 as u32))));
					v185 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v160, v182), 1);
					v188 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v185), splat(2u32 as u32)));
					v190 = add64(splat64(v177 as u64), cat_w(v188, R([vdupq_n_u32(0); 2])));
					v191 = i6f97e4ac728df5b8(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v160, splat64(v64 as u64), splat64(v131 as u64), splat64(v134 as u64), v165, splat64(v125 as u64), v92);
					{ let a = at(0u64.wrapping_add((v177 as u64)), v188, 1); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v191)))); let ys = [0; 8]; let b = bits(&v160); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v197 = any(&v161);
			if v197 {
				'b18: {
					v200 = ceq_r(v138, splat(4294967293u32 as u32));
					v201 = and_r(v161, v200);
					v202 = bic_r(v161, v200);
					v203 = any(&v201);
					if v203 {
						{ let a = [(v128.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(1u32 as u32)); let b = bits(&v201); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						v208 = v89.wrapping_add(360u64);
						(((v208 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 1u32)));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v213 = any(&v202);
				if v213 {
					v216 = ceq_r(v138, splat(4294967292u32 as u32));
					v217 = and_r(v202, v216);
					v218 = any(&v217);
					if v218 {
						{ let a = [(v128.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(4u32 as u32)); let b = bits(&v217); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						v223 = v89.wrapping_add(360u64);
						(((v223 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 4u32)));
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

/// `sk_label_grow`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia1500b42661eca74(cx: Cx, k: R<2>, a0: u64) {
	let mut v4: R<2>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v35: bool;
	let mut v37: u32;
	let mut v47: u32;
	let mut v39: u32;
	let mut v48: u64;
	let mut v51: u64;
	let mut v55: i64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v73: bool;
	let mut v91: u32;
	let mut v75: u32;
	let mut v92: u64;
	let mut v95: u64;
	let mut v100: bool;
	let mut v106: u32;
	let mut v114: u32;
	let mut v83: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v126: u32;
	let mut v130: i64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v141: u32;
	let mut v146: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v158: u64;
	let mut v161: u64;
	let mut v164: u64;
	let mut v151: bool;
	let mut v168: u32;
	v4 = k;
	v21 = a0.wrapping_add(48u64);
	v22 = (((v21 as u64)) as *const u64).read_unaligned();
	v23 = (v22 as u32);
	v24 = a0.wrapping_add(56u64);
	v25 = (((v24 as u64)) as *const u64).read_unaligned();
	if ((2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32))) <= v23)) {
		return ;
	} else {
		if ((v23 >= 2048u32)) {
			return ;
		} else {
			'b8: {
				v35 = (0u32 < v23);
				if v35 {
					v37 = 0u32;
					'l7: loop {
						v47 = 0u32;
						'l9: loop {
							'b18: {
								v48 = a0.wrapping_add(18768u64);
								v51 = v48.wrapping_add((((v37 as u64)).wrapping_mul(16u64)));
								v55 = (((v51.wrapping_add((((v47 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
								v56 = (v55 as u64);
								v57 = a0.wrapping_add(51536u64);
								v58 = 4u32.wrapping_mul(v37);
								v60 = v58.wrapping_add(2u32.wrapping_mul(v47));
								v63 = v57.wrapping_add((((v60 as u64)).wrapping_mul(4u64)));
								(((v63 as u64)) as *mut u32).write_unaligned(((v56 as u32)));
								v69 = v57.wrapping_add((((v60.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v69 as u64)) as *mut u32).write_unaligned(((v56.wrapping_shr(32u64 as u32) as u32)));
								v73 = any(&v4);
								if v73 {
									v75 = v47.wrapping_add(1u32);
									if v73 {
										if ((v75 < 2u32)) {
											v47 = v75;
											continue 'l9;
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
							if v73 {
								v83 = v37.wrapping_add(1u32);
								if v73 {
									if ((v83 < v23)) {
										v37 = v83;
										continue 'l7;
									} else {
										break 'b8;
									}
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						}
					}
				} else {
					break 'b8;
				}
			}
			'b15: {
				v39 = 2u32.wrapping_mul(v23);
				(((v21 as u64)) as *mut u64).write_unaligned(((v39 as u64)));
				if ((0u32 < v39)) {
					v91 = 0u32;
					'l14: loop {
						v92 = a0.wrapping_add(18768u64);
						v95 = v92.wrapping_add((((v91 as u64)).wrapping_mul(16u64)));
						(((v95.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
						(((v95.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
						v100 = any(&v4);
						if v100 {
							v106 = v91.wrapping_add(1u32);
							if v100 {
								if ((v106 < v39)) {
									v91 = v106;
									continue 'l14;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					}
				} else {
					break 'b15;
				}
			}
			(((v24 as u64)) as *mut u64).write_unaligned(0u64);
			if v35 {
				v114 = 0u32;
				'l29: loop {
					'b38: {
						v115 = a0.wrapping_add(51536u64);
						v116 = 4u32.wrapping_mul(v114);
						v120 = (((v115.wrapping_add((((v116 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v121 = (v120 as u64);
						v126 = (((v115.wrapping_add((((v116.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v130 = (((v121 | (((v126 as u64)).wrapping_shl(32u64 as u32)))) as i64);
						v135 = (((v115.wrapping_add((((v116.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v136 = (v135 as u64);
						v141 = (((v115.wrapping_add((((v116.wrapping_add(3u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v146 = (((((v136 | (((v141 as u64)).wrapping_shl(32u64 as u32)))) as i64)) as u64);
						if ((v130 == (-1i64 as i64))) {
							break 'b38;
						} else {
							v154 = i9078cd6fedb7f8c7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v4, a0, v130);
							v155 = a0.wrapping_add(18768u64);
							v158 = v155.wrapping_add((((v154 as u64)).wrapping_mul(16u64)));
							(((v158.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(v130);
							v161 = v158.wrapping_add(8u64);
							(((v161 as u64)) as *mut i64).write_unaligned(((v146 as i64)));
							v164 = (((v24 as u64)) as *const u64).read_unaligned();
							(((v24 as u64)) as *mut u64).write_unaligned(v164.wrapping_add(1u64));
							break 'b38;
						}
					}
					v151 = any(&v4);
					if v151 {
						v168 = v114.wrapping_add(1u32);
						if v151 {
							if ((v168 < v23)) {
								v114 = v168;
								continue 'l29;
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
}

/// `square_map_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia1917e3f64a3acf0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = i8705ef85dd07be1f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
								v145 = (v144 as u32);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v42;
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v148 as u32)))[first(&v57) & 7] as u32);
						i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v150);
						if v58 {
							v153 = v79.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v79 = v153;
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
		i426fca0a437b39bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_retract_clear_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia254b54a0e116e96(cx: Cx) {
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
	i3de9063c917dfa6e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia27ec4f2848b7454(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	'b3: {
		v0 = k;
		v5 = i2e49a36ef1fcb7cc(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			ieacd5a3a946e6f12(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = ibe4e30fed5923070(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, splat64(a0 as u64), a1, v5, v11, splat(a2 as u32));
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `rl_head`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia2ab0056cc40435f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					v61 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v62 = and_r(v57, v61);
					v63 = bic_r(v57, v61);
					v64 = any(&v62);
					if v64 {
						v70 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v73 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v62, v70), 1);
						v76 = v73;
						break 'b14;
					} else {
						v76 = splat(v11 as u32);
						break 'b14;
					}
				}
				'b17: {
					v77 = any(&v63);
					if v77 {
						v82 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v85 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v63, v82), 1);
						v86 = bsl_r(v63, v85, v76);
						v89 = v86;
						break 'b17;
					} else {
						v89 = v76;
						break 'b17;
					}
				}
				v90 = bsl_r(v57, v89, v56);
				v42 = v90;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `clif_rel_group`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia2b22b6f8c9c6fa5(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u64) -> u64 {
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v60: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v67: u64;
	let mut v69: u64;
	'b3: {
		v3 = k;
		v18 = (a3 as u32);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = 0u64;
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = (v18 & v44);
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = v55.wrapping_add(v45.wrapping_shl(2u32 as u32));
			v60 = (((a0.wrapping_add(((v57 as u64))) as u64)) as *const u32).read_unaligned();
			v64 = (((a0.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v65 = v64.wrapping_sub(v60);
			v67 = ((v60 as u64)).wrapping_shl(32u64 as u32);
			v69 = (v67 | ((v65 as u64)));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `wv_row_hash`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia2bda170e4e77ba4(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v64: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v66: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v85: R<2>;
	let mut v90: R<2>;
	let mut v68: R<2>;
	let mut v93: u32;
	'b4: {
		v1 = k;
		v19 = (l64(a0)[first(&v1) & 7] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = (l64(a1)[first(&v1) & 7] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v1, v25);
		v27 = orr_r(v22, v26);
		v28 = (l64(a2)[first(&v1) & 7] as u64);
		v30 = eq64(a2, splat64(v28 as u64));
		v31 = bic_r(v1, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a3)[first(&v1) & 7] as u64);
		v35 = eq64(a3, splat64(v33 as u64));
		v36 = bic_r(v1, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a4)[first(&v1) & 7] as u64);
		v40 = eq64(a4, splat64(v38 as u64));
		v41 = bic_r(v1, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a5)[first(&v1) & 7] as u64);
		v45 = eq64(a5, splat64(v43 as u64));
		v46 = bic_r(v1, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a6)[first(&v1) & 7] as u64);
		v50 = eq64(a6, splat64(v48 as u64));
		v51 = bic_r(v1, v50);
		v52 = orr_r(v47, v51);
		v53 = any(&v52);
		if v53 {
			v55 = eor_r(splat(2654435769u32 as u32), a9);
			(v61, v62, v63) = (v1, 0u32, v55);
			'l3: loop {
				'b9: {
					v64 = any(&v61);
					if v64 {
						v73 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v61);
						v75 = clt_r(splat(v62 as u32), v73);
						v76 = and_r(v61, v75);
						v77 = any(&v76);
						if v77 {
							v80 = i07c2a87dc93d7ad2(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v76, a0, a1, a2, a3, a4, a5, a6, a7, a8, v62);
							v81 = v80;
							v85 = bsl_r(v76, mul_r(eor_r(v63, (lo::<2, 4>(v81))), splat(2246822519u32 as u32)), v63);
							v90 = bsl_r(v76, mul_r(eor_r(v85, (lo::<2, 4>(shr64(v81, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v63);
							if v77 {
								v93 = v62.wrapping_add(1u32);
								(v61, v62, v63) = (v76, v93, v90);
								continue 'l3;
							} else {
								v66 = v90;
								break 'b9;
							}
						} else {
							v66 = v63;
							break 'b9;
						}
					} else {
						v66 = v63;
						break 'b9;
					}
				}
				v68 = eor_r(v66, R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
				v59 = v68;
				break 'b4;
			}
		} else {
			v57 = i164dc861e99f8feb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v19, v23, v28, v33, v38, v43, v48, a7, a8, a9);
			v59 = v57;
			break 'b4;
		}
	}
	return v59;
}

/// `change_rows_header_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia2da0837d32b4e8c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = i8705ef85dd07be1f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i426fca0a437b39bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_place`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia2db0b622be991ba(cx: Cx) {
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
	i13318d1589fd5cf8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `scan_item`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia2df2a330df03921(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<2>, a4: R<2>) {
	let mut v4: R<2>;
	let mut v11: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: u64;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<4>;
	let mut v62: u32;
	let mut v63: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: R<4>;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<4>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v175: R<4>;
	let mut v176: R<4>;
	let mut v177: u64;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v185: R<4>;
	let mut v189: R<4>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v206: R<4>;
	let mut v210: R<4>;
	'b3: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v22 = fla((cx.fp as u64).wrapping_add(1304), 32);
		{ let i = words2(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v24 = fla((cx.fp as u64).wrapping_add(1305), 32);
		{ let i = words2(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v26 = fla((cx.fp as u64).wrapping_add(1308), 32);
		{ let i = words2(iota(0)); stj_u32(v4, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v29 = clt_r(a4, a3);
		v30 = and_r(v4, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla((cx.fp as u64).wrapping_add(1280), 32);
			v35 = lda_u64(add64(a0, splat64(24u64 as u64)), v30);
			v36 = fla((cx.fp as u64).wrapping_add(2304), 24);
			v37 = (l64(v35)[first(&v30) & 7] as u64);
			i4898f4bb57a674e2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v30, v37, a4);
			v39 = fla((cx.fp as u64).wrapping_add(11264), 24);
			cpyb((cx.fp as u64).wrapping_add(2304), (cx.fp as u64).wrapping_add(11264), &v30, 24);
			cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(2304), iota(0), 24), &v30, 24);
			v42 = fla((cx.fp as u64).wrapping_add(7680), 32);
			cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v30, 32);
			v46 = v30;
			break 'b3;
		} else {
			v46 = v11;
			break 'b3;
		}
	}
	v47 = bic_r(v4, v46);
	v48 = any(&v47);
	if v48 {
		'b8: {
			v50 = sub_r(a4, a3);
			v52 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v54 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v56 = ceq_r(v50, splat(0u32 as u32));
			v57 = and_r(v47, v56);
			v58 = any(&v57);
			if v58 {
				v61 = fla((cx.fp as u64).wrapping_add(1280), 32);
				v62 = 328u32.wrapping_add(v52);
				v63 = fla((cx.fp as u64).wrapping_add(9472), 24);
				zrob((cx.fp as u64).wrapping_add(9472), &v57, 24);
				{ let i = words2(iota(0)); stj_u64(v57, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v66 = fla((cx.fp as u64).wrapping_add(9480), 24);
				{ let i = words2(iota(0)); stj_u32(v57, splat(328u32 as u32), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v68 = fla((cx.fp as u64).wrapping_add(9484), 24);
				{ let i = words2(iota(0)); stj_u32(v57, splat(v62 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v70 = fla((cx.fp as u64).wrapping_add(9488), 24);
				{ let i = words2(iota(0)); stj_u8(v57, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v72 = fla((cx.fp as u64).wrapping_add(10240), 24);
				cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(9472), &v57, 24);
				v74 = fla((cx.fp as u64).wrapping_add(2816), 24);
				cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(10240), &v57, 24);
				cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(2816), iota(0), 24), &v57, 24);
				{ let i = words2(iota(0)); stj_u32(v57, splat(320u32 as u32), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v78 = fla((cx.fp as u64).wrapping_add(7680), 32);
				cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v57, 32);
				v80 = orr_r(v46, v57);
				v83 = v80;
				break 'b8;
			} else {
				v83 = v46;
				break 'b8;
			}
		}
		v84 = bic_r(v47, v83);
		v85 = any(&v84);
		if v85 {
			'b13: {
				v88 = ceq_r(v50, splat(1u32 as u32));
				v89 = and_r(v84, v88);
				v90 = any(&v89);
				if v90 {
					v93 = fla((cx.fp as u64).wrapping_add(1280), 32);
					v94 = 328u32.wrapping_add(v52);
					v95 = v94.wrapping_add(v54);
					v96 = fla((cx.fp as u64).wrapping_add(9472), 24);
					zrob((cx.fp as u64).wrapping_add(9472), &v89, 24);
					{ let i = words2(iota(0)); stj_u64(v89, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v99 = fla((cx.fp as u64).wrapping_add(9480), 24);
					{ let i = words2(iota(0)); stj_u32(v89, splat(v94 as u32), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v101 = fla((cx.fp as u64).wrapping_add(9484), 24);
					{ let i = words2(iota(0)); stj_u32(v89, splat(v95 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v103 = fla((cx.fp as u64).wrapping_add(9488), 24);
					{ let i = words2(iota(0)); stj_u8(v89, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v105 = fla((cx.fp as u64).wrapping_add(10240), 24);
					cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(9472), &v89, 24);
					v107 = fla((cx.fp as u64).wrapping_add(2816), 24);
					cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(10240), &v89, 24);
					cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(2816), iota(0), 24), &v89, 24);
					{ let i = words2(iota(0)); stj_u32(v89, splat(324u32 as u32), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v111 = fla((cx.fp as u64).wrapping_add(7680), 32);
					cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v89, 32);
					v113 = orr_r(v83, v89);
					v116 = v113;
					break 'b13;
				} else {
					v116 = v83;
					break 'b13;
				}
			}
			v117 = bic_r(v84, v116);
			v118 = any(&v117);
			if v118 {
				'b18: {
					v120 = sub_r(v50, splat(2u32 as u32));
					v121 = R(core::array::from_fn(|r| vshlq_u32(v120.0[r], vdupq_n_s32(-1))));
					v123 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v121));
					v124 = and_r(v120, splat(1));
					v126 = add_r(v123, mul_r(splat(4u32 as u32), v124));
					v129 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v117, v126), 1);
					v130 = ceq_r(v124, splat(1u32 as u32));
					v131 = v130;
					v132 = bic_r(v117, v131);
					{ let i = words2(iota(0)); stj_u32(v117, add_r(v123, bsl_r(v132, splat(0u32 as u32), splat(4u32 as u32))), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v136 = ceq_r(v129, splat(4294967295u32 as u32));
					v137 = and_r(v136, splat(1));
					{ let i = words2(iota(0)); stj_u8(v117, and_r(cne_r(bsl_r(v132, and_r(orr_r(v136, ceq_r(v129, splat(4294967294u32 as u32))), splat(1)), v137), R([vdupq_n_u32(0); 2])), splat(1)), |j| (((cx.fp as u64).wrapping_add(1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v144 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1304)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
					v146 = ceq_r(v144, R([vdupq_n_u32(0); 2]));
					v147 = and_r(v117, v146);
					v148 = any(&v147);
					if v148 {
						v151 = fla((cx.fp as u64).wrapping_add(1280), 32);
						v152 = fla((cx.fp as u64).wrapping_add(9472), 24);
						zrob((cx.fp as u64).wrapping_add(9472), &v147, 24);
						{ let i = words2(iota(0)); stj_u64(v147, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v155 = fla((cx.fp as u64).wrapping_add(9480), 24);
						{ let i = words2(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v157 = fla((cx.fp as u64).wrapping_add(9484), 24);
						{ let i = words2(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v159 = fla((cx.fp as u64).wrapping_add(9488), 24);
						{ let i = words2(iota(0)); stj_u8(v147, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v161 = fla((cx.fp as u64).wrapping_add(10240), 24);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(9472), &v147, 24);
						v163 = fla((cx.fp as u64).wrapping_add(3840), 24);
						cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(10240), &v147, 24);
						cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(3840), iota(0), 24), &v147, 24);
						v166 = fla((cx.fp as u64).wrapping_add(7680), 32);
						cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v147, 32);
						v168 = orr_r(v116, v147);
						v171 = v168;
						break 'b18;
					} else {
						v171 = v116;
						break 'b18;
					}
				}
				v172 = bic_r(v117, v171);
				v173 = any(&v172);
				if v173 {
					'b23: {
						v175 = fla((cx.fp as u64).wrapping_add(3840), 56);
						v176 = fla((cx.fp as u64).wrapping_add(5632), 56);
						v177 = (l64(a0)[first(&v172) & 7] as u64);
						v179 = eq64(a0, splat64(v177 as u64));
						v180 = bic_r(v172, v179);
						v181 = any(&v180);
						if v181 {
							i802bfacec24fa1eb(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v172, a0, v121);
							v185 = fla((cx.fp as u64).wrapping_add(12288), 56);
							cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(12288), &v172, 56);
							break 'b23;
						} else {
							ic013545d444da3f5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v172, v177, v121);
							v189 = fla((cx.fp as u64).wrapping_add(12288), 56);
							cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(12288), &v172, 56);
							break 'b23;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(5632), &v172, 56);
					v193 = and_r(v172, v131);
					v194 = bic_r(v172, v131);
					v195 = fla((cx.fp as u64).wrapping_add(3890), 56);
					v196 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v197 = and_r(v196, splat(1));
					v198 = fla((cx.fp as u64).wrapping_add(3888), 56);
					v199 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					{ let i = words2(iota(0)); stj_u8(v172, and_r(cne_r(bsl_r(v194, and_r(v199, splat(1)), v197), R([vdupq_n_u32(0); 2])), splat(1)), |j| (((cx.fp as u64).wrapping_add(1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u8(v172, and_r(orr_r(v130, v136), splat(1)), |j| (((cx.fp as u64).wrapping_add(1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v206 = fla((cx.fp as u64).wrapping_add(1280), 32);
					cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), l64(bsl_w(v194, v175, add64(v175, splat64(24u64 as u64)))), &v172, 24);
					v210 = fla((cx.fp as u64).wrapping_add(7680), 32);
					cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v172, 32);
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

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia3287c94a5e5b0e5(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	v0 = k;
	v5 = i9fd98015540eb686(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla((cx.fp as u64).wrapping_add(6400), 80);
	ieacd5a3a946e6f12(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla((cx.fp as u64).wrapping_add(18432), 80);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v0, 80);
	v10 = i95cceb10df90a8ce(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, a2, splat(a3 as u32));
	return v10;
}

/// `ch_reads_from`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia3d6f8f4a6a2c373(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v33: u32;
	let mut v23: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v51: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v53: u32;
	'b4: {
		v0 = k;
		v15 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v15)) {
			(v18, v19) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v23 = a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v18))));
					v27 = (((a0.wrapping_add(((v23.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v30 = (((a0.wrapping_add(((v23 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 == 2u32)) {
						if ((((v27 & 255u32)) == a2)) {
							'b14: {
								if ((a3 != 0u32)) {
									v51 = v18;
									break 'b14;
								} else {
									v49 = (v27.wrapping_shr(16u32 as u32) & 255u32);
									v51 = v49;
									break 'b14;
								}
							}
							v53 = (v19 | 1u32.wrapping_shl(v51 as u32));
							v44 = v53;
							break 'b9;
						} else {
							v44 = v19;
							break 'b9;
						}
					} else {
						v44 = v19;
						break 'b9;
					}
				}
				v45 = any(&v0);
				if v45 {
					v55 = v18.wrapping_add(1u32);
					if v45 {
						if ((v55 < v15)) {
							(v18, v19) = (v55, v44);
							continue 'l3;
						} else {
							v33 = v44;
							break 'b4;
						}
					} else {
						v33 = v44;
						break 'b4;
					}
				} else {
					v33 = v44;
					break 'b4;
				}
			}
		} else {
			v33 = 0u32;
			break 'b4;
		}
	}
	return v33;
}

/// `house_adds`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia3e339e0f286ad6a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v12: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v48: R<2>;
	let mut v96: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v60: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v66: i64;
	let mut v69: R<2>;
	let mut v72: R<4>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v91: u32;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v103: u64;
	let mut v109: i32;
	let mut v110: bool;
	let mut v111: bool;
	let mut v83: u32;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v178: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v192: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v203: R<4>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v141: i64;
	let mut v143: R<2>;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v148: R<4>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v167: u32;
	let mut v213: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v159: u32;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: u32;
	let mut v235: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v246: R<4>;
	let mut v247: u32;
	let mut v248: R<2>;
	let mut v251: R<4>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v270: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v262: u32;
	v4 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v19 = false;
	(v22, v23, v24, v25) = (v4, 0u32, v12, splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v34 = clt_r(splat(v23 as u32), a5);
				v35 = and_r(v22, v34);
				v36 = any(&v35);
				if v36 {
					'b12: {
						if v36 {
							(v41, v42, v43) = (v35, splat(if true { u32::MAX } else { 0 }), 0u32);
							'l11: loop {
								'b23: {
									v44 = v42;
									v45 = and_r(v41, v44);
									v46 = any(&v45);
									if v46 {
										v60 = 320u32.wrapping_add(40u32.wrapping_mul(v23));
										v61 = 8u32.wrapping_mul(v43);
										v65 = (((a1.wrapping_add(((v60.wrapping_add(v61) as u64))) as u64)) as *const u64).read_unaligned();
										v66 = (v65 as i64);
										v69 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v61 as u32));
										v72 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v45, v69), 1);
										v75 = bsl_r(v45, eq64(splat64(v66 as u64), v72), v42);
										v78 = v75;
										break 'b23;
									} else {
										v78 = v42;
										break 'b23;
									}
								}
								v79 = bsl_r(v41, v78, v42);
								v80 = bic_r(v41, v24);
								v81 = any(&v80);
								if v81 {
									v83 = v43.wrapping_add(1u32);
									if v81 {
										if ((v83 < 4u32)) {
											(v41, v42, v43) = (v80, v79, v83);
											continue 'l11;
										} else {
											v48 = v79;
											break 'b12;
										}
									} else {
										v48 = v79;
										break 'b12;
									}
								} else {
									v48 = v79;
									break 'b12;
								}
							}
						} else {
							v48 = splat(if true { u32::MAX } else { 0 });
							break 'b12;
						}
					}
					v49 = bic_r(v35, v24);
					v50 = v48;
					v51 = and_r(v49, v50);
					v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v25);
					v53 = orr_r(v24, v51);
					v54 = bic_r(v35, v53);
					v55 = any(&v54);
					if v55 {
						v91 = v23.wrapping_add(1u32);
						(v22, v23, v24, v25) = (v54, v91, v53, v52);
						continue 'l1;
					} else {
						(v28, v29) = (v53, v52);
						break 'b6;
					}
				} else {
					(v28, v29) = (v24, v25);
					break 'b6;
				}
			} else {
				(v28, v29) = (v24, v25);
				break 'b6;
			}
		}
		'b15: {
			v30 = bic_r(v4, v28);
			v31 = any(&v30);
			if v31 {
				'b22: {
					if v31 {
						if ((0u32 < a3)) {
							(v98, v99, v100, v101) = (v30, 0u32, v28, v29);
							'l24: loop {
								'b36: {
									v103 = (((base_on(&v98, (a2.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
									v109 = (((base_on(&v98, (a2.wrapping_add(((v103.wrapping_add(((4u32.wrapping_mul(v99) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
									v110 = (v109 > (0i64 as i32));
									v111 = any(&v98);
									if v111 {
										(v123, v124, v125) = (v98, splat(if v110 { u32::MAX } else { 0 }), 0u32);
										'l35: loop {
											'b46: {
												v126 = v124;
												v127 = and_r(v123, v126);
												v128 = any(&v127);
												if v128 {
													v141 = i18577e7749d1742a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v127, a2, v99, v125);
													v143 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v144 = 8u32.wrapping_mul(v125);
													v145 = add_r(v143, splat(v144 as u32));
													v148 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v127, v145), 1);
													v151 = bsl_r(v127, eq64(splat64(v141 as u64), v148), v124);
													v154 = v151;
													break 'b46;
												} else {
													v154 = v124;
													break 'b46;
												}
											}
											v155 = bsl_r(v123, v154, v124);
											v156 = bic_r(v123, v100);
											v157 = any(&v156);
											if v157 {
												v159 = v125.wrapping_add(1u32);
												if v157 {
													if ((v159 < 4u32)) {
														(v123, v124, v125) = (v156, v155, v159);
														continue 'l35;
													} else {
														v130 = v155;
														break 'b36;
													}
												} else {
													v130 = v155;
													break 'b36;
												}
											} else {
												v130 = v155;
												break 'b36;
											}
										}
									} else {
										v130 = splat(if v110 { u32::MAX } else { 0 });
										break 'b36;
									}
								}
								v131 = bic_r(v98, v100);
								v132 = v130;
								v133 = and_r(v131, v132);
								v134 = bsl_r(v133, splat(if false { u32::MAX } else { 0 }), v101);
								v135 = orr_r(v100, v133);
								v136 = bic_r(v98, v135);
								v137 = any(&v136);
								if v137 {
									v167 = v99.wrapping_add(1u32);
									if v137 {
										if ((v167 < a3)) {
											(v98, v99, v100, v101) = (v136, v167, v135, v134);
											continue 'l24;
										} else {
											(v113, v114) = (v135, v134);
											break 'b22;
										}
									} else {
										(v113, v114) = (v135, v134);
										break 'b22;
									}
								} else {
									(v113, v114) = (v135, v134);
									break 'b22;
								}
							}
						} else {
							(v113, v114) = (v28, v29);
							break 'b22;
						}
					} else {
						(v113, v114) = (v28, v29);
						break 'b22;
					}
				}
				v115 = bic_r(v30, v113);
				v116 = any(&v115);
				if v116 {
					if ((a4 == 4294967295u32)) {
						v178 = bsl_r(v115, splat(if true { u32::MAX } else { 0 }), v114);
						v96 = v178;
						break 'b15;
					} else {
						if v116 {
							v181 = fla((cx.fp as u64).wrapping_add(6912), 368);
							v183 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
							v184 = add_r(v183, splat(0u32 as u32));
							v187 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v115, v184), 1);
							v188 = v187;
							v189 = fla((cx.fp as u64).wrapping_add(38144), 368);
							v190 = fla((cx.fp as u64).wrapping_add(49920), 368);
							id528aef835c229bf(Cx { fp: cx.fp.wrapping_add(73728), ..cx }, v115, a0, splat(a4 as u32));
							v192 = fla((cx.fp as u64).wrapping_add(91648), 368);
							cpyb((cx.fp as u64).wrapping_add(49920), (cx.fp as u64).wrapping_add(91648), &v115, 368);
							cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(49920), &v115, 368);
							v195 = fla((cx.fp as u64).wrapping_add(38448), 368);
							{ let i = words2(iota(0)); stj_u32(v115, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(38448)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
							v197 = fla((cx.fp as u64).wrapping_add(38424), 368);
							{ let i = words2(iota(0)); stj_u64(v115, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(38424)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
							v199 = fla((cx.fp as u64).wrapping_add(38408), 368);
							{ let i = words2(iota(0)); stj_u64(v115, v188, |j| (((cx.fp as u64).wrapping_add(38408)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
							v201 = fla((cx.fp as u64).wrapping_add(61952), 368);
							cpyb((cx.fp as u64).wrapping_add(61952), (cx.fp as u64).wrapping_add(38144), &v115, 368);
							v203 = fla((cx.fp as u64).wrapping_add(18688), 368);
							cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(61952), &v115, 368);
							cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(18688), &v115, 368);
							v206 = ic26ca851fb1a8d55(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v115, v181);
							(v209, v210, v211, v212) = (v115, v206, v113, v114);
							'l45: loop {
								'b57: {
									v213 = any(&v209);
									if v213 {
										v221 = cne_r(v210, splat(4294967295u32 as u32));
										v222 = and_r(v209, v221);
										v223 = any(&v222);
										if v223 {
											'b65: {
												if v223 {
													(v228, v229, v230) = (v222, splat(if true { u32::MAX } else { 0 }), 1u32);
													'l64: loop {
														'b70: {
															v231 = v229;
															v232 = and_r(v228, v231);
															v233 = any(&v232);
															if v233 {
																v246 = i92de5c226d2c3e33(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v232, a0, a4, v210, v230);
																v247 = 8u32.wrapping_mul(v230);
																v248 = add_r(v183, splat(v247 as u32));
																v251 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v232, v248), 1);
																v254 = bsl_r(v232, eq64(v246, v251), v229);
																v257 = v254;
																break 'b70;
															} else {
																v257 = v229;
																break 'b70;
															}
														}
														v258 = bsl_r(v228, v257, v229);
														v259 = bic_r(v228, v211);
														v260 = any(&v259);
														if v260 {
															v262 = v230.wrapping_add(1u32);
															if v260 {
																if ((v262 < 4u32)) {
																	(v228, v229, v230) = (v259, v258, v262);
																	continue 'l64;
																} else {
																	v235 = v258;
																	break 'b65;
																}
															} else {
																v235 = v258;
																break 'b65;
															}
														} else {
															v235 = v258;
															break 'b65;
														}
													}
												} else {
													v235 = splat(if true { u32::MAX } else { 0 });
													break 'b65;
												}
											}
											v236 = bic_r(v222, v211);
											v237 = v235;
											v238 = and_r(v236, v237);
											v239 = bsl_r(v238, splat(if false { u32::MAX } else { 0 }), v212);
											v240 = orr_r(v211, v238);
											v241 = bic_r(v222, v240);
											v242 = any(&v241);
											if v242 {
												v270 = ic26ca851fb1a8d55(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v241, v181);
												(v209, v210, v211, v212) = (v241, v270, v240, v239);
												continue 'l45;
											} else {
												(v215, v216) = (v240, v239);
												break 'b57;
											}
										} else {
											(v215, v216) = (v211, v212);
											break 'b57;
										}
									} else {
										(v215, v216) = (v211, v212);
										break 'b57;
									}
								}
								v217 = bic_r(v115, v215);
								v218 = bsl_r(v217, splat(if true { u32::MAX } else { 0 }), v216);
								v96 = v218;
								break 'b15;
							}
						} else {
							v96 = v114;
							break 'b15;
						}
					}
				} else {
					v96 = v114;
					break 'b15;
				}
			} else {
				v96 = v29;
				break 'b15;
			}
		}
		return v96;
	}
}

/// `wv_writer`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia4049ce2aad9c819(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<2>;
	let mut v17: u32;
	let mut v24: u32;
	let mut v31: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v33: bool;
	let mut v36: bool;
	let mut v38: bool;
	let mut v41: bool;
	let mut v43: bool;
	let mut v46: bool;
	'b3: {
		v2 = k;
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_mul(a3).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v24 != 1610612737u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			'b6: {
				v28 = ibfd476afebdd83fc(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, a3, a4, a5);
				v29 = (v28 != 4294967295u32);
				if v29 {
					v33 = (v28 != 4294967294u32);
					v36 = v33;
					break 'b6;
				} else {
					v36 = v29;
					break 'b6;
				}
			}
			'b9: {
				if v36 {
					v38 = (v28 != 4294967293u32);
					v41 = v38;
					break 'b9;
				} else {
					v41 = v36;
					break 'b9;
				}
			}
			'b12: {
				if v41 {
					v43 = (v28 != 4294967292u32);
					v46 = v43;
					break 'b12;
				} else {
					v46 = v41;
					break 'b12;
				}
			}
			if v46 {
				v31 = v28;
				break 'b3;
			} else {
				v31 = 4294967295u32;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `runs_set`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia432172a4a183ed8(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>) {
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v34: bool;
	let mut v40: R<4>;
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
			sta_u64(add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v22, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v34 = any(&v23);
	if v34 {
		v40 = add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]))));
		sta_u32(v40, v23, (lo::<2, 4>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `square_map_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia471ee7e7bf122ec(cx: Cx) {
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
	ia1917e3f64a3acf0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_gate_lowest_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia47778a4b3e1d04c(cx: Cx) {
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
	ic975bf418a9f0d39(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia47dba42cac72465(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v30: u32;
	let mut v32: u64;
	'b3: {
		v1 = k;
		v10 = (((a1 as u64)) as *const u64).read_unaligned();
		v12 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = (cx.fp as u64).wrapping_add(12544);
		v16 = (cx.fp as u64).wrapping_add(24064);
		id7e3ba4c1fb88747(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v1, a0, a2);
		v18 = (cx.fp as u64).wrapping_add(61440);
		core::ptr::copy((v18 as u64) as *const u8, (v16 as u64) as *mut u8, 248);
		core::ptr::copy((v16 as u64) as *const u8, (v15 as u64) as *mut u8, 248);
		v21 = v15.wrapping_add(248u64);
		core::ptr::copy((a3 as u64) as *const u8, (v21 as u64) as *mut u8, 104);
		v23 = (cx.fp as u64).wrapping_add(12896);
		v25 = (((v10.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0u32)) {
			v30 = v14;
			break 'b3;
		} else {
			v30 = v12;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v30);
	v32 = (cx.fp as u64).wrapping_add(32256);
	core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 360);
	return ;
}

/// `member_kill`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia4af6cb39aeaeecb(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: u64;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v98: R<4>;
	let mut v102: R<4>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v129: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v130: bool;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v132: R<2>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v159: u32;
	let mut v162: R<2>;
	'b5: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v18 = (l64(a0)[first(&v3) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a1)[first(&v3) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v30 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v3), R([vdupq_n_u32(0); 2]));
				v32 = ceq_r(v30, R([vdupq_n_u32(0); 2]));
				v33 = and_r(v3, v32);
				v34 = any(&v33);
				if v34 {
					v40 = add64(a1, splat64(16u64 as u64));
					v41 = lda_u64(v40, v33);
					v42 = lda_u64(v40, v33);
					v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v33);
					v46 = i28719c626e5b1e47(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v33, v41, 0u32, add_r(v44, a2), splat(1u32 as u32), 0u64);
					v48 = lo::<2, 4>(v46);
					(v51, v52) = (v33, v48);
					break 'b6;
				} else {
					(v51, v52) = (v7, splat(v10 as u32));
					break 'b6;
				}
			}
			v53 = bic_r(v3, v51);
			v54 = any(&v53);
			if v54 {
				'b11: {
					v56 = lda_u64(a1, v53);
					v57 = i23277b11216072b4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v53, v56, a2);
					v58 = ceq_r(v57, R([vdupq_n_u32(0); 2]));
					v59 = v58;
					v60 = bic_r(v53, v59);
					v61 = any(&v60);
					if v61 {
						v64 = lda_u64(a1, v60);
						v65 = i053100c8bd2ec662(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v60, v64, a2);
						v67 = bsl_r(v60, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v65.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v58);
						v70 = v67;
						break 'b11;
					} else {
						v70 = v58;
						break 'b11;
					}
				}
				v71 = v70;
				v72 = and_r(v53, v71);
				v73 = bsl_r(v72, splat(4294967295u32 as u32), v52);
				v74 = orr_r(v51, v72);
				v75 = bic_r(v53, v74);
				v76 = any(&v75);
				if v76 {
					'b16: {
						v78 = fla((cx.fp as u64).wrapping_add(8448), 368);
						v80 = lda_u32(add64(a1, splat64(52u64 as u64)), v75);
						v81 = lda_u64(a1, v75);
						v82 = add64(a1, splat64(56u64 as u64));
						v83 = lda_u32(v82, v75);
						v84 = fla((cx.fp as u64).wrapping_add(20224), 368);
						v85 = (l64(a0)[first(&v75) & 7] as u64);
						v87 = eq64(a0, splat64(v85 as u64));
						v88 = bic_r(v75, v87);
						v89 = (l64(v81)[first(&v75) & 7] as u64);
						v91 = eq64(v81, splat64(v89 as u64));
						v92 = bic_r(v75, v91);
						v93 = orr_r(v88, v92);
						v94 = any(&v93);
						if v94 {
							idc4f8f35248c59ac(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v75, a0, v80, v81, a2, v83);
							v98 = fla((cx.fp as u64).wrapping_add(52224), 368);
							cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(52224), &v75, 368);
							break 'b16;
						} else {
							i25c0f3a6708a2560(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v75, v85, v80, v89, a2, v83);
							v102 = fla((cx.fp as u64).wrapping_add(52224), 368);
							cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(52224), &v75, 368);
							break 'b16;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(20224), &v75, 368);
					v106 = ic26ca851fb1a8d55(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v75, v78);
					(v108, v109, v110, v111) = (v75, v106, v74, v73);
					'l17: loop {
						'b22: {
							v112 = any(&v108);
							if v112 {
								v120 = cne_r(v109, splat(4294967295u32 as u32));
								v121 = and_r(v108, v120);
								v122 = any(&v121);
								if v122 {
									(v127, v128, v129) = (v121, 0u32, splat(if true { u32::MAX } else { 0 }));
									'l23: loop {
										'b28: {
											v130 = any(&v127);
											if v130 {
												v141 = lda_u32(v82, v127);
												v144 = and_r(clt_r(splat(v128 as u32), v141), v129);
												v145 = and_r(v127, v144);
												v146 = any(&v145);
												if v146 {
													v150 = i95cceb10df90a8ce(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v145, add64(v78, splat64(184u64 as u64)), v109, splat(v128 as u32));
													v151 = lda_u64(a1, v145);
													v152 = ib5efc646a79094d7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v145, v151, a2, splat(v128 as u32));
													v154 = bsl_r(v145, eq64(v150, v152), v129);
													v155 = bic_r(v145, v110);
													v156 = any(&v155);
													if v156 {
														v159 = v128.wrapping_add(1u32);
														(v127, v128, v129) = (v155, v159, v154);
														continue 'l23;
													} else {
														v132 = v154;
														break 'b28;
													}
												} else {
													v132 = v129;
													break 'b28;
												}
											} else {
												v132 = v129;
												break 'b28;
											}
										}
										v133 = bic_r(v121, v110);
										v134 = v132;
										v135 = and_r(v133, v134);
										v136 = bsl_r(v135, v109, v111);
										v137 = orr_r(v110, v135);
										v138 = bic_r(v121, v137);
										v139 = any(&v138);
										if v139 {
											v162 = ic26ca851fb1a8d55(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v138, v78);
											(v108, v109, v110, v111) = (v138, v162, v137, v136);
											continue 'l17;
										} else {
											(v114, v115) = (v137, v136);
											break 'b22;
										}
									}
								} else {
									(v114, v115) = (v110, v111);
									break 'b22;
								}
							} else {
								(v114, v115) = (v110, v111);
								break 'b22;
							}
						}
						v116 = bic_r(v75, v114);
						v117 = bsl_r(v116, splat(4294967295u32 as u32), v115);
						v38 = v117;
						break 'b5;
					}
				} else {
					v38 = v73;
					break 'b5;
				}
			} else {
				v38 = v52;
				break 'b5;
			}
		} else {
			v36 = i247c77c10e6898f5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, v22, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

