//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `k0_doc`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i315c69b7a2fbece3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v29: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v58: R<4>;
	let mut v62: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	v1 = k;
	v15 = 8u32.wrapping_mul(a3);
	v21 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v23 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, ((v21 as u32)));
	v29 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v35 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, ((v35 as u32)));
	v43 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v55 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, ((v55 as u32)));
	v58 = fla((cx.fp as u64).wrapping_add(19712), 176);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(v23.wrapping_add(((v29 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(19712)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(19720), 176);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(v37.wrapping_add(((v43 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(19720)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v66 = fla((cx.fp as u64).wrapping_add(19728), 176);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(v57 as u64), |j| (((cx.fp as u64).wrapping_add(19728)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v68 = fla((cx.fp as u64).wrapping_add(19736), 176);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(19736)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v70 = fla((cx.fp as u64).wrapping_add(19744), 176);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(19744)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v72 = ld_u64(((cx.fp as u64).wrapping_add(19720)) as *const u8, iota(0), 176);
	ica28218e23b78502(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v1, v72, splat64(v49 as u64), add64(v58, splat64(40u64 as u64)));
	v75 = fla((cx.fp as u64).wrapping_add(25600), 176);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(19712), &v1, 176);
	v77 = fla((cx.fp as u64).wrapping_add(6400), 176);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(25600), &v1, 176);
	v79 = fla((cx.fp as u64).wrapping_add(12288), 176);
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(6400), &v1, 176);
	return ;
}

/// `atom_hash`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3166b2579293301a(cx: Cx, k: R<2>, a0: u64) -> u64 {
	let mut v2: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: bool;
	let mut v32: bool;
	let mut v35: bool;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v89: u64;
	let mut v92: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u64;
	let mut v58: bool;
	let mut v94: u64;
	let mut v62: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v67: bool;
	let mut v82: bool;
	let mut v85: bool;
	let mut v69: u32;
	let mut v70: u32;
	'b3: {
		v2 = k;
		v13 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = (cx.fp as u64).wrapping_add(1280);
		(((v14 as u64)) as *mut u32).write_unaligned(v13);
		v16 = (cx.fp as u64).wrapping_add(1536);
		v17 = i0dadbd2aa9540ac7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v14, v16);
		v18 = (v17 != 0u32);
		if v18 {
			v32 = (v17 != 4294967295u32);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v18;
			break 'b3;
		}
	}
	'b7: {
		if v35 {
			(v20, v21, v22, v23) = (v17, 0u32, 0u64, 2611923443488327891u64);
			'l6: loop {
				'b13: {
					if ((0u32 < v20)) {
						(v39, v40, v41, v42) = (0u32, v21, v22, v23);
						'l12: loop {
							'b19: {
								v43 = (((v16 as u64)) as *const u32).read_unaligned();
								v47 = (((v43.wrapping_shr(8u32.wrapping_mul(v39) as u32) & 255u32)) as u64);
								v48 = v40.checked_rem(8u32).unwrap_or(0);
								v52 = (v41 | v47.wrapping_shl(((8u32.wrapping_mul(v48) as u64)) as u32));
								if ((v48 == 7u32)) {
									v62 = ieb80a98044bb233c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v42, v52);
									(v65, v66) = (0u64, v62);
									break 'b19;
								} else {
									(v65, v66) = (v52, v42);
									break 'b19;
								}
							}
							v67 = any(&v2);
							if v67 {
								v69 = v39.wrapping_add(1u32);
								v70 = v40.wrapping_add(1u32);
								if v67 {
									if ((v69 < v20)) {
										(v39, v40, v41, v42) = (v69, v70, v65, v66);
										continue 'l12;
									} else {
										(v55, v56, v57) = (v70, v65, v66);
										break 'b13;
									}
								} else {
									(v55, v56, v57) = (v70, v65, v66);
									break 'b13;
								}
							} else {
								(v55, v56, v57) = (v40, v65, v66);
								break 'b13;
							}
						}
					} else {
						(v55, v56, v57) = (v21, v22, v23);
						break 'b13;
					}
				}
				v58 = any(&v2);
				if v58 {
					'b24: {
						v78 = i0dadbd2aa9540ac7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v14, v16);
						v79 = (v78 != 0u32);
						if v79 {
							v82 = (v78 != 4294967295u32);
							v85 = v82;
							break 'b24;
						} else {
							v85 = v79;
							break 'b24;
						}
					}
					if v85 {
						(v20, v21, v22, v23) = (v78, v55, v56, v57);
						continue 'l6;
					} else {
						(v26, v27, v28) = (v55, v57, v56);
						break 'b7;
					}
				} else {
					(v26, v27, v28) = (v55, v57, v56);
					break 'b7;
				}
			}
		} else {
			(v26, v27, v28) = (0u32, 2611923443488327891u64, 0u64);
			break 'b7;
		}
	}
	'b14: {
		if ((v26.checked_rem(8u32).unwrap_or(0) != 0u32)) {
			v89 = ieb80a98044bb233c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v27, v28);
			v92 = v89;
			break 'b14;
		} else {
			v92 = v27;
			break 'b14;
		}
	}
	v94 = ieb80a98044bb233c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v92, ((v26 as u64)));
	return v94;
}

/// `cand_key`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i31ae0ed97f571237(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b3: {
		v2 = k;
		v10 = 0u32;
		v16 = lda_u32(add64(a1, splat64(16u64 as u64)), v2);
		v18 = clt_r(a4, v16);
		v19 = and_r(v2, v18);
		v20 = bic_r(v2, v18);
		v21 = any(&v19);
		if v21 {
			v23 = if50f77728bc8e3f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v19, a0, a1, a4);
			v26 = v23;
			break 'b3;
		} else {
			v26 = splat(v10 as u32);
			break 'b3;
		}
	}
	'b8: {
		v27 = bsl_r(v20, splat(4294967295u32 as u32), v26);
		v29 = ceq_r(v27, splat(4294967295u32 as u32));
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b9: {
				v33 = ie2aeaad6d50452c7(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v30, a0, a2, a3, true, v27, a5);
				v34 = v33;
				v35 = and_r(v30, v34);
				v36 = bic_r(v30, v35);
				v37 = any(&v36);
				if v37 {
					v42 = ie2aeaad6d50452c7(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v36, a0, a2, a3, false, v27, a5);
					v43 = v42;
					v44 = bic_r(v36, v43);
					v46 = bsl_r(v36, bsl_r(v44, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
					v49 = v46;
					break 'b9;
				} else {
					v49 = splat((1i64 as i32) as u32);
					break 'b9;
				}
			}
			v50 = bsl_r(v30, v49, splat((0i64 as i32) as u32));
			v40 = v50;
			break 'b8;
		} else {
			v40 = splat((0i64 as i32) as u32);
			break 'b8;
		}
	}
	return v40;
}

