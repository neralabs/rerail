//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `phase_bloom_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia77f9fb63a41bbce(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<2>, a3: R<1>) {
	let mut v3: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v64: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v77: R<1>;
	v3 = k;
	v17 = add64(a2, splat64(220u64 as u64));
	v18 = lda_u32(v17, v3);
	v19 = bsl_r(v3, { let w0 = words1(a3); let w1 = words1(v18); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v20 = add64(a0, splat64(184u64 as u64));
	v21 = lda_u64(v20, v3);
	v22 = i5eeeeeeecbb439d2(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, v21, v19);
	v23 = lda_u32(v17, v3);
	v26 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v23, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v28, v29) = (v3, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v53 = clt_r(v29, v26);
				v54 = and_r(v28, v53);
				v55 = any(&v54);
				if v55 {
					v59 = bsl_r(v54, mul_r(v29, splat(2u32 as u32)), v29);
					(v28, v29) = (v54, v59);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v32 = add64(a2, splat64(232u64 as u64));
			v33 = lda_u64(v20, v3);
			v34 = lda_u32(v17, v3);
			v36 = i6f173eba6f891b17(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, v32, v33, v22, bsl_r(v3, { let w0 = words1(a3); let w1 = words1(v34); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])));
			v37 = ib07f444418e51258(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, 0u64, splat(0u32 as u32), v36);
			v38 = lda_u64(v20, v3);
			v39 = mul_r(v19, v29);
			v41 = lo::<1, 2>(shr64(v36, (32u64 as u32) % 64));
			v45 = i9f3d1a2a32fa33a1(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, splat64(a1 as u64), v38, v29, add_r(v39, and_r(v41, sub_r(v29, splat(1u32 as u32)))));
			v46 = lo::<1, 2>(v37);
			v48 = cne_r(v46, splat(0u32 as u32));
			v49 = and_r(v3, v48);
			v50 = any(&v49);
			if v50 {
				{ let a = at(0u64.wrapping_add((a1 as u64)), v45, 1); let xs = words1(v46); let ys = [0; 16]; let b = bits(&v49); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				break 'b9;
			} else {
				break 'b9;
			}
		}
		v68 = lo::<1, 2>(shr64(v37, (32u64 as u32) % 64));
		v70 = cne_r(v68, splat(0u32 as u32));
		v71 = and_r(v3, v70);
		v72 = any(&v71);
		if v72 {
			{ let a = at(0u64.wrapping_add((a1 as u64)).wrapping_add(4u64), v45, 1); let xs = words1(v68); let ys = [0; 16]; let b = bits(&v71); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			return ;
		} else {
			return ;
		}
	}
}

/// `wv_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia78c70357a701b42(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	v0 = k;
	v6 = add64(a0, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = add64(a0, splat64(32u64 as u64));
	v9 = lda_u64(v6, v0);
	v10 = i33f34397af97d4ae(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v7, v8, v9, splat(a1 as u32));
	v12 = ceq_r(v10, splat(4294967295u32 as u32));
	v13 = bic_r(v0, v12);
	return bsl_r(v13, v10, splat(4294967295u32 as u32));
}

/// `clif_f17_side`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia79eee62d022a8d6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v41: u32;
	let mut v35: u32;
	let mut v37: u64;
	let mut v46: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v69: u32;
	let mut v51: bool;
	let mut v65: u64;
	let mut v66: u32;
	'b4: {
		v1 = k;
		v16 = (((a1.wrapping_add((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = v16.wrapping_add(8u32.wrapping_mul(a3));
		v19 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v18, 0u32, 4u32);
		v20 = (v19 as u32);
		v21 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v18, 4u32, 4u32);
		v22 = (v21 as u32);
		v24 = 4u32.wrapping_mul(a4.checked_div(1024u32).unwrap_or(0));
		v25 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v20, v24, 4u32);
		v26 = (v25 as u32);
		v28 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v20, v24.wrapping_add(4u32), 4u32);
		v29 = (v28 as u32);
		if ((v26 < v29)) {
			(v32, v33) = (v26, v29);
			'l3: loop {
				'b9: {
					v35 = v32.wrapping_add(v33).wrapping_shr(1u32 as u32);
					v37 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, 8u32.wrapping_mul(v35), 4u32);
					if ((((v37 as u32)) < a4)) {
						v46 = v35.wrapping_add(1u32);
						(v49, v50) = (v46, v33);
						break 'b9;
					} else {
						(v49, v50) = (v32, v35);
						break 'b9;
					}
				}
				v51 = any(&v1);
				if v51 {
					if ((v49 < v50)) {
						(v32, v33) = (v49, v50);
						continue 'l3;
					} else {
						v41 = v49;
						break 'b4;
					}
				} else {
					v41 = v49;
					break 'b4;
				}
			}
		} else {
			v41 = v26;
			break 'b4;
		}
	}
	'b12: {
		if ((v41 < v29)) {
			v58 = 8u32.wrapping_mul(v41);
			v59 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, v58, 4u32);
			if ((((v59 as u32)) == a4)) {
				v65 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, v58.wrapping_add(4u32), 4u32);
				v66 = (v65 as u32);
				v69 = v66;
				break 'b12;
			} else {
				v69 = 0u32;
				break 'b12;
			}
		} else {
			v69 = 0u32;
			break 'b12;
		}
	}
	return v69;
}

