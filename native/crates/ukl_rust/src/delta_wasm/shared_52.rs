//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `px_hash_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iac51df79864b8523(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v16: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v35: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: u32;
	v1 = k;
	v16 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
	(v18, v19) = (0u32, v16);
	'l1: loop {
		'b4: {
			v23 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v18 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v24 = and_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v30 = ic8c47fa31c466659(cx, fp.wrapping_add(2048), v24, a0, a1, splat(v18 as u32));
				v31 = v30;
				v35 = bsl_r(v24, mul_r(eor_r(v19, (lo::<2, 4>(v31))), splat(2246822519u32 as u32)), v19);
				v40 = bsl_r(v24, mul_r(eor_r(v35, (lo::<2, 4>(shr64(v31, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v19);
				v43 = v40;
				break 'b4;
			} else {
				v43 = v19;
				break 'b4;
			}
		}
		'b9: {
			v44 = any(&v1);
			if v44 {
				v46 = v18.wrapping_add(1u32);
				if v44 {
					if ((v46 < 16u32)) {
						(v18, v19) = (v46, v43);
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
		return eor_r(v43, R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `phase_dscan`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iac58c0e75fe5589a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32, a4: u64) {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v50: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v48: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v63: R<4>;
	let mut v64: bool;
	let mut v66: u32;
	'b4: {
		v2 = k;
		v15 = (((a0 as u64)) as *const u64).read_unaligned();
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v20 = (((v15.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v23 = v20.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
		if ((0u32 < v23)) {
			(v26, v27) = (0u32, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v28 = add_r(splat(v26 as u32), a2);
					v30 = clt_r(v28, splat(v23 as u32));
					v31 = and_r(v2, v30);
					v32 = bic_r(v2, v30);
					v34 = add_r(splat(v18 as u32), mul_r(splat(8u32 as u32), v28));
					v36 = add64(splat64(v16 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
					v37 = ld_u64(base_on(&v31, 0u64.wrapping_add((v16 as u64))), ix_on(v31, v34), 1);
					v38 = bsl_w(v32, splat64(0u64 as u64), v37);
					v39 = fla((fp as u64).wrapping_add(7936), 16);
					v40 = (fp as u64).wrapping_add(7936);
					v41 = (fp as u64).wrapping_add(12288);
					i9402909932724447(cx, fp.wrapping_add(9216), v2, v38, a2, a3, a4, v40.wrapping_sub(v41));
					v45 = ld_u64(((fp as u64).wrapping_add(7936).wrapping_add(0u64)) as *const u8, iota(0), 16);
					v47 = ld_u64(((fp as u64).wrapping_add(7936).wrapping_add(8u64)) as *const u8, iota(0), 16);
					v48 = any(&v31);
					if v48 {
						{ let i = words2(v34); stj_u64(v31, add64(v27, v45), |j| ((0u64.wrapping_add((v16 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b9;
					} else {
						break 'b9;
					}
				}
				v63 = add64(v27, v47);
				v64 = any(&v2);
				if v64 {
					v66 = v26.wrapping_add(a3);
					if v64 {
						if ((v66 < v23)) {
							(v26, v27) = (v66, v63);
							continue 'l3;
						} else {
							v50 = v63;
							break 'b4;
						}
					} else {
						v50 = v63;
						break 'b4;
					}
				} else {
					v50 = v63;
					break 'b4;
				}
			}
		} else {
			v50 = splat64(0u64 as u64);
			break 'b4;
		}
	}
	v52 = cne_r(a2, splat(0u32 as u32));
	v53 = and_r(v2, v52);
	v54 = bic_r(v2, v53);
	v55 = any(&v54);
	if v55 {
		(((v16.wrapping_add(((v18.wrapping_add(8u32.wrapping_mul(v23)) as u64))) as u64)) as *mut u64).write_unaligned((l64(v50)[last(&v54)] as u64));
		(((v15.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned((l64(v50)[last(&v54)] as u64));
		return ;
	} else {
		return ;
	}
}

/// `delta_batch_out_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iac6c63017c4b307a(cx: &Cx, fp: *mut u8, k: R<2>, a3: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let mut v7: R<2>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: bool;
	let mut v59: R<2>;
	let mut v55: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v63: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: u64;
	let mut v71: u32;
	let mut v72: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v99: u32;
	let mut v128: u32;
	let mut v111: u64;
	let mut v116: u32;
	let mut v120: u32;
	v7 = k;
	v20 = (((a0 as u64)) as *const u32).read_unaligned();
	v22 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v28 = cne_r(a3, splat(0u32 as u32));
	v29 = and_r(v7, v28);
	v30 = bic_r(v7, v29);
	v31 = any(&v30);
	if v31 {
		if v31 {
			if ((0u32 < v20)) {
				v35 = 0u32;
				'l7: loop {
					'b10: {
						v42 = a1.wrapping_add((((v35.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						v43 = v42.wrapping_add(360u64);
						v44 = (((v43 as u64)) as *const u32).read_unaligned();
						v45 = (v44 != 0u32);
						if v45 {
							v59 = splat(if v45 { u32::MAX } else { 0 });
							break 'b10;
						} else {
							v55 = (((v42.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v57 = bsl_r(v30, splat(if ((v55 != 0u32)) { u32::MAX } else { 0 }), splat(if v45 { u32::MAX } else { 0 }));
							v59 = v57;
							break 'b10;
						}
					}
					'b15: {
						v60 = v59;
						v61 = and_r(v30, v60);
						v62 = a2.wrapping_add(0u64);
						v63 = (((base_on(&v61, (v62 as u64)) as u64)) as *const u32).read_unaligned();
						v66 = and_r(v59, splat(if ((v63 == 0u32)) { u32::MAX } else { 0 }));
						v67 = and_r(v30, v66);
						v68 = any(&v67);
						if v68 {
							'b16: {
								v70 = a2.wrapping_add(4u64);
								v71 = v22.wrapping_shl(2u32 as u32);
								v72 = (((v43 as u64)) as *const u32).read_unaligned();
								if ((v72 != 0u32)) {
									v79 = 1u32;
									break 'b16;
								} else {
									v79 = 0u32;
									break 'b16;
								}
							}
							'b24: {
								v80 = (v71 | v79);
								v82 = (((v42.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								if ((v82 != 0u32)) {
									v87 = 2u32;
									break 'b24;
								} else {
									v87 = 0u32;
									break 'b24;
								}
							}
							(((v70 as u64)) as *mut u32).write_unaligned(((v80 | v87)));
							(((v62 as u64)) as *mut u32).write_unaligned(1u32);
							break 'b15;
						} else {
							break 'b15;
						}
					}
					'b23: {
						if v31 {
							if ((0u32 < v24)) {
								v92 = 0u32;
								'l25: loop {
									'b32: {
										v99 = (((a2.wrapping_add((((v26.wrapping_add(v35.wrapping_mul(v24)).wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v99 != 4294967295u32)) {
											v111 = a2.wrapping_add((((72u32.wrapping_add(v99) as u64)).wrapping_mul(4u64)));
											v116 = (((v42.wrapping_add((((60u32.wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v111 as u64)) as *mut u32).write_unaligned(v116);
											break 'b32;
										} else {
											break 'b32;
										}
									}
									if v31 {
										v120 = v92.wrapping_add(1u32);
										if v31 {
											if ((v120 < v24)) {
												v92 = v120;
												continue 'l25;
											} else {
												break 'b23;
											}
										} else {
											break 'b23;
										}
									} else {
										break 'b23;
									}
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
					if v31 {
						v128 = v35.wrapping_add(1u32);
						if v31 {
							if ((v128 < v20)) {
								v35 = v128;
								continue 'l7;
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

/// `k0_relation`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iac818f1c4b922961(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v10 = i0edf9f2234daf9f7(cx, fp.wrapping_add(2048), v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			(((a3 as u64)) as *mut u32).write_unaligned((words2(a1)[last(&v13)] as u32));
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = i92ee6450c0ea9ea1(cx, fp.wrapping_add(2048), v21, a0, v10);
			(((a2 as u64)) as *mut i64).write_unaligned((l64(v24)[last(&v21)] as i64));
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `wv_own_set_chain`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iad0407cd213d8566(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v100: u32;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	'b3: {
		v3 = k;
		v22 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(236u64) as u64)) as *const u32).read_unaligned();
		v30 = (((v22.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v34 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v30 as u32), a1), splat(0u32 as u32))));
		v37 = ldg_u32_o((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v3, v34), 1);
		v39 = (((v24.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v41 = add_r(splat(v39 as u32), mul_r(splat(4u32 as u32), v37));
		v44 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v3, v41), 1);
		v45 = add_r(v44, splat(24u32 as u32));
		v48 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v3, v45), 1);
		v49 = i83f14c1fa7ebc22e(cx, fp.wrapping_add(10752), v3, v24, v37, v48);
		v52 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v3, v49), 1);
		v53 = cne_r(v52, splat(6u32 as u32));
		v54 = v53;
		v55 = bic_r(v3, v54);
		v56 = any(&v55);
		if v56 {
			v58 = add_r(v49, splat(12u32 as u32));
			v61 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v55, v58), 1);
			v64 = bsl_r(v55, cne_r(and_r(v61, splat(16777216u32 as u32)), splat(0u32 as u32)), v53);
			v67 = v64;
			break 'b3;
		} else {
			v67 = v53;
			break 'b3;
		}
	}
	'b8: {
		v68 = v67;
		v69 = and_r(v3, v68);
		v70 = bic_r(v3, v69);
		v71 = any(&v70);
		if v71 {
			'b9: {
				v73 = add_r(v49, splat(4u32 as u32));
				v76 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v70, v73), 1);
				v77 = ib9c49b678a185de4(cx, fp.wrapping_add(10752), v70, v26, v76);
				v79 = ceq_r(v77, splat(4294967295u32 as u32));
				v80 = bic_r(v70, v79);
				v81 = any(&v80);
				if v81 {
					v87 = if0755a05b8d2ce1e(cx, fp.wrapping_add(10752), v80, v26, a0.wrapping_add(200u64), v77);
					v88 = bsl_r(v80, v87, splat(4294967295u32 as u32));
					v91 = v88;
					break 'b9;
				} else {
					v91 = splat(4294967295u32 as u32);
					break 'b9;
				}
			}
			'b12: {
				v92 = cne_r(v91, splat(4294967295u32 as u32));
				v93 = v92;
				v94 = and_r(v70, v93);
				v95 = any(&v94);
				if v95 {
					v98 = add_r(splat(v28.wrapping_mul(8u32) as u32), v91);
					v100 = (((v26.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v103 = add_r(add_r(splat(v100 as u32), mul_r(splat(128u32 as u32), v98)), splat(8u32 as u32));
					v106 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v94, v103), 1);
					v108 = bsl_r(v94, cne_r(v106, splat(0u32 as u32)), v92);
					v111 = v108;
					break 'b12;
				} else {
					v111 = v92;
					break 'b12;
				}
			}
			v112 = bsl_r(v70, v111, splat(if false { u32::MAX } else { 0 }));
			v84 = v112;
			break 'b8;
		} else {
			v84 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v84;
}

/// `k0_item`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iad1278d7ccbee731(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64, a5: u64) -> u32 {
	let mut v15: R<2>;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v56: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v97: u64;
	let mut v99: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v112: u64;
	let mut v114: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v156: u32;
	let mut v158: u32;
	let mut v164: u32;
	v15 = k;
	v46 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = if4efe24dd03617c6(cx, fp.wrapping_add(14336), v15, a0, v46);
	v48 = (((a2 as u64)) as *const u64).read_unaligned();
	v50 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v15, a0, ((v48 as u32)));
	v52 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v53 = if4efe24dd03617c6(cx, fp.wrapping_add(14336), v15, a0, v52);
	v55 = (((v50.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v56 = (v55 as u32);
	v59 = 436u32.wrapping_add(4u32.wrapping_mul(v56.wrapping_add(1u32)));
	v63 = v47.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v56)) as u64)));
	v64 = (((v63 as u64)) as *const u32).read_unaligned();
	v66 = v59.wrapping_add(36u32.wrapping_mul(v64));
	v67 = 2u32.wrapping_mul(a3);
	v73 = (((v47.wrapping_add(((v66.wrapping_add(4u32.wrapping_mul(v67.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
	(((a5 as u64)) as *mut u32).write_unaligned(v73);
	v75 = (((a5 as u64)) as *const u32).read_unaligned();
	v76 = (fp as u64).wrapping_add(7936);
	v77 = (fp as u64).wrapping_add(26624);
	i7aff4fc4df42754c(cx, fp.wrapping_add(14336), v15, a0, v50, v53, v75, v76.wrapping_sub(v77));
	core::ptr::copy((v76 as u64) as *const u8, (a4 as u64) as *mut u8, 176);
	v81 = a4.wrapping_add(176u64);
	v82 = (((a5 as u64)) as *const u32).read_unaligned();
	v89 = (((v50.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v82).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
	(((v81 as u64)) as *mut i64).write_unaligned(((v89 as i64)));
	v92 = a4.wrapping_add(184u64);
	v94 = (((v47.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	(((v92 as u64)) as *mut i64).write_unaligned(((v94 as i64)));
	v97 = a4.wrapping_add(192u64);
	v99 = (((v47.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	(((v97 as u64)) as *mut i64).write_unaligned(((v99 as i64)));
	v102 = a4.wrapping_add(200u64);
	v104 = (((v47.wrapping_add(396u64) as u64)) as *const u32).read_unaligned();
	(((v102 as u64)) as *mut i64).write_unaligned(((v104 as i64)));
	v107 = a4.wrapping_add(208u64);
	v109 = (((v47.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
	(((v107 as u64)) as *mut i64).write_unaligned(((v109 as i64)));
	v112 = a4.wrapping_add(216u64);
	v114 = (((v47.wrapping_add(416u64) as u64)) as *const u32).read_unaligned();
	(((v112 as u64)) as *mut i64).write_unaligned(((v114 as i64)));
	v117 = a4.wrapping_add(224u64);
	v119 = (((v47.wrapping_add(400u64) as u64)) as *const u32).read_unaligned();
	(((v117 as u64)) as *mut i64).write_unaligned(((v119 as i64)));
	v122 = a4.wrapping_add(232u64);
	v124 = (((v47.wrapping_add(404u64) as u64)) as *const u32).read_unaligned();
	(((v122 as u64)) as *mut i64).write_unaligned(((v124 as i64)));
	v127 = a4.wrapping_add(240u64);
	v129 = (((v47.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
	(((v127 as u64)) as *mut i64).write_unaligned(((v129 as i64)));
	v132 = a4.wrapping_add(248u64);
	v134 = (((v47.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
	(((v132 as u64)) as *mut i64).write_unaligned(((v134 as i64)));
	v137 = a4.wrapping_add(256u64);
	v139 = (((v47.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
	(((v137 as u64)) as *mut i64).write_unaligned(((v139 as i64)));
	v142 = a4.wrapping_add(264u64);
	v144 = (((v47.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
	(((v142 as u64)) as *mut i64).write_unaligned(((v144 as i64)));
	(((a4.wrapping_add(272u64) as u64)) as *mut u64).write_unaligned(v47);
	(((a4.wrapping_add(280u64) as u64)) as *mut u32).write_unaligned(v56);
	(((a4.wrapping_add(284u64) as u64)) as *mut u32).write_unaligned(a3);
	v153 = a4.wrapping_add(288u64);
	v154 = (((a5 as u64)) as *const u32).read_unaligned();
	(((v153 as u64)) as *mut u32).write_unaligned(v154);
	v156 = (((v63 as u64)) as *const u32).read_unaligned();
	v158 = v59.wrapping_add(36u32.wrapping_mul(v156));
	v164 = (((v47.wrapping_add(((v158.wrapping_add(4u32.wrapping_mul(v67.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
	return v164;
}

/// `same_cols`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iad3ded0be33ad523(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: R<2>, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		if ((0u32 < a5)) {
			(v15, v16, v17, v18) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v19 = iad8765ec3d79a3b7(cx, fp.wrapping_add(7680), v15, a0, a1, a2, v16);
				v20 = iedd7398fd8dc28ae(cx, fp.wrapping_add(7680), v15, a3, a4, v16);
				v22 = ne64(v19, v20);
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < a5)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v10, splat(if v12 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v2, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `wv_map_set`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iad81d6f176f03e18(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<2>, a8: R<2>) {
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v60: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: u32;
	v2 = k;
	v15 = R([vdupq_n_u32(0); 2]);
	v21 = lda_u64_o(add64(a2, splat64(8u64 as u64)), v2);
	v23 = lda_u32_o(add64(v21, splat64(360u64 as u64)), v2);
	v24 = sub_r(v23, splat(1u32 as u32));
	v25 = i5c3b4bfe48d37fc7(cx, fp.wrapping_add(11264), v2, a4, a5, a6);
	v26 = and_r(v25, v24);
	(v28, v29, v30, v31) = (v2, 0u32, v26, v15);
	'l1: loop {
		v32 = any(&v28);
		if v32 {
			v35 = cle_r(splat(v29 as u32), v24);
			v36 = and_r(v28, v35);
			v37 = any(&v36);
			if v37 {
				'b10: {
					v40 = add64(a3, splat64(328u64 as u64));
					v43 = add64(v40, cat_w(mul_r(splat(4u32 as u32), v30), R([vdupq_n_u32(0); 2])));
					v44 = a7;
					v45 = and_r(v36, v44);
					v46 = bic_r(v36, v44);
					v47 = any(&v45);
					if v47 {
						'b11: {
							v50 = { let a = l64(v43); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v45); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
							v53 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a4);
							v54 = v53;
							v55 = and_r(v45, v54);
							v56 = any(&v55);
							if v56 {
								v62 = i9ed6399d3231b5ae(cx, fp.wrapping_add(11264), v55, a0, a1, a2, a4, v50, a5, a6);
								v63 = bsl_r(v55, v62, v53);
								v66 = v63;
								break 'b11;
							} else {
								v66 = v53;
								break 'b11;
							}
						}
						v67 = v66;
						v68 = and_r(v45, v67);
						v69 = any(&v68);
						if v69 {
							{ let a = l64(v43); let xs = words2(a8); let ys = [0; 8]; let b = bits(&v68); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v72 = orr_r(v31, v68);
							v59 = v72;
							break 'b10;
						} else {
							v59 = v31;
							break 'b10;
						}
					} else {
						v59 = v31;
						break 'b10;
					}
				}
				'b16: {
					v60 = any(&v46);
					if v60 {
						v75 = { let a = l64(v43); let xs = words2(splat(0u32 as u32)); let ys = words2(a8); let b = bits(&v46); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						v77 = ceq_r(v75, splat(4294967295u32 as u32));
						v78 = and_r(v46, v77);
						v79 = bic_r(v46, v78);
						v80 = bic_r(v79, v59);
						v82 = ceq_r(v75, splat(0u32 as u32));
						v83 = and_r(v80, v82);
						v84 = orr_r(v59, v83);
						(v87, v88) = (v78, v84);
						break 'b16;
					} else {
						(v87, v88) = (v15, v59);
						break 'b16;
					}
				}
				v89 = bic_r(v36, v87);
				v90 = bic_r(v89, v88);
				v93 = bsl_r(v90, and_r(add_r(v30, splat(1u32 as u32)), v24), v30);
				v94 = bic_r(v36, v88);
				v95 = any(&v94);
				if v95 {
					v97 = v29.wrapping_add(1u32);
					(v28, v29, v30, v31) = (v94, v97, v93, v88);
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

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iad8765ec3d79a3b7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<4>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v11: R<4>;
	v0 = k;
	v5 = ifb78fca8cc62d3bb(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
	v6 = fla((fp as u64).wrapping_add(6400), 80);
	v7 = (fp as u64).wrapping_add(6400);
	v8 = (fp as u64).wrapping_add(18432);
	i561c043f70141061(cx, fp.wrapping_add(9728), v0, a0, v5, v7.wrapping_sub(v8));
	v11 = i0e3adb03cd4f352b(cx, fp.wrapping_add(9728), v0, v6, a2, splat(a3 as u32));
	return v11;
}

/// `consolidate_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iadb4a9fdcc9b99c7(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	if1c10f12e3d7a86f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_pass_keep`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iadccef1c429e418c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ide25f8d36d63e06c(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iae005246a34b64e3(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: bool, a4: i64, a5: i64) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v28: R<2>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v15 == 4294967295u32)) {
			v28 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v19 = fla((fp as u64).wrapping_add(8960), 368);
			v20 = fla((fp as u64).wrapping_add(20736), 368);
			v21 = (fp as u64).wrapping_add(20736);
			v22 = (fp as u64).wrapping_add(64512);
			ie81bc385f6fe1e0c(cx, fp.wrapping_add(33792), v1, a0, v15, 0u32, a1, 1u32, a2, v21.wrapping_sub(v22));
			cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20736), &v1, 368);
			v26 = i2e1b802965550f52(cx, fp.wrapping_add(33792), v1, v19);
			(v30, v31, v32, v33, v34) = (v1, v26, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v35 = any(&v30);
				if v35 {
					v38 = cne_r(v31, splat(4294967295u32 as u32));
					v39 = and_r(v30, v38);
					v40 = any(&v39);
					if v40 {
						'b11: {
							v43 = icfd6f952892266bb(cx, fp.wrapping_add(33792), v39, a0, splat(v15 as u32), v31, splat(2u32 as u32));
							v44 = icfd6f952892266bb(cx, fp.wrapping_add(33792), v39, a0, splat(v15 as u32), v31, splat(3u32 as u32));
							v45 = (!a3);
							if v45 {
								v48 = lt64s(splat64(a4 as u64), v43);
								v49 = eq64(splat64(a4 as u64), v43);
								v54 = bsl_r(v39, ceq_r(orr_r(v48, and_r(v49, lt64s(splat64(a5 as u64), v44))), R([vdupq_n_u32(0); 2])), splat(if v45 { u32::MAX } else { 0 }));
								v57 = v54;
								break 'b11;
							} else {
								v57 = splat(if v45 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v58 = v57;
							v59 = and_r(v39, v58);
							v60 = bic_r(v39, v59);
							v61 = any(&v60);
							if v61 {
								'b17: {
									v63 = ceq_r(v32, splat(4294967295u32 as u32));
									v64 = v63;
									v65 = bic_r(v60, v64);
									v66 = any(&v65);
									if v66 {
										v73 = lt64s(v43, v33);
										v74 = eq64(v43, v33);
										v78 = bsl_r(v65, orr_r(v73, and_r(v74, lt64s(v44, v34))), v63);
										v81 = v78;
										break 'b17;
									} else {
										v81 = v63;
										break 'b17;
									}
								}
								v82 = v81;
								v83 = and_r(v60, v82);
								v84 = bsl_r(v83, v31, v32);
								v85 = bsl_w(v83, v43, v33);
								v86 = bsl_w(v83, v44, v34);
								(v69, v70, v71) = (v84, v85, v86);
								break 'b16;
							} else {
								(v69, v70, v71) = (v32, v33, v34);
								break 'b16;
							}
						}
						if v40 {
							v88 = i2e1b802965550f52(cx, fp.wrapping_add(33792), v39, v19);
							(v30, v31, v32, v33, v34) = (v39, v88, v69, v70, v71);
							continue 'l4;
						} else {
							v28 = v69;
							break 'b3;
						}
					} else {
						v28 = v32;
						break 'b3;
					}
				} else {
					v28 = v32;
					break 'b3;
				}
			}
		}
	}
	return v28;
}

/// `packed_perm`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iae2311b8dbec5526(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v13: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v48: R<2>;
	let mut v53: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v5, 0u32, splat64(v13 as u64), v9);
			'l3: loop {
				v35 = v24.wrapping_add(((v30.wrapping_mul(200u32) as u64)));
				v37 = (((base_on(&v29, (v35.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
				v39 = ceq_r(splat(v37 as u32), a1);
				v40 = and_r(v29, v39);
				v41 = bsl_w(v40, splat64(v35 as u64), v31);
				v42 = orr_r(v32, v40);
				v43 = bic_r(v29, v42);
				v44 = any(&v43);
				if v44 {
					v53 = v30.wrapping_add(1u32);
					if v44 {
						if ((v53 < v26)) {
							(v29, v30, v31, v32) = (v43, v53, v41, v42);
							continue 'l3;
						} else {
							(v46, v47) = (v42, v41);
							break 'b4;
						}
					} else {
						(v46, v47) = (v42, v41);
						break 'b4;
					}
				} else {
					(v46, v47) = (v42, v41);
					break 'b4;
				}
			}
		} else {
			(v46, v47) = (v9, splat64(v13 as u64));
			break 'b4;
		}
	}
	v48 = bic_r(v5, v46);
	return bsl_w(v48, splat64(0u64 as u64), v47);
}

/// `k0_pass_clear_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iae5209cdf4b927cb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v11: R<2>;
	let mut v25: u64;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v86: u32;
	let mut v89: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v117: u32;
	let mut v118: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v135: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v178: u32;
	let mut v181: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v209: u32;
	let mut v210: u32;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v227: u32;
	let mut v232: u32;
	'b3: {
		v11 = k;
		v25 = a2.wrapping_add(20u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v26.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v32 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v33 = if4efe24dd03617c6(cx, fp.wrapping_add(10752), v11, a0, v32);
			v35 = (((v33.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v36 = 320u32.wrapping_add(v35);
			v38 = (((v33.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v40 = v36.wrapping_sub(v38).checked_div(4u32).unwrap_or(0);
			v43 = v40;
			break 'b3;
		} else {
			v43 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v43 > 0u32)) {
			v48 = v43;
			break 'b6;
		} else {
			v48 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v49 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v49.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v55 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v56 = if4efe24dd03617c6(cx, fp.wrapping_add(10752), v11, a0, v55);
			v58 = (((v56.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v59 = 320u32.wrapping_add(v58);
			v61 = (((v56.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v63 = v59.wrapping_sub(v61).checked_div(4u32).unwrap_or(0);
			v66 = v63;
			break 'b9;
		} else {
			v66 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v66 > v48)) {
			v71 = v66;
			break 'b12;
		} else {
			v71 = v48;
			break 'b12;
		}
	}
	'b15: {
		v72 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v72.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v78 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v79 = if4efe24dd03617c6(cx, fp.wrapping_add(10752), v11, a0, v78);
			v81 = (((v79.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v82 = 320u32.wrapping_add(v81);
			v84 = (((v79.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v86 = v82.wrapping_sub(v84).checked_div(4u32).unwrap_or(0);
			v89 = v86;
			break 'b15;
		} else {
			v89 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v89 > v71)) {
			v94 = v89;
			break 'b18;
		} else {
			v94 = v71;
			break 'b18;
		}
	}
	'b21: {
		v95 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v95.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v101 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v102 = if4efe24dd03617c6(cx, fp.wrapping_add(10752), v11, a0, v101);
			v104 = (((v102.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v105 = 320u32.wrapping_add(v104);
			v107 = (((v102.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v109 = v105.wrapping_sub(v107).checked_div(4u32).unwrap_or(0);
			v112 = v109;
			break 'b21;
		} else {
			v112 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v112 > v94)) {
			v117 = v112;
			break 'b24;
		} else {
			v117 = v94;
			break 'b24;
		}
	}
	'b27: {
		v118 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v118.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v124 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v125 = if4efe24dd03617c6(cx, fp.wrapping_add(10752), v11, a0, v124);
			v127 = (((v125.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v128 = 320u32.wrapping_add(v127);
			v130 = (((v125.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v132 = v128.wrapping_sub(v130).checked_div(4u32).unwrap_or(0);
			v135 = v132;
			break 'b27;
		} else {
			v135 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v135 > v117)) {
			v140 = v135;
			break 'b30;
		} else {
			v140 = v117;
			break 'b30;
		}
	}
	'b33: {
		v141 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v141.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v147 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v148 = if4efe24dd03617c6(cx, fp.wrapping_add(10752), v11, a0, v147);
			v150 = (((v148.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v151 = 320u32.wrapping_add(v150);
			v153 = (((v148.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v155 = v151.wrapping_sub(v153).checked_div(4u32).unwrap_or(0);
			v158 = v155;
			break 'b33;
		} else {
			v158 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v158 > v140)) {
			v163 = v158;
			break 'b36;
		} else {
			v163 = v140;
			break 'b36;
		}
	}
	'b39: {
		v164 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v164.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v170 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = if4efe24dd03617c6(cx, fp.wrapping_add(10752), v11, a0, v170);
			v173 = (((v171.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v174 = 320u32.wrapping_add(v173);
			v176 = (((v171.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v178 = v174.wrapping_sub(v176).checked_div(4u32).unwrap_or(0);
			v181 = v178;
			break 'b39;
		} else {
			v181 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v181 > v163)) {
			v186 = v181;
			break 'b42;
		} else {
			v186 = v163;
			break 'b42;
		}
	}
	'b45: {
		v187 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v187.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v193 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v194 = if4efe24dd03617c6(cx, fp.wrapping_add(10752), v11, a0, v193);
			v196 = (((v194.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v197 = 320u32.wrapping_add(v196);
			v199 = (((v194.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v201 = v197.wrapping_sub(v199).checked_div(4u32).unwrap_or(0);
			v204 = v201;
			break 'b45;
		} else {
			v204 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v204 > v186)) {
			v209 = v204;
			break 'b48;
		} else {
			v209 = v186;
			break 'b48;
		}
	}
	'b51: {
		v210 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v210.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
			v216 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v217 = if4efe24dd03617c6(cx, fp.wrapping_add(10752), v11, a0, v216);
			v219 = (((v217.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v220 = 320u32.wrapping_add(v219);
			v222 = (((v217.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v224 = v220.wrapping_sub(v222).checked_div(4u32).unwrap_or(0);
			v227 = v224;
			break 'b51;
		} else {
			v227 = 0u32;
			break 'b51;
		}
	}
	'b54: {
		if ((v227 > v209)) {
			v232 = v227;
			break 'b54;
		} else {
			v232 = v209;
			break 'b54;
		}
	}
	return v232;
}

/// `clif_tape_start`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iae60d996d63f3200(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i598e6262a61fcdcd(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i5cf71729bff1dbfa(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `k0_is_statement`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iaeacca3715027140(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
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
			v15 = i162d2c7e0974e5c0(cx, fp.wrapping_add(1024), v8, v12, v13, v14, a1);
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
			v25 = i11ed0473f88ba4c5(cx, fp.wrapping_add(1024), v22, a0, a1);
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

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iaecd900e66460b89(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	'b3: {
		v0 = k;
		v5 = i860dd496178494de(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((fp as u64).wrapping_add(6400), 80);
			v12 = (fp as u64).wrapping_add(6400);
			v13 = (fp as u64).wrapping_add(18432);
			i561c043f70141061(cx, fp.wrapping_add(9728), v8, a0, v5, v12.wrapping_sub(v13));
			v16 = ide9d8c8f1b089b20(cx, fp.wrapping_add(9728), v8, splat64(a0 as u64), a1, v5, v11, a2);
			v17 = bsl_r(v8, v16, v6);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v6;
			break 'b3;
		}
	}
	return v20;
}

/// `square_map_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iaf397c46d3486564(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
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
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v58, v64);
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
			if v59 {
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
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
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
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v141 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
								v144 = (v143 as u32);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v58) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v58, v86, v149);
						if v59 {
							v152 = v79.wrapping_add(1u32);
							if v59 {
								if ((v152 < v45)) {
									v79 = v152;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `wv_flips`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iaf6ea49645404691(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: i32) -> R<2> {
	let mut v1: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<4>;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: bool;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v65: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	'b5: {
		v1 = k;
		v21 = (l64(a0)[first(&v1) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = any(&v24);
		if v25 {
			v28 = lda_u64(add64(a0, splat64(176u64 as u64)), v1);
			v32 = lda_u32_o(add64(v28, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v37 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
			v38 = and_r(v1, v37);
			v39 = bic_r(v1, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v46 = add64(a0, splat64(184u64 as u64));
					v47 = lda_u64(v46, v39);
					v48 = (a5 > (0i64 as i32));
					if v48 {
						v53 = 3u32;
						break 'b8;
					} else {
						v53 = 2u32;
						break 'b8;
					}
				}
				'b11: {
					v54 = mul_r(splat(8u32 as u32), a3);
					v60 = lda_u32_o(add64(v47, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v54, splat(v53 as u32)))), R([vdupq_n_u32(0); 2]))), v39);
					v61 = lda_u64(v46, v39);
					if v48 {
						v65 = 2u32;
						break 'b11;
					} else {
						v65 = 3u32;
						break 'b11;
					}
				}
				'b14: {
					v71 = lda_u32_o(add64(v61, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v54, splat(v65 as u32)))), R([vdupq_n_u32(0); 2]))), v39);
					v72 = i899ad564921fbcd1(cx, fp.wrapping_add(11264), v39, a0, a1, a2, a3, v60, a4, v71);
					v73 = ceq_r(v72, splat(4294967295u32 as u32));
					v74 = v73;
					v75 = and_r(v39, v74);
					v76 = any(&v75);
					if v76 {
						v78 = i899ad564921fbcd1(cx, fp.wrapping_add(11264), v75, a0, a1, a2, a3, v60, a4, v60);
						v80 = bsl_r(v75, ceq_r(v78, a4), v73);
						v83 = v80;
						break 'b14;
					} else {
						v83 = v73;
						break 'b14;
					}
				}
				v84 = bsl_r(v39, v83, splat(if true { u32::MAX } else { 0 }));
				v44 = v84;
				break 'b5;
			} else {
				v44 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v42 = i3c20b9dc95ce0a37(cx, fp.wrapping_add(0), v1, v21, a1, a2, a3, a4, a5);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `merge_xpasses_more`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib006c5c2206b94bc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<2>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v49: bool;
	let mut v42: u64;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u32;
	let mut v60: bool;
	let mut v52: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v58: bool;
	let mut v61: u64;
	let mut v62: u64;
	let mut v65: u32;
	let mut v66: u64;
	let mut v70: u32;
	let mut v71: u32;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u32;
	let mut v90: bool;
	let mut v82: u32;
	let mut v84: u64;
	let mut v85: u32;
	let mut v88: bool;
	'b3: {
		v5 = k;
		v16 = (fp as u64).wrapping_add(7424);
		v17 = (fp as u64).wrapping_add(60416);
		ic4b0088e2dc91b26(cx, fp.wrapping_add(40448), v5, a0, a1, a2, false, v16.wrapping_sub(v17));
		v21 = (((v16.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = if4efe24dd03617c6(cx, fp.wrapping_add(40448), v5, a0, v23);
		v25 = (fp as u64).wrapping_add(21248);
		v26 = (fp as u64).wrapping_add(43520);
		i19f34fa7df511e7d(cx, fp.wrapping_add(40448), v5, v24, v21, v25.wrapping_sub(v26));
		v30 = (((v25.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v22 as u64)) as *const u32).read_unaligned();
		v32 = if4efe24dd03617c6(cx, fp.wrapping_add(40448), v5, a0, v31);
		v33 = (fp as u64).wrapping_add(40448);
		core::ptr::copy((v25 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v49 = false;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v25 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v45 = v30.wrapping_add(24u64);
				v46 = (((v45 as u64)) as *const u32).read_unaligned();
				if ((v46 >= v44)) {
					v60 = false;
					break 'b6;
				} else {
					v52 = 16u32.wrapping_mul(v46);
					(((v45 as u64)) as *mut u32).write_unaligned(v52);
					v54 = v30.wrapping_add(28u64);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					(((v54 as u64)) as *mut u32).write_unaligned(((v55 ^ 1u32)));
					v58 = (v52 < v44);
					v60 = v58;
					break 'b6;
				}
			}
			'b9: {
				v61 = (fp as u64).wrapping_add(26112);
				v62 = (fp as u64).wrapping_add(56320);
				i6d1bee4a5cbe8398(cx, fp.wrapping_add(40448), v5, v16, v61.wrapping_sub(v62));
				v65 = (((v61 as u64)) as *const u32).read_unaligned();
				v66 = (fp as u64).wrapping_add(33024);
				i6d1bee4a5cbe8398(cx, fp.wrapping_add(40448), v5, v16, v66.wrapping_sub(v62));
				v70 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v71 = v65.wrapping_add(v70);
				core::ptr::copy((v25 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v73 = (((v33 as u64)) as *const u64).read_unaligned();
				v75 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v76 = v71.wrapping_mul(v75);
				v77 = v30.wrapping_add(32u64);
				v78 = (((v77 as u64)) as *const u32).read_unaligned();
				if ((v78 >= v76)) {
					v90 = false;
					break 'b9;
				} else {
					v82 = 16u32.wrapping_mul(v78);
					(((v77 as u64)) as *mut u32).write_unaligned(v82);
					v84 = v30.wrapping_add(36u64);
					v85 = (((v84 as u64)) as *const u32).read_unaligned();
					(((v84 as u64)) as *mut u32).write_unaligned(((v85 ^ 1u32)));
					v88 = (v82 < v76);
					v90 = v88;
					break 'b9;
				}
			}
			if v60 {
				v49 = v60;
				break 'b3;
			} else {
				v49 = v90;
				break 'b3;
			}
		}
	}
	return v49;
}

/// `runs_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib01055a7eb5277cd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<2>;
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

/// `clif_f17_cell`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib06379f3ebe98f8d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: u32, a6: u32, a7: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v35: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v58: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	'b5: {
		v0 = k;
		v14 = 0u32;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = (l64(a1)[first(&v0) & 7] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v0) & 7] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v35 = lda_u32_o(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v39 = ib8073c7da1c39060(cx, fp.wrapping_add(5120), v0, a0, a3, add_r(add_r(splat(4u32 as u32), mul_r(splat(a5 as u32), v35)), a4), 1u32);
			v40 = lo::<2, 4>(v39);
			v42 = cne_r(v40, splat(255u32 as u32));
			v43 = bic_r(v0, v42);
			v44 = any(&v43);
			if v44 {
				(v52, v53, v54) = (v43, v43, splat(v14 as u32));
				'l6: loop {
					v55 = any(&v52);
					if v55 {
						v57 = iota(cx.lid0 % 32);
						v58 = (words2(v57)[first(&v52) & 7] as u32);
						v60 = ceq_r(v57, splat(v58 as u32));
						v61 = and_r(v52, v60);
						v62 = (l64(a0)[first(&v61) & 7] as u64);
						v63 = (l64(a1)[first(&v61) & 7] as u64);
						v64 = (l64(a2)[first(&v61) & 7] as u64);
						v65 = (words2(a7)[first(&v61) & 7] as u32);
						v66 = i26812921695202d3(cx, fp.wrapping_add(3072), v61, v62, v63, v64, a6, v65);
						v67 = bsl_r(v61, splat(v66 as u32), v54);
						v68 = bic_r(v52, v61);
						(v52, v53, v54) = (v68, v61, v67);
						continue 'l6;
					} else {
						v70 = bsl_r(v43, v54, v40);
						v48 = v70;
						break 'b5;
					}
				}
			} else {
				v48 = v40;
				break 'b5;
			}
		} else {
			v46 = i070c0275d4de52c0(cx, fp.wrapping_add(0), v0, v15, v19, v24, a3, a4, a5, a6, a7);
			v48 = v46;
			break 'b5;
		}
	}
	return v48;
}

/// `wv_level`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib06bf00baaaf205d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v13: R<2>;
	let mut v18: u32;
	let mut v30: i64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v55: u64;
	let mut v58: R<4>;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v71: R<4>;
	let mut v80: R<2>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v306: u32;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v167: u32;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: u32;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v240: R<2>;
	let mut v241: R<4>;
	let mut v243: R<2>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v249: R<4>;
	let mut v250: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v259: R<4>;
	let mut v265: R<2>;
	let mut v269: R<2>;
	let mut v270: R<4>;
	let mut v272: R<2>;
	let mut v274: R<4>;
	let mut v275: R<4>;
	let mut v278: R<4>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<4>;
	let mut v279: bool;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: u32;
	let mut v288: R<2>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v302: R<4>;
	let mut v303: R<4>;
	v5 = k;
	v13 = R([vdupq_n_u32(0); 2]);
	v18 = 0u32;
	v30 = 0i64;
	v31 = (((a3 as u64)) as *const u64).read_unaligned();
	v33 = (((a3.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v34 = a4.wrapping_add(324u64);
	v35 = (((v34 as u64)) as *const u32).read_unaligned();
	v39 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v35 as u32), a5), splat(0u32 as u32))));
	v42 = ldg_u32_o((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v5, v39), 1);
	v44 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v46 = add_r(splat(v44 as u32), mul_r(splat(4u32 as u32), v42));
	v49 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v46), 1);
	v50 = add_r(v49, splat(24u32 as u32));
	v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v50), 1);
	v54 = (fp as u64).wrapping_add(37888);
	v55 = (fp as u64).wrapping_add(75264);
	ic8ed085facc9cf59(cx, fp.wrapping_add(56320), v5, a0, a1, a2, a4, a3, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v54.wrapping_sub(v55));
	v58 = fla((fp as u64).wrapping_add(37888), 280);
	v59 = (l64(v58)[first(&v5) & 7] as u64);
	core::ptr::copy((v59 as u64) as *const u8, (v54 as u64) as *mut u8, 280);
	v61 = (fp as u64).wrapping_add(8960);
	core::ptr::copy((v54 as u64) as *const u8, (v61 as u64) as *mut u8, 280);
	(v64, v65, v66, v67, v68) = (v5, 0u32, v13, splat64(v30 as u64), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v69 = any(&v64);
			if v69 {
				v75 = clt_r(splat(v65 as u32), v53);
				v76 = and_r(v64, v75);
				v77 = any(&v76);
				if v77 {
					'b11: {
						v80 = ie50afa1099bab5a1(cx, fp.wrapping_add(29696), v76, a1, v42, v65);
						v82 = add64(splat64(a1 as u64), cat_w(v80, R([vdupq_n_u32(0); 2])));
						v83 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v76, v80), 1);
						v84 = ceq_r(v83, splat(6u32 as u32));
						v87 = orr_r(v84, ceq_r(v83, splat(8u32 as u32)));
						v88 = and_r(v76, v87);
						v89 = orr_r(v66, v88);
						v90 = bic_r(v76, v89);
						v91 = any(&v90);
						if v91 {
							'b12: {
								v94 = add_r(v80, splat(24u32 as u32));
								v96 = add64(splat64(a1 as u64), cat_w(v94, R([vdupq_n_u32(0); 2])));
								v97 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v90, v94), 1);
								v98 = ceq_r(v97, splat(4294967295u32 as u32));
								v99 = v98;
								v100 = bic_r(v90, v99);
								v101 = any(&v100);
								if v101 {
									v107 = add_r(v80, splat(12u32 as u32));
									v110 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v100, v107), 1);
									v113 = bsl_r(v100, cne_r(and_r(v110, splat(255u32 as u32)), splat(255u32 as u32)), v98);
									v116 = v113;
									break 'b12;
								} else {
									v116 = v98;
									break 'b12;
								}
							}
							'b17: {
								v117 = v116;
								v118 = bic_r(v90, v117);
								v119 = any(&v118);
								if v119 {
									v121 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v118, v80), 1);
									v123 = bsl_r(v118, ceq_r(v121, splat(7u32 as u32)), v116);
									v126 = v123;
									break 'b17;
								} else {
									v126 = v116;
									break 'b17;
								}
							}
							v127 = v126;
							v128 = and_r(v90, v127);
							v129 = bic_r(v90, v128);
							v130 = any(&v129);
							if v130 {
								'b22: {
									v132 = add_r(v80, splat(4u32 as u32));
									v135 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v129, v132), 1);
									v136 = ib9c49b678a185de4(cx, fp.wrapping_add(29696), v129, a2, v135);
									v137 = ceq_r(v136, splat(4294967295u32 as u32));
									v138 = v137;
									v139 = bic_r(v129, v138);
									v140 = any(&v139);
									if v140 {
										v146 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v136), splat(4u32 as u32))));
										v149 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v139, v146), 1);
										v151 = bsl_r(v139, ceq_r(v149, splat(4294967295u32 as u32)), v137);
										v154 = v151;
										break 'b22;
									} else {
										v154 = v137;
										break 'b22;
									}
								}
								'b25: {
									v155 = v154;
									v156 = bic_r(v129, v155);
									v157 = any(&v156);
									if v157 {
										v162 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v136), splat(4u32 as u32))));
										v165 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v156, v162), 1);
										v167 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v170 = add_r(add_r(splat(v167 as u32), mul_r(splat(128u32 as u32), v165)), splat(8u32 as u32));
										v173 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v156, v170), 1);
										v176 = bsl_r(v156, ceq_r(cne_r(v173, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), v154);
										v179 = v176;
										break 'b25;
									} else {
										v179 = v154;
										break 'b25;
									}
								}
								v180 = v179;
								v181 = and_r(v129, v180);
								v182 = orr_r(v128, v181);
								v183 = bic_r(v129, v89);
								v184 = bic_r(v183, v182);
								v185 = any(&v184);
								if v185 {
									'b30: {
										v187 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v184, v94), 1);
										v188 = add_r(splat(4u32 as u32), v187);
										v189 = (((v34 as u64)) as *const u32).read_unaligned();
										v193 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v189 as u32), a5), v188)));
										v196 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v184, v193), 1);
										v197 = add_r(v80, splat(12u32 as u32));
										v199 = add64(splat64(a1 as u64), cat_w(v197, R([vdupq_n_u32(0); 2])));
										v200 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v184, v197), 1);
										v204 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v200.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
										v205 = and_r(v184, v204);
										v206 = bic_r(v184, v204);
										v207 = any(&v205);
										if v207 {
											v210 = if0755a05b8d2ce1e(cx, fp.wrapping_add(29696), v205, a2, a3, v136);
											v213 = v210;
											break 'b30;
										} else {
											v213 = splat(v18 as u32);
											break 'b30;
										}
									}
									'b33: {
										v214 = bsl_r(v206, splat(4294967295u32 as u32), v213);
										v215 = ceq_r(v214, splat(4294967295u32 as u32));
										v218 = and_r(v215, cne_r(and_r(v196, splat(2147483648u32 as u32)), splat(0u32 as u32)));
										v219 = v218;
										v220 = and_r(v184, v219);
										v221 = any(&v220);
										if v221 {
											v223 = i3778900c04f4c6f8(cx, fp.wrapping_add(29696), v220, a2, a3, v136);
											v225 = bsl_r(v220, cne_r(v223, splat(4294967295u32 as u32)), v218);
											v228 = v225;
											break 'b33;
										} else {
											v228 = v218;
											break 'b33;
										}
									}
									'b36: {
										v229 = v228;
										v230 = and_r(v184, v229);
										v231 = bic_r(v184, v229);
										v232 = any(&v230);
										if v232 {
											v234 = i3778900c04f4c6f8(cx, fp.wrapping_add(29696), v230, a2, a3, v136);
											v235 = i3778900c04f4c6f8(cx, fp.wrapping_add(29696), v230, a2, a3, v136);
											v236 = add_r(splat(v33 as u32), v235);
											v240 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v230, v236), 4);
											v241 = i874e2f824ac30ba5(cx, fp.wrapping_add(37888), v230, a0, v240);
											v243 = lda_u32(add64(v241, splat64(344u64 as u64)), v230);
											v245 = id43fee1737daa4ff(cx, fp.wrapping_add(29696), v230, a0, a3, v234, v196, sub_r(v243, splat(1u32 as u32)));
											v246 = bsl_w(v230, v245, v67);
											v249 = v246;
											break 'b36;
										} else {
											v249 = v67;
											break 'b36;
										}
									}
									'b41: {
										v250 = any(&v231);
										if v250 {
											'b42: {
												v253 = cne_r(v214, splat(4294967295u32 as u32));
												v254 = and_r(v231, v253);
												v255 = bic_r(v231, v253);
												v256 = any(&v254);
												if v256 {
													v265 = add_r(splat(v33 as u32), v214);
													v269 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v254, v265), 4);
													v270 = i874e2f824ac30ba5(cx, fp.wrapping_add(37888), v254, a0, v269);
													v272 = lda_u32(add64(v270, splat64(344u64 as u64)), v254);
													v274 = ic8c47fa31c466659(cx, fp.wrapping_add(29696), v254, v270, v196, sub_r(v272, splat(1u32 as u32)));
													v275 = bsl_w(v254, v274, v249);
													v278 = v275;
													break 'b42;
												} else {
													v278 = v249;
													break 'b42;
												}
											}
											v279 = any(&v255);
											if v279 {
												v281 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v255, v197), 1);
												v283 = and_r(R(core::array::from_fn(|r| vshlq_u32(v281.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
												v284 = (((v34 as u64)) as *const u32).read_unaligned();
												v288 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v284 as u32), a5), splat(2u32 as u32))));
												v291 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v255, v288), 1);
												v293 = i27e104078fded788(cx, fp.wrapping_add(29696), v255, v61, a5, v136, v283, v291);
												v297 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v136), splat(1u32 as u32))));
												v300 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v255, v297), 1);
												v302 = icfd6f952892266bb(cx, fp.wrapping_add(29696), v255, a0, v293, v196, sub_r(v300, splat(1u32 as u32)));
												v303 = bsl_w(v255, v302, v278);
												v259 = v303;
												break 'b41;
											} else {
												v259 = v278;
												break 'b41;
											}
										} else {
											v259 = v249;
											break 'b41;
										}
									}
									v261 = lt64s(v68, v259);
									v262 = and_r(v184, v261);
									v263 = bsl_w(v262, v259, v68);
									(v104, v105) = (v259, v263);
									break 'b11;
								} else {
									(v104, v105) = (v67, v68);
									break 'b11;
								}
							} else {
								(v104, v105) = (v67, v68);
								break 'b11;
							}
						} else {
							(v104, v105) = (v67, v68);
							break 'b11;
						}
					}
					if v91 {
						v306 = v65.wrapping_add(1u32);
						(v64, v65, v66, v67, v68) = (v90, v306, v89, v104, v105);
						continue 'l1;
					} else {
						v71 = v105;
						break 'b6;
					}
				} else {
					v71 = v68;
					break 'b6;
				}
			} else {
				v71 = v68;
				break 'b6;
			}
		}
		return add64(v71, splat64((1i64 as i64) as u64));
	}
}

/// `merge_xpasses`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib0a53a73fe5cb06d(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i7173b1fe6dfb27d9(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `chains_scan`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib0b70b524fa4da52(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i31c9a46c69e35649(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `rel_end`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib0cdc86cb028c362(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

/// `ix_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib0ff8d3671007240(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v1: R<2>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: R<4>;
	let mut v25: u64;
	let mut v26: u64;
	let mut v29: R<4>;
	let mut v30: u64;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	v1 = k;
	v14 = fla((fp as u64).wrapping_add(7168), 480);
	v15 = fla((fp as u64).wrapping_add(22528), 216);
	v16 = (fp as u64).wrapping_add(22528);
	v17 = (fp as u64).wrapping_add(68608);
	i6ee181cb281b12ea(cx, fp.wrapping_add(52736), v1, a0, v16.wrapping_sub(v17));
	cpy(at((fp as u64).wrapping_add(7168), iota(0), 480), at((fp as u64).wrapping_add(22528), iota(0), 216), &v1, 216);
	v22 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	v23 = (v22 as u32);
	v24 = add64(v14, splat64(232u64 as u64));
	v25 = (fp as u64).wrapping_add(29440);
	v26 = (fp as u64).wrapping_add(70144);
	i4897e966601191e7(cx, fp.wrapping_add(52736), v1, a0, a1, v25.wrapping_sub(v26));
	v29 = fla((fp as u64).wrapping_add(29440), 248);
	v30 = (l64(v29)[first(&v1) & 7] as u64);
	core::ptr::copy((v30 as u64) as *const u8, (v25 as u64) as *mut u8, 248);
	cpy(at((fp as u64).wrapping_add(7168).wrapping_add(232u64), iota(0), 480), [(v25 as u64); 8], &v1, 248);
	v33 = ia16a2e87b04ca48e(cx, fp.wrapping_add(52736), v1, v24);
	v37 = (((a1.wrapping_add(((v23.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	(v39, v40) = (v1, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v41 = any(&v39);
			if v41 {
				v60 = clt_r(v40, v33);
				v61 = and_r(v39, v60);
				v62 = any(&v61);
				if v62 {
					v66 = bsl_r(v61, mul_r(v40, splat(2u32 as u32)), v40);
					(v39, v40) = (v61, v66);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v43 = fla((fp as u64).wrapping_add(37376), 480);
		v44 = add64(splat64(a2 as u64), v43);
		v45 = add64(v44, splat64(0u64 as u64));
		cpy(at((fp as u64).wrapping_add(37376).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 480), at((fp as u64).wrapping_add(7168).wrapping_add(0u64), iota(0), 480), &v1, 216);
		cpy(at((fp as u64).wrapping_add(37376).wrapping_add((a2 as u64)).wrapping_add(232u64), iota(0), 480), at((fp as u64).wrapping_add(7168).wrapping_add(232u64), iota(0), 480), &v1, 248);
		stj_u32(v1, splat(v23 as u32), |j| (((fp as u64).wrapping_add(37376).wrapping_add((a2 as u64)).wrapping_add(216u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v33, |j| (((fp as u64).wrapping_add(37376).wrapping_add((a2 as u64)).wrapping_add(220u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, splat(v37 as u32), |j| (((fp as u64).wrapping_add(37376).wrapping_add((a2 as u64)).wrapping_add(224u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v40, |j| (((fp as u64).wrapping_add(37376).wrapping_add((a2 as u64)).wrapping_add(228u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		return ;
	}
}

/// `merge_digests_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib10fe1ee82ba136c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i3ecd1b0869398353(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `enc_slope`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib12db17f187bc3e4(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v73: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v94: R<4>;
	let mut v96: R<4>;
	let mut v99: R<4>;
	let mut v102: R<4>;
	'b3: {
		v6 = k;
		v16 = clt_r(a2, splat(2u32 as u32));
		v17 = and_r(v6, v16);
		v18 = bic_r(v6, v17);
		v19 = any(&v18);
		if v19 {
			v21 = fla((fp as u64).wrapping_add(7424), 16);
			stj_u64(v18, a1, |j| (((fp as u64).wrapping_add(7424)).wrapping_add(j as u64 * 16)) as *mut u8);
			v24 = fla((fp as u64).wrapping_add(7432), 16);
			stj_u64(v18, sar64(a1, ((63i64 as i64) as u32) % 64), |j| (((fp as u64).wrapping_add(7432)).wrapping_add(j as u64 * 16)) as *mut u8);
			v27 = fla((fp as u64).wrapping_add(8192), 16);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v18, 16);
			v29 = fla((fp as u64).wrapping_add(1792), 16);
			cpyb((fp as u64).wrapping_add(1792), (fp as u64).wrapping_add(7424), &v18, 16);
			stj_u64(v18, a0, |j| (((fp as u64).wrapping_add(7424)).wrapping_add(j as u64 * 16)) as *mut u8);
			stj_u64(v18, sar64(a0, ((63i64 as i64) as u32) % 64), |j| (((fp as u64).wrapping_add(7432)).wrapping_add(j as u64 * 16)) as *mut u8);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v18, 16);
			v36 = fla((fp as u64).wrapping_add(2304), 16);
			cpyb((fp as u64).wrapping_add(2304), (fp as u64).wrapping_add(7424), &v18, 16);
			v38 = fla((fp as u64).wrapping_add(768), 16);
			v39 = (fp as u64).wrapping_add(768);
			v40 = (fp as u64).wrapping_add(8704);
			i593920390284602e(cx, fp.wrapping_add(7168), v18, v29, v36, v39.wrapping_sub(v40));
			v44 = ld_u64(((fp as u64).wrapping_add(768).wrapping_add(8u64)) as *const u8, iota(0), 16);
			v45 = lt64s(v44, splat64((0i64 as i64) as u64));
			stj_u64(v18, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(7424)).wrapping_add(j as u64 * 16)) as *mut u8);
			stj_u64(v18, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(7432)).wrapping_add(j as u64 * 16)) as *mut u8);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v18, 16);
			v49 = fla((fp as u64).wrapping_add(4096), 16);
			cpyb((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(7424), &v18, 16);
			v51 = fla((fp as u64).wrapping_add(3584), 16);
			v52 = (fp as u64).wrapping_add(3584);
			i593920390284602e(cx, fp.wrapping_add(7168), v18, v49, v38, v52.wrapping_sub(v40));
			cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(3584), &v18, 16);
			v56 = fla((fp as u64).wrapping_add(7936), 16);
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(768), &v18, 16);
			v58 = v45;
			v59 = and_r(v18, v58);
			v60 = bic_r(v18, v58);
			v61 = ld_u64(((fp as u64).wrapping_add(7424)) as *const u8, iota(0), 16);
			v62 = ld_u64(((fp as u64).wrapping_add(7936)) as *const u8, iota(0), 16);
			v63 = bsl_w(v60, v62, v61);
			v64 = ld_u64(((fp as u64).wrapping_add(7432)) as *const u8, iota(0), 16);
			v65 = fla((fp as u64).wrapping_add(7944), 16);
			v66 = ld_u64(((fp as u64).wrapping_add(7944)) as *const u8, iota(0), 16);
			v67 = bsl_w(v60, v66, v64);
			v68 = fla((fp as u64).wrapping_add(9216), 16);
			stj_u64(v18, v63, |j| (((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
			stj_u64(v18, v67, |j| (((fp as u64).wrapping_add(9216).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
			v73 = fla((fp as u64).wrapping_add(3072), 16);
			cpyb((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(9216), &v18, 16);
			cpyb((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(9216), &v18, 16);
			v77 = ld_u64(((fp as u64).wrapping_add(3072).wrapping_add(0u64)) as *const u8, iota(0), 16);
			v79 = cat_w(sub_r(a2, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
			v80 = shl64(v77, (16u64 as u32) % 64);
			v81 = shr64(v77, (48u64 as u32) % 64);
			v83 = shl64(bsl_w(v18, { let w0 = l64(v81); let w1 = l64(v79); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), (32u64 as u32) % 64);
			v85 = orr_r(v83, shr64(v80, (32u64 as u32) % 64));
			v86 = bsl_w(v18, { let w0 = l64(v85); let w1 = l64(v79); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4]));
			v88 = shl64(bsl_w(v18, { let w0 = l64(v85); let w1 = l64(v79); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), (32u64 as u32) % 64);
			v91 = orr_r(v88, and_r(v80, splat64(((4294967295u32 as u64)) as u64)));
			v92 = shl64(v86, (32u64 as u32) % 64);
			v94 = orr_r(v92, bsl_w(v18, { let w0 = l64(v91); let w1 = l64(v79); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
			v96 = sub64(splat64(0u64 as u64), v94);
			v99 = bsl_w(v18, bsl_w(v60, v94, v96), splat64((0i64 as i64) as u64));
			v102 = v99;
			break 'b3;
		} else {
			v102 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v102;
}

