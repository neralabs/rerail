//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_px_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea5ffe4e6fc38052(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> bool {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v15: bool;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v21: u32;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v37: R<1>;
	let mut v53: bool;
	let mut v56: bool;
	let mut v59: bool;
	let mut v42: u32;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v45: u32;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v91: u32;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: u32;
	let mut v74: bool;
	let mut v77: bool;
	let mut v80: bool;
	let mut v86: bool;
	let mut v84: bool;
	let mut v87: bool;
	'b4: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		if ((0u32 <= a3)) {
			(v18, v19, v20) = (0u32, v11, v15);
			'l3: loop {
				'b9: {
					v21 = i267213f868883183(cx, fp.wrapping_add(3072), v3, a0, v18);
					v23 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v28 = (((a0.wrapping_add(((v23.wrapping_add(4u32.wrapping_mul(v21)) as u64))) as u64)) as *const u32).read_unaligned();
					v32 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					v33 = (1u32 < v32);
					if v33 {
						v53 = (v18 < a3);
						if v53 {
							v56 = v53;
							break 'b9;
						} else {
							v59 = (1u32 < a4);
							v56 = v59;
							break 'b9;
						}
					} else {
						v56 = v33;
						break 'b9;
					}
				}
				'b13: {
					if v56 {
						(v42, v43, v44) = (1u32, v19, v20);
						'l12: loop {
							'b18: {
								v45 = i459faa0540fee60d(cx, fp.wrapping_add(3072), v3, a0, a1, a2, v18, v42);
								if ((v45 == a5)) {
									v63 = orr_r(v43, v3);
									(v66, v67) = (v63, false);
									break 'b18;
								} else {
									(v66, v67) = (v43, v44);
									break 'b18;
								}
							}
							v68 = bic_r(v3, v66);
							v69 = any(&v68);
							if v69 {
								v71 = v42.wrapping_add(1u32);
								if v69 {
									'b31: {
										v74 = (v71 < v32);
										if v74 {
											'b32: {
												v77 = (v18 < a3);
												if v77 {
													v86 = v77;
													break 'b32;
												} else {
													v84 = if any(&v68) { ((v71 < a4)) } else { v77 };
													v86 = v84;
													break 'b32;
												}
											}
											v87 = if any(&v68) { v86 } else { v74 };
											v80 = v87;
											break 'b31;
										} else {
											v80 = v74;
											break 'b31;
										}
									}
									if v80 {
										(v42, v43, v44) = (v71, v66, v67);
										continue 'l12;
									} else {
										(v48, v49) = (v66, v67);
										break 'b13;
									}
								} else {
									(v48, v49) = (v66, v67);
									break 'b13;
								}
							} else {
								(v48, v49) = (v66, v67);
								break 'b13;
							}
						}
					} else {
						(v48, v49) = (v19, v20);
						break 'b13;
					}
				}
				v50 = bic_r(v3, v48);
				v51 = any(&v50);
				if v51 {
					v91 = v18.wrapping_add(1u32);
					if v51 {
						if ((v91 <= a3)) {
							(v18, v19, v20) = (v91, v48, v49);
							continue 'l3;
						} else {
							(v35, v36) = (v48, v49);
							break 'b4;
						}
					} else {
						(v35, v36) = (v48, v49);
						break 'b4;
					}
				} else {
					(v35, v36) = (v48, v49);
					break 'b4;
				}
			}
		} else {
			(v35, v36) = (v11, v15);
			break 'b4;
		}
	}
	v37 = bic_r(v3, v35);
	return (if any(&v37) { true } else { v36 });
}

/// `merge_enckeys`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea900d9a6972b6f2(cx: Cx) {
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
	i7e0e7c5ef9018d11(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `layer_kills`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieac51729e795f9c6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64, a2: u32) -> bool {
	let mut v3: R<1>;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v38: bool;
	let mut v27: u32;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v43: u32;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v71: u64;
	let mut v74: bool;
	let mut v54: u64;
	let mut v59: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: bool;
	'b3: {
		v3 = k;
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v22 = i4c5a668cbd92c247(cx, fp.wrapping_add(5120), v3, a0, a1);
		if ((v22 == 4294967295u32)) {
			v38 = false;
			break 'b3;
		} else {
			'b7: {
				v27 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v28 = i1693462925f426ae(cx, fp.wrapping_add(6656), v3, v19, 0u32, v22, 5u32, 0u64);
				v31 = v27.wrapping_add(((((v28 as i64)) as u32)));
				v32 = i1693462925f426ae(cx, fp.wrapping_add(6656), v3, v19, 0u32, v22, 3u32, 0u64);
				v35 = v31.wrapping_add(((((v32 as i64)) as u32)));
				if ((v31 < v35)) {
					(v40, v41) = (v31, v35);
					'l6: loop {
						'b12: {
							v43 = v40.wrapping_add(v41).checked_div(2u32).unwrap_or(0);
							if ((v21 != 0u64)) {
								{ let b = bits(&v3); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v21 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
								break 'b12;
							} else {
								break 'b12;
							}
						}
						'b15: {
							v54 = i1693462925f426ae(cx, fp.wrapping_add(6656), v3, v17, 0u32, v43, 1u32, 0u64);
							if ((((((v54 as i64)) as u32)) < a2)) {
								v59 = v43.wrapping_add(1u32);
								(v62, v63) = (v59, v41);
								break 'b15;
							} else {
								(v62, v63) = (v40, v43);
								break 'b15;
							}
						}
						v64 = any(&v3);
						if v64 {
							if ((v62 < v63)) {
								(v40, v41) = (v62, v63);
								continue 'l6;
							} else {
								v46 = v62;
								break 'b7;
							}
						} else {
							v46 = v62;
							break 'b7;
						}
					}
				} else {
					v46 = v31;
					break 'b7;
				}
			}
			v47 = (v46 < v35);
			if v47 {
				v71 = i1693462925f426ae(cx, fp.wrapping_add(6656), v3, v17, 0u32, v46, 1u32, 0u64);
				v74 = (((((v71 as i64)) as u32)) == a2);
				v38 = v74;
				break 'b3;
			} else {
				v38 = v47;
				break 'b3;
			}
		}
	}
	return v38;
}