/// `merge_encplan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7f4a4b933f1ec20(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 15] != 0);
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
								v143 = id0e0ab57f4c8dd97(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_filter_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia86709a91f9c9207(cx: Cx) {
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
	i1586ebea0fe6b779(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_segments_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia883ca460b637b27(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: u64;
	let mut v108: u64;
	let mut v110: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u64;
	let mut v121: u64;
	let mut v124: u32;
	let mut v125: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = (cx.fp as u64).wrapping_add(19968);
			v108 = (cx.fp as u64).wrapping_add(26624);
			if948a0a311911c3c(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v62, v65, true);
			v110 = (cx.fp as u64).wrapping_add(57856);
			core::ptr::copy((v110 as u64) as *const u8, (v108 as u64) as *mut u8, 208);
			core::ptr::copy((v108 as u64) as *const u8, (v107 as u64) as *mut u8, 208);
			v114 = (((v108.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v115 = (cx.fp as u64).wrapping_add(33280);
			v116 = v62.wrapping_add(4u64);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v118 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v117);
			v119 = (cx.fp as u64).wrapping_add(35328);
			idef47040e179673a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v118, v114);
			v121 = (cx.fp as u64).wrapping_add(41472);
			core::ptr::copy((v121 as u64) as *const u8, (v119 as u64) as *mut u8, 64);
			core::ptr::copy((v119 as u64) as *const u8, (v115 as u64) as *mut u8, 64);
			v124 = (((v116 as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v124);
			i6bc589c28a6db562(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v107, v115, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `wave_head_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8b4d05e4f27b4a0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 15] != 0);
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
								v143 = i3b6d8cb8aa8ef176(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8c99395d557b667(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u32, a4: R<1>, a5: u32, a6: R<1>) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v31: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v63: R<1>;
	let mut v54: u32;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v65: bool;
	let mut v67: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = 384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a3).wrapping_add(0u32)));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v31 = a2.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v27)) as u64)));
					if ((v27 == 3u32)) {
						v63 = splat(0u32 as u32);
						break 'b9;
					} else {
						v54 = (((v17 as u64)) as *const u32).read_unaligned();
						v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v54 as u32), a1), splat(v27 as u32))));
						v61 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v58), 1);
						v63 = v61;
						break 'b9;
					}
				}
				(((v31 as u64)) as *mut u32).write_unaligned((words1(v63)[last(&v2)] as u32));
				v65 = any(&v2);
				if v65 {
					v67 = v27.wrapping_add(1u32);
					if v65 {
						if ((v67 < v18)) {
							v27 = v67;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v36 = a2.wrapping_add(((v24.wrapping_add(8u32) as u64)));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	(((v36 as u64)) as *mut u32).write_unaligned((words1(mul_r(v44, a4))[last(&v2)] as u32));
	if ((a5 != 4294967295u32)) {
		(((a2.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(4u32.wrapping_add(a5))) as u64))) as u64)) as *mut u32).write_unaligned((words1(a6)[last(&v2)] as u32));
		return ;
	} else {
		return ;
	}
}

/// `consolidate_segments_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8dc70ecc0a8df8a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 15] != 0);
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
								v143 = ia539f474b6451589(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_outputs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia94283a6a971dca6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>, a8: R<1>, a9: R<1>, a10: u32, a11: R<2>, a12: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: u64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: u64;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: u32;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v160: R<1>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: u64;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: u64;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v188: R<2>;
	let mut v192: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v226: R<1>;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v227: R<1>;
	let mut v281: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v283: R<1>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v308: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v330: R<1>;
	'b5: {
		v4 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v40 = (l64(a0)[first(&v4) & 15] as u64);
		v42 = eq64(a0, splat64(v40 as u64));
		v43 = bic_r(v4, v42);
		v44 = (l64(a1)[first(&v4) & 15] as u64);
		v46 = eq64(a1, splat64(v44 as u64));
		v47 = bic_r(v4, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a2)[first(&v4) & 15] as u64);
		v51 = eq64(a2, splat64(v49 as u64));
		v52 = bic_r(v4, v51);
		v53 = orr_r(v48, v52);
		v54 = (l64(a3)[first(&v4) & 15] as u64);
		v56 = eq64(a3, splat64(v54 as u64));
		v57 = bic_r(v4, v56);
		v58 = orr_r(v53, v57);
		v59 = (l64(a4)[first(&v4) & 15] as u64);
		v61 = eq64(a4, splat64(v59 as u64));
		v62 = bic_r(v4, v61);
		v63 = orr_r(v58, v62);
		v64 = (l64(a5)[first(&v4) & 15] as u64);
		v66 = eq64(a5, splat64(v64 as u64));
		v67 = bic_r(v4, v66);
		v68 = orr_r(v63, v67);
		v69 = (l64(a6)[first(&v4) & 15] as u64);
		v71 = eq64(a6, splat64(v69 as u64));
		v72 = bic_r(v4, v71);
		v73 = orr_r(v68, v72);
		v74 = (l64(a7)[first(&v4) & 15] as u64);
		v76 = eq64(a7, splat64(v74 as u64));
		v77 = bic_r(v4, v76);
		v78 = orr_r(v73, v77);
		v79 = (l64(a11)[first(&v4) & 15] as u64);
		v81 = eq64(a11, splat64(v79 as u64));
		v82 = bic_r(v4, v81);
		v83 = orr_r(v78, v82);
		v84 = any(&v83);
		if v84 {
			'b8: {
				v88 = lda_u32(add64(a1, cat_w(a9, R([vdupq_n_u32(0); 1]))), v4);
				v89 = ceq_r(v88, splat(6u32 as u32));
				v92 = orr_r(v89, ceq_r(v88, splat(8u32 as u32)));
				v93 = and_r(v4, v92);
				v94 = any(&v93);
				if v94 {
					v101 = ne64(a11, splat64(0u64 as u64));
					v102 = and_r(v93, v101);
					v103 = any(&v102);
					if v103 {
						i2dce543c6b7ce72e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v102, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
						(v106, v107) = (v93, 1u32);
						break 'b8;
					} else {
						(v106, v107) = (v93, 1u32);
						break 'b8;
					}
				} else {
					(v106, v107) = (v18, v19);
					break 'b8;
				}
			}
			v108 = bic_r(v4, v106);
			v109 = any(&v108);
			if v109 {
				'b13: {
					v114 = add64(a7, splat64(324u64 as u64));
					v115 = lda_u32(v114, v108);
					v122 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v115, a8), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v108);
					v123 = ia1ff9040af5c485e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v108, a1, v122);
					v125 = cne_r(v123, splat(0u32 as u32));
					v126 = and_r(v108, v125);
					v127 = any(&v126);
					if v127 {
						v130 = fla((cx.fp as u64).wrapping_add(39936), 256);
						cpy(at((cx.fp as u64).wrapping_add(39936), iota(0), 256), l64(a0), &v126, 176);
						v132 = add64(v130, splat64(208u64 as u64));
						cpy(at((cx.fp as u64).wrapping_add(39936).wrapping_add(208u64), iota(0), 256), l64(a6), &v126, 48);
						v134 = fla((cx.fp as u64).wrapping_add(48128), 256);
						v135 = add64(v134, splat64(0u64 as u64));
						cpy(at((cx.fp as u64).wrapping_add(48128).wrapping_add(0u64), iota(0), 256), at((cx.fp as u64).wrapping_add(39936).wrapping_add(0u64), iota(0), 256), &v126, 176);
						cpy(at((cx.fp as u64).wrapping_add(48128).wrapping_add(208u64), iota(0), 256), at((cx.fp as u64).wrapping_add(39936).wrapping_add(208u64), iota(0), 256), &v126, 48);
						{ let i = words1(iota(0)); stj_u64(v126, a1, |j| (((cx.fp as u64).wrapping_add(48128).wrapping_add(176u64)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
						{ let i = words1(iota(0)); stj_u64(v126, a4, |j| (((cx.fp as u64).wrapping_add(48128).wrapping_add(184u64)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
						{ let i = words1(iota(0)); stj_u64(v126, a7, |j| (((cx.fp as u64).wrapping_add(48128).wrapping_add(192u64)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
						{ let i = words1(iota(0)); stj_u32(v126, a8, |j| (((cx.fp as u64).wrapping_add(48128).wrapping_add(200u64)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
						v148 = fla((cx.fp as u64).wrapping_add(9984), 256);
						cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(48128), &v126, 256);
						v150 = i44ac4c1e4a0501f9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v126, v148, a5, a9, a11, a12);
						v151 = bsl_r(v126, v150, splat(v107 as u32));
						v152 = orr_r(v106, v126);
						(v155, v156) = (v152, v151);
						break 'b13;
					} else {
						(v155, v156) = (v106, splat(v107 as u32));
						break 'b13;
					}
				}
				v157 = bic_r(v108, v155);
				v158 = any(&v157);
				if v158 {
					'b18: {
						v160 = lda_u32(v114, v157);
						v167 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v160, a8), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v157);
						v168 = fla((cx.fp as u64).wrapping_add(18432), 168);
						v169 = fla((cx.fp as u64).wrapping_add(23808), 168);
						v170 = (l64(a0)[first(&v157) & 15] as u64);
						v172 = eq64(a0, splat64(v170 as u64));
						v173 = bic_r(v157, v172);
						v174 = (l64(a2)[first(&v157) & 15] as u64);
						v176 = eq64(a2, splat64(v174 as u64));
						v177 = bic_r(v157, v176);
						v178 = orr_r(v173, v177);
						v179 = (l64(a3)[first(&v157) & 15] as u64);
						v181 = eq64(a3, splat64(v179 as u64));
						v182 = bic_r(v157, v181);
						v183 = orr_r(v178, v182);
						v184 = any(&v183);
						if v184 {
							ib66a7f0543fbdb4c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v157, a0, a2, v167, a3);
							v188 = fla((cx.fp as u64).wrapping_add(43520), 168);
							cpyb((cx.fp as u64).wrapping_add(23808), (cx.fp as u64).wrapping_add(43520), &v157, 168);
							break 'b18;
						} else {
							ibb85d01645621b28(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v157, v170, v174, v167, v179);
							v192 = fla((cx.fp as u64).wrapping_add(43520), 168);
							cpyb((cx.fp as u64).wrapping_add(23808), (cx.fp as u64).wrapping_add(43520), &v157, 168);
							break 'b18;
						}
					}
					'b21: {
						cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(23808), &v157, 168);
						v202 = lda_u64(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v167), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v157);
						v203 = v202;
						if ((a10 == 1u32)) {
							break 'b21;
						} else {
							if ((a10 == 2u32)) {
								break 'b21;
							} else {
								if v158 {
									'b35: {
										if ((a10 == 3u32)) {
											v264 = i6af1af43ec7e7bf1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v157, a1, v168, v203, a7, a8, a9);
											v265 = lo::<1, 2>(v264);
											v267 = lo::<1, 2>(shr64(v264, (32u64 as u32) % 64));
											v268 = ieedad0bca1ec0a0d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v157, v168, v267, v265);
											(v277, v278, v279, v280) = (v157, v268, splat(if false { u32::MAX } else { 0 }), v18);
											'l34: loop {
												'b47: {
													v281 = any(&v277);
													if v281 {
														v286 = cne_r(v278, splat(4294967295u32 as u32));
														v287 = and_r(v277, v286);
														v288 = any(&v287);
														if v288 {
															v291 = id43671c4cbec0e85(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v287, a1, v168, v203, a7, a8, a9, v278);
															v292 = v291;
															v293 = and_r(v287, v292);
															v294 = bsl_r(v293, splat(if true { u32::MAX } else { 0 }), v279);
															v295 = orr_r(v280, v293);
															v296 = bic_r(v287, v295);
															v297 = bic_r(v296, v155);
															v298 = any(&v297);
															if v298 {
																v301 = iaf3f9477c419c2ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v297, v168, v267, v265, v278);
																(v277, v278, v279, v280) = (v297, v301, v294, v295);
																continue 'l34;
															} else {
																v283 = v294;
																break 'b47;
															}
														} else {
															v283 = v279;
															break 'b47;
														}
													} else {
														v283 = v279;
														break 'b47;
													}
												}
												if v158 {
													v304 = and_r(v283, splat(1));
													v308 = lda_u32(add64(a1, cat_w(add_r(a9, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v157);
													v314 = cne_r(v304, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v308.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
													v315 = bic_r(v157, v314);
													v316 = bsl_r(v315, splat(0u32 as u32), splat(1u32 as u32));
													v275 = v316;
													break 'b35;
												} else {
													v275 = splat(0u32 as u32);
													break 'b35;
												}
											}
										} else {
											v270 = icc918a8bd3317501(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v157, a1, v168, v203, a7, a8, a9);
											v271 = v270;
											v272 = bic_r(v157, v271);
											v273 = bsl_r(v272, splat(0u32 as u32), splat(1u32 as u32));
											v275 = v273;
											break 'b35;
										}
									}
									if v158 {
										'b57: {
											v319 = ceq_r(v275, splat(1u32 as u32));
											v322 = and_r(v319, ne64(a11, splat64(0u64 as u64)));
											v323 = and_r(v157, v322);
											v324 = any(&v323);
											if v324 {
												i2dce543c6b7ce72e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v323, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
												break 'b57;
											} else {
												break 'b57;
											}
										}
										v330 = bsl_r(v157, v275, v156);
										v98 = v330;
										break 'b5;
									} else {
										v98 = v156;
										break 'b5;
									}
								} else {
									v98 = v156;
									break 'b5;
								}
							}
						}
					}
					v209 = lda_u32(add64(a1, cat_w(add_r(a9, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v157);
					v210 = i6af1af43ec7e7bf1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v157, a1, v168, v203, a7, a8, a9);
					v211 = lo::<1, 2>(v210);
					v213 = lo::<1, 2>(shr64(v210, (32u64 as u32) % 64));
					v214 = ieedad0bca1ec0a0d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v157, v168, v213, v211);
					(v221, v222, v223) = (v157, v214, splat(0u32 as u32));
					'l24: loop {
						'b33: {
							v224 = any(&v221);
							if v224 {
								v230 = cne_r(v222, splat(4294967295u32 as u32));
								v231 = and_r(v221, v230);
								v232 = any(&v231);
								if v232 {
									'b44: {
										v235 = id43671c4cbec0e85(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v231, a1, v168, v203, a7, a8, a9, v222);
										v236 = v235;
										v237 = and_r(v231, v236);
										v238 = any(&v237);
										if v238 {
											'b50: {
												v242 = ne64(a11, splat64(0u64 as u64));
												v243 = and_r(v237, v242);
												v244 = any(&v243);
												if v244 {
													i2dce543c6b7ce72e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v243, a7, a8, a11, add_r(a12, v223), splat((1i64 as i32) as u32), v209, v222);
													break 'b50;
												} else {
													break 'b50;
												}
											}
											v256 = bsl_r(v237, add_r(v223, splat(1u32 as u32)), v223);
											v247 = v256;
											break 'b44;
										} else {
											v247 = v223;
											break 'b44;
										}
									}
									v248 = bic_r(v231, v155);
									v249 = any(&v248);
									if v249 {
										v258 = iaf3f9477c419c2ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v248, v168, v213, v211, v222);
										(v221, v222, v223) = (v248, v258, v247);
										continue 'l24;
									} else {
										v226 = v247;
										break 'b33;
									}
								} else {
									v226 = v223;
									break 'b33;
								}
							} else {
								v226 = v223;
								break 'b33;
							}
						}
						v227 = bsl_r(v157, v226, v156);
						v98 = v227;
						break 'b5;
					}
				} else {
					v98 = v156;
					break 'b5;
				}
			} else {
				v98 = splat(v107 as u32);
				break 'b5;
			}
		} else {
			v96 = ie6b1ad4c45e67d4d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v40, v44, v49, v54, v59, v64, v69, v74, a8, a9, a10, v79, a12);
			v98 = v96;
			break 'b5;
		}
	}
	return v98;
}