/// `sk_varint`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i31ebbe48499753fe(cx: Cx, k: R<2>, a0: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v19: u64;
	let mut v21: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v48: u32;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v58: R<4>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v10 = 0u64;
		v12 = (l64(a0)[first(&v2) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27) = (v2, 0u32, splat64(0u64 as u64), splat64(v10 as u64), v4);
			'l3: loop {
				'b9: {
					v28 = i36377c30d0dd04de(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v23, a0);
					v29 = v28;
					v31 = cat_w(and_r(v29, splat(127u32 as u32)), R([vdupq_n_u32(0); 2]));
					v32 = (v24 as u64);
					v35 = bsl_w(v23, orr_r(v25, shl64(v31, (v32 as u32) % 64)), v25);
					v38 = ceq_r(and_r(v29, splat(128u32 as u32)), splat(0u32 as u32));
					v39 = and_r(v23, v38);
					v40 = bsl_w(v39, v35, v26);
					v41 = orr_r(v27, v39);
					v42 = bic_r(v23, v41);
					v43 = any(&v42);
					if v43 {
						v48 = v24.wrapping_add(7u32);
						if v43 {
							if ((v48 < 64u32)) {
								(v23, v24, v25, v26, v27) = (v42, v48, v35, v40, v41);
								continue 'l3;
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
				v45 = bic_r(v2, v41);
				v46 = any(&v45);
				if v46 {
					sta_u8(add64(a0, splat64(16u64 as u64)), v45, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
					v58 = bsl_w(v45, splat64(0u64 as u64), v40);
					v21 = v58;
					break 'b4;
				} else {
					v21 = v40;
					break 'b4;
				}
			}
		} else {
			v19 = i507e75a6fbda591e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12);
			v21 = splat64(v19 as u64);
			break 'b4;
		}
	}
	return v21;
}

/// `claim`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3211ef578d1eca71(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19) = (v15, v7, v10);
	'l1: loop {
		'b4: {
			v21 = v17.wrapping_add(a3).wrapping_sub(1u32);
			v24 = (v21 & ((!a3.wrapping_sub(1u32))));
			v25 = (v24 as u64);
			v28 = i0749433bd1feba87(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, v25.wrapping_add(((a2 as u64))));
			if ((!v28)) {
				v31 = orr_r(v18, v1);
				(v38, v39, v40) = (v31, v17, 4294967295u32);
				break 'b4;
			} else {
				v34 = { let a = [(v14 as u64); 8]; let xs = words2(splat(v17 as u32)); let ys = words2(splat(v24.wrapping_add(a2) as u32)); let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v35 = (words2(v34)[first(&v1) & 7] as u32);
				if ((v35 == v17)) {
					v44 = orr_r(v18, v1);
					(v38, v39, v40) = (v44, v17, v24);
					break 'b4;
				} else {
					(v38, v39, v40) = (v18, v35, v19);
					break 'b4;
				}
			}
		}
		v41 = bic_r(v1, v38);
		v42 = any(&v41);
		if v42 {
			(v17, v18, v19) = (v39, v38, v40);
			continue 'l1;
		} else {
			return v40;
		}
	}
}

