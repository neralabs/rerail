//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_xpasses_items_inner`, called.
pub(super) unsafe fn ib5789abd0b8059f1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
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
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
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
								v127 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v61, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = i226ca809f1e44075(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, v142, v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words2(v147)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
						if v62 {
							v151 = v77.wrapping_add(1u32);
							if v62 {
								if ((v151 < v47)) {
									(v77, v78, v79) = (v151, v108, v147);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `own_of`, called.
pub(super) unsafe fn ib58f5c8bfff4796d(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v37: u64;
	let mut v39: u32;
	let mut v42: u64;
	let mut v44: u64;
	v3 = k;
	v13 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v16 = (cx.fp as u64).wrapping_add(6912);
	(((v16 as u64)) as *mut u64).write_unaligned(a1);
	v18 = (cx.fp as u64).wrapping_add(6920);
	(((v18 as u64)) as *mut u64).write_unaligned(a1.wrapping_add(((((623u32 & ((!63u32)))) as u64))));
	v24 = (cx.fp as u64).wrapping_add(6928);
	v26 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	(((v24 as u64)) as *mut u32).write_unaligned(((v26 as u32)));
	v29 = (cx.fp as u64).wrapping_add(6932);
	v30 = (cx.fp as u64).wrapping_add(14592);
	id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, a1, v13);
	v32 = (cx.fp as u64).wrapping_add(27648);
	core::ptr::copy((v32 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
	v35 = (((v30.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
	(((v29 as u64)) as *mut u32).write_unaligned(v35);
	v37 = (cx.fp as u64).wrapping_add(6936);
	v39 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	(((v37 as u64)) as *mut u8).write_unaligned((((v39 != 0u32)) as u8));
	v42 = v16.wrapping_add(32u64);
	core::ptr::copy((a0 as u64) as *const u8, (v42 as u64) as *mut u8, 208);
	v44 = (cx.fp as u64).wrapping_add(16896);
	core::ptr::copy((v16 as u64) as *const u8, (v44 as u64) as *mut u8, 240);
	return ;
}

/// `phase_dscan`, called.
pub(super) unsafe fn ib5db86b2da8f4ed8(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u32, a4: u64) {
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v28: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v62: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v92: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v81: R<2>;
	v3 = k;
	v12 = 0u64;
	v15 = lda_u64(a0, v3);
	v17 = lda_u32(add64(v15, splat64(0u64 as u64)), v3);
	v20 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v17, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v22, v23, v24, v25) = (v3, splat(0u32 as u32), splat64(v12 as u64), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v36 = clt_r(v23, v20);
				v37 = and_r(v22, v36);
				v38 = any(&v37);
				if v38 {
					'b11: {
						v41 = add_r(v23, a2);
						v43 = clt_r(v41, v20);
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v43);
						v46 = lda_u64(a1, v44);
						v47 = add64(a1, splat64(12u64 as u64));
						v48 = lda_u32(v47, v44);
						v49 = mul_r(splat(8u32 as u32), v41);
						v53 = lda_u64(add64(v46, cat_w(add_r(v48, v49), R([vdupq_n_u32(0); 2]))), v44);
						v55 = bsl_w(v45, splat64(0u64 as u64), bsl_w(v44, v53, v24));
						v56 = fla((cx.fp as u64).wrapping_add(7424), 16);
						v57 = fla((cx.fp as u64).wrapping_add(7936), 16);
						ic9ec73931c270567(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v37, v55, a2, a3, a4);
						v59 = fla((cx.fp as u64).wrapping_add(12288), 16);
						cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(12288), &v37, 16);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(7936), &v37, 16);
						v62 = any(&v44);
						if v62 {
							v65 = lda_u64(a1, v44);
							v66 = lda_u32(v47, v44);
							v69 = add64(v65, cat_w(add_r(v66, v49), R([vdupq_n_u32(0); 2])));
							v70 = ld_u64(((cx.fp as u64).wrapping_add(7424)) as *const u8, iota(0), 16);
							sta_u64(v69, v44, add64(v25, v70));
							break 'b11;
						} else {
							break 'b11;
						}
					}
					v75 = fla((cx.fp as u64).wrapping_add(7432), 16);
					v76 = ld_u64(((cx.fp as u64).wrapping_add(7432)) as *const u8, iota(0), 16);
					v78 = bsl_w(v37, add64(v25, v76), v25);
					if v38 {
						v81 = bsl_r(v37, add_r(v23, splat(a3 as u32)), v23);
						(v22, v23, v24, v25) = (v37, v81, v55, v78);
						continue 'l1;
					} else {
						v28 = v78;
						break 'b6;
					}
				} else {
					v28 = v25;
					break 'b6;
				}
			} else {
				v28 = v25;
				break 'b6;
			}
		}
		v30 = cne_r(a2, splat(0u32 as u32));
		v31 = and_r(v3, v30);
		v32 = bic_r(v3, v31);
		v33 = any(&v32);
		if v33 {
			v84 = lda_u64(a1, v32);
			v86 = lda_u32(add64(a1, splat64(12u64 as u64)), v32);
			sta_u64(add64(v84, cat_w(add_r(v86, mul_r(splat(8u32 as u32), v20)), R([vdupq_n_u32(0); 2]))), v32, v28);
			v92 = lda_u64(a0, v32);
			sta_u64(add64(v92, splat64(40u64 as u64)), v32, v28);
			return ;
		} else {
			return ;
		}
	}
}

/// `ch_kf`, called.
pub(super) unsafe fn ib62032ab51178294(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v35: u32;
	let mut v33: u32;
	let mut v37: u64;
	let mut v43: u32;
	let mut v41: u32;
	let mut v45: u64;
	let mut v51: u32;
	let mut v49: u32;
	let mut v53: u64;
	let mut v59: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v67: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v75: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v83: u32;
	let mut v81: u32;
	let mut v85: u64;
	let mut v91: u32;
	let mut v89: u32;
	let mut v93: u64;
	'b3: {
		v0 = k;
		v12 = (((a1 as u64)) as *const u64).read_unaligned();
		v14 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v27 = (cx.fp as u64).wrapping_add(7680);
		core::ptr::copy((a0 as u64) as *const u8, (v27 as u64) as *mut u8, 176);
		v29 = (cx.fp as u64).wrapping_add(7856);
		if ((v12 == 18446744073709551615u64)) {
			v35 = 4294967295u32;
			break 'b3;
		} else {
			v33 = (v12 as u32);
			v35 = v33;
			break 'b3;
		}
	}
	'b6: {
		(((v29 as u64)) as *mut u32).write_unaligned(v35);
		v37 = (cx.fp as u64).wrapping_add(7860);
		if ((v14 == 18446744073709551615u64)) {
			v43 = 4294967295u32;
			break 'b6;
		} else {
			v41 = (v14 as u32);
			v43 = v41;
			break 'b6;
		}
	}
	'b9: {
		(((v37 as u64)) as *mut u32).write_unaligned(v43);
		v45 = (cx.fp as u64).wrapping_add(7864);
		if ((v16 == 18446744073709551615u64)) {
			v51 = 4294967295u32;
			break 'b9;
		} else {
			v49 = (v16 as u32);
			v51 = v49;
			break 'b9;
		}
	}
	'b12: {
		(((v45 as u64)) as *mut u32).write_unaligned(v51);
		v53 = (cx.fp as u64).wrapping_add(7868);
		if ((v18 == 18446744073709551615u64)) {
			v59 = 4294967295u32;
			break 'b12;
		} else {
			v57 = (v18 as u32);
			v59 = v57;
			break 'b12;
		}
	}
	'b15: {
		(((v53 as u64)) as *mut u32).write_unaligned(v59);
		v61 = (cx.fp as u64).wrapping_add(7872);
		if ((v20 == 18446744073709551615u64)) {
			v67 = 4294967295u32;
			break 'b15;
		} else {
			v65 = (v20 as u32);
			v67 = v65;
			break 'b15;
		}
	}
	'b18: {
		(((v61 as u64)) as *mut u32).write_unaligned(v67);
		v69 = (cx.fp as u64).wrapping_add(7876);
		if ((v22 == 18446744073709551615u64)) {
			v75 = 4294967295u32;
			break 'b18;
		} else {
			v73 = (v22 as u32);
			v75 = v73;
			break 'b18;
		}
	}
	'b21: {
		(((v69 as u64)) as *mut u32).write_unaligned(v75);
		v77 = (cx.fp as u64).wrapping_add(7880);
		if ((v24 == 18446744073709551615u64)) {
			v83 = 4294967295u32;
			break 'b21;
		} else {
			v81 = (v24 as u32);
			v83 = v81;
			break 'b21;
		}
	}
	'b24: {
		(((v77 as u64)) as *mut u32).write_unaligned(v83);
		v85 = (cx.fp as u64).wrapping_add(7884);
		if ((v26 == 18446744073709551615u64)) {
			v91 = 4294967295u32;
			break 'b24;
		} else {
			v89 = (v26 as u32);
			v91 = v89;
			break 'b24;
		}
	}
	(((v85 as u64)) as *mut u32).write_unaligned(v91);
	v93 = (cx.fp as u64).wrapping_add(14336);
	core::ptr::copy((v27 as u64) as *const u8, (v93 as u64) as *mut u8, 208);
	return ;
}

