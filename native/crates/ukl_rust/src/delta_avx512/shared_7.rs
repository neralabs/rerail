//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_places_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1da1a5c15c1d3ddc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v143 = i5515a8f85b4f3e2b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1dca8021a578f93a(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: i64, a4: i64, a5: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v17: i64;
	let mut v19: u32;
	let mut v31: R<1>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v67: R<1>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: R<1>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v10 = R([vdupq_n_u32(0); 1]);
		v17 = 0i64;
		v19 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v19 == 4294967295u32)) {
			v31 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v23 = fla((cx.fp as u64).wrapping_add(7936), 352);
			v24 = fla((cx.fp as u64).wrapping_add(19200), 352);
			i07799b95c2de6478(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v19, 0u32, a1, 1u32, a2);
			v26 = fla((cx.fp as u64).wrapping_add(60928), 352);
			cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(60928), &v0, 352);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(19200), &v0, 352);
			v29 = i9057ea68c30f51f7(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v23);
			(v33, v34, v35, v36, v37, v38, v39, v40) = (v0, v29, splat64(v17 as u64), splat64(v17 as u64), splat64(v17 as u64), splat64(v17 as u64), splat(v9 as u32), v10);
			'l4: loop {
				'b9: {
					v41 = any(&v33);
					if v41 {
						v49 = cne_r(v34, splat(4294967295u32 as u32));
						v50 = and_r(v33, v49);
						v51 = any(&v50);
						if v51 {
							'b12: {
								v54 = i6304c2a154c82e7d(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, splat64(a0 as u64), splat(v19 as u32), v34);
								v55 = fla((cx.fp as u64).wrapping_add(37632), 80);
								i041c58e0c8e8c4e3(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, splat64(a0 as u64), v54);
								v57 = fla((cx.fp as u64).wrapping_add(49664), 80);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v50, 80);
								v59 = ibc8fc7de127e8620(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, v55, v34, splat(2u32 as u32));
								v60 = bsl_w(v50, v59, v35);
								v61 = eq64(v60, splat64(a3 as u64));
								v62 = v61;
								v63 = and_r(v50, v62);
								v64 = any(&v63);
								if v64 {
									v67 = i6304c2a154c82e7d(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v63, splat64(a0 as u64), splat(v19 as u32), v34);
									i041c58e0c8e8c4e3(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v63, splat64(a0 as u64), v67);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v63, 80);
									v70 = ibc8fc7de127e8620(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v63, v55, v34, splat(3u32 as u32));
									v71 = bsl_w(v63, v70, v36);
									v73 = bsl_r(v63, eq64(v71, splat64(a4 as u64)), v61);
									(v76, v77) = (v73, v71);
									break 'b12;
								} else {
									(v76, v77) = (v61, v36);
									break 'b12;
								}
							}
							'b15: {
								v78 = v76;
								v79 = and_r(v50, v78);
								v80 = any(&v79);
								if v80 {
									v82 = i6304c2a154c82e7d(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v79, splat64(a0 as u64), splat(v19 as u32), v34);
									i041c58e0c8e8c4e3(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v79, splat64(a0 as u64), v82);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v79, 80);
									v85 = ibc8fc7de127e8620(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v79, v55, v34, splat(4u32 as u32));
									v86 = bsl_w(v79, v85, v37);
									v89 = bsl_r(v79, eq64(v86, splat64(((a5 as i64)) as u64)), v76);
									(v92, v93) = (v89, v86);
									break 'b15;
								} else {
									(v92, v93) = (v76, v37);
									break 'b15;
								}
							}
							'b18: {
								v94 = v92;
								v95 = and_r(v50, v94);
								v96 = any(&v95);
								if v96 {
									v98 = i6304c2a154c82e7d(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v95, splat64(a0 as u64), splat(v19 as u32), v34);
									i041c58e0c8e8c4e3(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v95, splat64(a0 as u64), v98);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v95, 80);
									v101 = ibc8fc7de127e8620(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v95, v55, v34, splat(5u32 as u32));
									v102 = bsl_w(v95, v101, v38);
									v104 = bsl_r(v95, (lo::<1, 2>(v102)), v39);
									v105 = orr_r(v40, v95);
									(v108, v109, v110) = (v105, v102, v104);
									break 'b18;
								} else {
									(v108, v109, v110) = (v40, v38, v39);
									break 'b18;
								}
							}
							v111 = bic_r(v50, v108);
							v112 = any(&v111);
							if v112 {
								v114 = i9057ea68c30f51f7(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v111, v23);
								(v33, v34, v35, v36, v37, v38, v39, v40) = (v111, v114, v60, v77, v93, v109, v110, v108);
								continue 'l4;
							} else {
								(v43, v44) = (v108, v110);
								break 'b9;
							}
						} else {
							(v43, v44) = (v40, v39);
							break 'b9;
						}
					} else {
						(v43, v44) = (v40, v39);
						break 'b9;
					}
				}
				v45 = bic_r(v0, v43);
				v46 = bsl_r(v45, splat(4294967295u32 as u32), v44);
				v31 = v46;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `sk_label_slot`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e1d40ff1f57badc(cx: Cx, k: R<1>, a0: u64, a1: i64) -> u32 {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v24: bool;
	let mut v33: i64;
	let mut v34: bool;
	let mut v37: bool;
	let mut v26: u32;
	let mut v31: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v44: u64;
	let mut v45: i64;
	let mut v46: bool;
	let mut v49: i64;
	let mut v50: bool;
	let mut v53: bool;
	'b3: {
		v1 = k;
		v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v13 = ((v11 as u32)).wrapping_sub(1u32);
		v15 = ib1a3991c0190b643(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, 0u64, 0u32, ((a1 as u64)));
		v17 = (((v15 as u32)) & v13);
		v18 = a0.wrapping_add(18768u64);
		v22 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
		v23 = (((v22 as u64)) as *const i64).read_unaligned();
		v24 = (v23 != (-1i64 as i64));
		if v24 {
			v33 = (((v22 as u64)) as *const i64).read_unaligned();
			v34 = (v33 != a1);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v24;
			break 'b3;
		}
	}
	'b7: {
		if v37 {
			v26 = v17;
			'l6: loop {
				v28 = (v26.wrapping_add(1u32) & v13);
				v29 = any(&v1);
				if v29 {
					'b12: {
						v44 = v18.wrapping_add((((v28 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
						v45 = (((v44 as u64)) as *const i64).read_unaligned();
						v46 = (v45 != (-1i64 as i64));
						if v46 {
							v49 = (((v44 as u64)) as *const i64).read_unaligned();
							v50 = (v49 != a1);
							v53 = v50;
							break 'b12;
						} else {
							v53 = v46;
							break 'b12;
						}
					}
					if v53 {
						v26 = v28;
						continue 'l6;
					} else {
						v31 = v28;
						break 'b7;
					}
				} else {
					v31 = v28;
					break 'b7;
				}
			}
		} else {
			v31 = v17;
			break 'b7;
		}
	}
	return v31;
}