/// `own_print`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i325a571b7fc964ca(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<4>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v17: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v35: R<4>;
	let mut v38: u32;
	v1 = k;
	(v12, v13, v14) = (v1, 0u32, splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(splat(v13 as u32), a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = lda_u32(add64(a2, splat64((((v13 as u64)).wrapping_mul(4u64)) as u64)), v23);
					v31 = if8c6073b407378ee(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v23, a0, a1, v30);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v38 = v13.wrapping_add(1u32);
						(v12, v13, v14) = (v23, v38, v35);
						continue 'l1;
					} else {
						v17 = v35;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		return (lo::<2, 4>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `clif_tape_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i326e364648d5a2b0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = iab24ed8afb7e6f60(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ica6d099c1d8e479a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `delta_net_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i32a662a02a019b55(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> i32 {
	let mut v4: R<2>;
	let mut v10: R<2>;
	let mut v16: i32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: bool;
	let mut v22: u64;
	let mut v23: u32;
	let mut v29: u64;
	let mut v24: i64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v52: i32;
	let mut v42: u32;
	let mut v56: u32;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: i32;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v80: bool;
	let mut v103: u32;
	let mut v67: u32;
	let mut v75: bool;
	let mut v69: i64;
	let mut v70: i64;
	let mut v71: bool;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v84: u32;
	let mut v97: i32;
	let mut v98: i32;
	let mut v99: R<2>;
	let mut v87: bool;
	let mut v90: bool;
	let mut v93: bool;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v16 = 0i32;
		v18 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (0u32 < v18);
		if v20 {
			(v22, v23) = (2611923443488327891u64, 0u32);
			'l3: loop {
				v24 = ia6833300a5b5f508(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, a1, a2, v23);
				v26 = ieb80a98044bb233c(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v22, ((v24 as u64)));
				v27 = any(&v4);
				if v27 {
					v42 = v23.wrapping_add(1u32);
					if v27 {
						if ((v42 < v18)) {
							(v22, v23) = (v26, v42);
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
			v29 = 2611923443488327891u64;
			break 'b4;
		}
	}
	v30 = ieb80a98044bb233c(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v29, 24301u64);
	v32 = (((v19.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v34 = v19.wrapping_add(((v32 as u64)));
	v36 = (((v19.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v38 = (((v30 as u32)) & v36);
	(v50, v51, v52) = (v38, v10, v16);
	'l7: loop {
		'b14: {
			v56 = (if true { AtomicU32::from_ptr((v34.wrapping_add((((v50 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
			if ((v56 == 0u32)) {
				v59 = orr_r(v51, v4);
				(v62, v63) = (v59, (0i64 as i32));
				break 'b14;
			} else {
				'b19: {
					if v20 {
						v80 = true;
						break 'b19;
					} else {
						v80 = v20;
						break 'b19;
					}
				}
				'b25: {
					if v80 {
						v67 = 0u32;
						'l24: loop {
							v69 = i18577e7749d1742a(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, v19, v56.wrapping_sub(1u32), v67);
							v70 = ia6833300a5b5f508(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, a1, a2, v67);
							v71 = (v69 == v70);
							v72 = bic_r(v4, v51);
							v73 = any(&v72);
							if v73 {
								v84 = v67.wrapping_add(1u32);
								if v73 {
									'b34: {
										v87 = (v84 < v18);
										if v87 {
											v90 = if any(&v72) { v71 } else { v87 };
											v93 = v90;
											break 'b34;
										} else {
											v93 = v87;
											break 'b34;
										}
									}
									if v93 {
										v67 = v84;
										continue 'l24;
									} else {
										v75 = v71;
										break 'b25;
									}
								} else {
									v75 = v71;
									break 'b25;
								}
							} else {
								v75 = v71;
								break 'b25;
							}
						}
					} else {
						v75 = true;
						break 'b25;
					}
				}
				v76 = bic_r(v4, v51);
				if v75 {
					v97 = i72b7c08b52a1e8cb(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v76, v19, v50);
					v98 = if any(&v76) { v97 } else { v52 };
					v99 = orr_r(v51, v76);
					(v62, v63) = (v99, v98);
					break 'b14;
				} else {
					(v62, v63) = (v51, v52);
					break 'b14;
				}
			}
		}
		v64 = bic_r(v4, v62);
		v65 = any(&v64);
		if v65 {
			v103 = (v50.wrapping_add(1u32) & v36);
			if v65 {
				(v50, v51, v52) = (v103, v62, v63);
				continue 'l7;
			} else {
				return v63;
			}
		} else {
			return v63;
		}
	}
}

/// `wave_filter_scan`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i32e1dd632f6a086c(cx: Cx) {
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
	ic8505738756499af(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `rl_head`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i33262d9acbdc35a2(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: i32) -> u32 {
	let mut v0: R<2>;
	let mut v21: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v47: u32;
	let mut v55: u32;
	'b6: {
		'b3: {
			v0 = k;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v37 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v47 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v47;
							break 'b6;
						} else {
							v55 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v21 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v21;
		break 'b6;
	}
	return v29;
}

/// `po_group_walk`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i333048da64006c75(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<4>, a4: R<4>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v27: R<4>;
	let mut v30: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v32: u32;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v60: R<2>;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<4>;
	let mut v244: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v246: R<4>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v221: u32;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v118: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v196: R<4>;
	let mut v198: R<4>;
	let mut v200: R<4>;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v166: u32;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v17 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v18 = ic73dd1e7b03c9731(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v19 = id599f3b4a9ce12ca(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v20 = v19;
		v21 = and_r(v4, v20);
		v22 = bic_r(v4, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v27 = orr_r(a3, splat64(1u64.wrapping_shl(((a2 as u64)) as u32) as u64));
				if v23 {
					if ((0u32 < v17)) {
						(v32, v33, v34, v35) = (0u32, a4, splat64(0u64 as u64), splat(0u32 as u32));
						'l9: loop {
							'b16: {
								v36 = fla((cx.fp as u64).wrapping_add(11264), 4);
								{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { store_masked_u32((((cx.fp as u64).wrapping_add(11264)) as *mut u32).add(4 * r), v.0[r], v22.0[r]); } }
								v38 = fla((cx.fp as u64).wrapping_add(11520), 4);
								{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { store_masked_u32((((cx.fp as u64).wrapping_add(11520)) as *mut u32).add(4 * r), v.0[r], v22.0[r]); } }
								v40 = fla((cx.fp as u64).wrapping_add(11776), 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { store_masked_u32((((cx.fp as u64).wrapping_add(11776)) as *mut u32).add(4 * r), v.0[r], v22.0[r]); } }
								v42 = (v32 == a2);
								if v42 {
									v60 = splat(if v42 { u32::MAX } else { 0 });
									break 'b16;
								} else {
									v54 = (v32 as u64);
									v58 = bsl_r(v22, ne64(and_r(shr64(a3, (v54 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)), splat(if v42 { u32::MAX } else { 0 }));
									v60 = v58;
									break 'b16;
								}
							}
							'b20: {
								v61 = v60;
								v62 = bic_r(v22, v61);
								v63 = any(&v62);
								if v63 {
									v65 = i2e24c287beb4efd9(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v62, a0, a1, v32);
									v67 = bsl_r(v62, ceq_r(v65, R([vdupq_n_u32(0); 2])), v60);
									v70 = v67;
									break 'b20;
								} else {
									v70 = v60;
									break 'b20;
								}
							}
							'b23: {
								v71 = v70;
								v72 = bic_r(v22, v71);
								v73 = any(&v72);
								if v73 {
									v75 = id599f3b4a9ce12ca(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v72, a0, a1, v32);
									v76 = bsl_r(v72, v75, v70);
									v79 = v76;
									break 'b23;
								} else {
									v79 = v70;
									break 'b23;
								}
							}
							'b26: {
								v80 = v79;
								v81 = bic_r(v22, v80);
								v82 = any(&v81);
								if v82 {
									v84 = ib4e2ca55bd47c1a5(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v81, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v36, v38);
									v86 = bsl_r(v81, ceq_r(v84, splat(4294967295u32 as u32)), v79);
									v89 = v86;
									break 'b26;
								} else {
									v89 = v79;
									break 'b26;
								}
							}
							'b31: {
								v90 = v89;
								v91 = and_r(v22, v90);
								v92 = bic_r(v22, v91);
								v93 = bic_r(v92, v21);
								v94 = any(&v93);
								if v94 {
									v96 = ia5f9f98e97d4b8b9(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v93, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v27, v40);
									v97 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11776)) as *const u32).add(4 * r))));
									v99 = ceq_r(v97, splat(0u32 as u32));
									v100 = and_r(v93, v99);
									v101 = orr_r(v91, v100);
									v102 = bic_r(v93, v101);
									v103 = bic_r(v102, v21);
									v104 = any(&v103);
									if v104 {
										(v113, v114, v115) = (v103, 0u32, splat(0u32 as u32));
										'l32: loop {
											'b41: {
												v116 = any(&v113);
												if v116 {
													v128 = clt_r(splat(v114 as u32), v18);
													v129 = and_r(v113, v128);
													v130 = any(&v129);
													if v130 {
														'b48: {
															v133 = fla((cx.fp as u64).wrapping_add(12544), 8);
															{ let i = words2(iota(0)); stj_u64(v129, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v135 = i751d0e15983e02e6(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v129, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v114, v133);
															v136 = ceq_r(v135, splat(1u32 as u32));
															v137 = v136;
															v138 = and_r(v129, v137);
															v139 = any(&v138);
															if v139 {
																v142 = ld64n((cx.fp as u64).wrapping_add(12544) as u64);
																v143 = i822866c071dd7e77(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v138, a0, a1, v142, a3);
																v145 = bsl_r(v138, ceq_r(v143, R([vdupq_n_u32(0); 2])), v136);
																v148 = v145;
																break 'b48;
															} else {
																v148 = v136;
																break 'b48;
															}
														}
														'b55: {
															v149 = v148;
															v150 = and_r(v129, v149);
															v151 = any(&v150);
															if v151 {
																v153 = ld64n((cx.fp as u64).wrapping_add(12544) as u64);
																v154 = i97a67299bccc783e(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v150, a0, a1, v32, v153);
																v156 = bsl_r(v150, ceq_r(v154, R([vdupq_n_u32(0); 2])), v148);
																v159 = v156;
																break 'b55;
															} else {
																v159 = v148;
																break 'b55;
															}
														}
														v160 = v159;
														v161 = and_r(v129, v160);
														v162 = bsl_r(v161, splat(1u32 as u32), v115);
														v163 = bic_r(v129, v21);
														v164 = any(&v163);
														if v164 {
															v166 = v114.wrapping_add(1u32);
															(v113, v114, v115) = (v163, v166, v162);
															continue 'l32;
														} else {
															v118 = v162;
															break 'b41;
														}
													} else {
														v118 = v115;
														break 'b41;
													}
												} else {
													v118 = v115;
													break 'b41;
												}
											}
											v120 = cne_r(v118, splat(0u32 as u32));
											v121 = and_r(v103, v120);
											v122 = orr_r(v101, v121);
											v123 = bic_r(v103, v122);
											v124 = bic_r(v123, v21);
											v125 = any(&v124);
											if v125 {
												v169 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(4 * r))));
												v171 = cne_r(v169, splat(4294967295u32 as u32));
												v172 = and_r(v124, v171);
												v173 = bic_r(v124, v171);
												v174 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(4 * r))));
												v175 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
												v176 = bsl_r(v173, v175, v174);
												v178 = ceq_r(v176, splat(4294967295u32 as u32));
												v179 = and_r(v124, v178);
												v180 = orr_r(v122, v179);
												v181 = bic_r(v124, v180);
												v182 = bic_r(v181, v21);
												v183 = any(&v182);
												if v183 {
													v186 = ia5f9f98e97d4b8b9(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v182, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), a3, v40);
													v188 = ceq_r(v186, splat(0u32 as u32));
													v189 = and_r(v182, v188);
													v190 = orr_r(v180, v189);
													v191 = bic_r(v182, v190);
													v192 = bic_r(v191, v21);
													v193 = any(&v192);
													if v193 {
														v196 = fla((cx.fp as u64).wrapping_add(12800), 4);
														{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { store_masked_u32((((cx.fp as u64).wrapping_add(12800)) as *mut u32).add(4 * r), v.0[r], v192.0[r]); } }
														v198 = fla((cx.fp as u64).wrapping_add(13056), 4);
														{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { store_masked_u32((((cx.fp as u64).wrapping_add(13056)) as *mut u32).add(4 * r), v.0[r], v192.0[r]); } }
														v200 = fla((cx.fp as u64).wrapping_add(13312), 8);
														{ let i = words2(iota(0)); stj_u64(v192, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v202 = ic73dd1e7b03c9731(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v192, a0, a1, v32);
														v203 = ic5a8be4c9533760c(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v192, v202, v186, v196);
														v204 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(4 * r))));
														v205 = i039eaa0b30d197f9(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v192, splat64(a0 as u64), v176, v203, v204, v200);
														v206 = i05d6df0e4b7ab0f7(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v192, a0, v176, 0u64, 0u32);
														v207 = iec4e2f51e9892f6e(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v192, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v176, v186, v206, v198);
														v209 = lt64(v207, v33);
														v210 = and_r(v192, v209);
														v211 = bsl_w(v210, v207, v33);
														v212 = add64(v34, v205);
														v214 = lt64(v212, v34);
														v215 = bic_r(v192, v214);
														v217 = bsl_w(v192, bsl_w(v215, v212, splat64(18446744073709551615u64 as u64)), v34);
														v218 = bsl_r(v192, splat(1u32 as u32), v35);
														(v107, v108, v109) = (v211, v217, v218);
														break 'b31;
													} else {
														(v107, v108, v109) = (v33, v34, v35);
														break 'b31;
													}
												} else {
													(v107, v108, v109) = (v33, v34, v35);
													break 'b31;
												}
											} else {
												(v107, v108, v109) = (v33, v34, v35);
												break 'b31;
											}
										}
									} else {
										(v107, v108, v109) = (v33, v34, v35);
										break 'b31;
									}
								} else {
									(v107, v108, v109) = (v33, v34, v35);
									break 'b31;
								}
							}
							if v23 {
								v221 = v32.wrapping_add(1u32);
								if v23 {
									if ((v221 < v17)) {
										(v32, v33, v34, v35) = (v221, v107, v108, v109);
										continue 'l9;
									} else {
										(v44, v45, v46) = (v109, v107, v108);
										break 'b8;
									}
								} else {
									(v44, v45, v46) = (v109, v107, v108);
									break 'b8;
								}
							} else {
								(v44, v45, v46) = (v109, v107, v108);
								break 'b8;
							}
						}
					} else {
						(v44, v45, v46) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
						break 'b8;
					}
				} else {
					(v44, v45, v46) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
					break 'b8;
				}
			}
			if v23 {
				'b17: {
					v230 = cne_r(v44, splat(0u32 as u32));
					v231 = and_r(v22, v230);
					v232 = bic_r(v22, v230);
					v233 = any(&v231);
					if v233 {
						v236 = i9316de3216623673(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v231, v46, 65536u64);
						v237 = add64(v45, v236);
						v239 = lt64(v237, v45);
						v240 = bic_r(v231, v239);
						v241 = bsl_w(v240, v237, splat64(18446744073709551615u64 as u64));
						v244 = v241;
						break 'b17;
					} else {
						v244 = splat64(v12 as u64);
						break 'b17;
					}
				}
				v246 = bsl_w(v22, bsl_w(v232, splat64(18446744073709551615u64 as u64), v244), splat64(18446744073709551615u64 as u64));
				v30 = v246;
				break 'b5;
			} else {
				v30 = splat64(18446744073709551615u64 as u64);
				break 'b5;
			}
		} else {
			v30 = splat64(18446744073709551615u64 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `order_open_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i335033945daebcf2(cx: Cx) {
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
	if1ff9041c3f05a6e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_ranges_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i336afd1c5cf58e97(cx: Cx) {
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
	i0c4a895d8591b237(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `src_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i336bbff64355aa4c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: bool) {
	let mut v6: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: u32;
	let mut v26: u64;
	let mut v30: R<4>;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v40: u32;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v60: u64;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v65: u32;
	let mut v67: R<4>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v71: R<4>;
	let mut v72: u64;
	let mut v73: u32;
	let mut v75: R<4>;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v86: u32;
	let mut v90: R<4>;
	let mut v92: u32;
	let mut v93: u32;
	let mut v96: R<2>;
	let mut v97: u32;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: bool;
	let mut v118: R<4>;
	let mut v123: u32;
	let mut v126: u32;
	v6 = k;
	v21 = fla((cx.fp as u64).wrapping_add(6400), 216);
	cpy(at((cx.fp as u64).wrapping_add(6400), iota(0), 216), [(a0 as u64); 8], &v6, 176);
	v23 = fla((cx.fp as u64).wrapping_add(6584), 216);
	v25 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v26 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v25);
	{ let i = words2(iota(0)); stj_u64(v6, splat64(v26.wrapping_add(432u64) as u64), |j| (((cx.fp as u64).wrapping_add(6584)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	if a3 {
		v30 = fla((cx.fp as u64).wrapping_add(6576), 216);
		v32 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v33 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v32);
		{ let i = words2(iota(0)); stj_u64(v6, splat64(v33 as u64), |j| (((cx.fp as u64).wrapping_add(6576)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v35 = fla((cx.fp as u64).wrapping_add(6592), 216);
		v36 = ld_u64(((cx.fp as u64).wrapping_add(6576)) as *const u8, iota(0), 216);
		{ let i = words2(iota(0)); stj_u64(v6, add64(v36, splat64(344u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6592)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v39 = fla((cx.fp as u64).wrapping_add(6608), 216);
		v40 = (((a2 as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v6, splat(v40 as u32), |j| (((cx.fp as u64).wrapping_add(6608)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v42 = fla((cx.fp as u64).wrapping_add(6612), 216);
		v43 = ld_u64(((cx.fp as u64).wrapping_add(6576)) as *const u8, iota(0), 216);
		v45 = lda_u32(add64(v43, splat64(336u64 as u64)), v6);
		v47 = lda_u32(add64(v43, splat64(332u64 as u64)), v6);
		v49 = clt_r(v45, v47);
		v50 = bic_r(v6, v49);
		{ let i = words2(iota(0)); stj_u32(v6, bsl_r(v50, v47, v45), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v53 = fla((cx.fp as u64).wrapping_add(6600), 216);
		{ let i = words2(iota(0)); stj_u32(v6, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6600)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v55 = fla((cx.fp as u64).wrapping_add(6604), 216);
		{ let i = words2(iota(0)); stj_u32(v6, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6604)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v57 = fla((cx.fp as u64).wrapping_add(19968), 216);
		cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(6400), &v6, 216);
		return ;
	} else {
		'b5: {
			v60 = (cx.fp as u64).wrapping_add(13312);
			core::ptr::copy((a2 as u64) as *const u8, (v60 as u64) as *mut u8, 20);
			v62 = fla((cx.fp as u64).wrapping_add(6576), 216);
			{ let i = words2(iota(0)); stj_u64(v6, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6576)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v64 = fla((cx.fp as u64).wrapping_add(6600), 216);
			v65 = (((v60 as u64)) as *const u32).read_unaligned();
			{ let i = words2(iota(0)); stj_u32(v6, splat(v65 as u32), |j| (((cx.fp as u64).wrapping_add(6600)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v67 = fla((cx.fp as u64).wrapping_add(6604), 216);
			v68 = (cx.fp as u64).wrapping_add(13316);
			v69 = (((v68 as u64)) as *const u32).read_unaligned();
			{ let i = words2(iota(0)); stj_u32(v6, splat(v69 as u32), |j| (((cx.fp as u64).wrapping_add(6604)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v71 = fla((cx.fp as u64).wrapping_add(6608), 216);
			v72 = (cx.fp as u64).wrapping_add(13320);
			v73 = (((v72 as u64)) as *const u32).read_unaligned();
			{ let i = words2(iota(0)); stj_u32(v6, splat(v73 as u32), |j| (((cx.fp as u64).wrapping_add(6608)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v75 = fla((cx.fp as u64).wrapping_add(6592), 216);
			v76 = (((v60 as u64)) as *const u32).read_unaligned();
			v77 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v76);
			v78 = (((v60 as u64)) as *const u32).read_unaligned();
			v79 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v78);
			v81 = (((v79.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v81 == 810440018u32)) {
				v86 = 344u32;
				break 'b5;
			} else {
				v86 = 432u32;
				break 'b5;
			}
		}
		'b9: {
			{ let i = words2(iota(0)); stj_u64(v6, splat64(v77.wrapping_add(((v86 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(6592)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v90 = fla((cx.fp as u64).wrapping_add(6612), 216);
			{ let i = words2(iota(0)); stj_u32(v6, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v92 = (((v60 as u64)) as *const u32).read_unaligned();
			v93 = (((v68 as u64)) as *const u32).read_unaligned();
			if ((0u32 < v93)) {
				(v96, v97) = (splat(v92 as u32), 0u32);
				'l8: loop {
					v98 = fla((cx.fp as u64).wrapping_add(14592), 80);
					v99 = fla((cx.fp as u64).wrapping_add(17152), 80);
					i3c7835495efc858e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v96);
					v101 = fla((cx.fp as u64).wrapping_add(35840), 80);
					cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(35840), &v6, 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(17152), &v6, 80);
					v105 = ld_u32(((cx.fp as u64).wrapping_add(17152).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v107 = ld_u32(((cx.fp as u64).wrapping_add(17152).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v109 = ld_u32(((cx.fp as u64).wrapping_add(17152).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v110 = sub_r(v107, v105);
					v111 = i770a6ace4bd0c6da(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, v98);
					v112 = add_r(v110, v111);
					v113 = ld_u32(((cx.fp as u64).wrapping_add(6612)) as *const u8, iota(0), 216);
					{ let i = words2(iota(0)); stj_u32(v6, add_r(v113, v112), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
					v116 = any(&v6);
					if v116 {
						v123 = v97.wrapping_add(1u32);
						if v116 {
							v126 = (((v68 as u64)) as *const u32).read_unaligned();
							if ((v123 < v126)) {
								(v96, v97) = (v109, v123);
								continue 'l8;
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
			} else {
				break 'b9;
			}
		}
		v118 = fla((cx.fp as u64).wrapping_add(19968), 216);
		cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(6400), &v6, 216);
		return ;
	}
}

/// `square_map_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i33b2c60fbc06000f(cx: Cx) {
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
	i0d9eda3ef51d170a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i33befd944f54f286(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = i02ec0351db8d9b42(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v16, a0, a1, a2, 0u32, v19);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 2])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<2, 4>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 2]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `wv_px_chain`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i33c918189377e581(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v12: u32;
	let mut v17: u32;
	let mut v28: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v26: u32;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		if ((a1 < v8)) {
			v12 = (((a0.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
			v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = v17;
			break 'b3;
		} else {
			v19 = a1.wrapping_sub(v8);
			v21 = (((a0.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
			v26 = (((a0.wrapping_add(((v21.wrapping_add(4u32.wrapping_mul(v19)) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `wv_val`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i33cd1ab62f1e184f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: i64, a3: u64, a4: u32, a5: u32) -> i64 {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: i64;
	let mut v37: i64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v35: i64;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(((a5 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 2u32)) {
			v20 = (((a0.wrapping_add(((a5.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = iead3e2f045d7ecf6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4, v20);
			v37 = v21;
			break 'b3;
		} else {
			v26 = (((a0.wrapping_add(((a5.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = (v26 as u64);
			v31 = (((a0.wrapping_add(((a5.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = (((v27 | (((v31 as u64)).wrapping_shl(32u64 as u32)))) as i64);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `k0_pass_clear`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i33da19fc6b653d72(cx: Cx) {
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
	iad9349fff7aa0a78(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `stats_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3403b40dce75693d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v4: R<2>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<4>;
	let mut v41: R<4>;
	let mut v46: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v66: u32;
	let mut v67: R<4>;
	let mut v69: u64;
	let mut v70: R<4>;
	let mut v76: R<2>;
	let mut v86: R<2>;
	let mut v79: R<2>;
	let mut v84: R<2>;
	let mut v91: bool;
	let mut v93: u32;
	let mut v73: R<4>;
	'b3: {
		v4 = k;
		v19 = lda_u64(add64(a0, splat64(184u64 as u64)), v4);
		v21 = lda_u32(add64(v19, splat64(0u64 as u64)), v4);
		v22 = fla((cx.fp as u64).wrapping_add(7168), 288);
		v23 = add64(v22, splat64(40u64 as u64));
		v24 = fla((cx.fp as u64).wrapping_add(16640), 248);
		v25 = (l64(a0)[first(&v4) & 7] as u64);
		v27 = eq64(a0, splat64(v25 as u64));
		v28 = bic_r(v4, v27);
		v29 = (l64(a1)[first(&v4) & 7] as u64);
		v31 = eq64(a1, splat64(v29 as u64));
		v32 = bic_r(v4, v31);
		v33 = orr_r(v28, v32);
		v34 = any(&v33);
		if v34 {
			i87ff5b6d49ba2e58(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, a0, a1);
			v37 = fla((cx.fp as u64).wrapping_add(51712), 248);
			cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(51712), &v4, 248);
			break 'b3;
		} else {
			id2bd60fc39969b3b(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, v25, v29);
			v41 = fla((cx.fp as u64).wrapping_add(51712), 248);
			cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(51712), &v4, 248);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64).wrapping_add(7168).wrapping_add(40u64), iota(0), 288), at((cx.fp as u64).wrapping_add(16640), iota(0), 248), &v4, 248);
	v46 = lda_u64(add64(a1, splat64(336u64 as u64)), v4);
	{ let i = words2(iota(0)); stj_u32(v4, (lo::<2, 4>(v46)), |j| (((cx.fp as u64).wrapping_add(7168)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v49 = fla((cx.fp as u64).wrapping_add(7172), 288);
	v51 = lda_u64(add64(a1, splat64(344u64 as u64)), v4);
	{ let i = words2(iota(0)); stj_u32(v4, (lo::<2, 4>(v51)), |j| (((cx.fp as u64).wrapping_add(7172)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v54 = fla((cx.fp as u64).wrapping_add(7176), 288);
	v56 = lda_u64(add64(a1, splat64(352u64 as u64)), v4);
	{ let i = words2(iota(0)); stj_u32(v4, (lo::<2, 4>(v56)), |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v59 = fla((cx.fp as u64).wrapping_add(7180), 288);
	{ let i = words2(iota(0)); stj_u32(v4, v21, |j| (((cx.fp as u64).wrapping_add(7180)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(7184), 288);
	{ let i = words2(iota(0)); stj_u32(v4, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v63 = fla((cx.fp as u64).wrapping_add(7188), 288);
	{ let i = words2(iota(0)); stj_u32(v4, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(7188)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v66 = 0u32;
	'l4: loop {
		'b7: {
			v67 = add64(v22, splat64(24u64 as u64));
			v69 = ((v66 as u64)).wrapping_mul(4u64);
			v70 = add64(v67, splat64(v69 as u64));
			if ((v66 == 0u32)) {
				v76 = ibaa6e23c8241f615(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, v23);
				v86 = v76;
				break 'b7;
			} else {
				v79 = ld_u32(((cx.fp as u64).wrapping_add(7168).wrapping_add((v69 as u64))) as *const u8, iota(0), 288);
				v84 = lda_u32(add64(a1, cat_w(add_r(add_r(v79, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
				v86 = v84;
				break 'b7;
			}
		}
		'b12: {
			{ let i = words2(iota(0)); stj_u32(v4, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v86, splat(1024u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-10)))), |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add(24u64).wrapping_add((v69 as u64))).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
			v91 = any(&v4);
			if v91 {
				v93 = v66.wrapping_add(1u32);
				if v91 {
					if ((v93 < 3u32)) {
						v66 = v93;
						continue 'l4;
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
		v73 = fla((cx.fp as u64).wrapping_add(25088), 288);
		cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(7168), &v4, 288);
		return ;
	}
}

/// `k0_pass_clear_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3440646ace45a134(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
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
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = iffbaf2d70bffb8ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = id3fbea064a8e9d03(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i426fca0a437b39bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `replace_rows_clear_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i34736db3714d27d8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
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
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = iffbaf2d70bffb8ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i1393b20de14bc9e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i426fca0a437b39bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i34d7e7cb59537d8b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>, a5: u32, a6: u32, a7: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	'b4: {
		v0 = k;
		v14 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = i8eeb048c7fa63875(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(splat(4u32.wrapping_add(a5.wrapping_mul(v19)) as u32), a4), 1u32);
		v24 = lo::<2, 4>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v14 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words2(v39)[first(&v34) & 7] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (words2(a7)[first(&v43) & 7] as u32);
					v45 = i699999dbcc3d0f63(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v43, a0, a1, a2, a6, v44);
					v46 = bsl_r(v43, splat(v45 as u32), v36);
					v47 = bic_r(v34, v43);
					(v34, v35, v36) = (v47, v43, v46);
					continue 'l3;
				} else {
					v49 = bsl_r(v27, v36, v24);
					v32 = v49;
					break 'b4;
				}
			}
		} else {
			v32 = v24;
			break 'b4;
		}
	}
	return v32;
}

/// `clif_tape_number`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i34f1d6dc3993e327(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i59bc3f51e043b191(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i350191ce5bbb34f5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = splat(v18 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `clif_f16_number`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i350191ce5bbb34f5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v22: u32;
	let mut v38: u32;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v33: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v14 = icdd146adebbb270c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, a3.wrapping_shr(10u32 as u32));
		v16 = if7680f46ea03a742(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, ((a3 & 1023u32)), 1u32);
		v17 = (v16 as u32);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 < v22)) {
			v38 = v17;
			break 'b3;
		} else {
			v26 = i9c0fd4fde6793444(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, a3);
			v27 = (v26 as u32);
			v28 = v17.wrapping_sub(v22);
			v33 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v36 = v22.wrapping_add(v28.wrapping_mul(v33)).wrapping_add(v27);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `plan_lines_list_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i35076c07a26423dc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
				v61 = iffbaf2d70bffb8ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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

/// `k0_pass_scan_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i354f6f47cf182d65(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v14: R<2>;
	let mut v48: R<2>;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v118: R<2>;
	let mut v115: u32;
	let mut v116: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v131: R<2>;
	let mut v127: u32;
	let mut v129: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v132: R<2>;
	let mut v157: bool;
	let mut v163: bool;
	let mut v159: u32;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v175: u32;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: u32;
	let mut v212: R<4>;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: R<4>;
	let mut v221: R<4>;
	let mut v224: R<4>;
	let mut v227: R<4>;
	let mut v229: R<4>;
	let mut v231: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v234: R<2>;
	let mut v235: u32;
	let mut v237: u64;
	let mut v238: R<2>;
	let mut v239: u32;
	let mut v242: u64;
	let mut v243: u32;
	let mut v245: u64;
	let mut v246: u64;
	let mut v247: i64;
	let mut v251: R<2>;
	let mut v210: bool;
	let mut v196: u32;
	let mut v256: R<2>;
	let mut v257: u32;
	let mut v198: u32;
	let mut v258: R<4>;
	let mut v260: u64;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v266: R<2>;
	let mut v278: u32;
	let mut v270: u32;
	let mut v279: bool;
	let mut v285: bool;
	let mut v288: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v291: u32;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v366: R<2>;
	let mut v367: u32;
	let mut v368: R<2>;
	let mut v377: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v303: u32;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v359: u32;
	let mut v369: R<4>;
	let mut v371: u64;
	let mut v372: R<4>;
	let mut v373: R<2>;
	let mut v374: u32;
	let mut v378: R<2>;
	let mut v379: u64;
	let mut v431: bool;
	let mut v314: R<2>;
	let mut v315: R<4>;
	let mut v316: R<4>;
	let mut v318: R<4>;
	let mut v396: u32;
	let mut v390: u32;
	let mut v391: u64;
	let mut v392: R<2>;
	let mut v393: u32;
	let mut v394: u32;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v324: u32;
	let mut v328: R<2>;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v333: u64;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v402: u64;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: u32;
	let mut v410: u32;
	let mut v412: R<2>;
	let mut v413: u32;
	let mut v415: u32;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: bool;
	let mut v341: R<4>;
	let mut v343: u64;
	let mut v344: R<4>;
	let mut v345: R<4>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v421: u32;
	let mut v441: R<2>;
	let mut v442: u32;
	let mut v351: u32;
	let mut v445: u32;
	let mut v449: R<2>;
	let mut v451: R<4>;
	let mut v454: u64;
	let mut v455: u32;
	let mut v458: R<2>;
	let mut v459: bool;
	let mut v468: R<2>;
	let mut v464: u32;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v481: R<2>;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v473: u32;
	v14 = k;
	v48 = R([vdupq_n_u32(0); 2]);
	v57 = 0u32;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(8704);
	v67 = (cx.fp as u64).wrapping_add(14336);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v14, a5, a3, a29);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v14, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v92 = a29.wrapping_sub(v76);
			v94 = ceq_r(a30, splat(0u32 as u32));
			v95 = and_r(v14, v94);
			v96 = any(&v95);
			if v96 {
				'b8: {
					v98 = a27.wrapping_add(0u64);
					v103 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v104 = (v92 >= v103);
					if v104 {
						v118 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v115 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v116 = (v115 != 0u32);
							if v116 {
								v131 = splat(if v116 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v127 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v129 = bsl_r(v95, splat(if ((v127 != 0u32)) { u32::MAX } else { 0 }), splat(if v116 { u32::MAX } else { 0 }));
								v131 = v129;
								break 'b13;
							}
						}
						v132 = bsl_r(v95, v131, splat(if v104 { u32::MAX } else { 0 }));
						v118 = v132;
						break 'b8;
					}
				}
				v119 = v118;
				v120 = bic_r(v95, v119);
				v122 = (words2(bsl_r(v120, splat(0u32 as u32), splat(1u32 as u32)))[first(&v95) & 7] as u32);
				(((v98 as u64)) as *mut u32).write_unaligned(v122);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v109 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v110 = (v109 != 0u32);
		if v110 {
			return ;
		} else {
			v136 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v137 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v14, v66, v136);
			v138 = (cx.fp as u64).wrapping_add(38400);
			core::ptr::copy((v66 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
			v140 = (((v83 as u64)) as *const u64).read_unaligned();
			v142 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v14, v138, ((v140 as u32)));
			v144 = (((v80.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v145 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v14, v66, v144);
			v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v148 = (v147 as u32);
			v153 = (((v137.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v148)) as u64))) as u64)) as *const u32).read_unaligned();
			(v155, v156) = (0u32, 4294967295u32);
			'l14: loop {
				'b19: {
					v157 = any(&v14);
					if v157 {
						v163 = ((v155 < v153));
						if v163 {
							'b24: {
								v166 = add_r(splat(v155 as u32), a30);
								v167 = clt_r(v166, splat(v153 as u32));
								v168 = v167;
								v169 = and_r(v14, v168);
								v170 = any(&v169);
								if v170 {
									v175 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
									v179 = add_r(splat(v175 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v166), splat(0u32 as u32))));
									v182 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v169, v179), 1);
									v184 = bsl_r(v169, ceq_r(v182, splat(4294967295u32 as u32)), v167);
									v187 = v184;
									break 'b24;
								} else {
									v187 = v167;
									break 'b24;
								}
							}
							'b32: {
								v188 = v187;
								v189 = bic_r(v14, v188);
								v191 = ic47897a8f0d80272(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v14, bsl_r(v189, splat(4294967295u32 as u32), v166), a30, a31, a27);
								if ((v191 < v156)) {
									v196 = v191;
									break 'b32;
								} else {
									v196 = v156;
									break 'b32;
								}
							}
							if v157 {
								v198 = v155.wrapping_add(a31);
								(v155, v156) = (v198, v196);
								continue 'l14;
							} else {
								v159 = v196;
								break 'b19;
							}
						} else {
							v159 = v156;
							break 'b19;
						}
					} else {
						v159 = v156;
						break 'b19;
					}
				}
				'b27: {
					if ((v159 != 4294967295u32)) {
						v202 = cne_r(a30, splat(0u32 as u32));
						v203 = and_r(v14, v202);
						v204 = bic_r(v14, v203);
						v205 = any(&v204);
						if v205 {
							v212 = fla((cx.fp as u64).wrapping_add(32256), 4);
							{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { store_masked_u32((((cx.fp as u64).wrapping_add(32256)) as *mut u32).add(4 * r), v.0[r], v204.0[r]); } }
							v214 = (cx.fp as u64).wrapping_add(22528);
							v215 = (cx.fp as u64).wrapping_add(32000);
							v216 = i22f74ecdb43c4568(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v204, v66, v80, v83, v159, v214, v215);
							v217 = fla((cx.fp as u64).wrapping_add(32768), 152);
							zrob((cx.fp as u64).wrapping_add(32768), &v204, 152);
							zro(at((cx.fp as u64).wrapping_add(32768), iota(0), 152), &v204, 36);
							{ let i = words2(iota(0)); stj_u32(v204, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(32768)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
							v221 = fla((cx.fp as u64).wrapping_add(32804), 152);
							zro(at((cx.fp as u64).wrapping_add(32804), iota(0), 152), &v204, 36);
							{ let i = words2(iota(0)); stj_u32(v204, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(32804)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
							v224 = fla((cx.fp as u64).wrapping_add(32840), 152);
							zro(at((cx.fp as u64).wrapping_add(32840), iota(0), 152), &v204, 72);
							{ let i = words2(iota(0)); stj_u64(v204, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(32840)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
							v227 = fla((cx.fp as u64).wrapping_add(32912), 152);
							{ let i = words2(iota(0)); stj_u8(v204, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(32912)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
							v229 = fla((cx.fp as u64).wrapping_add(32916), 152);
							{ let i = words2(iota(0)); stj_u32(v204, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(32916)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
							v231 = v137.wrapping_add(328u64);
							v232 = (l64(v217)[first(&v204) & 7] as u64);
							v233 = (l64(v212)[first(&v204) & 7] as u64);
							v234 = i2ad17967211cd7d2(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v204, v214, v232, v216, v233);
							v235 = (words2(v234)[first(&v204) & 7] as u32);
							(((v231 as u64)) as *mut u32).write_unaligned(v235);
							v237 = v137.wrapping_add(320u64);
							v238 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32256)) as *const u32).add(4 * r))));
							v239 = (((cx.fp as u64).wrapping_add(32256).wrapping_add(first(&v204) as u64 * 4)) as *const u32).read_unaligned();
							(((v237 as u64)) as *mut u64).write_unaligned(((v239 as u64)));
							v242 = v137.wrapping_add(332u64);
							v243 = (((v215 as u64)) as *const u32).read_unaligned();
							(((v242 as u64)) as *mut u32).write_unaligned(v243);
							v245 = v137.wrapping_add(344u64);
							v246 = (cx.fp as u64).wrapping_add(22704);
							v247 = (((v246 as u64)) as *const i64).read_unaligned();
							(((v245 as u64)) as *mut i64).write_unaligned(v247);
							(((v91.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
							v251 = orr_r(v203, v204);
							(v208, v209) = (v48, v251);
							break 'b27;
						} else {
							(v208, v209) = (v204, v203);
							break 'b27;
						}
					} else {
						(v208, v209) = (v14, v48);
						break 'b27;
					}
				}
				v210 = any(&v208);
				if v210 {
					'b38: {
						if v210 {
							(v256, v257) = (v208, 0u32);
							'l37: loop {
								v258 = fla((cx.fp as u64).wrapping_add(22528), 36);
								v260 = ((v257 as u64)).wrapping_mul(4u64);
								{ let i = words2(iota(0)); stj_u32(v256, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(22528).wrapping_add((v260 as u64))).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
								v263 = bic_r(v256, v209);
								v264 = any(&v263);
								if v264 {
									v270 = v257.wrapping_add(1u32);
									if v264 {
										if ((v270 < 9u32)) {
											(v256, v257) = (v263, v270);
											continue 'l37;
										} else {
											break 'b38;
										}
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							}
						} else {
							break 'b38;
						}
					}
					v266 = bic_r(v208, v209);
					v278 = 0u32;
					'l41: loop {
						'b50: {
							v279 = any(&v266);
							if v279 {
								v285 = ((v278 < v153));
								if v285 {
									'b56: {
										v288 = add_r(splat(v278 as u32), a30);
										if v279 {
											v291 = 0u32;
											'l55: loop {
												'b67: {
													v293 = clt_r(v288, splat(v153 as u32));
													v294 = and_r(v266, v293);
													v295 = bic_r(v266, v293);
													v296 = any(&v294);
													if v296 {
														v303 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
														v307 = add_r(splat(v303 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v288), splat(v291 as u32))));
														v310 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v294, v307), 1);
														v313 = v310;
														break 'b67;
													} else {
														v313 = splat(v57 as u32);
														break 'b67;
													}
												}
												'b77: {
													v314 = bsl_r(v295, splat(0u32 as u32), v313);
													v315 = fla((cx.fp as u64).wrapping_add(24832), 8);
													v316 = fla((cx.fp as u64).wrapping_add(25088), 8);
													i6568031d12208c92(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v266, v314, a30, a31, a27);
													v318 = fla((cx.fp as u64).wrapping_add(41472), 8);
													cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(41472), &v266, 8);
													cpyb((cx.fp as u64).wrapping_add(24832), (cx.fp as u64).wrapping_add(25088), &v266, 8);
													if v296 {
														v324 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
														v328 = add_r(splat(v324 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v288), splat(v291 as u32))));
														v330 = add64(splat64(v137 as u64), cat_w(v328, R([vdupq_n_u32(0); 2])));
														v331 = fla((cx.fp as u64).wrapping_add(22528), 36);
														v333 = ((v291 as u64)).wrapping_mul(4u64);
														v335 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v333 as u64))) as *const u8, iota(0), 36);
														v336 = ld_u32(((cx.fp as u64).wrapping_add(24832)) as *const u8, iota(0), 8);
														{ let i = words2(v328); stj_u32(v294, add_r(v335, v336), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b77;
													} else {
														break 'b77;
													}
												}
												v341 = fla((cx.fp as u64).wrapping_add(22528), 36);
												v343 = ((v291 as u64)).wrapping_mul(4u64);
												v344 = add64(v341, splat64(v343 as u64));
												v345 = fla((cx.fp as u64).wrapping_add(24836), 8);
												v346 = ld_u32(((cx.fp as u64).wrapping_add(24836)) as *const u8, iota(0), 8);
												v347 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v343 as u64))) as *const u8, iota(0), 36);
												{ let i = words2(iota(0)); stj_u32(v266, add_r(v347, v346), |j| (((cx.fp as u64).wrapping_add(22528).wrapping_add((v343 as u64))).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
												if v279 {
													v351 = v291.wrapping_add(1u32);
													if v279 {
														if ((v351 < 9u32)) {
															v291 = v351;
															continue 'l55;
														} else {
															break 'b56;
														}
													} else {
														break 'b56;
													}
												} else {
													break 'b56;
												}
											}
										} else {
											break 'b56;
										}
									}
									if v279 {
										v359 = v278.wrapping_add(a31);
										v278 = v359;
										continue 'l41;
									} else {
										break 'b50;
									}
								} else {
									break 'b50;
								}
							} else {
								break 'b50;
							}
						}
						'b59: {
							v281 = and_r(v266, v94);
							v282 = any(&v281);
							if v282 {
								'b65: {
									if v282 {
										(v366, v367, v368) = (v281, 0u32, splat(0u32 as u32));
										'l64: loop {
											'b74: {
												v369 = fla((cx.fp as u64).wrapping_add(22528), 36);
												v371 = ((v367 as u64)).wrapping_mul(4u64);
												v372 = add64(v369, splat64(v371 as u64));
												v373 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
												v374 = (((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v366) as u64 * 36)) as *const u32).read_unaligned();
												if ((v374 == 0u32)) {
													v396 = 0u32;
													break 'b74;
												} else {
													v390 = (((base_on(&v366, (v80.wrapping_add((((4u32.wrapping_add(v367) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v391 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v366, v66, v390);
													v392 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
													v393 = (((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v366) as u64 * 36)) as *const u32).read_unaligned();
													v394 = i10f9e22ff4e64cdb(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v366, v391, v393);
													v396 = v394;
													break 'b74;
												}
											}
											if any(&v366) { (((a28.wrapping_add(v371) as u64)) as *mut u32).write_unaligned(v396); }
											v402 = v137.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v367)) as u64)));
											v404 = splat(if ((v396 == 4294967295u32)) { u32::MAX } else { 0 });
											v405 = bic_r(v366, v404);
											v406 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
											v407 = (((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v405) as u64 * 36)) as *const u32).read_unaligned();
											v410 = (words2(bsl_r(v405, splat(v396.wrapping_add(v407) as u32), splat(4294967295u32 as u32)))[first(&v366) & 7] as u32);
											if any(&v366) { (((v402 as u64)) as *mut u32).write_unaligned(v410); }
											v412 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
											v413 = (((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v405) as u64 * 36)) as *const u32).read_unaligned();
											v415 = (words2(bsl_r(v405, splat(v413 as u32), splat(0u32 as u32)))[first(&v366) & 7] as u32);
											v417 = bsl_r(v366, add_r(v368, splat(v415 as u32)), v368);
											v418 = bic_r(v366, v209);
											v419 = any(&v418);
											if v419 {
												v421 = v367.wrapping_add(1u32);
												if v419 {
													if ((v421 < 9u32)) {
														(v366, v367, v368) = (v418, v421, v417);
														continue 'l64;
													} else {
														v377 = v417;
														break 'b65;
													}
												} else {
													v377 = v417;
													break 'b65;
												}
											} else {
												v377 = v417;
												break 'b65;
											}
										}
									} else {
										v377 = splat(0u32 as u32);
										break 'b65;
									}
								}
								v378 = bic_r(v281, v209);
								v379 = v137.wrapping_add(336u64);
								if any(&v378) { (((v379 as u64)) as *mut u64).write_unaligned((l64(cat_w(v377, R([vdupq_n_u32(0); 2])))[last(&v378)] as u64)); }
								break 'b59;
							} else {
								break 'b59;
							}
						}
						(v429, v430) = (v266, a30);
						'l66: loop {
							v431 = any(&v429);
							if v431 {
								v434 = clt_r(v430, splat(v153 as u32));
								v435 = and_r(v429, v434);
								v436 = any(&v435);
								if v436 {
									'b87: {
										if v436 {
											(v441, v442) = (v435, 0u32);
											'l86: loop {
												'b98: {
													v445 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
													v449 = add_r(splat(v445 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v430), splat(v442 as u32))));
													v451 = add64(splat64(v137 as u64), cat_w(v449, R([vdupq_n_u32(0); 2])));
													v454 = a28.wrapping_add((((v442 as u64)).wrapping_mul(4u64)));
													v455 = (((base_on(&v441, (v454 as u64)) as u64)) as *const u32).read_unaligned();
													if ((v455 == 4294967295u32)) {
														v468 = splat(4294967295u32 as u32);
														break 'b98;
													} else {
														v464 = (((base_on(&v441, (v454 as u64)) as u64)) as *const u32).read_unaligned();
														v465 = ld_u32(base_on(&v441, 0u64.wrapping_add((v137 as u64))), ix_on(v441, v449), 1);
														v466 = add_r(splat(v464 as u32), v465);
														v468 = v466;
														break 'b98;
													}
												}
												{ let i = words2(v449); stj_u32(v441, v468, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v470 = bic_r(v441, v209);
												v471 = any(&v470);
												if v471 {
													v473 = v442.wrapping_add(1u32);
													if v471 {
														if ((v473 < 9u32)) {
															(v441, v442) = (v470, v473);
															continue 'l86;
														} else {
															break 'b87;
														}
													} else {
														break 'b87;
													}
												} else {
													break 'b87;
												}
											}
										} else {
											break 'b87;
										}
									}
									v458 = bic_r(v435, v209);
									v459 = any(&v458);
									if v459 {
										v481 = add_r(v430, splat(a31 as u32));
										(v429, v430) = (v458, v481);
										continue 'l66;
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
				} else {
					return ;
				}
			}
		}
	}
}

