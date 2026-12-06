//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_row_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i402fdf32d14291f3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32) -> u32 {
	let mut v1: R<1>;
	let mut v19: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v39: u32;
	let mut v28: i64;
	let mut v29: u64;
	let mut v32: u32;
	let mut v36: u32;
	let mut v37: bool;
	let mut v45: u32;
	let mut v48: u32;
	'b4: {
		v1 = k;
		v19 = (2654435769u32 ^ a9);
		v22 = a1.wrapping_add(((a8.wrapping_add(8u32) as u64)));
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v23)) {
			(v26, v27) = (0u32, v19);
			'l3: loop {
				v28 = i80e6d29dd3ca5f68(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v26);
				v29 = (v28 as u64);
				v32 = ((v27 ^ ((v29 as u32)))).wrapping_mul(2246822519u32);
				v36 = ((v32 ^ ((v29.wrapping_shr(32u64 as u32) as u32)))).wrapping_mul(3266489917u32);
				v37 = any(&v1);
				if v37 {
					v45 = v26.wrapping_add(1u32);
					if v37 {
						v48 = (((v22 as u64)) as *const u32).read_unaligned();
						if ((v45 < v48)) {
							(v26, v27) = (v45, v36);
							continue 'l3;
						} else {
							v39 = v36;
							break 'b4;
						}
					} else {
						v39 = v36;
						break 'b4;
					}
				} else {
					v39 = v36;
					break 'b4;
				}
			}
		} else {
			v39 = v19;
			break 'b4;
		}
	}
	return ((v39 ^ v39.wrapping_shr(15u32 as u32)));
}