/// `consolidate_sketch_items_inner`, called.
pub(super) unsafe fn ib634740fdfac1f35(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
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
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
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
								v127 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v61, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = icbcb7faec321ecd3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, v142, v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words2(v147)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
						if v62 {
							v151 = v77.wrapping_add(1u32);
							if v62 {
								if ((v151 < v47)) {
									(v77, v78, v79) = (v151, v108, v147);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_adder`, called.
pub(super) unsafe fn ib66760fa429ad125(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v7: u32;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v39: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v68: R<2>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v19 = lda_u32(add64(a0, splat64(488u64 as u64)), v1);
			v24 = lda_u32(add64(a0, cat_w(add_r(v19, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v1);
			v28 = lda_u32(add64(a0, cat_w(add_r(v24, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			(v34, v35, v36, v37, v38) = (v1, splat(0u32 as u32), splat(v7 as u32), splat(v7 as u32), v5);
			'l3: loop {
				'b9: {
					v39 = any(&v34);
					if v39 {
						v47 = cle_r(v35, v28);
						v48 = and_r(v34, v47);
						v49 = any(&v48);
						if v49 {
							v52 = i207960e22f088395(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v48, a0, a1, v35);
							v56 = lda_u32(add64(a0, cat_w(add_r(v52, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v48);
							v57 = bsl_r(v48, v56, v36);
							v59 = ceq_r(v57, a2);
							v60 = and_r(v48, v59);
							v61 = bsl_r(v60, v52, v37);
							v62 = orr_r(v38, v60);
							v63 = bic_r(v48, v62);
							v64 = any(&v63);
							if v64 {
								v68 = bsl_r(v63, add_r(v35, splat(1u32 as u32)), v35);
								(v34, v35, v36, v37, v38) = (v63, v68, v57, v61, v62);
								continue 'l3;
							} else {
								(v41, v42) = (v62, v61);
								break 'b9;
							}
						} else {
							(v41, v42) = (v38, v37);
							break 'b9;
						}
					} else {
						(v41, v42) = (v38, v37);
						break 'b9;
					}
				}
				v43 = bic_r(v1, v41);
				v44 = bsl_r(v43, splat(4294967295u32 as u32), v42);
				v32 = v44;
				break 'b4;
			}
		} else {
			v30 = i6ddead17d4a1dcf1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `consolidate_enckeys_items_n`, called.
pub(super) unsafe fn ib6687db25db1bb8d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: R<4>;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	v3 = k;
	v10 = fla((cx.fp as u64).wrapping_add(7424), 208);
	v11 = fla((cx.fp as u64).wrapping_add(14080), 208);
	i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
	v13 = fla((cx.fp as u64).wrapping_add(51712), 208);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(51712), &v3, 208);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v3, 208);
	v16 = fla((cx.fp as u64).wrapping_add(20736), 64);
	v17 = a1.wrapping_add(4u64);
	v18 = (((v17 as u64)) as *const u32).read_unaligned();
	v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v18);
	v20 = fla((cx.fp as u64).wrapping_add(7628), 208);
	v21 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
	v22 = fla((cx.fp as u64).wrapping_add(22784), 64);
	if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v19, v21);
	v24 = fla((cx.fp as u64).wrapping_add(35328), 64);
	cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(35328), &v3, 64);
	cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v3, 64);
	v27 = (((v17 as u64)) as *const u32).read_unaligned();
	v28 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v27);
	v29 = fla((cx.fp as u64).wrapping_add(25088), 104);
	v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v32 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v31);
	v33 = fla((cx.fp as u64).wrapping_add(32256), 64);
	cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v3, 64);
	v35 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
	v37 = lda_u32(add64(v35, splat64(4u64 as u64)), v3);
	v38 = fla((cx.fp as u64).wrapping_add(28416), 104);
	i058451c2e0d9d496(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v32, v10, v37);
	v40 = fla((cx.fp as u64).wrapping_add(57856), 104);
	cpyb((cx.fp as u64).wrapping_add(28416), (cx.fp as u64).wrapping_add(57856), &v3, 104);
	cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(28416), &v3, 104);
	cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v3, 64);
	v44 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
	v46 = lda_u32(add64(v44, splat64(8u64 as u64)), v3);
	v48 = cne_r(v46, splat(0u32 as u32));
	v49 = bic_r(v3, v48);
	v50 = fla((cx.fp as u64).wrapping_add(25164), 104);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(25164)) as *const u8, iota(0), 104);
	v52 = mul_r(splat(2u32 as u32), v51);
	v53 = fla((cx.fp as u64).wrapping_add(25180), 104);
	v54 = ld_u32(((cx.fp as u64).wrapping_add(25180)) as *const u8, iota(0), 104);
	return bsl_r(v49, mul_r(v52, v54), splat(0u32 as u32));
}

/// `clif_f16_checkpoint`, called.
pub(super) unsafe fn ib68167b2ee884640(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v46: R<4>;
	let mut v50: R<4>;
	let mut v48: R<4>;
	'b3: {
		v3 = k;
		v13 = (l64(a0)[first(&v3) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a1)[first(&v3) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v3) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = iaf628212e35bb8a7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 3u32);
			v31 = i525c3542e902ffc7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
			v36 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v31, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), v29), 8u32);
			v38 = cge_r(v29, splat(8u32 as u32));
			v39 = bic_r(v3, v38);
			v40 = (!0u64);
			v46 = and_r(v36, bsl_w(v39, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v40 as u64)));
			v50 = v46;
			break 'b3;
		} else {
			v48 = i0b12af8cc09235ac(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, v17, v22, a3);
			v50 = v48;
			break 'b3;
		}
	}
	return v50;
}

/// `ch_term`, called.
pub(super) unsafe fn ib6b351c314731a5e(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v9: u32;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v43: u32;
	let mut v45: R<4>;
	let mut v48: u32;
	let mut v50: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: u64;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v73: R<4>;
	let mut v77: R<4>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v80: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v96: u64;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v109: u32;
	let mut v111: R<4>;
	let mut v114: u32;
	let mut v116: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v139: R<4>;
	let mut v143: R<4>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v162: u64;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: R<2>;
	let mut v175: u32;
	let mut v177: R<4>;
	let mut v180: u32;
	let mut v182: R<4>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<4>;
	let mut v192: u64;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v205: R<4>;
	let mut v209: R<4>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v212: R<4>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v228: u64;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v244: u32;
	let mut v246: R<4>;
	let mut v249: u32;
	let mut v251: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	'b5: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		sta_u64(a3, v1, splat64((0i64 as i64) as u64));
		v20 = add64(a0, splat64(188u64 as u64));
		v21 = lda_u32(v20, v1);
		v23 = ceq_r(v21, splat(4294967295u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = fla((cx.fp as u64).wrapping_add(14592), 352);
				v29 = fla((cx.fp as u64).wrapping_add(25856), 352);
				v30 = (l64(a0)[first(&v25) & 7] as u64);
				v32 = eq64(a0, splat64(v30 as u64));
				v33 = bic_r(v25, v32);
				v34 = any(&v33);
				if v34 {
					v43 = (words2(v21)[first(&v25) & 7] as u32);
					ic9bfb9c5d70bcc07(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v25, a0, v43, 0u32, a1, 1u32, a2);
					v45 = fla((cx.fp as u64).wrapping_add(67584), 352);
					cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v25, 352);
					break 'b6;
				} else {
					v48 = (words2(v21)[first(&v25) & 7] as u32);
					i6f676b13c71b1f9a(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v25, v30, v48, 0u32, a1, 1u32, a2);
					v50 = fla((cx.fp as u64).wrapping_add(67584), 352);
					cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v25, 352);
					break 'b6;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v25, 352);
			v54 = i6ed08076c63edbfe(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v25, v28);
			v55 = bsl_r(v25, v54, splat(4294967295u32 as u32));
			v37 = v55;
			break 'b5;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	'b11: {
		v39 = cne_r(v37, splat(4294967295u32 as u32));
		v40 = and_r(v1, v39);
		v41 = any(&v40);
		if v41 {
			'b12: {
				v57 = lda_u32(v20, v40);
				v58 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v40, a0, v57, v37);
				v59 = fla((cx.fp as u64).wrapping_add(14592), 80);
				v60 = (l64(a0)[first(&v40) & 7] as u64);
				v62 = eq64(a0, splat64(v60 as u64));
				v63 = bic_r(v40, v62);
				v64 = any(&v63);
				if v64 {
					i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v40, a0, v58);
					v73 = fla((cx.fp as u64).wrapping_add(26624), 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v40, 80);
					break 'b12;
				} else {
					i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v40, v60, v58);
					v77 = fla((cx.fp as u64).wrapping_add(26624), 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v40, 80);
					break 'b12;
				}
			}
			v80 = i5d3788c1a24e4bae(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v40, v59, v37, splat(2u32 as u32));
			sta_u64(a3, v40, v80);
			(v67, v68) = (v40, 1u32);
			break 'b11;
		} else {
			(v67, v68) = (v7, v9);
			break 'b11;
		}
	}
	'b17: {
		v69 = bic_r(v1, v67);
		v70 = any(&v69);
		if v70 {
			'b20: {
				v83 = add64(a0, splat64(192u64 as u64));
				v84 = lda_u32(v83, v69);
				v86 = ceq_r(v84, splat(4294967295u32 as u32));
				v87 = and_r(v69, v86);
				v88 = bic_r(v69, v87);
				v89 = any(&v88);
				if v89 {
					'b21: {
						v94 = fla((cx.fp as u64).wrapping_add(14592), 352);
						v95 = fla((cx.fp as u64).wrapping_add(25856), 352);
						v96 = (l64(a0)[first(&v88) & 7] as u64);
						v98 = eq64(a0, splat64(v96 as u64));
						v99 = bic_r(v88, v98);
						v100 = any(&v99);
						if v100 {
							v109 = (words2(v84)[first(&v88) & 7] as u32);
							ic9bfb9c5d70bcc07(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v88, a0, v109, 0u32, a1, 1u32, a2);
							v111 = fla((cx.fp as u64).wrapping_add(67584), 352);
							cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v88, 352);
							break 'b21;
						} else {
							v114 = (words2(v84)[first(&v88) & 7] as u32);
							i6f676b13c71b1f9a(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v88, v96, v114, 0u32, a1, 1u32, a2);
							v116 = fla((cx.fp as u64).wrapping_add(67584), 352);
							cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v88, 352);
							break 'b21;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v88, 352);
					v120 = i6ed08076c63edbfe(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v88, v94);
					v121 = bsl_r(v88, v120, splat(4294967295u32 as u32));
					v103 = v121;
					break 'b20;
				} else {
					v103 = splat(4294967295u32 as u32);
					break 'b20;
				}
			}
			'b26: {
				v105 = cne_r(v103, splat(4294967295u32 as u32));
				v106 = and_r(v69, v105);
				v107 = any(&v106);
				if v107 {
					'b27: {
						v123 = lda_u32(v83, v106);
						v124 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v106, a0, v123, v103);
						v125 = fla((cx.fp as u64).wrapping_add(14592), 80);
						v126 = (l64(a0)[first(&v106) & 7] as u64);
						v128 = eq64(a0, splat64(v126 as u64));
						v129 = bic_r(v106, v128);
						v130 = any(&v129);
						if v130 {
							i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v106, a0, v124);
							v139 = fla((cx.fp as u64).wrapping_add(26624), 80);
							cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v106, 80);
							break 'b27;
						} else {
							i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v106, v126, v124);
							v143 = fla((cx.fp as u64).wrapping_add(26624), 80);
							cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v106, 80);
							break 'b27;
						}
					}
					v146 = i5d3788c1a24e4bae(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v106, v125, v103, splat(2u32 as u32));
					sta_u64(a3, v106, v146);
					v148 = bsl_r(v106, splat(4u32 as u32), splat(v68 as u32));
					v149 = orr_r(v67, v106);
					(v133, v134) = (v149, v148);
					break 'b26;
				} else {
					(v133, v134) = (v67, splat(v68 as u32));
					break 'b26;
				}
			}
			v135 = bic_r(v69, v133);
			v136 = any(&v135);
			if v136 {
				'b34: {
					v151 = add64(a0, splat64(196u64 as u64));
					v152 = lda_u32(v151, v135);
					v154 = ceq_r(v152, splat(4294967295u32 as u32));
					v155 = and_r(v135, v154);
					v156 = bic_r(v135, v155);
					v157 = any(&v156);
					if v157 {
						'b35: {
							v160 = fla((cx.fp as u64).wrapping_add(14592), 352);
							v161 = fla((cx.fp as u64).wrapping_add(25856), 352);
							v162 = (l64(a0)[first(&v156) & 7] as u64);
							v164 = eq64(a0, splat64(v162 as u64));
							v165 = bic_r(v156, v164);
							v166 = any(&v165);
							if v166 {
								v175 = (words2(v152)[first(&v156) & 7] as u32);
								ic9bfb9c5d70bcc07(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v156, a0, v175, 0u32, a1, 1u32, a2);
								v177 = fla((cx.fp as u64).wrapping_add(67584), 352);
								cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v156, 352);
								break 'b35;
							} else {
								v180 = (words2(v152)[first(&v156) & 7] as u32);
								i6f676b13c71b1f9a(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v156, v162, v180, 0u32, a1, 1u32, a2);
								v182 = fla((cx.fp as u64).wrapping_add(67584), 352);
								cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v156, 352);
								break 'b35;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v156, 352);
						v186 = i6ed08076c63edbfe(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v156, v160);
						v187 = bsl_r(v156, v186, splat(4294967295u32 as u32));
						v169 = v187;
						break 'b34;
					} else {
						v169 = splat(4294967295u32 as u32);
						break 'b34;
					}
				}
				'b40: {
					v171 = cne_r(v169, splat(4294967295u32 as u32));
					v172 = and_r(v135, v171);
					v173 = any(&v172);
					if v173 {
						'b41: {
							v189 = lda_u32(v151, v172);
							v190 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v172, a0, v189, v169);
							v191 = fla((cx.fp as u64).wrapping_add(14592), 80);
							v192 = (l64(a0)[first(&v172) & 7] as u64);
							v194 = eq64(a0, splat64(v192 as u64));
							v195 = bic_r(v172, v194);
							v196 = any(&v195);
							if v196 {
								i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v172, a0, v190);
								v205 = fla((cx.fp as u64).wrapping_add(26624), 80);
								cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v172, 80);
								break 'b41;
							} else {
								i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v172, v192, v190);
								v209 = fla((cx.fp as u64).wrapping_add(26624), 80);
								cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v172, 80);
								break 'b41;
							}
						}
						v212 = i5d3788c1a24e4bae(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v172, v191, v169, splat(2u32 as u32));
						sta_u64(a3, v172, v212);
						v214 = bsl_r(v172, splat(5u32 as u32), v134);
						v215 = orr_r(v133, v172);
						(v199, v200) = (v215, v214);
						break 'b40;
					} else {
						(v199, v200) = (v133, v134);
						break 'b40;
					}
				}
				v201 = bic_r(v135, v199);
				v202 = any(&v201);
				if v202 {
					'b48: {
						v218 = lda_u32(add64(a0, splat64(200u64 as u64)), v201);
						v220 = ceq_r(v218, splat(4294967295u32 as u32));
						v221 = and_r(v201, v220);
						v222 = bic_r(v201, v221);
						v223 = any(&v222);
						if v223 {
							'b49: {
								v226 = fla((cx.fp as u64).wrapping_add(14592), 352);
								v227 = fla((cx.fp as u64).wrapping_add(25856), 352);
								v228 = (l64(a0)[first(&v222) & 7] as u64);
								v230 = eq64(a0, splat64(v228 as u64));
								v231 = bic_r(v222, v230);
								v232 = any(&v231);
								if v232 {
									v244 = (words2(v218)[first(&v222) & 7] as u32);
									ic9bfb9c5d70bcc07(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v222, a0, v244, 0u32, a1, 1u32, a2);
									v246 = fla((cx.fp as u64).wrapping_add(67584), 352);
									cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v222, 352);
									break 'b49;
								} else {
									v249 = (words2(v218)[first(&v222) & 7] as u32);
									i6f676b13c71b1f9a(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v222, v228, v249, 0u32, a1, 1u32, a2);
									v251 = fla((cx.fp as u64).wrapping_add(67584), 352);
									cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v222, 352);
									break 'b49;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v222, 352);
							v255 = i6ed08076c63edbfe(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v222, v226);
							v256 = bsl_r(v222, v255, splat(4294967295u32 as u32));
							v235 = v256;
							break 'b48;
						} else {
							v235 = splat(4294967295u32 as u32);
							break 'b48;
						}
					}
					v237 = cne_r(v235, splat(4294967295u32 as u32));
					v238 = and_r(v201, v237);
					v239 = bsl_r(v238, splat(6u32 as u32), v200);
					v240 = orr_r(v199, v238);
					v241 = bic_r(v201, v240);
					v242 = bsl_r(v241, splat(0u32 as u32), v239);
					v92 = v242;
					break 'b17;
				} else {
					v92 = v200;
					break 'b17;
				}
			} else {
				v92 = v134;
				break 'b17;
			}
		} else {
			v92 = splat(v68 as u32);
			break 'b17;
		}
	}
	return v92;
}

/// `probe_cmp`, called.
pub(super) unsafe fn ib6cd1c939d5a74b8(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v8: u32;
	let mut v14: i32;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v38: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v52: R<4>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: u32;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v78: R<2>;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v14 = 0i32;
		v16 = (l64(a0)[first(&v1) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = (l64(a1)[first(&v1) & 7] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			(v32, v33, v34, v35, v36, v37) = (v1, splat(0u32 as u32), splat(v8 as u32), splat(v14 as u32), splat(v14 as u32), v6);
			'l3: loop {
				'b9: {
					v38 = any(&v32);
					if v38 {
						v46 = clt_r(v33, a3);
						v47 = and_r(v32, v46);
						v48 = any(&v47);
						if v48 {
							v52 = lda_u64(add64(a0, splat64(280u64 as u64)), v47);
							v58 = bsl_r(v47, and_r((lo::<2, 4>(shrv64(v52, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v33), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32)), v34);
							v59 = i5d3788c1a24e4bae(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v47, a1, a2, v58);
							v60 = (words2(v33)[first(&v47) & 7] as u32);
							v61 = i37217a5e4e2ad607(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v47, a0, v60);
							v63 = ne64(v59, v61);
							v64 = and_r(v47, v63);
							v66 = lt64s(v59, v61);
							v67 = and_r(v64, v66);
							v68 = bic_r(v64, v66);
							v70 = bsl_r(v68, splat((1i64 as i32) as u32), bsl_r(v67, splat((-1i64 as i32) as u32), v35));
							v71 = bsl_r(v64, v70, v36);
							v72 = orr_r(v37, v64);
							v73 = bic_r(v47, v72);
							v74 = any(&v73);
							if v74 {
								v78 = bsl_r(v73, add_r(v33, splat(1u32 as u32)), v33);
								(v32, v33, v34, v35, v36, v37) = (v73, v78, v58, v70, v71, v72);
								continue 'l3;
							} else {
								(v40, v41) = (v72, v71);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v1, v40);
				v43 = bsl_r(v42, splat((0i64 as i32) as u32), v41);
				v30 = v43;
				break 'b4;
			}
		} else {
			v28 = id1f7d596bf77a0bb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, v20, a2, a3);
			v30 = v28;
			break 'b4;
		}
	}
	return v30;
}

/// `merge_enckeys_items_n`, called.
pub(super) unsafe fn ib73da12a30a42d3a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v15: R<4>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<4>;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	v2 = k;
	v9 = fla((cx.fp as u64).wrapping_add(7424), 208);
	v10 = fla((cx.fp as u64).wrapping_add(14080), 208);
	i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
	v12 = fla((cx.fp as u64).wrapping_add(51712), 208);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(51712), &v2, 208);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v2, 208);
	v15 = fla((cx.fp as u64).wrapping_add(20736), 64);
	v16 = a1.wrapping_add(4u64);
	v17 = (((v16 as u64)) as *const u32).read_unaligned();
	v18 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v17);
	v19 = fla((cx.fp as u64).wrapping_add(7628), 208);
	v20 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
	v21 = fla((cx.fp as u64).wrapping_add(22784), 64);
	if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
	v23 = fla((cx.fp as u64).wrapping_add(35328), 64);
	cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(35328), &v2, 64);
	cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v2, 64);
	v26 = (((v16 as u64)) as *const u32).read_unaligned();
	v27 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v26);
	v28 = fla((cx.fp as u64).wrapping_add(25088), 104);
	v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v31 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v30);
	v32 = fla((cx.fp as u64).wrapping_add(32256), 64);
	cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v2, 64);
	v34 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
	v36 = lda_u32(add64(v34, splat64(4u64 as u64)), v2);
	v37 = fla((cx.fp as u64).wrapping_add(28416), 104);
	i058451c2e0d9d496(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v31, v9, v36);
	v39 = fla((cx.fp as u64).wrapping_add(57856), 104);
	cpyb((cx.fp as u64).wrapping_add(28416), (cx.fp as u64).wrapping_add(57856), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(28416), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v2, 64);
	v43 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
	v45 = lda_u32(add64(v43, splat64(8u64 as u64)), v2);
	v47 = cne_r(v45, splat(0u32 as u32));
	v48 = bic_r(v2, v47);
	v49 = fla((cx.fp as u64).wrapping_add(25164), 104);
	v50 = ld_u32(((cx.fp as u64).wrapping_add(25164)) as *const u8, iota(0), 104);
	v51 = mul_r(splat(2u32 as u32), v50);
	v52 = fla((cx.fp as u64).wrapping_add(25180), 104);
	v53 = ld_u32(((cx.fp as u64).wrapping_add(25180)) as *const u8, iota(0), 104);
	return bsl_r(v48, mul_r(v51, v53), splat(0u32 as u32));
}

/// `wv_step`, called.
pub(super) unsafe fn ib74899e5b7bf94cf(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v39: bool;
	let mut v42: bool;
	let mut v25: u32;
	let mut v26: u32;
	let mut v37: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: bool;
	let mut v46: u32;
	let mut v49: bool;
	let mut v52: bool;
	let mut v55: bool;
	'b3: {
		v2 = k;
		v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(((v17.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = v17.wrapping_add(48u32);
		v23 = (0u32 < a2);
		if v23 {
			v39 = (0u32 < v21);
			v42 = v39;
			break 'b3;
		} else {
			v42 = v23;
			break 'b3;
		}
	}
	'b7: {
		if v42 {
			(v25, v26) = (v22, 0u32);
			'l6: loop {
				v30 = (((a0.wrapping_add(((v25.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v34 = v25.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v30))));
				v35 = any(&v2);
				if v35 {
					v46 = v26.wrapping_add(1u32);
					if v35 {
						'b14: {
							v49 = (v46 < a2);
							if v49 {
								v52 = (v46 < v21);
								v55 = v52;
								break 'b14;
							} else {
								v55 = v49;
								break 'b14;
							}
						}
						if v55 {
							(v25, v26) = (v34, v46);
							continue 'l6;
						} else {
							v37 = v34;
							break 'b7;
						}
					} else {
						v37 = v34;
						break 'b7;
					}
				} else {
					v37 = v34;
					break 'b7;
				}
			}
		} else {
			v37 = v22;
			break 'b7;
		}
	}
	return v37;
}

/// `consolidate_count_items`'s chunk of every lane.
pub(super) unsafe fn ib75918e2a45ebe09(cx: Cx) {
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
	i435aba3b28e36d73(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_join_scan_inner`, called.
pub(super) unsafe fn ib76385a3a6cc2893(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v43: u32;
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
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v165: u32;
	let mut v166: R<2>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v208: u32;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v219: u32;
	let mut v214: u32;
	let mut v215: u64;
	let mut v217: u32;
	let mut v204: R<2>;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v225: u32;
	let mut v230: u64;
	let mut v231: bool;
	let mut v240: u64;
	let mut v241: bool;
	let mut v248: u32;
	let mut v249: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v278: u64;
	let mut v279: u32;
	let mut v280: R<2>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v363: u64;
	let mut v364: R<4>;
	let mut v365: u64;
	let mut v368: u64;
	let mut v369: R<4>;
	let mut v370: u64;
	let mut v314: u32;
	let mut v315: R<2>;
	let mut v320: R<2>;
	let mut v322: R<4>;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v333: bool;
	let mut v352: R<2>;
	let mut v335: u32;
	let mut v336: R<2>;
	let mut v341: R<2>;
	let mut v343: R<4>;
	let mut v348: R<2>;
	v13 = k;
	v43 = 0u32;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v13, v99);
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
		v110 = and_r(v13, v109);
		v111 = bic_r(v13, v110);
		v112 = any(&v111);
		if v112 {
			v124 = cne_r(v92, splat(0u32 as u32));
			v125 = and_r(v111, v124);
			v126 = orr_r(v110, v125);
			v127 = bic_r(v111, v126);
			v128 = any(&v127);
			if v128 {
				v132 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v133 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v132);
				v135 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v136 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v135);
				v138 = (((v136.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v140 = (((v133.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v141 = 4u32.wrapping_add(v140);
				v142 = (((v81 as u64)) as *const u32).read_unaligned();
				(v145, v146, v147, v148, v149, v150, v151) = (v127, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v152 = any(&v145);
						if v152 {
							v159 = clt_r(v146, splat(v138 as u32));
							v160 = and_r(v145, v159);
							v161 = any(&v160);
							if v161 {
								'b23: {
									v165 = (((v136.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v166 = bsl_r(v160, splat(v165 as u32), v147);
									v171 = bsl_r(v160, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v166, v146), splat(3u32 as u32)))), v148);
									v174 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v160, v171), 1);
									v177 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v174.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
									v178 = and_r(v160, v177);
									v179 = bic_r(v160, v178);
									v180 = bic_r(v179, v126);
									v181 = any(&v180);
									if v181 {
										v184 = i44c8b7749dbb4dc5(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v180, v133, v136, v146, v142);
										v185 = v184;
										v186 = and_r(v180, v185);
										v187 = bic_r(v180, v185);
										v188 = and_r(v174, splat(268435455u32 as u32));
										v190 = bsl_r(v186, add_r(v149, v188), v149);
										v192 = bsl_r(v187, add_r(v150, v188), v150);
										v194 = bsl_r(v187, add_r(v151, splat(1u32 as u32)), v151);
										(v197, v198, v199) = (v190, v192, v194);
										break 'b23;
									} else {
										(v197, v198, v199) = (v149, v150, v151);
										break 'b23;
									}
								}
								v200 = bic_r(v160, v126);
								v201 = any(&v200);
								if v201 {
									v204 = bsl_r(v200, add_r(v146, splat(1u32 as u32)), v146);
									(v145, v146, v147, v148, v149, v150, v151) = (v200, v204, v166, v171, v197, v198, v199);
									continue 'l13;
								} else {
									(v154, v155, v156) = (v198, v197, v199);
									break 'b18;
								}
							} else {
								(v154, v155, v156) = (v150, v149, v151);
								break 'b18;
							}
						} else {
							(v154, v155, v156) = (v150, v149, v151);
							break 'b18;
						}
					}
					if v128 {
						'b28: {
							v208 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v208 != 0u32)) {
								v219 = 0u32;
								break 'b28;
							} else {
								v214 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v215 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v214);
								v217 = (((v215.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v219 = v217;
								break 'b28;
							}
						}
						v220 = v78.wrapping_add(28u64);
						v221 = (((v220 as u64)) as *const u32).read_unaligned();
						v222 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v221);
						v224 = (((v222.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v225 = 4u32.wrapping_mul(v141);
						v230 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v225 as u32), add_r(splat(v219 as u32), v154))), R([vdupq_n_u32(0); 2])))[first(&v127) & 7] as u64);
						v231 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v89, 4u32, v230);
						if ((!v231)) {
							return ;
						} else {
							if v128 {
								v240 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v225 as u32), add_r(splat(v224 as u32), v155))), R([vdupq_n_u32(0); 2])))[first(&v127) & 7] as u64);
								v241 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v89, 7u32, v240);
								if ((!v241)) {
									return ;
								} else {
									if v128 {
										v248 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v249 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v248);
										v250 = (((v220 as u64)) as *const u32).read_unaligned();
										v251 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v250);
										v253 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v254 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v253);
										(v257, v258, v259, v260, v261, v262, v263, v264, v265, v266) = (v127, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v224 as u32), splat(v43 as u32), splat(v43 as u32), splat(v219 as u32));
										'l37: loop {
											'b42: {
												v267 = any(&v257);
												if v267 {
													v273 = clt_r(v258, splat(v138 as u32));
													v274 = and_r(v257, v273);
													v275 = any(&v274);
													if v275 {
														'b49: {
															v278 = v136.wrapping_add(324u64);
															v279 = (((v278 as u64)) as *const u32).read_unaligned();
															v280 = bsl_r(v274, splat(v279 as u32), v259);
															v285 = bsl_r(v274, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v280, v258), splat(3u32 as u32)))), v260);
															v288 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v274, v285), 1);
															v291 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v288.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
															v292 = and_r(v274, v291);
															v293 = bic_r(v274, v292);
															v294 = bic_r(v293, v126);
															v295 = any(&v294);
															if v295 {
																'b50: {
																	v298 = i44c8b7749dbb4dc5(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v294, v133, v136, v258, v142);
																	v299 = v298;
																	v300 = and_r(v294, v299);
																	v301 = bic_r(v294, v299);
																	v302 = any(&v300);
																	if v302 {
																		v314 = (((v278 as u64)) as *const u32).read_unaligned();
																		v315 = bsl_r(v300, splat(v314 as u32), v261);
																		v320 = bsl_r(v300, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v315, v258), splat(3u32 as u32)))), v262);
																		v322 = add64(splat64(v136 as u64), cat_w(v320, R([vdupq_n_u32(0); 2])));
																		{ let i = words2(v320); stj_u32(v300, orr_r(splat(536870912u32 as u32), v263), |j| ((0u64.wrapping_add((v136 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v327 = bsl_r(v300, add_r(v263, and_r(v288, splat(268435455u32 as u32))), v263);
																		(v330, v331, v332) = (v315, v320, v327);
																		break 'b50;
																	} else {
																		(v330, v331, v332) = (v261, v262, v263);
																		break 'b50;
																	}
																}
																v333 = any(&v301);
																if v333 {
																	v335 = (((v278 as u64)) as *const u32).read_unaligned();
																	v336 = bsl_r(v301, splat(v335 as u32), v264);
																	v341 = bsl_r(v301, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v336, v258), splat(3u32 as u32)))), v265);
																	v343 = add64(splat64(v136 as u64), cat_w(v341, R([vdupq_n_u32(0); 2])));
																	{ let i = words2(v341); stj_u32(v301, orr_r(splat(536870912u32 as u32), v266), |j| ((0u64.wrapping_add((v136 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v348 = bsl_r(v301, add_r(v266, and_r(v288, splat(268435455u32 as u32))), v266);
																	(v305, v306, v307, v308, v309, v310) = (v330, v331, v332, v336, v341, v348);
																	break 'b49;
																} else {
																	(v305, v306, v307, v308, v309, v310) = (v330, v331, v332, v264, v265, v266);
																	break 'b49;
																}
															} else {
																(v305, v306, v307, v308, v309, v310) = (v261, v262, v263, v264, v265, v266);
																break 'b49;
															}
														}
														v311 = bic_r(v274, v126);
														v312 = any(&v311);
														if v312 {
															v352 = bsl_r(v311, add_r(v258, splat(1u32 as u32)), v258);
															(v257, v258, v259, v260, v261, v262, v263, v264, v265, v266) = (v311, v352, v280, v285, v305, v306, v307, v308, v309, v310);
															continue 'l37;
														} else {
															(v269, v270) = (v310, v307);
															break 'b42;
														}
													} else {
														(v269, v270) = (v266, v263);
														break 'b42;
													}
												} else {
													(v269, v270) = (v266, v263);
													break 'b42;
												}
											}
											if v128 {
												(((v249.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v269)[last(&v127)] as u32));
												(((v249.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v141);
												(((v251.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v270)[last(&v127)] as u32));
												(((v251.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v141);
												v363 = v254.wrapping_add(336u64);
												v364 = cat_w(v156, R([vdupq_n_u32(0); 2]));
												v365 = (((v363 as u64)) as *const u64).read_unaligned();
												(((v363 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v365 as u64), v364))[last(&v127)] as u64));
												v368 = v254.wrapping_add(328u64);
												v369 = cat_w(v154, R([vdupq_n_u32(0); 2]));
												v370 = (((v368 as u64)) as *const u64).read_unaligned();
												(((v368 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v370 as u64), v369))[last(&v127)] as u64));
												return ;
											} else {
												return ;
											}
										}
									} else {
										return ;
									}
								}
							} else {
								return ;
							}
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

