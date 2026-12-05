//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `cands_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9cba710919e05a09(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v17: bool;
	let mut v37: bool;
	let mut v40: bool;
	let mut v19: u32;
	let mut v20: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: bool;
	let mut v35: bool;
	let mut v44: bool;
	let mut v57: bool;
	let mut v55: bool;
	let mut v47: bool;
	let mut v50: bool;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u64;
	'b3: {
		v0 = k;
		v12 = (((a1 as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v15 = id110e1a5906b0abf(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v12);
		v16 = id110e1a5906b0abf(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v14);
		v17 = (v14 != 4294967295u32);
		if v17 {
			v37 = (v14 != v12);
			v40 = v37;
			break 'b3;
		} else {
			v40 = v17;
			break 'b3;
		}
	}
	'b7: {
		if v40 {
			(v19, v20) = (v14, 0u32);
			'l6: loop {
				v21 = (cx.fp as u64).wrapping_add(7168);
				v22 = (cx.fp as u64).wrapping_add(9728);
				if0f878fe65053d93(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v19);
				v24 = (cx.fp as u64).wrapping_add(22016);
				core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 80);
				core::ptr::copy((v22 as u64) as *const u8, (v21 as u64) as *mut u8, 80);
				v28 = (((v22.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v29 = i7c8e1d5105a55b3e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, v21);
				v30 = v20.wrapping_add(v29);
				v31 = any(&v0);
				if v31 {
					'b15: {
						v44 = (v28 != 4294967295u32);
						if v44 {
							v47 = (v28 != v12);
							v50 = v47;
							break 'b15;
						} else {
							v50 = v44;
							break 'b15;
						}
					}
					if v50 {
						(v19, v20) = (v28, v30);
						continue 'l6;
					} else {
						(v33, v34) = (v28, v30);
						break 'b7;
					}
				} else {
					(v33, v34) = (v28, v30);
					break 'b7;
				}
			}
		} else {
			(v33, v34) = (v14, 0u32);
			break 'b7;
		}
	}
	'b14: {
		v35 = (v12 == 4294967295u32);
		if v35 {
			v57 = v35;
			break 'b14;
		} else {
			v55 = (v33 != v12);
			v57 = v55;
			break 'b14;
		}
	}
	'b22: {
		if v57 {
			if ((v15 > v16)) {
				v64 = v15;
				break 'b22;
			} else {
				v64 = v16;
				break 'b22;
			}
		} else {
			v62 = v16.wrapping_sub(v15).wrapping_add(v34);
			v64 = v62;
			break 'b22;
		}
	}
	v65 = (cx.fp as u64).wrapping_add(12288);
	(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v12);
	(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v14);
	(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v15);
	(((v65.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(v16);
	(((v65.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v64);
	(((v65.wrapping_add(20u64) as u64)) as *mut u8).write_unaligned((v57 as u8));
	return ;
}

/// `cache_index_room`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9cf63458c37a4e4f(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v39: u32;
	let mut v37: u32;
	let mut v45: u32;
	let mut v49: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	'b6: {
		v23 = 2u32.wrapping_mul(v22);
		v25 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v28 = 2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32)));
		v29 = (((v11 as u64)) as *const u64).read_unaligned();
		v30 = (v29 as u32);
		if ((v30 == 0u32)) {
			v39 = 0u32;
			break 'b6;
		} else {
			v37 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v37;
			break 'b6;
		}
	}
	'b11: {
		if ((v28 > v39)) {
			'b12: {
				if ((v23 > 16u32)) {
					v49 = v23;
					break 'b12;
				} else {
					v49 = 16u32;
					break 'b12;
				}
			}
			v51 = 32u32.wrapping_add(4u32.wrapping_mul(v49));
			v45 = v51;
			break 'b11;
		} else {
			v45 = 0u32;
			break 'b11;
		}
	}
	return v45;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d17a6a717293598(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v3: R<1>;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v58: u32;
	let mut v59: u32;
	'b3: {
		v3 = k;
		v18 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v19 = (a3 as u64);
		v21 = (((a2 & 63u32)) as u64);
		v24 = (v19.wrapping_shr(v21 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v26 = 63u32.wrapping_sub(((v24 as u32)));
		v32 = v19.wrapping_sub(1u64.wrapping_shl(((((v26 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v21 as u32));
		v33 = a2.wrapping_add(v26);
		v35 = v33.wrapping_add(((18446744073709551614u64 as u32)));
		v36 = (v35 & 63u32);
		v39 = (v32.wrapping_shr(((v36 as u64)) as u32) as u32);
		v41 = v26.wrapping_shl(2u32 as u32).wrapping_add(v39);
		if ((v36 < 32u32)) {
			v45 = 1u32.wrapping_shl(((v35 & 31u32)) as u32);
			v48 = v45;
			break 'b3;
		} else {
			v48 = 0u32;
			break 'b3;
		}
	}
	v50 = v48.wrapping_add(((18446744073709551615u64 as u32)));
	v52 = (((v32 as u32)) & v50);
	v58 = (((a0.wrapping_add(((a1.wrapping_add(v41.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v59 = a1.wrapping_add(v58);
	return v59.wrapping_add(v52.wrapping_mul(v18));
}

/// `clif_t_hop`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d8bfc0d70f331c7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v45: R<1>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = add_r(a3, a4);
			v26 = add_r(a3, splat(1u32 as u32));
			v28 = clt_r(v25, v26);
			v29 = bic_r(v0, v28);
			v30 = bsl_r(v29, v25, v26);
			v35 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v37 = clt_r(v30, v35);
			v38 = bic_r(v0, v37);
			v39 = bsl_r(v38, v35, v30);
			v41 = clt_r(v39, v26);
			v42 = bic_r(v0, v41);
			v43 = bsl_r(v42, v39, v26);
			v47 = v43;
			break 'b3;
		} else {
			v45 = idc66d52ea67899bf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, v18, a3, a4);
			v47 = v45;
			break 'b3;
		}
	}
	return v47;
}

/// `clif_f16_column`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9db702c17d04c86a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v38: R<1>;
	let mut v27: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v36: R<1>;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = mul_r(a4, splat(v16 as u32));
		v18 = i7b3ab3aea877805d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, 0u32);
		v19 = add_r(v17, splat(v18 as u32));
		if ((a3 == 0u32)) {
			v38 = v19;
			break 'b3;
		} else {
			v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v29 = sub_r(splat(v27 as u32), R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
			v31 = clt_r(v29, splat(1024u32 as u32));
			v32 = bic_r(v1, v31);
			v33 = bsl_r(v32, splat(1024u32 as u32), v29);
			v34 = i7b3ab3aea877805d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3);
			v36 = add_r(v19, mul_r(v33, splat(v34 as u32)));
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `consolidate_passes_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9dc4ff52c98570f0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = ia57f378dad42fae4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `delta_batch_out_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9de854edcadf01fa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v7: R<1>;
	let mut v13: u32;
	let mut v21: bool;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v37: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: bool;
	let mut v64: R<1>;
	let mut v60: u32;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: u64;
	let mut v69: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v73: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v82: R<1>;
	let mut v86: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v89: u32;
	let mut v101: u32;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v94: R<1>;
	let mut v108: u32;
	let mut v137: u32;
	let mut v120: u64;
	let mut v125: u32;
	let mut v129: u32;
	v7 = k;
	v13 = 0u32;
	v21 = false;
	v22 = (((a0 as u64)) as *const u32).read_unaligned();
	v24 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v30 = cne_r(a3, splat(0u32 as u32));
	v31 = and_r(v7, v30);
	v32 = bic_r(v7, v31);
	v33 = any(&v32);
	if v33 {
		if v33 {
			if ((0u32 < v22)) {
				(v37, v38, v39, v40) = (0u32, splat(if v21 { u32::MAX } else { 0 }), splat(v13 as u32), splat(v13 as u32));
				'l7: loop {
					'b10: {
						v47 = a1.wrapping_add((((v37.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						v48 = v47.wrapping_add(360u64);
						v49 = (((v48 as u64)) as *const u32).read_unaligned();
						v50 = (v49 != 0u32);
						if v50 {
							v64 = splat(if v50 { u32::MAX } else { 0 });
							break 'b10;
						} else {
							v60 = (((v47.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v62 = bsl_r(v32, splat(if ((v60 != 0u32)) { u32::MAX } else { 0 }), splat(if v50 { u32::MAX } else { 0 }));
							v64 = v62;
							break 'b10;
						}
					}
					'b15: {
						v65 = bsl_r(v32, v64, v38);
						v66 = (words1(v65)[first(&v32) & 7] != 0);
						if v66 {
							v68 = a2.wrapping_add(0u64);
							v69 = (((v68 as u64)) as *const u32).read_unaligned();
							if ((v69 == 0u32)) {
								'b20: {
									v73 = a2.wrapping_add(4u64);
									v74 = v24.wrapping_shl(2u32 as u32);
									v75 = (((v48 as u64)) as *const u32).read_unaligned();
									if ((v75 != 0u32)) {
										v82 = bsl_r(v32, splat(1u32 as u32), v39);
										v86 = v82;
										break 'b20;
									} else {
										v84 = bsl_r(v32, splat(0u32 as u32), v39);
										v86 = v84;
										break 'b20;
									}
								}
								'b29: {
									v87 = orr_r(splat(v74 as u32), v86);
									v89 = (((v47.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
									if ((v89 != 0u32)) {
										v92 = bsl_r(v32, splat(2u32 as u32), v40);
										v96 = v92;
										break 'b29;
									} else {
										v94 = bsl_r(v32, splat(0u32 as u32), v40);
										v96 = v94;
										break 'b29;
									}
								}
								(((v73 as u64)) as *mut u32).write_unaligned((words1(orr_r(v87, v96))[last(&v32)] as u32));
								(((v68 as u64)) as *mut u32).write_unaligned(1u32);
								(v79, v80) = (v86, v96);
								break 'b15;
							} else {
								(v79, v80) = (v39, v40);
								break 'b15;
							}
						} else {
							(v79, v80) = (v39, v40);
							break 'b15;
						}
					}
					'b23: {
						if v33 {
							if ((0u32 < v26)) {
								v101 = 0u32;
								'l26: loop {
									'b34: {
										v108 = (((a2.wrapping_add((((v28.wrapping_add(v37.wrapping_mul(v26)).wrapping_add(v101) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v108 != 4294967295u32)) {
											v120 = a2.wrapping_add((((72u32.wrapping_add(v108) as u64)).wrapping_mul(4u64)));
											v125 = (((v47.wrapping_add((((60u32.wrapping_add(v101) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v120 as u64)) as *mut u32).write_unaligned(v125);
											break 'b34;
										} else {
											break 'b34;
										}
									}
									if v33 {
										v129 = v101.wrapping_add(1u32);
										if v33 {
											if ((v129 < v26)) {
												v101 = v129;
												continue 'l26;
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
					if v33 {
						v137 = v37.wrapping_add(1u32);
						if v33 {
							if ((v137 < v22)) {
								(v37, v38, v39, v40) = (v137, v65, v79, v80);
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

/// `cache_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e8955a00d9091ad(cx: Cx, k: R<1>, a0: u32, a1: u32, a2: u64) -> u32 {
	let mut v4: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: u64;
	let mut v34: u64;
	let mut v36: u64;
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
	v30 = (a0 as u64);
	v34 = ((v30 ^ (((a1 as u64)).wrapping_shl(40u64 as u32)))).wrapping_mul(11400714819323198485u64);
	v36 = (v34 ^ v29.wrapping_mul(14029467366897019727u64));
	return (((((v36 ^ v36.wrapping_shr(29u64 as u32))).wrapping_shr(32u64 as u32)) as u32));
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e9dcfc9885bd09f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 1]));
		v12 = i6439c6ce2d3409c7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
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

/// `wave_source_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9eb797d2a1f58879(cx: Cx) {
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
	i65bde5062ca37aab(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_stats_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ec193cbf724fafd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i0a06a5baaf9f198b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_enc`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ef03e3d1fd43e55(cx: Cx) {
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
	i4b8abf1ec5d7ad2d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_group_add_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ef4aaadbbc1d25c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: u64) {
	let mut v7: R<1>;
	let mut v14: u32;
	let mut v23: i64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: u64;
	let mut v40: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v58: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: i64;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: u64;
	let mut v82: i64;
	let mut v83: R<2>;
	let mut v84: i64;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v109: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v127: R<2>;
	let mut v130: u32;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v176: R<1>;
	let mut v181: R<1>;
	let mut v179: R<1>;
	let mut v120: bool;
	let mut v142: u32;
	let mut v182: u32;
	let mut v185: u32;
	let mut v146: R<1>;
	let mut v150: R<1>;
	let mut v148: R<1>;
	let mut v151: R<2>;
	let mut v152: u64;
	let mut v157: u64;
	let mut v158: u64;
	let mut v161: u64;
	let mut v162: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: u64;
	v7 = k;
	v14 = 0u32;
	v23 = 0i64;
	v24 = 0u64;
	v25 = i6501c27f84d4eb11(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v7, a1);
	if ((0u32 < v25)) {
		(v28, v29, v30, v31, v32, v33, v34, v35, v36) = (0u32, splat64(v23 as u64), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32), splat64(v24 as u64), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32));
		'l3: loop {
			'b6: {
				v37 = add_r(splat(v28 as u32), a3);
				v39 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				v40 = (v39 as u32);
				v42 = clt_r(v37, splat(v25 as u32));
				v43 = and_r(v7, v42);
				v44 = bic_r(v7, v42);
				v45 = any(&v43);
				if v45 {
					v49 = i60a4584454afd100(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v43, a1, v37, a2);
					v50 = bsl_w(v43, v49, v29);
					v53 = v50;
					break 'b6;
				} else {
					v53 = v29;
					break 'b6;
				}
			}
			'b9: {
				v54 = bsl_w(v44, splat64((0i64 as i64) as u64), v53);
				v55 = (v40 == 3u32);
				if v55 {
					(v60, v61, v62) = (splat(if v55 { u32::MAX } else { 0 }), v30, v31);
					break 'b9;
				} else {
					v58 = (v40 == 1u32);
					if v58 {
						v75 = cge_r(v37, splat(v25 as u32));
						v76 = v75;
						v77 = bic_r(v7, v76);
						v78 = any(&v77);
						if v78 {
							v81 = a0.wrapping_add(24u64);
							v82 = (((v81 as u64)) as *const i64).read_unaligned();
							v83 = sub64(v54, splat64(v82 as u64));
							v84 = (((v81 as u64)) as *const i64).read_unaligned();
							v85 = ge64s(v54, splat64(v84 as u64));
							v87 = and_r(v85, ge64s(v83, splat64((0i64 as i64) as u64)));
							v90 = and_r(v87, lt64s(v83, splat64((4096i64 as i64) as u64)));
							v91 = and_r(v77, v90);
							v92 = bic_r(v77, v90);
							v95 = bsl_r(v92, splat(4294967295u32 as u32), bsl_r(v91, (lo::<1, 2>(v83)), v30));
							v96 = bsl_r(v77, v95, v31);
							v98 = bsl_r(v77, cne_r(v96, splat(4294967295u32 as u32)), v75);
							(v60, v61, v62) = (v98, v95, v96);
							break 'b9;
						} else {
							(v60, v61, v62) = (v75, v30, v31);
							break 'b9;
						}
					} else {
						(v60, v61, v62) = (splat(if v58 { u32::MAX } else { 0 }), v30, v31);
						break 'b9;
					}
				}
			}
			'b16: {
				v63 = v60;
				v64 = and_r(v7, v63);
				v65 = bic_r(v7, v63);
				v67 = bsl_r(v65, splat(0u32 as u32), bsl_r(v64, splat(1u32 as u32), v32));
				v68 = idb297147ea77f04c(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v7, v67, a3, a4, a5);
				v69 = (a5 as i64);
				v71 = ceq_r(a3, splat(0u32 as u32));
				v72 = and_r(v7, v71);
				v73 = any(&v72);
				if v73 {
					((((((v69 as u64)).wrapping_add(0u64)) as u64)) as *mut u32).write_unaligned(v68);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b26: {
				v109 = ((((((v69 as u64)).wrapping_add(0u64)) as u64)) as *const u32).read_unaligned();
				if ((v109 != 0u32)) {
					'b23: {
						if v45 {
							v122 = i6a4fa1c6fd5ae66b(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v43, a0, v54);
							v123 = bsl_w(v43, v122, v33);
							v126 = v123;
							break 'b23;
						} else {
							v126 = v33;
							break 'b23;
						}
					}
					v127 = bsl_w(v44, splat64(0u64 as u64), v126);
					v130 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v7, (lo::<1, 2>(and_r(v127, splat64(65535u64 as u64)))), a3, a4, a5);
					v133 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v7, (lo::<1, 2>(shr64(v127, (16u64 as u32) % 64))), a3, a4, a5);
					v135 = eq64(v127, splat64(1u64 as u64));
					v136 = and_r(v7, v135);
					v137 = bic_r(v7, v135);
					v139 = bsl_r(v137, splat(0u32 as u32), bsl_r(v136, splat(1u32 as u32), v34));
					v140 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v7, v139, a3, a4, a5);
					if v73 {
						'b36: {
							v142 = v25.wrapping_sub(v28);
							if ((v142 < a4)) {
								v146 = bsl_r(v72, splat(v142 as u32), v35);
								v150 = v146;
								break 'b36;
							} else {
								v148 = bsl_r(v72, splat(a4 as u32), v35);
								v150 = v148;
								break 'b36;
							}
						}
						v151 = cat_w(v150, R([vdupq_n_u32(0); 1]));
						v152 = (((a0 as u64)) as *const u64).read_unaligned();
						(((a0 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v152 as u64), v151))[last(&v72)] as u64));
						if ((v40 == 1u32)) {
							v157 = a0.wrapping_add(40u64);
							v158 = (v130 as u64);
							v161 = v158.wrapping_add((((v133 as u64)).wrapping_shl(16u64 as u32)));
							v162 = (((v157 as u64)) as *const u64).read_unaligned();
							(((v157 as u64)) as *mut u64).write_unaligned(v162.wrapping_add(v161));
							v165 = a0.wrapping_add(32u64);
							v166 = (v140 as u64);
							v167 = (((v165 as u64)) as *const u64).read_unaligned();
							(((v165 as u64)) as *mut u64).write_unaligned(v167.wrapping_add(v166));
							(v115, v116, v117, v118) = (v127, v139, v150, v36);
							break 'b26;
						} else {
							(v115, v116, v117, v118) = (v127, v139, v150, v36);
							break 'b26;
						}
					} else {
						(v115, v116, v117, v118) = (v127, v139, v35, v36);
						break 'b26;
					}
				} else {
					if v73 {
						'b29: {
							if ((v25.wrapping_sub(v28) < a4)) {
								v176 = bsl_r(v72, splat(v25 as u32), v36);
								v181 = v176;
								break 'b29;
							} else {
								v179 = bsl_r(v72, splat(v28.wrapping_add(a4) as u32), v36);
								v181 = v179;
								break 'b29;
							}
						}
						v182 = (words1(v181)[first(&v72) & 7] as u32);
						ib707b0aacfacd1df(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v72, a0, a1, a2, v28, v182);
						(v115, v116, v117, v118) = (v33, v34, v35, v181);
						break 'b26;
					} else {
						(v115, v116, v117, v118) = (v33, v34, v35, v36);
						break 'b26;
					}
				}
			}
			v120 = any(&v7);
			if v120 {
				v185 = v28.wrapping_add(a4);
				if v120 {
					if ((v185 < v25)) {
						(v28, v29, v30, v31, v32, v33, v34, v35, v36) = (v185, v54, v61, v62, v67, v115, v116, v117, v118);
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

/// `house_hash_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f0e480259ad8842(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i72acc777bfc2597a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `layer_part_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f4af159349a4127(cx: Cx, k: R<1>, a0: u64, a1: R<2>) {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: bool;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v15 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v21 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v24 = fla((cx.fp as u64).wrapping_add(2816), 8);
		zrob((cx.fp as u64).wrapping_add(2816), &v1, 8);
		{ let i = words1(iota(0)); stj_u32(v1, splat(v15 as u32), |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v27 = fla((cx.fp as u64).wrapping_add(2820), 8);
		{ let i = words1(iota(0)); stj_u32(v1, splat(v17 as u32), |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		if ((v19 == 4294967295u32)) {
			break 'b3;
		} else {
			if v21 {
				break 'b3;
			} else {
				'b8: {
					v37 = ib97b49972aef88fd(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, a1);
					v39 = ceq_r(v37, splat(4294967295u32 as u32));
					v40 = and_r(v1, v39);
					v41 = any(&v40);
					if v41 {
						v43 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
						{ let i = words1(iota(0)); stj_u32(v40, v43, |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v45 = fla((cx.fp as u64).wrapping_add(3584), 8);
						cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v40, 8);
						v49 = v40;
						break 'b8;
					} else {
						v49 = v9;
						break 'b8;
					}
				}
				v50 = bic_r(v1, v49);
				v51 = any(&v50);
				if v51 {
					v53 = ic8c064e3f2ab6ad7(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v50, v23, 0u32, v37, 4u32, 0u64);
					{ let i = words1(iota(0)); stj_u32(v50, add_r(splat(v15 as u32), (lo::<1, 2>(v53))), |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v58 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
					v59 = ic8c064e3f2ab6ad7(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v50, v23, 0u32, v37, 2u32, 0u64);
					{ let i = words1(iota(0)); stj_u32(v50, add_r(v58, (lo::<1, 2>(v59))), |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v64 = fla((cx.fp as u64).wrapping_add(3584), 8);
					cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v50, 8);
					return ;
				} else {
					return ;
				}
			}
		}
	}
	v31 = fla((cx.fp as u64).wrapping_add(3584), 8);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v1, 8);
	return ;
}

/// `ukl_sg_inclusive_sum_ref`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9fa451395d682382(cx: Cx, k: R<1>, a0: R<1>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v7: R<1>;
	let mut v8: u32;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: u32;
	v0 = k;
	v4 = 0u32;
	(v7, v8, v9) = (a0, 1u32, splat(v4 as u32));
	'l1: loop {
		v10 = { let v = words1(v7); let l = words1(splat(v8 as u32)); let b = bits(&v0); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
		v11 = iota(cx.lid0 % 32);
		v13 = cge_r(v11, splat(v8 as u32));
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v13);
		v17 = bsl_r(v15, v7, bsl_r(v14, v10, v9));
		v19 = cge_r(a1, splat(v8 as u32));
		v20 = and_r(v0, v19);
		v22 = bsl_r(v20, add_r(v7, v17), v7);
		v23 = any(&v0);
		if v23 {
			v25 = v8.wrapping_shl(1u32 as u32);
			if v23 {
				if ((v25 < 8u32)) {
					(v7, v8, v9) = (v22, v25, v17);
					continue 'l1;
				} else {
					return v22;
				}
			} else {
				return v22;
			}
		} else {
			return v22;
		}
	}
}

/// `rr_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9fd48f06389622d3(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v7: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v26: R<1>;
	let mut v49: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v7 = 0u32;
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(32u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = i3b13a440ccf36fb0(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v12, v13, v14, a1);
	(v17, v18, v19, v20, v21) = (v0, v15, splat(v7 as u32), splat(v7 as u32), v4);
	'l1: loop {
		'b6: {
			v22 = any(&v17);
			if v22 {
				v30 = cne_r(v18, splat(4294967295u32 as u32));
				v31 = and_r(v17, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i65b1b5fb56c21e39(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v31, a0, v18);
					v39 = bsl_r(v31, R(core::array::from_fn(|r| vshlq_u32(and_r(v35, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v19);
					v41 = ceq_r(v39, splat(a2 as u32));
					v42 = and_r(v31, v41);
					v43 = bsl_r(v42, v18, v20);
					v44 = orr_r(v21, v42);
					v45 = bic_r(v31, v44);
					v46 = any(&v45);
					if v46 {
						v49 = ic82071cbf6fe386e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v45, a0, a1, v18);
						(v17, v18, v19, v20, v21) = (v45, v49, v39, v43, v44);
						continue 'l1;
					} else {
						(v24, v25) = (v44, v43);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v0, v24);
		return bsl_r(v26, splat(4294967295u32 as u32), v25);
	}
}

/// `wave_seed_seed_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia01d593055379772(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v16: R<1>;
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
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: u32;
	let mut v140: R<1>;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v148: u32;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v173: u32;
	let mut v177: u32;
	let mut v178: R<1>;
	let mut v180: u32;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v187: u32;
	let mut v225: u32;
	let mut v232: R<1>;
	let mut v236: R<1>;
	let mut v240: R<1>;
	let mut v191: u32;
	let mut v194: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v216: R<1>;
	let mut v214: R<1>;
	let mut v226: u32;
	let mut v227: R<1>;
	let mut v259: R<1>;
	let mut v195: R<1>;
	let mut v197: u32;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v251: u32;
	v16 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v16, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v16, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v16, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v16, v99);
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
		v110 = and_r(v16, v109);
		v111 = bic_r(v16, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v124 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v124);
				v127 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v127);
				v130 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v130);
				v133 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v134 = v131.wrapping_add(324u64);
				v135 = (((v134 as u64)) as *const u32).read_unaligned();
				v136 = (((v134 as u64)) as *const u32).read_unaligned();
				v140 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v136 as u32), v92), splat(0u32 as u32))));
				if ((v133 == 0u32)) {
					v145 = (((v125.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
					v146 = bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v145 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					v148 = (((v125.wrapping_add(504u64) as u64)) as *const u32).read_unaligned();
					v150 = add_r(splat(v148 as u32), mul_r(splat(4u32 as u32), v146));
					v153 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v150), 1);
					v154 = bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v145 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					(v158, v159, v160) = (v153, v154, splat(0u32 as u32));
					break 'b13;
				} else {
					if ((v133 == 1u32)) {
						v163 = (((v125.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
						v165 = add_r(splat(v163 as u32), mul_r(splat(4u32 as u32), v92));
						v168 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v165), 1);
						(v158, v159, v160) = (v168, splat(0u32 as u32), splat(0u32 as u32));
						break 'b13;
					} else {
						if ((v133 == 2u32)) {
							'b30: {
								v173 = (((v128.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v173 == 1u32)) {
									v191 = (((v125.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
									v194 = v191;
									break 'b30;
								} else {
									v194 = 0u32;
									break 'b30;
								}
							}
							v195 = add_r(splat(v194 as u32), v92);
							v197 = (((v125.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
							v199 = add_r(splat(v197 as u32), mul_r(splat(4u32 as u32), v195));
							v202 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v199), 1);
							(v158, v159, v160) = (v202, splat(0u32 as u32), splat(0u32 as u32));
							break 'b13;
						} else {
							'b31: {
								v177 = (((v125.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
								v178 = bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v177 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
								v180 = (((v125.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
								v182 = add_r(splat(v180 as u32), mul_r(splat(4u32 as u32), v178));
								v185 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v182), 1);
								v187 = (((v128.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v187 != 0u32)) {
									v205 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v206 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v205);
									v209 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v177 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
									v212 = ld_u32((0u64.wrapping_add((v206 as u64))) as *const u8, ix_on(v111, v209), 1);
									v216 = v212;
									break 'b31;
								} else {
									v214 = bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v177 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
									v216 = v214;
									break 'b31;
								}
							}
							v220 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v216), splat(1u32 as u32))));
							v223 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v111, v220), 1);
							(v158, v159, v160) = (v185, v216, v223);
							break 'b13;
						}
					}
				}
			}
			'b22: {
				if v112 {
					if ((0u32 < v135)) {
						v225 = 0u32;
						'l27: loop {
							v226 = 4u32.wrapping_mul(v225);
							v227 = add_r(v140, splat(v226 as u32));
							{ let i = words1(v227); stj_u32(v111, splat(0u32 as u32), |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v112 {
								v251 = v225.wrapping_add(1u32);
								if v112 {
									if ((v251 < v135)) {
										v225 = v251;
										continue 'l27;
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
			v232 = add_r(v140, splat(0u32 as u32));
			{ let i = words1(v232); stj_u32(v111, v158, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v236 = add_r(v140, splat(4u32 as u32));
			{ let i = words1(v236); stj_u32(v111, v159, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v240 = add_r(v140, splat(8u32 as u32));
			{ let i = words1(v240); stj_u32(v111, splat(1u32 as u32), |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			if ((v135 > 4u32)) {
				v259 = add_r(v140, splat(16u32 as u32));
				{ let i = words1(v259); stj_u32(v111, v160, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `order_open_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia067dd8f86386883(cx: Cx) {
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
	ic81a21d8fcaedb40(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0f1f01f3138a80d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v40: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v156: R<1>;
	let mut v160: R<1>;
	let mut v162: R<2>;
	let mut v164: u64;
	let mut v166: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v176: u32;
	let mut v186: u32;
	let mut v190: R<1>;
	v10 = k;
	v40 = 0u32;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(50688);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v10, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v10, v101);
		v103 = bic_r(v10, v102);
		v104 = any(&v103);
		if v104 {
			'b14: {
				v115 = fla((cx.fp as u64).wrapping_add(26624), 4);
				{ let i = words1(iota(0)); stj_u32(v103, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(26624)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v117 = fla((cx.fp as u64).wrapping_add(19968), 200);
				v118 = fla((cx.fp as u64).wrapping_add(26368), 4);
				v119 = i984d9c23b66beba6(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v56, v70, v73, v84, v117, v118);
				v120 = fla((cx.fp as u64).wrapping_add(27136), 136);
				zrob((cx.fp as u64).wrapping_add(27136), &v103, 136);
				zro(at((cx.fp as u64).wrapping_add(27136), iota(0), 136), &v103, 32);
				{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(27136)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v124 = fla((cx.fp as u64).wrapping_add(27168), 136);
				zro(at((cx.fp as u64).wrapping_add(27168), iota(0), 136), &v103, 32);
				{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(27168)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v127 = fla((cx.fp as u64).wrapping_add(27200), 136);
				zro(at((cx.fp as u64).wrapping_add(27200), iota(0), 136), &v103, 64);
				{ let i = words1(iota(0)); stj_u64(v103, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(27200)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v130 = fla((cx.fp as u64).wrapping_add(27264), 136);
				{ let i = words1(iota(0)); stj_u8(v103, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(27264)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v132 = fla((cx.fp as u64).wrapping_add(27268), 136);
				{ let i = words1(iota(0)); stj_u32(v103, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(27268)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v134 = if2ef9219252f3098(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v117, v120, v119, v115);
				v136 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v56, v136);
				v138 = (cx.fp as u64).wrapping_add(33792);
				core::ptr::copy((v56 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
				v140 = (((v73 as u64)) as *const u64).read_unaligned();
				v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v103, v138, ((v140 as u32)));
				v144 = (((v70.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v56, v144);
				v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v148 = (v147 as u32);
				if v104 {
					(v151, v152) = (splat(v40 as u32), 0u32);
					'l13: loop {
						v156 = bsl_r(v103, splat(400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32))) as u32), v151);
						v160 = add_r(v156, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v84), splat(v152 as u32))));
						v162 = add64(splat64(v137 as u64), cat_w(v160, R([vdupq_n_u32(0); 1])));
						v164 = ((v152 as u64)).wrapping_mul(4u64);
						v166 = ld_u32(((cx.fp as u64).wrapping_add(27136).wrapping_add((v164 as u64))) as *const u8, iota(0), 136);
						{ let i = words1(v160); stj_u32(v103, v166, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v104 {
							v176 = v152.wrapping_add(1u32);
							if v104 {
								if ((v176 < 8u32)) {
									(v151, v152) = (v156, v176);
									continue 'l13;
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
				} else {
					break 'b14;
				}
			}
			v170 = cne_r(v134, splat(4294967295u32 as u32));
			v171 = and_r(v103, v170);
			v172 = any(&v171);
			if v172 {
				v186 = 400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
				v190 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v84), splat(0u32 as u32))));
				{ let i = words1(v190); stj_u32(v171, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ukl_tg_exclusive_sum`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia101bfe899893894(cx: Cx, k: R<1>, a0: R<1>, a1: R<1>, a2: u32, a3: u64) {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v107: u32;
	let mut v82: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v91: R<2>;
	let mut v95: u32;
	let mut v98: u32;
	let mut v99: u32;
	let mut v102: u64;
	let mut v103: u32;
	let mut v105: u32;
	let mut v118: u32;
	v1 = k;
	v10 = and_r(a1, splat(7));
	v11 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v12 = a2.checked_div(8u32).unwrap_or(0);
	if ((v12 <= 1u32)) {
		v15 = fla((cx.fp as u64).wrapping_add(2048), 4);
		{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v17 = i9fa451395d682382(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, v10);
		v18 = { let v = words1(v17); let l = words1(splat(7u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
		{ let i = words1(iota(0)); stj_u32(v1, v18, |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v20 = fla((cx.fp as u64).wrapping_add(1792), 8);
		{ let i = words1(iota(0)); stj_u32(v1, sub_r(v17, a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v23 = fla((cx.fp as u64).wrapping_add(1796), 8);
		v24 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(8 * r))));
		{ let i = words1(iota(0)); stj_u32(v1, v24, |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v26 = fla((cx.fp as u64).wrapping_add(3072), 8);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	} else {
		'b5: {
			v29 = fla((cx.fp as u64).wrapping_add(2048), 4);
			v30 = i9fa451395d682382(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, a0, v10);
			{ let i = words1(iota(0)); stj_u32(v1, v30, |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v33 = ceq_r(v10, splat(7u32 as u32));
			v34 = and_r(v1, v33);
			v35 = any(&v34);
			if v35 {
				v39 = add64(splat64(a3 as u64), mul64(cat_w(v11, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v40 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(8 * r))));
				{ let i = words1(v11); stj_u32(v34, v40, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			if ((v12 <= 8u32)) {
				v48 = clt_r(v10, splat(v12 as u32));
				v49 = and_r(v1, v48);
				v50 = bic_r(v1, v48);
				v54 = ld_u32(base_on(&v49, 0u64.wrapping_add((a3 as u64))), ix_on(v49, v10), 4);
				v55 = bsl_r(v50, splat(0u32 as u32), v54);
				v56 = i9fa451395d682382(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v55, v10);
				v57 = fla((cx.fp as u64).wrapping_add(1792), 8);
				v58 = sub_r(v56, v55);
				v60 = { let v = words1(v58); let l = words1(and_r(v11, splat(7u32 as u32))); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v61 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(8 * r))));
				{ let i = words1(iota(0)); stj_u32(v1, sub_r(add_r(v60, v61), a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v65 = fla((cx.fp as u64).wrapping_add(1796), 8);
				v66 = { let v = words1(v56); let l = words1(splat(7u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				{ let i = words1(iota(0)); stj_u32(v1, v66, |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				break 'b8;
			} else {
				'b13: {
					v70 = ceq_r(a1, splat(0u32 as u32));
					v71 = and_r(v1, v70);
					v72 = any(&v71);
					if v72 {
						'b16: {
							if v72 {
								if ((0u32 < v12)) {
									(v98, v99) = (0u32, 0u32);
									'l17: loop {
										v102 = a3.wrapping_add((((v98 as u64)).wrapping_mul(4u64)));
										v103 = (((v102 as u64)) as *const u32).read_unaligned();
										(((v102 as u64)) as *mut u32).write_unaligned(v99);
										v105 = v99.wrapping_add(v103);
										if v72 {
											v118 = v98.wrapping_add(1u32);
											if v72 {
												if ((v118 < v12)) {
													(v98, v99) = (v118, v105);
													continue 'l17;
												} else {
													v107 = v105;
													break 'b16;
												}
											} else {
												v107 = v105;
												break 'b16;
											}
										} else {
											v107 = v105;
											break 'b16;
										}
									}
								} else {
									v107 = 0u32;
									break 'b16;
								}
							} else {
								v107 = 0u32;
								break 'b16;
							}
						}
						(((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v107);
						break 'b13;
					} else {
						break 'b13;
					}
				}
				v82 = fla((cx.fp as u64).wrapping_add(1792), 8);
				v86 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v1, v11), 4);
				v87 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(8 * r))));
				{ let i = words1(iota(0)); stj_u32(v1, sub_r(add_r(v86, v87), a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v91 = fla((cx.fp as u64).wrapping_add(1796), 8);
				v95 = (((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v1, splat(v95 as u32), |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				break 'b8;
			}
		}
		v75 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v76 = fla((cx.fp as u64).wrapping_add(3072), 8);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	}
}

/// `consolidate_encplan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia159a2772f81d20d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = iba197da1963cd0e3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `probe_of2`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia16845c7efec15ba(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>, a4: u32, a5: R<2>) {
	let mut v1: R<1>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	v1 = k;
	v9 = fla((cx.fp as u64).wrapping_add(6912), 352);
	v10 = (cx.fp as u64).wrapping_add(18176);
	if5c6d3a17e84a30d(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v1, a0, a1);
	v12 = (cx.fp as u64).wrapping_add(58368);
	core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 352);
	cpy(at((cx.fp as u64).wrapping_add(6912), iota(0), 352), [(v10 as u64); 8], &v1, 352);
	v15 = fla((cx.fp as u64).wrapping_add(7212), 352);
	{ let i = words1(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(7212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(7192), 352);
	v18 = (a2 as u64);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(((v18 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(7176), 352);
	{ let i = words1(iota(0)); stj_u64(v1, a3, |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(7184), 352);
	{ let i = words1(iota(0)); stj_u64(v1, a5, |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(29696), 352);
	cpyb((cx.fp as u64).wrapping_add(29696), (cx.fp as u64).wrapping_add(6912), &v1, 352);
	return ;
}

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1d0cf4c8e10a152(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32) {
	let mut v2: R<1>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: R<1>;
	let mut v77: R<2>;
	'b3: {
		v2 = k;
		v29 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v41 = clt_r(a1, splat(v29 as u32));
		v42 = bic_r(v2, v41);
		v45 = clt_r(a1, splat(v29.wrapping_add(v31) as u32));
		v46 = bic_r(v42, v45);
		v48 = bsl_r(v42, bsl_r(v46, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v49 = any(&v42);
		if v49 {
			v51 = sub_r(a1, splat(v29 as u32));
			v54 = bsl_r(v42, bsl_r(v46, sub_r(v51, splat(v31 as u32)), v51), splat(0u32 as u32));
			v57 = v54;
			break 'b3;
		} else {
			v57 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v58 = (v33 == 2u32);
		if v58 {
			v60 = a3.wrapping_shl(12u32 as u32);
			v63 = v60;
			break 'b6;
		} else {
			v63 = 0u32;
			break 'b6;
		}
	}
	'b11: {
		if v58 {
			v65 = v35.wrapping_sub(v63);
			if ((4096u32 < v65)) {
				v69 = 4096u32;
				break 'b11;
			} else {
				v69 = v65;
				break 'b11;
			}
		} else {
			v69 = v35;
			break 'b11;
		}
	}
	v70 = v63.checked_div(128u32).unwrap_or(0);
	v76 = add_r(splat(v37 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v39 as u32)), splat(v70 as u32)), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
	v77 = fla((cx.fp as u64).wrapping_add(5120), 32);
	{ let i = words1(iota(0)); stj_u32(v2, v48, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(a2 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, v57, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(v63 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(v69 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, v76, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	return ;
}

/// `clif_f16_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1fd564afa0a4b79(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v13: u32;
	'b3: {
		v0 = k;
		v7 = ib4c7bb1b491ed583(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
		if ((v7 > 1u32)) {
			v10 = a3.wrapping_add(1u32);
			v13 = v10;
			break 'b3;
		} else {
			v13 = 4294967295u32;
			break 'b3;
		}
	}
	return v13;
}

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia218468d849ca8f2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v14: R<1>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v122: R<1>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v143: u32;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v182: u64;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v212: u32;
	let mut v213: u64;
	let mut v215: R<1>;
	let mut v216: u64;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v210: bool;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v253: u32;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v228: R<1>;
	let mut v230: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v243: u32;
	let mut v247: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v286: u32;
	let mut v290: R<1>;
	v14 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64).wrapping_add(7936);
	v66 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v14, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v14, v110);
		v112 = bic_r(v14, v111);
		v113 = any(&v112);
		if v113 {
			v125 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v126 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, v125);
			v128 = (((v79.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, v128);
			v131 = (((v79.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, v131);
			v134 = (((v79.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v135 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, v134);
			v137 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, v137);
			v140 = (((v79.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, v140);
			v142 = v138.wrapping_add(324u64);
			v143 = (((v142 as u64)) as *const u32).read_unaligned();
			v147 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v143 as u32), v93), splat(3u32 as u32))));
			v150 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v112, v147), 1);
			v152 = cne_r(v150, splat(1610612737u32 as u32));
			v153 = and_r(v112, v152);
			v154 = orr_r(v111, v153);
			v155 = bic_r(v112, v154);
			v156 = any(&v155);
			if v156 {
				'b17: {
					v159 = (((v82 as u64)) as *const u32).read_unaligned();
					v161 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v162 = (((v142 as u64)) as *const u32).read_unaligned();
					v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v162 as u32), v93), splat(0u32 as u32))));
					v169 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v155, v166), 1);
					v170 = i6266100bcb3cfb0c(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v126, v169, v159);
					v171 = ifd57abcf92016461(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v126, v135, v138, v93, v159);
					v172 = i0ae5c43ea8fa3299(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v126, v135, v138, v93, v159, v161);
					v173 = (cx.fp as u64).wrapping_add(22784);
					v174 = v79.wrapping_add(56u64);
					v175 = (((v174 as u64)) as *const u32).read_unaligned();
					v176 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v65, v175);
					v178 = (((v79.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v179 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v65, v178);
					v180 = (cx.fp as u64).wrapping_add(24320);
					i16afd95ad9d3b1fa(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v79, v176, v179, 5u32, v161, 2u32);
					v182 = (cx.fp as u64).wrapping_add(30208);
					core::ptr::copy((v182 as u64) as *const u8, (v180 as u64) as *mut u8, 48);
					core::ptr::copy((v180 as u64) as *const u8, (v173 as u64) as *mut u8, 48);
					v186 = cne_r(v171, splat(4294967295u32 as u32));
					v187 = and_r(v155, v186);
					v188 = bic_r(v155, v186);
					v189 = any(&v187);
					if v189 {
						'b18: {
							v192 = id81a1b7e192f9da5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v187, v65, v126, v129, v132, v135, v173, v138, v141, v93, v170, v172, v159, v161);
							v193 = i5e81efd4f100206d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v187, v65, v126, v129, v132, v135, v173, v138, v93, v170, v171);
							v194 = mul_r(splat(4u32 as u32), v192);
							v197 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v194, splat(1u32 as u32))));
							v200 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v187, v197), 1);
							v203 = add64(v193, sx64(v200));
							v205 = lt64s(v203, splat64((0i64 as i64) as u64));
							v206 = and_r(v187, v205);
							v207 = any(&v206);
							if v207 {
								v212 = (((v174 as u64)) as *const u32).read_unaligned();
								v213 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v206, v65, v212);
								{ let a = [(v213.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v206); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
								v216 = v90.wrapping_add(360u64);
								(((v216 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
								v219 = orr_r(v154, v206);
								v222 = v219;
								break 'b18;
							} else {
								v222 = v154;
								break 'b18;
							}
						}
						v223 = bic_r(v187, v222);
						v224 = any(&v223);
						if v224 {
							v228 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v194, splat(2u32 as u32))));
							v230 = add64(splat64(v141 as u64), cat_w(v228, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v228); stj_u32(v223, (lo::<1, 2>(v193)), |j| ((0u64.wrapping_add((v141 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v233 = eq64(v193, splat64((0i64 as i64) as u64));
							v234 = eq64(v203, splat64((0i64 as i64) as u64));
							v235 = and_r(v233, splat(1));
							v238 = ceq_r(v235, and_r(v234, splat(1)));
							v239 = and_r(v223, v238);
							v240 = any(&v239);
							if v240 {
								v243 = (((v142 as u64)) as *const u32).read_unaligned();
								v247 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v243 as u32), v93), splat(3u32 as u32))));
								{ let i = words1(v247); stj_u32(v239, splat(1879048190u32 as u32), |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b17;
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
				v210 = any(&v188);
				if v210 {
					'b27: {
						v253 = (((v142 as u64)) as *const u32).read_unaligned();
						v257 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v253 as u32), v93), splat(2u32 as u32))));
						v260 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v188, v257), 1);
						v262 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v260.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v263 = v262;
						v264 = and_r(v188, v263);
						v265 = any(&v264);
						if v265 {
							v268 = icd6ecb6b4d7be6d4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v264, v126, v135, v138, v93, v159);
							v270 = bsl_r(v264, cne_r(v268, splat(4294967295u32 as u32)), v262);
							v273 = v270;
							break 'b27;
						} else {
							v273 = v262;
							break 'b27;
						}
					}
					v274 = v273;
					v275 = and_r(v188, v274);
					v276 = any(&v275);
					if v276 {
						v279 = id81a1b7e192f9da5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v275, v65, v126, v129, v132, v135, v173, v138, v141, v93, v170, and_r(v172, splat(2147483647u32 as u32)), v159, v161);
						v281 = cne_r(v279, splat(4294967295u32 as u32));
						v282 = and_r(v275, v281);
						v283 = any(&v282);
						if v283 {
							v286 = (((v142 as u64)) as *const u32).read_unaligned();
							v290 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v286 as u32), v93), splat(3u32 as u32))));
							{ let i = words1(v290); stj_u32(v282, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
		} else {
			return ;
		}
	}
}

/// `wv_index`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia24191554d0d3c1b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = add64(a0, splat64(8u64 as u64));
	v11 = lda_u64(v10, v1);
	v12 = add64(a0, splat64(32u64 as u64));
	v13 = lda_u64(v10, v1);
	v14 = i48bb9a365e50e7d7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v11, v12, v13, a1);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = if11e1822f176a64a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, v17);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = ia311d12dacf9d2cc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, a1, v17);
						(v16, v17, v18, v19) = (v34, v47, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `names_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2512456212977b2(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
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
		v8 = i65b1b5fb56c21e39(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla((cx.fp as u64).wrapping_add(768), 56);
		v11 = fla((cx.fp as u64).wrapping_add(2560), 24);
		i3a29c884df4335d5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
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
					v42 = i1bf2e92045ed7334(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v29, a0, a1);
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
	v37 = if737d33dba029b5b(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, splat64(a0 as u64), a1, add64(v10, splat64(24u64 as u64)));
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v37, splat(1)), |j| (((cx.fp as u64).wrapping_add(818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(3584), 56);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

