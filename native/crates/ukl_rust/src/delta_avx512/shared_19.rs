//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ix_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50467e76d713a0ea(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v37: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v68: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v97: R<1>;
	let mut v81: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v72: R<1>;
	v0 = k;
	v8 = 0u32;
	v12 = mul_r(a4, splat(16u32 as u32));
	v14 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v12); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v12);
	v16 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
	v21 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 1]))), v0);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), v12);
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, v12), a3);
	(v31, v32, v33, v34) = (v0, v14, splat(v8 as u32), v23);
	'l1: loop {
		'b6: {
			v35 = any(&v31);
			if v35 {
				v40 = clt_r(v32, v29);
				v41 = and_r(v31, v40);
				v42 = any(&v41);
				if v42 {
					'b10: {
						v46 = ceq_r(v32, v16);
						v47 = and_r(v41, v46);
						v48 = bic_r(v41, v47);
						v49 = any(&v48);
						if v49 {
							v54 = clt_r(sub_r(v29, v32), a4);
							v55 = and_r(v48, v54);
							v56 = bic_r(v48, v54);
							v57 = bsl_r(v55, v29, v33);
							v59 = bsl_r(v56, add_r(v32, a4), v57);
							(v65, v66, v67) = (v48, v32, v59);
							'l9: loop {
								'b17: {
									v68 = any(&v65);
									if v68 {
										v75 = clt_r(v66, v67);
										v76 = and_r(v65, v75);
										v77 = any(&v76);
										if v77 {
											v81 = R(core::array::from_fn(|r| vshlq_u32(add_r(v66, v67).0[r], vdupq_n_s32(-1))));
											v86 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v81)), R([vdupq_n_u32(0); 1]))), v76);
											v87 = i388560139c8521a4(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v76, a0, v86, v21);
											v88 = v87;
											v89 = and_r(v76, v88);
											v90 = bic_r(v76, v88);
											v92 = bsl_r(v89, add_r(v81, splat(1u32 as u32)), v66);
											v93 = bsl_r(v90, v81, v67);
											(v65, v66, v67) = (v76, v92, v93);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v72 = bsl_r(v48, add_r(v34, sub_r(v66, v32)), v34);
								(v62, v63) = (v59, v72);
								break 'b10;
							}
						} else {
							(v62, v63) = (v33, v34);
							break 'b10;
						}
					}
					if v42 {
						v97 = bsl_r(v41, add_r(v32, a4), v32);
						(v31, v32, v33, v34) = (v41, v97, v62, v63);
						continue 'l1;
					} else {
						v37 = v63;
						break 'b6;
					}
				} else {
					v37 = v34;
					break 'b6;
				}
			} else {
				v37 = v34;
				break 'b6;
			}
		}
		return v37;
	}
}

