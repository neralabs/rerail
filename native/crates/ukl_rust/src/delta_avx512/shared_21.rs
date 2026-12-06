//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `clif_col_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b0603858af6afd5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v68: R<1>;
	'b3: {
		v3 = k;
		v16 = (l64(a0)[first(&v3) & 15] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v24 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v3);
			v25 = cat_w(a3, R([vdupq_n_u32(0); 1]));
			v27 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
			v29 = add64(shrv64(v25, and_r(lo::<1, 2>(v27), splat(63))), splat64(1u64 as u64));
			v30 = { let w0 = l64(v29); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			v32 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v30)));
			v38 = sub64(v25, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v32, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v27), splat(63))));
			v39 = add_r(a2, v32);
			v41 = add_r(v39, splat(((18446744073709551614u64 as u32)) as u32));
			v42 = and_r(v41, splat(63u32 as u32));
			v45 = lo::<1, 2>(shrv64(v38, and_r(lo::<1, 2>(cat_w(v42, R([vdupq_n_u32(0); 1]))), splat(63))));
			v47 = add_r(R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v45);
			v49 = clt_r(v42, splat(32u32 as u32));
			v50 = bic_r(v3, v49);
			v53 = bsl_r(v50, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v41, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
			v55 = add_r(v53, splat(((18446744073709551615u64 as u32)) as u32));
			v57 = and_r((lo::<1, 2>(v38)), v55);
			v63 = lda_u32(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v47.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v64 = add_r(a1, v63);
			v66 = add_r(v64, mul_r(v57, v24));
			v70 = v66;
			break 'b3;
		} else {
			v68 = i7694a6538bc99593(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v16, a1, a2, a3);
			v70 = v68;
			break 'b3;
		}
	}
	return v70;
}

/// `merge_sort_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b31ef1d9431de32(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i8197c78ead8f08f2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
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

/// `ch_view_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b5ca8318c6832a5(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v27: bool;
	let mut v32: u32;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v46: R<1>;
	let mut v57: R<1>;
	let mut v55: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v63: R<1>;
	let mut v70: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v29: R<1>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v11 = 0u32;
	(v17, v18, v19, v20) = (v1, 0u32, splat(v11 as u32), v6);
	'l1: loop {
		'b4: {
			v24 = a0.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v18)) as u64)));
			v25 = (((base_on(&v17, (v24 as u64)) as u64)) as *const u32).read_unaligned();
			v27 = (((v25 as i64)) != (0i64 as i64));
			if v27 {
				v32 = (((base_on(&v17, (v24 as u64)) as u64)) as *const u32).read_unaligned();
				v35 = bsl_r(v17, eq64(splat64(((v32 as i64)) as u64), a1), splat(if v27 { u32::MAX } else { 0 }));
				v38 = v35;
				break 'b4;
			} else {
				v38 = splat(if v27 { u32::MAX } else { 0 });
				break 'b4;
			}
		}
		'b9: {
			v39 = v38;
			v40 = and_r(v17, v39);
			v41 = any(&v40);
			if v41 {
				'b10: {
					if ((v18 == 0u32)) {
						v57 = splat(5u32 as u32);
						break 'b10;
					} else {
						'b15: {
							v55 = (v18 == 2u32);
							if v55 {
								v65 = splat(if v55 { u32::MAX } else { 0 });
								break 'b15;
							} else {
								v63 = bsl_r(v40, splat(if ((v18 == 3u32)) { u32::MAX } else { 0 }), splat(if v55 { u32::MAX } else { 0 }));
								v65 = v63;
								break 'b15;
							}
						}
						v66 = v65;
						v67 = bic_r(v40, v66);
						v68 = bsl_r(v67, splat(3u32 as u32), splat(4u32 as u32));
						v57 = v68;
						break 'b10;
					}
				}
				v59 = bsl_r(v40, ceq_r(v57, a2), v38);
				v46 = v59;
				break 'b9;
			} else {
				v46 = v38;
				break 'b9;
			}
		}
		'b18: {
			v47 = v46;
			v48 = and_r(v17, v47);
			v49 = bsl_r(v48, splat(v18 as u32), v19);
			v50 = orr_r(v20, v48);
			v51 = bic_r(v17, v50);
			v52 = any(&v51);
			if v52 {
				v70 = v18.wrapping_add(1u32);
				if v52 {
					if ((v70 < 7u32)) {
						(v17, v18, v19, v20) = (v51, v70, v49, v50);
						continue 'l1;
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
		v29 = bic_r(v1, v50);
		return bsl_r(v29, splat(4294967295u32 as u32), v49);
	}
}

/// `order_seal_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b7f7f85cc860085(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v124: u32;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v5, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v5, v95);
		v97 = bic_r(v5, v96);
		v98 = any(&v97);
		if v98 {
			v109 = fla((cx.fp as u64).wrapping_add(24576), 144);
			ibcd45bf2b2cbe07a(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v97, v50, v64, v67);
			v111 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v97, 144);
			v114 = ld_u32(((cx.fp as u64).wrapping_add(24576).wrapping_add(116u64)) as *const u8, iota(0), 144);
			v116 = ld_u32(((cx.fp as u64).wrapping_add(24576).wrapping_add(128u64)) as *const u8, iota(0), 144);
			v118 = (((v64.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v119 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v97, v50, v118);
			v120 = v119.wrapping_add(352u64);
			(((v120 as u64)) as *mut u64).write_unaligned((l64(cat_w(sub_r(v116, splat(384u32 as u32)), R([vdupq_n_u32(0); 1])))[last(&v97)] as u64));
			v124 = (((cx.fp as u64).wrapping_add(24576).wrapping_add(116u64).wrapping_add(first(&v97) as u64 * 144)) as *const u32).read_unaligned();
			ie74f866316a18164(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v97, v119, v124);
			return ;
		} else {
			return ;
		}
	}
}

/// `k0_args`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b925d5bdd7ec6c7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v32: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: i64;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v17 = add64(a0, splat64(8u64 as u64));
	v18 = lda_u64(v17, v0);
	v19 = add64(a0, splat64(40u64 as u64));
	v20 = lda_u64(v17, v0);
	v21 = i11c7a65a345bdbb8(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v18, v19, v20, a4);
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
						v41 = i1f80888bc75805c1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v37, a0, v24);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = lda_u64(add64(a0, splat64(176u64 as u64)), v46);
							v52 = cat_w(a2, R([vdupq_n_u32(0); 1]));
							v53 = sx64(a3);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							i397f77a5a1bfdbe7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a1, 2u32, v51, v52, v53, splat64(v54 as u64), v57, cat_w(v24, R([vdupq_n_u32(0); 1])));
							v60 = if67406113319e289(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a0, a1, v24, a5);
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
						v74 = lda_u64(v17, v71);
						v75 = lda_u64(v17, v71);
						v76 = i97979435d9041535(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v71, v74, v19, v75, v24);
						v77 = lda_u64(v17, v71);
						v78 = lda_u64(v17, v71);
						v79 = i97979435d9041535(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v71, v77, v19, v78, a4);
						v81 = clt_r(v76, v79);
						v82 = bic_r(v71, v81);
						v83 = bsl_r(v82, splat(4294967295u32 as u32), v76);
						(v23, v24, v25, v26, v27) = (v71, v83, v68, v69, v70);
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

