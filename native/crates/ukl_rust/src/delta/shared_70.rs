//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ukl_tg_reduce64`, called.
pub(super) unsafe extern "C" fn id59615716ce1439a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u32, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v18: R<4>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v34: R<4>;
	let mut v41: R<4>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: u32;
	let mut v66: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v68: R<2>;
	let mut v71: R<4>;
	let mut v74: R<2>;
	let mut v77: R<4>;
	let mut v85: u32;
	let mut v87: u64;
	let mut v89: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v111: u64;
	let mut v96: u32;
	let mut v101: u32;
	let mut v103: u64;
	let mut v107: u32;
	let mut v109: u64;
	let mut v116: u64;
	let mut v123: u64;
	let mut v118: i64;
	let mut v120: bool;
	let mut v131: u32;
	v3 = k;
	v14 = and_r(a2, splat(7));
	v15 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a2.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) };
	v16 = a3.checked_div(8u32).unwrap_or(0);
	(v18, v19) = (a1, 1u32);
	'l1: loop {
		'b4: {
			v20 = lo::<2, 4>(v18);
			v21 = (v19 & 7u32);
			v22 = { let (_d, _v, _k) = ((v21) as u32, v20, v3); match _d { 1 => and_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor1_u32(_k.0[r]); r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor1_u32(_v.0[r]); r += 1; } R(_o) }), 2 => and_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor2_u32(_k.0[r]); r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor2_u32(_v.0[r]); r += 1; } R(_o) }), 4 => and_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = _k.0[r ^ 1]; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = _v.0[r ^ 1]; r += 1; } R(_o) }), _ => { let v = words2(_v); let b = bits(&_k); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32 ^ _d) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) } } };
			v25 = { let (_d, _v, _k) = ((v21) as u32, (lo::<2, 4>(shr64(v18, (32u64 as u32) % 64))), v3); match _d { 1 => and_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor1_u32(_k.0[r]); r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor1_u32(_v.0[r]); r += 1; } R(_o) }), 2 => and_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor2_u32(_k.0[r]); r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor2_u32(_v.0[r]); r += 1; } R(_o) }), 4 => and_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = _k.0[r ^ 1]; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = _v.0[r ^ 1]; r += 1; } R(_o) }), _ => { let v = words2(_v); let b = bits(&_k); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32 ^ _d) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) } } };
			v27 = shl64(cat_w(v25, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v29 = orr_r(v27, cat_w(v22, R([vdupq_n_u32(0); 2])));
			v30 = (a0 == 0u32);
			if v30 {
				v34 = add64(v18, v29);
				v41 = v34;
				break 'b4;
			} else {
				v36 = v18;
				v38 = lt64s(v36, v29);
				if ((a0 == 1u32)) {
					v44 = v38;
					v45 = bic_r(v3, v44);
					v46 = bsl_w(v45, v29, v18);
					v41 = v46;
					break 'b4;
				} else {
					v48 = v38;
					v49 = bic_r(v3, v48);
					v50 = bsl_w(v49, v18, v29);
					v41 = v50;
					break 'b4;
				}
			}
		}
		'b11: {
			v42 = any(&v3);
			if v42 {
				v52 = v19.wrapping_shl(1u32 as u32);
				if v42 {
					if ((v52 < 8u32)) {
						(v18, v19) = (v41, v52);
						continue 'l1;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			} else {
				break 'b11;
			}
		}
		'b16: {
			if ((v16 <= 1u32)) {
				v66 = v41;
				break 'b16;
			} else {
				'b19: {
					v62 = ceq_r(v14, splat(0u32 as u32));
					v63 = and_r(v3, v62);
					v64 = any(&v63);
					if v64 {
						v68 = mul_r(splat(2u32 as u32), v15);
						v71 = add64(splat64(a4 as u64), mul64(cat_w(v68, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						stg_u32_o((0u64.wrapping_add((a4 as u64))) as *mut u8, v68, 4, v63, (lo::<2, 4>(v41)));
						v74 = add_r(v68, splat(1u32 as u32));
						v77 = add64(splat64(a4 as u64), mul64(cat_w(v74, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						stg_u32_o((0u64.wrapping_add((a4 as u64))) as *mut u8, v74, 4, v63, (lo::<2, 4>(shr64(v41, (32u64 as u32) % 64))));
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b23: {
					v85 = (((a4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v87 = ((v85 as u64)).wrapping_shl(32u64 as u32);
					v89 = (((a4.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v91 = (v87 | ((v89 as u64)));
					if ((1u32 < v16)) {
						(v94, v95) = (v91, 1u32);
						'l22: loop {
							'b26: {
								v96 = 2u32.wrapping_mul(v95);
								v101 = (((a4.wrapping_add((((v96.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v103 = ((v101 as u64)).wrapping_shl(32u64 as u32);
								v107 = (((a4.wrapping_add((((v96 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v109 = (v103 | ((v107 as u64)));
								if v30 {
									v116 = v94.wrapping_add(v109);
									v123 = v116;
									break 'b26;
								} else {
									v118 = (v94 as i64);
									v120 = (v118 < ((v109 as i64)));
									if ((a0 == 1u32)) {
										if v120 {
											v123 = v94;
											break 'b26;
										} else {
											v123 = v109;
											break 'b26;
										}
									} else {
										if v120 {
											v123 = v109;
											break 'b26;
										} else {
											v123 = v94;
											break 'b26;
										}
									}
								}
							}
							if v42 {
								v131 = v95.wrapping_add(1u32);
								if v42 {
									if ((v131 < v16)) {
										(v94, v95) = (v123, v131);
										continue 'l22;
									} else {
										v111 = v123;
										break 'b23;
									}
								} else {
									v111 = v123;
									break 'b23;
								}
							} else {
								v111 = v123;
								break 'b23;
							}
						}
					} else {
						v111 = v91;
						break 'b23;
					}
				}
				v66 = splat64(v111 as u64);
				break 'b16;
			}
		}
		return v66;
	}
}

/// `k0_index_for`, called.
pub(super) unsafe extern "C" fn id59983f382817166(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v20: u32;
	let mut v18: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: bool;
	'b3: {
		v2 = k;
		v10 = (((a0.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		if ((v11 == 0u32)) {
			v20 = 0u32;
			break 'b3;
		} else {
			v18 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v20 = v18;
			break 'b3;
		}
	}
	'b6: {
		v22 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		if ((a1 == 0u32)) {
			v35 = v20;
			break 'b6;
		} else {
			v28 = 2u32.wrapping_mul(v23.wrapping_add(a1));
			if ((v28 <= v20)) {
				v35 = v20;
				break 'b6;
			} else {
				'b11: {
					if ((v20 > 16u32.checked_div(2u32).unwrap_or(0))) {
						v37 = 2u32.wrapping_mul(v20);
						v40 = v37;
						break 'b11;
					} else {
						v40 = 16u32;
						break 'b11;
					}
				}
				if ((v28 > v40)) {
					v43 = v40;
					'l14: loop {
						v44 = v43.wrapping_mul(2u32);
						v45 = any(&v2);
						if v45 {
							if ((v28 > v44)) {
								v43 = v44;
								continue 'l14;
							} else {
								v35 = v44;
								break 'b6;
							}
						} else {
							v35 = v44;
							break 'b6;
						}
					}
				} else {
					v35 = v40;
					break 'b6;
				}
			}
		}
	}
	return v35;
}

/// `ic_run_start`, called.
pub(super) unsafe extern "C" fn id5b1fcff769c4248(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v7: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v42: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v49: u64;
	let mut v55: u32;
	let mut v57: u64;
	let mut v60: u64;
	'b3: {
		v7 = k;
		v15 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v17)) {
			v21 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v21;
			break 'b3;
		} else {
			'b6: {
				v23 = i729336f92c7873b8(cx, fp.wrapping_add(1536), v7[0], v7[1], a0);
				v24 = (a1 as u64);
				v25 = (v15 as u64);
				v26 = v24.wrapping_mul(v25);
				if ((v15 == 0u32)) {
					v34 = 0u64;
					break 'b6;
				} else {
					if ((v15 >= 64u32)) {
						v57 = (!0u64);
						v34 = v57;
						break 'b6;
					} else {
						v60 = 1u64.wrapping_shl(v25 as u32).wrapping_sub(1u64);
						v34 = v60;
						break 'b6;
					}
				}
			}
			v36 = (v26.wrapping_shr(6u64 as u32) as u32);
			v38 = (((v26 & 63u64)) as u32);
			v39 = 8u32.wrapping_mul(v36);
			v42 = (((v23.wrapping_add(((v39 as u64))) as u64)) as *const u64).read_unaligned();
			v46 = (((v23.wrapping_add(((v39.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
			v48 = v42.wrapping_shr(((v38 as u64)) as u32);
			v49 = v46.wrapping_shl(1u64 as u32);
			v55 = (((((v48 | v49.wrapping_shl(((63u32.wrapping_sub(v38) as u64)) as u32))) & v34)) as u32);
			v29 = v55;
			break 'b3;
		}
	}
	return v29;
}

/// `plan_lines_fold_items`'s chunk of every lane.
pub(super) unsafe fn id621289a96a018c0(cx: Cx) {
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
	i2b6aa6cd57b7b38d(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `merge_encsum`'s chunk of every lane.
pub(super) unsafe fn id66d36de115877c5(cx: Cx) {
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
	ic41e7d524a3f82e7(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `ukl_sg_shuffle_up_u64`, called.
pub(super) unsafe extern "C" fn id6871cb91f0bf990(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<4>;
	v1 = k;
	v4 = lo::<2, 4>(a0);
	v5 = { let (_d, _v, _k) = ((a1) as u32, v4, v1); match _d { 1 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_k.0[0]) } else { vshuf_up1_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_v.0[0]) } else { vshuf_up1_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 2 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_k.0[0]) } else { vshuf_up2_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_v.0[0]) } else { vshuf_up2_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 4 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _k.0[r - 1] } else { _k.0[r] }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _v.0[r - 1] } else { _v.0[r] }; r += 1; } R(_o) }, _v), _ => { let v = words2(_v); let b = bits(&_k); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32).wrapping_sub(_d) as usize) % 32; if _d <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; j += 1; } _o }) } } };
	v6 = iota(cx.lid0 % 32);
	v8 = cge_r(v6, splat(a1 as u32));
	v9 = bic_r(v1, v8);
	v10 = bsl_r(v9, v4, v5);
	v12 = lo::<2, 4>(shr64(a0, (32u64 as u32) % 64));
	v13 = { let (_d, _v, _k) = ((a1) as u32, v12, v1); match _d { 1 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_k.0[0]) } else { vshuf_up1_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_v.0[0]) } else { vshuf_up1_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 2 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_k.0[0]) } else { vshuf_up2_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_v.0[0]) } else { vshuf_up2_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 4 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _k.0[r - 1] } else { _k.0[r] }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _v.0[r - 1] } else { _v.0[r] }; r += 1; } R(_o) }, _v), _ => { let v = words2(_v); let b = bits(&_k); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32).wrapping_sub(_d) as usize) % 32; if _d <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; j += 1; } _o }) } } };
	v16 = shl64(cat_w(bsl_r(v9, v12, v13), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	return orr_r(v16, cat_w(v10, R([vdupq_n_u32(0); 2])));
}

/// `consolidate_seal_items`'s chunk of every lane.
pub(super) unsafe fn id6efe417ad8e0987(cx: Cx) {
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
	id29db574ef513a28(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `merge_encwords`'s chunk of every lane.
pub(super) unsafe fn id6f70eb55016e9f0(cx: Cx) {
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
	{ let c0: R<4> = splat64(v5 as u64); ib64a68568fa8b244(cx, fp.wrapping_add(8192), v1[0], v1[1], c0[0], c0[1], c0[2], c0[3], v64, v65[0], v65[1]) };
	return;
}

/// `clif_f17_number`, called.
pub(super) unsafe extern "C" fn id71512b1eef8a608(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v24: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	let mut v38: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v41: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b4: {
		v1 = k;
		v10 = 0u32;
		v17 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = i8c21009365bc61f4(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, v17, a3[0], a3[1], 1u32);
		v19 = lo::<2, 4>(v18);
		v24 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v26 = clt_r(v19, splat(v24 as u32));
		v27 = and_r(v1, v26);
		v28 = bic_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = sub_r(v19, splat(v24 as u32));
			v36 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v38 = add_r(splat(v24 as u32), mul_r(v31, splat(v36 as u32)));
			(v43, v44, v45) = (v28, v28, splat(v10 as u32));
			'l3: loop {
				v46 = any(&v43);
				if v46 {
					v48 = iota(cx.lid0 % 32);
					v49 = (words2(v48)[first(&v43) & 7] as u32);
					v51 = ceq_r(v48, splat(v49 as u32));
					v52 = and_r(v43, v51);
					v53 = (words2(a3)[first(&v52) & 7] as u32);
					v54 = ibdfec9902d14ba94(cx, fp.wrapping_add(2048), v52[0], v52[1], a0, a1, a2, 0u32, v53);
					v55 = bsl_r(v52, splat(v54 as u32), v45);
					v56 = bic_r(v43, v52);
					(v43, v44, v45) = (v56, v52, v55);
					continue 'l3;
				} else {
					v59 = bsl_r(v28, add_r(v38, v45), v19);
					v41 = v59;
					break 'b4;
				}
			}
		} else {
			v41 = v19;
			break 'b4;
		}
	}
	return v41;
}

/// `perm_span`, called.
pub(super) unsafe extern "C" fn id721624ed39d7874(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v2: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v41: R<4>;
	'b3: {
		v2 = k;
		v7 = add64(a0, splat64(8u64 as u64));
		v8 = add64(a0, splat64(72u64 as u64));
		v9 = iac9239cf03be6074(cx, fp.wrapping_add(2048), v2[0], v2[1], v7[0], v7[1], v7[2], v7[3], a1[0], a1[1], a1[2], a1[3]);
		v10 = fla((fp as u64).wrapping_add(1280), 4);
		zrow((fp as u64).wrapping_add(1280), &v2, 8);
		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v13 = fla((fp as u64).wrapping_add(1408), 4);
		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v16 = lda_u32_o(add64(v7, splat64(8u64 as u64)), v2);
		v17 = clt_r(v9, v16);
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i9d95321c1ed2d317(cx, fp.wrapping_add(2048), v19[0], v19[1], v7[0], v7[1], v7[2], v7[3], v9[0], v9[1]);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i9d95321c1ed2d317(cx, fp.wrapping_add(2048), v29[0], v29[1], v8[0], v8[1], v8[2], v8[3], v9[0], v9[1]);
			{ let v = (lo::<2, 4>(v32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v29, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v36 = { let c0: R<2> = add_r(v9, splat(1u32 as u32)); i9d95321c1ed2d317(cx, fp.wrapping_add(2048), v29[0], v29[1], v8[0], v8[1], v8[2], v8[3], c0[0], c0[1]) };
			{ let v = (lo::<2, 4>(v36)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v29, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((fp as u64).wrapping_add(1536), 4);
	cpyw((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `wave_seed_seed_items_inner`, called.
pub(super) unsafe extern "C" fn id76ccc8a315febe6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v7: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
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
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v142: u64;
	let mut v143: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u32;
	let mut v162: u32;
	let mut v164: u32;
	let mut v167: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	i871f2def329154fc(cx, fp.wrapping_add(20480), v7[0], v7[1]);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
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
				if ((0u32 < v47)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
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
								v128 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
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
								v139 = a1.wrapping_add((((v82.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = a2.wrapping_add(((v82.wrapping_mul(v51) as u64)));
								v143 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v52 as u64) as *const u8, (v143 as u64) as *mut u8, 176);
								v146 = (((v139.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v147 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v112[0], v112[1], v143, v146);
								v149 = (((v139.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v150 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v112[0], v112[1], v143, v149);
								v152 = (((v139.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v153 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v112[0], v112[1], v143, v152);
								v155 = (((v139.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v156 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v112[0], v112[1], v143, v155);
								v158 = (((v142.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v159 = i1bac33b4702c96c7(cx, fp.wrapping_add(28672), v112[0], v112[1], v147, v150, v153, v156, v158);
								v162 = v159;
								break 'b25;
							} else {
								v162 = v44;
								break 'b25;
							}
						}
						v164 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v162 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v164);
						if v62 {
							v167 = v82.wrapping_add(1u32);
							if v62 {
								if ((v167 < v47)) {
									v82 = v167;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `clif_t_ld`, called.
pub(super) unsafe extern "C" fn id7b3e245c1b726b4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 2]));
		v12 = { let c0: R<4> = add64(v9, cat_w(a2, R([vdupq_n_u32(0); 2]))); ib168f9092264cb6a(cx, fp.wrapping_add(2048), v2[0], v2[1], a0, c0[0], c0[1], c0[2], c0[3], a3) };
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `wave_map_scan`'s chunk of every lane.
pub(super) unsafe fn id7da8d245bde94fa(cx: Cx) {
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
	ibc48a9c762085d0d(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `delta_start`, called.
pub(super) unsafe extern "C" fn id7e3f3608323407a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v23: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	v6 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = 0u32;
	(v16, v17, v18, v19, v20) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v16);
			if v21 {
				v27 = cne_r(v17, splat(4294967295u32 as u32));
				v28 = and_r(v16, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = if29bf7ac1a461212(cx, fp.wrapping_add(7168), v28[0], v28[1], a0, v17[0], v17[1]);
						v34 = lda_u32(add64(v32, splat64(328u64 as u64)), v28);
						v37 = ceq_r(ceq_r(v34, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 2]));
						v38 = and_r(v28, v37);
						v39 = any(&v38);
						if v39 {
							v42 = i53756064951ef786(cx, fp.wrapping_add(7168), v38[0], v38[1], v32[0], v32[1], v32[2], v32[3]);
							v44 = bsl_r(v38, add_r(v18, v42), v19);
							v45 = orr_r(v20, v38);
							(v48, v49) = (v45, v44);
							break 'b9;
						} else {
							(v48, v49) = (v20, v19);
							break 'b9;
						}
					}
					v50 = bic_r(v28, v48);
					v51 = any(&v50);
					if v51 {
						v54 = lda_u32(add64(v32, splat64(336u64 as u64)), v50);
						v56 = lda_u32(add64(v32, splat64(332u64 as u64)), v50);
						v58 = clt_r(v54, v56);
						v59 = bic_r(v50, v58);
						v62 = bsl_r(v50, add_r(v18, bsl_r(v59, v56, v54)), v18);
						v64 = lda_u32(add64(v32, splat64(64u64 as u64)), v50);
						v65 = ceq_r(v64, splat(809911634u32 as u32));
						v66 = v65;
						v67 = and_r(v50, v66);
						v69 = lda_u32(add64(v32, splat64(68u64 as u64)), v67);
						v72 = and_r(v65, cgt_r(v69, splat(0u32 as u32)));
						v73 = and_r(v50, v72);
						v74 = bic_r(v50, v72);
						v76 = lda_u32(add64(v32, splat64(72u64 as u64)), v73);
						v78 = bsl_r(v50, bsl_r(v74, splat(4294967295u32 as u32), v76), v17);
						(v16, v17, v18, v19, v20) = (v50, v78, v62, v49, v48);
						continue 'l1;
					} else {
						(v16, v17, v18, v19, v20) = (v50, v17, v18, v49, v48);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v23 = bic_r(v6, v20);
		return bsl_r(v23, v18, v19);
	}
}

/// `k0_args`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn id7f92ec1c014be87(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v16: u32;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v32: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: i64;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<2>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v16 = 0u32;
	v17 = add64(a0, splat64(8u64 as u64));
	v18 = lda_u64(v17, v0);
	v19 = add64(a0, splat64(40u64 as u64));
	v20 = lda_u64(v17, v0);
	v21 = i63d3066ababa10ee(cx, fp.wrapping_add(4096), v0[0], v0[1], v18[0], v18[1], v18[2], v18[3], v19[0], v19[1], v19[2], v19[3], v20[0], v20[1], v20[2], v20[3], a4[0], a4[1]);
	(v23, v24, v25, v26, v27) = (v0, v21, v8, splat((0i64 as i32) as u32), splat(v16 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = i282ceef37d438baa(cx, fp.wrapping_add(3072), v37[0], v37[1], a0[0], a0[1], a0[2], a0[3], v24[0], v24[1]);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 2]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = lda_u64(add64(a0, splat64(176u64 as u64)), v46);
							v52 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v53 = sx64(a3);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							{ let c0: R<4> = splat64(v54 as u64); let c1: R<4> = cat_w(v24, R([vdupq_n_u32(0); 2])); i1db6571f4fddd4ae(cx, fp.wrapping_add(3072), v46[0], v46[1], a1[0], a1[1], a1[2], a1[3], 2u32, v51[0], v51[1], v51[2], v51[3], v52[0], v52[1], v52[2], v52[3], v53[0], v53[1], v53[2], v53[3], c0[0], c0[1], c0[2], c0[3], v57[0], v57[1], v57[2], v57[3], c1[0], c1[1], c1[2], c1[3]) };
							v60 = i16e3a82f05dfb41e(cx, fp.wrapping_add(3072), v46[0], v46[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v24[0], v24[1], a5[0], a5[1], a5[2], a5[3]);
							v62 = cne_r(v60, splat(4294967295u32 as u32));
							v63 = and_r(v46, v62);
							v64 = bsl_r(v63, v60, v27);
							v65 = orr_r(v25, v63);
							(v68, v69, v70) = (v65, v56, v64);
							break 'b9;
						} else {
							(v68, v69, v70) = (v25, v26, v27);
							break 'b9;
						}
					}
					v71 = bic_r(v37, v68);
					v72 = any(&v71);
					if v72 {
						v74 = id51de71e2d537073(cx, fp.wrapping_add(3072), v71[0], v71[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], v24[0], v24[1]);
						(v23, v24, v25, v26, v27) = (v71, v74, v68, v69, v70);
						continue 'l1;
					} else {
						(v30, v31) = (v68, v70);
						break 'b6;
					}
				} else {
					(v30, v31) = (v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31) = (v25, v27);
				break 'b6;
			}
		}
		v32 = bic_r(v0, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `clif_f16_end_of`, called.
#[inline]
pub(super) unsafe extern "C" fn id800ccd59a2b2174(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = id1a837e201567824(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
	v6 = ieef993e4cfce3bd6(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3, v5);
	return v6;
}

/// `state_get`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn id825ee3d033af780(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u64;
	let mut v8: u64;
	let mut v10: R<4>;
	v0 = k;
	v5 = i9db7bd0837086154(cx, fp.wrapping_add(9728), v0[0], v0[1], a0, a1, a2);
	v6 = (fp as u64).wrapping_add(6400);
	i31b3a3c2fac97994(cx, fp.wrapping_add(9728), v0[0], v0[1], a0, v5);
	v8 = (fp as u64).wrapping_add(18432);
	core::ptr::copy((v8 as u64) as *const u8, (v6 as u64) as *mut u8, 80);
	v10 = if1c4705255e2ddd4(cx, fp.wrapping_add(9728), v0[0], v0[1], v6, a2, a3);
	return v10;
}

/// `ch_term`, called.
pub(super) unsafe extern "C" fn id84bf04f4467a46e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	'b3: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		sta_u64(a3, v1, splat64((0i64 as i64) as u64));
		v20 = add64(a0, splat64(188u64 as u64));
		v21 = lda_u32(v20, v1);
		v22 = (words2(v21)[first(&v1) & 7] as u32);
		v23 = i776559ce4c19fd6e(cx, fp.wrapping_add(8704), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v22, a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3]);
		v25 = cne_r(v23, splat(4294967295u32 as u32));
		v26 = and_r(v1, v25);
		v27 = any(&v26);
		if v27 {
			v29 = lda_u32(v20, v26);
			v30 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(8704), v26[0], v26[1], a0[0], a0[1], a0[2], a0[3], v29[0], v29[1], v23[0], v23[1], c0[0], c0[1]) };
			sta_u64(a3, v26, v30);
			(v34, v35) = (v26, 1u32);
			break 'b3;
		} else {
			(v34, v35) = (v8, v11);
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v39 = add64(a0, splat64(192u64 as u64));
				v40 = lda_u32(v39, v36);
				v41 = (words2(v40)[first(&v36) & 7] as u32);
				v42 = i776559ce4c19fd6e(cx, fp.wrapping_add(8704), v36[0], v36[1], a0[0], a0[1], a0[2], a0[3], v41, a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3]);
				v44 = cne_r(v42, splat(4294967295u32 as u32));
				v45 = and_r(v36, v44);
				v46 = any(&v45);
				if v46 {
					v51 = lda_u32(v39, v45);
					v52 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(8704), v45[0], v45[1], a0[0], a0[1], a0[2], a0[3], v51[0], v51[1], v42[0], v42[1], c0[0], c0[1]) };
					sta_u64(a3, v45, v52);
					v54 = bsl_r(v45, splat(4u32 as u32), splat(v35 as u32));
					v55 = orr_r(v34, v45);
					(v58, v59) = (v55, v54);
					break 'b9;
				} else {
					(v58, v59) = (v34, splat(v35 as u32));
					break 'b9;
				}
			}
			v60 = bic_r(v36, v58);
			v61 = any(&v60);
			if v61 {
				'b14: {
					v63 = add64(a0, splat64(196u64 as u64));
					v64 = lda_u32(v63, v60);
					v65 = (words2(v64)[first(&v60) & 7] as u32);
					v66 = i776559ce4c19fd6e(cx, fp.wrapping_add(8704), v60[0], v60[1], a0[0], a0[1], a0[2], a0[3], v65, a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3]);
					v68 = cne_r(v66, splat(4294967295u32 as u32));
					v69 = and_r(v60, v68);
					v70 = any(&v69);
					if v70 {
						v73 = lda_u32(v63, v69);
						v74 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(8704), v69[0], v69[1], a0[0], a0[1], a0[2], a0[3], v73[0], v73[1], v66[0], v66[1], c0[0], c0[1]) };
						sta_u64(a3, v69, v74);
						v76 = bsl_r(v69, splat(5u32 as u32), v59);
						v77 = orr_r(v58, v69);
						(v80, v81) = (v77, v76);
						break 'b14;
					} else {
						(v80, v81) = (v58, v59);
						break 'b14;
					}
				}
				v82 = bic_r(v60, v80);
				v83 = any(&v82);
				if v83 {
					v86 = lda_u32(add64(a0, splat64(200u64 as u64)), v82);
					v87 = (words2(v86)[first(&v82) & 7] as u32);
					v88 = i776559ce4c19fd6e(cx, fp.wrapping_add(8704), v82[0], v82[1], a0[0], a0[1], a0[2], a0[3], v87, a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3]);
					v90 = cne_r(v88, splat(4294967295u32 as u32));
					v91 = and_r(v82, v90);
					v92 = bsl_r(v91, splat(6u32 as u32), v81);
					v93 = orr_r(v80, v91);
					v94 = bic_r(v82, v93);
					v95 = bsl_r(v94, splat(0u32 as u32), v92);
					v49 = v95;
					break 'b8;
				} else {
					v49 = v81;
					break 'b8;
				}
			} else {
				v49 = v59;
				break 'b8;
			}
		} else {
			v49 = splat(v35 as u32);
			break 'b8;
		}
	}
	return v49;
}

/// `state_get`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn id85424c7ffd1f0f4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	v0 = k;
	v5 = ia7d0b24c1a14711d(cx, fp.wrapping_add(9728), v0[0], v0[1], a0, a1, a2[0], a2[1]);
	v6 = fla((fp as u64).wrapping_add(6400), 80);
	icca6e903cb52d6e0(cx, fp.wrapping_add(9728), v0[0], v0[1], a0, v5[0], v5[1]);
	v8 = fla((fp as u64).wrapping_add(18432), 80);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v0, 80);
	v10 = { let c0: R<2> = splat(a3 as u32); i38fd34070b408a98(cx, fp.wrapping_add(9728), v0[0], v0[1], v6[0], v6[1], v6[2], v6[3], a2[0], a2[1], c0[0], c0[1]) };
	return v10;
}

/// `wv_xoutputs`, called.
pub(super) unsafe extern "C" fn id875d5f1cdec7d68(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1]);
	let mut v5: R<2>;
	let mut v12: R<2>;
	let mut v16: u32;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<4>;
	let mut v223: u64;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v112: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v129: R<4>;
	let mut v133: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v120: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v216: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v154: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<4>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v195: bool;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<4>;
	let mut v207: R<4>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	'b5: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v28 = (l64(a0)[first(&v5) & 7] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v5, v30);
		v32 = (l64(a2)[first(&v5) & 7] as u64);
		v34 = eq64(a2, splat64(v32 as u64));
		v35 = bic_r(v5, v34);
		v36 = orr_r(v31, v35);
		v37 = (l64(a4)[first(&v5) & 7] as u64);
		v39 = eq64(a4, splat64(v37 as u64));
		v40 = bic_r(v5, v39);
		v41 = orr_r(v36, v40);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v44 = add64(a0, splat64(176u64 as u64));
				v45 = lda_u64(v44, v5);
				v48 = lda_u32_o(add64(v45, cat_w(a3, R([vdupq_n_u32(0); 2]))), v5);
				v49 = fla((fp as u64).wrapping_add(10752), 4);
				{ let p = ((fp as u64).wrapping_add(10752)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v5.0[r], v.0[r], o)); } }
				v51 = ceq_r(v48, splat(2u32 as u32));
				v52 = v51;
				v53 = and_r(v5, v52);
				v54 = bic_r(v5, v52);
				v55 = any(&v53);
				if v55 {
					v61 = fla((fp as u64).wrapping_add(10496), 4);
					v223 = (fp as u64).wrapping_add(10496);
					v62 = i57608dc3561da126(cx, fp.wrapping_add(11776), v53[0], v53[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a3[0], a3[1], v223, v49[0], v49[1], v49[2], v49[3]);
					v65 = v62;
					break 'b6;
				} else {
					v65 = splat(v16 as u32);
					break 'b6;
				}
			}
			'b9: {
				v66 = bsl_r(v54, splat(4294967295u32 as u32), v65);
				v68 = cne_r(v66, splat(4294967295u32 as u32));
				v69 = and_r(v5, v68);
				v70 = any(&v69);
				if v70 {
					v72 = i3f869e7883187c7f(cx, fp.wrapping_add(11776), v69[0], v69[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a3[0], a3[1], v66[0], v66[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1]);
					(v75, v76) = (v69, v72);
					break 'b9;
				} else {
					(v75, v76) = (v12, splat(v16 as u32));
					break 'b9;
				}
			}
			v77 = bic_r(v5, v75);
			v78 = any(&v77);
			if v78 {
				'b14: {
					v82 = orr_r(ceq_r(v48, splat(1u32 as u32)), v51);
					v83 = and_r(v77, v82);
					v84 = any(&v83);
					if v84 {
						v87 = i71bbd45fda6a12de(cx, fp.wrapping_add(11776), v83[0], v83[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a3[0], a3[1], false, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1]);
						v88 = bsl_r(v83, v87, v76);
						v89 = orr_r(v75, v83);
						(v92, v93) = (v89, v88);
						break 'b14;
					} else {
						(v92, v93) = (v75, v76);
						break 'b14;
					}
				}
				v94 = bic_r(v77, v92);
				v95 = any(&v94);
				if v95 {
					'b19: {
						v98 = ceq_r(v48, splat(7u32 as u32));
						v99 = and_r(v94, v98);
						v100 = bic_r(v94, v98);
						v101 = any(&v99);
						if v101 {
							v104 = fla((fp as u64).wrapping_add(10496), 4);
							v105 = id36be418471f0edc(cx, fp.wrapping_add(11776), v99[0], v99[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
							v106 = v105;
							v107 = bic_r(v99, v106);
							{ let v = bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v99, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					'b24: {
						v112 = any(&v100);
						if v112 {
							'b25: {
								v114 = ceq_r(v48, splat(4u32 as u32));
								v115 = v114;
								v116 = and_r(v100, v115);
								v117 = any(&v116);
								if v117 {
									v129 = lda_u64(v44, v116);
									v133 = lda_u32_o(add64(v129, cat_w(add_r(a3, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v116);
									v137 = bsl_r(v116, ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v133.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(4u32 as u32)), v114);
									v140 = v137;
									break 'b25;
								} else {
									v140 = v114;
									break 'b25;
								}
							}
							'b33: {
								v141 = v140;
								v142 = and_r(v100, v141);
								v143 = bic_r(v100, v141);
								v144 = any(&v142);
								if v144 {
									'b34: {
										v146 = fla((fp as u64).wrapping_add(10496), 4);
										v147 = i5c0ed30f9edb5b13(cx, fp.wrapping_add(11776), v142[0], v142[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a3[0], a3[1], 0u32);
										v148 = ceq_r(v147, R([vdupq_n_u32(0); 2]));
										v149 = v148;
										v150 = and_r(v142, v149);
										v151 = any(&v150);
										if v151 {
											v156 = i5c0ed30f9edb5b13(cx, fp.wrapping_add(11776), v150[0], v150[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a3[0], a3[1], 1u32);
											v158 = bsl_r(v150, ceq_r(v156, R([vdupq_n_u32(0); 2])), v148);
											v161 = v158;
											break 'b34;
										} else {
											v161 = v148;
											break 'b34;
										}
									}
									v162 = v161;
									v163 = bic_r(v142, v162);
									{ let v = bsl_r(v163, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v142, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									break 'b33;
								} else {
									break 'b33;
								}
							}
							v154 = any(&v143);
							if v154 {
								'b39: {
									v169 = orr_r(ceq_r(v48, splat(3u32 as u32)), v114);
									v170 = and_r(v143, v169);
									v171 = bic_r(v143, v169);
									v172 = any(&v170);
									if v172 {
										v175 = fla((fp as u64).wrapping_add(10496), 4);
										v176 = iadd5783f3498b7fb(cx, fp.wrapping_add(11776), v170[0], v170[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a3[0], a3[1], true, 0u64, 0u32);
										v177 = cgt_r(v176, splat(0u32 as u32));
										v178 = lda_u64(v44, v170);
										v182 = lda_u32_o(add64(v178, cat_w(add_r(a3, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v170);
										v186 = and_r(cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v182.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
										v189 = cne_r(and_r(v177, splat(1)), v186);
										v190 = bic_r(v170, v189);
										{ let v = bsl_r(v190, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										break 'b39;
									} else {
										break 'b39;
									}
								}
								v195 = any(&v171);
								if v195 {
									v197 = fla((fp as u64).wrapping_add(10496), 4);
									v198 = lda_u64(v44, v171);
									v202 = lda_u32_o(add64(v198, cat_w(add_r(a3, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v171);
									v203 = and_r(v202, splat(255u32 as u32));
									v205 = { let c0: R<2> = add_r(a3, splat(32u32 as u32)); ic9c6b02b43e77521(cx, fp.wrapping_add(11776), v171[0], v171[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], c0[0], c0[1]) };
									v207 = { let c0: R<2> = add_r(a3, splat(48u32 as u32)); ic9c6b02b43e77521(cx, fp.wrapping_add(11776), v171[0], v171[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], c0[0], c0[1]) };
									v208 = i9fbec71eb13966a3(cx, fp.wrapping_add(11776), v171[0], v171[1], v203[0], v203[1], v205[0], v205[1], v205[2], v205[3], v207[0], v207[1], v207[2], v207[3]);
									v209 = v208;
									v210 = bic_r(v171, v209);
									{ let v = bsl_r(v210, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v171, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									break 'b24;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
					'b30: {
						v120 = fla((fp as u64).wrapping_add(10496), 4);
						v121 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v122 = ceq_r(v121, splat(1u32 as u32));
						v125 = and_r(v122, ne64(a4, splat64(0u64 as u64)));
						v126 = and_r(v94, v125);
						v127 = any(&v126);
						if v127 {
							v216 = lda_u64(add64(a0, splat64(192u64 as u64)), v126);
							{ let c0: R<2> = splat((1i64 as i32) as u32); let c1: R<2> = splat(4294967295u32 as u32); let c2: R<2> = splat(0u32 as u32); i48eb38a36077d764(cx, fp.wrapping_add(11776), v126[0], v126[1], v216[0], v216[1], v216[2], v216[3], a1[0], a1[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], c0[0], c0[1], c1[0], c1[1], c2[0], c2[1]) };
							break 'b30;
						} else {
							break 'b30;
						}
					}
					v220 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v221 = bsl_r(v94, v220, v93);
					v59 = v221;
					break 'b5;
				} else {
					v59 = v93;
					break 'b5;
				}
			} else {
				v59 = v76;
				break 'b5;
			}
		} else {
			v57 = id34efc0974614a07(cx, fp.wrapping_add(0), v5[0], v5[1], v28, a1[0], a1[1], v32, a3[0], a3[1], v37, a5[0], a5[1]);
			v59 = v57;
			break 'b5;
		}
	}
	return v59;
}

/// `cache_hash`, called.
pub(super) unsafe extern "C" fn id8b520fa8fea28e1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1: u32, a2: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let mut v4: R<2>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = cat_w(a0, R([vdupq_n_u32(0); 2]));
	v34 = mul64(eor_r(v30, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
	v36 = eor_r(v34, splat64(v29.wrapping_mul(14029467366897019727u64) as u64));
	return (lo::<2, 4>(shr64(eor_r(v36, shr64(v36, (29u64 as u32) % 64)), (32u64 as u32) % 64)));
}

/// `wv_xknown`, called.
pub(super) unsafe extern "C" fn id8cffdb60aa4451b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v12: bool;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v63: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		v20 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a3))) as u32));
		v21 = add64(a0, splat64(176u64 as u64));
		v22 = lda_u64(v21, v1);
		v23 = cat_w(v20, R([vdupq_n_u32(0); 2]));
		v25 = lda_u32_o(add64(v22, v23), v1);
		v27 = ceq_r(v25, splat(1u32 as u32));
		v28 = and_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = iad6234c29ade4858(cx, fp.wrapping_add(10752), v28[0], v28[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a3);
			v32 = cne_r(v31, splat(4294967295u32 as u32));
			(v35, v36) = (v28, v32);
			break 'b3;
		} else {
			(v35, v36) = (v6, splat(if v12 { u32::MAX } else { 0 }));
			break 'b3;
		}
	}
	'b8: {
		v37 = bic_r(v1, v35);
		v38 = any(&v37);
		if v38 {
			v40 = ceq_r(v25, splat(2u32 as u32));
			v41 = v40;
			v42 = and_r(v37, v41);
			v43 = lda_u64(v21, v42);
			v47 = lda_u32_o(add64(v43, cat_w(add_r(v20, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v42);
			v48 = and_r(v47, splat(255u32 as u32));
			v50 = lda_u32(add64(a0, splat64(256u64 as u64)), v42);
			v53 = and_r(v40, ceq_r(v48, v50));
			v54 = and_r(v37, v53);
			v55 = bsl_r(v54, splat(if false { u32::MAX } else { 0 }), v36);
			v56 = orr_r(v35, v54);
			v57 = bic_r(v37, v56);
			v58 = any(&v57);
			if v58 {
				v63 = lda_u64(v21, v57);
				v65 = lda_u32_o(add64(v63, v23), v57);
				v66 = ceq_r(v65, splat(2u32 as u32));
				v68 = orr_r(v66, ceq_r(v65, splat(4u32 as u32)));
				v71 = bsl_r(v57, orr_r(v68, ceq_r(v65, splat(5u32 as u32))), v55);
				v61 = v71;
				break 'b8;
			} else {
				v61 = v55;
				break 'b8;
			}
		} else {
			v61 = v36;
			break 'b8;
		}
	}
	return v61;
}

/// `square_map_items_inner`, called.
pub(super) unsafe extern "C" fn id8e1206911a55804(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i871f2def329154fc(cx, fp.wrapping_add(20480), v7[0], v7[1]);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i8de33ad058794304(cx, fp.wrapping_add(27136), v57[0], v57[1], v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v140 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v108[0], v108[1], v136, v139);
								v142 = (((v140.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
								v143 = (v142 as u32);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v146 as u32)))[first(&v57) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v57[0], v57[1], v85, v148);
						if v58 {
							v151 = v78.wrapping_add(1u32);
							if v58 {
								if ((v151 < v45)) {
									v78 = v151;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v57[0], v57[1]);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_ranks_inner`, called.
pub(super) unsafe extern "C" fn id8ee28de888a4740(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v6: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: R<4>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v139: R<4>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v179: R<4>;
	let mut v248: u64;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v218: R<4>;
	let mut v220: R<4>;
	let mut v222: R<4>;
	let mut v225: R<2>;
	let mut v226: R<4>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v233: R<4>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(98304), v6[0], v6[1]);
	v56 = (fp as u64).wrapping_add(115200);
	core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(98304), v6[0], v6[1], a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(98304), v6[0], v6[1], v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v105 = fla((fp as u64).wrapping_add(19968), 216);
					v106 = fla((fp as u64).wrapping_add(26880), 216);
					i80063350d093c5fb(cx, fp.wrapping_add(98304), v102[0], v102[1], v53, v67, v70, true);
					v108 = fla((fp as u64).wrapping_add(118272), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(118272), &v102, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(118272), &v102, 216);
					v112 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v113 = fla((fp as u64).wrapping_add(33792), 64);
					v114 = v67.wrapping_add(4u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					v116 = ifb64803d849ff25c(cx, fp.wrapping_add(98304), v102[0], v102[1], v53, v115);
					v117 = fla((fp as u64).wrapping_add(35840), 64);
					i680594ae854a1e67(cx, fp.wrapping_add(98304), v102[0], v102[1], v116, v112[0], v112[1]);
					v119 = fla((fp as u64).wrapping_add(101376), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(101376), &v102, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(101376), &v102, 64);
					v123 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v125 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v126 = (((v114 as u64)) as *const u32).read_unaligned();
					v127 = ifb64803d849ff25c(cx, fp.wrapping_add(98304), v102[0], v102[1], v53, v126);
					v128 = fla((fp as u64).wrapping_add(38144), 104);
					v130 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v131 = ifb64803d849ff25c(cx, fp.wrapping_add(98304), v102[0], v102[1], v53, v130);
					v132 = fla((fp as u64).wrapping_add(98304), 64);
					cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v102, 64);
					v134 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
					v136 = lda_u32_o(add64(v134, splat64(4u64 as u64)), v102);
					v137 = fla((fp as u64).wrapping_add(41472), 104);
					{ let c0: R<4> = splat64(v131 as u64); i94ab59ce08ed8976(cx, fp.wrapping_add(98304), v102[0], v102[1], c0[0], c0[1], c0[2], c0[3], v105[0], v105[1], v105[2], v105[3], v136[0], v136[1]) };
					v139 = fla((fp as u64).wrapping_add(124416), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(124416), &v102, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(124416), &v102, 104);
					v143 = ld_u64(((fp as u64).wrapping_add(41472).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v145 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v147 = lda_u32_o(add64(v123, splat64(20u64 as u64)), v102);
					v149 = clt_r(v93, v147);
					v150 = and_r(v102, v149);
					v151 = any(&v150);
					if v151 {
						{ let c0: R<4> = splat64(v127 as u64); i43c7fcf2f9dbcf0e(cx, fp.wrapping_add(98304), v150[0], v150[1], v105[0], v105[1], v105[2], v105[3], v113[0], v113[1], v113[2], v113[3], v128[0], v128[1], v128[2], v128[3], c0[0], c0[1], c0[2], c0[3], v93[0], v93[1]) };
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v102, 64);
					v158 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
					v160 = lda_u32_o(add64(v158, splat64(0u64 as u64)), v102);
					v162 = clt_r(v93, v160);
					v163 = and_r(v102, v162);
					v164 = any(&v163);
					if v164 {
						cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v163, 64);
						v167 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
						v168 = fla((fp as u64).wrapping_add(98328), 64);
						v169 = ld_u32(((fp as u64).wrapping_add(98328)) as *const u8, iota(0), 64);
						v170 = fla((fp as u64).wrapping_add(98348), 64);
						v171 = ld_u32(((fp as u64).wrapping_add(98348)) as *const u8, iota(0), 64);
						v172 = fla((fp as u64).wrapping_add(100864), 4);
						{ let v: R<4> = v167; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v163, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v163, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v169; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v163, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v171; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v163, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v179 = fla((fp as u64).wrapping_add(44800), 4);
						v248 = (fp as u64).wrapping_add(44800);
						cpyw((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(100864), &v163, 16);
						cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v163, 64);
						v182 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
						v184 = lda_u32_o(add64(v182, splat64(0u64 as u64)), v163);
						v185 = ib73b312106102b2a(cx, fp.wrapping_add(98304), v163[0], v163[1], v248, v184[0], v184[1], v93[0], v93[1]);
						sta_u32_o(add64(v123, cat_w(add_r(v125, mul_r(splat(4u32 as u32), v185)), R([vdupq_n_u32(0); 2]))), v163, v93);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v193 = fla((fp as u64).wrapping_add(45312), 216);
				i335b8ffbb0f1ac2c(cx, fp.wrapping_add(98304), v102[0], v102[1], v105[0], v105[1], v105[2], v105[3]);
				v195 = fla((fp as u64).wrapping_add(114176), 216);
				cpyb((fp as u64).wrapping_add(45312), (fp as u64).wrapping_add(114176), &v102, 216);
				v197 = ld_u32(((fp as u64).wrapping_add(45312)) as *const u8, iota(0), 216);
				v198 = fla((fp as u64).wrapping_add(52224), 216);
				i335b8ffbb0f1ac2c(cx, fp.wrapping_add(98304), v102[0], v102[1], v105[0], v105[1], v105[2], v105[3]);
				cpyb((fp as u64).wrapping_add(52224), (fp as u64).wrapping_add(114176), &v102, 216);
				v202 = ld_u32(((fp as u64).wrapping_add(52224).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v203 = add_r(v197, v202);
				cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v102, 64);
				v205 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
				v207 = lda_u32_o(add64(v205, splat64(4u64 as u64)), v102);
				v210 = clt_r(v93, mul_r(v203, v207));
				v211 = and_r(v102, v210);
				v212 = any(&v211);
				if v212 {
					v214 = fla((fp as u64).wrapping_add(68352), 480);
					{ let c0: R<4> = splat64(v127 as u64); i66716f8ba72dd0a1(cx, fp.wrapping_add(98304), v211[0], v211[1], v105[0], v105[1], v105[2], v105[3], c0[0], c0[1], c0[2], c0[3]) };
					v216 = fla((fp as u64).wrapping_add(135680), 480);
					cpyb((fp as u64).wrapping_add(68352), (fp as u64).wrapping_add(135680), &v211, 480);
					v218 = fla((fp as u64).wrapping_add(59136), 288);
					{ let c0: R<4> = splat64(v127 as u64); ib15d0e72b80b15e4(cx, fp.wrapping_add(98304), v211[0], v211[1], v128[0], v128[1], v128[2], v128[3], v214[0], v214[1], v214[2], v214[3], c0[0], c0[1], c0[2], c0[3]) };
					v220 = fla((fp as u64).wrapping_add(126464), 288);
					cpyb((fp as u64).wrapping_add(59136), (fp as u64).wrapping_add(126464), &v211, 288);
					v222 = fla((fp as u64).wrapping_add(83712), 216);
					i335b8ffbb0f1ac2c(cx, fp.wrapping_add(98304), v211[0], v211[1], v105[0], v105[1], v105[2], v105[3]);
					cpyb((fp as u64).wrapping_add(83712), (fp as u64).wrapping_add(114176), &v211, 216);
					v225 = ld_u32(((fp as u64).wrapping_add(83712)) as *const u8, iota(0), 216);
					v226 = fla((fp as u64).wrapping_add(90624), 216);
					i335b8ffbb0f1ac2c(cx, fp.wrapping_add(98304), v211[0], v211[1], v105[0], v105[1], v105[2], v105[3]);
					cpyb((fp as u64).wrapping_add(90624), (fp as u64).wrapping_add(114176), &v211, 216);
					v230 = ld_u32(((fp as u64).wrapping_add(90624).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v231 = add_r(v225, v230);
					cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v211, 64);
					v233 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
					v235 = lda_u32_o(add64(v233, splat64(4u64 as u64)), v211);
					v237 = { let c0: R<2> = mul_r(v231, v235); i28060235f97f0beb(cx, fp.wrapping_add(98304), v211[0], v211[1], v218[0], v218[1], v218[2], v218[3], c0[0], c0[1], v93[0], v93[1]) };
					sta_u32_o(add64(v143, cat_w(add_r(v145, mul_r(splat(4u32 as u32), v237)), R([vdupq_n_u32(0); 2]))), v211, v93);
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

/// `clif_f16_size`, called.
pub(super) unsafe extern "C" fn id9498a8cf7c35c41(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v2 = k;
		v9 = i724962b965c161ff(cx, fp.wrapping_add(3584), v2[0], v2[1], a0, a1, a2, 0u32, a3[0], a3[1]);
		v12 = ne64(and_r(v9, splat64(1u64 as u64)), splat64(0u64 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lo::<2, 4>(shr64(v9, (1u64 as u32) % 64));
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

/// `wv_port`, called.
pub(super) unsafe extern "C" fn id9820ac68ecd37ce(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v17: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	'b3: {
		v1 = k;
		v15 = i800abc9b0fc0e96f(cx, fp.wrapping_add(2560), v1[0], v1[1], a0, a1, a2, a3[0], a3[1], a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v17 as u32), a3), splat(2u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v21), 1);
		v26 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v24.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
		v27 = v26;
		v28 = and_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = { let c0: R<4> = splat64(a0 as u64); i7eb7e211d8525423(cx, fp.wrapping_add(2560), v28[0], v28[1], c0[0], c0[1], c0[2], c0[3], a1, a2, a3[0], a3[1], a4) };
			v33 = bsl_r(v28, ceq_r(v31, splat(4294967295u32 as u32)), v26);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v26;
			break 'b3;
		}
	}
	v37 = v36;
	v38 = bic_r(v1, v37);
	return orr_r(v15, bsl_r(v38, splat(0u32 as u32), splat(2147483648u32 as u32)));
}

/// `ix_entry`, called.
pub(super) unsafe extern "C" fn id982fe8725f92703(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v14: R<4>;
	let mut v17: R<2>;
	let mut v21: R<2>;
	v2 = k;
	v10 = lda_u32_o(add64(a1, splat64(216u64 as u64)), v2);
	v11 = add_r(v10, splat(112u32 as u32));
	v14 = cat_w(and_r(v11, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v17 = lda_u32_o(add64(a0, cat_w(v11, R([vdupq_n_u32(0); 2]))), v2);
	v21 = lo::<2, 4>(add64(v14, mul64(sx64(v17), splat64((8i64 as i64) as u64))));
	return add_r(v21, mul_r(a2, splat(120u32 as u32)));
}

/// `state_live`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ida2056ce4f1f8ea2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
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
		v5 = ic26b6caa971427eb(cx, fp.wrapping_add(9728), v0[0], v0[1], a0, a1[0], a1[1], a2[0], a2[1]);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((fp as u64).wrapping_add(6400), 80);
			icca6e903cb52d6e0(cx, fp.wrapping_add(9728), v8[0], v8[1], a0, v5[0], v5[1]);
			v13 = fla((fp as u64).wrapping_add(18432), 80);
			cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v8, 80);
			v15 = { let c0: R<4> = splat64(a0 as u64); i71f29e83fef24076(cx, fp.wrapping_add(9728), v8[0], v8[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], v5[0], v5[1], v11[0], v11[1], v11[2], v11[3], a2[0], a2[1]) };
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