/// `enc_forms`, called.
pub(super) unsafe fn ib77c9eae1029ec0f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v43: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v15 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v23 = clt_r(a2, splat(v15 as u32));
		v24 = and_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			if ((v17 != 1u32)) {
				(v30, v31) = (v24, splat(1u32 as u32));
				break 'b5;
			} else {
				v36 = i7541178de76504be(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v24, a1, v15, a2);
				v38 = cne_r(v36, splat(0u32 as u32));
				v39 = bic_r(v24, v38);
				v40 = bsl_r(v39, splat(3u32 as u32), splat(6u32 as u32));
				(v30, v31) = (v24, v40);
				break 'b5;
			}
		} else {
			(v30, v31) = (v5, splat(v8 as u32));
			break 'b5;
		}
	}
	'b8: {
		v32 = bic_r(v0, v30);
		v33 = any(&v32);
		if v33 {
			v43 = cge_r(a2, splat(v15.wrapping_add(v19) as u32));
			v48 = and_r(v43, cge_r(sub_r(sub_r(a2, splat(v15 as u32)), splat(v19 as u32)), splat(v21 as u32)));
			v49 = and_r(v32, v48);
			v50 = bsl_r(v49, splat(0u32 as u32), v31);
			v51 = orr_r(v30, v49);
			v52 = bic_r(v32, v51);
			v53 = bsl_r(v52, splat(1u32 as u32), v50);
			v56 = v53;
			break 'b8;
		} else {
			v56 = v31;
			break 'b8;
		}
	}
	return v56;
}