/// `own_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iead389fbf0dfc55e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v23: u64;
	let mut v28: u32;
	let mut v29: i64;
	let mut v35: i64;
	let mut v32: u64;
	let mut v33: i64;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v13 != 0u32)) {
			v23 = a0.wrapping_add(32u64);
			v28 = (((v15.wrapping_add(((v17.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = icbe11c3a4c14afd7(cx, fp.wrapping_add(9216), v0, v23, v28, a2);
			v35 = v29;
			break 'b3;
		} else {
			v32 = i51da04c1034f8ae8(cx, fp.wrapping_add(10752), v0, v18, v20.wrapping_add(40u32), a1, a2);
			v33 = (v32 as i64);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `consolidate_passes`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb2227864c87e7ea(cx: Cx) {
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
	i03cfa0a5ed2ea199(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `member_kill`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb39edfc00e0012d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: u64;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: u64;
	let mut v98: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v129: R<1>;
	let mut v130: u32;
	let mut v131: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v132: bool;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v134: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v161: u32;
	let mut v164: R<1>;
	'b5: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v18 = (l64(a0)[first(&v3) & 15] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a1)[first(&v3) & 15] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v30 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v3), R([vdupq_n_u32(0); 1]));
				v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
				v33 = and_r(v3, v32);
				v34 = any(&v33);
				if v34 {
					v40 = add64(a1, splat64(16u64 as u64));
					v41 = lda_u64(v40, v33);
					v42 = lda_u64(v40, v33);
					v44 = lda_u32_o(add64(v42, splat64(8u64 as u64)), v33);
					v46 = i7dee85b540141b25(cx, fp.wrapping_add(34816), v33, v41, 0u32, add_r(v44, a2), splat(1u32 as u32), 0u64);
					v48 = lo::<1, 2>(v46);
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
					v57 = i6d9f54f1c1904298(cx, fp.wrapping_add(33280), v53, v56, a2);
					v58 = ceq_r(v57, R([vdupq_n_u32(0); 1]));
					v59 = v58;
					v60 = bic_r(v53, v59);
					v61 = any(&v60);
					if v61 {
						v64 = lda_u64(a1, v60);
						v65 = i7aa8d58de9051095(cx, fp.wrapping_add(33280), v60, v64, a2);
						v67 = bsl_r(v60, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v65.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v58);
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
						v78 = fla((fp as u64).wrapping_add(8448), 368);
						v80 = lda_u32(add64(a1, splat64(52u64 as u64)), v75);
						v81 = lda_u64(a1, v75);
						v82 = add64(a1, splat64(56u64 as u64));
						v83 = lda_u32(v82, v75);
						v84 = fla((fp as u64).wrapping_add(20224), 368);
						v85 = (l64(a0)[first(&v75) & 15] as u64);
						v87 = eq64(a0, splat64(v85 as u64));
						v88 = bic_r(v75, v87);
						v89 = (l64(v81)[first(&v75) & 15] as u64);
						v91 = eq64(v81, splat64(v89 as u64));
						v92 = bic_r(v75, v91);
						v93 = orr_r(v88, v92);
						v94 = any(&v93);
						if v94 {
							v97 = (fp as u64).wrapping_add(20224);
							v98 = (fp as u64).wrapping_add(52224);
							ibbfeca7a2497e134(cx, fp.wrapping_add(33280), v75, a0, v80, v81, a2, v83, v97.wrapping_sub(v98));
							break 'b16;
						} else {
							v102 = (fp as u64).wrapping_add(20224);
							v103 = (fp as u64).wrapping_add(52224);
							i64ee1a791574fc74(cx, fp.wrapping_add(33280), v75, v85, v80, v89, a2, v83, v102.wrapping_sub(v103));
							break 'b16;
						}
					}
					cpyb((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(20224), &v75, 368);
					v108 = ic972d4fdf4d330e0(cx, fp.wrapping_add(33280), v75, v78);
					(v110, v111, v112, v113) = (v75, v108, v74, v73);
					'l17: loop {
						'b22: {
							v114 = any(&v110);
							if v114 {
								v122 = cne_r(v111, splat(4294967295u32 as u32));
								v123 = and_r(v110, v122);
								v124 = any(&v123);
								if v124 {
									(v129, v130, v131) = (v123, 0u32, splat(if true { u32::MAX } else { 0 }));
									'l23: loop {
										'b28: {
											v132 = any(&v129);
											if v132 {
												v143 = lda_u32(v82, v129);
												v146 = and_r(clt_r(splat(v130 as u32), v143), v131);
												v147 = and_r(v129, v146);
												v148 = any(&v147);
												if v148 {
													v152 = i68e35512911ef231(cx, fp.wrapping_add(33280), v147, add64(v78, splat64(184u64 as u64)), v111, splat(v130 as u32));
													v153 = lda_u64(a1, v147);
													v154 = ibf86343aaae0c354(cx, fp.wrapping_add(33280), v147, v153, a2, splat(v130 as u32));
													v156 = bsl_r(v147, eq64(v152, v154), v131);
													v157 = bic_r(v147, v112);
													v158 = any(&v157);
													if v158 {
														v161 = v130.wrapping_add(1u32);
														(v129, v130, v131) = (v157, v161, v156);
														continue 'l23;
													} else {
														v134 = v156;
														break 'b28;
													}
												} else {
													v134 = v131;
													break 'b28;
												}
											} else {
												v134 = v131;
												break 'b28;
											}
										}
										v135 = bic_r(v123, v112);
										v136 = v134;
										v137 = and_r(v135, v136);
										v138 = bsl_r(v137, v111, v113);
										v139 = orr_r(v112, v137);
										v140 = bic_r(v123, v139);
										v141 = any(&v140);
										if v141 {
											v164 = ic972d4fdf4d330e0(cx, fp.wrapping_add(33280), v140, v78);
											(v110, v111, v112, v113) = (v140, v164, v139, v138);
											continue 'l17;
										} else {
											(v116, v117) = (v139, v138);
											break 'b22;
										}
									}
								} else {
									(v116, v117) = (v112, v113);
									break 'b22;
								}
							} else {
								(v116, v117) = (v112, v113);
								break 'b22;
							}
						}
						v118 = bic_r(v75, v116);
						v119 = bsl_r(v118, splat(4294967295u32 as u32), v117);
						v38 = v119;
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
			v36 = ibfbc0768db88835c(cx, fp.wrapping_add(0), v3, v18, v22, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `layer_kills_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb6d156634dc6044(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	'b5: {
		v1 = k;
		v6 = (l64(a0)[first(&v1) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v14 = v13;
			v15 = bic_r(v1, v14);
			v16 = any(&v15);
			if v16 {
				v22 = add64(a0, splat64(16u64 as u64));
				v23 = lda_u64(v22, v15);
				v24 = i9e5fb8471b081e7d(cx, fp.wrapping_add(3072), v15, v23);
				v25 = lda_u64(v22, v15);
				v27 = lda_u32_o(add64(v25, splat64(8u64 as u64)), v15);
				v29 = bsl_r(v15, sub_r(v24, v27), splat(0u32 as u32));
				v20 = v29;
				break 'b5;
			} else {
				v20 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v18 = ibdf787f1c8a321eb(cx, fp.wrapping_add(0), v1, v6);
			v20 = splat(v18 as u32);
			break 'b5;
		}
	}
	return v20;
}

/// `delta_runs_shape_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb7b9a293100fd50(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v29: u32;
	let mut v31: bool;
	let mut v35: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 810440018u32)) {
			v17 = 344u32;
			break 'b3;
		} else {
			v17 = 432u32;
			break 'b3;
		}
	}
	v18 = 128u32.checked_div(4u32).unwrap_or(0);
	if ((0u32 < v18)) {
		v21 = 0u32;
		'l6: loop {
			v22 = 4u32.wrapping_mul(v21);
			v25 = a0.wrapping_add(((344u32.wrapping_add(v22) as u64)));
			v29 = (((a1.wrapping_add(((v17.wrapping_add(v22) as u64))) as u64)) as *const u32).read_unaligned();
			(((v25 as u64)) as *mut u32).write_unaligned(v29);
			v31 = any(&v1);
			if v31 {
				v35 = v21.wrapping_add(1u32);
				if v31 {
					if ((v35 < v18)) {
						v21 = v35;
						continue 'l6;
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

/// `wave_source_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb7fdfa4c330caca(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v13: R<1>;
	let mut v56: u32;
	let mut v58: u64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v69: R<2>;
	let mut v70: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v104: u64;
	let mut v105: u32;
	let mut v106: u64;
	let mut v108: u32;
	let mut v109: u64;
	let mut v111: u32;
	let mut v113: u32;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v121: R<2>;
	let mut v122: u64;
	let mut v126: R<1>;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v183: u32;
	let mut v184: u64;
	let mut v187: u64;
	let mut v188: bool;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v198: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: R<1>;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v226: u32;
	let mut v227: u64;
	let mut v228: u32;
	let mut v229: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v267: R<1>;
	let mut v270: u32;
	let mut v271: u64;
	let mut v272: u64;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v295: u32;
	let mut v296: u64;
	let mut v297: u64;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v307: R<1>;
	v13 = k;
	v56 = 0u32;
	v58 = 0u64;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (fp as u64).wrapping_add(7936);
	v66 = (fp as u64).wrapping_add(44032);
	ic086693179f2f1dc(cx, fp.wrapping_add(27136), v13, v65.wrapping_sub(v66));
	v69 = fla((fp as u64).wrapping_add(7936), 176);
	v70 = (l64(v69)[first(&v13) & 15] as u64);
	core::ptr::copy((v70 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v72 = if762121b01fc084b(cx, fp.wrapping_add(27136), v13, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = id2ad57e00e046617(cx, fp.wrapping_add(27136), v13, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v63) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v104 = v80.wrapping_add(24u64);
			v105 = (((v104 as u64)) as *const u32).read_unaligned();
			v106 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v13, v65, v105);
			v108 = (((v80.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v109 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v13, v65, v108);
			v111 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v113 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v115 = (((v80.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v116 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v13, v65, v115);
			v117 = (fp as u64).wrapping_add(19712);
			v118 = (fp as u64).wrapping_add(30720);
			i27403fcc039bc34a(cx, fp.wrapping_add(27136), v13, v80, v106, v109, 8u32, v111, v113, v116, v117.wrapping_sub(v118));
			v121 = fla((fp as u64).wrapping_add(19712), 56);
			v122 = (l64(v121)[first(&v13) & 15] as u64);
			core::ptr::copy((v122 as u64) as *const u8, (v117 as u64) as *mut u8, 56);
			v126 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(16u32) as u32), a28);
			v131 = (((v90.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v133 = cge_r(v126, splat(v131 as u32));
			v134 = and_r(v13, v133);
			v135 = bic_r(v13, v134);
			v136 = any(&v135);
			if v136 {
				v139 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v140 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v135, v65, v139);
				v142 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v143 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v135, v65, v142);
				v145 = (((v143.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v149 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v145 as u32), v126), splat(3u32 as u32))));
				v152 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v135, v149), 1);
				v153 = (((v83 as u64)) as *const u32).read_unaligned();
				v156 = cne_r(R([{ let r = 0usize; vshlq_u32(v152.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(1u32 as u32));
				v157 = and_r(v135, v156);
				v158 = orr_r(v134, v157);
				v159 = bic_r(v135, v158);
				v160 = any(&v159);
				if v160 {
					v163 = v80.wrapping_add(20u64);
					v164 = (((v163 as u64)) as *const u32).read_unaligned();
					v165 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v159, v65, v164);
					v166 = i17c7a9cec624595d(cx, fp.wrapping_add(27136), v159, splat64(v140 as u64), v165, v143, v126, v153, 1u32);
					v168 = ceq_r(v166, splat(4294967295u32 as u32));
					v169 = and_r(v159, v168);
					v170 = orr_r(v158, v169);
					v171 = bic_r(v159, v170);
					v172 = any(&v171);
					if v172 {
						'b16: {
							v175 = i0f0c87884f887b77(cx, fp.wrapping_add(27136), v171, splat64(v140 as u64), v143, v126, v153);
							v176 = v175;
							v177 = and_r(v171, v176);
							v178 = bic_r(v171, v176);
							v179 = any(&v177);
							if v179 {
								v183 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v184 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v177, v65, v183);
								v187 = v184;
								break 'b16;
							} else {
								v187 = v58;
								break 'b16;
							}
						}
						'b19: {
							v188 = any(&v178);
							if v188 {
								v191 = (((v80.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v192 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v178, v65, v191);
								v193 = bsl_w(v178, splat64(v192 as u64), splat64(v187 as u64));
								v196 = v193;
								break 'b19;
							} else {
								v196 = splat64(v187 as u64);
								break 'b19;
							}
						}
						'b22: {
							v197 = and_r(v152, splat(268435455u32 as u32));
							v198 = v80.wrapping_add(8u64);
							v199 = (((v198 as u64)) as *const u32).read_unaligned();
							v200 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v171, v65, v199);
							v201 = v80.wrapping_add(12u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v203 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v171, v65, v202);
							v204 = (((v163 as u64)) as *const u32).read_unaligned();
							v205 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v171, v65, v204);
							v206 = (((v104 as u64)) as *const u32).read_unaligned();
							v207 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v171, v65, v206);
							v208 = i75d78036d09f446c(cx, fp.wrapping_add(27136), v171, splat64(v65 as u64), v140, splat64(v200 as u64), v203, v205, v207, v117, v143, v126, v166, 1u32);
							if v179 {
								v210 = (((v198 as u64)) as *const u32).read_unaligned();
								v211 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v177, v65, v210);
								v212 = (((v201 as u64)) as *const u32).read_unaligned();
								v213 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v177, v65, v212);
								v214 = (((v163 as u64)) as *const u32).read_unaligned();
								v215 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v177, v65, v214);
								v216 = (((v104 as u64)) as *const u32).read_unaligned();
								v217 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v177, v65, v216);
								v219 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v220 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v177, v65, v219);
								v221 = i0140d62a4e725835(cx, fp.wrapping_add(27136), v177, splat64(v65 as u64), v140, splat64(v211 as u64), v213, v215, v217, v117, v143, v126, v166, 1u32, v220, v197);
								v224 = v221;
								break 'b22;
							} else {
								v224 = splat(v56 as u32);
								break 'b22;
							}
						}
						'b25: {
							if v188 {
								v226 = (((v198 as u64)) as *const u32).read_unaligned();
								v227 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v178, v65, v226);
								v228 = (((v201 as u64)) as *const u32).read_unaligned();
								v229 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v178, v65, v228);
								v230 = (((v163 as u64)) as *const u32).read_unaligned();
								v231 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v178, v65, v230);
								v232 = (((v104 as u64)) as *const u32).read_unaligned();
								v233 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v178, v65, v232);
								v235 = (((v80.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v236 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v178, v65, v235);
								v237 = i0140d62a4e725835(cx, fp.wrapping_add(27136), v178, splat64(v65 as u64), v140, splat64(v227 as u64), v229, v231, v233, v117, v143, v126, v166, 1u32, v236, v197);
								v238 = bsl_r(v178, v237, v224);
								v241 = v238;
								break 'b25;
							} else {
								v241 = v224;
								break 'b25;
							}
						}
						v242 = add_r(v197, v241);
						(v244, v245) = (v171, v242);
						'l26: loop {
							'b31: {
								v246 = any(&v244);
								if v246 {
									v257 = clt_r(v245, add_r(v197, v208));
									v258 = and_r(v244, v257);
									v259 = any(&v258);
									if v259 {
										i97c5af0c84e00913(cx, fp.wrapping_add(27136), v258, v196, v245);
										v263 = bic_r(v258, v170);
										v264 = any(&v263);
										if v264 {
											v267 = add_r(v245, splat(1u32 as u32));
											(v244, v245) = (v263, v267);
											continue 'l26;
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							'b38: {
								v248 = ceq_r(v175, R([vdupq_n_u32(0); 1]));
								v250 = and_r(v248, cne_r(v241, splat(0u32 as u32)));
								v251 = v250;
								v252 = and_r(v171, v251);
								v253 = any(&v252);
								if v253 {
									v270 = (((v104 as u64)) as *const u32).read_unaligned();
									v271 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v252, v65, v270);
									v272 = v271.wrapping_add(328u64);
									v273 = { let mut b = bits(&v252); let mut o = [0; 16]; if b != 0 { let a = [(v272 as u64); 16]; let xs = words1(v241);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									v276 = clt_r(add_r(v273, v241), v273);
									v277 = and_r(v252, v276);
									v278 = any(&v277);
									if v278 {
										{ let b = bits(&v277); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v272.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										break 'b38;
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							}
							'b41: {
								if v253 {
									v286 = ic66ed36de626efc6(cx, fp.wrapping_add(27136), v252, v140, v166);
									v287 = bsl_r(v252, v286, v250);
									v290 = v287;
									break 'b41;
								} else {
									v290 = v250;
									break 'b41;
								}
							}
							v291 = v290;
							v292 = and_r(v171, v291);
							v293 = any(&v292);
							if v293 {
								v295 = (((v104 as u64)) as *const u32).read_unaligned();
								v296 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v292, v65, v295);
								v297 = v296.wrapping_add(376u64);
								v298 = { let mut b = bits(&v292); let mut o = [0; 16]; if b != 0 { let a = [(v297 as u64); 16]; let xs = words1(v241);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v301 = clt_r(add_r(v298, v241), v298);
								v302 = and_r(v292, v301);
								v303 = any(&v302);
								if v303 {
									{ let b = bits(&v302); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v297.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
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
	}
}

/// `consolidate_place`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebabf00d9b3d6fc9(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i2cf65669ca0820dc(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `consolidate_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebad1111c563a38c(cx: Cx) {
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
	i894f15415b269871(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `sw_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebbf0cef69903eca(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) {
	let mut v7: R<1>;
	let mut v53: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v89: u32;
	let mut v93: u32;
	let mut v94: u32;
	let mut v97: u32;
	let mut v100: u32;
	let mut v102: u32;
	let mut v104: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v108: u32;
	let mut v109: bool;
	let mut v113: u32;
	let mut v116: u32;
	let mut v123: u32;
	let mut v121: u32;
	let mut v126: u32;
	let mut v132: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v137: u32;
	let mut v142: u32;
	let mut v147: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v157: u32;
	let mut v162: u32;
	let mut v163: u32;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u64;
	'b3: {
		v7 = k;
		v53 = (((a1.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a1.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v56 = (fp as u64).wrapping_add(11520);
		v57 = (fp as u64).wrapping_add(27136);
		i0987c3be7400940d(cx, fp.wrapping_add(17408), v7, a1, v56.wrapping_sub(v57));
		v61 = (((v56.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v56.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v56.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v67 = v61.wrapping_add(v63).wrapping_mul(a2);
		v68 = (!63u32);
		v70 = ((383u32 & v68)).wrapping_add(4194304u32);
		v73 = v53.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
		v77 = (v70.wrapping_add(8u32.wrapping_mul(v53)).wrapping_add(63u32) & v68);
		v82 = (v77.wrapping_add(8u32.wrapping_mul(v73.wrapping_add(1u32))).wrapping_add(63u32) & v68);
		v89 = (v82.wrapping_add(16u32.wrapping_mul(24u32.wrapping_mul(v53.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32)))).wrapping_add(63u32) & v68);
		v93 = (v89.wrapping_add(8u32.wrapping_mul(v67)).wrapping_add(63u32) & v68);
		v94 = 4u32.wrapping_mul(v67);
		v97 = (v93.wrapping_add(v94).wrapping_add(63u32) & v68);
		v100 = (v97.wrapping_add(v94).wrapping_add(63u32) & v68);
		v102 = (((v55.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v104 = (((v55.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v105 = a2.wrapping_add(128u32);
		v107 = v105.wrapping_sub(1u32).checked_div(128u32).unwrap_or(0);
		v108 = v105.checked_div(128u32).unwrap_or(0);
		v109 = (v104 == 2u32);
		if v109 {
			v113 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
			v116 = v113;
			break 'b3;
		} else {
			v116 = 1u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v104 == 0u32)) {
			v123 = 0u32;
			break 'b6;
		} else {
			v121 = v102.wrapping_add(2u32.wrapping_mul(v63));
			v123 = v121;
			break 'b6;
		}
	}
	'b9: {
		if v109 {
			v126 = 2u32.wrapping_mul(v102).wrapping_mul(v116);
			v132 = v126;
			break 'b9;
		} else {
			v128 = 4u32.wrapping_mul(v102);
			v130 = v128.wrapping_add(6u32.wrapping_mul(v65));
			v132 = v130;
			break 'b9;
		}
	}
	v137 = (v100.wrapping_add(384u32.wrapping_mul(v123).wrapping_mul(v107)).wrapping_add(63u32) & v68);
	v142 = (v137.wrapping_add(768u32.wrapping_mul(v123).wrapping_mul(v116)).wrapping_add(63u32) & v68);
	v147 = (v142.wrapping_add(128u32.wrapping_mul(v65).wrapping_mul(v108)).wrapping_add(63u32) & v68);
	v151 = (v147.wrapping_add(256u32.wrapping_mul(v65)).wrapping_add(63u32) & v68);
	v152 = 4u32.wrapping_mul(v63);
	v157 = (v151.wrapping_add(v152.wrapping_mul(a2.wrapping_add(1u32))).wrapping_add(63u32) & v68);
	v162 = (v157.wrapping_add(8u32.wrapping_mul(v63).wrapping_mul(a2)).wrapping_add(63u32) & v68);
	v163 = v162.wrapping_add(64u32);
	v167 = (v163.wrapping_add(32u32.wrapping_mul(v132)).wrapping_add(63u32) & v68);
	v168 = (fp as u64).wrapping_add(13824);
	v169 = a3.wrapping_add(v168);
	(((v169.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v169.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v70);
	(((v169.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(v77);
	(((v169.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v82);
	(((v169.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v89);
	(((v169.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v93);
	(((v169.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(v97);
	(((v169.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v167);
	(((v169.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(v100);
	(((v169.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v137);
	(((v169.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v142);
	(((v169.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v147);
	(((v169.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v151);
	(((v169.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v157);
	(((v169.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v162);
	(((v169.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(a2);
	(((v169.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v102);
	(((v169.wrapping_add(72u64) as u64)) as *mut u32).write_unaligned(v104);
	(((v169.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(v65);
	(((v169.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(v63);
	(((v169.wrapping_add(84u64) as u64)) as *mut u32).write_unaligned(v61);
	(((v169.wrapping_add(88u64) as u64)) as *mut u32).write_unaligned(v107);
	(((v169.wrapping_add(92u64) as u64)) as *mut u32).write_unaligned(v108);
	(((v169.wrapping_add(96u64) as u64)) as *mut u32).write_unaligned(v116);
	(((v169.wrapping_add(100u64) as u64)) as *mut u32).write_unaligned(v123);
	return ;
}

/// `layer_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebf145cb4b7e0191(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u32 {
	let mut v6: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v17: u32;
	let mut v34: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v32: u32;
	'b6: {
		'b3: {
			v6 = k;
			v10 = (((a0.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v12 = a0.wrapping_add(((v10 as u64)));
			v14 = (((a0.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			if ((v14 == 0u32)) {
				break 'b3;
			} else {
				v20 = a0.wrapping_add(392u64);
				v21 = (((v20 as u64)) as *const u64).read_unaligned();
				if ((v21 == 0u64)) {
					break 'b3;
				} else {
					v26 = (((v12.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v27 = (((v20 as u64)) as *const u64).read_unaligned();
					v31 = (((a0.wrapping_add(((v27 as u64))).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v32 = v26.wrapping_add(v31);
					v34 = v32;
					break 'b6;
				}
			}
		}
		v17 = i02fd7ca20066cd41(cx, fp.wrapping_add(1536), v6, v12);
		v34 = v17;
		break 'b6;
	}
	return v34;
}

/// `wave_head_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec092d65d4777613(cx: Cx) {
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
	i62339f6ccdeb69a3(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ic_data`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec448a3eff235e95(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((48u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(48u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i235bd4e8db1c3139(cx, fp.wrapping_add(0), v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `wv_cell`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec62ac1f8d9f689b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: i64, a3: u32, a4: u32, a5: u32) -> i64 {
	let mut v2: R<1>;
	let mut v35: i64;
	let mut v38: u64;
	let mut v45: u32;
	let mut v48: u32;
	let mut v49: i64;
	let mut v54: u32;
	let mut v60: u32;
	let mut v61: i64;
	let mut v64: bool;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u32;
	let mut v74: i64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u32;
	let mut v86: i64;
	let mut v89: bool;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v109: u32;
	let mut v119: u32;
	let mut v128: u32;
	let mut v129: i64;
	let mut v112: i64;
	let mut v114: i64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v149: u32;
	let mut v160: u64;
	let mut v165: u32;
	let mut v166: i64;
	let mut v152: i64;
	let mut v154: i64;
	let mut v174: u64;
	let mut v176: bool;
	let mut v179: i64;
	let mut v181: i64;
	let mut v184: u64;
	let mut v191: u32;
	let mut v192: i64;
	'b3: {
		v2 = k;
		if ((a5 == 0u32)) {
			v35 = a2;
			break 'b3;
		} else {
			if ((a3 == 6u32)) {
				'b10: {
					v38 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					if ((a5 == 1u32)) {
						v45 = 320u32;
						break 'b10;
					} else {
						v45 = 324u32;
						break 'b10;
					}
				}
				v48 = (((v38.wrapping_add(((v45 as u64))) as u64)) as *const u32).read_unaligned();
				v49 = (v48 as i64);
				v35 = v49;
				break 'b3;
			} else {
				'b13: {
					if ((a3 <= 1u32)) {
						if ((a5 == 2u32)) {
							v54 = ic18bd323046b85db(cx, fp.wrapping_add(3584), v2, a1, a4);
							v60 = (((a0.wrapping_add(((576u32.wrapping_add(4u32.wrapping_mul(((v54 & 65535u32)))) as u64))) as u64)) as *const u32).read_unaligned();
							v61 = (v60 as i64);
							v35 = v61;
							break 'b3;
						} else {
							break 'b13;
						}
					} else {
						break 'b13;
					}
				}
				'b18: {
					v64 = (a3 == 0u32);
					if v64 {
						if ((a5 == 3u32)) {
							v69 = a1.wrapping_add(8u64);
							v70 = (((v69 as u64)) as *const u64).read_unaligned();
							v71 = a1.wrapping_add(40u64);
							v72 = (((v69 as u64)) as *const u64).read_unaligned();
							v73 = if4463ef96f3fe72c(cx, fp.wrapping_add(2560), v2, v70, v71, v72, a4);
							v74 = (v73 as i64);
							v35 = v74;
							break 'b3;
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				'b23: {
					if v64 {
						if ((a5 == 4u32)) {
							v81 = a1.wrapping_add(8u64);
							v82 = (((v81 as u64)) as *const u64).read_unaligned();
							v83 = a1.wrapping_add(40u64);
							v84 = (((v81 as u64)) as *const u64).read_unaligned();
							v85 = i395af60ea4b35964(cx, fp.wrapping_add(2560), v2, v82, v83, v84, a4);
							v86 = (v85 as i64);
							v35 = v86;
							break 'b3;
						} else {
							break 'b23;
						}
					} else {
						break 'b23;
					}
				}
				'b31: {
					'b26: {
						v89 = (a3 == 2u32);
						if v89 {
							break 'b26;
						} else {
							if ((a3 == 3u32)) {
								break 'b26;
							} else {
								break 'b31;
							}
						}
					}
					if ((a5 == 1u32)) {
						'b36: {
							v98 = a1.wrapping_add(8u64);
							v99 = (((v98 as u64)) as *const u64).read_unaligned();
							v100 = a1.wrapping_add(40u64);
							v101 = (((v98 as u64)) as *const u64).read_unaligned();
							v102 = i6bfb253857db3dec(cx, fp.wrapping_add(4096), v2, v99, v100, v101, a4);
							if ((v102 == 4294967295u32)) {
								v109 = 4294967295u32;
								break 'b36;
							} else {
								v109 = v102;
								break 'b36;
							}
						}
						if ((v109 == 4294967295u32)) {
							v112 = ((-1i64 as i32) as i64);
							v35 = v112;
							break 'b3;
						} else {
							v114 = (v109 as i64);
							v35 = v114;
							break 'b3;
						}
					} else {
						break 'b31;
					}
				}
				'b39: {
					if v89 {
						if ((a5 == 2u32)) {
							v119 = ic18bd323046b85db(cx, fp.wrapping_add(3584), v2, a1, a4);
							v128 = (((a0.wrapping_add(((576u32.wrapping_add(4u32.wrapping_mul(111u32.wrapping_add((((v119 & ((!2147483648u32)))).wrapping_shr(16u32 as u32))))) as u64))) as u64)) as *const u32).read_unaligned();
							v129 = (v128 as i64);
							v35 = v129;
							break 'b3;
						} else {
							break 'b39;
						}
					} else {
						break 'b39;
					}
				}
				'b46: {
					if ((a3 == 3u32)) {
						if ((a5 == 3u32)) {
							'b51: {
								v137 = a1.wrapping_add(8u64);
								v138 = (((v137 as u64)) as *const u64).read_unaligned();
								v139 = a1.wrapping_add(40u64);
								v140 = (((v137 as u64)) as *const u64).read_unaligned();
								v141 = i6bfb253857db3dec(cx, fp.wrapping_add(4096), v2, v138, v139, v140, a4);
								if ((v141 == 4294967295u32)) {
									v149 = 4294967295u32;
									break 'b51;
								} else {
									v149 = v141;
									break 'b51;
								}
							}
							if ((v149 == 4294967295u32)) {
								v152 = ((-1i64 as i32) as i64);
								v35 = v152;
								break 'b3;
							} else {
								v154 = ibb1731f6c283b13c(cx, fp.wrapping_add(2560), v2, a1, v149, a4);
								v35 = v154;
								break 'b3;
							}
						} else {
							break 'b46;
						}
					} else {
						break 'b46;
					}
				}
				'b54: {
					if ((a3 == 4u32)) {
						if ((a5 == 2u32)) {
							v160 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
							v165 = (((v160.wrapping_add(((328u32.wrapping_add(8u32.wrapping_mul(a4)) as u64))) as u64)) as *const u32).read_unaligned();
							v166 = (v165 as i64);
							v35 = v166;
							break 'b3;
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				'b61: {
					if ((a3 == 5u32)) {
						if ((a5 == 2u32)) {
							v174 = (fp as u64).wrapping_add(1536);
							(((v174 as u64)) as *mut i64).write_unaligned((0i64 as i64));
							v176 = i042688c9bd850ea2(cx, fp.wrapping_add(2560), v2, a1, a4, v174);
							if v176 {
								v181 = (((v174 as u64)) as *const i64).read_unaligned();
								v35 = v181;
								break 'b3;
							} else {
								v184 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
								v191 = (((v184.wrapping_add((((((328u32.wrapping_add(8u32.wrapping_mul(a4)) as u64)).wrapping_add(4u64)) as u64))) as u64)) as *const u32).read_unaligned();
								v192 = (v191 as i64);
								v35 = v192;
								break 'b3;
							}
						} else {
							break 'b61;
						}
					} else {
						break 'b61;
					}
				}
				v179 = (a4 as i64);
				v35 = v179;
				break 'b3;
			}
		}
	}
	return v35;
}

/// `wave_head_size_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieca1641616d16359(cx: Cx) {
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
	i4a16f38778365346(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieca228bcf710578b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = if748fb97547ba4e9(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = i37c35e2594783700(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `plan_lines_list_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iecaaf77f71c04d00(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v10: R<1>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u32;
	let mut v112: u32;
	let mut v125: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	v10 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(38912);
	ic086693179f2f1dc(cx, fp.wrapping_add(22016), v10, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v10) & 15] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = if762121b01fc084b(cx, fp.wrapping_add(22016), v10, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = id2ad57e00e046617(cx, fp.wrapping_add(22016), v10, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v74 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(16u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v10, v98);
			v100 = bic_r(v10, v99);
			v101 = any(&v100);
			if v101 {
				'b14: {
					v104 = (((v68.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v105 = icf4e1a1928d3c175(cx, fp.wrapping_add(22016), v100, v53, v104);
					v107 = (((v68.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v108 = icf4e1a1928d3c175(cx, fp.wrapping_add(22016), v100, v53, v107);
					v110 = (((v105.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
					v112 = 336u32.wrapping_add(4480u32.wrapping_mul(v110));
					if v101 {
						if ((0u32 < v110)) {
							(v115, v116) = (0u32, 0u32);
							'l15: loop {
								'b18: {
									v122 = (((v108.wrapping_add(((336u32.wrapping_add(4480u32.wrapping_mul(v115)).wrapping_add(416u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v122 != 0u32)) {
										(((v108.wrapping_add(((v112.wrapping_add(4u32.wrapping_mul(v116)) as u64))) as u64)) as *mut u32).write_unaligned(v115);
										v143 = v116.wrapping_add(1u32);
										v146 = v143;
										break 'b18;
									} else {
										v146 = v116;
										break 'b18;
									}
								}
								if v101 {
									v148 = v115.wrapping_add(1u32);
									if v101 {
										if ((v148 < v110)) {
											(v115, v116) = (v148, v146);
											continue 'l15;
										} else {
											v125 = v146;
											break 'b14;
										}
									} else {
										v125 = v146;
										break 'b14;
									}
								} else {
									v125 = v146;
									break 'b14;
								}
							}
						} else {
							v125 = 0u32;
							break 'b14;
						}
					} else {
						v125 = 0u32;
						break 'b14;
					}
				}
				(((v108.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v125);
				(((v108.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v108.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v110);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `phase_ixhash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iecc3be4a92f4494f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1 as u64)) as *const u64).read_unaligned();
		v16 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a2 as u64)) as *const u32).read_unaligned();
		v18 = bsl_r(v1, { let w0 = words1(a3); let w1 = words1(splat(v13 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
		v20 = add_r(splat(v16 as u32), mul_r(splat(8u32 as u32), a3));
		v22 = add64(splat64(v14 as u64), cat_w(v20, R([vdupq_n_u32(0); 1])));
		v23 = cge_r(v18, splat(v17 as u32));
		v24 = v23;
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			v28 = i487cbc364845a103(cx, fp.wrapping_add(24064), v25, a0, a2, v18);
			v29 = add_r(v28, splat(4u32 as u32));
			v32 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v25, v29), 1);
			v34 = bsl_r(v25, cne_r(v32, splat(0u32 as u32)), v23);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v23;
			break 'b3;
		}
	}
	'b6: {
		v38 = v37;
		v39 = bic_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			v42 = a2.wrapping_add(40u64);
			v43 = bsl_r(v39, { let w0 = words1(a3); let w1 = words1(splat(v13 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
			v44 = i487cbc364845a103(cx, fp.wrapping_add(13824), v39, a0, a2, v18);
			v45 = i1250d1b1b3bc29dd(cx, fp.wrapping_add(13824), v39, v42, v43, a0, v44);
			v46 = bsl_w(v39, v45, splat64(0u64 as u64));
			v49 = v46;
			break 'b6;
		} else {
			v49 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	stg_u64_o((0u64.wrapping_add((v14 as u64))) as *mut u8, v20, 1, v1, v49);
	return ;
}

/// `merge_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iecf06c52107322fa(cx: Cx) {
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
	ief38abcf813ce41f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `chains_names_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied0ce7d697676f1f(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v26: R<1>;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<2>;
	let mut v80: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v108: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v113: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v145: u64;
	let mut v147: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u64;
	let mut v160: R<2>;
	let mut v161: u64;
	let mut v162: u32;
	let mut v166: u64;
	let mut v174: u32;
	let mut v185: u32;
	let mut v177: u32;
	let mut v197: u32;
	let mut v230: u32;
	let mut v201: u64;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v206: u32;
	let mut v231: u64;
	let mut v232: u32;
	let mut v235: u32;
	let mut v236: u64;
	let mut v237: u64;
	let mut v240: R<2>;
	let mut v241: u64;
	let mut v242: u32;
	let mut v244: u32;
	let mut v246: u64;
	let mut v209: u32;
	let mut v213: u32;
	let mut v211: u32;
	let mut v222: u32;
	let mut v287: u32;
	let mut v214: u64;
	let mut v215: u64;
	let mut v218: R<2>;
	let mut v219: u64;
	let mut v220: u32;
	let mut v290: u32;
	let mut v291: u32;
	let mut v295: u64;
	let mut v297: u32;
	let mut v298: u32;
	let mut v300: u32;
	let mut v302: u32;
	let mut v308: u32;
	let mut v310: u32;
	let mut v312: u32;
	let mut v319: u32;
	let mut v324: u32;
	let mut v332: u32;
	v26 = k;
	v73 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (fp as u64).wrapping_add(7936);
	v76 = (fp as u64).wrapping_add(41472);
	ic086693179f2f1dc(cx, fp.wrapping_add(24576), v26, v75.wrapping_sub(v76));
	v79 = fla((fp as u64).wrapping_add(7936), 176);
	v80 = (l64(v79)[first(&v26) & 15] as u64);
	core::ptr::copy((v80 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v82 = if762121b01fc084b(cx, fp.wrapping_add(24576), v26, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v86 = id2ad57e00e046617(cx, fp.wrapping_add(24576), v26, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v73) as u64)).wrapping_mul(4u64)));
			v96 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v97 = a4.wrapping_add(v96);
			v98 = a5.wrapping_add(v96);
			v100 = (((v98.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v101 = (v100 != 0u32);
			if v101 {
				v108 = v101;
				break 'b5;
			} else {
				v105 = (((v98.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v106 = (v105 != 0u32);
				v108 = v106;
				break 'b5;
			}
		}
		if v108 {
			return ;
		} else {
			v113 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(16u32) as u32), a28);
			v118 = (((v97.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v113, splat(v118 as u32));
			v121 = and_r(v26, v120);
			v122 = bic_r(v26, v121);
			v123 = any(&v122);
			if v123 {
				v126 = cne_r(v113, splat(0u32 as u32));
				v127 = and_r(v122, v126);
				v128 = orr_r(v121, v127);
				v129 = bic_r(v122, v128);
				v130 = any(&v129);
				if v130 {
					'b15: {
						v134 = (((v90.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v135 = icf4e1a1928d3c175(cx, fp.wrapping_add(24576), v129, v75, v134);
						v137 = (((v90.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v138 = icf4e1a1928d3c175(cx, fp.wrapping_add(24576), v129, v75, v137);
						v140 = (((v90.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v141 = icf4e1a1928d3c175(cx, fp.wrapping_add(24576), v129, v75, v140);
						v142 = (fp as u64).wrapping_add(20480);
						core::ptr::write_bytes((v142 as u64) as *mut u8, 0, 16);
						(((v142 as u64)) as *mut u64).write_unaligned(v141);
						v145 = (fp as u64).wrapping_add(20488);
						v147 = (((v141.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v145 as u64)) as *mut u32).write_unaligned(v147);
						if v130 {
							v151 = 0u32;
							'l14: loop {
								'b20: {
									v153 = (((v138.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
									v155 = v153.wrapping_sub(31u32).wrapping_add(v151);
									v156 = (fp as u64).wrapping_add(21760);
									v157 = (fp as u64).wrapping_add(27136);
									i34b9880aa6b44924(cx, fp.wrapping_add(24576), v129, v138, v155, v156.wrapping_sub(v157));
									v160 = i392039b1d8e282d3(cx, fp.wrapping_add(24576), v129, splat64(v156 as u64));
									v161 = (l64(v160)[first(&v129) & 15] as u64);
									v162 = i7c045eb539d77797(cx, fp.wrapping_add(24576), v129, v142, v156, v161);
									v166 = v135.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v151)) as u64)));
									if ((v162 == 4294967295u32)) {
										v174 = 0u32;
										break 'b20;
									} else {
										v174 = v162;
										break 'b20;
									}
								}
								(((v166 as u64)) as *mut u32).write_unaligned(v174);
								if v130 {
									v177 = v151.wrapping_add(1u32);
									if v130 {
										if ((v177 < 31u32)) {
											v151 = v177;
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
					'b22: {
						if v130 {
							v185 = 0u32;
							'l21: loop {
								'b33: {
									if ((v185 != 0u32)) {
										if ((v185 != 111u32)) {
											'b44: {
												if ((v185 < 111u32)) {
													v209 = v185.wrapping_sub(1u32);
													v213 = v209;
													break 'b44;
												} else {
													v211 = v185.wrapping_sub(2u32);
													v213 = v211;
													break 'b44;
												}
											}
											v214 = (fp as u64).wrapping_add(22016);
											v215 = (fp as u64).wrapping_add(27136);
											i34b9880aa6b44924(cx, fp.wrapping_add(24576), v129, v138, v213, v214.wrapping_sub(v215));
											v218 = i392039b1d8e282d3(cx, fp.wrapping_add(24576), v129, splat64(v214 as u64));
											v219 = (l64(v218)[first(&v129) & 15] as u64);
											v220 = i7c045eb539d77797(cx, fp.wrapping_add(24576), v129, v142, v214, v219);
											v197 = v220;
											break 'b33;
										} else {
											v197 = 4294967295u32;
											break 'b33;
										}
									} else {
										v197 = 4294967295u32;
										break 'b33;
									}
								}
								v201 = v135.wrapping_add(((576u32.wrapping_add(4u32.wrapping_mul(v185)) as u64)));
								v203 = splat(if ((v197 == 4294967295u32)) { u32::MAX } else { 0 });
								v204 = bic_r(v129, v203);
								v206 = (words1(bsl_r(v204, splat(v197 as u32), splat(0u32 as u32)))[first(&v129) & 15] as u32);
								(((v201 as u64)) as *mut u32).write_unaligned(v206);
								if v130 {
									v222 = v185.wrapping_add(1u32);
									if v130 {
										if ((v222 < 156u32)) {
											v185 = v222;
											continue 'l21;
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
					}
					'b35: {
						if v130 {
							v230 = 0u32;
							'l34: loop {
								'b47: {
									v231 = v138.wrapping_add(332u64);
									v232 = (((v231 as u64)) as *const u32).read_unaligned();
									v235 = v232.wrapping_sub(31u32).wrapping_sub(99u32).wrapping_add(v230);
									v236 = (fp as u64).wrapping_add(21760);
									v237 = (fp as u64).wrapping_add(27136);
									i34b9880aa6b44924(cx, fp.wrapping_add(24576), v129, v138, v235, v236.wrapping_sub(v237));
									v240 = i392039b1d8e282d3(cx, fp.wrapping_add(24576), v129, splat64(v236 as u64));
									v241 = (l64(v240)[first(&v129) & 15] as u64);
									v242 = i7c045eb539d77797(cx, fp.wrapping_add(24576), v129, v142, v236, v241);
									v244 = 1200u32.wrapping_add(16u32.wrapping_mul(v230));
									v246 = v135.wrapping_add(((v244 as u64)));
									if ((v242 == 4294967295u32)) {
										v287 = 0u32;
										break 'b47;
									} else {
										v287 = v242;
										break 'b47;
									}
								}
								'b53: {
									(((v246 as u64)) as *mut u32).write_unaligned(v287);
									if v130 {
										v290 = 0u32;
										'l52: loop {
											v291 = v244.wrapping_add(4u32);
											v295 = v135.wrapping_add(((v291.wrapping_add(4u32.wrapping_mul(v290)) as u64)));
											v297 = (((v138.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
											v298 = (((v231 as u64)) as *const u32).read_unaligned();
											v300 = 336u32.wrapping_add(4u32.wrapping_mul(v297));
											v302 = v300.wrapping_add(4u32.wrapping_mul(v298));
											v308 = (((v138.wrapping_add(((v300.wrapping_add(4u32.wrapping_mul(v298.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
											v310 = v302.wrapping_add(v308).wrapping_add(3u32);
											v312 = (v310 & ((!3u32)));
											v319 = (((v138.wrapping_add(((v312.wrapping_add(4u32.wrapping_mul(3u32.wrapping_mul(v230).wrapping_add(v290))) as u64))) as u64)) as *const u32).read_unaligned();
											(((v295 as u64)) as *mut u32).write_unaligned(v319);
											if v130 {
												v324 = v290.wrapping_add(1u32);
												if v130 {
													if ((v324 < 3u32)) {
														v290 = v324;
														continue 'l52;
													} else {
														break 'b53;
													}
												} else {
													break 'b53;
												}
											} else {
												break 'b53;
											}
										}
									} else {
										break 'b53;
									}
								}
								if v130 {
									v332 = v230.wrapping_add(1u32);
									if v130 {
										if ((v332 < 99u32)) {
											v230 = v332;
											continue 'l34;
										} else {
											break 'b35;
										}
									} else {
										break 'b35;
									}
								} else {
									break 'b35;
								}
							}
						} else {
							break 'b35;
						}
					}
					(((v135.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned(0u32);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `wave_join_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied1cecf80f69d0c9(cx: Cx) {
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
	ie6ee099af3b9cf1f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `probe_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied4c3711386f62f3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v57: u32;
	let mut v58: bool;
	let mut v61: bool;
	let mut v63: bool;
	let mut v66: bool;
	let mut v67: bool;
	let mut v93: bool;
	let mut v69: u32;
	let mut v87: bool;
	let mut v74: u8;
	let mut v75: u32;
	let mut v77: u64;
	let mut v83: bool;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v97: u32;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v111: bool;
	let mut v100: bool;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: i64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v103: bool;
	let mut v106: bool;
	let mut v162: u32;
	let mut v126: i64;
	let mut v143: u32;
	let mut v139: u64;
	let mut v127: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v140: u64;
	let mut v141: i64;
	let mut v158: bool;
	let mut v159: R<1>;
	let mut v135: i64;
	let mut v137: u64;
	let mut v149: u32;
	let mut v152: u32;
	'b4: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v22 = false;
		v23 = icf4e1a1928d3c175(cx, fp.wrapping_add(4096), v8, a0, a1);
		v24 = v23.wrapping_add(432u64);
		v26 = (((v24.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31) = (0u32, v12, v22);
			'l3: loop {
				'b7: {
					v33 = 64u32.wrapping_add(v29.wrapping_mul(16u32));
					v37 = (((v24.wrapping_add(((v33.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v42 = (((v23.wrapping_add(((400u32.wrapping_add(8u32.wrapping_mul(v29)) as u64))) as u64)) as *const u64).read_unaligned();
					v45 = (((v24.wrapping_add(((v33 as u64))) as u64)) as *const u32).read_unaligned();
					v47 = (((v45 & 16u32)) != 0u32);
					if v47 {
						v57 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
						v58 = (v37 == v57);
						v61 = v58;
						break 'b7;
					} else {
						v61 = v47;
						break 'b7;
					}
				}
				'b10: {
					if v61 {
						v63 = (v42 != 0u64);
						v66 = v63;
						break 'b10;
					} else {
						v66 = v61;
						break 'b10;
					}
				}
				'b13: {
					v67 = (0u32 < v37);
					if v67 {
						v93 = v66;
						break 'b13;
					} else {
						v93 = v67;
						break 'b13;
					}
				}
				'b17: {
					if v93 {
						v69 = 0u32;
						'l16: loop {
							v74 = (((v24.wrapping_add(((v33.wrapping_add(8u32).wrapping_add(v69) as u64))) as u64)) as *const u8).read_unaligned();
							v75 = (v74 as u32);
							v77 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
							v83 = (v75 == ((((v77.wrapping_shr(((4u32.wrapping_mul(v69) as u64)) as u32) as u32)) & 15u32)));
							v84 = bic_r(v8, v30);
							v85 = any(&v84);
							if v85 {
								v97 = v69.wrapping_add(1u32);
								if v85 {
									'b33: {
										v100 = (v97 < v37);
										if v100 {
											v103 = if any(&v84) { v83 } else { v100 };
											v106 = v103;
											break 'b33;
										} else {
											v106 = v100;
											break 'b33;
										}
									}
									if v106 {
										v69 = v97;
										continue 'l16;
									} else {
										v87 = v83;
										break 'b17;
									}
								} else {
									v87 = v83;
									break 'b17;
								}
							} else {
								v87 = v83;
								break 'b17;
							}
						}
					} else {
						v87 = v66;
						break 'b17;
					}
				}
				'b24: {
					v88 = bic_r(v8, v30);
					if ((!v87)) {
						(v113, v114) = (v30, v31);
						break 'b24;
					} else {
						v111 = any(&v88);
						if v111 {
							'b38: {
								v118 = ifb0ebf1c9554a379(cx, fp.wrapping_add(4096), v88, a0, 0u32);
								v119 = a0.wrapping_add(304u64);
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								if ((v120 > 1u32)) {
									'b45: {
										if v111 {
											v143 = (((v119 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v143)) {
												(v133, v134) = (2611923443488327891u64, 0u32);
												'l48: loop {
													v135 = ifb0ebf1c9554a379(cx, fp.wrapping_add(4096), v88, a0, v134);
													v137 = if2ef533121e3cbef(cx, fp.wrapping_add(4096), v88, 0u64, 0u32, v133, ((v135 as u64)));
													if v111 {
														v149 = v134.wrapping_add(1u32);
														if v111 {
															v152 = (((v119 as u64)) as *const u32).read_unaligned();
															if ((v149 < v152)) {
																(v133, v134) = (v137, v149);
																continue 'l48;
															} else {
																v139 = v137;
																break 'b45;
															}
														} else {
															v139 = v137;
															break 'b45;
														}
													} else {
														v139 = v137;
														break 'b45;
													}
												}
											} else {
												v139 = 2611923443488327891u64;
												break 'b45;
											}
										} else {
											v139 = 2611923443488327891u64;
											break 'b45;
										}
									}
									v140 = if2ef533121e3cbef(cx, fp.wrapping_add(4096), v88, 0u64, 0u32, v139, 24301u64);
									v141 = (v140 as i64);
									v126 = v141;
									break 'b38;
								} else {
									v126 = v118;
									break 'b38;
								}
							}
							v127 = (v42 as u32);
							v129 = i0a21ec77b25a2f12(cx, fp.wrapping_add(4096), v88, 0u64, 0u32, ((v126 as u64)));
							v130 = i33826cc5bcf28977(cx, fp.wrapping_add(4096), v88, v23, v127, v129);
							if ((v130 == 0u32)) {
								v158 = if any(&v88) { false } else { v31 };
								v159 = orr_r(v30, v88);
								(v113, v114) = (v159, v158);
								break 'b24;
							} else {
								(v113, v114) = (v30, v31);
								break 'b24;
							}
						} else {
							(v113, v114) = (v30, v31);
							break 'b24;
						}
					}
				}
				v115 = bic_r(v8, v113);
				v116 = any(&v115);
				if v116 {
					v162 = v29.wrapping_add(1u32);
					if v116 {
						if ((v162 < v26)) {
							(v29, v30, v31) = (v162, v113, v114);
							continue 'l3;
						} else {
							(v49, v50) = (v113, v114);
							break 'b4;
						}
					} else {
						(v49, v50) = (v113, v114);
						break 'b4;
					}
				} else {
					(v49, v50) = (v113, v114);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v12, v22);
			break 'b4;
		}
	}
	v51 = bic_r(v8, v49);
	return (if any(&v51) { true } else { v50 });
}

/// `merge_sketch_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied4dd850bfbe97ee(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v7: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v106: R<1>;
	let mut v103: u32;
	let mut v104: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: u32;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v129: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v120: R<1>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(56832);
	ic086693179f2f1dc(cx, fp.wrapping_add(39936), v7, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(8704), 176);
	v58 = (l64(v57)[first(&v7) & 15] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = if762121b01fc084b(cx, fp.wrapping_add(39936), v7, a29);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = id2ad57e00e046617(cx, fp.wrapping_add(39936), v7, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v80 = a29.wrapping_sub(v64);
			v82 = ceq_r(a30, splat(0u32 as u32));
			v83 = and_r(v7, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v86 = a27.wrapping_add(0u64);
					v91 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v92 = (v80 >= v91);
					if v92 {
						v106 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v103 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v104 = (v103 != 0u32);
							if v104 {
								v119 = splat(if v104 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v115 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v117 = bsl_r(v83, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
								v119 = v117;
								break 'b13;
							}
						}
						v120 = bsl_r(v83, v119, splat(if v92 { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b8;
					}
				}
				v107 = v106;
				v108 = bic_r(v83, v107);
				v110 = (words1(bsl_r(v108, splat(0u32 as u32), splat(1u32 as u32)))[first(&v83) & 15] as u32);
				(((v86 as u64)) as *mut u32).write_unaligned(v110);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v97 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v98 = (v97 != 0u32);
		if v98 {
			return ;
		} else {
			v123 = fla((fp as u64).wrapping_add(20992), 216);
			v124 = (fp as u64).wrapping_add(20992);
			v125 = (fp as u64).wrapping_add(59904);
			i0ee279d87f083a91(cx, fp.wrapping_add(39936), v7, v53, v68, v71, false, v124.wrapping_sub(v125));
			v129 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = v68.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = icf4e1a1928d3c175(cx, fp.wrapping_add(39936), v7, v53, v131);
			v133 = (fp as u64).wrapping_add(34816);
			v134 = (fp as u64).wrapping_add(43008);
			i861da499a9c61209(cx, fp.wrapping_add(39936), v7, v132, v129, v133.wrapping_sub(v134));
			v137 = (((v130 as u64)) as *const u32).read_unaligned();
			v138 = icf4e1a1928d3c175(cx, fp.wrapping_add(39936), v7, v53, v137);
			v140 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v141 = icf4e1a1928d3c175(cx, fp.wrapping_add(39936), v7, v53, v140);
			ief5990cee16b2f84(cx, fp.wrapping_add(39936), v7, v123, v138, v141, v80, a30, a31, a27, a28, v79);
			return ;
		}
	}
}

/// `k0_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied6a7a4fbbe2c7e4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64) {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v28: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v42: u64;
	let mut v48: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v59: u64;
	let mut v62: R<2>;
	v0 = k;
	v14 = 8u32.wrapping_mul(a3);
	v20 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v22 = icf4e1a1928d3c175(cx, fp.wrapping_add(17920), v0, a0, ((v20 as u32)));
	v28 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v34 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v36 = icf4e1a1928d3c175(cx, fp.wrapping_add(17920), v0, a0, ((v34 as u32)));
	v42 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v54 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = icf4e1a1928d3c175(cx, fp.wrapping_add(17920), v0, a0, ((v54 as u32)));
	v57 = fla((fp as u64).wrapping_add(6400), 176);
	v58 = (fp as u64).wrapping_add(6400);
	v59 = (fp as u64).wrapping_add(25600);
	i6b03b1e5f12b7b5b(cx, fp.wrapping_add(17920), v0, v22, v28, v36, v42, v48, v56, a2, v58.wrapping_sub(v59));
	v62 = fla((fp as u64).wrapping_add(12288), 176);
	cpyb((fp as u64).wrapping_add(12288).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(6400), &v0, 176);
	return ;
}