/// `rl_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e4659c20df26df6(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v0 = k;
	v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = cne_r(v17, splat(1u32 as u32));
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v23 = ceq_r(a2, splat(0u32 as u32));
	v24 = bic_r(v21, v23);
	v26 = ceq_r(a2, splat(1u32 as u32));
	v27 = bic_r(v24, v26);
	return bsl_r(v21, bsl_r(v24, bsl_r(v27, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
}

/// `order_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e83bbe8278debf2(cx: Cx) {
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
	iebb01dc0a1a70718(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `key_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e92d830a1115c11(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v23: u64;
	let mut v15: u8;
	let mut v16: u64;
	let mut v20: u64;
	let mut v21: bool;
	let mut v27: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a1)) {
			(v10, v11) = (0u32, 0u64);
			'l3: loop {
				v15 = (((a0.wrapping_add(((48u32.wrapping_add(v10) as u64))) as u64)) as *const u8).read_unaligned();
				v16 = (v15 as u64);
				v20 = (v11 | v16.wrapping_shl(((4u32.wrapping_mul(v10) as u64)) as u32));
				v21 = any(&v1);
				if v21 {
					v27 = v10.wrapping_add(1u32);
					if v21 {
						if ((v27 < a1)) {
							(v10, v11) = (v27, v20);
							continue 'l3;
						} else {
							v23 = v20;
							break 'b4;
						}
					} else {
						v23 = v20;
						break 'b4;
					}
				} else {
					v23 = v20;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return v23;
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1eb72e5b1e2f6318(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v16: R<2>;
	let mut v35: u64;
	let mut v40: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v43: u32;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	v1 = k;
	(v11, v12, v13) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v30 = clt_r(splat(v12 as u32), a4);
				v31 = and_r(v11, v30);
				v32 = any(&v31);
				if v32 {
					v35 = (v12 as u64);
					v40 = bsl_w(v31, orr_r(v13, splat64(v35.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32) as u64)), v13);
					if v32 {
						v43 = v12.wrapping_add(1u32);
						(v11, v12, v13) = (v31, v43, v40);
						continue 'l1;
					} else {
						v16 = v40;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		'b11: {
			v17 = fla((cx.fp as u64).wrapping_add(6912), 352);
			v18 = (l64(a0)[first(&v1) & 15] as u64);
			v20 = eq64(a0, splat64(v18 as u64));
			v21 = bic_r(v1, v20);
			v22 = (l64(a2)[first(&v1) & 15] as u64);
			v24 = eq64(a2, splat64(v22 as u64));
			v25 = bic_r(v1, v24);
			v26 = orr_r(v21, v25);
			v27 = any(&v26);
			if v27 {
				i3857e4477d7c553e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, a0, a1, a2, a3, v16, a4);
				v47 = fla((cx.fp as u64).wrapping_add(59392), 352);
				cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(59392), &v1, 352);
				break 'b11;
			} else {
				i0f8b17b77b49deea(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, v18, a1, v22, a3, v16, a4);
				v51 = fla((cx.fp as u64).wrapping_add(59392), 352);
				cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(59392), &v1, 352);
				break 'b11;
			}
		}
		v54 = fla((cx.fp as u64).wrapping_add(18432), 352);
		cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(6912), &v1, 352);
		return ;
	}
}

/// `clif_f17_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ec06c078bd0d199(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v29: u64;
	let mut v34: u32;
	v2 = k;
	v11 = (a3 as u64);
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = (v11.wrapping_mul(((v16 as u64))).wrapping_shr(35u64 as u32) as u32);
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = ((v25.wrapping_add(v20.wrapping_mul(64u32)) as u64)).wrapping_shl(32u64 as u32);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return ((v29 | ((a3.wrapping_sub(v20.wrapping_mul(v34)) as u64))));
}

/// `merge_places_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ef576995665434c(cx: Cx) {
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
	i1da1a5c15c1d3ddc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `intern_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f0e49e5f6683398(cx: Cx) {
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
	ib113fbd2ccd3f7f6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f17_size`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f13cfe945cc1469(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	v1 = k;
	v8 = icb311cbd66d6183c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
	v10 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = iaa6a6c915a1573dd(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v10, (lo::<1, 2>(v8)), 0u32, 1u32, a3);
	v14 = clt_r(v12, splat(1u32 as u32));
	v15 = bic_r(v1, v14);
	return bsl_r(v15, v12, splat(1u32 as u32));
}

/// `wv_row_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f1c4a5e7c89330e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v19: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v39: R<1>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v45: u32;
	let mut v48: u32;
	'b4: {
		v1 = k;
		v19 = (2654435769u32 ^ a9);
		v22 = a1.wrapping_add(((a8.wrapping_add(8u32) as u64)));
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v23)) {
			(v26, v27) = (0u32, splat(v19 as u32));
			'l3: loop {
				v28 = icd48e0979e434012(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v26);
				v29 = v28;
				v32 = mul_r(eor_r(v27, (lo::<1, 2>(v29))), splat(2246822519u32 as u32));
				v36 = mul_r(eor_r(v32, (lo::<1, 2>(shr64(v29, (32u64 as u32) % 64)))), splat(3266489917u32 as u32));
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
			v39 = splat(v19 as u32);
			break 'b4;
		}
	}
	return eor_r(v39, R(core::array::from_fn(|r| vshlq_u32(v39.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
}

/// `consolidate_places_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f3c6565f1b2b187(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v64: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v55: u32;
	let mut v56: u32;
	let mut v58: u64;
	let mut v60: u32;
	let mut v61: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v72: u32;
	let mut v73: u64;
	let mut v75: u64;
	let mut v78: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: u32;
	'b3: {
		v2 = k;
		v13 = (cx.fp as u64).wrapping_add(7424);
		v14 = (cx.fp as u64).wrapping_add(14080);
		if948a0a311911c3c(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, a1, a2, true);
		v16 = (cx.fp as u64).wrapping_add(80896);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 208);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 208);
		v20 = (((v14.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v22 = (((v14.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v23 = (cx.fp as u64).wrapping_add(20736);
		v24 = a1.wrapping_add(4u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v26 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(22784);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v26, v22);
		v29 = (cx.fp as u64).wrapping_add(64512);
		core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		core::ptr::copy((v27 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		v32 = (((v24 as u64)) as *const u32).read_unaligned();
		v33 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, v32);
		v34 = (cx.fp as u64).wrapping_add(61440);
		core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v38 != 0u32)) {
			v64 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v43 = (((v34 as u64)) as *const u64).read_unaligned();
				v45 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = (cx.fp as u64).wrapping_add(25088);
				i7fb044739737f25a(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v13);
				v48 = (cx.fp as u64).wrapping_add(76800);
				core::ptr::copy((v48 as u64) as *const u8, (v46 as u64) as *mut u8, 216);
				v50 = (((v46 as u64)) as *const u32).read_unaligned();
				v51 = (cx.fp as u64).wrapping_add(32000);
				i7fb044739737f25a(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v13);
				core::ptr::copy((v48 as u64) as *const u8, (v51 as u64) as *mut u8, 216);
				v55 = (((v51.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v56 = v50.wrapping_add(v55);
				core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v58 = (((v34 as u64)) as *const u64).read_unaligned();
				v60 = (((v58.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v61 = v56.wrapping_mul(v60);
				if ((v45 > v61)) {
					v68 = v45;
					break 'b6;
				} else {
					v68 = v61;
					break 'b6;
				}
			}
			'b9: {
				v69 = (cx.fp as u64).wrapping_add(38912);
				i7fb044739737f25a(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v13);
				core::ptr::copy((v48 as u64) as *const u8, (v69 as u64) as *mut u8, 216);
				v72 = (((v69 as u64)) as *const u32).read_unaligned();
				v73 = (cx.fp as u64).wrapping_add(45824);
				i340b8e2a052f9db4(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v13, v33);
				v75 = (cx.fp as u64).wrapping_add(98304);
				core::ptr::copy((v75 as u64) as *const u8, (v73 as u64) as *mut u8, 472);
				v78 = (((v73.wrapping_add(228u64) as u64)) as *const u32).read_unaligned();
				v80 = v72.wrapping_mul(v78.wrapping_add(1u32));
				if ((v68 > v80)) {
					v85 = v68;
					break 'b9;
				} else {
					v85 = v80;
					break 'b9;
				}
			}
			v86 = id71bf637ff8772eb(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v20);
			core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
			v88 = (((v34 as u64)) as *const u64).read_unaligned();
			v90 = (((v88.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v91 = v86.wrapping_mul(v90);
			if ((v85 > v91)) {
				v64 = v85;
				break 'b3;
			} else {
				v64 = v91;
				break 'b3;
			}
		}
	}
	return v64;
}

/// `pcol_whole`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f436dcfda2427e3(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	'b5: {
		v3 = k;
		v7 = (l64(a0)[first(&v3) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v3, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32_o(add64(a0, splat64(0u64 as u64)), v3);
			v16 = ib2d4066e0695e85b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, add64(a0, splat64(8u64 as u64)), a1);
			v18 = ceq_r(v14, splat(0u32 as u32));
			v19 = bic_r(v3, v18);
			v20 = any(&v19);
			if v20 {
				v26 = v16;
				v28 = shlv64(v26, and_r(lo::<1, 2>(cat_w(v14, R([vdupq_n_u32(0); 1]))), splat(63)));
				v30 = ib2d4066e0695e85b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v19, add64(a0, splat64(72u64 as u64)), a1);
				v34 = bsl_w(v19, orr_r(v28, v30), v16);
				v24 = v34;
				break 'b5;
			} else {
				v24 = v16;
				break 'b5;
			}
		} else {
			v22 = i86b469f70964bfc9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v7, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `sk_register`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f70f5be9a0f5927(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u8;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v36: u32;
	let mut v33: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = 0u8;
	(v12, v13, v14, v15) = (v1, 32u32, splat(v10 as u32), v5);
	'l1: loop {
		'b6: {
			v16 = a0.wrapping_add(51536u64);
			v19 = sub_r(add_r(mul_r(a1, splat(32u32 as u32)), splat(v13 as u32)), splat(1u32 as u32));
			v23 = ld_u32(base_on(&v12, 0u64.wrapping_add((v16 as u64))), ix_on(v12, v19), 4);
			v25 = cgt_r(v23, splat(0u32 as u32));
			v26 = and_r(v12, v25);
			v28 = bsl_r(v26, splat(((v13 as u8)) as u32), v14);
			v29 = orr_r(v15, v26);
			v30 = bic_r(v12, v29);
			v31 = any(&v30);
			if v31 {
				v36 = v13.wrapping_sub(1u32);
				if v31 {
					if ((v36 > 0u32)) {
						(v12, v13, v14, v15) = (v30, v36, v28, v29);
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
		v33 = bic_r(v1, v29);
		return bsl_r(v33, splat(0u8 as u32), v28);
	}
}

/// `wave_gate_gate_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f76059b055f3b14(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v18: R<1>;
	let mut v48: u32;
	let mut v50: R<1>;
	let mut v60: bool;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v79: u32;
	let mut v83: u32;
	let mut v87: u64;
	let mut v90: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v108: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v113: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: u32;
	let mut v136: u32;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v148: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v158: bool;
	let mut v164: u32;
	let mut v165: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v192: u32;
	let mut v201: R<1>;
	let mut v202: u32;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v211: u32;
	let mut v213: u32;
	let mut v219: u32;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u32;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v262: u32;
	let mut v264: u32;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v291: R<1>;
	let mut v295: R<1>;
	let mut v293: R<1>;
	let mut v270: R<1>;
	let mut v272: u32;
	let mut v274: R<1>;
	let mut v276: u32;
	let mut v279: u64;
	let mut v280: u32;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v304: u32;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v296: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v330: u64;
	let mut v331: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v349: u64;
	let mut v346: R<1>;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v347: bool;
	let mut v360: R<1>;
	let mut v362: u32;
	v18 = k;
	v48 = 0u32;
	v50 = R([vdupq_n_u32(0); 1]);
	v60 = false;
	v69 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3 as u64)) as *const u32).read_unaligned();
	v73 = (cx.fp as u64).wrapping_add(7936);
	v74 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v18, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v76 = (cx.fp as u64).wrapping_add(40960);
	core::ptr::copy((v76 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	core::ptr::copy((v74 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	v79 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v18, a5, a3, a27);
	if ((v79 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v83 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v18, a5, a3, v79);
			v87 = a1.wrapping_add((((v79.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
			v90 = a2.wrapping_add(((v79.wrapping_mul(v71) as u64)));
			v96 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v97 = a4.wrapping_add(v96);
			v98 = a5.wrapping_add(v96);
			v100 = (((v98.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v101 = (v100 != 0u32);
			if v101 {
				v108 = v101;
				break 'b5;
			} else {
				v105 = (((v98.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v106 = (v105 != 0u32);
				v108 = v106;
				break 'b5;
			}
		}
		if v108 {
			return ;
		} else {
			v113 = add_r(splat(a27.wrapping_sub(v83).wrapping_mul(16u32) as u32), a28);
			v118 = (((v97.wrapping_add((((0u32.wrapping_add(v72) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v113, splat(v118 as u32));
			v121 = and_r(v18, v120);
			v122 = bic_r(v18, v121);
			v123 = any(&v122);
			if v123 {
				v126 = cne_r(v113, splat(0u32 as u32));
				v127 = and_r(v122, v126);
				v128 = orr_r(v121, v127);
				v129 = bic_r(v122, v128);
				v130 = any(&v129);
				if v130 {
					'b19: {
						'b14: {
							v134 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v136 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							if ((v136 == 4u32)) {
								break 'b14;
							} else {
								if ((v136 == 3u32)) {
									break 'b14;
								} else {
									(v156, v157) = (v129, v128);
									break 'b19;
								}
							}
						}
						v141 = (((v87.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v129, v73, v141);
						v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v148 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v129, v98, 10u32, ((384u32.wrapping_add(4u32.wrapping_mul(v144)) as u64)));
						if ((!v148)) {
							v160 = orr_r(v128, v129);
							(v156, v157) = (v50, v160);
							break 'b19;
						} else {
							if v130 {
								v164 = (((v87.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v165 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v129, v73, v164);
								(((v165.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
								if ((v136 == 3u32)) {
									return ;
								} else {
									(v156, v157) = (v129, v128);
									break 'b19;
								}
							} else {
								(v156, v157) = (v129, v128);
								break 'b19;
							}
						}
					}
					v158 = any(&v156);
					if v158 {
						v174 = (((v87.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v175 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v156, v73, v174);
						v177 = (((v87.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v178 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v156, v73, v177);
						v179 = v178.wrapping_add(352u64);
						v180 = (((v179 as u64)) as *const u32).read_unaligned();
						if ((v180 == 0u32)) {
							return ;
						} else {
							v185 = v178.wrapping_add(356u64);
							v186 = (((v185 as u64)) as *const u32).read_unaligned();
							if ((v186 != 0u32)) {
								return ;
							} else {
								if v158 {
									v192 = (((v178.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									if ((v192 != 0u32)) {
										(((v185 as u64)) as *mut u32).write_unaligned(1u32);
										return ;
									} else {
										if v158 {
											'b39: {
												if v158 {
													(v201, v202, v203, v204, v205, v206, v207, v208, v209) = (v156, 0u32, splat(if v60 { u32::MAX } else { 0 }), splat(if v60 { u32::MAX } else { 0 }), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
													'l38: loop {
														'b46: {
															v211 = v134.wrapping_mul(8u32).wrapping_add(v202);
															v213 = (((base_on(&v201, (v175.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
															v219 = (((base_on(&v201, (v175.wrapping_add(((v213.wrapping_add(128u32.wrapping_mul(v211)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v221 = bsl_r(v201, splat(if ((v219 != 0u32)) { u32::MAX } else { 0 }), v203);
															v223 = ceq_r(v221, R([vdupq_n_u32(0); 1]));
															v224 = and_r(v201, v223);
															v225 = bic_r(v201, v224);
															v226 = bic_r(v225, v157);
															v227 = any(&v226);
															if v227 {
																'b51: {
																	v240 = (((v87.wrapping_add((((2u32.wrapping_add(v202) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	v241 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v226, v73, v240);
																	v243 = (((v241.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																	v245 = bsl_r(v226, splat(if ((v243 == 810440018u32)) { u32::MAX } else { 0 }), v204);
																	v246 = v245;
																	v247 = and_r(v226, v246);
																	v248 = bic_r(v226, v246);
																	v249 = any(&v247);
																	if v249 {
																		'b56: {
																			v262 = (((v241.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
																			v264 = (((v241.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																			if ((v262 < v264)) {
																				v291 = bsl_r(v247, splat(v262 as u32), v205);
																				v295 = v291;
																				break 'b56;
																			} else {
																				v293 = bsl_r(v247, splat(v264 as u32), v205);
																				v295 = v293;
																				break 'b56;
																			}
																		}
																		v296 = bsl_r(v247, v295, v206);
																		(v268, v269) = (v296, v295);
																		break 'b51;
																	} else {
																		(v268, v269) = (v206, v205);
																		break 'b51;
																	}
																}
																v270 = bsl_r(v248, splat(0u32 as u32), v268);
																v272 = (((base_on(&v247, (v241.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
																v274 = bsl_r(v248, splat(0u32 as u32), bsl_r(v247, splat(v272 as u32), v207));
																v276 = 384u32.wrapping_add(8u32.wrapping_mul(v202));
																v279 = v178.wrapping_add(((v276.wrapping_add(4u32) as u64)));
																v280 = (((v279 as u64)) as *const u32).read_unaligned();
																v282 = cgt_r(v274, splat(0u32 as u32));
																v283 = and_r(v226, v282);
																v284 = bsl_r(v283, splat(if true { u32::MAX } else { 0 }), v208);
																v286 = cgt_r(v270, splat(v280 as u32));
																v287 = and_r(v226, v286);
																v288 = bsl_r(v287, splat(if true { u32::MAX } else { 0 }), v209);
																if ((v136 == 2u32)) {
																	(((v178.wrapping_add(((v276 as u64))) as u64)) as *mut u32).write_unaligned(v280);
																	(((v279 as u64)) as *mut u32).write_unaligned((words1(v270)[last(&v226)] as u32));
																	(v252, v253, v254, v255, v256, v257) = (v245, v269, v270, v274, v284, v288);
																	break 'b46;
																} else {
																	(v252, v253, v254, v255, v256, v257) = (v245, v269, v270, v274, v284, v288);
																	break 'b46;
																}
															} else {
																(v252, v253, v254, v255, v256, v257) = (v204, v205, v206, v207, v208, v209);
																break 'b46;
															}
														}
														v258 = bic_r(v201, v157);
														v259 = any(&v258);
														if v259 {
															v304 = v202.wrapping_add(1u32);
															if v259 {
																if ((v304 < 8u32)) {
																	(v201, v202, v203, v204, v205, v206, v207, v208, v209) = (v258, v304, v221, v252, v253, v254, v255, v256, v257);
																	continue 'l38;
																} else {
																	(v229, v230) = (v256, v257);
																	break 'b39;
																}
															} else {
																(v229, v230) = (v256, v257);
																break 'b39;
															}
														} else {
															(v229, v230) = (v256, v257);
															break 'b39;
														}
													}
												} else {
													(v229, v230) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
													break 'b39;
												}
											}
											v231 = bic_r(v156, v157);
											v232 = any(&v231);
											if v232 {
												if ((v136 == 2u32)) {
													return ;
												} else {
													if v232 {
														'b65: {
															v317 = v229;
															v318 = and_r(v231, v317);
															v319 = any(&v318);
															if v319 {
																(((v185 as u64)) as *mut u32).write_unaligned(2u32);
																v323 = orr_r(v157, v318);
																v326 = v323;
																break 'b65;
															} else {
																v326 = v157;
																break 'b65;
															}
														}
														v327 = bic_r(v231, v326);
														v328 = any(&v327);
														if v328 {
															'b74: {
																v330 = v178.wrapping_add(364u64);
																v331 = (((v330 as u64)) as *const u32).read_unaligned();
																if ((v331 == 1u32)) {
																	v335 = v178.wrapping_add(372u64);
																	v336 = (((v335 as u64)) as *const u32).read_unaligned();
																	(((v335 as u64)) as *mut u32).write_unaligned(0u32);
																	if ((v336 != 0u32)) {
																		v349 = v178.wrapping_add(368u64);
																		(((v349 as u64)) as *mut u32).write_unaligned(4294967295u32.wrapping_sub(v336));
																		v346 = v327;
																		break 'b74;
																	} else {
																		(((v330 as u64)) as *mut u32).write_unaligned(2u32);
																		v346 = v327;
																		break 'b74;
																	}
																} else {
																	'b75: {
																		(((v330 as u64)) as *mut u32).write_unaligned(0u32);
																		v342 = ceq_r(v230, R([vdupq_n_u32(0); 1]));
																		v343 = and_r(v327, v342);
																		v344 = any(&v343);
																		if v344 {
																			(((v185 as u64)) as *mut u32).write_unaligned(1u32);
																			v356 = orr_r(v326, v343);
																			v359 = v356;
																			break 'b75;
																		} else {
																			v359 = v326;
																			break 'b75;
																		}
																	}
																	v360 = bic_r(v327, v359);
																	v346 = v360;
																	break 'b74;
																}
															}
															v347 = any(&v346);
															if v347 {
																v362 = (((v179 as u64)) as *const u32).read_unaligned();
																(((v179 as u64)) as *mut u32).write_unaligned(v362.wrapping_add(1u32));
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
								} else {
									return ;
								}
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
	}
}

/// `wv_crows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f78e07c8ea099b8(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v15: u32;
	let mut v16: i64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v31: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v1 = k;
		v9 = 4u32.wrapping_mul(a1);
		v15 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v16 = (v15 as i64);
		v22 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v25 = v16.wrapping_add(((((v22 as i32)) as i64)));
		if ((v16 == v25)) {
			v31 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v16 > (0i64 as i64))) {
					v35 = 1u32;
					break 'b6;
				} else {
					v35 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				if ((v25 > (0i64 as i64))) {
					v40 = 1u32;
					break 'b9;
				} else {
					v40 = 0u32;
					break 'b9;
				}
			}
			v41 = v35.wrapping_add(v40);
			v31 = v41;
			break 'b3;
		}
	}
	return v31;
}

/// `house_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f7da8e7811b1614(cx: Cx) {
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
	i6be5ce7809bacbeb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_value`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fad9d9002fb1a82(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v38: u32;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	'b5: {
		v1 = k;
		v15 = and_r(a5, splat(255u32 as u32));
		v17 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v19 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v21 = ceq_r(v17, splat(255u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v26 = ceq_r(v17, splat(6u32 as u32));
				v29 = orr_r(v26, ceq_r(v15, splat(255u32 as u32)));
				v30 = bic_r(v23, v29);
				v31 = any(&v30);
				if v31 {
					v36 = add_r(splat(4u32 as u32), v15);
					v38 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v42 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v38 as u32), a4), v36)));
					v45 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v30, v42), 1);
					v46 = bsl_r(v30, v45, splat(0u32 as u32));
					v49 = v46;
					break 'b6;
				} else {
					v49 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v50 = ied88d2c5c9263f3d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v23, a0, a1, a2, v17, v49, v19);
			v51 = bsl_w(v23, v50, a2);
			v34 = v51;
			break 'b5;
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `wv_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i201ece3701f18055(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<2> {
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
	v14 = i0eccaca03e7f324a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v11, v12, v13, a1);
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
						v31 = ceq_r(v17, splat(a2 as u32));
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = ib8f9764232536d7e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, v17);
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
						v47 = iaa1fa8ab77d0f367(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, a1, v17);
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

/// `delta_begin_runs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i206318fa4cb4aa65(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v23: R<1>;
	let mut v38: u32;
	let mut v40: u32;
	let mut v50: u64;
	let mut v52: u32;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: bool;
	let mut v79: u64;
	let mut v85: u8;
	let mut v90: u64;
	let mut v95: u32;
	let mut v91: bool;
	let mut v96: u64;
	let mut v102: u64;
	let mut v104: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v112: u64;
	let mut v115: u64;
	let mut v113: u64;
	let mut v118: u64;
	let mut v122: u64;
	let mut v128: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: bool;
	let mut v146: bool;
	let mut v149: bool;
	let mut v153: u64;
	let mut v157: u64;
	let mut v167: u64;
	let mut v170: u64;
	let mut v172: u32;
	let mut v141: u64;
	let mut v180: u32;
	let mut v182: u32;
	let mut v209: u32;
	let mut v205: u64;
	v23 = k;
	v38 = idb1f5832072e2013(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, a0, a1);
	v40 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(810440018u32);
	(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v38);
	(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((a0.wrapping_add(340u64) as u64)) as *mut u32).write_unaligned(0u32);
	v50 = 1095u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	(v52, v53) = (0u32, v50);
	'l1: loop {
		'b4: {
			v57 = a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(v52)) as u64)));
			v58 = (v52 < v40);
			if v58 {
				v79 = v53;
				break 'b4;
			} else {
				v79 = 0u64;
				break 'b4;
			}
		}
		'b9: {
			(((v57 as u64)) as *mut u64).write_unaligned(v79);
			if v58 {
				'b10: {
					v85 = (((a0.wrapping_add(((376u32.wrapping_add(v52) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v85 as u32)) == 1u32)) {
						v95 = 8u32;
						break 'b10;
					} else {
						v95 = 4u32;
						break 'b10;
					}
				}
				v96 = (v95 as u64);
				v102 = v53.wrapping_add(v96.wrapping_mul(((v38 as u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v90 = v102;
				break 'b9;
			} else {
				v90 = v53;
				break 'b9;
			}
		}
		'b15: {
			v91 = any(&v23);
			if v91 {
				v104 = v52.wrapping_add(1u32);
				if v91 {
					if ((v104 < 16u32)) {
						(v52, v53) = (v104, v90);
						continue 'l1;
					} else {
						break 'b15;
					}
				} else {
					break 'b15;
				}
			} else {
				break 'b15;
			}
		}
		'b21: {
			(((a0.wrapping_add(600u64) as u64)) as *mut u64).write_unaligned(v90);
			v62 = (v38 as u64);
			v63 = 4u64.wrapping_mul(v62);
			v67 = v90.wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			(((a0.wrapping_add(608u64) as u64)) as *mut u64).write_unaligned(v67);
			v73 = v67.wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			v74 = 2u64.wrapping_mul(v62);
			if ((16u64 < v74)) {
				v112 = 16u64;
				'l20: loop {
					v113 = v112.wrapping_mul(2u64);
					if v91 {
						if ((v113 < v74)) {
							v112 = v113;
							continue 'l20;
						} else {
							v115 = v113;
							break 'b21;
						}
					} else {
						v115 = v113;
						break 'b21;
					}
				}
			} else {
				v115 = 16u64;
				break 'b21;
			}
		}
		(((a0.wrapping_add(616u64) as u64)) as *mut u64).write_unaligned(v73);
		v118 = 4u64.wrapping_mul(v115);
		v122 = v73.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(((a0.wrapping_add(624u64) as u64)) as *mut u64).write_unaligned(v122);
		v128 = v122.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(v137, v138) = (0u32, v128);
		'l24: loop {
			'b29: {
				v139 = (v137 < v40);
				if v139 {
					v146 = i34d2ebdd258d1aab(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, a0, v137);
					v149 = v146;
					break 'b29;
				} else {
					v149 = v139;
					break 'b29;
				}
			}
			'b32: {
				v153 = a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v137)) as u64)));
				if v149 {
					v157 = v138;
					break 'b32;
				} else {
					v157 = 0u64;
					break 'b32;
				}
			}
			'b35: {
				(((v153 as u64)) as *mut u64).write_unaligned(v157);
				if v149 {
					v167 = v138.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
					v170 = v167;
					break 'b35;
				} else {
					v170 = v138;
					break 'b35;
				}
			}
			'b40: {
				if v91 {
					v172 = v137.wrapping_add(1u32);
					if v91 {
						if ((v172 < 16u32)) {
							(v137, v138) = (v172, v170);
							continue 'l24;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				} else {
					break 'b40;
				}
			}
			v141 = a0.wrapping_add(632u64);
			(((v141 as u64)) as *mut u32).write_unaligned(((v115.wrapping_sub(1u64) as u32)));
			v180 = 0u32;
			'l43: loop {
				'b48: {
					v182 = 776u32.wrapping_add(16u32.wrapping_mul(v180));
					(((a0.wrapping_add(((v182 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v182.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v182.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v182.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					if v91 {
						v209 = v180.wrapping_add(1u32);
						if v91 {
							if ((v209 < 16u32)) {
								v180 = v209;
								continue 'l43;
							} else {
								break 'b48;
							}
						} else {
							break 'b48;
						}
					} else {
						break 'b48;
					}
				}
				(((a0.wrapping_add(636u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(640u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(644u64) as u64)) as *mut u32).write_unaligned(0u32);
				v205 = a0.wrapping_add(320u64);
				(((v205 as u64)) as *mut u64).write_unaligned(v170.wrapping_sub(320u64));
				return ;
			}
		}
	}
}

/// `merge_place_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2063de19f74d6c25(cx: Cx) {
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
	i5f6fb2eb4dc20f0c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_semi_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i209fe1891cddb92a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u32;
	let mut v98: u64;
	let mut v100: u32;
	let mut v101: u64;
	let mut v103: u32;
	let mut v105: u32;
	let mut v106: u64;
	let mut v108: u64;
	let mut v113: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: R<1>;
	let mut v156: u32;
	let mut v160: R<1>;
	let mut v162: R<2>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v95 = (cx.fp as u64).wrapping_add(19712);
			v96 = v71.wrapping_add(24u64);
			v97 = (((v96 as u64)) as *const u32).read_unaligned();
			v98 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, v57, v97);
			v100 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v101 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, v57, v100);
			v103 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v105 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v106 = (cx.fp as u64).wrapping_add(21248);
			i94b3c83de56f43d4(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, v71, v98, v101, 8u32, v103, v105);
			v108 = (cx.fp as u64).wrapping_add(27648);
			core::ptr::copy((v108 as u64) as *const u8, (v106 as u64) as *mut u8, 48);
			core::ptr::copy((v106 as u64) as *const u8, (v95 as u64) as *mut u8, 48);
			v113 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(16u32) as u32), a28);
			v118 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v113, splat(v118 as u32));
			v121 = and_r(v10, v120);
			v122 = bic_r(v10, v121);
			v123 = any(&v122);
			if v123 {
				v126 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v127 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v122, v57, v126);
				v129 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v130 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v122, v57, v129);
				v131 = v71.wrapping_add(20u64);
				v132 = (((v131 as u64)) as *const u32).read_unaligned();
				v133 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v122, v57, v132);
				v134 = (((v74 as u64)) as *const u32).read_unaligned();
				v135 = i35740d7ccc1039f1(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v122, v127, v133, v130, v113, v134, 3u32);
				v137 = ceq_r(v135, splat(4294967295u32 as u32));
				v138 = and_r(v122, v137);
				v139 = orr_r(v121, v138);
				v140 = bic_r(v122, v139);
				v141 = any(&v140);
				if v141 {
					v145 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v146 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v140, v57, v145);
					v148 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v149 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v140, v57, v148);
					v150 = (((v131 as u64)) as *const u32).read_unaligned();
					v151 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v140, v57, v150);
					v152 = (((v96 as u64)) as *const u32).read_unaligned();
					v153 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v140, v57, v152);
					v154 = ife74078c4121ca1d(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v140, v57, v127, v146, v149, v151, v153, v95, v130, v113, v135, 3u32, 0u64, 0u32);
					v156 = (((v130.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v160 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v156 as u32), v113), splat(3u32 as u32))));
					v162 = add64(splat64(v130 as u64), cat_w(v160, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((v130 as u64))) as *mut u8, v160, 1, v140, orr_r(splat(805306368u32 as u32), v154));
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

/// `house_hash`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20a79f9269219b4f(cx: Cx) {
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
	i1bb73d5501c05fdd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `rr_view`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20aa398df72222ea(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v24: R<1>;
	let mut v49: u32;
	let mut v54: bool;
	let mut v77: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v64: u64;
	let mut v66: u32;
	let mut v68: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v105: u32;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u64;
	let mut v86: u8;
	let mut v87: u32;
	let mut v89: u8;
	let mut v90: u32;
	let mut v92: u8;
	let mut v93: u32;
	let mut v95: u32;
	let mut v97: u32;
	let mut v99: u8;
	let mut v102: u32;
	let mut v158: u32;
	let mut v159: u32;
	let mut v143: u32;
	let mut v163: u8;
	let mut v164: u32;
	let mut v168: u32;
	let mut v145: u64;
	let mut v194: u32;
	let mut v149: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v183: u64;
	let mut v184: u32;
	let mut v186: u64;
	let mut v189: u64;
	let mut v191: u32;
	let mut v202: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v156: u32;
	let mut v136: u32;
	let mut v206: u64;
	let mut v211: u32;
	let mut v137: u64;
	let mut v221: u32;
	let mut v231: u32;
	let mut v234: u32;
	let mut v214: u64;
	let mut v216: u32;
	let mut v219: u32;
	v24 = k;
	v49 = 0u32;
	'l1: loop {
		'b6: {
			(((a2.wrapping_add((((v49 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v54 = any(&v24);
			if v54 {
				v77 = v49.wrapping_add(1u32);
				if v54 {
					if ((v77 < 34u32)) {
						v49 = v77;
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
		'b29: {
			'b13: {
				v56 = a2.wrapping_add(4u64);
				v58 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				(((v56 as u64)) as *mut u32).write_unaligned(v58);
				(((a2.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(255u32);
				(((a2.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(14641u32);
				v64 = a2.wrapping_add(92u64);
				v66 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				(((v64 as u64)) as *mut u32).write_unaligned(v66);
				v68 = a2.wrapping_add(100u64);
				v70 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				(((v68 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(1u32));
				v74 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v74 == 1414548820u32)) {
					v105 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v105 == 927092801u32)) {
						'b17: {
							v109 = a0.wrapping_add(60u64);
							v110 = (((v109 as u64)) as *const u32).read_unaligned();
							v111 = (v110 == 1u32);
							(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(17u32);
							v114 = a2.wrapping_add(20u64);
							v116 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							(((v114 as u64)) as *mut u32).write_unaligned(v116);
							v118 = a2.wrapping_add(24u64);
							v120 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							(((v118 as u64)) as *mut u32).write_unaligned(v120);
							v122 = a2.wrapping_add(28u64);
							v124 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
							(((v122 as u64)) as *mut u32).write_unaligned(v124);
							v126 = a2.wrapping_add(32u64);
							v127 = (((v109 as u64)) as *const u32).read_unaligned();
							(((v126 as u64)) as *mut u32).write_unaligned(v127);
							v129 = a2.wrapping_add(36u64);
							v131 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							(((v129 as u64)) as *mut u32).write_unaligned(v131);
							v133 = a2.wrapping_add(40u64);
							if v111 {
								v143 = 12u32;
								break 'b17;
							} else {
								v143 = 15u32;
								break 'b17;
							}
						}
						'b25: {
							(((v133 as u64)) as *mut u32).write_unaligned(v143);
							v145 = a2.wrapping_add(44u64);
							if v111 {
								v149 = 2863311531u32;
								break 'b25;
							} else {
								v149 = 2290649225u32;
								break 'b25;
							}
						}
						(((v145 as u64)) as *mut u32).write_unaligned(v149);
						v151 = a2.wrapping_add(96u64);
						v153 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v151 as u64)) as *mut u32).write_unaligned(v153);
						v156 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v136 = v156;
						break 'b29;
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			}
			v86 = (((a0.wrapping_add(36u64) as u64)) as *const u8).read_unaligned();
			v87 = (v86 as u32);
			v89 = (((a0.wrapping_add(37u64) as u64)) as *const u8).read_unaligned();
			v90 = (v89 as u32);
			v92 = (((a0.wrapping_add(38u64) as u64)) as *const u8).read_unaligned();
			v93 = (v92 as u32);
			v95 = (v87 | v90.wrapping_shl(4u32 as u32));
			v97 = (v95 | v93.wrapping_shl(8u32 as u32));
			v99 = (((a0.wrapping_add(10u64) as u64)) as *const u8).read_unaligned();
			v102 = (v97 | (((v99 as u32)).wrapping_shl(12u32 as u32)));
			(v158, v159) = (0u32, v102);
			'l16: loop {
				'b24: {
					v163 = (((a0.wrapping_add(((32u32.wrapping_add(v158) as u64))) as u64)) as *const u8).read_unaligned();
					v164 = (v163 as u32);
					v168 = (v159 | v164.wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(v158)) as u32));
					if v54 {
						v194 = v158.wrapping_add(1u32);
						if v54 {
							if ((v194 < 4u32)) {
								(v158, v159) = (v194, v168);
								continue 'l16;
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
				(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(16u32);
				(((a2.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v168);
				v174 = a2.wrapping_add(20u64);
				v176 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				(((v174 as u64)) as *mut u32).write_unaligned(v176);
				(((a2.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
				v180 = a2.wrapping_add(28u64);
				v181 = 1u32.wrapping_add(v87);
				(((v180 as u64)) as *mut u32).write_unaligned(v181);
				v183 = a2.wrapping_add(32u64);
				v184 = v181.wrapping_add(v90);
				(((v183 as u64)) as *mut u32).write_unaligned(v184);
				v186 = a2.wrapping_add(36u64);
				(((v186 as u64)) as *mut u32).write_unaligned(v184.wrapping_add(v93));
				v189 = a2.wrapping_add(40u64);
				v191 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v189 as u64)) as *mut u32).write_unaligned(v191);
				v202 = 0u32;
				'l28: loop {
					'b36: {
						v206 = a2.wrapping_add((((11u32.wrapping_add(v202) as u64)).wrapping_mul(4u64)));
						v211 = (((a0.wrapping_add(((48u32.wrapping_add(4u32.wrapping_mul(v202)) as u64))) as u64)) as *const u32).read_unaligned();
						(((v206 as u64)) as *mut u32).write_unaligned(v211);
						if v54 {
							v221 = v202.wrapping_add(1u32);
							if v54 {
								if ((v221 < 8u32)) {
									v202 = v221;
									continue 'l28;
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						} else {
							break 'b36;
						}
					}
					v214 = a2.wrapping_add(96u64);
					v216 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
					(((v214 as u64)) as *mut u32).write_unaligned(v216);
					v219 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
					v136 = v219;
					break 'b29;
				}
			}
		}
		'b37: {
			v137 = a2.wrapping_add(120u64);
			if ((a1 > ((v136 as u64)))) {
				v231 = v136.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
				v234 = v231;
				break 'b37;
			} else {
				v234 = 0u32;
				break 'b37;
			}
		}
		(((v137 as u64)) as *mut u32).write_unaligned(v234);
		return ;
	}
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2202bf09c9b36511(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v33: bool;
	let mut v31: bool;
	let mut v38: bool;
	let mut v36: bool;
	let mut v41: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u32;
	'b4: {
		v0 = k;
		v11 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v23 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v15)))) as u64))) as u64)) as *const u32).read_unaligned();
					v24 = (v23 == 2u32);
					if v24 {
						v33 = v24;
						break 'b7;
					} else {
						v31 = (v23 == 4u32);
						v33 = v31;
						break 'b7;
					}
				}
				'b10: {
					if v33 {
						v38 = v33;
						break 'b10;
					} else {
						v36 = (v23 == 5u32);
						v38 = v36;
						break 'b10;
					}
				}
				'b13: {
					if v38 {
						v41 = (v16 | 1u32.wrapping_shl(v15 as u32));
						v44 = v41;
						break 'b13;
					} else {
						v44 = v16;
						break 'b13;
					}
				}
				v45 = any(&v0);
				if v45 {
					v47 = v15.wrapping_add(1u32);
					if v45 {
						v50 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v47 < v50)) {
							(v15, v16) = (v47, v44);
							continue 'l3;
						} else {
							v26 = v44;
							break 'b4;
						}
					} else {
						v26 = v44;
						break 'b4;
					}
				} else {
					v26 = v44;
					break 'b4;
				}
			}
		} else {
			v26 = 0u32;
			break 'b4;
		}
	}
	return v26;
}

/// `merge_digests`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i229a7b4ca69e4bfb(cx: Cx) {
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
	i382f692ab5da53e5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23f880c6baf76a47(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: u32) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: i64;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 1]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), v13);
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<1, 2>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, a1, 1, v0, v29);
	v31 = add_r(a1, splat(4u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v31, 1, v0, a3);
	return ;
}

/// `layer_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2409ab61d1ea4511(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v6: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v17: u32;
	let mut v34: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v32: u32;
	'b6: {
		'b3: {
			v6 = k;
			v10 = (((a0.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v12 = a0.wrapping_add(((v10 as u64)));
			v14 = (((a0.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			if ((v14 == 0u32)) {
				break 'b3;
			} else {
				v20 = a0.wrapping_add(392u64);
				v21 = (((v20 as u64)) as *const u64).read_unaligned();
				if ((v21 == 0u64)) {
					break 'b3;
				} else {
					v26 = (((v12.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v27 = (((v20 as u64)) as *const u64).read_unaligned();
					v31 = (((a0.wrapping_add(((v27 as u64))).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v32 = v26.wrapping_add(v31);
					v34 = v32;
					break 'b6;
				}
			}
		}
		v17 = ia474086ddcad27ba(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v6, v12);
		v34 = v17;
		break 'b6;
	}
	return v34;
}

/// `merge_encsum_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24bffa56aa30071a(cx: Cx) {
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
	i13c91ebe46bf8918(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24cb1aff875fc575(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v68: bool;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v120: R<1>;
	'b5: {
		v8 = k;
		v23 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
		v24 = ib8726cfead3fcb10(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v23);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<1, 2>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = i658c0d836a1addb8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 1u32);
				if ((v34 == 1u32)) {
					'b9: {
						v41 = i41270c76119fd6b6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 2u32, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
						v43 = i67c9bf19913f241f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v31, a0, v41, and_r(v25, splat(1023u32 as u32)), 8u32);
						v44 = (!0u64);
						v48 = shrv64(splat64(v44 as u64), and_r(lo::<1, 2>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
						v50 = and_r(v48, splat64(((!255u64)) as u64));
						v51 = and_r(v43, v50);
						v52 = mvn_r(v51);
						v60 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v52, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v52)), splat64(9259542123273814144u64 as u64)), v50), splat64(0u64 as u64));
						v61 = and_r(v31, v60);
						v62 = any(&v61);
						if v62 {
							v70 = and_r(v51, splat64(71777214294589695u64 as u64));
							v74 = bsl_w(v61, add64(v70, and_r(shr64(v51, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v51);
							v75 = and_r(v74, splat64(281470681808895u64 as u64));
							v79 = bsl_w(v61, add64(v75, and_r(shr64(v74, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v51);
							v80 = and_r(v79, splat64(4294967295u64 as u64));
							v86 = bsl_r(v61, (lo::<1, 2>(add64(v24, bsl_w(v61, add64(v80, shr64(v79, (32u64 as u32) % 64)), v51)))), v30);
							v87 = orr_r(v29, v61);
							(v90, v91) = (v87, v86);
							break 'b9;
						} else {
							(v90, v91) = (v29, v30);
							break 'b9;
						}
					}
					v92 = bic_r(v31, v90);
					(v65, v66, v67) = (v92, v90, v91);
					break 'b8;
				} else {
					(v65, v66, v67) = (v31, v29, v30);
					break 'b8;
				}
			}
			v68 = any(&v65);
			if v68 {
				v94 = add_r(v25, splat(1u32 as u32));
				(v97, v98, v99) = (v65, v94, v24);
				'l12: loop {
					'b17: {
						v100 = any(&v97);
						if v100 {
							v108 = cle_r(v98, a3);
							v109 = and_r(v97, v108);
							v110 = any(&v109);
							if v110 {
								v113 = ia2beed2eaf4251ac(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v109, a0, a1, a2, 1u32, v98);
								v115 = bsl_w(v109, add64(v99, v113), v99);
								v116 = bic_r(v109, v66);
								v117 = any(&v116);
								if v117 {
									v120 = add_r(v98, splat(1u32 as u32));
									(v97, v98, v99) = (v116, v120, v115);
									continue 'l12;
								} else {
									v102 = v115;
									break 'b17;
								}
							} else {
								v102 = v99;
								break 'b17;
							}
						} else {
							v102 = v99;
							break 'b17;
						}
					}
					v103 = bic_r(v65, v66);
					v105 = bsl_r(v103, (lo::<1, 2>(v102)), v67);
					v38 = v105;
					break 'b5;
				}
			} else {
				v38 = v67;
				break 'b5;
			}
		} else {
			v38 = v30;
			break 'b5;
		}
	}
	return v38;
}

/// `wv_end_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24dc3901417aef03(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a3), splat(0u32 as u32))));
		v19 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v16), 1);
		v20 = i6feec58eb5643995(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v19);
		v22 = ceq_r(v20, splat(0u32 as u32));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i9f855417d1e73d12(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v23, a0, v19, a4);
			v27 = add_r(v26, splat(4u32 as u32));
			v30 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v23, v27), 1);
			v31 = i8d21605318a47632(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v23, a1, v30);
			v32 = bsl_r(v23, v31, splat(4294967295u32 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `k0_index_for`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2518f02a26a37d22(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v2: R<1>;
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