/// `wv_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40409016b43e81e4(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v0 = k;
		v11 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
		v13 = ceq_r(v12, splat(6u32 as u32));
		v16 = orr_r(v13, ceq_r(v12, splat(8u32 as u32)));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v17, a1), 1);
			v22 = ceq_r(v20, splat(4u32 as u32));
			v23 = bic_r(v17, v22);
			v25 = ceq_r(v20, splat(7u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = ceq_r(v20, splat(8u32 as u32));
			v29 = bic_r(v26, v28);
			v33 = bsl_r(v17, bsl_r(v23, bsl_r(v26, bsl_r(v29, v20, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(5u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `ungiven_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4069c6e89d1314d2(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u64, a6: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: u32;
	let mut v27: u32;
	let mut v31: R<1>;
	let mut v35: u32;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v42: u64;
	let mut v48: i32;
	let mut v49: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v86: R<1>;
	let mut v73: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v94: u64;
	let mut v99: u64;
	let mut v100: i32;
	let mut v89: R<2>;
	let mut v109: u32;
	'b5: {
		v4 = k;
		v17 = i694b1ec482453e3a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v4, a0, a1, a2);
		v19 = ceq_r(v17, R([vdupq_n_u32(0); 1]));
		v20 = and_r(v4, v19);
		v21 = bic_r(v4, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v25 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v27 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v25 < v27)) {
					v35 = v25;
					break 'b6;
				} else {
					v35 = v27;
					break 'b6;
				}
			}
			'b11: {
				if v22 {
					if ((0u32 < v35)) {
						(v37, v38, v39, v40) = (v21, 0u32, splat(0u32 as u32), v20);
						'l12: loop {
							'b19: {
								v42 = (((base_on(&v37, (a3.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
								v48 = (((base_on(&v37, (a3.wrapping_add(((v42.wrapping_add(((4u32.wrapping_mul(v38) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
								v49 = (v48 > (0i64 as i32));
								if v49 {
									v61 = i7d301f9c116aa9e4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v37, a0, a1, a2, a3, v38, a4);
									v62 = bsl_r(v37, v61, splat(if v49 { u32::MAX } else { 0 }));
									v65 = v62;
									break 'b19;
								} else {
									v65 = splat(if v49 { u32::MAX } else { 0 });
									break 'b19;
								}
							}
							v66 = v65;
							v67 = and_r(v37, v66);
							v68 = bsl_r(v67, splat(0u32 as u32), v39);
							v69 = orr_r(v40, v67);
							v70 = bic_r(v37, v69);
							v71 = any(&v70);
							if v71 {
								v73 = v38.wrapping_add(1u32);
								if v71 {
									if ((v73 < v35)) {
										(v37, v38, v39, v40) = (v70, v73, v68, v69);
										continue 'l12;
									} else {
										(v51, v52) = (v69, v68);
										break 'b11;
									}
								} else {
									(v51, v52) = (v69, v68);
									break 'b11;
								}
							} else {
								(v51, v52) = (v69, v68);
								break 'b11;
							}
						}
					} else {
						(v51, v52) = (v20, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v51, v52) = (v20, splat(0u32 as u32));
					break 'b11;
				}
			}
			v53 = bic_r(v21, v51);
			v54 = any(&v53);
			if v54 {
				'b22: {
					if ((a5 != 0u64)) {
						'b27: {
							if v54 {
								if ((0u32 < a4)) {
									v88 = 0u32;
									'l30: loop {
										v89 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v53, a0, a1, a2, v88);
										i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v53, a5, a6, v88, v89);
										if v54 {
											v109 = v88.wrapping_add(1u32);
											if v54 {
												if ((v109 < a4)) {
													v88 = v109;
													continue 'l30;
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v92 = ((-1i64 as i32) as u32);
						v94 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
						v99 = a5.wrapping_add(((v94.wrapping_add(((4u32.wrapping_mul(a6) as u64))) as u64)));
						v100 = (v92 as i32);
						(((v99 as u64)) as *mut i32).write_unaligned(v100);
						i8135392156049cef(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v53, a5, a6, v100);
						break 'b22;
					} else {
						break 'b22;
					}
				}
				v86 = bsl_r(v53, splat(1u32 as u32), v52);
				v31 = v86;
				break 'b5;
			} else {
				v31 = v52;
				break 'b5;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v31;
}

/// `enc_dict`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i409232d7c301f1bf(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v16: i64;
	let mut v18: bool;
	let mut v20: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0 as u64)) as *const i64).read_unaligned();
		v18 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v20 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v23 = (cx.fp as u64).wrapping_add(8192);
		v24 = (cx.fp as u64).wrapping_add(10240);
		i536af5502c4a53f5(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, v15, v16);
		v26 = (cx.fp as u64).wrapping_add(17920);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		if v18 {
			break 'b3;
		} else {
			if ((a1 < 2u32)) {
				break 'b3;
			} else {
				v39 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
				v41 = 64u32.wrapping_sub(((v39 as u32)));
				v42 = (v15 as u64);
				v47 = v42.wrapping_mul(((v41 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v48 = (a1 as u64);
				v53 = v48.wrapping_mul(((v20 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				if ((v47.wrapping_add(v53) >= v22)) {
					v57 = (cx.fp as u64).wrapping_add(13312);
					core::ptr::copy((v23 as u64) as *const u8, (v57 as u64) as *mut u8, 64);
					return ;
				} else {
					(((v23 as u64)) as *mut u32).write_unaligned(5u32);
					v61 = (cx.fp as u64).wrapping_add(8196);
					(((v61 as u64)) as *mut u32).write_unaligned(v20);
					v63 = (cx.fp as u64).wrapping_add(8200);
					(((v63 as u64)) as *mut u32).write_unaligned(v41);
					v65 = (cx.fp as u64).wrapping_add(8204);
					(((v65 as u64)) as *mut u32).write_unaligned(a1);
					v67 = (cx.fp as u64).wrapping_add(8240);
					(((v67 as u64)) as *mut u64).write_unaligned(v47);
					v69 = (cx.fp as u64).wrapping_add(8248);
					(((v69 as u64)) as *mut u64).write_unaligned(v53);
					v71 = (cx.fp as u64).wrapping_add(13312);
					core::ptr::copy((v23 as u64) as *const u8, (v71 as u64) as *mut u8, 64);
					return ;
				}
			}
		}
	}
	v30 = (cx.fp as u64).wrapping_add(13312);
	core::ptr::copy((v23 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
	return ;
}

/// `po_kf`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40bcf8b4529bed2c(cx: Cx, k: R<1>, a0: R<2>, a1: u64) {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v38: u32;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v46: u32;
	let mut v44: u32;
	let mut v48: R<2>;
	let mut v54: u32;
	let mut v52: u32;
	let mut v56: R<2>;
	let mut v62: u32;
	let mut v60: u32;
	let mut v64: R<2>;
	let mut v70: u32;
	let mut v68: u32;
	let mut v72: R<2>;
	let mut v78: u32;
	let mut v76: u32;
	let mut v80: R<2>;
	let mut v86: u32;
	let mut v84: u32;
	let mut v88: R<2>;
	let mut v94: u32;
	let mut v92: u32;
	let mut v96: R<2>;
	let mut v102: u32;
	let mut v100: u32;
	let mut v104: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v30 = fla((cx.fp as u64).wrapping_add(8448), 216);
		cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 216), l64(a0), &v0, 176);
		v32 = fla((cx.fp as u64).wrapping_add(8624), 216);
		if ((v13 == 18446744073709551615u64)) {
			v38 = 4294967295u32;
			break 'b3;
		} else {
			v36 = (v13 as u32);
			v38 = v36;
			break 'b3;
		}
	}
	'b6: {
		{ let i = words1(iota(0)); stj_u32(v0, splat(v38 as u32), |j| (((cx.fp as u64).wrapping_add(8624)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v40 = fla((cx.fp as u64).wrapping_add(8628), 216);
		if ((v15 == 18446744073709551615u64)) {
			v46 = 4294967295u32;
			break 'b6;
		} else {
			v44 = (v15 as u32);
			v46 = v44;
			break 'b6;
		}
	}
	'b9: {
		{ let i = words1(iota(0)); stj_u32(v0, splat(v46 as u32), |j| (((cx.fp as u64).wrapping_add(8628)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v48 = fla((cx.fp as u64).wrapping_add(8632), 216);
		if ((v17 == 18446744073709551615u64)) {
			v54 = 4294967295u32;
			break 'b9;
		} else {
			v52 = (v17 as u32);
			v54 = v52;
			break 'b9;
		}
	}
	'b12: {
		{ let i = words1(iota(0)); stj_u32(v0, splat(v54 as u32), |j| (((cx.fp as u64).wrapping_add(8632)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v56 = fla((cx.fp as u64).wrapping_add(8636), 216);
		if ((v19 == 18446744073709551615u64)) {
			v62 = 4294967295u32;
			break 'b12;
		} else {
			v60 = (v19 as u32);
			v62 = v60;
			break 'b12;
		}
	}
	'b15: {
		{ let i = words1(iota(0)); stj_u32(v0, splat(v62 as u32), |j| (((cx.fp as u64).wrapping_add(8636)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v64 = fla((cx.fp as u64).wrapping_add(8640), 216);
		if ((v21 == 18446744073709551615u64)) {
			v70 = 4294967295u32;
			break 'b15;
		} else {
			v68 = (v21 as u32);
			v70 = v68;
			break 'b15;
		}
	}
	'b18: {
		{ let i = words1(iota(0)); stj_u32(v0, splat(v70 as u32), |j| (((cx.fp as u64).wrapping_add(8640)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v72 = fla((cx.fp as u64).wrapping_add(8644), 216);
		if ((v23 == 18446744073709551615u64)) {
			v78 = 4294967295u32;
			break 'b18;
		} else {
			v76 = (v23 as u32);
			v78 = v76;
			break 'b18;
		}
	}
	'b21: {
		{ let i = words1(iota(0)); stj_u32(v0, splat(v78 as u32), |j| (((cx.fp as u64).wrapping_add(8644)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v80 = fla((cx.fp as u64).wrapping_add(8648), 216);
		if ((v25 == 18446744073709551615u64)) {
			v86 = 4294967295u32;
			break 'b21;
		} else {
			v84 = (v25 as u32);
			v86 = v84;
			break 'b21;
		}
	}
	'b24: {
		{ let i = words1(iota(0)); stj_u32(v0, splat(v86 as u32), |j| (((cx.fp as u64).wrapping_add(8648)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v88 = fla((cx.fp as u64).wrapping_add(8652), 216);
		if ((v27 == 18446744073709551615u64)) {
			v94 = 4294967295u32;
			break 'b24;
		} else {
			v92 = (v27 as u32);
			v94 = v92;
			break 'b24;
		}
	}
	'b27: {
		{ let i = words1(iota(0)); stj_u32(v0, splat(v94 as u32), |j| (((cx.fp as u64).wrapping_add(8652)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v96 = fla((cx.fp as u64).wrapping_add(8656), 216);
		if ((v29 == 18446744073709551615u64)) {
			v102 = 4294967295u32;
			break 'b27;
		} else {
			v100 = (v29 as u32);
			v102 = v100;
			break 'b27;
		}
	}
	{ let i = words1(iota(0)); stj_u32(v0, splat(v102 as u32), |j| (((cx.fp as u64).wrapping_add(8656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v104 = fla((cx.fp as u64).wrapping_add(15360), 216);
	cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(8448), &v0, 216);
	return ;
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40def9c6e6698b67(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_shr(32u64 as u32);
		v8 = (a0 & 4294967295u64);
		v9 = shr64(a1, (32u64 as u32) % 64);
		v10 = and_r(a1, splat64(4294967295u64 as u64));
		v11 = (v7 != 0u64);
		if v11 {
			v13 = ne64(v9, splat64(0u64 as u64));
			v16 = v13;
			break 'b3;
		} else {
			v16 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v17 = v16;
	v18 = and_r(v2, v17);
	v19 = bic_r(v2, v18);
	v20 = mul64(splat64(v7 as u64), v10);
	v22 = add64(v20, mul64(splat64(v8 as u64), v9));
	v24 = lt64(splat64(4294967295u64 as u64), v22);
	v25 = and_r(v19, v24);
	v26 = orr_r(v18, v25);
	v27 = bic_r(v19, v26);
	v28 = mul64(splat64(v8 as u64), v10);
	v30 = add64(v28, shl64(v22, (32u64 as u32) % 64));
	v32 = lt64(v30, v28);
	v33 = bic_r(v27, v32);
	return bsl_w(v27, bsl_w(v33, v30, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

/// `consolidate_open`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i410a7976fde9be84(cx: Cx) {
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
	i26862b4817a5c104(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `po_joins`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i414665212495d525(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	'b3: {
		v3 = k;
		v10 = lda_u32(add64(a0, splat64(180u64 as u64)), v3);
		v11 = i1dae21915ec2d9ef(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, a0, a1, a2);
		v12 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, a0, v10, v11, splat(4u32 as u32));
		v13 = lda_u64(a1, v3);
		v15 = lda_u32(add64(v13, splat64(436u64 as u64)), v3);
		v17 = ne64(v12, cat_w(v15, R([vdupq_n_u32(0); 1])));
		v18 = v17;
		v19 = and_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v22 = lda_u64(a1, v19);
			v24 = lda_u32(add64(v22, splat64(432u64 as u64)), v19);
			v27 = bsl_r(v19, ne64(v12, cat_w(v24, R([vdupq_n_u32(0); 1]))), v17);
			v30 = v27;
			break 'b3;
		} else {
			v30 = v17;
			break 'b3;
		}
	}
	'b6: {
		v31 = v30;
		v32 = and_r(v3, v31);
		v33 = any(&v32);
		if v33 {
			v35 = lda_u64(a1, v32);
			v37 = lda_u32(add64(v35, splat64(440u64 as u64)), v32);
			v40 = bsl_r(v32, ne64(v12, cat_w(v37, R([vdupq_n_u32(0); 1]))), v30);
			v43 = v40;
			break 'b6;
		} else {
			v43 = v30;
			break 'b6;
		}
	}
	return v43;
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4147a87a9503c76d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v25: R<1>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: R<1>;
	let mut v120: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v143: R<1>;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v189: u64;
	let mut v194: R<1>;
	let mut v195: u32;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v199: R<1>;
	let mut v215: u32;
	let mut v216: bool;
	let mut v200: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v219: bool;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v238: u64;
	let mut v239: bool;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v231: u32;
	let mut v251: u32;
	let mut v252: u64;
	let mut v254: u32;
	let mut v255: bool;
	let mut v259: u32;
	let mut v260: bool;
	let mut v263: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v270: R<1>;
	let mut v274: R<1>;
	let mut v275: u32;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v279: u32;
	let mut v281: u32;
	let mut v287: u32;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v303: R<1>;
	let mut v308: u32;
	let mut v309: u64;
	let mut v311: u32;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v336: R<1>;
	let mut v337: u32;
	let mut v338: R<1>;
	let mut v788: u32;
	let mut v789: R<2>;
	let mut v791: R<2>;
	let mut v321: u32;
	let mut v323: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v339: bool;
	let mut v795: R<1>;
	let mut v796: u32;
	let mut v797: R<1>;
	let mut v326: u32;
	let mut v347: u32;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v341: R<1>;
	let mut v798: bool;
	let mut v949: R<1>;
	let mut v950: u32;
	let mut v951: R<1>;
	let mut v354: u32;
	let mut v360: u32;
	let mut v361: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v800: R<1>;
	let mut v952: bool;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v814: u32;
	let mut v815: bool;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: bool;
	let mut v954: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v431: bool;
	let mut v818: u32;
	let mut v825: u32;
	let mut v828: R<1>;
	let mut v831: R<1>;
	let mut v852: u32;
	let mut v853: u64;
	let mut v854: u32;
	let mut v855: u32;
	let mut v859: R<2>;
	let mut v962: u32;
	let mut v963: bool;
	let mut v375: u32;
	let mut v381: u32;
	let mut v383: R<1>;
	let mut v386: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: bool;
	let mut v863: R<1>;
	let mut v864: u32;
	let mut v865: R<1>;
	let mut v866: R<2>;
	let mut v971: R<1>;
	let mut v967: bool;
	let mut v969: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v439: u32;
	let mut v441: u32;
	let mut v442: u32;
	let mut v456: R<1>;
	let mut v457: u32;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v836: u32;
	let mut v838: R<1>;
	let mut v841: R<1>;
	let mut v867: bool;
	let mut v939: u32;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v975: R<1>;
	let mut v976: bool;
	let mut v1003: u32;
	let mut v1004: R<2>;
	let mut v1006: R<2>;
	let mut v396: u32;
	let mut v397: R<2>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v405: R<1>;
	let mut v460: bool;
	let mut v842: R<1>;
	let mut v843: bool;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: bool;
	let mut v979: u32;
	let mut v985: u64;
	let mut v989: R<1>;
	let mut v992: R<1>;
	let mut v1010: R<1>;
	let mut v1011: u32;
	let mut v1012: R<1>;
	let mut v409: R<2>;
	let mut v410: u64;
	let mut v412: u64;
	let mut v415: R<1>;
	let mut v416: u32;
	let mut v417: R<1>;
	let mut v420: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v845: u32;
	let mut v875: u32;
	let mut v876: bool;
	let mut v993: R<1>;
	let mut v994: bool;
	let mut v1013: bool;
	let mut v1126: u64;
	let mut v1127: u64;
	let mut v422: R<1>;
	let mut v424: u32;
	let mut v472: u32;
	let mut v474: u32;
	let mut v479: u32;
	let mut v483: u32;
	let mut v486: R<1>;
	let mut v487: u32;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v464: bool;
	let mut v892: R<1>;
	let mut v880: u32;
	let mut v887: u32;
	let mut v890: R<1>;
	let mut v996: u32;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1026: bool;
	let mut v1015: R<1>;
	let mut v490: bool;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: bool;
	let mut v1029: u32;
	let mut v1030: bool;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1021: bool;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v574: R<1>;
	let mut v575: u64;
	let mut v578: R<1>;
	let mut v581: R<1>;
	let mut v897: u32;
	let mut v899: R<1>;
	let mut v902: R<1>;
	let mut v1033: bool;
	let mut v1035: R<1>;
	let mut v1038: R<1>;
	let mut v1053: u32;
	let mut v1054: u64;
	let mut v1055: u32;
	let mut v1056: u32;
	let mut v1060: R<2>;
	let mut v503: u32;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v582: R<1>;
	let mut v583: bool;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: bool;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1042: R<1>;
	let mut v1043: R<1>;
	let mut v1044: bool;
	let mut v1064: R<1>;
	let mut v1065: u32;
	let mut v1066: R<1>;
	let mut v1067: R<2>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v508: bool;
	let mut v564: u32;
	let mut v586: u64;
	let mut v587: bool;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: bool;
	let mut v922: R<1>;
	let mut v923: R<2>;
	let mut v1046: u32;
	let mut v1068: bool;
	let mut v1118: u32;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v591: R<1>;
	let mut v927: u32;
	let mut v929: R<1>;
	let mut v930: u32;
	let mut v933: R<2>;
	let mut v924: R<1>;
	let mut v925: bool;
	let mut v1071: R<1>;
	let mut v1072: R<1>;
	let mut v1073: bool;
	let mut v561: u32;
	let mut v524: u32;
	let mut v525: u64;
	let mut v527: u32;
	let mut v594: u32;
	let mut v595: u64;
	let mut v598: R<1>;
	let mut v599: u32;
	let mut v936: u32;
	let mut v1076: u32;
	let mut v1077: bool;
	let mut v532: u32;
	let mut v535: u32;
	let mut v600: bool;
	let mut v1084: R<1>;
	let mut v1081: bool;
	let mut v1082: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1088: R<1>;
	let mut v1089: bool;
	let mut v539: bool;
	let mut v619: R<1>;
	let mut v620: bool;
	let mut v626: R<1>;
	let mut v627: u32;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v1092: u32;
	let mut v1098: u64;
	let mut v1102: R<1>;
	let mut v1103: R<1>;
	let mut v1105: R<1>;
	let mut v1107: R<2>;
	let mut v1110: R<1>;
	let mut v1111: R<2>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: bool;
	let mut v623: u32;
	let mut v630: bool;
	let mut v1112: R<1>;
	let mut v1113: bool;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v547: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: bool;
	let mut v1115: u32;
	let mut v639: u32;
	let mut v641: u32;
	let mut v646: u32;
	let mut v650: u32;
	let mut v653: R<1>;
	let mut v654: u32;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: bool;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: bool;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v670: u32;
	let mut v661: R<1>;
	let mut v662: bool;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v675: bool;
	let mut v779: u32;
	let mut v682: R<1>;
	let mut v683: bool;
	let mut v776: u32;
	let mut v685: u32;
	let mut v686: u32;
	let mut v688: R<1>;
	let mut v693: u32;
	let mut v694: u64;
	let mut v696: u32;
	let mut v701: u32;
	let mut v704: u32;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: bool;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: bool;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v715: R<1>;
	let mut v717: R<2>;
	let mut v720: R<1>;
	let mut v724: R<1>;
	let mut v728: R<1>;
	let mut v730: R<2>;
	let mut v747: R<1>;
	let mut v748: u32;
	let mut v749: bool;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: bool;
	let mut v764: u32;
	let mut v765: R<1>;
	let mut v769: R<1>;
	let mut v770: bool;
	let mut v754: R<1>;
	let mut v756: R<1>;
	let mut v773: u32;
	v25 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(49152);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(8u32) as u32), a28);
			v120 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v115, splat(v120 as u32));
			v122 = v121;
			v123 = bic_r(v25, v122);
			v124 = any(&v123);
			if v124 {
				'b8: {
					v127 = (((v112.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v128 = (v127 != 0u32);
					if v128 {
						v143 = splat(if v128 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v139 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v141 = bsl_r(v123, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v143 = v141;
						break 'b8;
					}
				}
				v144 = bsl_r(v123, v143, v121);
				v131 = v144;
				break 'b7;
			} else {
				v131 = v121;
				break 'b7;
			}
		}
		v132 = v131;
		v133 = and_r(v25, v132);
		v134 = bic_r(v25, v133);
		v135 = any(&v134);
		if v135 {
			v147 = cne_r(v115, splat(0u32 as u32));
			v148 = and_r(v134, v147);
			v149 = orr_r(v133, v148);
			v150 = bic_r(v134, v149);
			v151 = any(&v150);
			if v151 {
				v155 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v156 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v155);
				v158 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v159 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v158);
				v161 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v162 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v161);
				v164 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v165 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v164);
				v167 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v168 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v167);
				v170 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v171 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v170);
				v172 = (((v104 as u64)) as *const u32).read_unaligned();
				v174 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v176 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v177 = (cx.fp as u64).wrapping_add(22528);
				v178 = v101.wrapping_add(56u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v179);
				v181 = v101.wrapping_add(60u64);
				v182 = (((v181 as u64)) as *const u32).read_unaligned();
				v183 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v182);
				v185 = (((v101.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v186 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v185);
				v187 = (cx.fp as u64).wrapping_add(24320);
				i0ec8fdd2d15a0caa(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32, v186);
				v189 = (cx.fp as u64).wrapping_add(35840);
				core::ptr::copy((v189 as u64) as *const u8, (v187 as u64) as *mut u8, 56);
				core::ptr::copy((v187 as u64) as *const u8, (v177 as u64) as *mut u8, 56);
				(v194, v195, v196) = (v150, 0u32, splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v197 = any(&v194);
						if v197 {
							v210 = splat(if ((v195 < v176)) { u32::MAX } else { 0 });
							v211 = and_r(v194, v210);
							v212 = any(&v211);
							if v212 {
								'b23: {
									v215 = i5f79513eccbe5348(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v211, v156, v165, v168, v195, v172, v174);
									v216 = (v215 != 4294967295u32);
									if v216 {
										v219 = ice81817f7d6ac388(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v211, v156, v165, v168, v195, v172);
										v220 = bsl_r(v211, splat(if v219 { u32::MAX } else { 0 }), splat(if v216 { u32::MAX } else { 0 }));
										v223 = v220;
										break 'b23;
									} else {
										v223 = splat(if v216 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								v224 = v223;
								v225 = and_r(v211, v224);
								v227 = bsl_r(v225, add_r(v196, splat(1u32 as u32)), v196);
								v228 = bic_r(v211, v149);
								v229 = any(&v228);
								if v229 {
									v231 = v195.wrapping_add(1u32);
									(v194, v195, v196) = (v228, v231, v227);
									continue 'l13;
								} else {
									v199 = v227;
									break 'b18;
								}
							} else {
								v199 = v196;
								break 'b18;
							}
						} else {
							v199 = v196;
							break 'b18;
						}
					}
					'b24: {
						v200 = (((v178 as u64)) as *const u32).read_unaligned();
						v201 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v200);
						v203 = (((v201.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v204 = cgt_r(v199, splat(0u32 as u32));
						v205 = v204;
						v206 = and_r(v150, v205);
						v207 = any(&v206);
						if v207 {
							v238 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v203 as u32), v199))), R([vdupq_n_u32(0); 1])))[first(&v206) & 7] as u64);
							v239 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v206, v112, 14u32, v238);
							v241 = bsl_r(v206, splat(if ((!v239)) { u32::MAX } else { 0 }), v204);
							v244 = v241;
							break 'b24;
						} else {
							v244 = v204;
							break 'b24;
						}
					}
					v245 = v244;
					v246 = and_r(v150, v245);
					v247 = orr_r(v149, v246);
					v248 = bic_r(v150, v247);
					v249 = any(&v248);
					if v249 {
						'b31: {
							v251 = (((v178 as u64)) as *const u32).read_unaligned();
							v252 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v248, v87, v251);
							v254 = (((v252.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v255 = (v254 != 0u32);
							if v255 {
								v259 = (((v252.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v260 = (v259 == 0u32);
								v263 = v260;
								break 'b31;
							} else {
								v263 = v255;
								break 'b31;
							}
						}
						'b36: {
							v264 = splat(if v263 { u32::MAX } else { 0 });
							v265 = and_r(v248, v264);
							v266 = any(&v265);
							if v266 {
								'b38: {
									if v266 {
										(v274, v275, v276, v277) = (v265, 0u32, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
										'l37: loop {
											'b49: {
												v279 = v174.wrapping_mul(8u32).wrapping_add(v275);
												v281 = (((base_on(&v274, (v165.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
												v287 = (((base_on(&v274, (v165.wrapping_add(((v281.wrapping_add(128u32.wrapping_mul(v279)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v290 = splat(if ((!((v287 != 0u32)))) { u32::MAX } else { 0 });
												v291 = and_r(v274, v290);
												v292 = bic_r(v274, v291);
												v293 = bic_r(v292, v247);
												v294 = any(&v293);
												if v294 {
													v303 = bsl_r(v293, splat(if true { u32::MAX } else { 0 }), v276);
													v308 = (((v101.wrapping_add((((5u32.wrapping_add(v275) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v309 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v293, v87, v308);
													v311 = (((v309.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
													if ((v311 == 810440018u32)) {
														v321 = (((v309.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
														v323 = bsl_r(v293, add_r(v277, splat(v321 as u32)), v277);
														(v315, v316) = (v303, v323);
														break 'b49;
													} else {
														(v315, v316) = (v303, v277);
														break 'b49;
													}
												} else {
													(v315, v316) = (v276, v277);
													break 'b49;
												}
											}
											v317 = bic_r(v274, v247);
											v318 = any(&v317);
											if v318 {
												v326 = v275.wrapping_add(1u32);
												if v318 {
													if ((v326 < 8u32)) {
														(v274, v275, v276, v277) = (v317, v326, v315, v316);
														continue 'l37;
													} else {
														(v296, v297) = (v316, v315);
														break 'b38;
													}
												} else {
													(v296, v297) = (v316, v315);
													break 'b38;
												}
											} else {
												(v296, v297) = (v316, v315);
												break 'b38;
											}
										}
									} else {
										(v296, v297) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
										break 'b38;
									}
								}
								v298 = bic_r(v265, v247);
								v299 = any(&v298);
								if v299 {
									(v336, v337, v338) = (v298, 0u32, v296);
									'l50: loop {
										'b64: {
											v339 = any(&v336);
											if v339 {
												v347 = (((v165.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
												v349 = splat(if ((v337 < v347)) { u32::MAX } else { 0 });
												v350 = and_r(v336, v349);
												v351 = any(&v350);
												if v351 {
													'b79: {
														v354 = 8u32.wrapping_mul(v337);
														v360 = (((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v354.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v361 = (v360 != 4294967295u32);
														if v361 {
															v366 = bsl_r(v350, splat(if ((v360.checked_div(8u32).unwrap_or(0) == v174)) { u32::MAX } else { 0 }), splat(if v361 { u32::MAX } else { 0 }));
															v369 = v366;
															break 'b79;
														} else {
															v369 = splat(if v361 { u32::MAX } else { 0 });
															break 'b79;
														}
													}
													'b100: {
														v370 = v369;
														v371 = and_r(v350, v370);
														v372 = any(&v371);
														if v372 {
															v375 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v381 = (((v165.wrapping_add(((v375.wrapping_add(128u32.wrapping_mul(v360)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v383 = bsl_r(v371, splat(if ((v381 != 0u32)) { u32::MAX } else { 0 }), v369);
															v386 = v383;
															break 'b100;
														} else {
															v386 = v369;
															break 'b100;
														}
													}
													'b126: {
														v387 = v386;
														v388 = and_r(v350, v387);
														v389 = any(&v388);
														if v389 {
															'b139: {
																v396 = (((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v354.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v397 = fla((cx.fp as u64).wrapping_add(32256), 176);
																cpy(at((cx.fp as u64).wrapping_add(32256), iota(0), 176), [(v87 as u64); 8], &v388, 176);
																v400 = splat(if ((v396 == 4294967295u32)) { u32::MAX } else { 0 });
																v401 = bic_r(v388, v400);
																v402 = any(&v401);
																if v402 {
																	v409 = fla((cx.fp as u64).wrapping_add(38144), 80);
																	v410 = (l64(v397)[first(&v401) & 7] as u64);
																	i5441522481394be4(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v401, v410, v396);
																	v412 = (cx.fp as u64).wrapping_add(50176);
																	cpy(at((cx.fp as u64).wrapping_add(38144), iota(0), 80), [(v412 as u64); 8], &v401, 80);
																	v415 = ld_u32(((cx.fp as u64).wrapping_add(38144).wrapping_add(48u64)) as *const u8, iota(0), 80);
																	v416 = (((cx.fp as u64).wrapping_add(38144).wrapping_add(48u64).wrapping_add(first(&v401) as u64 * 80)) as *const u32).read_unaligned();
																	v417 = bsl_r(v401, splat(v416 as u32), splat(0u32 as u32));
																	v420 = v417;
																	break 'b139;
																} else {
																	v420 = splat(0u32 as u32);
																	break 'b139;
																}
															}
															v422 = bsl_r(v388, add_r(v338, v420), v338);
															v405 = v422;
															break 'b126;
														} else {
															v405 = v338;
															break 'b126;
														}
													}
													v406 = bic_r(v350, v247);
													v407 = any(&v406);
													if v407 {
														v424 = v337.wrapping_add(1u32);
														(v336, v337, v338) = (v406, v424, v405);
														continue 'l50;
													} else {
														v341 = v405;
														break 'b64;
													}
												} else {
													v341 = v338;
													break 'b64;
												}
											} else {
												v341 = v338;
												break 'b64;
											}
										}
										v342 = v297;
										v343 = and_r(v298, v342);
										v344 = any(&v343);
										if v344 {
											(v429, v430) = (v343, splat(16u32 as u32));
											'l80: loop {
												'b103: {
													v431 = any(&v429);
													if v431 {
														v446 = clt_r(v430, mul_r(splat(2u32 as u32), v341));
														v447 = and_r(v429, v446);
														v448 = any(&v447);
														if v448 {
															v452 = bsl_r(v447, mul_r(v430, splat(2u32 as u32)), v430);
															v453 = bic_r(v447, v247);
															(v429, v430) = (v453, v452);
															continue 'l80;
														} else {
															break 'b103;
														}
													} else {
														break 'b103;
													}
												}
												v433 = bic_r(v343, v247);
												v435 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v430));
												v436 = add_r(v435, splat(4u32 as u32));
												v437 = add_r(v436, splat(160u32 as u32));
												v439 = (((base_on(&v433, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
												v441 = (((base_on(&v433, (v156.wrapping_add(528u64) as u64)) as u64)) as *const u32).read_unaligned();
												v442 = v439.wrapping_add(v441);
												(v456, v457, v458, v459) = (v433, 0u32, splat(0u32 as u32), v437);
												'l114: loop {
													'b144: {
														v460 = any(&v456);
														if v460 {
															v467 = splat(if ((v457 < v442)) { u32::MAX } else { 0 });
															v468 = and_r(v456, v467);
															v469 = any(&v468);
															if v469 {
																v472 = ic4247d331e9abaa8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v468, v156, v457);
																v474 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																v479 = (((v156.wrapping_add(((v474.wrapping_add(4u32.wrapping_mul(v472)) as u64))) as u64)) as *const u32).read_unaligned();
																v483 = (((v156.wrapping_add(((v479.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																(v486, v487, v488, v489) = (v468, 1u32, v458, v459);
																'l151: loop {
																	'b170: {
																		v490 = any(&v486);
																		if v490 {
																			v498 = splat(if ((v487 < v483)) { u32::MAX } else { 0 });
																			v499 = and_r(v486, v498);
																			v500 = any(&v499);
																			if v500 {
																				'b190: {
																					v503 = ib9772d7eaa330fe0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v499, v156, v165, v174, v457, v487);
																					if ((v503 == 0u32)) {
																						(v513, v514) = (v488, v489);
																						break 'b190;
																					} else {
																						v508 = i6db07bd0b30f4ab0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v499, v156, v165, v174, v457, v487, v503);
																						if ((!v508)) {
																							(v513, v514) = (v488, v489);
																							break 'b190;
																						} else {
																							if v500 {
																								'b219: {
																									v524 = (((v101.wrapping_add((((5u32.wrapping_add(((v503.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v525 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v499, v87, v524);
																									v527 = (((v525.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																									if ((v527 == 810440018u32)) {
																										v532 = (((v525.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																										v535 = v532;
																										break 'b219;
																									} else {
																										v535 = 0u32;
																										break 'b219;
																									}
																								}
																								(v537, v538) = (v499, splat(16u32 as u32));
																								'l223: loop {
																									'b237: {
																										v539 = any(&v537);
																										if v539 {
																											v551 = clt_r(v538, splat(2u32.wrapping_mul(v535) as u32));
																											v552 = and_r(v537, v551);
																											v553 = any(&v552);
																											if v553 {
																												v557 = bsl_r(v552, mul_r(v538, splat(2u32 as u32)), v538);
																												v558 = bic_r(v552, v247);
																												(v537, v538) = (v558, v557);
																												continue 'l223;
																											} else {
																												break 'b237;
																											}
																										} else {
																											break 'b237;
																										}
																									}
																									v541 = bic_r(v499, v247);
																									v543 = bsl_r(v541, add_r(v488, splat(1u32 as u32)), v488);
																									v547 = bsl_r(v541, add_r(v489, mul_r(splat(4u32 as u32), add_r(v538, splat(v535 as u32)))), v489);
																									(v513, v514) = (v543, v547);
																									break 'b190;
																								}
																							} else {
																								(v513, v514) = (v488, v489);
																								break 'b190;
																							}
																						}
																					}
																				}
																				v515 = bic_r(v499, v247);
																				v516 = any(&v515);
																				if v516 {
																					v561 = v487.wrapping_add(1u32);
																					(v486, v487, v488, v489) = (v515, v561, v513, v514);
																					continue 'l151;
																				} else {
																					(v492, v493) = (v513, v514);
																					break 'b170;
																				}
																			} else {
																				(v492, v493) = (v488, v489);
																				break 'b170;
																			}
																		} else {
																			(v492, v493) = (v488, v489);
																			break 'b170;
																		}
																	}
																	v494 = bic_r(v468, v247);
																	v495 = any(&v494);
																	if v495 {
																		v564 = v457.wrapping_add(1u32);
																		(v456, v457, v458, v459) = (v494, v564, v492, v493);
																		continue 'l114;
																	} else {
																		(v462, v463) = (v492, v493);
																		break 'b144;
																	}
																}
															} else {
																(v462, v463) = (v458, v459);
																break 'b144;
															}
														} else {
															(v462, v463) = (v458, v459);
															break 'b144;
														}
													}
													v464 = any(&v433);
													if v464 {
														'b171: {
															v568 = cgt_r(v462, splat(8u32 as u32));
															v569 = and_r(v433, v568);
															v570 = any(&v569);
															if v570 {
																{ let a = [(v252.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v569); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																v575 = v112.wrapping_add(360u64);
																(((v575 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																v578 = orr_r(v247, v569);
																v581 = v578;
																break 'b171;
															} else {
																v581 = v247;
																break 'b171;
															}
														}
														v582 = bic_r(v433, v581);
														v583 = any(&v582);
														if v583 {
															v586 = (l64(cat_w(v463, R([vdupq_n_u32(0); 1])))[first(&v582) & 7] as u64);
															v587 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v582, v112, 15u32, v586);
															if ((!v587)) {
																v591 = orr_r(v581, v582);
																v270 = v591;
																break 'b36;
															} else {
																if v583 {
																	v594 = (((v181 as u64)) as *const u32).read_unaligned();
																	v595 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v582, v87, v594);
																	(v598, v599) = (v582, 0u32);
																	'l216: loop {
																		'b226: {
																			v600 = any(&v598);
																			if v600 {
																				v609 = clt_r(splat(v599 as u32), v430);
																				v610 = and_r(v598, v609);
																				v611 = any(&v610);
																				if v611 {
																					(((v595.wrapping_add(((328u32.wrapping_add(4u32.wrapping_mul(v599)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																					v619 = bic_r(v610, v581);
																					v620 = any(&v619);
																					if v620 {
																						v623 = v599.wrapping_add(1u32);
																						(v598, v599) = (v619, v623);
																						continue 'l216;
																					} else {
																						break 'b226;
																					}
																				} else {
																					break 'b226;
																				}
																			} else {
																				break 'b226;
																			}
																		}
																		(((v595.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v430)[last(&v582)] as u32));
																		{ let i = words1(v435); stj_u32(v582, v462, |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v626, v627, v628, v629) = (v582, 0u32, splat(0u32 as u32), v437);
																		'l233: loop {
																			'b244: {
																				v630 = any(&v626);
																				if v630 {
																					v634 = splat(if ((v627 < v442)) { u32::MAX } else { 0 });
																					v635 = and_r(v626, v634);
																					v636 = any(&v635);
																					if v636 {
																						v639 = ic4247d331e9abaa8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v635, v156, v627);
																						v641 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																						v646 = (((v156.wrapping_add(((v641.wrapping_add(4u32.wrapping_mul(v639)) as u64))) as u64)) as *const u32).read_unaligned();
																						v650 = (((v156.wrapping_add(((v646.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																						(v653, v654, v655, v656) = (v635, 1u32, v628, v629);
																						'l245: loop {
																							'b252: {
																								v657 = any(&v653);
																								if v657 {
																									v665 = splat(if ((v654 < v650)) { u32::MAX } else { 0 });
																									v666 = and_r(v653, v665);
																									v667 = any(&v666);
																									if v667 {
																										'b257: {
																											v670 = ib9772d7eaa330fe0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v666, v156, v165, v174, v627, v654);
																											if ((v670 == 0u32)) {
																												(v680, v681) = (v655, v656);
																												break 'b257;
																											} else {
																												v675 = i6db07bd0b30f4ab0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v666, v156, v165, v174, v627, v654, v670);
																												if ((!v675)) {
																													(v680, v681) = (v655, v656);
																													break 'b257;
																												} else {
																													if v667 {
																														'b266: {
																															v685 = v670.wrapping_sub(1u32);
																															v686 = (v685 & 255u32);
																															v688 = add_r(v436, mul_r(splat(20u32 as u32), v655));
																															v693 = (((v101.wrapping_add((((5u32.wrapping_add(v686) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																															v694 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v666, v87, v693);
																															v696 = (((v694.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																															if ((v696 == 810440018u32)) {
																																v701 = (((v694.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																v704 = v701;
																																break 'b266;
																															} else {
																																v704 = 0u32;
																																break 'b266;
																															}
																														}
																														(v706, v707) = (v666, splat(16u32 as u32));
																														'l267: loop {
																															'b272: {
																																v708 = any(&v706);
																																if v708 {
																																	v737 = clt_r(v707, splat(2u32.wrapping_mul(v704) as u32));
																																	v738 = and_r(v706, v737);
																																	v739 = any(&v738);
																																	if v739 {
																																		v743 = bsl_r(v738, mul_r(v707, splat(2u32 as u32)), v707);
																																		v744 = bic_r(v738, v581);
																																		(v706, v707) = (v744, v743);
																																		continue 'l267;
																																	} else {
																																		break 'b272;
																																	}
																																} else {
																																	break 'b272;
																																}
																															}
																															v710 = bic_r(v666, v581);
																															v711 = add_r(v688, splat(0u32 as u32));
																															{ let i = words1(v711); stj_u32(v710, splat(v686 as u32), |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v715 = add_r(v688, splat(4u32 as u32));
																															v717 = add64(splat64(v595 as u64), cat_w(v715, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v715); stj_u32(v710, splat(v685.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v720 = add_r(v688, splat(8u32 as u32));
																															{ let i = words1(v720); stj_u32(v710, v707, |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v724 = add_r(v688, splat(12u32 as u32));
																															{ let i = words1(v724); stj_u32(v710, v656, |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v728 = add_r(v688, splat(16u32 as u32));
																															v730 = add64(splat64(v595 as u64), cat_w(v728, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v728); stj_u32(v710, add_r(v656, mul_r(splat(4u32 as u32), v707)), |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															(v747, v748) = (v710, 0u32);
																															'l273: loop {
																																'b278: {
																																	v749 = any(&v747);
																																	if v749 {
																																		v759 = clt_r(splat(v748 as u32), v707);
																																		v760 = and_r(v747, v759);
																																		v761 = any(&v760);
																																		if v761 {
																																			v764 = 4u32.wrapping_mul(v748);
																																			v765 = add_r(v656, splat(v764 as u32));
																																			{ let i = words1(v765); stj_u32(v760, splat(0u32 as u32), |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																			v769 = bic_r(v760, v581);
																																			v770 = any(&v769);
																																			if v770 {
																																				v773 = v748.wrapping_add(1u32);
																																				(v747, v748) = (v769, v773);
																																				continue 'l273;
																																			} else {
																																				break 'b278;
																																			}
																																		} else {
																																			break 'b278;
																																		}
																																	} else {
																																		break 'b278;
																																	}
																																}
																																v754 = bsl_r(v710, add_r(v656, mul_r(splat(4u32 as u32), add_r(v707, splat(v704 as u32)))), v656);
																																v756 = bsl_r(v710, add_r(v655, splat(1u32 as u32)), v655);
																																(v680, v681) = (v756, v754);
																																break 'b257;
																															}
																														}
																													} else {
																														(v680, v681) = (v655, v656);
																														break 'b257;
																													}
																												}
																											}
																										}
																										v682 = bic_r(v666, v581);
																										v683 = any(&v682);
																										if v683 {
																											v776 = v654.wrapping_add(1u32);
																											(v653, v654, v655, v656) = (v682, v776, v680, v681);
																											continue 'l245;
																										} else {
																											(v659, v660) = (v680, v681);
																											break 'b252;
																										}
																									} else {
																										(v659, v660) = (v655, v656);
																										break 'b252;
																									}
																								} else {
																									(v659, v660) = (v655, v656);
																									break 'b252;
																								}
																							}
																							v661 = bic_r(v635, v581);
																							v662 = any(&v661);
																							if v662 {
																								v779 = v627.wrapping_add(1u32);
																								(v626, v627, v628, v629) = (v661, v779, v659, v660);
																								continue 'l233;
																							} else {
																								break 'b244;
																							}
																						}
																					} else {
																						break 'b244;
																					}
																				} else {
																					break 'b244;
																				}
																			}
																			if v583 {
																				(((v252.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v430)[last(&v582)] as u32));
																				v270 = v581;
																				break 'b36;
																			} else {
																				v270 = v581;
																				break 'b36;
																			}
																		}
																	}
																} else {
																	v270 = v581;
																	break 'b36;
																}
															}
														} else {
															v270 = v581;
															break 'b36;
														}
													} else {
														v270 = v247;
														break 'b36;
													}
												}
											}
										} else {
											v270 = v247;
											break 'b36;
										}
									}
								} else {
									v270 = v247;
									break 'b36;
								}
							} else {
								v270 = v247;
								break 'b36;
							}
						}
						v271 = bic_r(v248, v270);
						v272 = any(&v271);
						if v272 {
							'b52: {
								if v272 {
									(v788, v789) = (0u32, splat64(0u64 as u64));
									'l51: loop {
										(v795, v796, v797) = (v271, 0u32, splat(0u32 as u32));
										'l57: loop {
											'b76: {
												v798 = any(&v795);
												if v798 {
													v809 = splat(if ((v796 < v176)) { u32::MAX } else { 0 });
													v810 = and_r(v795, v809);
													v811 = any(&v810);
													if v811 {
														'b92: {
															v814 = iede254e24bf1fa9c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v810, v87, v156, v159, v162, v165, v177, v168, v171, v796, v172, v174);
															v815 = (v814 != 4294967295u32);
															if v815 {
																v818 = i72bc45ae36d16264(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v810, v156, v165, v168, v796, v172);
																v825 = (((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v818).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v828 = bsl_r(v810, splat(if ((v825.checked_rem(8u32).unwrap_or(0) == v788)) { u32::MAX } else { 0 }), splat(if v815 { u32::MAX } else { 0 }));
																v831 = v828;
																break 'b92;
															} else {
																v831 = splat(if v815 { u32::MAX } else { 0 });
																break 'b92;
															}
														}
														'b115: {
															v832 = v831;
															v833 = and_r(v810, v832);
															v834 = any(&v833);
															if v834 {
																v836 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v833, v171, v814);
																v838 = bsl_r(v833, add_r(v797, splat(v836 as u32)), v797);
																v841 = v838;
																break 'b115;
															} else {
																v841 = v797;
																break 'b115;
															}
														}
														v842 = bic_r(v810, v270);
														v843 = any(&v842);
														if v843 {
															v845 = v796.wrapping_add(1u32);
															(v795, v796, v797) = (v842, v845, v841);
															continue 'l57;
														} else {
															v800 = v841;
															break 'b76;
														}
													} else {
														v800 = v797;
														break 'b76;
													}
												} else {
													v800 = v797;
													break 'b76;
												}
											}
											'b95: {
												v802 = ceq_r(v800, splat(0u32 as u32));
												v803 = and_r(v271, v802);
												v804 = bic_r(v271, v803);
												v805 = bic_r(v804, v270);
												v806 = any(&v805);
												if v806 {
													'b106: {
														v852 = (((v101.wrapping_add((((5u32.wrapping_add(v788) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v853 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v805, v87, v852);
														v854 = (words1(v800)[first(&v805) & 7] as u32);
														v855 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v805, v853, v854);
														if ((v855 == 4294967295u32)) {
															(v863, v864, v865, v866) = (v805, 0u32, splat(268435455u32 as u32), v789);
															break 'b106;
														} else {
															(v863, v864, v865, v866) = (v805, 0u32, splat(v855 as u32), v789);
															break 'b106;
														}
													}
													'l106: loop {
														v867 = any(&v863);
														if v867 {
															v870 = splat(if ((v864 < v176)) { u32::MAX } else { 0 });
															v871 = and_r(v863, v870);
															v872 = any(&v871);
															if v872 {
																'b154: {
																	v875 = iede254e24bf1fa9c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v871, v87, v156, v159, v162, v165, v177, v168, v171, v864, v172, v174);
																	v876 = (v875 == 4294967295u32);
																	if v876 {
																		v892 = splat(if v876 { u32::MAX } else { 0 });
																		break 'b154;
																	} else {
																		v880 = i72bc45ae36d16264(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v871, v156, v165, v168, v864, v172);
																		v887 = (((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v880).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																		v890 = bsl_r(v871, splat(if ((v887.checked_rem(8u32).unwrap_or(0) != v788)) { u32::MAX } else { 0 }), splat(if v876 { u32::MAX } else { 0 }));
																		v892 = v890;
																		break 'b154;
																	}
																}
																'b172: {
																	v893 = v892;
																	v894 = bic_r(v871, v893);
																	v895 = any(&v894);
																	if v895 {
																		v897 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v894, v171, v875);
																		v899 = bsl_r(v894, splat(if ((v897 == 0u32)) { u32::MAX } else { 0 }), v892);
																		v902 = v899;
																		break 'b172;
																	} else {
																		v902 = v892;
																		break 'b172;
																	}
																}
																'b197: {
																	v903 = v902;
																	v904 = and_r(v871, v903);
																	v905 = bic_r(v871, v904);
																	v906 = bic_r(v905, v270);
																	v907 = any(&v906);
																	if v907 {
																		(((v171.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v875).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v865)[last(&v906)] as u32));
																		v917 = cne_r(v865, splat(268435455u32 as u32));
																		v918 = and_r(v906, v917);
																		v919 = any(&v918);
																		if v919 {
																			v927 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v918, v171, v875);
																			v929 = bsl_r(v918, add_r(v865, splat(v927 as u32)), v865);
																			v930 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v918, v171, v875);
																			v933 = bsl_w(v918, add64(v866, splat64(((v930 as u64)) as u64)), v866);
																			(v922, v923) = (v929, v933);
																			break 'b197;
																		} else {
																			(v922, v923) = (v865, v866);
																			break 'b197;
																		}
																	} else {
																		(v922, v923) = (v865, v866);
																		break 'b197;
																	}
																}
																v924 = bic_r(v871, v270);
																v925 = any(&v924);
																if v925 {
																	v936 = v864.wrapping_add(1u32);
																	(v863, v864, v865, v866) = (v924, v936, v922, v923);
																	continue 'l106;
																} else {
																	v859 = v923;
																	break 'b95;
																}
															} else {
																v859 = v866;
																break 'b95;
															}
														} else {
															v859 = v866;
															break 'b95;
														}
													}
												} else {
													v859 = v789;
													break 'b95;
												}
											}
											if v272 {
												v939 = v788.wrapping_add(1u32);
												if v272 {
													if ((v939 < 8u32)) {
														(v788, v789) = (v939, v859);
														continue 'l51;
													} else {
														v791 = v859;
														break 'b52;
													}
												} else {
													v791 = v859;
													break 'b52;
												}
											} else {
												v791 = v859;
												break 'b52;
											}
										}
									}
								} else {
									v791 = splat64(0u64 as u64);
									break 'b52;
								}
							}
							if v272 {
								(v949, v950, v951) = (v271, 0u32, splat(v203 as u32));
								'l67: loop {
									'b87: {
										v952 = any(&v949);
										if v952 {
											v957 = splat(if ((v950 < v176)) { u32::MAX } else { 0 });
											v958 = and_r(v949, v957);
											v959 = any(&v958);
											if v959 {
												'b109: {
													v962 = i5f79513eccbe5348(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v958, v156, v165, v168, v950, v172, v174);
													v963 = (v962 == 4294967295u32);
													if v963 {
														v971 = splat(if v963 { u32::MAX } else { 0 });
														break 'b109;
													} else {
														v967 = ice81817f7d6ac388(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v958, v156, v165, v168, v950, v172);
														v969 = bsl_r(v958, splat(if ((!v967)) { u32::MAX } else { 0 }), splat(if v963 { u32::MAX } else { 0 }));
														v971 = v969;
														break 'b109;
													}
												}
												'b135: {
													v972 = v971;
													v973 = and_r(v958, v972);
													v974 = bic_r(v958, v973);
													v975 = bic_r(v974, v270);
													v976 = any(&v975);
													if v976 {
														v979 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
														v985 = v168.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v979.wrapping_mul(v950).wrapping_add(3u32))) as u64)));
														(((v985 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v951))[last(&v975)] as u32));
														v989 = bsl_r(v975, add_r(v951, splat(1u32 as u32)), v951);
														v992 = v989;
														break 'b135;
													} else {
														v992 = v951;
														break 'b135;
													}
												}
												v993 = bic_r(v958, v270);
												v994 = any(&v993);
												if v994 {
													v996 = v950.wrapping_add(1u32);
													(v949, v950, v951) = (v993, v996, v992);
													continue 'l67;
												} else {
													v954 = v992;
													break 'b87;
												}
											} else {
												v954 = v951;
												break 'b87;
											}
										} else {
											v954 = v951;
											break 'b87;
										}
									}
									if v272 {
										'b123: {
											(((v252.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v954)[last(&v271)] as u32));
											if v272 {
												(v1003, v1004) = (0u32, v791);
												'l122: loop {
													(v1010, v1011, v1012) = (v271, 0u32, splat(0u32 as u32));
													'l136: loop {
														'b157: {
															v1013 = any(&v1010);
															if v1013 {
																v1024 = splat(if ((v1011 < v176)) { u32::MAX } else { 0 });
																v1025 = and_r(v1010, v1024);
																v1026 = any(&v1025);
																if v1026 {
																	'b173: {
																		v1029 = i5f79513eccbe5348(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1025, v156, v165, v168, v1011, v172, v174);
																		v1030 = (v1029 == v1003);
																		if v1030 {
																			v1033 = ice81817f7d6ac388(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1025, v156, v165, v168, v1011, v172);
																			v1035 = bsl_r(v1025, splat(if ((!v1033)) { u32::MAX } else { 0 }), splat(if v1030 { u32::MAX } else { 0 }));
																			v1038 = v1035;
																			break 'b173;
																		} else {
																			v1038 = splat(if v1030 { u32::MAX } else { 0 });
																			break 'b173;
																		}
																	}
																	v1039 = v1038;
																	v1040 = and_r(v1025, v1039);
																	v1042 = bsl_r(v1040, add_r(v1012, splat(1u32 as u32)), v1012);
																	v1043 = bic_r(v1025, v270);
																	v1044 = any(&v1043);
																	if v1044 {
																		v1046 = v1011.wrapping_add(1u32);
																		(v1010, v1011, v1012) = (v1043, v1046, v1042);
																		continue 'l136;
																	} else {
																		v1015 = v1042;
																		break 'b157;
																	}
																} else {
																	v1015 = v1012;
																	break 'b157;
																}
															} else {
																v1015 = v1012;
																break 'b157;
															}
														}
														'b176: {
															v1017 = ceq_r(v1015, splat(0u32 as u32));
															v1018 = and_r(v271, v1017);
															v1019 = bic_r(v271, v1018);
															v1020 = bic_r(v1019, v270);
															v1021 = any(&v1020);
															if v1021 {
																'b187: {
																	v1053 = (((v101.wrapping_add((((5u32.wrapping_add(v1003) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	v1054 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1020, v87, v1053);
																	v1055 = (words1(v1015)[first(&v1020) & 7] as u32);
																	v1056 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1020, v1054, v1055);
																	if ((v1056 == 4294967295u32)) {
																		(v1064, v1065, v1066, v1067) = (v1020, 0u32, splat(268435455u32 as u32), v1004);
																		break 'b187;
																	} else {
																		(v1064, v1065, v1066, v1067) = (v1020, 0u32, splat(v1056 as u32), v1004);
																		break 'b187;
																	}
																}
																'l187: loop {
																	v1068 = any(&v1064);
																	if v1068 {
																		v1071 = splat(if ((v1065 < v176)) { u32::MAX } else { 0 });
																		v1072 = and_r(v1064, v1071);
																		v1073 = any(&v1072);
																		if v1073 {
																			'b222: {
																				v1076 = i5f79513eccbe5348(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1072, v156, v165, v168, v1065, v172, v174);
																				v1077 = (v1076 != v1003);
																				if v1077 {
																					v1084 = splat(if v1077 { u32::MAX } else { 0 });
																					break 'b222;
																				} else {
																					v1081 = ice81817f7d6ac388(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1072, v156, v165, v168, v1065, v172);
																					v1082 = bsl_r(v1072, splat(if v1081 { u32::MAX } else { 0 }), splat(if v1077 { u32::MAX } else { 0 }));
																					v1084 = v1082;
																					break 'b222;
																				}
																			}
																			'b234: {
																				v1085 = v1084;
																				v1086 = and_r(v1072, v1085);
																				v1087 = bic_r(v1072, v1086);
																				v1088 = bic_r(v1087, v270);
																				v1089 = any(&v1088);
																				if v1089 {
																					v1092 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1098 = v168.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1092.wrapping_mul(v1065).wrapping_add(3u32))) as u64)));
																					(((v1098 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v1066))[last(&v1088)] as u32));
																					v1102 = cne_r(v1066, splat(268435455u32 as u32));
																					v1103 = and_r(v1088, v1102);
																					v1105 = bsl_r(v1103, add_r(v1066, splat(1u32 as u32)), v1066);
																					v1107 = bsl_w(v1103, add64(v1067, splat64(1u64 as u64)), v1067);
																					(v1110, v1111) = (v1105, v1107);
																					break 'b234;
																				} else {
																					(v1110, v1111) = (v1066, v1067);
																					break 'b234;
																				}
																			}
																			v1112 = bic_r(v1072, v270);
																			v1113 = any(&v1112);
																			if v1113 {
																				v1115 = v1065.wrapping_add(1u32);
																				(v1064, v1065, v1066, v1067) = (v1112, v1115, v1110, v1111);
																				continue 'l187;
																			} else {
																				v1060 = v1111;
																				break 'b176;
																			}
																		} else {
																			v1060 = v1067;
																			break 'b176;
																		}
																	} else {
																		v1060 = v1067;
																		break 'b176;
																	}
																}
															} else {
																v1060 = v1004;
																break 'b176;
															}
														}
														if v272 {
															v1118 = v1003.wrapping_add(1u32);
															if v272 {
																if ((v1118 < 8u32)) {
																	(v1003, v1004) = (v1118, v1060);
																	continue 'l122;
																} else {
																	v1006 = v1060;
																	break 'b123;
																}
															} else {
																v1006 = v1060;
																break 'b123;
															}
														} else {
															v1006 = v1060;
															break 'b123;
														}
													}
												}
											} else {
												v1006 = v791;
												break 'b123;
											}
										}
										if v272 {
											v1126 = v252.wrapping_add(344u64);
											v1127 = (((v1126 as u64)) as *const u64).read_unaligned();
											(((v1126 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1127 as u64), v1006))[last(&v271)] as u64));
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

/// `clif_f16_column`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i414b4f81fd53c055(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v35: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v39: u32;
	let mut v46: u32;
	let mut v48: u32;
	'b3: {
		v1 = k;
		v15 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v16 = a4.wrapping_mul(v15);
		v21 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v22 = v16.wrapping_add(v21);
		if ((a3 == 0u32)) {
			v35 = v22;
			break 'b3;
		} else {
			'b6: {
				v30 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v32 = v30.wrapping_sub(a4.wrapping_shl(10u32 as u32));
				if ((v32 < 1024u32)) {
					v39 = v32;
					break 'b6;
				} else {
					v39 = 1024u32;
					break 'b6;
				}
			}
			v46 = (((a1.wrapping_add((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v48 = v22.wrapping_add(v39.wrapping_mul(v46));
			v35 = v48;
			break 'b3;
		}
	}
	return v35;
}

/// `item_digest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4151af9c4a286f5c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v19: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v20: R<2>;
	let mut v34: u32;
	v2 = k;
	v10 = lda_u64(add64(a0, splat64(184u64 as u64)), v2);
	v12 = lda_u32(add64(v10, splat64(0u64 as u64)), v2);
	(v14, v15, v16) = (v2, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v23 = clt_r(splat(v15 as u32), v12);
				v24 = and_r(v14, v23);
				v25 = any(&v24);
				if v25 {
					v28 = i4880e1ad8ab4d5f4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v24, a0, a1, splat(v15 as u32));
					v30 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v24, 0u64, 0u32, v16, v28);
					v31 = bsl_w(v24, v30, v16);
					if v25 {
						v34 = v15.wrapping_add(1u32);
						(v14, v15, v16) = (v24, v34, v31);
						continue 'l1;
					} else {
						v19 = v31;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		v20 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, 0u64, 0u32, v19, 24301u64);
		return v20;
	}
}

/// `replaced_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41b6e3fe5f70ec5e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v2: R<1>;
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
	let mut v141: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v75: R<1>;
	let mut v149: R<1>;
	let mut v191: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v151: u32;
	let mut v156: u64;
	let mut v157: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v95: R<1>;
	let mut v152: R<2>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v101: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v170: u32;
	let mut v213: R<1>;
	let mut v103: R<1>;
	let mut v138: R<1>;
	let mut v219: R<2>;
	let mut v223: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v105: R<1>;
	let mut v106: u32;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: u64;
	let mut v117: R<1>;
	let mut v232: bool;
	let mut v303: R<1>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v301: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v226: R<1>;
	let mut v305: R<1>;
	let mut v306: u32;
	let mut v307: R<1>;
	let mut v130: u32;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v308: bool;
	let mut v249: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v255: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v374: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v257: R<1>;
	let mut v292: R<1>;
	let mut v376: u32;
	let mut v381: R<1>;
	let mut v383: u64;
	let mut v384: R<1>;
	let mut v325: R<1>;
	let mut v259: R<1>;
	let mut v260: u32;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v270: u64;
	let mut v271: R<1>;
	let mut v377: R<1>;
	let mut v378: R<2>;
	let mut v331: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v261: R<1>;
	let mut v262: R<2>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v397: u32;
	let mut v333: R<1>;
	let mut v368: u32;
	let mut v284: u32;
	let mut v335: R<1>;
	let mut v336: u32;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v346: u64;
	let mut v347: R<1>;
	let mut v337: R<1>;
	let mut v338: R<2>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v360: u32;
	'b5: {
		v2 = k;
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
									v61 = fla((cx.fp as u64).wrapping_add(7680), 368);
									v62 = fla((cx.fp as u64).wrapping_add(19456), 368);
									i0f0bea9c3d89449c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v40, a0, splat(a1 as u32), a2, a3, a5);
									v64 = fla((cx.fp as u64).wrapping_add(62976), 368);
									cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(62976), &v40, 368);
									cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(19456), &v40, 368);
									v67 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v40, v61);
									(v70, v71, v72) = (v40, v67, splat(0u32 as u32));
									'l18: loop {
										'b31: {
											v73 = any(&v70);
											if v73 {
												v81 = cne_r(v71, splat(4294967295u32 as u32));
												v82 = and_r(v70, v81);
												v83 = any(&v82);
												if v83 {
													'b45: {
														v86 = i5e6e9032927e05d3(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v82, a0, a1, v71, a2, a3, a5);
														v87 = v86;
														v88 = and_r(v82, v87);
														v89 = any(&v88);
														if v89 {
															'b54: {
																if ((a6 != 0u64)) {
																	'b63: {
																		if v89 {
																			if ((0u32 < a4)) {
																				(v105, v106) = (v88, 0u32);
																				'l69: loop {
																					v107 = add_r(a7, v72);
																					v108 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v105, a0, a1, v71, v106);
																					i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v105, a6, v107, v106, v108);
																					v110 = bic_r(v105, v29);
																					v111 = any(&v110);
																					if v111 {
																						v130 = v106.wrapping_add(1u32);
																						if v111 {
																							if ((v130 < a4)) {
																								(v105, v106) = (v110, v130);
																								continue 'l69;
																							} else {
																								break 'b63;
																							}
																						} else {
																							break 'b63;
																						}
																					} else {
																						break 'b63;
																					}
																				}
																			} else {
																				break 'b63;
																			}
																		} else {
																			break 'b63;
																		}
																	}
																	v113 = bic_r(v88, v29);
																	v114 = add_r(a7, v72);
																	v116 = (((base_on(&v113, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v117 = mul_r(splat(4u32 as u32), v114);
																	{ let i = words1(v117); stj_u32(v113, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v116 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i934d7ae62d1de20a(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v113, a6, v114, (-1i64 as i32));
																	v101 = v113;
																	break 'b54;
																} else {
																	v101 = v88;
																	break 'b54;
																}
															}
															v103 = bsl_r(v101, add_r(v72, splat(1u32 as u32)), v72);
															v95 = v103;
															break 'b45;
														} else {
															v95 = v72;
															break 'b45;
														}
													}
													v96 = bic_r(v82, v29);
													v97 = any(&v96);
													if v97 {
														v138 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v96, v61);
														(v70, v71, v72) = (v96, v138, v95);
														continue 'l18;
													} else {
														v75 = v95;
														break 'b31;
													}
												} else {
													v75 = v72;
													break 'b31;
												}
											} else {
												v75 = v72;
												break 'b31;
											}
										}
										v76 = bic_r(v40, v29);
										v77 = bsl_r(v76, v75, splat(0u32 as u32));
										v78 = orr_r(v29, v76);
										(v49, v50) = (v78, v77);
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
				v141 = (a1 == 4294967295u32);
				if v141 {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v52 {
									if ((0u32 < a4)) {
										v151 = 0u32;
										'l39: loop {
											v152 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v51, a2, a3, v151);
											i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v51, a6, a7, v151, v152);
											if v52 {
												v170 = v151.wrapping_add(1u32);
												if v52 {
													if ((v170 < a4)) {
														v151 = v170;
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
							v156 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v157 = mul_r(splat(4u32 as u32), a7);
							{ let i = words1(v157); stj_u32(v51, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v156 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i934d7ae62d1de20a(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v51, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v149 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v149;
					break 'b5;
				} else {
					if v52 {
						v178 = fla((cx.fp as u64).wrapping_add(7424), 368);
						v179 = fla((cx.fp as u64).wrapping_add(19200), 368);
						i0f0bea9c3d89449c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v51, a0, splat(a1 as u32), a2, a3, a5);
						v181 = fla((cx.fp as u64).wrapping_add(62976), 368);
						cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(62976), &v51, 368);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(19200), &v51, 368);
						v184 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v51, v178);
						(v187, v188, v189, v190) = (v51, v184, v50, v49);
						'l28: loop {
							'b42: {
								v191 = any(&v187);
								if v191 {
									v199 = cne_r(v188, splat(4294967295u32 as u32));
									v200 = and_r(v187, v199);
									v201 = any(&v200);
									if v201 {
										v204 = i5e6e9032927e05d3(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a0, a1, v188, a2, a3, a4);
										v205 = v204;
										v206 = and_r(v200, v205);
										v207 = bsl_r(v206, splat(0u32 as u32), v189);
										v208 = orr_r(v190, v206);
										v209 = bic_r(v200, v208);
										v210 = any(&v209);
										if v210 {
											v213 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v209, v178);
											(v187, v188, v189, v190) = (v209, v213, v207, v208);
											continue 'l28;
										} else {
											(v193, v194) = (v208, v207);
											break 'b42;
										}
									} else {
										(v193, v194) = (v190, v189);
										break 'b42;
									}
								} else {
									(v193, v194) = (v190, v189);
									break 'b42;
								}
							}
							v195 = bic_r(v51, v193);
							v196 = any(&v195);
							if v196 {
								'b77: {
									if ((a5 > 0u32)) {
										v219 = fla((cx.fp as u64).wrapping_add(31232), 368);
										i0f0bea9c3d89449c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v195, a0, splat(a1 as u32), a2, a3, a5);
										cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(62976), &v195, 368);
										cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(31232), &v195, 368);
										v223 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v195, v178);
										(v229, v230, v231) = (v195, v223, splat(0u32 as u32));
										'l66: loop {
											v232 = any(&v229);
											if v232 {
												v235 = cne_r(v230, splat(4294967295u32 as u32));
												v236 = and_r(v229, v235);
												v237 = any(&v236);
												if v237 {
													'b91: {
														v240 = i5e6e9032927e05d3(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v236, a0, a1, v230, a2, a3, a5);
														v241 = v240;
														v242 = and_r(v236, v241);
														v243 = any(&v242);
														if v243 {
															'b99: {
																if ((a6 != 0u64)) {
																	'b109: {
																		if v243 {
																			if ((0u32 < a4)) {
																				(v259, v260) = (v242, 0u32);
																				'l114: loop {
																					v261 = add_r(a7, v231);
																					v262 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v259, a0, a1, v230, v260);
																					i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v259, a6, v261, v260, v262);
																					v264 = bic_r(v259, v193);
																					v265 = any(&v264);
																					if v265 {
																						v284 = v260.wrapping_add(1u32);
																						if v265 {
																							if ((v284 < a4)) {
																								(v259, v260) = (v264, v284);
																								continue 'l114;
																							} else {
																								break 'b109;
																							}
																						} else {
																							break 'b109;
																						}
																					} else {
																						break 'b109;
																					}
																				}
																			} else {
																				break 'b109;
																			}
																		} else {
																			break 'b109;
																		}
																	}
																	v267 = bic_r(v242, v193);
																	v268 = add_r(a7, v231);
																	v270 = (((base_on(&v267, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v271 = mul_r(splat(4u32 as u32), v268);
																	{ let i = words1(v271); stj_u32(v267, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v270 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i934d7ae62d1de20a(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v267, a6, v268, (-1i64 as i32));
																	v255 = v267;
																	break 'b99;
																} else {
																	v255 = v242;
																	break 'b99;
																}
															}
															v257 = bsl_r(v255, add_r(v231, splat(1u32 as u32)), v231);
															v249 = v257;
															break 'b91;
														} else {
															v249 = v231;
															break 'b91;
														}
													}
													v250 = bic_r(v236, v193);
													v251 = any(&v250);
													if v251 {
														v292 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v250, v178);
														(v229, v230, v231) = (v250, v292, v249);
														continue 'l66;
													} else {
														v226 = v249;
														break 'b77;
													}
												} else {
													v226 = v231;
													break 'b77;
												}
											} else {
												v226 = v231;
												break 'b77;
											}
										}
									} else {
										'b72: {
											if v141 {
												v303 = splat(0u32 as u32);
												break 'b72;
											} else {
												v296 = fla((cx.fp as u64).wrapping_add(49920), 80);
												ia9ecd16a4d8f395e(Cx { fp: cx.fp.wrapping_add(53248), ..cx }, v195, a0, a1);
												v298 = fla((cx.fp as u64).wrapping_add(61952), 80);
												cpyb((cx.fp as u64).wrapping_add(49920), (cx.fp as u64).wrapping_add(61952), &v195, 80);
												v301 = ld_u32(((cx.fp as u64).wrapping_add(49920).wrapping_add(48u64)) as *const u8, iota(0), 80);
												v303 = v301;
												break 'b72;
											}
										}
										(v305, v306, v307) = (v195, 0u32, splat(0u32 as u32));
										'l78: loop {
											v308 = any(&v305);
											if v308 {
												v311 = clt_r(splat(v306 as u32), v303);
												v312 = and_r(v305, v311);
												v313 = any(&v312);
												if v313 {
													'b113: {
														v316 = i8bcadd2d70dcf6af(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v312, a0, a1, v306);
														v317 = v316;
														v318 = and_r(v312, v317);
														v319 = any(&v318);
														if v319 {
															'b119: {
																if ((a6 != 0u64)) {
																	'b128: {
																		if v319 {
																			if ((0u32 < a4)) {
																				(v335, v336) = (v318, 0u32);
																				'l133: loop {
																					v337 = add_r(a7, v307);
																					v338 = i713c4c3a09a311a5(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v335, a0, a1, v306, v336);
																					i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v335, a6, v337, v336, v338);
																					v340 = bic_r(v335, v193);
																					v341 = any(&v340);
																					if v341 {
																						v360 = v336.wrapping_add(1u32);
																						if v341 {
																							if ((v360 < a4)) {
																								(v335, v336) = (v340, v360);
																								continue 'l133;
																							} else {
																								break 'b128;
																							}
																						} else {
																							break 'b128;
																						}
																					} else {
																						break 'b128;
																					}
																				}
																			} else {
																				break 'b128;
																			}
																		} else {
																			break 'b128;
																		}
																	}
																	v343 = bic_r(v318, v193);
																	v344 = add_r(a7, v307);
																	v346 = (((base_on(&v343, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v347 = mul_r(splat(4u32 as u32), v344);
																	{ let i = words1(v347); stj_u32(v343, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v346 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i934d7ae62d1de20a(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v343, a6, v344, (-1i64 as i32));
																	v331 = v343;
																	break 'b119;
																} else {
																	v331 = v318;
																	break 'b119;
																}
															}
															v333 = bsl_r(v331, add_r(v307, splat(1u32 as u32)), v307);
															v325 = v333;
															break 'b113;
														} else {
															v325 = v307;
															break 'b113;
														}
													}
													v326 = bic_r(v312, v193);
													v327 = any(&v326);
													if v327 {
														v368 = v306.wrapping_add(1u32);
														(v305, v306, v307) = (v326, v368, v325);
														continue 'l78;
													} else {
														v226 = v325;
														break 'b77;
													}
												} else {
													v226 = v307;
													break 'b77;
												}
											} else {
												v226 = v307;
												break 'b77;
											}
										}
									}
								}
								'b94: {
									if ((a6 != 0u64)) {
										'b104: {
											if v196 {
												if ((0u32 < a4)) {
													v376 = 0u32;
													'l110: loop {
														v377 = add_r(a7, v226);
														v378 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v195, a2, a3, v376);
														i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v195, a6, v377, v376, v378);
														if v196 {
															v397 = v376.wrapping_add(1u32);
															if v196 {
																if ((v397 < a4)) {
																	v376 = v397;
																	continue 'l110;
																} else {
																	break 'b104;
																}
															} else {
																break 'b104;
															}
														} else {
															break 'b104;
														}
													}
												} else {
													break 'b104;
												}
											} else {
												break 'b104;
											}
										}
										v381 = add_r(a7, v226);
										v383 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v384 = mul_r(splat(4u32 as u32), v381);
										{ let i = words1(v384); stj_u32(v195, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v383 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i934d7ae62d1de20a(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v195, a6, v381, (1i64 as i32));
										break 'b94;
									} else {
										break 'b94;
									}
								}
								v374 = bsl_r(v195, add_r(v226, splat(1u32 as u32)), v194);
								v44 = v374;
								break 'b5;
							} else {
								v44 = v194;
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

/// `wave_head_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41dc016a78f87f7a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v61 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41de265baa496b53(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: u32;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v17 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v19 = ceq_r(v17, splat(17u32 as u32));
		v20 = and_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			v23 = i32a532b84b59e31e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v20, a0, a1, a2, a3);
			(v26, v27) = (v20, v23);
			break 'b3;
		} else {
			(v26, v27) = (v9, splat(v10 as u32));
			break 'b3;
		}
	}
	'b6: {
		v28 = bic_r(v0, v26);
		v29 = any(&v28);
		if v29 {
			v31 = i348b6dd717aab0b4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v28, a0, a1, a2, a3);
			v33 = cgt_r(v31, splat(1u32 as u32));
			v34 = bic_r(v28, v33);
			v37 = bsl_r(v28, bsl_r(v34, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32))), v27);
			v40 = v37;
			break 'b6;
		} else {
			v40 = v27;
			break 'b6;
		}
	}
	return v40;
}

