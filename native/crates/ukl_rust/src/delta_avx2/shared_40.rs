//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `clif_rows_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79517a27e0ef6fb4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v69: bool;
	let mut v88: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v95: bool;
	let mut v102: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v100: R<1>;
	let mut v123: bool;
	let mut v128: R<1>;
	'b5: {
		v6 = k;
		v24 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v28 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v30 = and_r(clt_r(a2, v24), splat(1));
		v37 = cne_r(and_r(and_r(v30, and_r(clt_r(splat(a3 as u32), v28), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
		v38 = and_r(v6, v37);
		v39 = bic_r(v6, v37);
		v40 = any(&v38);
		if v40 {
			'b8: {
				v42 = i208f94b88a7fa6e4(cx, fp.wrapping_add(6144), v38, a0, a1, a2, a3);
				v43 = bsl_r(v38, v42, splat(0u32 as u32));
				v44 = add_r(a1, splat(24u32 as u32));
				v47 = lda_u32_o(add64(a0, cat_w(v44, R([vdupq_n_u32(0); 1]))), v38);
				v49 = v47;
				v51 = and_r(v44, splat(((18446744073709551608u64 as u32)) as u32));
				v53 = add_r(v51, mul_r(v49, splat(8u32 as u32)));
				v58 = lda_u32_o(add64(a0, cat_w(add_r(v53, splat(a3.wrapping_mul(776u32) as u32)), R([vdupq_n_u32(0); 1]))), v38);
				v62 = cne_r(and_r(ceq_r(v58, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v63 = and_r(v38, v62);
				v64 = bic_r(v38, v62);
				v65 = any(&v63);
				if v65 {
					'b11: {
						v71 = lo::<1, 2>(a4);
						v72 = cat_w(v43, R([vdupq_n_u32(0); 1]));
						v73 = cat_w(v71, R([vdupq_n_u32(0); 1]));
						v81 = bsl_r(v63, ceq_r(and_r((lo::<1, 2>(and_r(add64(a0, v72), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v82 = and_r(v63, v81);
						v83 = bic_r(v63, v81);
						v84 = any(&v82);
						if v84 {
							sta_u32_o(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 1]))), v82, v71);
							break 'b11;
						} else {
							break 'b11;
						}
					}
					'b20: {
						v95 = any(&v83);
						if v95 {
							i5f904caf982d3e3f(cx, fp.wrapping_add(7680), v83, a0, v72, v73, 32u32);
							break 'b20;
						} else {
							break 'b20;
						}
					}
					v100 = bsl_r(v63, splat(1u32 as u32), splat(0u32 as u32));
					v87 = v100;
					break 'b8;
				} else {
					v87 = splat(0u32 as u32);
					break 'b8;
				}
			}
			'b19: {
				v88 = any(&v64);
				if v88 {
					'b21: {
						v102 = cat_w(v43, R([vdupq_n_u32(0); 1]));
						v109 = bsl_r(v64, ceq_r((lo::<1, 2>(and_r(add64(a0, v102), splat64(7u64 as u64)))), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v110 = and_r(v64, v109);
						v111 = bic_r(v64, v109);
						v112 = any(&v110);
						if v112 {
							sta_u64_o(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 1]))), v110, a4);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					'b24: {
						v123 = any(&v111);
						if v123 {
							i5f904caf982d3e3f(cx, fp.wrapping_add(7680), v111, a0, v102, a4, 64u32);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v128 = bsl_r(v64, splat(1u32 as u32), v87);
					v115 = v128;
					break 'b19;
				} else {
					v115 = v87;
					break 'b19;
				}
			}
			v116 = bsl_r(v38, v115, splat(0u32 as u32));
			v68 = v116;
			break 'b5;
		} else {
			v68 = splat(0u32 as u32);
			break 'b5;
		}
	}
	'b14: {
		v69 = any(&v39);
		if v69 {
			{ let mut b = bits(&v39); if b != 0 { let a = l64(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
			v134 = bsl_r(v39, splat(0u32 as u32), v68);
			v137 = v134;
			break 'b14;
		} else {
			v137 = v68;
			break 'b14;
		}
	}
	return v137;
}

/// `text_ascii`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7953c354512e6abc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v10: u32;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v23: u8;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v10 = a1.wrapping_add(a3);
		if ((v10 < a2)) {
			v15 = v10;
			break 'b3;
		} else {
			v15 = a2;
			break 'b3;
		}
	}
	'b7: {
		if ((a1 < v15)) {
			(v18, v19, v20) = (a1, v5, v9);
			'l6: loop {
				'b10: {
					v23 = (((a0.wrapping_add(((v18 as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v23 as u32)) >= 128u32)) {
						v34 = orr_r(v19, v0);
						(v37, v38) = (v34, 4294967295u32);
						break 'b10;
					} else {
						(v37, v38) = (v19, v20);
						break 'b10;
					}
				}
				v39 = bic_r(v0, v37);
				v40 = any(&v39);
				if v40 {
					v42 = v18.wrapping_add(1u32);
					if v40 {
						if ((v42 < v15)) {
							(v18, v19, v20) = (v42, v37, v38);
							continue 'l6;
						} else {
							(v27, v28) = (v37, v38);
							break 'b7;
						}
					} else {
						(v27, v28) = (v37, v38);
						break 'b7;
					}
				} else {
					(v27, v28) = (v37, v38);
					break 'b7;
				}
			}
		} else {
			(v27, v28) = (v5, v9);
			break 'b7;
		}
	}
	v29 = bic_r(v0, v27);
	return (if any(&v29) { v15 } else { v28 });
}

/// `change_rows_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79a6506c1a85e929(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `po_joins`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79bfc003b6e3fe4a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v7: u64;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: u32;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v3 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = id91d4d760ed03dc5(cx, fp.wrapping_add(12288), v3, a0, a1, a2);
		v10 = (((v7.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
		v12 = ne64(v8, splat64(((v10 as i64)) as u64));
		v13 = v12;
		v14 = and_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = (((v7.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v21 = bsl_r(v14, ne64(v8, splat64(((v18 as i64)) as u64)), v12);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		v25 = v24;
		v26 = and_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v30 = (((v7.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v33 = bsl_r(v26, ne64(v8, splat64(((v30 as i64)) as u64)), v24);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v24;
			break 'b6;
		}
	}
	return v36;
}

/// `wv_seeds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79dcae3ef5fa8099(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32) -> u32 {
	let mut v11: R<1>;
	let mut v23: u32;
	let mut v30: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v55: bool;
	let mut v61: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v92: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v98: u32;
	let mut v100: u32;
	let mut v101: u32;
	'b10: {
		'b5: {
			v11 = k;
			v23 = (((a2.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
			if ((a4 != 3u32)) {
				if ((v23 != 0u32)) {
					v30 = (((a2.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
					if ((v30 != 0u32)) {
						v38 = 0u32;
						break 'b10;
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if ((a4 == 0u32)) {
			v41 = (((a0.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
			v43 = (((a1.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v45 = v41.wrapping_mul(((v43 as u32)));
			v38 = v45;
			break 'b10;
		} else {
			if ((a4 == 1u32)) {
				v50 = (((a0.wrapping_add(544u64) as u64)) as *const u32).read_unaligned();
				v52 = (((a0.wrapping_add(576u64) as u64)) as *const u32).read_unaligned();
				v53 = v50.wrapping_add(v52);
				v38 = v53;
				break 'b10;
			} else {
				'b17: {
					v55 = (a4 == 2u32);
					if v55 {
						if ((v23 >= 2u32)) {
							v61 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v61 != 2u32)) {
								v66 = (((a0.wrapping_add(568u64) as u64)) as *const u32).read_unaligned();
								v67 = i9cb0e0f2447fc4be(cx, fp.wrapping_add(2048), v11, a0, a2);
								v68 = v66.wrapping_sub(v67);
								v38 = v68;
								break 'b10;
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
				if v55 {
					v73 = (((a0.wrapping_add(552u64) as u64)) as *const u32).read_unaligned();
					v74 = i9cb0e0f2447fc4be(cx, fp.wrapping_add(2048), v11, a0, a2);
					v75 = v73.wrapping_sub(v74);
					v77 = (((a0.wrapping_add(576u64) as u64)) as *const u32).read_unaligned();
					v78 = v75.wrapping_add(v77);
					v38 = v78;
					break 'b10;
				} else {
					'b26: {
						if ((a4 == 4u32)) {
							v83 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v83 == 0u32)) {
								v38 = 0u32;
								break 'b10;
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					}
					if ((v23 != 0u32)) {
						v92 = (((a0.wrapping_add(560u64) as u64)) as *const u32).read_unaligned();
						v94 = (((a3.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v95 = v92.wrapping_mul(v94);
						v38 = v95;
						break 'b10;
					} else {
						v98 = (((a0.wrapping_add(560u64) as u64)) as *const u32).read_unaligned();
						v100 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v101 = v98.wrapping_mul(v100);
						v38 = v101;
						break 'b10;
					}
				}
			}
		}
	}
	return v38;
}

/// `consolidate_xpasses_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a001132b6f8d7e6(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v92: R<1>;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v109: R<1>;
	let mut v104: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: bool;
	let mut v126: u32;
	let mut v145: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v139: u32;
	let mut v142: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7680);
	v51 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v5);
	v53 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = cne_r(a27, splat(0u32 as u32));
	v58 = and_r(v5, v57);
	v59 = bic_r(v5, v58);
	v60 = any(&v59);
	if v60 {
		'b7: {
			if v60 {
				if ((0u32 < v44)) {
					v64 = 0u32;
					'l8: loop {
						'b13: {
							v70 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v71 = a4.wrapping_add(v70);
							v72 = a5.wrapping_add(v70);
							v76 = v71.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v77 = (((v76 as u64)) as *const u32).read_unaligned();
							v78 = (v77 == 0u32);
							if v78 {
								v92 = splat(if v78 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v89 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v90 = (v89 != 0u32);
									if v90 {
										v103 = splat(if v90 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v101 = bsl_r(v59, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
										v103 = v101;
										break 'b18;
									}
								}
								v104 = bsl_r(v59, v103, splat(if v78 { u32::MAX } else { 0 }));
								v92 = v104;
								break 'b13;
							}
						}
						'b19: {
							v93 = v92;
							v94 = and_r(v59, v93);
							v95 = any(&v94);
							if v95 {
								i85a55303f8996ecd(cx, fp.wrapping_add(20480), v94, v71, 0u32);
								v109 = v94;
								break 'b19;
							} else {
								v109 = v35;
								break 'b19;
							}
						}
						'b24: {
							v110 = bic_r(v59, v109);
							v111 = bic_r(v110, v58);
							v112 = any(&v111);
							if v112 {
								'b25: {
									v117 = a1.wrapping_add((((v64.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v120 = a2.wrapping_add(((v64.wrapping_mul(v49) as u64)));
									v121 = i7ddac3e4dbe760f4(cx, fp.wrapping_add(20480), v111, v50, v117, v120, v71, v72);
									if v121 {
										v126 = 1u32;
										break 'b25;
									} else {
										v126 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v76 as u64)) as *mut u32).write_unaligned(v126);
									if v121 {
										v132 = v71.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v133 = (((v132 as u64)) as *const u32).read_unaligned();
										(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v121 {
										v139 = i5f016ab952b8eb8d(cx, fp.wrapping_add(20480), v111, v50, v117, v120, v71, v72);
										v142 = v139;
										break 'b37;
									} else {
										v142 = 0u32;
										break 'b37;
									}
								}
								i85a55303f8996ecd(cx, fp.wrapping_add(20480), v111, v71, v142);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v60 {
							v145 = v64.wrapping_add(1u32);
							if v60 {
								if ((v145 < v44)) {
									v64 = v145;
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v60 {
			if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v59);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `wave_semi_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a055fbff9813528(cx: Cx) {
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
	i52f11ee704db5c8b(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_end_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a647e2626fdcd9d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v2);
			v37 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v30, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
			v39 = lda_u32_o(add64(a0, splat64(520u64 as u64)), v2);
			v44 = lda_u32_o(add64(a0, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v37)), R([vdupq_n_u32(0); 1]))), v2);
			v48 = lda_u32_o(add64(a0, cat_w(add_r(v44, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v50 = ceq_r(v48, splat(0u32 as u32));
			v51 = bic_r(v2, v50);
			v52 = any(&v51);
			if v52 {
				v58 = i0f9c3232aff60ed5(cx, fp.wrapping_add(2048), v51, a0, v37, splat(a4 as u32));
				v62 = lda_u32_o(add64(a0, cat_w(add_r(v58, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v51);
				v63 = idebbd5fad8a1e61e(cx, fp.wrapping_add(2048), v51, a1, v62);
				v64 = bsl_r(v51, v63, splat(4294967295u32 as u32));
				v56 = v64;
				break 'b5;
			} else {
				v56 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v54 = i92cb75a459ad4faa(cx, fp.wrapping_add(0), v2, v13, v17, v22, a3, a4);
			v56 = v54;
			break 'b5;
		}
	}
	return v56;
}

/// `ch_pv_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a6e2929ef60670f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v13: i64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: u32;
	let mut v32: u32;
	let mut v36: i64;
	let mut v39: R<1>;
	let mut v40: i64;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v58: u32;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v13 = 0i64;
		v19 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v23 = ceq_r(a3, splat(4294967294u32 as u32));
		v24 = and_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			v30 = (((a1.wrapping_add(((v21.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = (2147483648u32 | v19.wrapping_shl(8u32 as u32));
			v36 = (((v32 | 4u32.wrapping_mul(v30).wrapping_add(2u32))) as i64);
			(v39, v40) = (v24, v36);
			break 'b3;
		} else {
			(v39, v40) = (v6, v13);
			break 'b3;
		}
	}
	'b8: {
		v41 = bic_r(v0, v39);
		v42 = any(&v41);
		if v42 {
			'b9: {
				v44 = i75773bc31b42d647(cx, fp.wrapping_add(10240), v41, a0, splat64(a1 as u64), splat64(a2 as u64), a3);
				v46 = cne_r(v44, splat(4294967295u32 as u32));
				v47 = and_r(v41, v46);
				v48 = any(&v47);
				if v48 {
					v53 = add_r(v44, splat(8u32 as u32));
					v56 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v47, v53), 1);
					v58 = (2147483648u32 | v19.wrapping_shl(8u32 as u32));
					v63 = bsl_w(v47, cat_w(orr_r(splat(v58 as u32), add_r(mul_r(splat(4u32 as u32), v56), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), splat64(v40 as u64));
					v64 = orr_r(v39, v47);
					(v67, v68) = (v64, v63);
					break 'b9;
				} else {
					(v67, v68) = (v39, splat64(v40 as u64));
					break 'b9;
				}
			}
			v69 = bic_r(v41, v67);
			v70 = any(&v69);
			if v70 {
				v73 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v69);
				v74 = iaaef0555156b2dbf(cx, fp.wrapping_add(10240), v69, a0, v73, a3, splat(5u32 as u32));
				v75 = bsl_w(v69, v74, v68);
				v51 = v75;
				break 'b8;
			} else {
				v51 = v68;
				break 'b8;
			}
		} else {
			v51 = splat64(v40 as u64);
			break 'b8;
		}
	}
	return v51;
}

/// `drop_parts_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a7b33c3aadce723(cx: Cx) {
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
	ic451310b87c9a48b(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ch_pv_head_term`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a8e2e8b48266968(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v14: u32;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: i64;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v104: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	'b5: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v14 = 0u32;
		sta_u64(a4, v2, splat64((0i64 as i64) as u64));
		v23 = add64(a2, splat64(28u64 as u64));
		v24 = lda_u32(v23, v2);
		v26 = ceq_r(v24, splat(0u32 as u32));
		v27 = and_r(v2, v26);
		v28 = any(&v27);
		if v28 {
			v30 = lda_u64(a2, v27);
			v32 = lda_u64(add64(a2, splat64(8u64 as u64)), v27);
			v33 = ((-1i64 as i32) as i64);
			v35 = ice8d0acf3ac66970(cx, fp.wrapping_add(10240), v27, a0, v30, v32, splat64(v33 as u64), splat64(v33 as u64), splat64(((a3 as i64)) as u64));
			v37 = ceq_r(v35, splat(4294967295u32 as u32));
			v38 = bic_r(v27, v37);
			v39 = any(&v38);
			if v39 {
				v47 = lda_u64(a2, v38);
				v49 = i22e7ffc143531e2f(cx, fp.wrapping_add(10240), v38, a0, v47, cat_w(v35, R([vdupq_n_u32(0); 1])), a4);
				v50 = bsl_r(v38, v49, splat(0u32 as u32));
				(v42, v43) = (v27, v50);
				break 'b5;
			} else {
				(v42, v43) = (v27, splat(0u32 as u32));
				break 'b5;
			}
		} else {
			(v42, v43) = (v10, splat(v14 as u32));
			break 'b5;
		}
	}
	'b10: {
		v44 = bic_r(v2, v42);
		v45 = any(&v44);
		if v45 {
			'b11: {
				v53 = lda_u32(v23, v44);
				v55 = ceq_r(v53, splat(1u32 as u32));
				v56 = and_r(v44, v55);
				v57 = any(&v56);
				if v57 {
					v63 = lda_u32(add64(a2, splat64(32u64 as u64)), v56);
					v64 = i6e5f5b13a035e9ef(cx, fp.wrapping_add(10240), v56, a1, v63, splat(a3 as u32));
					sta_u64(a4, v56, v64);
					v66 = bsl_r(v56, splat(1u32 as u32), v43);
					v67 = orr_r(v42, v56);
					(v70, v71) = (v67, v66);
					break 'b11;
				} else {
					(v70, v71) = (v42, v43);
					break 'b11;
				}
			}
			v72 = bic_r(v44, v70);
			v73 = any(&v72);
			if v73 {
				'b16: {
					v75 = add64(a2, splat64(32u64 as u64));
					v76 = lda_u32(v75, v72);
					v80 = lda_u32_o(add64(a1, cat_w(add_r(v76, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v72);
					v82 = clt_r(splat(a3 as u32), v80);
					v83 = and_r(v72, v82);
					v84 = any(&v83);
					if v84 {
						v87 = lda_u32(v75, v83);
						v88 = add_r(v87, splat(40u32 as u32));
						v93 = lda_u64_o(add64(a1, cat_w(add_r(v88, splat(8u32.wrapping_mul(a3) as u32)), R([vdupq_n_u32(0); 1]))), v83);
						sta_u64(a4, v83, v93);
						v95 = bsl_r(v83, splat(1u32 as u32), v71);
						v96 = orr_r(v70, v83);
						(v99, v100) = (v96, v95);
						break 'b16;
					} else {
						(v99, v100) = (v70, v71);
						break 'b16;
					}
				}
				v101 = bic_r(v72, v99);
				v102 = any(&v101);
				if v102 {
					'b21: {
						v104 = lda_u32(v75, v101);
						v108 = lda_u32_o(add64(a1, cat_w(add_r(v104, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v101);
						v110 = ceq_r(v108, splat(1u32 as u32));
						v111 = and_r(v101, v110);
						v112 = any(&v111);
						if v112 {
							sta_u64(a4, v111, splat64((1i64 as i64) as u64));
							v116 = bsl_r(v111, splat(5u32 as u32), v100);
							v117 = orr_r(v99, v111);
							(v120, v121) = (v117, v116);
							break 'b21;
						} else {
							(v120, v121) = (v99, v100);
							break 'b21;
						}
					}
					v122 = bic_r(v101, v120);
					v123 = any(&v122);
					if v123 {
						'b26: {
							v125 = lda_u64(a2, v122);
							v127 = lda_u64(add64(a2, splat64(8u64 as u64)), v122);
							v128 = lda_u32(v75, v122);
							v132 = lda_u32_o(add64(a1, cat_w(add_r(v128, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v122);
							v134 = sx64(v132);
							v136 = ice8d0acf3ac66970(cx, fp.wrapping_add(10240), v122, a0, v125, v127, v134, splat64((((-1i64 as i32) as i64)) as u64), splat64((0i64 as i64) as u64));
							v138 = ceq_r(v136, splat(4294967295u32 as u32));
							v139 = bic_r(v122, v138);
							v140 = any(&v139);
							if v140 {
								v143 = lda_u64(a2, v139);
								v145 = i22e7ffc143531e2f(cx, fp.wrapping_add(10240), v139, a0, v143, cat_w(v136, R([vdupq_n_u32(0); 1])), a4);
								v146 = bsl_r(v139, v145, splat(0u32 as u32));
								v149 = v146;
								break 'b26;
							} else {
								v149 = splat(0u32 as u32);
								break 'b26;
							}
						}
						v150 = bsl_r(v122, v149, v121);
						v60 = v150;
						break 'b10;
					} else {
						v60 = v121;
						break 'b10;
					}
				} else {
					v60 = v100;
					break 'b10;
				}
			} else {
				v60 = v71;
				break 'b10;
			}
		} else {
			v60 = v43;
			break 'b10;
		}
	}
	return v60;
}

/// `phase_freeze`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ab34323c96e693a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v16: u8;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v36: u64;
	let mut v40: u64;
	v4 = k;
	v11 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v12 = a1.wrapping_add(336u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = (v13 as u32);
	v16 = (((v11.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v17 = (v16 as u32);
	v18 = (fp as u64).wrapping_add(7168);
	i51982775fbd0472d(cx, fp.wrapping_add(22528), v4, a0);
	v20 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 216);
	v22 = (((v18 as u64)) as *const u32).read_unaligned();
	if8623cc204460d79(cx, fp.wrapping_add(22528), v4, a1, v14, v17, v22);
	v24 = (((v12 as u64)) as *const u64).read_unaligned();
	v28 = a1.wrapping_add((((((v24 as u32)).wrapping_add(12u32)) as u64)));
	v29 = (fp as u64).wrapping_add(14080);
	ic0e3bcb356137f72(cx, fp.wrapping_add(22528), v4, a0, a1);
	v31 = (fp as u64).wrapping_add(39936);
	core::ptr::copy((v31 as u64) as *const u8, (v29 as u64) as *mut u8, 248);
	v33 = i17cb6ed76070f05a(cx, fp.wrapping_add(22528), v4, v29);
	(((v28 as u64)) as *mut u32).write_unaligned(v33);
	v36 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	if8623cc204460d79(cx, fp.wrapping_add(22528), v4, a1, ((v36 as u32)), 0u32, 0u32);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	if8623cc204460d79(cx, fp.wrapping_add(22528), v4, a1, ((v40 as u32)), 0u32, 0u32);
	return ;
}

/// `merge_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ab5c0931aeaeabd(cx: Cx) {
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
	i67227cce9e1f1fad(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ord_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ac1f4a05539ec8e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v105: u64;
	let mut v110: u32;
	let mut v113: u32;
	let mut v115: bool;
	let mut v117: u32;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v73: R<2>;
	let mut v75: u64;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<2>;
	v2 = k;
	v19 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = i3da52405010071fc(cx, fp.wrapping_add(18944), v2, a0, v22);
	v24 = fla((fp as u64).wrapping_add(6912), 144);
	v26 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v27 = (fp as u64).wrapping_add(11520);
	i67c6cb7ce43562bb(cx, fp.wrapping_add(18944), v2, a0, v26);
	v29 = (fp as u64).wrapping_add(27648);
	core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 80);
	cpy(at((fp as u64).wrapping_add(6912), iota(0), 144), [(v27 as u64); 8], &v2, 80);
	v32 = fla((fp as u64).wrapping_add(7008), 144);
	v33 = (fp as u64).wrapping_add(6152);
	v34 = (((v33 as u64)) as *const u32).read_unaligned();
	stj_u32(v2, splat(v34 as u32), |j| (((fp as u64).wrapping_add(7008)).wrapping_add(j as u64 * 144)) as *mut u8);
	v37 = 0u32;
	'l1: loop {
		'b4: {
			v38 = add64(v24, splat64(80u64 as u64));
			v40 = ((v37 as u64)).wrapping_mul(4u64);
			v41 = add64(v38, splat64(v40 as u64));
			v42 = (((v33 as u64)) as *const u32).read_unaligned();
			if ((v37 < v42)) {
				v105 = (((v19 as u64)) as *const u64).read_unaligned();
				v110 = (((v105.wrapping_shr(((16u32.wrapping_mul(v37) as u64)) as u32) as u32)) & 65535u32);
				v113 = v110;
				break 'b4;
			} else {
				v113 = 0u32;
				break 'b4;
			}
		}
		'b9: {
			stj_u32(v2, splat(v113 as u32), |j| (((fp as u64).wrapping_add(6912).wrapping_add(80u64).wrapping_add((v40 as u64))).wrapping_add(j as u64 * 144)) as *mut u8);
			v115 = any(&v2);
			if v115 {
				v117 = v37.wrapping_add(1u32);
				if v115 {
					if ((v117 < 4u32)) {
						v37 = v117;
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
		v45 = fla((fp as u64).wrapping_add(7016), 144);
		v46 = (fp as u64).wrapping_add(6156);
		v47 = (((v46 as u64)) as *const u32).read_unaligned();
		stj_u32(v2, splat(v47 as u32), |j| (((fp as u64).wrapping_add(7016)).wrapping_add(j as u64 * 144)) as *mut u8);
		v49 = fla((fp as u64).wrapping_add(7048), 144);
		v50 = (((v46 as u64)) as *const u32).read_unaligned();
		v51 = fla((fp as u64).wrapping_add(19456), 104);
		cpy(at((fp as u64).wrapping_add(19456), iota(0), 104), at((fp as u64).wrapping_add(6912), iota(0), 144), &v2, 104);
		v53 = fla((fp as u64).wrapping_add(19552), 104);
		v54 = ld_u32(((fp as u64).wrapping_add(19552)) as *const u8, iota(0), 104);
		v55 = add64(v51, splat64(80u64 as u64));
		v56 = (((fp as u64).wrapping_add(19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v57 = i07e1feea40fd57a3(cx, fp.wrapping_add(23552), v2, v23, splat(v50 as u32), v56, v55);
		stj_u8(v2, and_r(cne_r(v57, splat(4294967295u32 as u32)), splat(1)), |j| (((fp as u64).wrapping_add(7048)).wrapping_add(j as u64 * 144)) as *mut u8);
		v60 = fla((fp as u64).wrapping_add(7020), 144);
		v61 = fla((fp as u64).wrapping_add(6960), 144);
		v62 = ld_u32(((fp as u64).wrapping_add(6960)) as *const u8, iota(0), 144);
		v63 = fla((fp as u64).wrapping_add(6956), 144);
		v64 = ld_u32(((fp as u64).wrapping_add(6956)) as *const u8, iota(0), 144);
		stj_u32(v2, sub_r(v62, v64), |j| (((fp as u64).wrapping_add(7020)).wrapping_add(j as u64 * 144)) as *mut u8);
		v67 = fla((fp as u64).wrapping_add(7024), 144);
		v68 = ld_u32(((fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		stj_u32(v2, R([{ let r = 0usize; vshlq_u32(sub_r(add_r(v68, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)) }]), |j| (((fp as u64).wrapping_add(7024)).wrapping_add(j as u64 * 144)) as *mut u8);
		v73 = fla((fp as u64).wrapping_add(7028), 144);
		v75 = (((v23.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		stj_u32(v2, splat(384u32.wrapping_add(((v75 as u32))) as u32), |j| (((fp as u64).wrapping_add(7028)).wrapping_add(j as u64 * 144)) as *mut u8);
		v79 = fla((fp as u64).wrapping_add(7032), 144);
		v80 = ld_u32(((fp as u64).wrapping_add(7028)) as *const u8, iota(0), 144);
		stj_u32(v2, add_r(v80, splat(32u32 as u32)), |j| (((fp as u64).wrapping_add(7032)).wrapping_add(j as u64 * 144)) as *mut u8);
		v83 = fla((fp as u64).wrapping_add(7036), 144);
		v84 = ld_u32(((fp as u64).wrapping_add(7032)) as *const u8, iota(0), 144);
		v85 = ld_u32(((fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		v87 = add_r(mul_r(splat(4u32 as u32), v85), splat(7u32 as u32));
		stj_u32(v2, add_r(v84, and_r(v87, splat(((!7u32)) as u32))), |j| (((fp as u64).wrapping_add(7036)).wrapping_add(j as u64 * 144)) as *mut u8);
		v92 = fla((fp as u64).wrapping_add(7040), 144);
		v93 = ld_u32(((fp as u64).wrapping_add(7036)) as *const u8, iota(0), 144);
		v94 = ld_u32(((fp as u64).wrapping_add(7024)) as *const u8, iota(0), 144);
		stj_u32(v2, add_r(v93, mul_r(splat(8u32 as u32), v94)), |j| (((fp as u64).wrapping_add(7040)).wrapping_add(j as u64 * 144)) as *mut u8);
		v98 = fla((fp as u64).wrapping_add(7044), 144);
		v99 = ld_u32(((fp as u64).wrapping_add(7040)) as *const u8, iota(0), 144);
		stj_u32(v2, add_r(v99, splat(16u32 as u32)), |j| (((fp as u64).wrapping_add(7044)).wrapping_add(j as u64 * 144)) as *mut u8);
		v102 = fla((fp as u64).wrapping_add(14336), 144);
		cpyb((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(6912), &v2, 144);
		return ;
	}
}

/// `layer_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7acbdd3063e0bc19(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v8: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	'b5: {
		v6 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v6) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v6, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = lda_u64(add64(a0, splat64(336u64 as u64)), v6);
				v20 = add64(a0, v18);
				v22 = lda_u32(add64(a0, splat64(444u64 as u64)), v6);
				v23 = ceq_r(v22, splat(0u32 as u32));
				v24 = v23;
				v25 = bic_r(v6, v24);
				v26 = add64(a0, splat64(392u64 as u64));
				v27 = lda_u64(v26, v25);
				v30 = orr_r(v23, eq64(v27, splat64(0u64 as u64)));
				v31 = and_r(v6, v30);
				v32 = any(&v31);
				if v32 {
					v38 = i9312600e2c3a4a18(cx, fp.wrapping_add(1536), v31, v20);
					(v41, v42) = (v31, v38);
					break 'b6;
				} else {
					(v41, v42) = (v8, splat(v10 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v6, v41);
			v44 = any(&v43);
			if v44 {
				v47 = lda_u32_o(add64(v20, splat64(8u64 as u64)), v43);
				v48 = lda_u64(v26, v43);
				v52 = lda_u32_o(add64(add64(a0, v48), splat64(4u64 as u64)), v43);
				v54 = bsl_r(v43, add_r(v47, v52), v42);
				v36 = v54;
				break 'b5;
			} else {
				v36 = v42;
				break 'b5;
			}
		} else {
			v34 = i899aa7b497dbbd07(cx, fp.wrapping_add(0), v6, v11);
			v36 = splat(v34 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `atom_is`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7aed316518a411cd(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v53: R<1>;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v78: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: u32;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v82: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = false;
		v17 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
		v18 = add_r(v17, splat(88u32 as u32));
		v21 = and_r(v18, splat(((!0u32)) as u32));
		v22 = lda_u64(a0, v2);
		v25 = lda_u32_o(add64(v22, cat_w(v18, R([vdupq_n_u32(0); 1]))), v2);
		v28 = add_r(v21, mul_r(v25, splat((1i64 as i32) as u32)));
		v30 = ceq_r(a1, splat(0u32 as u32));
		v31 = bic_r(v2, v30);
		v32 = any(&v31);
		if v32 {
			v35 = i3b64381752ec3ccf(cx, fp.wrapping_add(4096), v31, a0, sub_r(a1, splat(1u32 as u32)));
			v36 = bsl_r(v31, v35, splat(0u32 as u32));
			v39 = v36;
			break 'b3;
		} else {
			v39 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v40 = i3b64381752ec3ccf(cx, fp.wrapping_add(4096), v2, a0, a1);
	v41 = fla((fp as u64).wrapping_add(2304), 4);
	v43 = lda_u32_o(add64(a2, splat64(8u64 as u64)), v2);
	{ let p = ((fp as u64).wrapping_add(2304)) as *mut u32; let v: R<1> = v43; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v2.0[r], v.0[r], o)); } }
	(v46, v47, v48, v49, v50) = (v2, splat(v11 as u32), v39, splat(if v15 { u32::MAX } else { 0 }), v8);
	'l4: loop {
		'b9: {
			v51 = any(&v46);
			if v51 {
				v60 = fla((fp as u64).wrapping_add(2560), 4);
				v61 = id83ded0312ae407d(cx, fp.wrapping_add(4096), v46, a2, v41, v60);
				v62 = bsl_r(v46, v61, v47);
				v63 = cne_r(v61, splat(0u32 as u32));
				v66 = and_r(v63, cne_r(v62, splat(4294967295u32 as u32)));
				v67 = and_r(v46, v66);
				v68 = any(&v67);
				if v68 {
					(v73, v74, v75, v76, v77) = (v67, 0u32, v48, v49, v50);
					'l10: loop {
						'b15: {
							v78 = any(&v73);
							if v78 {
								v85 = clt_r(splat(v74 as u32), v62);
								v86 = and_r(v73, v85);
								v87 = any(&v86);
								if v87 {
									v90 = cge_r(v75, v40);
									v91 = v90;
									v92 = bic_r(v86, v91);
									v93 = lda_u64(a0, v92);
									v97 = lda_u8(add64(v93, cat_w(add_r(v28, v75), R([vdupq_n_u32(0); 1]))), v92);
									v98 = v97;
									v99 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2560)) as *const u32).add(8 * r)) }]);
									v100 = 8u32.wrapping_mul(v74);
									v105 = orr_r(v90, cne_r(v98, and_r(R([{ let r = 0usize; vshlq_u32(v99.0[r], vdupq_n_s32(-(((v100 as u32) % 32) as i32))) }]), splat(255u32 as u32))));
									v106 = and_r(v86, v105);
									v107 = bsl_r(v106, splat(if false { u32::MAX } else { 0 }), v76);
									v108 = orr_r(v77, v106);
									v109 = bic_r(v86, v108);
									v110 = any(&v109);
									if v110 {
										v113 = v74.wrapping_add(1u32);
										v115 = bsl_r(v109, add_r(v75, splat(1u32 as u32)), v75);
										(v73, v74, v75, v76, v77) = (v109, v113, v115, v107, v108);
										continue 'l10;
									} else {
										(v80, v81) = (v108, v107);
										break 'b15;
									}
								} else {
									(v80, v81) = (v77, v76);
									break 'b15;
								}
							} else {
								(v80, v81) = (v77, v76);
								break 'b15;
							}
						}
						v82 = bic_r(v67, v80);
						(v46, v47, v48, v49, v50) = (v82, v62, v75, v81, v80);
						continue 'l4;
					}
				} else {
					v53 = v62;
					break 'b9;
				}
			} else {
				v53 = v47;
				break 'b9;
			}
		}
		v54 = bic_r(v2, v50);
		v55 = ceq_r(v53, splat(0u32 as u32));
		return bsl_r(v54, and_r(v55, ceq_r(v48, v40)), v49);
	}
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b112dd83772ed80(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: bool;
	let mut v8: u64;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v15: R<1>;
	'b3: {
		v0 = k;
		v5 = ie508f0739a46df26(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = (v5 != 4294967295u32);
		if v6 {
			v8 = (fp as u64).wrapping_add(6400);
			i67c6cb7ce43562bb(cx, fp.wrapping_add(9728), v0, a0, v5);
			v10 = (fp as u64).wrapping_add(18432);
			core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 80);
			v12 = ifdb249e7dd245049(cx, fp.wrapping_add(9728), v0, a0, a1, v5, v8, a2);
			v15 = v12;
			break 'b3;
		} else {
			v15 = splat(if v6 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v15;
}

/// `replaced_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b441afb9539e7ed(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u64, a7: u32) -> R<1> {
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
	let mut v303: u32;
	let mut v296: u64;
	let mut v298: u64;
	let mut v301: u32;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v226: R<1>;
	let mut v130: u32;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v249: R<1>;
	let mut v305: u32;
	let mut v306: R<1>;
	let mut v255: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v372: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v257: R<1>;
	let mut v292: R<1>;
	let mut v374: u32;
	let mut v379: R<1>;
	let mut v381: u64;
	let mut v382: R<1>;
	let mut v320: R<1>;
	let mut v259: R<1>;
	let mut v260: u32;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v270: u64;
	let mut v271: R<1>;
	let mut v375: R<1>;
	let mut v376: R<2>;
	let mut v324: R<1>;
	let mut v261: R<1>;
	let mut v262: R<2>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v395: u32;
	let mut v326: R<1>;
	let mut v361: u32;
	let mut v284: u32;
	let mut v328: R<1>;
	let mut v329: u32;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v339: u64;
	let mut v340: R<1>;
	let mut v330: R<1>;
	let mut v331: R<2>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v353: u32;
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
				v39 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v37.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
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
									v61 = fla((fp as u64).wrapping_add(7680), 376);
									v62 = fla((fp as u64).wrapping_add(19712), 376);
									id3288e0cc81e0185(cx, fp.wrapping_add(45056), v40, a0, a1, a2, a3, a5);
									v64 = fla((fp as u64).wrapping_add(64000), 376);
									cpyb((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(64000), &v40, 376);
									cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(19712), &v40, 376);
									v67 = ie6d84d46f56242d3(cx, fp.wrapping_add(45056), v40, v61);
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
														v86 = i2668b26d1295b526(cx, fp.wrapping_add(45056), v82, a0, a1, v71, a2, a3, a5);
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
																					v107 = add_r(splat(a7 as u32), v72);
																					v108 = ibcc5c47fffe10d12(cx, fp.wrapping_add(45056), v105, a0, splat(a1 as u32), v71, splat(v106 as u32));
																					i5226601468a40f67(cx, fp.wrapping_add(45056), v105, a6, v107, splat(v106 as u32), v108);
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
																	v114 = add_r(splat(a7 as u32), v72);
																	v116 = (((base_on(&v113, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v117 = mul_r(splat(4u32 as u32), v114);
																	{ let i = words1(v117); stj_u32(v113, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v116 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i573aee0fb2be9325(cx, fp.wrapping_add(46592), v113, a6, v114, splat((-1i64 as i32) as u32));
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
														v138 = ie6d84d46f56242d3(cx, fp.wrapping_add(45056), v96, v61);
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
											v152 = ie250cbed1a946b99(cx, fp.wrapping_add(45056), v51, a2, a3, v151);
											id4078b907252201d(cx, fp.wrapping_add(45056), v51, a6, a7, v151, v152);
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
							(((a6.wrapping_add(((v156.wrapping_add(((4u32.wrapping_mul(a7) as u64))) as u64))) as u64)) as *mut i32).write_unaligned((1i64 as i32));
							i573aee0fb2be9325(cx, fp.wrapping_add(46592), v51, a6, splat(a7 as u32), splat((1i64 as i32) as u32));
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
						v178 = fla((fp as u64).wrapping_add(7424), 376);
						v179 = fla((fp as u64).wrapping_add(19456), 376);
						id3288e0cc81e0185(cx, fp.wrapping_add(45056), v51, a0, a1, a2, a3, a5);
						v181 = fla((fp as u64).wrapping_add(64000), 376);
						cpyb((fp as u64).wrapping_add(19456), (fp as u64).wrapping_add(64000), &v51, 376);
						cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(19456), &v51, 376);
						v184 = ie6d84d46f56242d3(cx, fp.wrapping_add(45056), v51, v178);
						(v187, v188, v189, v190) = (v51, v184, v50, v49);
						'l28: loop {
							'b42: {
								v191 = any(&v187);
								if v191 {
									v199 = cne_r(v188, splat(4294967295u32 as u32));
									v200 = and_r(v187, v199);
									v201 = any(&v200);
									if v201 {
										v204 = i2668b26d1295b526(cx, fp.wrapping_add(45056), v200, a0, a1, v188, a2, a3, a4);
										v205 = v204;
										v206 = and_r(v200, v205);
										v207 = bsl_r(v206, splat(0u32 as u32), v189);
										v208 = orr_r(v190, v206);
										v209 = bic_r(v200, v208);
										v210 = any(&v209);
										if v210 {
											v213 = ie6d84d46f56242d3(cx, fp.wrapping_add(45056), v209, v178);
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
										v219 = fla((fp as u64).wrapping_add(31744), 376);
										id3288e0cc81e0185(cx, fp.wrapping_add(45056), v195, a0, a1, a2, a3, a5);
										cpyb((fp as u64).wrapping_add(31744), (fp as u64).wrapping_add(64000), &v195, 376);
										cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(31744), &v195, 376);
										v223 = ie6d84d46f56242d3(cx, fp.wrapping_add(45056), v195, v178);
										(v229, v230, v231) = (v195, v223, splat(0u32 as u32));
										'l66: loop {
											v232 = any(&v229);
											if v232 {
												v235 = cne_r(v230, splat(4294967295u32 as u32));
												v236 = and_r(v229, v235);
												v237 = any(&v236);
												if v237 {
													'b92: {
														v240 = i2668b26d1295b526(cx, fp.wrapping_add(45056), v236, a0, a1, v230, a2, a3, a5);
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
																					v261 = add_r(splat(a7 as u32), v231);
																					v262 = i644a3c7a633dea71(cx, fp.wrapping_add(45056), v259, a0, a1, v230, v260);
																					i4b3e2dc016be659d(cx, fp.wrapping_add(45056), v259, a6, v261, v260, v262);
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
																	v268 = add_r(splat(a7 as u32), v231);
																	v270 = (((base_on(&v267, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v271 = mul_r(splat(4u32 as u32), v268);
																	{ let i = words1(v271); stj_u32(v267, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v270 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i573aee0fb2be9325(cx, fp.wrapping_add(46592), v267, a6, v268, splat((-1i64 as i32) as u32));
																	v255 = v267;
																	break 'b99;
																} else {
																	v255 = v242;
																	break 'b99;
																}
															}
															v257 = bsl_r(v255, add_r(v231, splat(1u32 as u32)), v231);
															v249 = v257;
															break 'b92;
														} else {
															v249 = v231;
															break 'b92;
														}
													}
													v250 = bic_r(v236, v193);
													v251 = any(&v250);
													if v251 {
														v292 = ie6d84d46f56242d3(cx, fp.wrapping_add(45056), v250, v178);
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
												v303 = 0u32;
												break 'b72;
											} else {
												v296 = (fp as u64).wrapping_add(50944);
												i67c6cb7ce43562bb(cx, fp.wrapping_add(54272), v195, a0, a1);
												v298 = (fp as u64).wrapping_add(62976);
												core::ptr::copy((v298 as u64) as *const u8, (v296 as u64) as *mut u8, 80);
												v301 = (((v296.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
												v303 = v301;
												break 'b72;
											}
										}
										if v196 {
											if ((0u32 < v303)) {
												(v305, v306) = (0u32, splat(0u32 as u32));
												'l96: loop {
													'b113: {
														v307 = i7b112dd83772ed80(cx, fp.wrapping_add(45056), v195, a0, a1, v305);
														v308 = v307;
														v309 = and_r(v195, v308);
														v310 = any(&v309);
														if v310 {
															'b119: {
																if ((a6 != 0u64)) {
																	'b128: {
																		if v310 {
																			if ((0u32 < a4)) {
																				(v328, v329) = (v309, 0u32);
																				'l135: loop {
																					v330 = add_r(splat(a7 as u32), v306);
																					v331 = i2d63f2e4f1666ea2(cx, fp.wrapping_add(45056), v328, a0, a1, v305, v329);
																					i4b3e2dc016be659d(cx, fp.wrapping_add(45056), v328, a6, v330, v329, v331);
																					v333 = bic_r(v328, v193);
																					v334 = any(&v333);
																					if v334 {
																						v353 = v329.wrapping_add(1u32);
																						if v334 {
																							if ((v353 < a4)) {
																								(v328, v329) = (v333, v353);
																								continue 'l135;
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
																	v336 = bic_r(v309, v193);
																	v337 = add_r(splat(a7 as u32), v306);
																	v339 = (((base_on(&v336, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v340 = mul_r(splat(4u32 as u32), v337);
																	{ let i = words1(v340); stj_u32(v336, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v339 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i573aee0fb2be9325(cx, fp.wrapping_add(46592), v336, a6, v337, splat((-1i64 as i32) as u32));
																	v324 = v336;
																	break 'b119;
																} else {
																	v324 = v309;
																	break 'b119;
																}
															}
															v326 = bsl_r(v324, add_r(v306, splat(1u32 as u32)), v306);
															v320 = v326;
															break 'b113;
														} else {
															v320 = v306;
															break 'b113;
														}
													}
													if v196 {
														v361 = v305.wrapping_add(1u32);
														if v196 {
															if ((v361 < v303)) {
																(v305, v306) = (v361, v320);
																continue 'l96;
															} else {
																v226 = v320;
																break 'b77;
															}
														} else {
															v226 = v320;
															break 'b77;
														}
													} else {
														v226 = v320;
														break 'b77;
													}
												}
											} else {
												v226 = splat(0u32 as u32);
												break 'b77;
											}
										} else {
											v226 = splat(0u32 as u32);
											break 'b77;
										}
									}
								}
								'b95: {
									if ((a6 != 0u64)) {
										'b104: {
											if v196 {
												if ((0u32 < a4)) {
													v374 = 0u32;
													'l110: loop {
														v375 = add_r(splat(a7 as u32), v226);
														v376 = ie250cbed1a946b99(cx, fp.wrapping_add(45056), v195, a2, a3, v374);
														i4b3e2dc016be659d(cx, fp.wrapping_add(45056), v195, a6, v375, v374, v376);
														if v196 {
															v395 = v374.wrapping_add(1u32);
															if v196 {
																if ((v395 < a4)) {
																	v374 = v395;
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
										v379 = add_r(splat(a7 as u32), v226);
										v381 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v382 = mul_r(splat(4u32 as u32), v379);
										stg_u32_o((0u64.wrapping_add((v381 as u64)).wrapping_add((a6 as u64))) as *mut u8, v382, 1, v195, splat((1i64 as i32) as u32));
										i573aee0fb2be9325(cx, fp.wrapping_add(46592), v195, a6, v379, splat((1i64 as i32) as u32));
										break 'b95;
									} else {
										break 'b95;
									}
								}
								v372 = bsl_r(v195, add_r(v226, splat(1u32 as u32)), v194);
								v44 = v372;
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

/// `po_arity`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b6cc4f91278870e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	v0 = k;
	v5 = (((a1 as u64)) as *const u64).read_unaligned();
	v6 = a1.wrapping_add(72u64);
	v7 = i8326862d1cfe1c35(cx, fp.wrapping_add(11776), v0, a0, v5, v6, a2);
	v8 = i6e37136c614c6192(cx, fp.wrapping_add(11776), v0, splat64(a0 as u64), v5, v6, v7);
	return v8;
}

/// `k0_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b884f6c80c1f0ad(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64, a5: u64) -> u32 {
	let mut v14: R<1>;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v76: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v87: u64;
	let mut v90: u64;
	let mut v92: u32;
	let mut v95: u64;
	let mut v97: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v105: u64;
	let mut v107: u32;
	let mut v110: u64;
	let mut v112: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v157: u32;
	v14 = k;
	v44 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = i3da52405010071fc(cx, fp.wrapping_add(14336), v14, a0, v44);
	v46 = (((a2 as u64)) as *const u64).read_unaligned();
	v48 = i3da52405010071fc(cx, fp.wrapping_add(20992), v14, a0, ((v46 as u32)));
	v50 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v51 = i3da52405010071fc(cx, fp.wrapping_add(14336), v14, a0, v50);
	v53 = (((v48.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v54 = (v53 as u32);
	v57 = 428u32.wrapping_add(4u32.wrapping_mul(v54.wrapping_add(1u32)));
	v61 = v45.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v54)) as u64)));
	v62 = (((v61 as u64)) as *const u32).read_unaligned();
	v64 = v57.wrapping_add(36u32.wrapping_mul(v62));
	v65 = 2u32.wrapping_mul(a3);
	v71 = (((v45.wrapping_add(((v64.wrapping_add(4u32.wrapping_mul(v65.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
	(((a5 as u64)) as *mut u32).write_unaligned(v71);
	v73 = (((a5 as u64)) as *const u32).read_unaligned();
	v74 = (fp as u64).wrapping_add(7936);
	ieee4c7f39641f3e9(cx, fp.wrapping_add(14336), v14, a0, v48, v51, v73);
	v76 = (fp as u64).wrapping_add(26624);
	core::ptr::copy((v76 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	core::ptr::copy((v74 as u64) as *const u8, (a4 as u64) as *mut u8, 176);
	v79 = a4.wrapping_add(176u64);
	v80 = (((a5 as u64)) as *const u32).read_unaligned();
	v87 = (((v48.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v80).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
	(((v79 as u64)) as *mut i64).write_unaligned(((v87 as i64)));
	v90 = a4.wrapping_add(184u64);
	v92 = (((v45.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	(((v90 as u64)) as *mut i64).write_unaligned(((v92 as i64)));
	v95 = a4.wrapping_add(192u64);
	v97 = (((v45.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	(((v95 as u64)) as *mut i64).write_unaligned(((v97 as i64)));
	v100 = a4.wrapping_add(200u64);
	v102 = (((v45.wrapping_add(396u64) as u64)) as *const u32).read_unaligned();
	(((v100 as u64)) as *mut i64).write_unaligned(((v102 as i64)));
	v105 = a4.wrapping_add(208u64);
	v107 = (((v45.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
	(((v105 as u64)) as *mut i64).write_unaligned(((v107 as i64)));
	v110 = a4.wrapping_add(216u64);
	v112 = (((v45.wrapping_add(416u64) as u64)) as *const u32).read_unaligned();
	(((v110 as u64)) as *mut i64).write_unaligned(((v112 as i64)));
	v115 = a4.wrapping_add(224u64);
	v117 = (((v45.wrapping_add(400u64) as u64)) as *const u32).read_unaligned();
	(((v115 as u64)) as *mut i64).write_unaligned(((v117 as i64)));
	v120 = a4.wrapping_add(232u64);
	v122 = (((v45.wrapping_add(404u64) as u64)) as *const u32).read_unaligned();
	(((v120 as u64)) as *mut i64).write_unaligned(((v122 as i64)));
	v125 = a4.wrapping_add(240u64);
	v127 = (((v45.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
	(((v125 as u64)) as *mut i64).write_unaligned(((v127 as i64)));
	v130 = a4.wrapping_add(248u64);
	v132 = (((v45.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
	(((v130 as u64)) as *mut i64).write_unaligned(((v132 as i64)));
	v135 = a4.wrapping_add(256u64);
	v137 = (((v45.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
	(((v135 as u64)) as *mut i64).write_unaligned(((v137 as i64)));
	(((a4.wrapping_add(264u64) as u64)) as *mut u64).write_unaligned(v45);
	(((a4.wrapping_add(272u64) as u64)) as *mut u32).write_unaligned(v54);
	(((a4.wrapping_add(276u64) as u64)) as *mut u32).write_unaligned(a3);
	v146 = a4.wrapping_add(280u64);
	v147 = (((a5 as u64)) as *const u32).read_unaligned();
	(((v146 as u64)) as *mut u32).write_unaligned(v147);
	v149 = (((v61 as u64)) as *const u32).read_unaligned();
	v151 = v57.wrapping_add(36u32.wrapping_mul(v149));
	v157 = (((v45.wrapping_add(((v151.wrapping_add(4u32.wrapping_mul(v65.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
	return v157;
}

/// `wv_counts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bf4f376eeb90ce5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	'b5: {
		v1 = k;
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1) & 7] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v1) & 7] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = i7a647e2626fdcd9d(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3, a4);
				v32 = ceq_r(v31, splat(4294967295u32 as u32));
				v33 = v32;
				v34 = bic_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					v42 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v34);
					v49 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v42, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v34);
					v50 = i0f9c3232aff60ed5(cx, fp.wrapping_add(2048), v34, a0, v49, splat(a4 as u32));
					v54 = lda_u32_o(add64(a0, cat_w(add_r(v50, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v34);
					v58 = bsl_r(v34, ceq_r(cne_r(and_r(v54, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), v32);
					v61 = v58;
					break 'b6;
				} else {
					v61 = v32;
					break 'b6;
				}
			}
			v62 = v61;
			v63 = and_r(v1, v62);
			v64 = bic_r(v1, v63);
			v65 = any(&v64);
			if v65 {
				v73 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v31), splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v64);
				v74 = bsl_r(v64, v73, splat(4294967295u32 as u32));
				v39 = v74;
				break 'b5;
			} else {
				v39 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v37 = ibffdf9f93b64413a(cx, fp.wrapping_add(0), v1, v15, v19, v24, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `merge_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c5f994a2fa4e895(cx: Cx) {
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
	i94285abcaa9c687b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `runs_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c7f584ce0973c87(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v28: R<2>;
	let mut v34: R<1>;
	v0 = k;
	v10 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
	v13 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	v14 = add_r(splat(376u32 as u32), a2);
	v17 = ldg_u8_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v20 = cne_r(v17, splat(0u32 as u32));
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v20);
	v28 = lda_u64_o(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v21);
	v34 = lda_u32_o(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v22);
	return bsl_w(v22, sx64(v34), v28);
}

/// `merge_places_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ca74df3b410e3c8(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i5d09069a42ce1d1c(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