/// `rl_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b9f42a83c9e7232(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v18: R<1>;
	let mut v44: u64;
	let mut v45: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v51: u32;
	let mut v54: u32;
	'b5: {
		v1 = k;
		v11 = ceq_r(a1, splat(0u32 as u32));
		v12 = and_r(v1, v11);
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b8: {
				if v14 {
					v44 = a0.wrapping_add(320u64);
					v45 = (((v44 as u64)) as *const u32).read_unaligned();
					if ((0u32 < v45)) {
						(v20, v21, v22, v23) = (v13, 0u32, splat(4294967295u32 as u32), v12);
						'l9: loop {
							v30 = (((base_on(&v20, (a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v32 = ceq_r(splat(v30 as u32), a1);
							v33 = and_r(v20, v32);
							v34 = bsl_r(v33, splat(v21 as u32), v22);
							v35 = orr_r(v23, v33);
							v36 = bic_r(v20, v35);
							v37 = any(&v36);
							if v37 {
								v51 = v21.wrapping_add(1u32);
								if v37 {
									v54 = (((v44 as u64)) as *const u32).read_unaligned();
									if ((v51 < v54)) {
										(v20, v21, v22, v23) = (v36, v51, v34, v35);
										continue 'l9;
									} else {
										(v39, v40) = (v35, v34);
										break 'b8;
									}
								} else {
									(v39, v40) = (v35, v34);
									break 'b8;
								}
							} else {
								(v39, v40) = (v35, v34);
								break 'b8;
							}
						}
					} else {
						(v39, v40) = (v12, splat(4294967295u32 as u32));
						break 'b8;
					}
				} else {
					(v39, v40) = (v12, splat(4294967295u32 as u32));
					break 'b8;
				}
			}
			v41 = bic_r(v13, v39);
			v42 = bsl_r(v41, splat(4294967295u32 as u32), v40);
			v18 = v42;
			break 'b5;
		} else {
			v18 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v18;
}

/// `phase_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3beffd8715779e0d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: R<2>, a4: u32, a5: u64) {
	let mut v13: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v53: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v104: u64;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v55: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u64;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v119: u32;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v139: R<2>;
	let mut v140: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v166: R<1>;
	let mut v170: R<1>;
	let mut v172: R<2>;
	let mut v175: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v183: R<2>;
	let mut v187: u64;
	let mut v190: R<1>;
	let mut v191: u32;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v230: u32;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v241: u32;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v260: u64;
	let mut v263: u64;
	let mut v266: u64;
	let mut v271: u32;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v282: u32;
	let mut v290: u32;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v300: R<1>;
	let mut v304: u64;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v310: R<1>;
	let mut v312: R<1>;
	v13 = k;
	v39 = add64(a0, splat64(184u64 as u64));
	v40 = lda_u64(v39, v13);
	v42 = lda_u32(add64(v40, splat64(0u64 as u64)), v13);
	v43 = lda_u64(a1, v13);
	v45 = lda_u32(add64(v43, splat64(0u64 as u64)), v13);
	v46 = lda_u64(a1, v13);
	v48 = lda_u32(add64(v46, splat64(4u64 as u64)), v13);
	v49 = sub_r(v45, v48);
	(v51, v52) = (v13, 0u32);
	'l1: loop {
		'b6: {
			v53 = any(&v51);
			if v53 {
				v97 = clt_r(splat(v52 as u32), v42);
				v98 = and_r(v51, v97);
				v99 = any(&v98);
				if v99 {
					v102 = fla((cx.fp as u64).wrapping_add(14080), 64);
					v104 = ((v52 as u64)).wrapping_mul(4u64);
					v105 = add64(v102, splat64(v104 as u64));
					v106 = lda_u64(v39, v98);
					v110 = lda_u8(add64(v106, splat64(((32u32.wrapping_add(v52) as u64)) as u64)), v98);
					v113 = ceq_r(v110, splat(1u32 as u32));
					v114 = bic_r(v98, v113);
					{ let i = words1(iota(0)); stj_u32(v98, bsl_r(v114, splat(65540u32 as u32), splat(8u32 as u32)), |j| (((cx.fp as u64).wrapping_add(14080).wrapping_add((v104 as u64))).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					if v99 {
						v119 = v52.wrapping_add(1u32);
						(v51, v52) = (v98, v119);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v55 = (cx.fp as u64).wrapping_add(16128);
		core::ptr::write_bytes((v55 as u64) as *mut u8, 0, 24);
		(((v55 as u64)) as *mut u32).write_unaligned(65540u32);
		v58 = (cx.fp as u64).wrapping_add(16132);
		(((v58 as u64)) as *mut u32).write_unaligned(8u32);
		v60 = (cx.fp as u64).wrapping_add(16136);
		(((v60 as u64)) as *mut u32).write_unaligned(4u32);
		v62 = (cx.fp as u64).wrapping_add(16140);
		(((v62 as u64)) as *mut u32).write_unaligned(4u32);
		v64 = (cx.fp as u64).wrapping_add(16144);
		(((v64 as u64)) as *mut u32).write_unaligned(4u32);
		v66 = (cx.fp as u64).wrapping_add(16148);
		(((v66 as u64)) as *mut u32).write_unaligned(4u32);
		v68 = (cx.fp as u64).wrapping_add(16896);
		core::ptr::write_bytes((v68 as u64) as *mut u8, 0, 8);
		(((v68 as u64)) as *mut u32).write_unaligned(65540u32);
		v71 = (cx.fp as u64).wrapping_add(16900);
		(((v71 as u64)) as *mut u32).write_unaligned(4u32);
		v73 = fla((cx.fp as u64).wrapping_add(14080), 64);
		v74 = lda_u64(v39, v13);
		v76 = lda_u8(add64(v74, splat64(48u64 as u64)), v13);
		v77 = v76;
		v78 = (words1(v42)[first(&v13) & 15] as u32);
		v79 = (words1(v77)[first(&v13) & 15] as u32);
		v80 = (words1(v48)[first(&v13) & 15] as u32);
		v81 = i425aa83176118e2a(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v13, a2, a5, 1u32, v73, v78, v79, v80);
		v82 = (words1(v45)[first(&v13) & 15] as u32);
		v83 = ib1e259fde74d00df(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v13, a2, a5, 1u32, v55, 6u32, 0u32, v82);
		v84 = (words1(v49)[first(&v13) & 15] as u32);
		v85 = ib1e259fde74d00df(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v13, a2, a5, 1u32, v68, 2u32, 0u32, v84);
		v86 = ceq_r(v81, splat(4294967295u32 as u32));
		v88 = orr_r(v86, ceq_r(v83, splat(4294967295u32 as u32)));
		v91 = orr_r(v88, ceq_r(v85, splat(4294967295u32 as u32)));
		v92 = and_r(v13, v91);
		v93 = bic_r(v13, v92);
		v94 = any(&v93);
		if v94 {
			'b15: {
				v122 = add64(a0, splat64(208u64 as u64));
				v123 = lda_u32(v122, v93);
				v125 = cne_r(v123, splat(4294967295u32 as u32));
				v126 = and_r(v93, v125);
				v127 = any(&v126);
				if v127 {
					'b16: {
						v130 = lda_u32(v122, v126);
						v131 = fla((cx.fp as u64).wrapping_add(20480), 80);
						v132 = (l64(a0)[first(&v126) & 15] as u64);
						v134 = eq64(a0, splat64(v132 as u64));
						v135 = bic_r(v126, v134);
						v136 = any(&v135);
						if v136 {
							i2916a8746e4c6ca6(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v126, a0, v130);
							v147 = fla((cx.fp as u64).wrapping_add(34816), 80);
							cpyb((cx.fp as u64).wrapping_add(20480), (cx.fp as u64).wrapping_add(34816), &v126, 80);
							break 'b16;
						} else {
							i39d7be5fef05c30c(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v126, v132, v130);
							v151 = fla((cx.fp as u64).wrapping_add(34816), 80);
							cpyb((cx.fp as u64).wrapping_add(20480), (cx.fp as u64).wrapping_add(34816), &v126, 80);
							break 'b16;
						}
					}
					v155 = ld_u32(((cx.fp as u64).wrapping_add(20480).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v156 = lda_u32(v122, v126);
					v157 = lda_u32(v122, v126);
					v158 = idadf84a92e250d3b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v126, a0, v157);
					v160 = lda_u64(add64(v158, splat64(336u64 as u64)), v126);
					v161 = lo::<1, 2>(v160);
					v162 = add_r(v81, splat(8u32 as u32));
					{ let i = words1(v162); stj_u32(v126, v155, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v166 = add_r(v81, splat(208u32 as u32));
					{ let i = words1(v166); stj_u32(v126, v156, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v170 = add_r(v81, splat(144u32 as u32));
					v172 = add64(splat64(a2 as u64), cat_w(v170, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v170); stj_u64(v126, cat_w(v161, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v175 = add_r(v81, splat(4u32 as u32));
					v177 = add64(splat64(a2 as u64), cat_w(v175, R([vdupq_n_u32(0); 1])));
					v178 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v126, v175), 1);
					{ let i = words1(v175); stj_u32(v126, orr_r(v178, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b19: {
				v139 = fla((cx.fp as u64).wrapping_add(17920), 216);
				v140 = (l64(a0)[first(&v93) & 15] as u64);
				v142 = eq64(a0, splat64(v140 as u64));
				v143 = bic_r(v93, v142);
				v144 = any(&v143);
				if v144 {
					id15639531d294f56(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v93, a0);
					v183 = fla((cx.fp as u64).wrapping_add(41984), 216);
					cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(41984), &v93, 216);
					break 'b19;
				} else {
					i75a994a4a26ba549(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v93, v140);
					v187 = (cx.fp as u64).wrapping_add(41984);
					cpy(at((cx.fp as u64).wrapping_add(17920), iota(0), 216), [(v187 as u64); 16], &v93, 216);
					break 'b19;
				}
			}
			'b22: {
				v190 = ld_u32(((cx.fp as u64).wrapping_add(17920)) as *const u8, iota(0), 216);
				v191 = (((cx.fp as u64).wrapping_add(17920).wrapping_add(first(&v93) as u64 * 216)) as *const u32).read_unaligned();
				v192 = i9b82da7b7be09e7b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v93, a2, a5, 1u32, v81, v191, true);
				v193 = ceq_r(v192, R([vdupq_n_u32(0); 1]));
				v194 = v193;
				v195 = bic_r(v93, v194);
				v196 = any(&v195);
				if v196 {
					v198 = i9b82da7b7be09e7b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v195, a2, a5, 1u32, v83, 0u32, false);
					v200 = bsl_r(v195, ceq_r(v198, R([vdupq_n_u32(0); 1])), v193);
					v203 = v200;
					break 'b22;
				} else {
					v203 = v193;
					break 'b22;
				}
			}
			'b25: {
				v204 = v203;
				v205 = bic_r(v93, v204);
				v206 = any(&v205);
				if v206 {
					v208 = i9b82da7b7be09e7b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v205, a2, a5, 1u32, v85, 0u32, false);
					v210 = bsl_r(v205, ceq_r(v208, R([vdupq_n_u32(0); 1])), v203);
					v213 = v210;
					break 'b25;
				} else {
					v213 = v203;
					break 'b25;
				}
			}
			v214 = v213;
			v215 = and_r(v93, v214);
			v216 = orr_r(v92, v215);
			v217 = bic_r(v93, v216);
			v218 = any(&v217);
			if v218 {
				'b30: {
					v220 = lda_u64(v39, v217);
					v222 = lda_u32(add64(v220, splat64(12u64 as u64)), v217);
					v223 = cne_r(v222, splat(0u32 as u32));
					v224 = ceq_r(v223, R([vdupq_n_u32(0); 1]));
					v225 = v224;
					v226 = and_r(v217, v225);
					v227 = any(&v226);
					if v227 {
						v230 = (words1(v48)[first(&v226) & 15] as u32);
						v231 = if2de8252cf7be857(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v226, a2, a5, 1u32, v81, v230);
						v233 = bsl_r(v226, ceq_r(v231, R([vdupq_n_u32(0); 1])), v224);
						v236 = v233;
						break 'b30;
					} else {
						v236 = v224;
						break 'b30;
					}
				}
				'b33: {
					v237 = v236;
					v238 = bic_r(v217, v237);
					v239 = any(&v238);
					if v239 {
						v241 = (words1(v49)[first(&v238) & 15] as u32);
						v242 = if2de8252cf7be857(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v238, a2, a5, 1u32, v85, v241);
						v244 = bsl_r(v238, ceq_r(v242, R([vdupq_n_u32(0); 1])), v236);
						v247 = v244;
						break 'b33;
					} else {
						v247 = v236;
						break 'b33;
					}
				}
				v248 = v247;
				v249 = and_r(v217, v248);
				v250 = orr_r(v216, v249);
				v251 = bic_r(v217, v250);
				v252 = any(&v251);
				if v252 {
					'b39: {
						(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
						(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
						(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
						v260 = a2.wrapping_add(336u64);
						(((v260 as u64)) as *mut u64).write_unaligned((l64(cat_w(v81, R([vdupq_n_u32(0); 1])))[last(&v251)] as u64));
						v263 = a2.wrapping_add(344u64);
						(((v263 as u64)) as *mut u64).write_unaligned((l64(cat_w(v83, R([vdupq_n_u32(0); 1])))[last(&v251)] as u64));
						v266 = a2.wrapping_add(352u64);
						(((v266 as u64)) as *mut u64).write_unaligned((l64(cat_w(v85, R([vdupq_n_u32(0); 1])))[last(&v251)] as u64));
						if v252 {
							v271 = 360u32;
							'l38: loop {
								(((a2.wrapping_add(((v271 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v252 {
									v282 = v271.wrapping_add(4u32);
									if v252 {
										if ((v282 < 432u32)) {
											v271 = v282;
											continue 'l38;
										} else {
											break 'b39;
										}
									} else {
										break 'b39;
									}
								} else {
									break 'b39;
								}
							}
						} else {
							break 'b39;
						}
					}
					'b48: {
						v276 = v223;
						v277 = and_r(v251, v276);
						v278 = any(&v277);
						if v278 {
							v290 = (words1(v48)[first(&v277) & 15] as u32);
							v291 = i93273a3e1bc5324b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v277, a0, a2, v290, a5);
							v293 = ceq_r(v291, splat(4294967295u32 as u32));
							v294 = and_r(v277, v293);
							v295 = orr_r(v250, v294);
							v296 = bic_r(v277, v295);
							v297 = any(&v296);
							if v297 {
								v304 = a2.wrapping_add(392u64);
								(((v304 as u64)) as *mut u64).write_unaligned((l64(cat_w(v291, R([vdupq_n_u32(0); 1])))[last(&v296)] as u64));
								v300 = v295;
								break 'b48;
							} else {
								v300 = v295;
								break 'b48;
							}
						} else {
							v300 = v250;
							break 'b48;
						}
					}
					v301 = bic_r(v251, v300);
					v302 = any(&v301);
					if v302 {
						v310 = lda_u32(add64(a3, splat64(32u64 as u64)), v301);
						v312 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v301, a5, a4, cat_w(v310, R([vdupq_n_u32(0); 1])));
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

/// `choice_const`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c15452bb0c5e081(cx: Cx, k: R<1>, a0: u32, a1: i64) {
	let mut v3: R<1>;
	let mut v17: u64;
	v3 = k;
	v17 = (cx.fp as u64).wrapping_add(2560);
	(((v17.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(a0);
	(((v17.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned(a1);
	(((v17.wrapping_add(32u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v17.wrapping_add(40u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v17.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(1u64);
	(((v17.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(0u64);
	return ;
}

/// `rl_head`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c36ca03f44db9be(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: i32) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v79: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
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
					if ((a3 > (0i64 as i32))) {
						v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v69 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v66), 1);
						v79 = v69;
						break 'b14;
					} else {
						v74 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v77 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v74), 1);
						v79 = v77;
						break 'b14;
					}
				}
				v80 = bsl_r(v57, v79, v56);
				v42 = v80;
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

/// `drop_parts_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c7ebec9dc730799(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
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
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v113 = (((v70.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words1(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `own_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cb964dc67842add(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64, a4: u32) -> bool {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v17: bool;
	let mut v23: bool;
	let mut v28: i64;
	let mut v26: i64;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v44: u64;
	let mut v45: bool;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v54: i32;
	let mut v56: i32;
	let mut v61: i32;
	let mut v58: bool;
	let mut v59: i32;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: bool;
	let mut v70: R<1>;
	let mut v71: bool;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v14 = false;
		v16 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v17 = i185b68c7ec02a4e8(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		if ((!v17)) {
			v23 = false;
			break 'b3;
		} else {
			'b6: {
				if ((v16 == 4294967295u32)) {
					v28 = (0i64 as i64);
					break 'b6;
				} else {
					v26 = i2cde4464c86ad286(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a3, a4, v16);
					v28 = v26;
					break 'b6;
				}
			}
			'b10: {
				if ((a1 != a2)) {
					(v31, v32, v33) = (a1, v10, v14);
					'l9: loop {
						'b13: {
							v34 = (cx.fp as u64).wrapping_add(9472);
							v35 = (cx.fp as u64).wrapping_add(12032);
							ie476e0c9e6f69196(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a0, v31);
							v37 = (cx.fp as u64).wrapping_add(24064);
							core::ptr::copy((v37 as u64) as *const u8, (v35 as u64) as *mut u8, 80);
							core::ptr::copy((v35 as u64) as *const u8, (v34 as u64) as *mut u8, 80);
							v41 = (((v35.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
							v42 = (cx.fp as u64).wrapping_add(15360);
							core::ptr::copy((v34 as u64) as *const u8, (v42 as u64) as *mut u8, 80);
							v44 = (cx.fp as u64).wrapping_add(15424);
							v45 = ((((v44 as u64)) as *const u8).read_unaligned() != 0);
							if v45 {
								v54 = ic47283dc6e982877(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v42, a3, a4);
								v56 = (((v54 < (0i64 as i32))) as i32);
								v61 = v56;
								break 'b13;
							} else {
								v58 = i4607232c822904ff(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v42, v28, a4);
								v59 = (v58 as i32);
								v61 = v59;
								break 'b13;
							}
						}
						'b16: {
							if ((v61 != 0)) {
								v64 = orr_r(v32, v3);
								(v67, v68, v69) = (v64, v31, false);
								break 'b16;
							} else {
								(v67, v68, v69) = (v32, v41, v33);
								break 'b16;
							}
						}
						v70 = bic_r(v3, v67);
						v71 = any(&v70);
						if v71 {
							if ((v68 != a2)) {
								(v31, v32, v33) = (v68, v67, v69);
								continue 'l9;
							} else {
								(v47, v48) = (v67, v69);
								break 'b10;
							}
						} else {
							(v47, v48) = (v67, v69);
							break 'b10;
						}
					}
				} else {
					(v47, v48) = (v10, v14);
					break 'b10;
				}
			}
			v49 = bic_r(v3, v47);
			v50 = if any(&v49) { true } else { v48 };
			v23 = v50;
			break 'b3;
		}
	}
	return v23;
}

/// `wv_map_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cd3db4692e65c6e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>) {
	let mut v2: R<1>;
	let mut v15: R<1>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v60: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v97: u32;
	v2 = k;
	v15 = R([vdupq_n_u32(0); 1]);
	v21 = lda_u64(add64(a2, splat64(8u64 as u64)), v2);
	v23 = lda_u32(add64(v21, splat64(360u64 as u64)), v2);
	v24 = sub_r(v23, splat(1u32 as u32));
	v25 = if1603366bd2f6bf6(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v2, a4, a5, a6);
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
					v43 = add64(v40, cat_w(mul_r(splat(4u32 as u32), v30), R([vdupq_n_u32(0); 1])));
					v44 = a7;
					v45 = and_r(v36, v44);
					v46 = bic_r(v36, v44);
					v47 = any(&v45);
					if v47 {
						'b11: {
							v50 = { let a = l64(v43); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v45); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
							v53 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a4);
							v54 = v53;
							v55 = and_r(v45, v54);
							v56 = any(&v55);
							if v56 {
								v62 = i8f34b8e770ed27d4(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v55, a0, a1, a2, a4, v50, a5, a6);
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
							{ let a = l64(v43); let xs = words1(a8); let ys = [0; 16]; let b = bits(&v68); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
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
						v75 = { let a = l64(v43); let xs = words1(splat(0u32 as u32)); let ys = words1(a8); let b = bits(&v46); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d356a2677e38f8d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v16: R<1>;
	let mut v66: u32;
	let mut v68: u32;
	let mut v69: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v76: u32;
	let mut v80: u32;
	let mut v84: u64;
	let mut v87: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v98: R<1>;
	let mut v103: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v126: R<1>;
	let mut v122: u32;
	let mut v124: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v127: R<1>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: u32;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u64;
	let mut v190: u64;
	let mut v194: u32;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v226: u32;
	let mut v227: u64;
	let mut v229: R<1>;
	let mut v230: u64;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v224: bool;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v267: u32;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v242: R<1>;
	let mut v244: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v257: u32;
	let mut v261: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v299: u32;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v319: R<2>;
	let mut v321: R<1>;
	let mut v324: R<1>;
	let mut v326: R<2>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v344: R<1>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v356: R<1>;
	let mut v358: R<2>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v364: R<1>;
	let mut v366: u32;
	let mut v370: R<1>;
	v16 = k;
	v66 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v69 = (((a3 as u64)) as *const u32).read_unaligned();
	v70 = (cx.fp as u64).wrapping_add(7936);
	v71 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v16, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v73 = (cx.fp as u64).wrapping_add(45568);
	core::ptr::copy((v73 as u64) as *const u8, (v71 as u64) as *mut u8, 176);
	core::ptr::copy((v71 as u64) as *const u8, (v70 as u64) as *mut u8, 176);
	v76 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v16, a5, a3, a27);
	if ((v76 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v80 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v16, a5, a3, v76);
			v84 = a1.wrapping_add((((v76.wrapping_mul(v66) as u64)).wrapping_mul(4u64)));
			v87 = a2.wrapping_add(((v76.wrapping_mul(v68) as u64)));
			v93 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v94 = a4.wrapping_add(v93);
			v95 = a5.wrapping_add(v93);
			v98 = add_r(splat(a27.wrapping_sub(v80).wrapping_mul(16u32) as u32), a28);
			v103 = (((v94.wrapping_add((((0u32.wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v98, splat(v103 as u32));
			v105 = v104;
			v106 = bic_r(v16, v105);
			v107 = any(&v106);
			if v107 {
				'b8: {
					v110 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v111 = (v110 != 0u32);
					if v111 {
						v126 = splat(if v111 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v122 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v124 = bsl_r(v106, splat(if ((v122 != 0u32)) { u32::MAX } else { 0 }), splat(if v111 { u32::MAX } else { 0 }));
						v126 = v124;
						break 'b8;
					}
				}
				v127 = bsl_r(v106, v126, v104);
				v114 = v127;
				break 'b7;
			} else {
				v114 = v104;
				break 'b7;
			}
		}
		v115 = v114;
		v116 = and_r(v16, v115);
		v117 = bic_r(v16, v116);
		v118 = any(&v117);
		if v118 {
			v130 = (((v84.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v131 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v117, v70, v130);
			v133 = (((v84.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v134 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v117, v70, v133);
			v136 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v137 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v117, v70, v136);
			v139 = (((v84.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v140 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v117, v70, v139);
			v142 = (((v84.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v143 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v117, v70, v142);
			v145 = (((v84.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v146 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v117, v70, v145);
			v147 = v143.wrapping_add(324u64);
			v148 = (((v147 as u64)) as *const u32).read_unaligned();
			v152 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v148 as u32), v98), splat(3u32 as u32))));
			v155 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v117, v152), 1);
			v157 = cne_r(v155, splat(1610612737u32 as u32));
			v158 = and_r(v117, v157);
			v159 = orr_r(v116, v158);
			v160 = bic_r(v117, v159);
			v161 = any(&v160);
			if v161 {
				'b17: {
					v164 = (((v87 as u64)) as *const u32).read_unaligned();
					v166 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v167 = (((v147 as u64)) as *const u32).read_unaligned();
					v171 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v167 as u32), v98), splat(0u32 as u32))));
					v174 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v160, v171), 1);
					v175 = i390a73179e845c56(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v160, v131, v174, v164);
					v176 = i9035bf85dba5e272(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v160, v131, v140, v143, v98, v164);
					v177 = iab79d63128ad4b9e(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v160, v131, v140, v143, v98, v164, v166);
					v178 = (cx.fp as u64).wrapping_add(22784);
					v179 = v84.wrapping_add(56u64);
					v180 = (((v179 as u64)) as *const u32).read_unaligned();
					v181 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v160, v70, v180);
					v183 = (((v84.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v184 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v160, v70, v183);
					v186 = (((v84.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v187 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v160, v70, v186);
					v188 = (cx.fp as u64).wrapping_add(24576);
					idaa67baeb7248e54(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v160, v84, v181, v184, 5u32, v166, 2u32, v187);
					v190 = (cx.fp as u64).wrapping_add(32256);
					core::ptr::copy((v190 as u64) as *const u8, (v188 as u64) as *mut u8, 56);
					core::ptr::copy((v188 as u64) as *const u8, (v178 as u64) as *mut u8, 56);
					v194 = (((v188.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v196 = cne_r(v176, splat(4294967295u32 as u32));
					v197 = and_r(v160, v196);
					v198 = bic_r(v160, v196);
					v199 = any(&v197);
					if v199 {
						'b18: {
							v202 = i1cb0eeeaffae2418(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v197, v70, v131, v134, v137, v140, v178, v143, v146, v98, v175, v177, v164, v166);
							v203 = add_r(v175, splat(8u32 as u32));
							v206 = ld_u32((0u64.wrapping_add((v131 as u64))) as *const u8, ix_on(v197, v203), 1);
							v207 = i7729a6ceaa3f053b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v197, v70, v140, v146, v202, v206, v176);
							v208 = mul_r(splat(4u32 as u32), v202);
							v211 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v208, splat(1u32 as u32))));
							v214 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v197, v211), 1);
							v217 = add64(v207, sx64(v214));
							v219 = lt64s(v217, splat64((0i64 as i64) as u64));
							v220 = and_r(v197, v219);
							v221 = any(&v220);
							if v221 {
								v226 = (((v179 as u64)) as *const u32).read_unaligned();
								v227 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v220, v70, v226);
								{ let a = [(v227.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v220); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
								v230 = v95.wrapping_add(360u64);
								(((v230 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
								v233 = orr_r(v159, v220);
								v236 = v233;
								break 'b18;
							} else {
								v236 = v159;
								break 'b18;
							}
						}
						v237 = bic_r(v197, v236);
						v238 = any(&v237);
						if v238 {
							v242 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v208, splat(2u32 as u32))));
							v244 = add64(splat64(v146 as u64), cat_w(v242, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v242); stj_u32(v237, (lo::<1, 2>(v207)), |j| ((0u64.wrapping_add((v146 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v247 = eq64(v207, splat64((0i64 as i64) as u64));
							v248 = eq64(v217, splat64((0i64 as i64) as u64));
							v249 = and_r(v247, splat(1));
							v252 = ceq_r(v249, and_r(v248, splat(1)));
							v253 = and_r(v237, v252);
							v254 = any(&v253);
							if v254 {
								v257 = (((v147 as u64)) as *const u32).read_unaligned();
								v261 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v257 as u32), v98), splat(3u32 as u32))));
								{ let i = words1(v261); stj_u32(v253, splat(1879048190u32 as u32), |j| ((0u64.wrapping_add((v143 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
				v224 = any(&v198);
				if v224 {
					'b27: {
						v267 = (((v147 as u64)) as *const u32).read_unaligned();
						v271 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v267 as u32), v98), splat(2u32 as u32))));
						v274 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v198, v271), 1);
						v276 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v274.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v277 = v276;
						v278 = and_r(v198, v277);
						v279 = any(&v278);
						if v279 {
							v282 = i1cd7acb996fe9116(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v278, v131, v140, v143, v98, v164);
							v284 = bsl_r(v278, cne_r(v282, splat(4294967295u32 as u32)), v276);
							v287 = v284;
							break 'b27;
						} else {
							v287 = v276;
							break 'b27;
						}
					}
					v288 = v287;
					v289 = and_r(v198, v288);
					v290 = any(&v289);
					if v290 {
						'b34: {
							v292 = i1cd7acb996fe9116(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v289, v131, v140, v143, v98, v164);
							v293 = and_r(v177, splat(2147483647u32 as u32));
							v294 = i1cb0eeeaffae2418(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v289, v70, v131, v134, v137, v140, v178, v143, v146, v98, v175, v293, v164, v166);
							v295 = cne_r(v294, splat(4294967295u32 as u32));
							v297 = add_r(splat(v166.wrapping_mul(8u32) as u32), v293);
							v299 = (((v140.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v302 = add_r(add_r(splat(v299 as u32), mul_r(splat(128u32 as u32), v297)), splat(8u32 as u32));
							v305 = ld_u32((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v289, v302), 1);
							v306 = cne_r(v305, splat(0u32 as u32));
							v309 = and_r(v306, splat(if ((v194 != 0u32)) { u32::MAX } else { 0 }));
							v310 = and_r(v289, v309);
							v311 = any(&v310);
							if v311 {
								'b35: {
									v314 = i1cb0eeeaffae2418(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v310, v70, v131, v134, v137, v140, v178, v143, v146, v98, v175, v177, v164, v166);
									v315 = add_r(v175, splat(8u32 as u32));
									v318 = ld_u32((0u64.wrapping_add((v131 as u64))) as *const u8, ix_on(v310, v315), 1);
									v319 = fla((cx.fp as u64).wrapping_add(28672), 176);
									cpy(at((cx.fp as u64).wrapping_add(28672), iota(0), 176), [(v70 as u64); 16], &v310, 176);
									v321 = mul_r(splat(8u32 as u32), v292);
									v324 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v321, splat(2u32 as u32))));
									v326 = add64(splat64(v140 as u64), cat_w(v324, R([vdupq_n_u32(0); 1])));
									v327 = ld_u32((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v310, v324), 1);
									v328 = i516b62683168d85a(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v310, v319, splat64(v146 as u64), v314, v318, v327);
									v332 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v314), splat(2u32 as u32))));
									v335 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v310, v332), 1);
									v337 = cat_w(sub_r(splat(4294967295u32 as u32), v335), R([vdupq_n_u32(0); 1]));
									v338 = ceq_r(v328, splat(4294967295u32 as u32));
									v339 = v338;
									v340 = bic_r(v310, v339);
									v341 = any(&v340);
									if v341 {
										v350 = ld_u32((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v340, v324), 1);
										v353 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v321, splat(1u32 as u32))));
										v356 = ld_u32((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v340, v353), 1);
										v358 = ie59698d03e9e57de(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v340, v70, v350, v328, sub_r(v356, splat(1u32 as u32)));
										v360 = bsl_r(v340, lt64s(v358, v337), v338);
										v363 = v360;
										break 'b35;
									} else {
										v363 = v338;
										break 'b35;
									}
								}
								v364 = bsl_r(v310, v363, splat(if false { u32::MAX } else { 0 }));
								v344 = v364;
								break 'b34;
							} else {
								v344 = splat(if false { u32::MAX } else { 0 });
								break 'b34;
							}
						}
						v346 = orr_r(v295, v344);
						v347 = and_r(v289, v346);
						v348 = any(&v347);
						if v348 {
							v366 = (((v147 as u64)) as *const u32).read_unaligned();
							v370 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v366 as u32), v98), splat(3u32 as u32))));
							{ let i = words1(v370); stj_u32(v347, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v143 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `rr_counted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d89ef01a609a7d8(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u32;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v36: u32;
	let mut v38: bool;
	let mut v41: bool;
	'b3: {
		v0 = k;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u64).read_unaligned();
		v14 = a0.wrapping_add(8u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = a0.wrapping_add(40u64);
		v17 = (((v14 as u64)) as *const u64).read_unaligned();
		v18 = id89d31266a2c5596(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, v15, v16, v17, a1);
		v23 = (((v13.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v18)) as u64))) as u64)) as *const u32).read_unaligned();
		v26 = (!((((v23 & 2147483648u32)) != 0u32)));
		if v26 {
			v28 = (((v12 as u64)) as *const u64).read_unaligned();
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v30 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = id89d31266a2c5596(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, v29, v16, v30, a1);
			v36 = (((v28.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v31)) as u64))) as u64)) as *const u32).read_unaligned();
			v38 = (((v36 & 65535u32)) < 51u32);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v26;
			break 'b3;
		}
	}
	return v41;
}

/// `work_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d8abdb320c73441(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v23: u32;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	v1 = k;
	v23 = (!63u32);
	v26 = add64(a0, splat64(((((623u32 & v23)) as u64)) as u64));
	v29 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v30 = mul_r(splat(4u32 as u32), a1);
	v33 = and_r(add_r(add_r(splat(64u32 as u32), v30), splat(63u32 as u32)), splat(v23 as u32));
	v36 = and_r(add_r(add_r(v33, v30), splat(63u32 as u32)), splat(v23 as u32));
	v39 = and_r(add_r(add_r(v36, v30), splat(63u32 as u32)), splat(v23 as u32));
	v41 = mul_r(splat(4u32 as u32), add_r(v29, splat(1u32 as u32)));
	v44 = and_r(add_r(add_r(v39, v41), splat(63u32 as u32)), splat(v23 as u32));
	v47 = and_r(add_r(add_r(v44, v41), splat(63u32 as u32)), splat(v23 as u32));
	v50 = and_r(add_r(add_r(v47, v30), splat(63u32 as u32)), splat(v23 as u32));
	v53 = and_r(add_r(add_r(v50, v30), splat(63u32 as u32)), splat(v23 as u32));
	v56 = and_r(add_r(add_r(v53, v30), splat(63u32 as u32)), splat(v23 as u32));
	v58 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v61 = and_r(add_r(add_r(v56, v58), splat(63u32 as u32)), splat(v23 as u32));
	v64 = and_r(add_r(add_r(v61, v30), splat(63u32 as u32)), splat(v23 as u32));
	v67 = and_r(add_r(add_r(v64, v58), splat(63u32 as u32)), splat(v23 as u32));
	v68 = fla((cx.fp as u64).wrapping_add(3072), 64);
	{ let i = words1(iota(0)); stj_u64(v1, v26, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, a1, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v29, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v33, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v36, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v39, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v44, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v47, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v50, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v53, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v56, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v61, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v64, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v67, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	return ;
}

/// `wv_proposed`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3db7556490a976f2(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: u64;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v150: R<2>;
	let mut v151: u64;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v148: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v173: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v175: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v176: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<1>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v231: u64;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: u64;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: u64;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: u64;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: u64;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v259: R<2>;
	let mut v263: R<2>;
	let mut v271: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	'b3: {
		v2 = k;
		v22 = 0u32;
		v24 = add64(a0, splat64(184u64 as u64));
		v25 = lda_u64(v24, v2);
		v26 = add64(a0, splat64(176u64 as u64));
		v27 = lda_u64(v26, v2);
		v31 = lda_u32(add64(v27, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v32 = i66332c11ea42863d(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v2, v25, v31);
		v33 = lda_u64(v26, v2);
		v37 = lda_u32(add64(v33, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v39 = and_r(R(core::array::from_fn(|r| vshlq_u32(v37.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v40 = fla((cx.fp as u64).wrapping_add(11008), 288);
		v41 = lda_u64(v26, v2);
		v42 = lda_u64(v24, v2);
		v43 = add64(a0, splat64(192u64 as u64));
		v44 = lda_u64(v43, v2);
		v45 = add64(a0, splat64(200u64 as u64));
		v46 = lda_u32(v45, v2);
		v47 = add64(a0, splat64(208u64 as u64));
		v48 = lda_u64(v26, v2);
		v50 = cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]));
		v52 = lda_u32(add64(v48, v50), v2);
		v53 = fla((cx.fp as u64).wrapping_add(20224), 288);
		v54 = (l64(a0)[first(&v2) & 15] as u64);
		v56 = eq64(a0, splat64(v54 as u64));
		v57 = bic_r(v2, v56);
		v58 = (l64(v41)[first(&v2) & 15] as u64);
		v60 = eq64(v41, splat64(v58 as u64));
		v61 = bic_r(v2, v60);
		v62 = orr_r(v57, v61);
		v63 = (l64(v42)[first(&v2) & 15] as u64);
		v65 = eq64(v42, splat64(v63 as u64));
		v66 = bic_r(v2, v65);
		v67 = orr_r(v62, v66);
		v68 = (l64(v44)[first(&v2) & 15] as u64);
		v70 = eq64(v44, splat64(v68 as u64));
		v71 = bic_r(v2, v70);
		v72 = orr_r(v67, v71);
		v73 = (l64(v47)[first(&v2) & 15] as u64);
		v75 = eq64(v47, splat64(v73 as u64));
		v76 = bic_r(v2, v75);
		v77 = orr_r(v72, v76);
		v78 = any(&v77);
		if v78 {
			ia0f35db14d15cc8b(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v2, a0, v41, v42, v44, v46, v47, v52, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			v81 = fla((cx.fp as u64).wrapping_add(83456), 288);
			cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(83456), &v2, 288);
			break 'b3;
		} else {
			i632d3887dfc1923a(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v2, v54, v58, v63, v68, v46, v73, v52, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			v85 = fla((cx.fp as u64).wrapping_add(83456), 288);
			cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(83456), &v2, 288);
			break 'b3;
		}
	}
	'b8: {
		cpyb((cx.fp as u64).wrapping_add(11008), (cx.fp as u64).wrapping_add(20224), &v2, 288);
		v89 = lda_u64(v43, v2);
		v90 = lda_u64(v43, v2);
		v91 = lda_u32(v45, v2);
		v93 = lda_u32(add64(v90, splat64(324u64 as u64)), v2);
		v100 = lda_u32(add64(v89, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v93, v91), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
		v102 = ib16c16d3017c87b5(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v2, v40, v32, v39, v100);
		v104 = ceq_r(v102, splat(4294967295u32 as u32));
		v105 = and_r(v2, v104);
		v106 = bic_r(v2, v105);
		v107 = any(&v106);
		if v107 {
			v109 = ceq_r(v39, splat(4u32 as u32));
			v110 = lda_u64(v24, v106);
			v117 = lda_u32(add64(v110, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v32), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v106);
			v118 = ceq_r(v117, splat(4294967295u32 as u32));
			v120 = and_r(v109, v118);
			v121 = and_r(v106, v120);
			v122 = orr_r(v105, v121);
			v123 = bic_r(v106, v122);
			v124 = any(&v123);
			if v124 {
				'b13: {
					v129 = v109;
					v130 = and_r(v123, v129);
					v131 = bic_r(v123, v129);
					v132 = any(&v130);
					if v132 {
						v135 = v118;
						v136 = bic_r(v130, v135);
						v137 = any(&v136);
						if v137 {
							'b17: {
								v150 = fla((cx.fp as u64).wrapping_add(69888), 80);
								v151 = (l64(a0)[first(&v136) & 15] as u64);
								v153 = eq64(a0, splat64(v151 as u64));
								v154 = bic_r(v136, v153);
								v155 = any(&v154);
								if v155 {
									i2916a8746e4c6ca6(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v136, a0, v117);
									v159 = fla((cx.fp as u64).wrapping_add(81920), 80);
									cpyb((cx.fp as u64).wrapping_add(69888), (cx.fp as u64).wrapping_add(81920), &v136, 80);
									break 'b17;
								} else {
									i39d7be5fef05c30c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v136, v151, v117);
									v163 = fla((cx.fp as u64).wrapping_add(81920), 80);
									cpyb((cx.fp as u64).wrapping_add(69888), (cx.fp as u64).wrapping_add(81920), &v136, 80);
									break 'b17;
								}
							}
							v167 = ld_u32(((cx.fp as u64).wrapping_add(69888).wrapping_add(48u64)) as *const u8, iota(0), 80);
							v168 = bsl_r(v136, v167, splat(0u32 as u32));
							v140 = v168;
							break 'b13;
						} else {
							v140 = splat(0u32 as u32);
							break 'b13;
						}
					} else {
						v140 = splat(v22 as u32);
						break 'b13;
					}
				}
				v141 = bsl_r(v131, splat(0u32 as u32), v140);
				v142 = fla((cx.fp as u64).wrapping_add(30464), 368);
				v143 = fla((cx.fp as u64).wrapping_add(42240), 368);
				ic7264e046d613917(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v123, v40, a2, v32, v102);
				v145 = fla((cx.fp as u64).wrapping_add(98816), 368);
				cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(98816), &v123, 368);
				cpyb((cx.fp as u64).wrapping_add(30464), (cx.fp as u64).wrapping_add(42240), &v123, 368);
				v148 = i096b3a91dd643407(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v123, v142);
				(v170, v171, v172) = (v123, v148, splat(0u32 as u32));
				'l16: loop {
					'b22: {
						v173 = any(&v170);
						if v173 {
							v179 = cne_r(v171, splat(4294967295u32 as u32));
							v180 = and_r(v170, v179);
							v181 = any(&v180);
							if v181 {
								'b27: {
									v184 = and_r(v180, v129);
									v185 = any(&v184);
									if v185 {
										'b28: {
											v188 = cge_r(v171, v141);
											v189 = v188;
											v190 = bic_r(v184, v189);
											v191 = any(&v190);
											if v191 {
												v201 = i0d79113a791c869e(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v190, a0, v117, v171);
												v203 = bsl_r(v190, ceq_r(v201, R([vdupq_n_u32(0); 1])), v188);
												v206 = v203;
												break 'b28;
											} else {
												v206 = v188;
												break 'b28;
											}
										}
										v207 = bsl_r(v184, v206, v109);
										v194 = v207;
										break 'b27;
									} else {
										v194 = v109;
										break 'b27;
									}
								}
								'b33: {
									v195 = v194;
									v196 = and_r(v180, v195);
									v197 = bic_r(v180, v196);
									v198 = bic_r(v197, v122);
									v199 = any(&v198);
									if v199 {
										v209 = ifa8ed6dcfb1226ff(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v198, v40, a2, v32, v102, v171);
										v211 = ceq_r(v209, R([vdupq_n_u32(0); 1]));
										v212 = and_r(v198, v211);
										v213 = orr_r(v196, v212);
										v214 = bic_r(v198, v213);
										v215 = bic_r(v214, v122);
										v216 = any(&v215);
										if v216 {
											'b38: {
												v223 = lda_u64(v26, v215);
												v224 = lda_u64(v24, v215);
												v225 = lda_u64(v43, v215);
												v226 = lda_u32(v45, v215);
												v227 = lda_u64(v26, v215);
												v229 = lda_u32(add64(v227, v50), v215);
												v230 = fla((cx.fp as u64).wrapping_add(54272), 288);
												v231 = (l64(a0)[first(&v215) & 15] as u64);
												v233 = eq64(a0, splat64(v231 as u64));
												v234 = bic_r(v215, v233);
												v235 = (l64(v223)[first(&v215) & 15] as u64);
												v237 = eq64(v223, splat64(v235 as u64));
												v238 = bic_r(v215, v237);
												v239 = orr_r(v234, v238);
												v240 = (l64(v224)[first(&v215) & 15] as u64);
												v242 = eq64(v224, splat64(v240 as u64));
												v243 = bic_r(v215, v242);
												v244 = orr_r(v239, v243);
												v245 = (l64(v225)[first(&v215) & 15] as u64);
												v247 = eq64(v225, splat64(v245 as u64));
												v248 = bic_r(v215, v247);
												v249 = orr_r(v244, v248);
												v250 = (l64(v47)[first(&v215) & 15] as u64);
												v252 = eq64(v47, splat64(v250 as u64));
												v253 = bic_r(v215, v252);
												v254 = orr_r(v249, v253);
												v255 = any(&v254);
												if v255 {
													ia0f35db14d15cc8b(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v215, a0, v223, v224, v225, v226, v47, splat(4294967295u32 as u32), a2, v32, v102, v171, v229);
													v259 = fla((cx.fp as u64).wrapping_add(83456), 288);
													cpyb((cx.fp as u64).wrapping_add(54272), (cx.fp as u64).wrapping_add(83456), &v215, 288);
													break 'b38;
												} else {
													i632d3887dfc1923a(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v215, v231, v235, v240, v245, v226, v250, splat(4294967295u32 as u32), a2, v32, v102, v171, v229);
													v263 = fla((cx.fp as u64).wrapping_add(83456), 288);
													cpyb((cx.fp as u64).wrapping_add(54272), (cx.fp as u64).wrapping_add(83456), &v215, 288);
													break 'b38;
												}
											}
											v267 = ib90ad4dfac3741df(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v215, v230, a1, false, a3, add_r(a4, v172));
											v269 = bsl_r(v215, add_r(v172, v267), v172);
											v219 = v269;
											break 'b33;
										} else {
											v219 = v172;
											break 'b33;
										}
									} else {
										v219 = v172;
										break 'b33;
									}
								}
								v220 = bic_r(v180, v122);
								v221 = any(&v220);
								if v221 {
									v271 = i096b3a91dd643407(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v220, v142);
									(v170, v171, v172) = (v220, v271, v219);
									continue 'l16;
								} else {
									v175 = v219;
									break 'b22;
								}
							} else {
								v175 = v172;
								break 'b22;
							}
						} else {
							v175 = v172;
							break 'b22;
						}
					}
					v176 = bsl_r(v123, v175, splat(0u32 as u32));
					v127 = v176;
					break 'b8;
				}
			} else {
				v127 = splat(0u32 as u32);
				break 'b8;
			}
		} else {
			v127 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v127;
}

/// `wv_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3dc1cfd586422c70(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: u64, a4: u64) {
	let mut v1: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<1>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v51: R<2>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	v1 = k;
	v16 = fla((cx.fp as u64).wrapping_add(6656), 176);
	v17 = mul_r(splat(8u32 as u32), a2);
	v20 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(1u32 as u32))));
	v23 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v20), 1);
	v25 = idadf84a92e250d3b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, (lo::<1, 2>(v23)));
	v28 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(4u32 as u32))));
	v31 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v28), 1);
	v34 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(2u32 as u32))));
	v37 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v34), 1);
	v39 = idadf84a92e250d3b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, (lo::<1, 2>(v37)));
	v42 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(6u32 as u32))));
	v45 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v42), 1);
	v48 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(7u32 as u32))));
	v51 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v48), 1);
	v54 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(3u32 as u32))));
	v57 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v54), 1);
	v59 = idadf84a92e250d3b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, (lo::<1, 2>(v57)));
	v60 = fla((cx.fp as u64).wrapping_add(25344), 176);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v25, v31), |j| (((cx.fp as u64).wrapping_add(25344)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(25352), 176);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v39, v45), |j| (((cx.fp as u64).wrapping_add(25352)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v68 = fla((cx.fp as u64).wrapping_add(25360), 176);
	{ let i = words1(iota(0)); stj_u64(v1, v59, |j| (((cx.fp as u64).wrapping_add(25360)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v70 = fla((cx.fp as u64).wrapping_add(25368), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(25368)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v72 = fla((cx.fp as u64).wrapping_add(25376), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(25376)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v74 = ld_u64(((cx.fp as u64).wrapping_add(25352)) as *const u8, iota(0), 176);
	iaf6c567ebb7580be(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v1, v74, v51, add64(v60, splat64(40u64 as u64)));
	v77 = fla((cx.fp as u64).wrapping_add(31232), 176);
	cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(25344), &v1, 176);
	v79 = fla((cx.fp as u64).wrapping_add(12288), 176);
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(31232), &v1, 176);
	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(12288), &v1, 176);
	v82 = fla((cx.fp as u64).wrapping_add(6688), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(6688)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v84 = fla((cx.fp as u64).wrapping_add(17920), 176);
	cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(6656), &v1, 176);
	return ;
}

/// `probe_open`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e5d51d6a2c3d4d9(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v12: R<1>;
	let mut v35: R<1>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v75: bool;
	let mut v76: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v91: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v103: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v163: bool;
	let mut v117: u64;
	let mut v125: u64;
	let mut v128: u64;
	let mut v167: u32;
	let mut v171: bool;
	let mut v174: u32;
	let mut v133: u32;
	let mut v135: u64;
	let mut v137: u64;
	let mut v146: i64;
	let mut v159: u32;
	let mut v178: u32;
	let mut v179: bool;
	let mut v189: bool;
	let mut v192: bool;
	let mut v195: u8;
	let mut v196: u32;
	let mut v198: u64;
	let mut v202: bool;
	let mut v205: bool;
	let mut v181: u32;
	let mut v185: u32;
	let mut v182: u32;
	let mut v183: bool;
	let mut v186: u32;
	let mut v209: u32;
	let mut v210: bool;
	let mut v236: u32;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v213: bool;
	let mut v216: bool;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v246: u32;
	let mut v220: u8;
	let mut v221: u32;
	let mut v223: u64;
	let mut v229: bool;
	let mut v232: bool;
	let mut v265: u64;
	let mut v267: u64;
	let mut v268: bool;
	let mut v303: u32;
	let mut v299: u64;
	let mut v301: u32;
	let mut v257: u64;
	let mut v261: u64;
	let mut v470: u32;
	let mut v270: u64;
	let mut v271: i64;
	let mut v272: u64;
	let mut v274: u64;
	let mut v278: u64;
	let mut v280: i64;
	let mut v286: u32;
	let mut v288: u64;
	let mut v289: u32;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v306: u32;
	let mut v307: R<1>;
	let mut v463: u32;
	let mut v464: u32;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v308: u64;
	let mut v310: u32;
	let mut v312: u32;
	let mut v313: bool;
	let mut v466: u32;
	let mut v467: i32;
	let mut v441: u32;
	let mut v317: bool;
	let mut v319: bool;
	let mut v481: u32;
	let mut v484: u32;
	let mut v485: u32;
	let mut v444: bool;
	let mut v326: u32;
	let mut v327: bool;
	let mut v330: bool;
	let mut v333: u32;
	let mut v334: bool;
	let mut v337: bool;
	let mut v447: u32;
	let mut v449: bool;
	let mut v452: bool;
	let mut v331: i32;
	let mut v321: i32;
	let mut v338: i32;
	let mut v322: bool;
	let mut v323: u32;
	let mut v324: bool;
	let mut v364: bool;
	let mut v340: u32;
	let mut v358: bool;
	let mut v341: u64;
	let mut v345: u16;
	let mut v346: u32;
	let mut v348: u64;
	let mut v354: bool;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v359: R<1>;
	let mut v368: u32;
	let mut v385: R<1>;
	let mut v383: bool;
	let mut v371: u32;
	let mut v372: bool;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v375: bool;
	let mut v378: bool;
	let mut v433: u32;
	let mut v393: R<1>;
	let mut v418: u32;
	let mut v404: u64;
	let mut v398: u64;
	let mut v399: u32;
	let mut v405: u64;
	let mut v412: u32;
	let mut v416: R<1>;
	let mut v400: i64;
	let mut v402: u64;
	let mut v424: u32;
	let mut v427: u32;
	v12 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v52 = (cx.fp as u64).wrapping_add(512);
	v53 = (cx.fp as u64).wrapping_add(3072);
	ie476e0c9e6f69196(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, a1);
	v55 = (cx.fp as u64).wrapping_add(17408);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 80);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 80);
	v59 = (((v53.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v61 = (((v53.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v63 = (((v53.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
	v65 = (((v53.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v67 = (((v53.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v69 = (((v53.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v71 = (((v53.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v73 = (((v53.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v75 = ((((v53.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
	v76 = a0.wrapping_add(184u64);
	core::ptr::copy((v52 as u64) as *const u8, (v76 as u64) as *mut u8, 80);
	(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(a1);
	(((a0.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned(v71);
	v82 = a0.wrapping_add(328u64);
	(((v82 as u64)) as *mut u32).write_unaligned(v67);
	v84 = a0.wrapping_add(332u64);
	(((v84 as u64)) as *mut u32).write_unaligned(v69);
	v86 = a0.wrapping_add(320u64);
	(((v86 as u64)) as *mut u32).write_unaligned(2u32);
	if ((v69 == v67)) {
		return ;
	} else {
		'b7: {
			v91 = a0.wrapping_add(304u64);
			v92 = (((v91 as u64)) as *const u32).read_unaligned();
			if ((v92 == 0u32)) {
				v96 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
				if ((v96 == 4294967295u32)) {
					return ;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v75 {
			v103 = (((v91 as u64)) as *const u32).read_unaligned();
			if ((v103 == 0u32)) {
				return ;
			} else {
				'b19: {
					v110 = a0.wrapping_add(280u64);
					v111 = (((v110 as u64)) as *const u64).read_unaligned();
					if ((((((v111.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
						v117 = (((v110 as u64)) as *const u64).read_unaligned();
						v125 = (((v59.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(((((v117.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64))) as u64)) as *const u64).read_unaligned();
						v128 = v125;
						break 'b19;
					} else {
						v128 = 0u64;
						break 'b19;
					}
				}
				if ((v128 == 0u64)) {
					return ;
				} else {
					v133 = (((v59.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
					(((v86 as u64)) as *mut u32).write_unaligned(3u32);
					v135 = a0.wrapping_add(344u64);
					v137 = (((v128 as u64)) as u64);
					(((v135 as u64)) as *mut u64).write_unaligned(v137.wrapping_add(4u64.wrapping_mul((((v133 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64));
					v146 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, 0u32);
					v159 = (((v59.wrapping_add(((v128.wrapping_add(((4u32.wrapping_mul(((((((((((((v146 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v133))) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
					(((v82 as u64)) as *mut u32).write_unaligned(v159);
					(((v84 as u64)) as *mut u32).write_unaligned(0u32);
					return ;
				}
			}
		} else {
			'b18: {
				v106 = (((v91 as u64)) as *const u32).read_unaligned();
				if ((v106 != 0u32)) {
					v163 = i4ce9dc0cab0fbf23(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, a1);
					if ((!v163)) {
						v167 = (((v82 as u64)) as *const u32).read_unaligned();
						(((v84 as u64)) as *mut u32).write_unaligned(v167);
						return ;
					} else {
						break 'b18;
					}
				} else {
					break 'b18;
				}
			}
			v171 = i76e32aaecb1a569e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, v52);
			if v171 {
				return ;
			} else {
				v174 = (((v91 as u64)) as *const u32).read_unaligned();
				if ((v174 == 0u32)) {
					return ;
				} else {
					'b28: {
						v178 = (((v91 as u64)) as *const u32).read_unaligned();
						v179 = (0u32 < v178);
						if v179 {
							v189 = (0u32 < v73);
							v192 = v189;
							break 'b28;
						} else {
							v192 = v179;
							break 'b28;
						}
					}
					'b31: {
						if v192 {
							v195 = (((v61.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
							v196 = (v195 as u32);
							v198 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
							v202 = (v196 == ((((v198.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
							v205 = v202;
							break 'b31;
						} else {
							v205 = v192;
							break 'b31;
						}
					}
					'b35: {
						if v205 {
							v181 = 0u32;
							'l34: loop {
								v182 = v181.wrapping_add(1u32);
								v183 = any(&v12);
								if v183 {
									'b44: {
										v209 = (((v91 as u64)) as *const u32).read_unaligned();
										v210 = (v182 < v209);
										if v210 {
											v213 = (v182 < v73);
											v216 = v213;
											break 'b44;
										} else {
											v216 = v210;
											break 'b44;
										}
									}
									'b56: {
										if v216 {
											v220 = (((v61.wrapping_add(((v182 as u64))) as u64)) as *const u8).read_unaligned();
											v221 = (v220 as u32);
											v223 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
											v229 = (v221 == ((((v223.wrapping_shr(((4u32.wrapping_mul(v182) as u64)) as u32) as u32)) & 15u32)));
											v232 = v229;
											break 'b56;
										} else {
											v232 = v216;
											break 'b56;
										}
									}
									if v232 {
										v181 = v182;
										continue 'l34;
									} else {
										v185 = v182;
										break 'b35;
									}
								} else {
									v185 = v182;
									break 'b35;
								}
							}
						} else {
							v185 = 0u32;
							break 'b35;
						}
					}
					'b43: {
						v186 = (((v91 as u64)) as *const u32).read_unaligned();
						if ((v185 < v186)) {
							(v236, v237) = (0u32, v35);
							'l42: loop {
								'b77: {
									'b53: {
										if ((v236 == 1u32)) {
											v246 = (((v91 as u64)) as *const u32).read_unaligned();
											if ((v246 == 1u32)) {
												if ((v63 != 0u64)) {
													if ((v65 != 2u32)) {
														v257 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v261 = i9588a1988e4bf805(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, v63, ((((v257.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
														if ((v261 != 0u64)) {
															v270 = (cx.fp as u64).wrapping_add(6400);
															v271 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, 0u32);
															v272 = (cx.fp as u64).wrapping_add(6656);
															i60991347b172e1fc(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, v261, v271);
															v274 = (cx.fp as u64).wrapping_add(10240);
															core::ptr::copy((v274 as u64) as *const u8, (v272 as u64) as *mut u8, 8);
															core::ptr::copy((v272 as u64) as *const u8, (v270 as u64) as *mut u8, 8);
															(((v86 as u64)) as *mut u32).write_unaligned(5u32);
															v278 = a0.wrapping_add(340u64);
															v280 = (v261.wrapping_add(136u64) as i64);
															(((v278 as u64)) as *mut u32).write_unaligned(((v280.wrapping_sub(((v63 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32)));
															v286 = (((v270 as u64)) as *const u32).read_unaligned();
															(((v82 as u64)) as *mut u32).write_unaligned(v286);
															v288 = (cx.fp as u64).wrapping_add(6404);
															v289 = (((v288 as u64)) as *const u32).read_unaligned();
															(((v84 as u64)) as *mut u32).write_unaligned(v289);
															v291 = orr_r(v237, v12);
															v294 = v291;
															break 'b77;
														} else {
															break 'b53;
														}
													} else {
														break 'b53;
													}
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
									'b67: {
										v265 = (cx.fp as u64).wrapping_add(8704);
										core::ptr::copy((v52 as u64) as *const u8, (v265 as u64) as *mut u8, 80);
										v267 = (cx.fp as u64).wrapping_add(8768);
										v268 = ((((v267 as u64)) as *const u8).read_unaligned() != 0);
										if v268 {
											v303 = 0u32;
											break 'b67;
										} else {
											v299 = (((v265 as u64)) as *const u64).read_unaligned();
											v301 = (((v299.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v303 = v301;
											break 'b67;
										}
									}
									if ((0u32 < v303)) {
										(v306, v307) = (0u32, v237);
										'l78: loop {
											'b100: {
												v308 = i78833929ffe65c23(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, v52, v306);
												v310 = (((v308.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v312 = (((v308.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v313 = (v236 == 0u32);
												if v313 {
													'b95: {
														v317 = (v312 == 2u32);
														if v317 {
															v326 = (((v91 as u64)) as *const u32).read_unaligned();
															v327 = (v310 >= v326);
															v330 = v327;
															break 'b95;
														} else {
															v330 = v317;
															break 'b95;
														}
													}
													v331 = (v330 as i32);
													v321 = v331;
													break 'b100;
												} else {
													'b96: {
														v319 = (v312 == 0u32);
														if v319 {
															v333 = (((v91 as u64)) as *const u32).read_unaligned();
															v334 = (v310 == v333);
															v337 = v334;
															break 'b96;
														} else {
															v337 = v319;
															break 'b96;
														}
													}
													v338 = (v337 as i32);
													v321 = v338;
													break 'b100;
												}
											}
											'b107: {
												v322 = (v321 != 0);
												v323 = (((v91 as u64)) as *const u32).read_unaligned();
												v324 = (0u32 < v323);
												if v324 {
													v364 = v322;
													break 'b107;
												} else {
													v364 = v324;
													break 'b107;
												}
											}
											'b111: {
												if v364 {
													v340 = 0u32;
													'l110: loop {
														v341 = v308.wrapping_add(8u64);
														v345 = (((v341.wrapping_add(((2u32.wrapping_mul(v340) as u64))) as u64)) as *const u16).read_unaligned();
														v346 = (v345 as u32);
														v348 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v354 = (v346 == ((((v348.wrapping_shr(((4u32.wrapping_mul(v340) as u64)) as u32) as u32)) & 15u32)));
														v355 = bic_r(v12, v307);
														v356 = any(&v355);
														if v356 {
															v368 = v340.wrapping_add(1u32);
															if v356 {
																'b127: {
																	v371 = (((v91 as u64)) as *const u32).read_unaligned();
																	v372 = (v368 < v371);
																	if v372 {
																		v375 = if any(&v355) { v354 } else { v372 };
																		v378 = v375;
																		break 'b127;
																	} else {
																		v378 = v372;
																		break 'b127;
																	}
																}
																if v378 {
																	v340 = v368;
																	continue 'l110;
																} else {
																	v358 = v354;
																	break 'b111;
																}
															} else {
																v358 = v354;
																break 'b111;
															}
														} else {
															v358 = v354;
															break 'b111;
														}
													}
												} else {
													v358 = v322;
													break 'b111;
												}
											}
											'b118: {
												v359 = bic_r(v12, v307);
												if ((!v358)) {
													v385 = v307;
													break 'b118;
												} else {
													v383 = any(&v359);
													if v383 {
														if v313 {
															(((v86 as u64)) as *mut u32).write_unaligned(4u32);
															i6c54d377ef7e36a2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v359, a0, v308);
															v393 = orr_r(v307, v359);
															v385 = v393;
															break 'b118;
														} else {
															if v383 {
																'b140: {
																	if v383 {
																		v418 = (((v91 as u64)) as *const u32).read_unaligned();
																		if ((0u32 < v418)) {
																			(v398, v399) = (2611923443488327891u64, 0u32);
																			'l141: loop {
																				v400 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v359, a0, v399);
																				v402 = idb39f4477f1b0bde(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v359, v59, 0u32, v398, ((v400 as u64)));
																				if v383 {
																					v424 = v399.wrapping_add(1u32);
																					if v383 {
																						v427 = (((v91 as u64)) as *const u32).read_unaligned();
																						if ((v424 < v427)) {
																							(v398, v399) = (v402, v424);
																							continue 'l141;
																						} else {
																							v404 = v402;
																							break 'b140;
																						}
																					} else {
																						v404 = v402;
																						break 'b140;
																					}
																				} else {
																					v404 = v402;
																					break 'b140;
																				}
																			}
																		} else {
																			v404 = 2611923443488327891u64;
																			break 'b140;
																		}
																	} else {
																		v404 = 2611923443488327891u64;
																		break 'b140;
																	}
																}
																v405 = i3249a0c1fd06df54(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v359, v59, 0u32, v306, v404);
																(((v86 as u64)) as *mut u32).write_unaligned(1u32);
																(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v306);
																(((v82 as u64)) as *mut u32).write_unaligned(((v405.wrapping_shr(32u64 as u32) as u32)));
																v412 = (((v82 as u64)) as *const u32).read_unaligned();
																(((v84 as u64)) as *mut u32).write_unaligned(v412.wrapping_add(((v405 as u32))));
																v416 = orr_r(v307, v359);
																v385 = v416;
																break 'b118;
															} else {
																v385 = v307;
																break 'b118;
															}
														}
													} else {
														v385 = v307;
														break 'b118;
													}
												}
											}
											v386 = bic_r(v12, v385);
											v387 = any(&v386);
											if v387 {
												v433 = v306.wrapping_add(1u32);
												if v387 {
													if ((v433 < v303)) {
														(v306, v307) = (v433, v385);
														continue 'l78;
													} else {
														v294 = v385;
														break 'b77;
													}
												} else {
													v294 = v385;
													break 'b77;
												}
											} else {
												v294 = v385;
												break 'b77;
											}
										}
									} else {
										v294 = v237;
										break 'b77;
									}
								}
								v295 = bic_r(v12, v294);
								v296 = any(&v295);
								if v296 {
									v441 = v236.wrapping_add(1u32);
									if v296 {
										'b99: {
											v444 = (v441 < 2u32);
											if v444 {
												v447 = (((v91 as u64)) as *const u32).read_unaligned();
												v449 = if any(&v295) { ((v185 < v447)) } else { v444 };
												v452 = v449;
												break 'b99;
											} else {
												v452 = v444;
												break 'b99;
											}
										}
										if v452 {
											(v236, v237) = (v441, v294);
											continue 'l42;
										} else {
											v240 = v294;
											break 'b43;
										}
									} else {
										v240 = v294;
										break 'b43;
									}
								} else {
									v240 = v294;
									break 'b43;
								}
							}
						} else {
							v240 = v35;
							break 'b43;
						}
					}
					v241 = bic_r(v12, v240);
					v242 = any(&v241);
					if v242 {
						if ((v185 == 0u32)) {
							return ;
						} else {
							if v242 {
								'b76: {
									if v242 {
										if ((v67 < v69)) {
											(v463, v464) = (v67, v69);
											'l79: loop {
												'b92: {
													v466 = v463.wrapping_add(v464).checked_div(2u32).unwrap_or(0);
													v467 = i0b15a99e07a35e27(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v241, a0, v52, v466, v185);
													if ((v467 < (0i64 as i32))) {
														v481 = v466.wrapping_add(1u32);
														(v484, v485) = (v481, v464);
														break 'b92;
													} else {
														(v484, v485) = (v463, v466);
														break 'b92;
													}
												}
												if v242 {
													if ((v484 < v485)) {
														(v463, v464) = (v484, v485);
														continue 'l79;
													} else {
														v470 = v484;
														break 'b76;
													}
												} else {
													v470 = v484;
													break 'b76;
												}
											}
										} else {
											v470 = v67;
											break 'b76;
										}
									} else {
										v470 = v67;
										break 'b76;
									}
								}
								(((v86 as u64)) as *mut u32).write_unaligned(0u32);
								(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(v185);
								(((v82 as u64)) as *mut u32).write_unaligned(v470);
								return ;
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
	}
}

/// `cache_commit_commit_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e710f18dc428c95(cx: Cx) {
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
	i4414578a900c7d3f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