/// `merge_rowsout_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i509eda1007307fa2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v143 = i1cb95fff31ecc09e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `enc_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50a48bbd5bf5cd18(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v7: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v36: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v77: R<1>;
	'b5: {
		v2 = k;
		v7 = 0u32;
		v12 = (l64(a0)[first(&v2) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			v19 = ceq_r(a2, splat(0u32 as u32));
			v20 = and_r(v2, v19);
			v21 = bic_r(v2, v20);
			v22 = any(&v21);
			if v22 {
				(v30, v31, v32, v33) = (v21, splat(0u32 as u32), splat(v7 as u32), splat(if false { u32::MAX } else { 0 }));
				'l6: loop {
					'b11: {
						v34 = any(&v30);
						if v34 {
							v51 = clt_r(a1, splat(8u32 as u32));
							v52 = and_r(v30, v51);
							v53 = bic_r(v30, v51);
							v55 = bsl_r(v53, splat(8u32 as u32), bsl_r(v52, a1, v32));
							v57 = clt_r(v31, v55);
							v58 = and_r(v30, v57);
							v59 = any(&v58);
							if v59 {
								v62 = v33;
								v63 = bic_r(v58, v62);
								v67 = lda_u8(add64(a0, cat_w(add_r(splat(48u32 as u32), v31), R([vdupq_n_u32(0); 1]))), v63);
								v71 = bsl_r(v58, orr_r(v33, ceq_r(v67, a2)), v33);
								v72 = bic_r(v58, v20);
								v73 = any(&v72);
								if v73 {
									v77 = bsl_r(v72, add_r(v31, splat(1u32 as u32)), v31);
									(v30, v31, v32, v33) = (v72, v77, v55, v71);
									continue 'l6;
								} else {
									v36 = v71;
									break 'b11;
								}
							} else {
								v36 = v33;
								break 'b11;
							}
						} else {
							v36 = v33;
							break 'b11;
						}
					}
					v38 = ceq_r(v36, R([vdupq_n_u32(0); 1]));
					v39 = bic_r(v21, v38);
					v41 = lda_u8(add64(a0, splat64(48u64 as u64)), v39);
					v44 = ceq_r(v41, splat(0u32 as u32));
					v45 = bic_r(v39, v44);
					v48 = bsl_r(v21, bsl_r(v39, bsl_r(v45, splat(0u32 as u32), splat(1u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
					v26 = v48;
					break 'b5;
				}
			} else {
				v26 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v24 = i9b9bfa6fb8be0de0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `stats_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50b1134b0a195db5(cx: Cx, k: R<1>, a0: R<2>, a1: u64) {
	let mut v4: R<1>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v30: u64;
	let mut v33: R<2>;
	let mut v35: u64;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v53: u64;
	let mut v54: R<2>;
	let mut v60: R<1>;
	let mut v70: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v75: bool;
	let mut v77: u32;
	let mut v57: R<2>;
	v4 = k;
	v19 = lda_u64(add64(a0, splat64(184u64 as u64)), v4);
	v21 = lda_u32(add64(v19, splat64(0u64 as u64)), v4);
	v22 = fla((cx.fp as u64).wrapping_add(6912), 280);
	v23 = add64(v22, splat64(40u64 as u64));
	v24 = fla((cx.fp as u64).wrapping_add(16128), 240);
	ife9f21135fae198f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v4, a0, a1);
	v26 = fla((cx.fp as u64).wrapping_add(50176), 240);
	cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(50176), &v4, 240);
	cpy(at((cx.fp as u64).wrapping_add(6912).wrapping_add(40u64), iota(0), 280), at((cx.fp as u64).wrapping_add(16128), iota(0), 240), &v4, 240);
	v30 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v4, splat(((v30 as u32)) as u32), |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(6916), 280);
	v35 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v4, splat(((v35 as u32)) as u32), |j| (((cx.fp as u64).wrapping_add(6916)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(6920), 280);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v4, splat(((v40 as u32)) as u32), |j| (((cx.fp as u64).wrapping_add(6920)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(6924), 280);
	{ let i = words1(iota(0)); stj_u32(v4, v21, |j| (((cx.fp as u64).wrapping_add(6924)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(6928), 280);
	{ let i = words1(iota(0)); stj_u32(v4, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(6928)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v47 = fla((cx.fp as u64).wrapping_add(6932), 280);
	{ let i = words1(iota(0)); stj_u32(v4, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(6932)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v50 = 0u32;
	'l1: loop {
		'b4: {
			v51 = add64(v22, splat64(24u64 as u64));
			v53 = ((v50 as u64)).wrapping_mul(4u64);
			v54 = add64(v51, splat64(v53 as u64));
			if ((v50 == 0u32)) {
				v60 = i2b9bde1ca668e064(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v4, v23);
				v70 = v60;
				break 'b4;
			} else {
				v63 = ld_u32(((cx.fp as u64).wrapping_add(6912).wrapping_add((v53 as u64))) as *const u8, iota(0), 280);
				v65 = add_r(add_r(v63, splat(40u32 as u32)), splat(0u32 as u32));
				v68 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v4, v65), 1);
				v70 = v68;
				break 'b4;
			}
		}
		'b9: {
			{ let i = words1(iota(0)); stj_u32(v4, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v70, splat(1024u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-10)))), |j| (((cx.fp as u64).wrapping_add(6912).wrapping_add(24u64).wrapping_add((v53 as u64))).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
			v75 = any(&v4);
			if v75 {
				v77 = v50.wrapping_add(1u32);
				if v75 {
					if ((v77 < 3u32)) {
						v50 = v77;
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
		v57 = fla((cx.fp as u64).wrapping_add(24064), 280);
		cpyb((cx.fp as u64).wrapping_add(24064), (cx.fp as u64).wrapping_add(6912), &v4, 280);
		return ;
	}
}

/// `merge_encplan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50f6a9e2ef90d938(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v143 = i90d50f1e99db9fa7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `ukl_atomic_add_at`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5118b47317156422(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v6 = { let b = bits(&v0); let x = (a2 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(((a1 as u64))) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
	return v6;
}

/// `sk_atomic_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51355a7becee6073(cx: Cx, k: R<1>, a0: u64) {
	let mut v0: R<1>;
	let mut v2: u32;
	let mut v3: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	v0 = k;
	v2 = 0u32;
	v3 = R([vdupq_n_u32(0); 1]);
	v6 = (((a0 as u64)) as *const u32).read_unaligned();
	(v8, v9, v10, v11) = (v0, splat(v6 as u32), splat(v2 as u32), v3);
	'l1: loop {
		v12 = any(&v8);
		if v12 {
			v15 = cne_r(v9, splat(0u32 as u32));
			v16 = and_r(v8, v15);
			v17 = any(&v16);
			if v17 {
				v21 = { let a = [(a0 as u64); 16]; let xs = words1(v9); let ys = words1(sub_r(v9, splat(1u32 as u32))); let b = bits(&v16); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v22 = bsl_r(v16, v21, v10);
				v24 = ceq_r(v22, v9);
				v25 = and_r(v16, v24);
				v26 = orr_r(v11, v25);
				v27 = bic_r(v16, v26);
				v28 = bsl_r(v27, v22, v9);
				(v8, v9, v10, v11) = (v27, v28, v22, v26);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `text_ascii`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51467cab82ad1503(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: u32;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v24: R<1>;
	let mut v47: R<1>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v6 = 0u32;
	v10 = add_r(a1, splat(a3 as u32));
	v12 = clt_r(v10, a2);
	v13 = bic_r(v0, v12);
	v14 = bsl_r(v13, a2, v10);
	(v16, v17, v18, v19) = (v0, a1, splat(v6 as u32), v5);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v14);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v35 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v17), 1);
					v38 = cge_r(v35, splat(128u32 as u32));
					v39 = and_r(v29, v38);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v18);
					v41 = orr_r(v19, v39);
					v42 = bic_r(v29, v41);
					v43 = any(&v42);
					if v43 {
						v47 = bsl_r(v42, add_r(v17, splat(1u32 as u32)), v17);
						(v16, v17, v18, v19) = (v42, v47, v40, v41);
						continue 'l1;
					} else {
						(v22, v23) = (v41, v40);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v0, v22);
		return bsl_r(v24, v14, v23);
	}
}

/// `phase_ixopen`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i516d1e00b689b713(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v2: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v94: R<1>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v152: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v201: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v263: R<1>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v240: R<1>;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	v2 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v26 = fla((cx.fp as u64).wrapping_add(256), 472);
	cpy(at((cx.fp as u64).wrapping_add(256), iota(0), 472), l64(a1), &v2, 472);
	(v29, v30, v31, v32, v33, v34) = (v2, splat(0u32 as u32), v8, splat(v7 as u32), splat(v7 as u32), splat(v7 as u32));
	'l1: loop {
		v35 = any(&v29);
		if v35 {
			v37 = ld_u32(((cx.fp as u64).wrapping_add(256)) as *const u8, iota(0), 472);
			v39 = clt_r(v30, v37);
			v40 = and_r(v29, v39);
			v41 = any(&v40);
			if v41 {
				v44 = if049e1b0fd98f8d0(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v40, a0, v26, v30);
				v45 = add64(v26, splat64(16u64 as u64));
				v46 = cat_w(v30, R([vdupq_n_u32(0); 1]));
				v47 = mul64(v46, splat64(4u64 as u64));
				v49 = lda_u32(add64(v45, v47), v40);
				v50 = add_r(v44, splat(0u32 as u32));
				{ let i = words1(v50); stj_u32(v40, v49, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				(v56, v57) = (v40, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v58 = any(&v56);
						if v58 {
							v69 = clt_r(v57, v49);
							v70 = and_r(v56, v69);
							v71 = any(&v70);
							if v71 {
								v76 = add64(add64(splat64(a0 as u64), cat_w(v44, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
								v79 = add64(v76, cat_w(mul_r(splat(2u32 as u32), v57), R([vdupq_n_u32(0); 1])));
								v80 = add64(v26, splat64(56u64 as u64));
								v82 = add64(v80, mul64(v46, splat64(32u64 as u64)));
								v86 = lda_u32(add64(v82, mul64(cat_w(v57, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v70);
								sta_u16(v79, v70, and_r(v86, splat(0xffff)));
								v89 = bic_r(v70, v31);
								v90 = any(&v89);
								if v90 {
									v94 = bsl_r(v89, add_r(v57, splat(1u32 as u32)), v57);
									(v56, v57) = (v89, v94);
									continue 'l6;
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
					'b18: {
						v60 = bic_r(v40, v31);
						v61 = fla((cx.fp as u64).wrapping_add(260), 472);
						v62 = ld_u32(((cx.fp as u64).wrapping_add(260)) as *const u8, iota(0), 472);
						v64 = cge_r(v30, v62);
						v65 = and_r(v60, v64);
						v66 = any(&v65);
						if v66 {
							'b19: {
								v99 = lda_u32(add64(add64(v26, splat64(36u64 as u64)), v47), v65);
								v102 = cne_r(and_r(v99, splat(2u32 as u32)), splat(0u32 as u32));
								v103 = and_r(v65, v102);
								v104 = bic_r(v65, v102);
								v105 = any(&v103);
								if v105 {
									v116 = fla((cx.fp as u64).wrapping_add(476), 472);
									v117 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
									v121 = bsl_r(v103, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v117, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), v32);
									v124 = v121;
									break 'b19;
								} else {
									v124 = v32;
									break 'b19;
								}
							}
							v125 = bsl_r(v104, splat(0u32 as u32), v124);
							v128 = cne_r(and_r(v99, splat(4u32 as u32)), splat(0u32 as u32));
							v129 = and_r(v65, v128);
							v130 = bic_r(v65, v128);
							v131 = fla((cx.fp as u64).wrapping_add(476), 472);
							v132 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
							v134 = bsl_r(v130, splat(0u32 as u32), bsl_r(v129, v132, v33));
							v135 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
							v137 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v65, a2, 1u32, mul_r(splat(4u32 as u32), v135), 8u32);
							v139 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v65, a2, 1u32, mul_r(splat(8u32 as u32), v125), 8u32);
							v140 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v65, a2, 1u32, v134, 8u32);
							v141 = ceq_r(v137, splat(4294967295u32 as u32));
							v143 = orr_r(v141, ceq_r(v139, splat(4294967295u32 as u32)));
							v146 = orr_r(v143, ceq_r(v140, splat(4294967295u32 as u32)));
							v147 = and_r(v65, v146);
							v148 = orr_r(v31, v147);
							v149 = bic_r(v65, v148);
							v150 = any(&v149);
							if v150 {
								v152 = add_r(v44, splat(4u32 as u32));
								{ let i = words1(v152); stj_u32(v149, splat(2u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v156 = add_r(v44, splat(40u32 as u32));
								v157 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v149, a0, v156, v137, v157, 4u32);
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v149, a0, add_r(v44, splat(56u32 as u32)), v139, v125, 8u32);
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v149, a0, add_r(v44, splat(72u32 as u32)), v140, v134, 1u32);
								(v108, v109, v110, v111) = (v149, v148, v125, v134);
								break 'b18;
							} else {
								(v108, v109, v110, v111) = (v8, v148, v125, v134);
								break 'b18;
							}
						} else {
							(v108, v109, v110, v111) = (v8, v31, v32, v33);
							break 'b18;
						}
					}
					'b26: {
						v112 = bic_r(v60, v108);
						v113 = bic_r(v112, v109);
						v114 = any(&v113);
						if v114 {
							'b27: {
								v165 = ceq_r(v49, splat(1u32 as u32));
								v166 = v165;
								v167 = and_r(v113, v166);
								v168 = fla((cx.fp as u64).wrapping_add(472), 472);
								v169 = ld_u32(((cx.fp as u64).wrapping_add(472)) as *const u8, iota(0), 472);
								v170 = add_r(v169, splat(32u32 as u32));
								v173 = ld_u32(base_on(&v167, 0u64.wrapping_add((a0 as u64))), ix_on(v167, v170), 1);
								v175 = and_r(v165, ceq_r(v173, splat(1u32 as u32)));
								v176 = v175;
								v177 = and_r(v113, v176);
								v178 = ld_u32(((cx.fp as u64).wrapping_add(472)) as *const u8, iota(0), 472);
								v182 = ld_u16(base_on(&v177, 0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)), ix_on(v177, v178), 1);
								v183 = v182;
								v184 = add64(v26, splat64(56u64 as u64));
								v188 = lda_u32(add64(add64(v184, mul64(v46, splat64(32u64 as u64))), splat64(0u64 as u64)), v177);
								v191 = and_r(v175, ceq_r(v183, v188));
								v192 = and_r(v113, v191);
								v193 = any(&v192);
								if v193 {
									v201 = add_r(v44, splat(4u32 as u32));
									{ let i = words1(v201); stj_u32(v192, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v205 = orr_r(v108, v192);
									v208 = v205;
									break 'b27;
								} else {
									v208 = v108;
									break 'b27;
								}
							}
							v209 = bic_r(v113, v208);
							v210 = bic_r(v209, v109);
							v211 = any(&v210);
							if v211 {
								v213 = fla((cx.fp as u64).wrapping_add(484), 472);
								v214 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 472);
								v217 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v210, a2, 1u32, mul_r(splat(4u32 as u32), add_r(v214, splat(1u32 as u32))), 8u32);
								v218 = fla((cx.fp as u64).wrapping_add(476), 472);
								v219 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
								v221 = cgt_r(v219, splat(1u32 as u32));
								v222 = and_r(v210, v221);
								v223 = bic_r(v210, v221);
								v224 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
								v226 = bsl_r(v223, splat(1u32 as u32), bsl_r(v222, v224, v34));
								v228 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v210, a2, 1u32, mul_r(splat(8u32 as u32), v226), 8u32);
								v229 = ceq_r(v217, splat(4294967295u32 as u32));
								v232 = orr_r(v229, ceq_r(v228, splat(4294967295u32 as u32)));
								v233 = and_r(v210, v232);
								v234 = orr_r(v109, v233);
								v235 = bic_r(v210, v208);
								v236 = bic_r(v235, v234);
								v237 = any(&v236);
								if v237 {
									v240 = add_r(v44, splat(24u32 as u32));
									v242 = add64(splat64(a0 as u64), cat_w(v240, R([vdupq_n_u32(0); 1])));
									v243 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 472);
									{ let i = words1(v240); stj_u64(v236, cat_w(sub_r(v243, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v247 = add_r(v44, splat(32u32 as u32));
									v248 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 472);
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v236, a0, v247, v217, add_r(v248, splat(1u32 as u32)), 4u32);
									v251 = add_r(v44, splat(40u32 as u32));
									v252 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v236, a0, v251, v228, v252, 4u32);
									v254 = add_r(v44, splat(48u32 as u32));
									v255 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
									v257 = add_r(v228, mul_r(splat(4u32 as u32), v255));
									v258 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v236, a0, v254, v257, v258, 4u32);
									(v196, v197) = (v234, v226);
									break 'b26;
								} else {
									(v196, v197) = (v234, v226);
									break 'b26;
								}
							} else {
								(v196, v197) = (v109, v34);
								break 'b26;
							}
						} else {
							(v196, v197) = (v109, v34);
							break 'b26;
						}
					}
					v198 = bic_r(v40, v196);
					v199 = any(&v198);
					if v199 {
						v263 = bsl_r(v198, add_r(v30, splat(1u32 as u32)), v30);
						(v29, v30, v31, v32, v33, v34) = (v198, v263, v196, v110, v111, v197);
						continue 'l1;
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

/// `delta_batch_in`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51bb240535e77173(cx: Cx) {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<1>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i91d9f29e655dc068(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, v2, v3, v4, v40);
	return;
}

/// `merge_enc_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51c0aa9d24595903(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v38: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v54: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u32;
	'b3: {
		v2 = k;
		v8 = (cx.fp as u64).wrapping_add(7424);
		v9 = (cx.fp as u64).wrapping_add(14080);
		i422977d21a9dceb0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v11 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
		v14 = (cx.fp as u64).wrapping_add(20736);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v16);
		v18 = (cx.fp as u64).wrapping_add(7628);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(22784);
		i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v17, v19);
		v22 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v14 as u64) as *mut u8, 64);
		v25 = (((v15 as u64)) as *const u32).read_unaligned();
		v26 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(25088);
		v29 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v30 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v29);
		v31 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v14 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v33 = (((v31 as u64)) as *const u64).read_unaligned();
		v35 = (((v33.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v36 = (cx.fp as u64).wrapping_add(28416);
		i418f871f84ca4c3b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v30, v8, v35);
		v38 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v38 as u64) as *const u8, (v36 as u64) as *mut u8, 104);
		core::ptr::copy((v36 as u64) as *const u8, (v27 as u64) as *mut u8, 104);
		core::ptr::copy((v14 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v42 = (((v31 as u64)) as *const u64).read_unaligned();
		v44 = (((v42.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v44 != 0u32)) {
			v54 = 0u32;
			break 'b3;
		} else {
			v48 = (cx.fp as u64).wrapping_add(25188);
			v49 = (((v48 as u64)) as *const u32).read_unaligned();
			v50 = (cx.fp as u64).wrapping_add(25176);
			v51 = (((v50 as u64)) as *const u32).read_unaligned();
			v52 = v49.wrapping_mul(v51);
			v54 = v52;
			break 'b3;
		}
	}
	return v54;
}

/// `claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51d8653eda2a1eff(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20, v21) = (v1, splat(v15 as u32), splat(v7 as u32), v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v23 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v26 = and_r(v23, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v27 = cat_w(v26, R([vdupq_n_u32(0); 1]));
			v30 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v27, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
			v33 = and_r(v17, v32);
			v34 = bsl_r(v33, splat(4294967295u32 as u32), v19);
			v35 = orr_r(v20, v33);
			v36 = bic_r(v17, v35);
			v37 = any(&v36);
			if v37 {
				v40 = { let a = [(v14 as u64); 16]; let xs = words1(v18); let ys = words1(add_r(v26, a2)); let b = bits(&v36); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = bsl_r(v36, v40, v21);
				v43 = ceq_r(v41, v18);
				v44 = and_r(v36, v43);
				v45 = bsl_r(v44, v26, v34);
				v46 = orr_r(v35, v44);
				v47 = bic_r(v36, v46);
				v48 = bsl_r(v47, v41, v18);
				(v51, v52, v53, v54) = (v46, v48, v45, v41);
				break 'b4;
			} else {
				(v51, v52, v53, v54) = (v35, v18, v34, v21);
				break 'b4;
			}
		}
		v55 = bic_r(v17, v51);
		v56 = any(&v55);
		if v56 {
			(v17, v18, v19, v20, v21) = (v55, v52, v53, v51, v54);
			continue 'l1;
		} else {
			return v53;
		}
	}
}

/// `refs_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51f85a2f8ee43301(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 15] as u64);
				v62 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 15] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `phase_bloom_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5202914cb161068d(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<2>, a3: R<1>) {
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
	v22 = i0c8131fb16078fb0(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, v21, v19);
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
			v36 = i48049f154baa77e8(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, v32, v33, v22, bsl_r(v3, { let w0 = words1(a3); let w1 = words1(v34); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])));
			v37 = i0e6d23614cb83cd9(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, 0u64, 0u32, v36);
			v38 = lda_u64(v20, v3);
			v39 = mul_r(v19, v29);
			v41 = lo::<1, 2>(shr64(v36, (32u64 as u32) % 64));
			v45 = ia7a8020c10e27be2(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, splat64(a1 as u64), v38, v29, add_r(v39, and_r(v41, sub_r(v29, splat(1u32 as u32)))));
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

/// `px_hash_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i522af1cc5d1e9e2c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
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
				v30 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v24, a0, a1, v18);
				v31 = v30;
				v35 = bsl_r(v24, mul_r(eor_r(v19, (lo::<1, 2>(v31))), splat(2246822519u32 as u32)), v19);
				v40 = bsl_r(v24, mul_r(eor_r(v35, (lo::<1, 2>(shr64(v31, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v19);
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

/// `wave_retract_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i524a0c83849e6844(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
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
	let mut v124: u64;
	let mut v125: u32;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v137: u32;
	let mut v141: u32;
	let mut v149: u32;
	let mut v144: u32;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v162: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v172: u64;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v191: u32;
	let mut v195: u32;
	let mut v177: u32;
	let mut v203: u32;
	let mut v198: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v216: u32;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v226: u64;
	let mut v239: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u32;
	let mut v245: u32;
	let mut v249: u32;
	let mut v231: u32;
	let mut v257: u32;
	let mut v252: u32;
	let mut v259: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v264: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v270: u32;
	let mut v273: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v276: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v280: u64;
	let mut v293: u64;
	let mut v294: u32;
	let mut v295: u64;
	let mut v297: u32;
	let mut v299: u32;
	let mut v303: u32;
	let mut v285: u32;
	let mut v311: u32;
	let mut v306: u32;
	let mut v313: u32;
	let mut v314: u64;
	let mut v315: u32;
	let mut v318: u64;
	let mut v319: u32;
	let mut v320: u64;
	let mut v324: u32;
	let mut v327: u64;
	let mut v328: u32;
	let mut v329: u64;
	let mut v330: u64;
	let mut v331: u32;
	let mut v332: u64;
	let mut v334: u64;
	let mut v347: u64;
	let mut v348: u32;
	let mut v349: u64;
	let mut v351: u32;
	let mut v353: u32;
	let mut v357: u32;
	let mut v339: u32;
	let mut v365: u32;
	let mut v360: u32;
	let mut v367: u32;
	let mut v368: u64;
	let mut v369: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v378: u32;
	let mut v381: u64;
	let mut v382: u32;
	let mut v383: u64;
	let mut v384: u64;
	let mut v385: u32;
	let mut v386: u64;
	let mut v388: u64;
	let mut v401: u64;
	let mut v402: u32;
	let mut v403: u64;
	let mut v405: u32;
	let mut v407: u32;
	let mut v411: u32;
	let mut v393: u32;
	let mut v419: u32;
	let mut v414: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v423: u32;
	let mut v426: u64;
	let mut v427: u32;
	let mut v428: u64;
	let mut v432: u32;
	let mut v435: u64;
	let mut v436: u32;
	let mut v437: u64;
	let mut v438: u64;
	let mut v439: u32;
	let mut v440: u64;
	let mut v442: u64;
	let mut v455: u64;
	let mut v456: u32;
	let mut v457: u64;
	let mut v459: u32;
	let mut v461: u32;
	let mut v465: u32;
	let mut v447: u32;
	let mut v473: u32;
	let mut v468: u32;
	let mut v475: u32;
	let mut v476: u64;
	let mut v477: u32;
	let mut v480: u64;
	let mut v481: u32;
	let mut v482: u64;
	let mut v486: u32;
	let mut v489: u64;
	let mut v490: u32;
	let mut v491: u64;
	let mut v492: u64;
	let mut v493: u32;
	let mut v494: u64;
	let mut v496: u64;
	let mut v509: u64;
	let mut v510: u32;
	let mut v511: u64;
	let mut v513: u32;
	let mut v515: u32;
	let mut v519: u32;
	let mut v501: u32;
	let mut v522: u32;
	let mut v524: u32;
	let mut v525: u64;
	let mut v526: u32;
	let mut v529: u64;
	let mut v530: u32;
	let mut v531: u64;
	let mut v535: u32;
	let mut v538: u64;
	let mut v539: u32;
	let mut v540: u64;
	let mut v541: u64;
	let mut v542: u32;
	let mut v543: u64;
	let mut v545: u64;
	let mut v550: u32;
	v11 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64).wrapping_add(7936);
	v66 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(16u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v11, v100);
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
		v111 = and_r(v11, v110);
		v112 = bic_r(v11, v111);
		v113 = any(&v112);
		if v113 {
			'b15: {
				v124 = v82.wrapping_add(16u64);
				v125 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v125.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b17: {
						v131 = v79.wrapping_add(0u64);
						v132 = (((v131 as u64)) as *const u32).read_unaligned();
						v133 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v132);
						v135 = (((v133.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v137 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v141 = v135.wrapping_add(128u32.wrapping_mul(v137.wrapping_mul(8u32).wrapping_add(0u32)));
						if v113 {
							v149 = 0u32;
							'l16: loop {
								v151 = (((v79.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v152 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v151);
								v153 = 4u32.wrapping_mul(v149);
								v156 = v152.wrapping_add(((344u32.wrapping_add(v153) as u64)));
								v157 = (((v131 as u64)) as *const u32).read_unaligned();
								v158 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v157);
								v162 = (((v158.wrapping_add(((v141.wrapping_add(v153) as u64))) as u64)) as *const u32).read_unaligned();
								(((v156 as u64)) as *mut u32).write_unaligned(v162);
								if v113 {
									v177 = v149.wrapping_add(1u32);
									if v113 {
										if ((v177 < 32u32)) {
											v149 = v177;
											continue 'l16;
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
						} else {
							break 'b17;
						}
					}
					v165 = v79.wrapping_add(8u64);
					v166 = (((v165 as u64)) as *const u32).read_unaligned();
					v167 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v166);
					v168 = (((v65 as u64)) as *const u64).read_unaligned();
					v169 = (((v165 as u64)) as *const u32).read_unaligned();
					v170 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v168, v169);
					v172 = (((v170.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i34f8d0fc56527a3f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v167, v172);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b24: {
				v144 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v144.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					'b28: {
						v185 = v79.wrapping_add(0u64);
						v186 = (((v185 as u64)) as *const u32).read_unaligned();
						v187 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v186);
						v189 = (((v187.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v191 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v195 = v189.wrapping_add(128u32.wrapping_mul(v191.wrapping_mul(8u32).wrapping_add(1u32)));
						if v113 {
							v203 = 0u32;
							'l27: loop {
								v205 = (((v79.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v206 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v205);
								v207 = 4u32.wrapping_mul(v203);
								v210 = v206.wrapping_add(((344u32.wrapping_add(v207) as u64)));
								v211 = (((v185 as u64)) as *const u32).read_unaligned();
								v212 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v211);
								v216 = (((v212.wrapping_add(((v195.wrapping_add(v207) as u64))) as u64)) as *const u32).read_unaligned();
								(((v210 as u64)) as *mut u32).write_unaligned(v216);
								if v113 {
									v231 = v203.wrapping_add(1u32);
									if v113 {
										if ((v231 < 32u32)) {
											v203 = v231;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					v219 = v79.wrapping_add(12u64);
					v220 = (((v219 as u64)) as *const u32).read_unaligned();
					v221 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v220);
					v222 = (((v65 as u64)) as *const u64).read_unaligned();
					v223 = (((v219 as u64)) as *const u32).read_unaligned();
					v224 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v222, v223);
					v226 = (((v224.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i34f8d0fc56527a3f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v221, v226);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b37: {
				v198 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v198.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					'b41: {
						v239 = v79.wrapping_add(0u64);
						v240 = (((v239 as u64)) as *const u32).read_unaligned();
						v241 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v240);
						v243 = (((v241.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v245 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v249 = v243.wrapping_add(128u32.wrapping_mul(v245.wrapping_mul(8u32).wrapping_add(2u32)));
						if v113 {
							v257 = 0u32;
							'l40: loop {
								v259 = (((v79.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v260 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v259);
								v261 = 4u32.wrapping_mul(v257);
								v264 = v260.wrapping_add(((344u32.wrapping_add(v261) as u64)));
								v265 = (((v239 as u64)) as *const u32).read_unaligned();
								v266 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v265);
								v270 = (((v266.wrapping_add(((v249.wrapping_add(v261) as u64))) as u64)) as *const u32).read_unaligned();
								(((v264 as u64)) as *mut u32).write_unaligned(v270);
								if v113 {
									v285 = v257.wrapping_add(1u32);
									if v113 {
										if ((v285 < 32u32)) {
											v257 = v285;
											continue 'l40;
										} else {
											break 'b41;
										}
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
						} else {
							break 'b41;
						}
					}
					v273 = v79.wrapping_add(16u64);
					v274 = (((v273 as u64)) as *const u32).read_unaligned();
					v275 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v274);
					v276 = (((v65 as u64)) as *const u64).read_unaligned();
					v277 = (((v273 as u64)) as *const u32).read_unaligned();
					v278 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v276, v277);
					v280 = (((v278.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i34f8d0fc56527a3f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v275, v280);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b50: {
				v252 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v252.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					'b54: {
						v293 = v79.wrapping_add(0u64);
						v294 = (((v293 as u64)) as *const u32).read_unaligned();
						v295 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v294);
						v297 = (((v295.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v299 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v303 = v297.wrapping_add(128u32.wrapping_mul(v299.wrapping_mul(8u32).wrapping_add(3u32)));
						if v113 {
							v311 = 0u32;
							'l53: loop {
								v313 = (((v79.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v314 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v313);
								v315 = 4u32.wrapping_mul(v311);
								v318 = v314.wrapping_add(((344u32.wrapping_add(v315) as u64)));
								v319 = (((v293 as u64)) as *const u32).read_unaligned();
								v320 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v319);
								v324 = (((v320.wrapping_add(((v303.wrapping_add(v315) as u64))) as u64)) as *const u32).read_unaligned();
								(((v318 as u64)) as *mut u32).write_unaligned(v324);
								if v113 {
									v339 = v311.wrapping_add(1u32);
									if v113 {
										if ((v339 < 32u32)) {
											v311 = v339;
											continue 'l53;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
						} else {
							break 'b54;
						}
					}
					v327 = v79.wrapping_add(20u64);
					v328 = (((v327 as u64)) as *const u32).read_unaligned();
					v329 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v328);
					v330 = (((v65 as u64)) as *const u64).read_unaligned();
					v331 = (((v327 as u64)) as *const u32).read_unaligned();
					v332 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v330, v331);
					v334 = (((v332.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i34f8d0fc56527a3f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v329, v334);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			'b63: {
				v306 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v306.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					'b67: {
						v347 = v79.wrapping_add(0u64);
						v348 = (((v347 as u64)) as *const u32).read_unaligned();
						v349 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v348);
						v351 = (((v349.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v353 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v357 = v351.wrapping_add(128u32.wrapping_mul(v353.wrapping_mul(8u32).wrapping_add(4u32)));
						if v113 {
							v365 = 0u32;
							'l66: loop {
								v367 = (((v79.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v368 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v367);
								v369 = 4u32.wrapping_mul(v365);
								v372 = v368.wrapping_add(((344u32.wrapping_add(v369) as u64)));
								v373 = (((v347 as u64)) as *const u32).read_unaligned();
								v374 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v373);
								v378 = (((v374.wrapping_add(((v357.wrapping_add(v369) as u64))) as u64)) as *const u32).read_unaligned();
								(((v372 as u64)) as *mut u32).write_unaligned(v378);
								if v113 {
									v393 = v365.wrapping_add(1u32);
									if v113 {
										if ((v393 < 32u32)) {
											v365 = v393;
											continue 'l66;
										} else {
											break 'b67;
										}
									} else {
										break 'b67;
									}
								} else {
									break 'b67;
								}
							}
						} else {
							break 'b67;
						}
					}
					v381 = v79.wrapping_add(24u64);
					v382 = (((v381 as u64)) as *const u32).read_unaligned();
					v383 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v382);
					v384 = (((v65 as u64)) as *const u64).read_unaligned();
					v385 = (((v381 as u64)) as *const u32).read_unaligned();
					v386 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v384, v385);
					v388 = (((v386.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i34f8d0fc56527a3f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v383, v388);
					break 'b63;
				} else {
					break 'b63;
				}
			}
			'b76: {
				v360 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v360.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					'b80: {
						v401 = v79.wrapping_add(0u64);
						v402 = (((v401 as u64)) as *const u32).read_unaligned();
						v403 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v402);
						v405 = (((v403.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v407 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v411 = v405.wrapping_add(128u32.wrapping_mul(v407.wrapping_mul(8u32).wrapping_add(5u32)));
						if v113 {
							v419 = 0u32;
							'l79: loop {
								v421 = (((v79.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v422 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v421);
								v423 = 4u32.wrapping_mul(v419);
								v426 = v422.wrapping_add(((344u32.wrapping_add(v423) as u64)));
								v427 = (((v401 as u64)) as *const u32).read_unaligned();
								v428 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v427);
								v432 = (((v428.wrapping_add(((v411.wrapping_add(v423) as u64))) as u64)) as *const u32).read_unaligned();
								(((v426 as u64)) as *mut u32).write_unaligned(v432);
								if v113 {
									v447 = v419.wrapping_add(1u32);
									if v113 {
										if ((v447 < 32u32)) {
											v419 = v447;
											continue 'l79;
										} else {
											break 'b80;
										}
									} else {
										break 'b80;
									}
								} else {
									break 'b80;
								}
							}
						} else {
							break 'b80;
						}
					}
					v435 = v79.wrapping_add(28u64);
					v436 = (((v435 as u64)) as *const u32).read_unaligned();
					v437 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v436);
					v438 = (((v65 as u64)) as *const u64).read_unaligned();
					v439 = (((v435 as u64)) as *const u32).read_unaligned();
					v440 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v438, v439);
					v442 = (((v440.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i34f8d0fc56527a3f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v437, v442);
					break 'b76;
				} else {
					break 'b76;
				}
			}
			'b89: {
				v414 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v414.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					'b93: {
						v455 = v79.wrapping_add(0u64);
						v456 = (((v455 as u64)) as *const u32).read_unaligned();
						v457 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v456);
						v459 = (((v457.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v461 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v465 = v459.wrapping_add(128u32.wrapping_mul(v461.wrapping_mul(8u32).wrapping_add(6u32)));
						if v113 {
							v473 = 0u32;
							'l92: loop {
								v475 = (((v79.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v476 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v475);
								v477 = 4u32.wrapping_mul(v473);
								v480 = v476.wrapping_add(((344u32.wrapping_add(v477) as u64)));
								v481 = (((v455 as u64)) as *const u32).read_unaligned();
								v482 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v481);
								v486 = (((v482.wrapping_add(((v465.wrapping_add(v477) as u64))) as u64)) as *const u32).read_unaligned();
								(((v480 as u64)) as *mut u32).write_unaligned(v486);
								if v113 {
									v501 = v473.wrapping_add(1u32);
									if v113 {
										if ((v501 < 32u32)) {
											v473 = v501;
											continue 'l92;
										} else {
											break 'b93;
										}
									} else {
										break 'b93;
									}
								} else {
									break 'b93;
								}
							}
						} else {
							break 'b93;
						}
					}
					v489 = v79.wrapping_add(32u64);
					v490 = (((v489 as u64)) as *const u32).read_unaligned();
					v491 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v490);
					v492 = (((v65 as u64)) as *const u64).read_unaligned();
					v493 = (((v489 as u64)) as *const u32).read_unaligned();
					v494 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v492, v493);
					v496 = (((v494.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i34f8d0fc56527a3f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v491, v496);
					break 'b89;
				} else {
					break 'b89;
				}
			}
			v468 = (((v124 as u64)) as *const u32).read_unaligned();
			if ((((v468.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				'b105: {
					v509 = v79.wrapping_add(0u64);
					v510 = (((v509 as u64)) as *const u32).read_unaligned();
					v511 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v510);
					v513 = (((v511.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v515 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v519 = v513.wrapping_add(128u32.wrapping_mul(v515.wrapping_mul(8u32).wrapping_add(7u32)));
					if v113 {
						v522 = 0u32;
						'l104: loop {
							v524 = (((v79.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							v525 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v524);
							v526 = 4u32.wrapping_mul(v522);
							v529 = v525.wrapping_add(((344u32.wrapping_add(v526) as u64)));
							v530 = (((v509 as u64)) as *const u32).read_unaligned();
							v531 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v530);
							v535 = (((v531.wrapping_add(((v519.wrapping_add(v526) as u64))) as u64)) as *const u32).read_unaligned();
							(((v529 as u64)) as *mut u32).write_unaligned(v535);
							if v113 {
								v550 = v522.wrapping_add(1u32);
								if v113 {
									if ((v550 < 32u32)) {
										v522 = v550;
										continue 'l104;
									} else {
										break 'b105;
									}
								} else {
									break 'b105;
								}
							} else {
								break 'b105;
							}
						}
					} else {
						break 'b105;
					}
				}
				v538 = v79.wrapping_add(36u64);
				v539 = (((v538 as u64)) as *const u32).read_unaligned();
				v540 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v539);
				v541 = (((v65 as u64)) as *const u64).read_unaligned();
				v542 = (((v538 as u64)) as *const u32).read_unaligned();
				v543 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v541, v542);
				v545 = (((v543.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i34f8d0fc56527a3f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v540, v545);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f17_end_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52526747f4a150b8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 15] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 15] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 15] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i4f5d854b89f13482(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = i03f6c021f1b383ab(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i03c428b34d3f2aff(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `wv_port`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5258e88401486be5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	'b3: {
		v1 = k;
		v15 = i59228f523a92bc0e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3, a4, a5);
		v17 = lda_u32(add64(a2, splat64(324u64 as u64)), v1);
		v24 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v17, a3), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
		v26 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v24.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v27 = v26;
		v28 = and_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = ic846caa0c7b634e9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v28, a0, a1, a2, a3, a4);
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

/// `wv_fits`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i525989f1c3dc2286(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v13: u32;
	let mut v15: bool;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v41: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v15 = false;
		v23 = add_r(a5, splat(12u32 as u32));
		v26 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v23), 1);
		v27 = and_r(v26, splat(255u32 as u32));
		v28 = add_r(a5, splat(8u32 as u32));
		v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v28), 1);
		v32 = ie281ffeca89d17f2(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v27, a6);
		v34 = ceq_r(v32, R([vdupq_n_u32(0); 1]));
		v35 = and_r(v2, v34);
		v36 = bic_r(v2, v35);
		v37 = any(&v36);
		if v37 {
			(v43, v44, v45, v46, v47, v48) = (v36, splat(0u32 as u32), splat(v13 as u32), splat(if false { u32::MAX } else { 0 }), v35, splat(if v15 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v49 = any(&v43);
					if v49 {
						v57 = clt_r(v44, v31);
						v58 = and_r(v43, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v66 = bsl_r(v58, add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v44)))), v45);
								v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
								v69 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v58, v66), 1);
								v71 = ceq_r(v69, splat(3u32 as u32));
								v72 = and_r(v58, v71);
								v73 = any(&v72);
								if v73 {
									v76 = ib51b685953d6a951(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v72, a0, a1, a2, v27, a6, v44);
									v77 = add_r(v66, splat(4u32 as u32));
									v80 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v72, v77), 1);
									v83 = ib51b685953d6a951(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v72, a0, a1, a2, v27, a6, and_r(R(core::array::from_fn(|r| vshlq_u32(v80.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
									v85 = ne64(v76, v83);
									v86 = and_r(v72, v85);
									v87 = bsl_r(v86, splat(if false { u32::MAX } else { 0 }), v46);
									v88 = orr_r(v47, v86);
									v89 = bic_r(v72, v88);
									(v92, v93, v94) = (v89, v88, v87);
									break 'b12;
								} else {
									(v92, v93, v94) = (v10, v47, v46);
									break 'b12;
								}
							}
							'b17: {
								v95 = bic_r(v58, v92);
								v96 = bic_r(v95, v93);
								v97 = any(&v96);
								if v97 {
									'b18: {
										v99 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v96, v66), 1);
										v100 = ceq_r(v99, splat(2u32 as u32));
										v102 = orr_r(v100, ceq_r(v99, splat(4u32 as u32)));
										v105 = bsl_r(v96, orr_r(v102, ceq_r(v99, splat(5u32 as u32))), v48);
										v106 = v105;
										v107 = and_r(v96, v106);
										v108 = any(&v107);
										if v108 {
											v117 = ib51b685953d6a951(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v107, a0, a1, a2, v27, a6, v44);
											v118 = id196b4efa4e575cf(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v107, a0, a1, a2, a3, a4, v66);
											v120 = bsl_r(v107, ne64(v117, v118), v105);
											v123 = v120;
											break 'b18;
										} else {
											v123 = v105;
											break 'b18;
										}
									}
									v124 = v123;
									v125 = and_r(v96, v124);
									v126 = bsl_r(v125, splat(if false { u32::MAX } else { 0 }), v94);
									v127 = orr_r(v93, v125);
									(v111, v112, v113) = (v127, v126, v105);
									break 'b17;
								} else {
									(v111, v112, v113) = (v93, v94, v48);
									break 'b17;
								}
							}
							v114 = bic_r(v58, v111);
							v115 = any(&v114);
							if v115 {
								v130 = bsl_r(v114, add_r(v44, splat(1u32 as u32)), v44);
								(v43, v44, v45, v46, v47, v48) = (v114, v130, v66, v112, v111, v113);
								continue 'l3;
							} else {
								(v51, v52) = (v111, v112);
								break 'b9;
							}
						} else {
							(v51, v52) = (v47, v46);
							break 'b9;
						}
					} else {
						(v51, v52) = (v47, v46);
						break 'b9;
					}
				}
				v53 = bic_r(v36, v51);
				v54 = bsl_r(v53, splat(if true { u32::MAX } else { 0 }), v52);
				v41 = v54;
				break 'b4;
			}
		} else {
			v41 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v41;
}

/// `clif_f16_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52ae6a47d69b29ea(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	v3 = k;
	v8 = id1d9eb812ac31345(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, a3);
	(v10, v11) = (v3, v8);
	'l1: loop {
		'b6: {
			v12 = any(&v10);
			if v12 {
				v19 = ne64(and_r(v11, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v25 = id1d9eb812ac31345(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v20, a0, a1, a2, (lo::<1, 2>(v11)));
					v26 = bsl_w(v20, v25, v11);
					(v10, v11) = (v20, v26);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		return (lo::<1, 2>(v11));
	}
}

/// `wave_head_size`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52ecae238985bd4d(cx: Cx) {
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
	icedcde455d13262e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i530ae8f134d9c236(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: i64;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = ((a2 as i64)).wrapping_sub(v13);
			v26 = bsl_r(v18, splat(((v22.checked_div(((a4 as i64))).unwrap_or(0) as i32)) as u32), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words1(v29)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(a3)[last(&v0)] as u32));
	return ;
}

/// `consolidate_ranks_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53b9175d57f19b2c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v230: R<1>;
	let mut v231: R<2>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: R<2>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	v7 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(114176);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(16u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			'b13: {
				v110 = fla((cx.fp as u64).wrapping_add(19968), 208);
				v111 = fla((cx.fp as u64).wrapping_add(26624), 208);
				i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v65, v68, true);
				v113 = fla((cx.fp as u64).wrapping_add(116736), 208);
				cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(116736), &v98, 208);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v98, 208);
				v116 = fla((cx.fp as u64).wrapping_add(33280), 64);
				v117 = v65.wrapping_add(4u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v118);
				v120 = fla((cx.fp as u64).wrapping_add(20172), 208);
				v121 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
				v122 = fla((cx.fp as u64).wrapping_add(35328), 64);
				i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v119, v121);
				v124 = fla((cx.fp as u64).wrapping_add(100352), 64);
				cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(100352), &v98, 64);
				cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v98, 64);
				v127 = (((v117 as u64)) as *const u32).read_unaligned();
				v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v127);
				v129 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v131 = (((v65.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v131);
				v133 = fla((cx.fp as u64).wrapping_add(97280), 64);
				cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v98, 64);
				v135 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v137 = lda_u32(add64(v135, splat64(4u64 as u64)), v98);
				v138 = fla((cx.fp as u64).wrapping_add(40960), 104);
				i9f9a7700b961852a(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v132, v110, v137);
				v140 = fla((cx.fp as u64).wrapping_add(122880), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(122880), &v98, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v98, 104);
				v143 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(20u64 as u64)), v98);
				v147 = clt_r(v79, v145);
				v148 = and_r(v98, v147);
				v149 = any(&v148);
				if v149 {
					i9ed0f5489ac9a072(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v148, v110, v116, v129, v128, v79);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v98, 64);
				v156 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v158 = lda_u32(add64(v156, splat64(0u64 as u64)), v98);
				v160 = clt_r(v79, v158);
				v161 = and_r(v98, v160);
				v162 = any(&v161);
				if v162 {
					v164 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
					v165 = fla((cx.fp as u64).wrapping_add(33296), 64);
					v166 = ld_u32(((cx.fp as u64).wrapping_add(33296)) as *const u8, iota(0), 64);
					cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v161, 64);
					v168 = fla((cx.fp as u64).wrapping_add(99328), 16);
					v169 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u64(v161, v169, |j| (((cx.fp as u64).wrapping_add(99328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v171 = fla((cx.fp as u64).wrapping_add(99336), 16);
					v172 = fla((cx.fp as u64).wrapping_add(97304), 64);
					v173 = ld_u32(((cx.fp as u64).wrapping_add(97304)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v161, v173, |j| (((cx.fp as u64).wrapping_add(99336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v175 = fla((cx.fp as u64).wrapping_add(99340), 16);
					v176 = fla((cx.fp as u64).wrapping_add(97324), 64);
					v177 = ld_u32(((cx.fp as u64).wrapping_add(97324)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v161, v177, |j| (((cx.fp as u64).wrapping_add(99340)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v179 = fla((cx.fp as u64).wrapping_add(99840), 16);
					cpyb((cx.fp as u64).wrapping_add(99840), (cx.fp as u64).wrapping_add(99328), &v161, 16);
					v181 = fla((cx.fp as u64).wrapping_add(44288), 16);
					cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(99840), &v161, 16);
					cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v161, 64);
					v184 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
					v186 = lda_u32(add64(v184, splat64(0u64 as u64)), v161);
					v187 = ia3b24a22a67e0f21(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v161, v181, v186, v79);
					sta_u32(add64(v164, cat_w(add_r(v166, mul_r(splat(4u32 as u32), v187)), R([vdupq_n_u32(0); 1]))), v161, v79);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v195 = fla((cx.fp as u64).wrapping_add(44800), 216);
			i50228387161a5d49(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v110);
			v197 = fla((cx.fp as u64).wrapping_add(112640), 216);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(112640), &v98, 216);
			v199 = ld_u32(((cx.fp as u64).wrapping_add(44800)) as *const u8, iota(0), 216);
			v200 = fla((cx.fp as u64).wrapping_add(51712), 216);
			i50228387161a5d49(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v110);
			cpyb((cx.fp as u64).wrapping_add(51712), (cx.fp as u64).wrapping_add(112640), &v98, 216);
			v204 = ld_u32(((cx.fp as u64).wrapping_add(51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v205 = add_r(v199, v204);
			cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v98, 64);
			v207 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
			v209 = lda_u32(add64(v207, splat64(4u64 as u64)), v98);
			v212 = clt_r(v79, mul_r(v205, v209));
			v213 = and_r(v98, v212);
			v214 = any(&v213);
			if v214 {
				v216 = ld_u64(((cx.fp as u64).wrapping_add(37632)) as *const u8, iota(0), 104);
				v217 = fla((cx.fp as u64).wrapping_add(37656), 104);
				v218 = ld_u32(((cx.fp as u64).wrapping_add(37656)) as *const u8, iota(0), 104);
				v219 = fla((cx.fp as u64).wrapping_add(67584), 472);
				i407d3e75f7287b5e(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v110, v128);
				v221 = fla((cx.fp as u64).wrapping_add(134144), 472);
				cpyb((cx.fp as u64).wrapping_add(67584), (cx.fp as u64).wrapping_add(134144), &v213, 472);
				v223 = fla((cx.fp as u64).wrapping_add(58624), 280);
				ie542bfb0eb21f330(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v129, v219, v128);
				v225 = fla((cx.fp as u64).wrapping_add(124928), 280);
				cpyb((cx.fp as u64).wrapping_add(58624), (cx.fp as u64).wrapping_add(124928), &v213, 280);
				v227 = fla((cx.fp as u64).wrapping_add(82688), 216);
				i50228387161a5d49(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v110);
				cpyb((cx.fp as u64).wrapping_add(82688), (cx.fp as u64).wrapping_add(112640), &v213, 216);
				v230 = ld_u32(((cx.fp as u64).wrapping_add(82688)) as *const u8, iota(0), 216);
				v231 = fla((cx.fp as u64).wrapping_add(89600), 216);
				i50228387161a5d49(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v110);
				cpyb((cx.fp as u64).wrapping_add(89600), (cx.fp as u64).wrapping_add(112640), &v213, 216);
				v235 = ld_u32(((cx.fp as u64).wrapping_add(89600).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v236 = add_r(v230, v235);
				cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v213, 64);
				v238 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v240 = lda_u32(add64(v238, splat64(4u64 as u64)), v213);
				v242 = i11fb8ad9b8d4f39a(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v223, mul_r(v236, v240), v79);
				sta_u32(add64(v216, cat_w(add_r(v218, mul_r(splat(4u32 as u32), v242)), R([vdupq_n_u32(0); 1]))), v213, v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53b95515068319fd(cx: Cx) {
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
	i199fd9e8afb10337(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