/// `room_of_room_of`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9587d12bd3c6bff(cx: Cx) {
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
	i6a3e0b6061084bf6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `bloom_x`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia99f7682244b2e59(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u32;
	let mut v6: R<1>;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v43: R<1>;
	let mut v48: u32;
	let mut v51: u32;
	'b4: {
		v1 = k;
		v5 = 0u32;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = a0.wrapping_add(24u64);
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18, v19, v20) = (v1, 0u32, splat(v5 as u32), a1, splat(v5 as u32), v6);
			'l3: loop {
				v25 = (((base_on(&v15, (a0.wrapping_add(((64u32.wrapping_add(v16.wrapping_mul(16u32)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
				v26 = bsl_r(v15, splat(v25 as u32), v17);
				v27 = ceq_r(v26, splat(16u32 as u32));
				v28 = v27;
				v29 = and_r(v15, v28);
				v31 = bsl_r(v29, sub_r(v18, splat(1u32 as u32)), v18);
				v34 = bsl_r(v29, ceq_r(v18, splat(0u32 as u32)), v27);
				v35 = and_r(v15, v34);
				v36 = bsl_r(v35, splat(v16 as u32), v19);
				v37 = orr_r(v20, v35);
				v38 = bic_r(v15, v37);
				v39 = any(&v38);
				if v39 {
					v48 = v16.wrapping_add(1u32);
					if v39 {
						v51 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v48 < v51)) {
							(v15, v16, v17, v18, v19, v20) = (v38, v48, v26, v31, v36, v37);
							continue 'l3;
						} else {
							(v41, v42) = (v37, v36);
							break 'b4;
						}
					} else {
						(v41, v42) = (v37, v36);
						break 'b4;
					}
				} else {
					(v41, v42) = (v37, v36);
					break 'b4;
				}
			}
		} else {
			(v41, v42) = (v6, splat(v5 as u32));
			break 'b4;
		}
	}
	v43 = bic_r(v1, v41);
	return bsl_r(v43, splat(4294967295u32 as u32), v42);
}

/// `clif_f16_end_stated`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9a29db1fd6ed360(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: R<2>;
	v0 = k;
	v6 = i4e83beb9ed90f9ef(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v7 = i73df032219911ef1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, 2u32, a3);
	return add_r(v6, (lo::<1, 2>(v7)));
}

/// `sk_remove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9c6d2ca801b7fc0(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u64) {
	let mut v9: R<1>;
	let mut v14: u32;
	let mut v25: u64;
	let mut v31: u64;
	let mut v29: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v42: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v52: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: bool;
	let mut v53: u32;
	let mut v54: i64;
	let mut v57: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u64;
	let mut v79: u64;
	let mut v82: i64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v90: u32;
	let mut v175: u32;
	let mut v91: u64;
	let mut v95: bool;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u32;
	let mut v101: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v190: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v109: u32;
	let mut v110: u32;
	let mut v195: u32;
	let mut v111: u64;
	let mut v114: u64;
	let mut v116: i64;
	let mut v196: u32;
	let mut v121: u32;
	let mut v125: i64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v202: u8;
	let mut v137: u64;
	let mut v138: u32;
	let mut v142: u32;
	let mut v207: u8;
	let mut v163: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u32;
	let mut v146: u64;
	let mut v147: u8;
	let mut v166: u64;
	let mut v167: u64;
	'b3: {
		v9 = k;
		v14 = 0u32;
		v25 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((a2 < v25)) {
			v31 = a2;
			break 'b3;
		} else {
			v29 = (((a0 as u64)) as *const u64).read_unaligned();
			v31 = v29;
			break 'b3;
		}
	}
	if ((v31 == 0u64)) {
		return ;
	} else {
		'b9: {
			v36 = ib1a3991c0190b643(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v9, 0u64, 0u32, ((a1 as u64)));
			v38 = (((v36 as i64)) as u64);
			v40 = (v38.wrapping_shr(56u64 as u32) as u32);
			v42 = (v38.wrapping_shl(8u64 as u32) | 128u64);
			if ((((v42 & 9223372036854775808u64)) == 0u64)) {
				(v46, v47) = (v42, 0u32);
				'l8: loop {
					v48 = v46.wrapping_shl(1u64 as u32);
					v49 = v47.wrapping_add(1u32);
					v50 = any(&v9);
					if v50 {
						if ((((v48 & 9223372036854775808u64)) == 0u64)) {
							(v46, v47) = (v48, v49);
							continue 'l8;
						} else {
							v52 = v49;
							break 'b9;
						}
					} else {
						v52 = v49;
						break 'b9;
					}
				}
			} else {
				v52 = 0u32;
				break 'b9;
			}
		}
		v53 = v52.wrapping_add(1u32);
		v54 = (v31 as i64);
		ia3ac3e628112139c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, v36, v54.wrapping_neg());
		v57 = (((a0 as u64)) as *const u64).read_unaligned();
		(((a0 as u64)) as *mut u64).write_unaligned(v57.wrapping_sub(v31));
		v60 = a0.wrapping_add(8u64);
		v61 = (((v60 as u64)) as *const u64).read_unaligned();
		if ((v61 == 2u64)) {
			i5fcee4b10c87f282(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v31);
			return ;
		} else {
			v74 = (((v60 as u64)) as *const u64).read_unaligned();
			if ((v74 == 1u64)) {
				i19e6a943eadfb6d0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v31);
				return ;
			} else {
				v79 = (((v60 as u64)) as *const u64).read_unaligned();
				if ((v79 == 0u64)) {
					v82 = i484a6268d118011a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v54);
					if ((v82 != (0i64 as i64))) {
						return ;
					} else {
						v90 = 0u32;
						'l24: loop {
							'b32: {
								v91 = a0.wrapping_add(80u64);
								(((v91.wrapping_add(((v90 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
								v95 = any(&v9);
								if v95 {
									v101 = v90.wrapping_add(1u32);
									if v95 {
										if ((v101 < 256u32)) {
											v90 = v101;
											continue 'l24;
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							}
							v97 = a0.wrapping_add(16u64);
							v98 = (((v97 as u64)) as *const u64).read_unaligned();
							if ((0u64 < v98)) {
								(v109, v110) = (0u32, v14);
								'l40: loop {
									'b46: {
										v111 = a0.wrapping_add(1360u64);
										v114 = v111.wrapping_add((((v109 as u64)).wrapping_mul(16u64)));
										v116 = (((v114.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
										if ((v116 <= (0i64 as i64))) {
											v121 = v110;
											break 'b46;
										} else {
											'b54: {
												v125 = (((v114.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
												v127 = ib1a3991c0190b643(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v9, 0u64, 0u32, ((v125 as u64)));
												v129 = (((v127 as i64)) as u64);
												v131 = (v129.wrapping_shr(56u64 as u32) as u32);
												v133 = (v129.wrapping_shl(8u64 as u32) | 128u64);
												if ((((v133 & 9223372036854775808u64)) == 0u64)) {
													(v137, v138) = (v133, 0u32);
													'l53: loop {
														v139 = v137.wrapping_shl(1u64 as u32);
														v140 = v138.wrapping_add(1u32);
														if v95 {
															if ((((v139 & 9223372036854775808u64)) == 0u64)) {
																(v137, v138) = (v139, v140);
																continue 'l53;
															} else {
																v142 = v140;
																break 'b54;
															}
														} else {
															v142 = v140;
															break 'b54;
														}
													}
												} else {
													v142 = 0u32;
													break 'b54;
												}
											}
											v144 = if any(&v9) { v142.wrapping_add(1u32) } else { v110 };
											v146 = v91.wrapping_add(((v131 as u64)));
											v147 = (((v146 as u64)) as *const u8).read_unaligned();
											if ((v144 > ((v147 as u32)))) {
												(((v146 as u64)) as *mut u8).write_unaligned(((v144 as u8)));
												v121 = v144;
												break 'b46;
											} else {
												v121 = v144;
												break 'b46;
											}
										}
									}
									if v95 {
										v163 = v109.wrapping_add(1u32);
										if v95 {
											v166 = (v163 as u64);
											v167 = (((v97 as u64)) as *const u64).read_unaligned();
											if ((v166 < v167)) {
												(v109, v110) = (v163, v121);
												continue 'l40;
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
				} else {
					'b25: {
						v85 = v40.wrapping_mul(32u32);
						v86 = (v53 < 32u32);
						if v86 {
							v175 = v53;
							break 'b25;
						} else {
							v175 = 32u32;
							break 'b25;
						}
					}
					'b33: {
						v177 = v85.wrapping_add(v175).wrapping_sub(1u32);
						v178 = a0.wrapping_add(51536u64);
						v181 = v178.wrapping_add((((v177 as u64)).wrapping_mul(4u64)));
						v182 = (((v181 as u64)) as *const u32).read_unaligned();
						v183 = (v31 as u32);
						if ((v182 > v183)) {
							v186 = (((v181 as u64)) as *const u32).read_unaligned();
							v187 = v186.wrapping_sub(v183);
							v190 = v187;
							break 'b33;
						} else {
							v190 = 0u32;
							break 'b33;
						}
					}
					'b41: {
						(((v181 as u64)) as *mut u32).write_unaligned(v190);
						if v86 {
							v195 = v53;
							break 'b41;
						} else {
							v195 = 32u32;
							break 'b41;
						}
					}
					v196 = (((v181 as u64)) as *const u32).read_unaligned();
					if ((v196 == 0u32)) {
						v199 = a0.wrapping_add(80u64);
						v201 = v199.wrapping_add(((v40 as u64)));
						v202 = (((v201 as u64)) as *const u8).read_unaligned();
						if ((v195 >= ((v202 as u32)))) {
							v207 = ie1db1a0ea7bae38d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, v40);
							(((v201 as u64)) as *mut u8).write_unaligned(v207);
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
	}
}

/// `consolidate_ranges`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa26882a74419ff7(cx: Cx) {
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
	i84b759831cd7e9b2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `src_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa2d2a63a2a07ef6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v13: bool;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v40: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v73: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v107: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v77: R<1>;
	v0 = k;
	v8 = 0u32;
	v13 = false;
	v14 = a4.wrapping_mul(16u32);
	v16 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(v14 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(v14 as u32));
	v18 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(a4 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(a4 as u32));
	v20 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), a5));
	v23 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v20), 1);
	v25 = add_r(v16, sub_r(a5, v18));
	v28 = clt_r(sub_r(splat(a3 as u32), v16), splat(v14 as u32));
	v29 = bic_r(v0, v28);
	v31 = bsl_r(v29, add_r(v16, splat(v14 as u32)), splat(a3 as u32));
	(v33, v34, v35, v36, v37) = (v0, v16, splat(v8 as u32), splat(if v13 { u32::MAX } else { 0 }), v25);
	'l1: loop {
		'b6: {
			v38 = any(&v33);
			if v38 {
				v43 = clt_r(v34, v31);
				v44 = and_r(v33, v43);
				v45 = any(&v44);
				if v45 {
					'b10: {
						v49 = ceq_r(v34, v18);
						v50 = and_r(v44, v49);
						v51 = bic_r(v44, v50);
						v52 = any(&v51);
						if v52 {
							v57 = clt_r(sub_r(v31, v34), splat(a4 as u32));
							v58 = and_r(v51, v57);
							v59 = bic_r(v51, v57);
							v60 = bsl_r(v58, v31, v35);
							v62 = bsl_r(v59, add_r(v34, splat(a4 as u32)), v60);
							(v69, v70, v71, v72) = (v51, v34, v62, v36);
							'l9: loop {
								'b17: {
									v73 = any(&v69);
									if v73 {
										v80 = clt_r(v70, v71);
										v81 = and_r(v69, v80);
										v82 = any(&v81);
										if v82 {
											v86 = R(core::array::from_fn(|r| vshlq_u32(add_r(v70, v71).0[r], vdupq_n_s32(-1))));
											v88 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), v86));
											v91 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v81, v88), 1);
											v92 = i1681ed34de34d0be(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v81, splat64(a0 as u64), v91, v23);
											v93 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v92.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v94 = ceq_r(v92, splat((0i64 as i32) as u32));
											v98 = bsl_r(v81, orr_r(v93, and_r(v94, clt_r(v91, v23))), v72);
											v99 = v98;
											v100 = and_r(v81, v99);
											v101 = bic_r(v81, v99);
											v103 = bsl_r(v100, add_r(v86, splat(1u32 as u32)), v70);
											v104 = bsl_r(v101, v86, v71);
											(v69, v70, v71, v72) = (v81, v103, v104, v98);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v77 = bsl_r(v51, add_r(v37, sub_r(v70, v34)), v37);
								(v65, v66, v67) = (v62, v72, v77);
								break 'b10;
							}
						} else {
							(v65, v66, v67) = (v35, v36, v37);
							break 'b10;
						}
					}
					if v45 {
						v107 = add_r(v34, splat(a4 as u32));
						(v33, v34, v35, v36, v37) = (v44, v107, v65, v66, v67);
						continue 'l1;
					} else {
						v40 = v67;
						break 'b6;
					}
				} else {
					v40 = v37;
					break 'b6;
				}
			} else {
				v40 = v37;
				break 'b6;
			}
		}
		return v40;
	}
}

/// `semi_change_semi`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa3bafcb11e96e8f(cx: Cx) {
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
	i8fdb2c6a47ddb0e9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `text_utf8`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa45e6f66488ab1c(cx: Cx, k: R<1>, a0: u32, a1: u64) -> u32 {
	let mut v6: R<1>;
	let mut v26: u32;
	let mut v29: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v62: u32;
	'b3: {
		v6 = k;
		if ((a0 < 128u32)) {
			(((a1 as u64)) as *mut u32).write_unaligned(a0);
			v26 = 1u32;
			break 'b3;
		} else {
			if ((a0 < 2048u32)) {
				v29 = (192u32 | a0.wrapping_shr(6u32 as u32));
				(((a1 as u64)) as *mut u32).write_unaligned(((v29 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(8u32 as u32)))));
				v26 = 2u32;
				break 'b3;
			} else {
				if ((a0 < 65536u32)) {
					v39 = (224u32 | a0.wrapping_shr(12u32 as u32));
					v44 = (v39 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v44 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(16u32 as u32)))));
					v26 = 3u32;
					break 'b3;
				} else {
					v52 = (240u32 | a0.wrapping_shr(18u32 as u32));
					v57 = (v52 | (((128u32 | ((a0.wrapping_shr(12u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					v62 = (v57 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(16u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v62 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(24u32 as u32)))));
					v26 = 4u32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `k0_pass_keep_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa5a9c30fec2f4f3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v17: R<1>;
	let mut v50: u32;
	let mut v52: R<1>;
	let mut v66: i64;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v113: u32;
	let mut v114: bool;
	let mut v128: R<1>;
	let mut v125: u32;
	let mut v126: bool;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: u32;
	let mut v141: R<1>;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u64;
	let mut v142: R<1>;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v191: u64;
	let mut v192: u64;
	let mut v162: bool;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v172: i64;
	let mut v173: R<2>;
	let mut v175: u32;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: R<1>;
	let mut v188: u32;
	let mut v231: R<1>;
	let mut v232: u32;
	let mut v233: R<1>;
	let mut v241: R<1>;
	let mut v238: u32;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v207: u64;
	let mut v208: u64;
	let mut v209: u64;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v262: u64;
	let mut v264: u64;
	let mut v266: u64;
	let mut v268: u64;
	let mut v269: u32;
	let mut v274: u32;
	let mut v216: u32;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v288: u32;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: R<1>;
	let mut v222: u32;
	let mut v254: u32;
	let mut v277: R<1>;
	let mut v278: u32;
	let mut v279: R<2>;
	let mut v280: R<1>;
	let mut v281: u32;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v301: R<1>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v338: u32;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v320: u32;
	let mut v322: u32;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v341: u32;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v326: u32;
	let mut v351: u32;
	let mut v353: u32;
	let mut v355: u64;
	let mut v356: u32;
	let mut v365: u32;
	let mut v363: u32;
	let mut v369: u32;
	let mut v372: u32;
	let mut v373: u64;
	let mut v374: u64;
	let mut v375: u64;
	let mut v377: u64;
	let mut v378: u32;
	let mut v382: bool;
	let mut v386: u32;
	let mut v387: u32;
	let mut v393: u32;
	let mut v398: bool;
	let mut v406: u64;
	let mut v408: u32;
	let mut v410: R<1>;
	let mut v411: u32;
	let mut v412: R<2>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v652: u64;
	let mut v653: u64;
	let mut v438: R<1>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<2>;
	let mut v461: R<1>;
	let mut v462: R<2>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<2>;
	let mut v484: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v501: R<1>;
	let mut v502: u32;
	let mut v503: bool;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v511: u64;
	let mut v512: u64;
	let mut v513: u32;
	let mut v522: u32;
	let mut v525: R<1>;
	let mut v526: bool;
	let mut v576: R<1>;
	let mut v577: u32;
	let mut v565: R<1>;
	let mut v567: R<1>;
	let mut v568: R<2>;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v529: u32;
	let mut v580: R<2>;
	let mut v582: u64;
	let mut v585: R<1>;
	let mut v586: bool;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v593: R<1>;
	let mut v597: bool;
	let mut v644: u32;
	let mut v601: u32;
	let mut v609: R<1>;
	let mut v610: u32;
	let mut v611: R<1>;
	let mut v612: u32;
	let mut v613: R<1>;
	let mut v615: R<2>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v621: R<1>;
	let mut v622: bool;
	let mut v624: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v633: u32;
	v17 = k;
	v50 = 0u32;
	v52 = R([vdupq_n_u32(0); 1]);
	v66 = 0i64;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(8704);
	v77 = (cx.fp as u64).wrapping_add(14336);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(46592);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, a29);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v102 = a29.wrapping_sub(v86);
			v104 = ceq_r(a30, splat(0u32 as u32));
			v105 = and_r(v17, v104);
			v106 = any(&v105);
			if v106 {
				'b8: {
					v108 = a27.wrapping_add(0u64);
					v113 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v114 = (v102 >= v113);
					if v114 {
						v128 = splat(if v114 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v125 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v126 = (v125 != 0u32);
							if v126 {
								v141 = splat(if v126 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v137 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v139 = bsl_r(v105, splat(if ((v137 != 0u32)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
								v141 = v139;
								break 'b13;
							}
						}
						v142 = bsl_r(v105, v141, splat(if v114 { u32::MAX } else { 0 }));
						v128 = v142;
						break 'b8;
					}
				}
				v129 = v128;
				v130 = bic_r(v105, v129);
				v132 = (words1(bsl_r(v130, splat(0u32 as u32), splat(1u32 as u32)))[first(&v105) & 15] as u32);
				(((v108 as u64)) as *mut u32).write_unaligned(v132);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v118 = a27.wrapping_add(0u64);
		v119 = (((v118 as u64)) as *const u32).read_unaligned();
		v120 = (v119 != 0u32);
		if v120 {
			return ;
		} else {
			v146 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v147 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v146);
			v149 = (((v147.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v149 != 18446744073709551615u64)) {
				return ;
			} else {
				'b20: {
					v154 = (((v90.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v155 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v154);
					v157 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v158 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v157);
					if v106 {
						if v106 {
							v191 = v158.wrapping_add(328u64);
							v192 = (((v191 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v192 as u32)))) {
								(v164, v165, v166, v167) = (0u32, splat64(v66 as u64), splat(v50 as u32), splat(v50 as u32));
								'l25: loop {
									'b32: {
										v172 = (((v158.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v164)) as u64))) as u64)) as *const i64).read_unaligned();
										v173 = bsl_w(v105, splat64(v172 as u64), v165);
										v175 = (words1((lo::<1, 2>(v173)))[first(&v105) & 15] as u32);
										v176 = fla((cx.fp as u64).wrapping_add(30208), 16);
										zrob((cx.fp as u64).wrapping_add(30208), &v105, 16);
										{ let i = words1(iota(0)); stj_u32(v105, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30208)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v179 = fla((cx.fp as u64).wrapping_add(30212), 16);
										{ let i = words1(iota(0)); stj_u32(v105, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30212)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v181 = fla((cx.fp as u64).wrapping_add(30216), 16);
										{ let i = words1(iota(0)); stj_u32(v105, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v183 = fla((cx.fp as u64).wrapping_add(30220), 16);
										{ let i = words1(iota(0)); stj_u32(v105, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30220)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v185 = (l64(v176)[first(&v105) & 15] as u64);
										v186 = i680ee7875a66a1a3(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v105, v155, v175, 0u32, v185);
										v187 = bsl_r(v105, splat(v186 as u32), v166);
										v188 = v186;
										if ((v188 == 4294967295u32)) {
											break 'b32;
										} else {
											if v106 {
												(((v155.wrapping_add(((v188 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
												v207 = v155.wrapping_add(((v188.wrapping_add(8u32) as u64)));
												v208 = v155.wrapping_add(376u64);
												v209 = (((v208 as u64)) as *const u64).read_unaligned();
												(((v207 as u64)) as *mut u32).write_unaligned(((v209 as u32)));
												(((v208 as u64)) as *mut u64).write_unaligned(((v188 as u64)));
												break 'b32;
											} else {
												break 'b32;
											}
										}
									}
									if v106 {
										v216 = v164.wrapping_add(1u32);
										if v106 {
											v219 = (((v191 as u64)) as *const u64).read_unaligned();
											v220 = (v219 as u32);
											v221 = bsl_r(v105, splat(v220 as u32), v167);
											v222 = v220;
											if ((v216 < v222)) {
												(v164, v165, v166, v167) = (v216, v173, v187, v221);
												continue 'l25;
											} else {
												break 'b20;
											}
										} else {
											break 'b20;
										}
									} else {
										break 'b20;
									}
								}
							} else {
								break 'b20;
							}
						} else {
							break 'b20;
						}
					} else {
						break 'b20;
					}
				}
				v162 = any(&v17);
				if v162 {
					'b31: {
						if v162 {
							(v231, v232, v233) = (v17, 0u32, v52);
							'l30: loop {
								'b41: {
									v238 = (((base_on(&v231, (v147.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v232)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v238 == 4294967295u32)) {
										v247 = orr_r(v233, v231);
										v250 = v247;
										break 'b41;
									} else {
										v250 = v233;
										break 'b41;
									}
								}
								v251 = bic_r(v231, v250);
								v252 = any(&v251);
								if v252 {
									v254 = v232.wrapping_add(1u32);
									if v252 {
										if ((v254 < 8u32)) {
											(v231, v232, v233) = (v251, v254, v250);
											continue 'l30;
										} else {
											v241 = v250;
											break 'b31;
										}
									} else {
										v241 = v250;
										break 'b31;
									}
								} else {
									v241 = v250;
									break 'b31;
								}
							}
						} else {
							v241 = v52;
							break 'b31;
						}
					}
					v242 = bic_r(v17, v241);
					v243 = any(&v242);
					if v243 {
						'b50: {
							v262 = (cx.fp as u64).wrapping_add(29696);
							core::ptr::copy((v76 as u64) as *const u8, (v262 as u64) as *mut u8, 176);
							v264 = (((v93 as u64)) as *const u64).read_unaligned();
							v266 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v242, v262, ((v264 as u32)));
							v268 = (((v266.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v269 = (v268 as u32);
							v274 = (((v147.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v269)) as u64))) as u64)) as *const u32).read_unaligned();
							if v243 {
								if ((0u32 < v269)) {
									(v277, v278, v279, v280, v281) = (v242, 0u32, splat64(v66 as u64), splat(v50 as u32), 0u32);
									'l55: loop {
										'b63: {
											v282 = add_r(splat(v278 as u32), a30);
											v283 = clt_r(v282, splat(v269 as u32));
											v284 = v283;
											v285 = and_r(v277, v284);
											v286 = any(&v285);
											if v286 {
												v301 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v282), splat(0u32 as u32))));
												v304 = ld_u64((0u64.wrapping_add((v266 as u64))) as *const u8, ix_on(v285, v301), 1);
												v306 = bsl_w(v285, v304, v279);
												v308 = i9fdfcd98815cca2d(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v285, v155, (lo::<1, 2>(v306)));
												v310 = bsl_r(v285, ceq_r(v308, splat(4294967295u32 as u32)), v283);
												(v313, v314) = (v310, v306);
												break 'b63;
											} else {
												(v313, v314) = (v283, v279);
												break 'b63;
											}
										}
										v315 = v313;
										v316 = and_r(v277, v315);
										v317 = bic_r(v277, v315);
										v319 = bsl_r(v317, splat(0u32 as u32), bsl_r(v316, splat(1u32 as u32), v280));
										v320 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v277, v319, a30, a31, a27);
										v322 = if any(&v277) { v281.wrapping_add(v320) } else { v281 };
										v323 = bic_r(v277, v241);
										v324 = any(&v323);
										if v324 {
											v326 = v278.wrapping_add(a31);
											if v324 {
												if ((v326 < v269)) {
													(v277, v278, v279, v280, v281) = (v323, v326, v314, v319, v322);
													continue 'l55;
												} else {
													v288 = v322;
													break 'b50;
												}
											} else {
												v288 = v322;
												break 'b50;
											}
										} else {
											v288 = v322;
											break 'b50;
										}
									}
								} else {
									v288 = 0u32;
									break 'b50;
								}
							} else {
								v288 = 0u32;
								break 'b50;
							}
						}
						'b62: {
							v289 = bic_r(v242, v241);
							v290 = and_r(v289, v104);
							v291 = any(&v290);
							if v291 {
								(((v118 as u64)) as *mut u32).write_unaligned(v288);
								break 'b62;
							} else {
								break 'b62;
							}
						}
						'b68: {
							v338 = (((base_on(&v289, (v118 as u64)) as u64)) as *const u32).read_unaligned();
							if v291 {
								v341 = i43897a8d6c32ca87(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v290, v155, v338);
								v342 = bsl_r(v290, splat(v341 as u32), splat(0u32 as u32));
								v345 = v342;
								break 'b68;
							} else {
								v345 = splat(0u32 as u32);
								break 'b68;
							}
						}
						'b75: {
							if v291 {
								(((v118 as u64)) as *mut u32).write_unaligned((words1(v345)[last(&v290)] as u32));
								break 'b75;
							} else {
								break 'b75;
							}
						}
						'b78: {
							v351 = (((base_on(&v289, (v118 as u64)) as u64)) as *const u32).read_unaligned();
							v353 = i2518f02a26a37d22(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v289, v155, v338);
							v355 = (((base_on(&v289, (v155.wrapping_add(360u64) as u64)) as u64)) as *const u64).read_unaligned();
							v356 = (v355 as u32);
							if ((v356 == 0u32)) {
								v365 = 0u32;
								break 'b78;
							} else {
								v363 = (((base_on(&v289, (v155.wrapping_add(((v356.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v365 = v363;
								break 'b78;
							}
						}
						'b81: {
							if ((v353 != v365)) {
								v369 = 32u32.wrapping_add(4u32.wrapping_mul(v353));
								v372 = v369;
								break 'b81;
							} else {
								v372 = 0u32;
								break 'b81;
							}
						}
						'b84: {
							v373 = v155.wrapping_add(352u64);
							v374 = (((base_on(&v289, (v373 as u64)) as u64)) as *const u64).read_unaligned();
							v375 = 384u64.wrapping_add(v374);
							v377 = v375.wrapping_add(((v372 as u64)));
							v378 = v338.wrapping_sub(v351);
							v382 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v289, v101, 12u32, v377.wrapping_add((((v378 as u64)).wrapping_mul(64u64))));
							if v382 {
								v386 = 1u32;
								break 'b84;
							} else {
								v386 = 0u32;
								break 'b84;
							}
						}
						'b87: {
							v387 = i9c7ed6599ed86238(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v289, v386, a30, a31, a27);
							if v291 {
								(((v118 as u64)) as *mut u32).write_unaligned(v387);
								break 'b87;
							} else {
								break 'b87;
							}
						}
						v393 = (((base_on(&v289, (v118 as u64)) as u64)) as *const u32).read_unaligned();
						if ((v393 == 0u32)) {
							return ;
						} else {
							v398 = any(&v289);
							if v398 {
								'b94: {
									if ((v372 != 0u32)) {
										ia6b94552d08f5222(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v289, v155, v353, a30, a31);
										break 'b94;
									} else {
										break 'b94;
									}
								}
								'b99: {
									v406 = (((v373 as u64)) as *const u64).read_unaligned();
									v408 = 384u32.wrapping_add(((v406 as u32)));
									if v398 {
										if ((0u32 < v269)) {
											(v410, v411, v412, v413, v414, v415, v416, v417, v418, v419) = (v289, 0u32, splat64(v66 as u64), splat(v50 as u32), splat(0u32 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(0u32 as u32));
											'l100: loop {
												'b107: {
													v420 = add_r(splat(v411 as u32), a30);
													v421 = clt_r(v420, splat(v269 as u32));
													v422 = v421;
													v423 = and_r(v410, v422);
													v424 = any(&v423);
													if v424 {
														v438 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v420), splat(0u32 as u32))));
														v441 = ld_u64((0u64.wrapping_add((v266 as u64))) as *const u8, ix_on(v423, v438), 1);
														v443 = bsl_w(v423, v441, v412);
														v445 = bsl_r(v423, (lo::<1, 2>(v443)), splat(0u32 as u32));
														v446 = i9fdfcd98815cca2d(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v423, v155, v445);
														v447 = bsl_r(v423, v446, splat(4294967295u32 as u32));
														v449 = add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v420));
														v452 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v423, v449), 1);
														v453 = bsl_r(v423, v452, splat(0u32 as u32));
														(v456, v457, v458, v459) = (v447, v453, v445, v443);
														break 'b107;
													} else {
														(v456, v457, v458, v459) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v412);
														break 'b107;
													}
												}
												'b111: {
													v461 = and_r(v421, ceq_r(v456, splat(4294967295u32 as u32)));
													v462 = fla((cx.fp as u64).wrapping_add(26624), 8);
													v463 = v461;
													v464 = and_r(v410, v463);
													v465 = bic_r(v410, v463);
													v467 = bsl_r(v465, splat(0u32 as u32), bsl_r(v464, splat(1u32 as u32), v413));
													v468 = fla((cx.fp as u64).wrapping_add(26880), 8);
													iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v410, v467, a30, a31, a27);
													v470 = fla((cx.fp as u64).wrapping_add(32768), 8);
													cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(32768), &v410, 8);
													cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(26880), &v410, 8);
													v473 = fla((cx.fp as u64).wrapping_add(27136), 8);
													v474 = fla((cx.fp as u64).wrapping_add(27392), 8);
													iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v410, v457, a30, a31, a27);
													cpyb((cx.fp as u64).wrapping_add(27392), (cx.fp as u64).wrapping_add(32768), &v410, 8);
													cpyb((cx.fp as u64).wrapping_add(27136), (cx.fp as u64).wrapping_add(27392), &v410, 8);
													v479 = clt_r(v414, splat(v351 as u32));
													v480 = and_r(v410, v479);
													v481 = bic_r(v410, v479);
													v482 = sub_r(splat(v351 as u32), v414);
													v483 = fla((cx.fp as u64).wrapping_add(26628), 8);
													v484 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v486 = clt_r(v482, v484);
													v487 = and_r(v480, v486);
													v488 = bic_r(v480, v486);
													v489 = bsl_r(v487, v482, v415);
													v490 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v491 = bsl_r(v488, v490, v489);
													v493 = bsl_r(v481, splat(0u32 as u32), bsl_r(v480, v491, v416));
													v494 = and_r(v410, v104);
													v495 = any(&v494);
													if v495 {
														(v501, v502) = (v494, 0u32);
														'l110: loop {
															v503 = any(&v501);
															if v503 {
																v506 = clt_r(splat(v502 as u32), v493);
																v507 = and_r(v501, v506);
																v508 = any(&v507);
																if v508 {
																	v511 = v155.wrapping_add(376u64);
																	v512 = (((v511 as u64)) as *const u64).read_unaligned();
																	v513 = (v512 as u32);
																	(((a28.wrapping_add((((1u32.wrapping_add(v502) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v513);
																	v522 = (((v155.wrapping_add(((v513.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(((v511 as u64)) as *mut u64).write_unaligned(((v522 as u64)));
																	v525 = bic_r(v507, v241);
																	v526 = any(&v525);
																	if v526 {
																		v529 = v502.wrapping_add(1u32);
																		(v501, v502) = (v525, v529);
																		continue 'l110;
																	} else {
																		break 'b111;
																	}
																} else {
																	break 'b111;
																}
															} else {
																break 'b111;
															}
														}
													} else {
														break 'b111;
													}
												}
												'b120: {
													if v424 {
														'b124: {
															v532 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v533 = add_r(v414, v532);
															v535 = cne_r(v456, splat(4294967295u32 as u32));
															v536 = and_r(v423, v535);
															v537 = bic_r(v423, v535);
															v538 = bsl_r(v536, v456, v417);
															v540 = clt_r(v533, splat(v351 as u32));
															v541 = and_r(v537, v540);
															v542 = bic_r(v537, v540);
															v543 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v544 = add_r(splat(1u32 as u32), v543);
															v548 = ld_u32(base_on(&v541, 0u64.wrapping_add((a28 as u64))), ix_on(v541, v544), 4);
															v549 = bsl_r(v541, v548, v418);
															v553 = bsl_r(v542, add_r(splat(v408 as u32), mul_r(sub_r(v533, splat(v351 as u32)), splat(64u32 as u32))), v549);
															v554 = bsl_r(v537, v553, v538);
															v555 = ld_u32(((cx.fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v556 = add_r(v419, v555);
															v557 = add_r(v554, splat(4u32 as u32));
															{ let i = words1(v557); stj_u32(v423, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v424 {
																(v576, v577) = (v423, 0u32);
																'l123: loop {
																	v580 = add64(add64(splat64(v155 as u64), cat_w(v554, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																	v582 = (2u32.wrapping_mul(v577) as u64);
																	{ let i = words1(v554); stj_u16(v576, splat(0u16 as u32), |j| ((0u64.wrapping_add((v155 as u64)).wrapping_add(8u64).wrapping_add((v582 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v585 = bic_r(v576, v241);
																	v586 = any(&v585);
																	if v586 {
																		v601 = v577.wrapping_add(1u32);
																		if v586 {
																			if ((v601 < 4u32)) {
																				(v576, v577) = (v585, v601);
																				continue 'l123;
																			} else {
																				break 'b124;
																			}
																		} else {
																			break 'b124;
																		}
																	} else {
																		break 'b124;
																	}
																}
															} else {
																break 'b124;
															}
														}
														'b136: {
															v588 = bic_r(v423, v241);
															v589 = add_r(v554, splat(24u32 as u32));
															{ let i = words1(v589); stj_u32(v588, splat(8u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v593 = add_r(v554, splat(28u32 as u32));
															{ let i = words1(v593); stj_u32(v588, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v597 = any(&v588);
															if v597 {
																(v609, v610) = (v588, 0u32);
																'l135: loop {
																	v611 = add_r(v554, splat(32u32 as u32));
																	v612 = 4u32.wrapping_mul(v610);
																	v613 = add_r(v611, splat(v612 as u32));
																	v615 = add64(splat64(v155 as u64), cat_w(v613, R([vdupq_n_u32(0); 1])));
																	v617 = i6061c1cb429bb71e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v609, v147, v269, v274, add_r(v556, v457), v610);
																	v618 = i6061c1cb429bb71e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v609, v147, v269, v274, v556, v610);
																	{ let i = words1(v613); stj_u32(v609, sub_r(v617, v618), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v621 = bic_r(v609, v241);
																	v622 = any(&v621);
																	if v622 {
																		v633 = v610.wrapping_add(1u32);
																		if v622 {
																			if ((v633 < 8u32)) {
																				(v609, v610) = (v621, v633);
																				continue 'l135;
																			} else {
																				break 'b136;
																			}
																		} else {
																			break 'b136;
																		}
																	} else {
																		break 'b136;
																	}
																}
															} else {
																break 'b136;
															}
														}
														v624 = bic_r(v588, v241);
														{ let i = words1(v554); stj_u32(v624, v458, |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v628 = and_r(v624, v463);
														v629 = any(&v628);
														if v629 {
															i515bc6ff5cf9e887(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v628, v155, v554);
															(v563, v564) = (v554, v553);
															break 'b120;
														} else {
															(v563, v564) = (v554, v553);
															break 'b120;
														}
													} else {
														(v563, v564) = (v417, v418);
														break 'b120;
													}
												}
												v565 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
												v567 = bsl_r(v410, add_r(v414, v565), v414);
												v568 = fla((cx.fp as u64).wrapping_add(27140), 8);
												v569 = ld_u32(((cx.fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
												v571 = bsl_r(v410, add_r(v419, v569), v419);
												v573 = bic_r(v410, v241);
												v574 = any(&v573);
												if v574 {
													v644 = v411.wrapping_add(a31);
													if v574 {
														if ((v644 < v269)) {
															(v410, v411, v412, v413, v414, v415, v416, v417, v418, v419) = (v573, v644, v459, v467, v567, v491, v493, v563, v564, v571);
															continue 'l100;
														} else {
															break 'b99;
														}
													} else {
														break 'b99;
													}
												} else {
													break 'b99;
												}
											}
										} else {
											break 'b99;
										}
									} else {
										break 'b99;
									}
								}
								v426 = bic_r(v289, v241);
								v427 = and_r(v426, v104);
								v428 = any(&v427);
								if v428 {
									v652 = v155.wrapping_add(368u64);
									v653 = (((v652 as u64)) as *const u64).read_unaligned();
									(((v652 as u64)) as *mut u64).write_unaligned(v653.wrapping_add(((v338 as u64))));
									if ((v338 > v351)) {
										(((v373 as u64)) as *mut u64).write_unaligned(((v408.wrapping_add(v378.wrapping_mul(64u32)).wrapping_sub(384u32) as u64)));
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
					} else {
						return ;
					}
				} else {
					return ;
				}
			}
		}
	}
}

/// `probe_none`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa6be563d4e3b098(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v2: R<1>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	v2 = k;
	v26 = (cx.fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v26 as u64) as *mut u8, 176);
	v28 = fla((cx.fp as u64).wrapping_add(17408), 352);
	v29 = add64(v28, splat64(0u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(17408).wrapping_add(0u64), iota(0), 352), [(v26.wrapping_add(0u64) as u64); 16], &v2, 176);
	{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(176u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(264u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(272u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(280u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(288u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(296u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(300u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(304u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(308u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(312u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(316u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(320u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(324u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(328u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(332u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(336u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(344u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	return ;
}

/// `merge_segments`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaace95e2096e9b4b(cx: Cx) {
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
	i30baa5c40c0cdfb5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