/// `delta_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i425d7563972381f8(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v6: R<1>;
	let mut v10: R<1>;
	let mut v14: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v30: R<1>;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: bool;
	let mut v61: u32;
	let mut v62: bool;
	let mut v65: bool;
	let mut v68: u32;
	'b4: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v14 = 0u32;
		if ((a1 != 4294967295u32)) {
			(v17, v18, v19, v20) = (a1, 0u32, v10, v14);
			'l3: loop {
				'b7: {
					v21 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, a0, v17);
					v23 = (((v21.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
					if ((!((v23 == 810440018u32)))) {
						v35 = ibf4dfd6669d5545f(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, v21);
						v36 = v18.wrapping_add(v35);
						v37 = orr_r(v19, v6);
						(v45, v46, v47, v48) = (v37, v17, v18, v36);
						break 'b7;
					} else {
						'b12: {
							v40 = (((v21.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
							v42 = (((v21.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
							if ((v40 < v42)) {
								v54 = v40;
								break 'b12;
							} else {
								v54 = v42;
								break 'b12;
							}
						}
						'b17: {
							v55 = v18.wrapping_add(v54);
							v57 = (((v21.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v58 = (v57 == 809911634u32);
							if v58 {
								v61 = (((v21.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
								v62 = (v61 > 0u32);
								v65 = v62;
								break 'b17;
							} else {
								v65 = v58;
								break 'b17;
							}
						}
						if v65 {
							v68 = (((v21.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
							(v45, v46, v47, v48) = (v19, v68, v55, v20);
							break 'b7;
						} else {
							(v45, v46, v47, v48) = (v19, 4294967295u32, v55, v20);
							break 'b7;
						}
					}
				}
				v49 = bic_r(v6, v45);
				v50 = any(&v49);
				if v50 {
					if ((v46 != 4294967295u32)) {
						(v17, v18, v19, v20) = (v46, v47, v45, v48);
						continue 'l3;
					} else {
						(v27, v28, v29) = (v45, v47, v48);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v45, v47, v48);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v10, 0u32, v14);
			break 'b4;
		}
	}
	v30 = bic_r(v6, v27);
	return (if any(&v30) { v28 } else { v29 });
}