/// `packed_col`, called.
pub(super) unsafe fn ib7805452aa38d351(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v16: i64;
	let mut v18: R<2>;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v29: R<4>;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v16 = (((32u32 & ((!7u32)))) as i64);
			v18 = lda_u32(add64(a0, splat64(32u64 as u64)), v3);
			v24 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v16 as u64), mul64(sx64(v18), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v27 = add64(v24, cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 2])));
			v31 = v27;
			break 'b3;
		} else {
			v29 = ia5366a055fbbec10(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v8, a1);
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `i128_max`, called.
pub(super) unsafe fn ib7aa8e6ee3102187(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v0: R<2>;
	let mut v4: R<4>;
	let mut v5: R<4>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v4 = add64(a0, splat64(8u64 as u64));
	v5 = lda_u64(v4, v0);
	v6 = add64(a1, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = lt64s(v5, v7);
	v9 = v8;
	v10 = bic_r(v0, v9);
	v11 = lda_u64(v4, v10);
	v12 = lda_u64(v6, v10);
	v13 = eq64(v11, v12);
	v14 = v13;
	v15 = and_r(v10, v14);
	v16 = lda_u64(a0, v15);
	v17 = lda_u64(a1, v15);
	v20 = orr_r(v8, and_r(v13, lt64(v16, v17)));
	v21 = fla((cx.fp as u64).wrapping_add(3328), 16);
	v22 = v20;
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	{ let i = words2(iota(0)); stj_u64(v0, bsl_w(v24, v26, v25), |j| (((cx.fp as u64).wrapping_add(3328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(3336), 16);
	v30 = lda_u64(v6, v23);
	v31 = lda_u64(v4, v24);
	{ let i = words2(iota(0)); stj_u64(v0, bsl_w(v24, v31, v30), |j| (((cx.fp as u64).wrapping_add(3336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(4096), 16);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(3328), &v0, 16);
	v36 = fla((cx.fp as u64).wrapping_add(1024), 16);
	cpyb((cx.fp as u64).wrapping_add(1024), (cx.fp as u64).wrapping_add(4096), &v0, 16);
	v38 = fla((cx.fp as u64).wrapping_add(1536), 16);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1024), &v0, 16);
	return ;
}

/// `packed_get`, called.
pub(super) unsafe fn ib82b386834f81cf1(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v10: R<2>;
	let mut v11: i64;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v52: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v61: R<4>;
	'b3: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v11 = 0i64;
		v12 = ia5366a055fbbec10(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v14 = lda_u32(add64(v12, splat64(4u64 as u64)), v5);
		v16 = ceq_r(v14, splat(0u32 as u32));
		v17 = and_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i5c0724b5e8f3c829(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, v12, a1);
			(v23, v24) = (v17, v20);
			break 'b3;
		} else {
			(v23, v24) = (v10, splat64(v11 as u64));
			break 'b3;
		}
	}
	'b8: {
		v25 = bic_r(v5, v23);
		v26 = any(&v25);
		if v26 {
			v28 = i34db420003ca9aa4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, 0u32);
			v29 = i64e39209107062ef(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, v28, a1);
			v31 = i7b9352c16036c091(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, add64(v12, splat64(8u64 as u64)), a1);
			v33 = lda_u32(add64(v12, splat64(0u64 as u64)), v25);
			v35 = ceq_r(v33, splat(0u32 as u32));
			v36 = and_r(v25, v35);
			v38 = bsl_w(v36, add64(v31, v29), v24);
			v39 = orr_r(v23, v36);
			v40 = bic_r(v25, v39);
			v41 = any(&v40);
			if v41 {
				v47 = i7b9352c16036c091(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v40, add64(v12, splat64(72u64 as u64)), a1);
				v48 = cat_w(v33, R([vdupq_n_u32(0); 2]));
				v52 = add64(v47, and_r(v29, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<2, 4>(v48), splat(63))), splat64((1i64 as i64) as u64))));
				v55 = add64(v31, sarv64(v29, and_r(lo::<2, 4>(v48), splat(63))));
				v57 = shlv64(v55, and_r(lo::<2, 4>(cat_w(v33, R([vdupq_n_u32(0); 2]))), splat(63)));
				v61 = bsl_w(v40, orr_r(v57, v52), v38);
				v44 = v61;
				break 'b8;
			} else {
				v44 = v38;
				break 'b8;
			}
		} else {
			v44 = v24;
			break 'b8;
		}
	}
	return v44;
}

/// `layer_part`, called.
pub(super) unsafe fn ib849bd497736d90f(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: i64;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v47: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	v1 = k;
	v8 = 0i64;
	v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v13 = (((v11.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v14 = id59c7ae05c93466d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v11);
	(v16, v17, v18, v19) = (v1, splat(v13 as u32), splat(v14 as u32), splat64(v8 as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v18);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = R(core::array::from_fn(|r| vshlq_u32(add_r(v17, v18).0[r], vdupq_n_s32(-1))));
					v35 = ic79fcecd8664911d(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, v11, 0u32, v34, 0u32, 0u64);
					v37 = bsl_w(v29, v35, v19);
					v39 = lt64s(v37, a1);
					v40 = and_r(v29, v39);
					v41 = bic_r(v29, v39);
					v43 = bsl_r(v40, add_r(v34, splat(1u32 as u32)), v17);
					v44 = bsl_r(v41, v34, v18);
					(v16, v17, v18, v19) = (v29, v43, v44, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v22 = clt_r(v17, splat(v14 as u32));
			v23 = v22;
			v24 = and_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v47 = ic79fcecd8664911d(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v24, v11, 0u32, v17, 0u32, 0u64);
				v50 = bsl_r(v24, eq64(v47, a1), v22);
				v53 = v50;
				break 'b9;
			} else {
				v53 = v22;
				break 'b9;
			}
		}
		v54 = v53;
		v55 = bic_r(v1, v54);
		return bsl_r(v55, splat(4294967295u32 as u32), v17);
	}
}

/// `rr_string`, called.
pub(super) unsafe fn ib85fc3747781dcbb(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v20: R<4>;
	let mut v24: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v78: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	'b3: {
		v2 = k;
		v11 = fla((cx.fp as u64).wrapping_add(768), 24);
		v12 = fla((cx.fp as u64).wrapping_add(1536), 24);
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			i1e55c341ea19f2e5(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1);
			v20 = fla((cx.fp as u64).wrapping_add(5120), 24);
			cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5120), &v2, 24);
			break 'b3;
		} else {
			i2638664b69a6f984(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v13, a1);
			v24 = fla((cx.fp as u64).wrapping_add(5120), 24);
			cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5120), &v2, 24);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(1536), &v2, 24);
		v28 = i1a3d3de76bc6e19e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, a1);
		v30 = cne_r(and_r(v28, splat(65535u32 as u32)), splat(46u32 as u32));
		v31 = v30;
		v32 = bic_r(v2, v31);
		v33 = fla((cx.fp as u64).wrapping_add(780), 24);
		v34 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
		v35 = fla((cx.fp as u64).wrapping_add(776), 24);
		v36 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
		v39 = orr_r(v30, clt_r(sub_r(v34, v36), splat(2u32 as u32)));
		v40 = v39;
		v41 = bic_r(v2, v40);
		v42 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
		v43 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
		v46 = lda_u8(add64(v42, cat_w(v43, R([vdupq_n_u32(0); 2]))), v41);
		v49 = orr_r(v39, cne_r(v46, splat((34i64 as i32) as u32)));
		v50 = v49;
		v51 = bic_r(v2, v50);
		v52 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
		v53 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
		v57 = lda_u8(add64(v52, cat_w(sub_r(v53, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))), v51);
		v61 = orr_r(v49, cne_r(v57, splat((34i64 as i32) as u32)));
		v62 = and_r(v2, v61);
		v63 = bic_r(v2, v62);
		v64 = any(&v63);
		if v64 {
			v66 = fla((cx.fp as u64).wrapping_add(2304), 24);
			zrob((cx.fp as u64).wrapping_add(2304), &v63, 24);
			v68 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
			{ let i = words2(iota(0)); stj_u64(v63, v68, |j| (((cx.fp as u64).wrapping_add(2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v70 = fla((cx.fp as u64).wrapping_add(2312), 24);
			v71 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
			{ let i = words2(iota(0)); stj_u32(v63, add_r(v71, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v74 = fla((cx.fp as u64).wrapping_add(2316), 24);
			v75 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
			{ let i = words2(iota(0)); stj_u32(v63, sub_r(v75, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v78 = fla((cx.fp as u64).wrapping_add(2320), 24);
			{ let i = words2(iota(0)); stj_u8(v63, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			cpy(l64(a2), at((cx.fp as u64).wrapping_add(2304), iota(0), 24), &v63, 24);
			v81 = if1bbe83791525719(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v63, v66);
			v82 = bsl_r(v63, v81, splat(if false { u32::MAX } else { 0 }));
			v85 = v82;
			break 'b6;
		} else {
			v85 = splat(if false { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	return v85;
}

/// `phase_ixhash`, called.
pub(super) unsafe fn ib886858fc9824b3b(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v1: R<2>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v64: R<4>;
	'b3: {
		v1 = k;
		v15 = fla((cx.fp as u64).wrapping_add(3584), 472);
		cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 472), l64(a2), &v1, 472);
		v17 = fla((cx.fp as u64).wrapping_add(3804), 472);
		v18 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
		v19 = bsl_r(v1, { let w0 = words2(a3); let w1 = words2(v18); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v20 = lda_u64(a1, v1);
		v22 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
		v26 = add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), a3)), R([vdupq_n_u32(0); 2])));
		v27 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 472);
		v28 = cge_r(v19, v27);
		v29 = v28;
		v30 = bic_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla((cx.fp as u64).wrapping_add(20224), 472);
			cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(3584), &v30, 472);
			v35 = ia7500de9eb9d10a7(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v30, splat64(a0 as u64), v33, v19);
			v36 = add_r(v35, splat(4u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v30, v36), 1);
			v41 = bsl_r(v30, cne_r(v39, splat(0u32 as u32)), v28);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v28;
			break 'b3;
		}
	}
	'b6: {
		v45 = v44;
		v46 = bic_r(v1, v45);
		v47 = any(&v46);
		if v47 {
			v49 = add64(v15, splat64(232u64 as u64));
			v50 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
			v51 = bsl_r(v46, { let w0 = words2(a3); let w1 = words2(v50); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v52 = add64(v15, splat64(56u64 as u64));
			v53 = cat_w(v19, R([vdupq_n_u32(0); 2]));
			v55 = add64(v52, mul64(v53, splat64(32u64 as u64)));
			v56 = add64(v15, splat64(16u64 as u64));
			v59 = lda_u32(add64(v56, mul64(v53, splat64(4u64 as u64))), v46);
			v60 = i2accee09f540c1bb(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v46, v49, v51, v55, v59);
			v61 = bsl_w(v46, v60, splat64(0u64 as u64));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	sta_u64(v26, v1, v64);
	return ;
}

/// `k0_args`, called.
pub(super) unsafe fn ib8acc8be5f197354(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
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
	let mut v51: i64;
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
	let mut v75: R<2>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v11 = 0u32;
	v17 = a0.wrapping_add(8u64);
	v18 = (((v17 as u64)) as *const u64).read_unaligned();
	v19 = a0.wrapping_add(32u64);
	v20 = (((v17 as u64)) as *const u64).read_unaligned();
	v21 = ie35d837f9a0594a5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v18, v19, v20, a4);
	(v23, v24, v25, v26, v27) = (v0, v21, v8, splat((0i64 as i32) as u32), splat(v11 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = i46a10c930b8b4caa(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v37, a0, v24);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 2]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
							v52 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v53 = sx64(a3);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							ibac445a0d5273914(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a1, 2u32, v51, v52, v53, v54, v57, cat_w(v24, R([vdupq_n_u32(0); 2])));
							v60 = i888b14247eddf2e7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a0, a1, v24, a5);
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
						v74 = ic836d9b9601ff74c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v71, a0, a4, v24);
						v75 = bsl_r(v71, v74, v24);
						(v23, v24, v25, v26, v27) = (v71, v75, v68, v69, v70);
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

/// `wave_gate_lowest_items_n`, called.
pub(super) unsafe fn ib8bd6781c9813a82(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v39: bool;
	let mut v42: u32;
	let mut v45: u32;
	'b3: {
		v4 = k;
		v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v15 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v14);
		v17 = (((v15.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 0u32);
		if v18 {
			v21 = (((v15.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v22 = (v21 == 0u32);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v18;
			break 'b3;
		}
	}
	'b6: {
		if v25 {
			v28 = (((v15.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
			v29 = (v28 == 1u32);
			v32 = v29;
			break 'b6;
		} else {
			v32 = v25;
			break 'b6;
		}
	}
	'b9: {
		v34 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v35 = (v34 == 4u32);
		if v35 {
			v39 = v32;
			break 'b9;
		} else {
			v39 = v35;
			break 'b9;
		}
	}
	'b12: {
		if v39 {
			v42 = (((v15.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v45 = v42;
			break 'b12;
		} else {
			v45 = 0u32;
			break 'b12;
		}
	}
	return v45;
}

/// `wv_doc`, called.
pub(super) unsafe fn ib8c387e8e022f773(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v28: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v42: R<4>;
	let mut v48: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	v0 = k;
	v14 = mul_r(splat(8u32 as u32), a2);
	v20 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v22 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v20)));
	v28 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v34 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v36 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v34)));
	v42 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v48 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v54 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v56 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v54)));
	v57 = fla((cx.fp as u64).wrapping_add(19200), 168);
	{ let i = words2(iota(0)); stj_u64(v0, add64(v22, v28), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(19208), 168);
	{ let i = words2(iota(0)); stj_u64(v0, add64(v36, v42), |j| (((cx.fp as u64).wrapping_add(19208)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v65 = fla((cx.fp as u64).wrapping_add(19216), 168);
	{ let i = words2(iota(0)); stj_u64(v0, v56, |j| (((cx.fp as u64).wrapping_add(19216)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(19224), 168);
	{ let i = words2(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(19224)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v69 = ld_u64(((cx.fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	i0ba56d3dad366b63(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, v48, add64(v57, splat64(32u64 as u64)));
	v72 = fla((cx.fp as u64).wrapping_add(24576), 168);
	cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((cx.fp as u64).wrapping_add(6400), 168);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((cx.fp as u64).wrapping_add(11776), 168);
	cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}

/// `clif_f16_column`, called.
pub(super) unsafe fn ib8dfcadc18c108ab(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v32: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v39: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = a4.wrapping_mul(v16);
		v18 = i62aec9a94da93022(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, 0u32);
		v19 = v17.wrapping_add(v18);
		if ((a3 == 0u32)) {
			v32 = v19;
			break 'b3;
		} else {
			'b6: {
				v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v29 = v27.wrapping_sub(a4.wrapping_shl(10u32 as u32));
				if ((v29 < 1024u32)) {
					v36 = v29;
					break 'b6;
				} else {
					v36 = 1024u32;
					break 'b6;
				}
			}
			v37 = i62aec9a94da93022(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3);
			v39 = v19.wrapping_add(v36.wrapping_mul(v37));
			v32 = v39;
			break 'b3;
		}
	}
	return v32;
}

/// `clif_f16_column`, called.
pub(super) unsafe fn ib8e5b1b4eced0d51(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v38: R<2>;
	let mut v27: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v36: R<2>;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = mul_r(a4, splat(v16 as u32));
		v18 = i62aec9a94da93022(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, 0u32);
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
			v34 = i62aec9a94da93022(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3);
			v36 = add_r(v19, mul_r(v33, splat(v34 as u32)));
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `consolidate_seal_items`'s chunk of every lane.
pub(super) unsafe fn ib8eca675c28e63e1(cx: Cx) {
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
	i76444d5197e2c431(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_semi_scan_items_inner`, called.
pub(super) unsafe fn ib919a8e32ff6ba98(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i3ab3e6685ffe35ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words2(v136)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_place_items`'s chunk of every lane.
pub(super) unsafe fn ib92dd9da2d29575c(cx: Cx) {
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
	i202035c2ba915d53(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_source_scan`'s chunk of every lane.
pub(super) unsafe fn ib96a6e3224760a45(cx: Cx) {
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
	i9d055c106f0a227a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_rowsout`'s chunk of every lane.
pub(super) unsafe fn ib973198f9f34c884(cx: Cx) {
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
	i1de96598c0b2a6c1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

