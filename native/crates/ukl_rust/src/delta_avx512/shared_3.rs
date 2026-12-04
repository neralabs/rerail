//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `src_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02252d2e575558b9(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u64) {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v65: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v13 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v15 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v16 = fla(cx.fp as u64 + 7680, 80);
	v17 = fla(cx.fp as u64 + 10240, 80);
	i74a805bde1a97b90(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v13);
	v19 = fla(cx.fp as u64 + 27648, 80);
	cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
	cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 10240), iota(0), 80), &v2, 80);
	(v23, v24, v25, v26) = (v2, a1, splat(0u32 as u32), v9);
	'l1: loop {
		'b6: {
			v27 = fla(cx.fp as u64 + 7728, 80);
			v28 = ld_u32(((cx.fp as u64 + 7728)) as *const u8, iota(0), 80);
			v29 = fla(cx.fp as u64 + 7724, 80);
			v30 = ld_u32(((cx.fp as u64 + 7724)) as *const u8, iota(0), 80);
			v31 = sub_r(v28, v30);
			v32 = ic1966bf68aac5a23(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, v16);
			v33 = add_r(v31, v32);
			v34 = clt_r(v24, v33);
			v35 = add_r(v25, splat(1u32 as u32));
			v38 = orr_r(v34, ceq_r(v35, splat(v15 as u32)));
			v39 = and_r(v23, v38);
			v40 = any(&v39);
			if v40 {
				'b7: {
					(((a3 as u64)) as *mut u8).write_unaligned(((words1(cge_r(v24, v31))[last(&v39)] != 0) as u8));
					v44 = ((((a3 as u64)) as *const u8).read_unaligned() != 0);
					if v44 {
						v51 = fla(cx.fp as u64 + 7696, 80);
						v52 = ld_u64(((cx.fp as u64 + 7696)) as *const u8, iota(0), 80);
						v53 = ld_u64(((cx.fp as u64 + 7696)) as *const u8, iota(0), 80);
						v55 = lda_u32(add64(v53, splat64(8u64 as u64)), v39);
						v58 = i04dabbe0ba656bcd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v39, v52, 0u32, sub_r(add_r(v55, v24), v31), splat(1u32 as u32), 0u64);
						v60 = lo::<1, 2>(v58);
						v65 = v60;
						break 'b7;
					} else {
						v62 = ld_u32(((cx.fp as u64 + 7724)) as *const u8, iota(0), 80);
						v63 = add_r(v62, v24);
						v65 = v63;
						break 'b7;
					}
				}
				(((a2 as u64)) as *mut u32).write_unaligned((words1(v65)[last(&v39)] as u32));
				v67 = fla(cx.fp as u64 + 16384, 80);
				cpy(at((cx.fp as u64 + 16384), iota(0), 80), at((cx.fp as u64 + 7680), iota(0), 80), &v39, 80);
				v69 = orr_r(v26, v39);
				v47 = v69;
				break 'b6;
			} else {
				v47 = v26;
				break 'b6;
			}
		}
		'b10: {
			v48 = bic_r(v23, v47);
			v49 = any(&v48);
			if v49 {
				v72 = bsl_r(v48, sub_r(v24, v33), v24);
				v73 = fla(cx.fp as u64 + 7732, 80);
				v74 = ld_u32(((cx.fp as u64 + 7732)) as *const u8, iota(0), 80);
				v75 = fla(cx.fp as u64 + 13568, 80);
				ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v48, a0, v74);
				cpy(at((cx.fp as u64 + 13568), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v48, 80);
				cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 13568), iota(0), 80), &v48, 80);
				v81 = v72;
				break 'b10;
			} else {
				v81 = v24;
				break 'b10;
			}
		}
		if v49 {
			v83 = bsl_r(v48, v35, v25);
			if v49 {
				(v23, v24, v25, v26) = (v48, v81, v83, v47);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `sk_add_shared`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i023156818c29dc49(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<2> {
	let mut v11: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v41: R<1>;
	let mut v43: u64;
	let mut v46: R<1>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v60: u64;
	let mut v76: u64;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v89: R<1>;
	let mut v118: R<2>;
	let mut v91: u64;
	let mut v92: i64;
	let mut v93: R<2>;
	let mut v95: u64;
	let mut v96: i64;
	let mut v97: R<2>;
	let mut v98: i64;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v113: R<1>;
	let mut v116: R<2>;
	v11 = k;
	v27 = a1;
	v28 = i5a040fc981a5d854(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, 0u64, 0u32, v27);
	v30 = v28;
	v32 = lo::<1, 2>(shr64(v30, (56u64 as u32) % 64));
	v34 = orr_r(shl64(v30, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v36, v37, v38) = (v11, v34, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v39 = any(&v36);
			if v39 {
				v65 = eq64(and_r(v37, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v66 = and_r(v36, v65);
				v67 = any(&v66);
				if v67 {
					v71 = bsl_w(v66, shl64(v37, (1u64 as u32) % 64), v37);
					v73 = bsl_r(v66, add_r(v38, splat(1u32 as u32)), v38);
					(v36, v37, v38) = (v66, v71, v73);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v41 = add_r(v38, splat(1u32 as u32));
			i2138b54a148b50bb(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v11, a0, v32, v41);
			v43 = a0.wrapping_add(336u64);
			v46 = lo::<1, 2>(and_r(shr64(v30, (8u64 as u32) % 64), splat64(255u64 as u64)));
			v49 = add64(splat64(v43 as u64), mul64(cat_w(v46, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v52 = eq64(and_r(v30, splat64(1u64 as u64)), splat64(0u64 as u64));
			v53 = bic_r(v11, v52);
			v55 = bsl_r(v53, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
			{ let a = at(0u64.wrapping_add((v43 as u64)), v46, 4); let xs = words1(v55); let ys = [0; 16]; let b = bits(&v11); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v60 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v60 == 3u64)) {
				v76 = a0.wrapping_add(51536u64);
				v77 = mul_r(v32, splat(32u32 as u32));
				v79 = clt_r(v41, splat(32u32 as u32));
				v80 = bic_r(v11, v79);
				v83 = sub_r(add_r(v77, bsl_r(v80, splat(32u32 as u32), v41)), splat(1u32 as u32));
				{ let a = at(0u64.wrapping_add((v76 as u64)), v83, 4); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v11); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v118 = splat64(0u64 as u64);
				break 'b9;
			} else {
				v91 = a0.wrapping_add(2384u64);
				v92 = (a0 as i64);
				v93 = v27;
				v95 = ((v92 as u64)).wrapping_add(24u64);
				v96 = (((v95 as u64)) as *const i64).read_unaligned();
				v97 = sub64(v93, splat64(v96 as u64));
				v98 = (((v95 as u64)) as *const i64).read_unaligned();
				v99 = ge64s(v93, splat64(v98 as u64));
				v101 = and_r(v99, ge64s(v97, splat64((0i64 as i64) as u64)));
				v104 = and_r(v101, lt64s(v97, splat64((4096i64 as i64) as u64)));
				v105 = bic_r(v11, v104);
				v107 = bsl_r(v105, splat(4294967295u32 as u32), (lo::<1, 2>(v97)));
				v113 = { let a = at(0u64.wrapping_add((v91 as u64)), v107, 4); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v11); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v116 = add64(mul64(splat64(2u64 as u64), cat_w(v113, R([vdupq_n_u32(0); 1]))), splat64(1u64 as u64));
				v118 = v116;
				break 'b9;
			}
		}
		return v118;
	}
}

/// `consolidate_encsum_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i024be56ebbee1e09(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i7c351a9c41589998(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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

/// `stats_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0297964fea36b903(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v4: R<1>;
	let mut v19: u64;
	let mut v21: u32;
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
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v19.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v22 = fla(cx.fp as u64 + 7168, 288);
	v23 = add64(v22, splat64(40u64 as u64));
	v24 = fla(cx.fp as u64 + 16640, 248);
	ib1aa2fb3e3fd58f0(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, a0, a1);
	v26 = fla(cx.fp as u64 + 51712, 248);
	cpy(at((cx.fp as u64 + 16640), iota(0), 248), at((cx.fp as u64 + 51712), iota(0), 248), &v4, 248);
	cpy(at((cx.fp as u64 + 7168).wrapping_add(40u64), iota(0), 288), at((cx.fp as u64 + 16640), iota(0), 248), &v4, 248);
	v30 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v4, splat(((v30 as u32)) as u32), |j| (((cx.fp as u64 + 7168)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v33 = fla(cx.fp as u64 + 7172, 288);
	v35 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v4, splat(((v35 as u32)) as u32), |j| (((cx.fp as u64 + 7172)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 7176, 288);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v4, splat(((v40 as u32)) as u32), |j| (((cx.fp as u64 + 7176)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v43 = fla(cx.fp as u64 + 7180, 288);
	{ let i = words1(iota(0)); stj_u32(v4, splat(v21 as u32), |j| (((cx.fp as u64 + 7180)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v45 = fla(cx.fp as u64 + 7184, 288);
	{ let i = words1(iota(0)); stj_u32(v4, splat(6u32 as u32), |j| (((cx.fp as u64 + 7184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v47 = fla(cx.fp as u64 + 7188, 288);
	{ let i = words1(iota(0)); stj_u32(v4, splat(2u32 as u32), |j| (((cx.fp as u64 + 7188)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v50 = 0u32;
	'l1: loop {
		'b4: {
			v51 = add64(v22, splat64(24u64 as u64));
			v53 = ((v50 as u64)).wrapping_mul(4u64);
			v54 = add64(v51, splat64(v53 as u64));
			if ((v50 == 0u32)) {
				v60 = ie726af1051036fdd(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, v23);
				v70 = v60;
				break 'b4;
			} else {
				v63 = ld_u32(((cx.fp as u64 + 7168).wrapping_add((v53 as u64))) as *const u8, iota(0), 288);
				v65 = add_r(add_r(v63, splat(40u32 as u32)), splat(0u32 as u32));
				v68 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v4, v65), 1);
				v70 = v68;
				break 'b4;
			}
		}
		'b9: {
			{ let i = words1(iota(0)); stj_u32(v4, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v70, splat(1024u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-10)))), |j| (((cx.fp as u64 + 7168).wrapping_add(24u64).wrapping_add((v53 as u64))).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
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
		v57 = fla(cx.fp as u64 + 25088, 288);
		cpy(at((cx.fp as u64 + 25088), iota(0), 288), at((cx.fp as u64 + 7168), iota(0), 288), &v4, 288);
		return ;
	}
}

/// `intern_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02a86a0ff27741f9(cx: Cx) {
	let mut v15: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v59: u32;
	let mut v65: u64;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v78: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v106: u32;
	let mut v107: R<1>;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u64;
	let mut v112: u64;
	let mut v115: u32;
	let mut v96: u32;
	let mut v101: u32;
	let mut v119: u32;
	let mut v123: u64;
	let mut v126: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u64;
	let mut v135: u32;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: u64;
	let mut v145: u32;
	let mut v146: bool;
	let mut v160: R<1>;
	let mut v157: u32;
	let mut v158: bool;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: bool;
	let mut v161: bool;
	let mut v169: R<1>;
	let mut v165: u32;
	let mut v167: R<1>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v187: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v191: u64;
	let mut v194: u64;
	let mut v196: u32;
	let mut v198: u64;
	let mut v200: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v213: u32;
	let mut v216: R<1>;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: R<2>;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v224: u64;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v239: u64;
	let mut v240: R<2>;
	let mut v241: R<1>;
	let mut v242: u32;
	let mut v246: u32;
	let mut v248: R<2>;
	let mut v249: u64;
	let mut v250: R<1>;
	let mut v251: u32;
	let mut v255: u32;
	let mut v257: R<2>;
	let mut v258: u64;
	let mut v259: R<1>;
	let mut v260: u32;
	let mut v264: u32;
	let mut v266: R<2>;
	let mut v267: u64;
	let mut v268: R<1>;
	let mut v269: u32;
	let mut v273: u32;
	let mut v276: u32;
	let mut v280: u64;
	let mut v284: u64;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v177: u32;
	let mut v171: i32;
	let mut v173: R<1>;
	let mut v289: bool;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v298: u32;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v1583: u64;
	let mut v307: u32;
	let mut v314: u32;
	let mut v356: bool;
	let mut v325: u32;
	let mut v326: u32;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v329: u64;
	let mut v331: u64;
	let mut v334: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v341: R<2>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<2>;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v365: i32;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: u64;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: bool;
	let mut v317: u32;
	let mut v318: u32;
	let mut v718: R<2>;
	let mut v722: R<2>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: bool;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v731: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v374: R<1>;
	let mut v732: R<2>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: bool;
	let mut v375: R<2>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: u32;
	let mut v382: bool;
	let mut v739: R<2>;
	let mut v740: R<1>;
	let mut v743: R<1>;
	let mut v384: R<2>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v755: R<2>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v760: R<1>;
	let mut v763: R<2>;
	let mut v764: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v388: R<1>;
	let mut v389: u32;
	let mut v402: R<1>;
	let mut v438: R<2>;
	let mut v771: bool;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v400: R<1>;
	let mut v403: R<1>;
	let mut v405: R<2>;
	let mut v408: R<2>;
	let mut v409: R<1>;
	let mut v410: u32;
	let mut v412: R<2>;
	let mut v441: R<1>;
	let mut v442: u32;
	let mut v455: R<1>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v782: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: bool;
	let mut v773: R<1>;
	let mut v417: u32;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v453: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: bool;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v790: u32;
	let mut v791: u32;
	let mut v795: u32;
	let mut v796: bool;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: bool;
	let mut v464: u32;
	let mut v474: R<2>;
	let mut v475: R<1>;
	let mut v590: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v803: u32;
	let mut v805: R<1>;
	let mut v808: R<1>;
	let mut v849: R<2>;
	let mut v850: R<1>;
	let mut v853: R<1>;
	let mut v598: u32;
	let mut v601: u32;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v854: R<1>;
	let mut v855: R<2>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: u32;
	let mut v860: bool;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v604: u32;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: bool;
	let mut v813: u32;
	let mut v818: u32;
	let mut v819: R<2>;
	let mut v820: u64;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: bool;
	let mut v827: R<1>;
	let mut v862: R<2>;
	let mut v498: R<1>;
	let mut v499: u32;
	let mut v512: R<1>;
	let mut v658: u32;
	let mut v655: u32;
	let mut v834: R<2>;
	let mut v838: R<2>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: u32;
	let mut v831: R<1>;
	let mut v866: R<1>;
	let mut v867: u32;
	let mut v880: R<1>;
	let mut v909: R<2>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v510: R<1>;
	let mut v513: R<2>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v521: R<2>;
	let mut v522: R<1>;
	let mut v563: u32;
	let mut v538: R<2>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v547: R<2>;
	let mut v551: u32;
	let mut v618: R<2>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v841: R<2>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v846: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v878: R<1>;
	let mut v881: R<1>;
	let mut v883: R<2>;
	let mut v886: R<2>;
	let mut v887: R<1>;
	let mut v888: u32;
	let mut v890: R<2>;
	let mut v912: R<1>;
	let mut v913: u32;
	let mut v926: R<1>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v907: R<2>;
	let mut v527: u32;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v554: u32;
	let mut v555: u32;
	let mut v623: bool;
	let mut v895: u32;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v924: R<1>;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v931: bool;
	let mut v1053: R<2>;
	let mut v558: u64;
	let mut v559: u32;
	let mut v561: u32;
	let mut v666: u32;
	let mut v668: R<2>;
	let mut v669: R<1>;
	let mut v670: u32;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: bool;
	let mut v935: u32;
	let mut v945: R<2>;
	let mut v946: R<1>;
	let mut v1057: R<1>;
	let mut v1058: u32;
	let mut v1071: R<1>;
	let mut v1144: R<2>;
	let mut v574: u32;
	let mut v674: R<1>;
	let mut v675: u32;
	let mut v676: u32;
	let mut v679: u32;
	let mut v637: R<2>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v625: R<1>;
	let mut v626: u32;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v1062: R<1>;
	let mut v1063: R<1>;
	let mut v1064: R<1>;
	let mut v1066: R<1>;
	let mut v1067: R<1>;
	let mut v1069: R<1>;
	let mut v1072: R<1>;
	let mut v1074: R<2>;
	let mut v1077: R<2>;
	let mut v1078: R<1>;
	let mut v1079: u32;
	let mut v1147: R<1>;
	let mut v1148: u32;
	let mut v1161: R<1>;
	let mut v1093: R<2>;
	let mut v1097: R<2>;
	let mut v1098: u64;
	let mut v1099: R<1>;
	let mut v1100: u32;
	let mut v1104: u32;
	let mut v1106: R<2>;
	let mut v1107: u64;
	let mut v1108: R<1>;
	let mut v1109: u32;
	let mut v1113: u32;
	let mut v1115: R<2>;
	let mut v1116: u64;
	let mut v1117: R<1>;
	let mut v1118: u32;
	let mut v1122: u32;
	let mut v1123: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1129: R<1>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1135: R<1>;
	let mut v1136: R<1>;
	let mut v1140: R<1>;
	let mut v1141: R<1>;
	let mut v1142: bool;
	let mut v651: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v1085: u32;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1152: R<1>;
	let mut v1153: R<1>;
	let mut v1154: R<1>;
	let mut v1156: R<1>;
	let mut v1157: R<1>;
	let mut v1159: R<1>;
	let mut v1164: R<1>;
	let mut v1165: R<1>;
	let mut v1166: bool;
	let mut v1288: R<1>;
	let mut v1289: u32;
	let mut v1290: u32;
	let mut v1293: i32;
	let mut v1294: R<2>;
	let mut v1295: u64;
	let mut v1298: i32;
	let mut v1302: u32;
	let mut v1303: R<1>;
	let mut v1304: R<1>;
	let mut v1305: R<2>;
	let mut v1306: R<2>;
	let mut v1307: R<1>;
	let mut v1318: R<1>;
	let mut v1319: R<1>;
	let mut v1320: R<1>;
	let mut v1311: R<1>;
	let mut v1312: R<1>;
	let mut v969: R<1>;
	let mut v970: u32;
	let mut v983: R<1>;
	let mut v1170: u32;
	let mut v1180: R<2>;
	let mut v1181: R<1>;
	let mut v1321: bool;
	let mut v1315: R<1>;
	let mut v1316: R<1>;
	let mut v685: u32;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v974: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v981: R<1>;
	let mut v984: R<2>;
	let mut v985: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v992: R<2>;
	let mut v993: R<1>;
	let mut v1034: u32;
	let mut v1009: R<2>;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1018: R<2>;
	let mut v1022: u32;
	let mut v1378: R<2>;
	let mut v1379: R<2>;
	let mut v1380: R<1>;
	let mut v1381: R<1>;
	let mut v1382: R<1>;
	let mut v1385: R<1>;
	let mut v1386: R<1>;
	let mut v1387: bool;
	let mut v1323: R<1>;
	let mut v1419: u32;
	let mut v1422: u32;
	let mut v688: bool;
	let mut v998: u32;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v1025: u32;
	let mut v1026: u32;
	let mut v1189: R<1>;
	let mut v1190: R<1>;
	let mut v1191: R<1>;
	let mut v1195: R<1>;
	let mut v1196: R<1>;
	let mut v1392: R<1>;
	let mut v1393: R<1>;
	let mut v1394: R<1>;
	let mut v1324: u64;
	let mut v1326: R<1>;
	let mut v1327: u32;
	let mut v1328: u32;
	let mut v1329: u32;
	let mut v1331: i32;
	let mut v1332: R<2>;
	let mut v1333: u64;
	let mut v1336: i32;
	let mut v1338: i32;
	let mut v1339: u32;
	let mut v1340: R<1>;
	let mut v1343: R<1>;
	let mut v1345: R<2>;
	let mut v1346: R<1>;
	let mut v1351: u64;
	let mut v1353: R<1>;
	let mut v1354: u32;
	let mut v1355: u32;
	let mut v1357: i32;
	let mut v1358: R<2>;
	let mut v1359: u64;
	let mut v1362: i32;
	let mut v1364: i32;
	let mut v1365: u32;
	let mut v1366: R<1>;
	let mut v1369: R<1>;
	let mut v1373: u32;
	let mut v1374: R<1>;
	let mut v1376: R<1>;
	let mut v1423: R<2>;
	let mut v1424: R<1>;
	let mut v1426: u32;
	let mut v1428: R<1>;
	let mut v1429: R<1>;
	let mut v1430: bool;
	let mut v692: R<1>;
	let mut v695: R<1>;
	let mut v1029: u64;
	let mut v1030: u32;
	let mut v1032: u32;
	let mut v1203: R<1>;
	let mut v1204: u32;
	let mut v1217: R<1>;
	let mut v1395: bool;
	let mut v1470: u32;
	let mut v1473: u32;
	let mut v697: i32;
	let mut v1045: u32;
	let mut v1205: R<1>;
	let mut v1206: R<1>;
	let mut v1208: R<1>;
	let mut v1209: R<1>;
	let mut v1210: R<1>;
	let mut v1212: R<1>;
	let mut v1213: R<1>;
	let mut v1215: R<1>;
	let mut v1218: R<2>;
	let mut v1219: R<1>;
	let mut v1221: R<1>;
	let mut v1222: R<1>;
	let mut v1226: R<2>;
	let mut v1227: R<1>;
	let mut v1268: u32;
	let mut v1243: R<2>;
	let mut v1247: R<1>;
	let mut v1248: R<1>;
	let mut v1252: R<2>;
	let mut v1256: u32;
	let mut v1398: R<1>;
	let mut v1399: R<1>;
	let mut v1400: bool;
	let mut v1477: u32;
	let mut v1479: R<1>;
	let mut v1480: R<1>;
	let mut v1481: bool;
	let mut v1440: R<2>;
	let mut v1443: R<1>;
	let mut v1444: R<1>;
	let mut v1232: u32;
	let mut v1200: R<2>;
	let mut v1259: u32;
	let mut v1260: u32;
	let mut v1403: u64;
	let mut v1405: R<1>;
	let mut v1407: R<2>;
	let mut v1408: R<1>;
	let mut v1521: R<1>;
	let mut v1522: u32;
	let mut v1445: bool;
	let mut v1263: u64;
	let mut v1264: u32;
	let mut v1266: u32;
	let mut v1416: R<1>;
	let mut v1527: R<1>;
	let mut v1528: R<1>;
	let mut v1529: R<1>;
	let mut v1530: R<1>;
	let mut v1533: R<1>;
	let mut v1534: R<1>;
	let mut v1535: bool;
	let mut v1491: R<2>;
	let mut v1494: R<1>;
	let mut v1495: R<1>;
	let mut v1452: R<1>;
	let mut v1453: R<1>;
	let mut v1454: bool;
	let mut v1279: u32;
	let mut v1537: R<2>;
	let mut v1539: R<1>;
	let mut v1542: R<1>;
	let mut v1543: R<1>;
	let mut v1544: R<1>;
	let mut v1545: bool;
	let mut v1548: R<1>;
	let mut v1496: bool;
	let mut v1460: R<1>;
	let mut v1461: R<1>;
	let mut v1447: R<1>;
	let mut v1448: u32;
	let mut v1551: R<2>;
	let mut v1552: R<1>;
	let mut v1553: R<1>;
	let mut v1554: R<1>;
	let mut v1555: R<1>;
	let mut v1556: u32;
	let mut v1557: R<1>;
	let mut v1561: R<1>;
	let mut v1562: R<1>;
	let mut v1567: R<1>;
	let mut v1503: R<1>;
	let mut v1504: R<1>;
	let mut v1505: bool;
	let mut v1467: R<1>;
	let mut v1568: R<1>;
	let mut v1569: R<1>;
	let mut v1571: R<1>;
	let mut v1575: R<1>;
	let mut v1577: R<1>;
	let mut v1579: R<2>;
	let mut v1580: R<1>;
	let mut v1511: R<1>;
	let mut v1512: R<1>;
	let mut v1498: R<1>;
	let mut v1499: u32;
	let mut v1518: R<1>;
	'b5: {
		v15 = R([vdupq_n_u32(u32::MAX); 1]);
		v16 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(3) as u64);
		v20 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v44 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v49 = (cx.tg as u64 + 0);
		v50 = (cx.tg as u64 + 272);
		v59 = 0u32;
		v65 = 0u64;
		v72 = (((v19.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v74 = (((v19.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v75 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((v43 != 0)) {
			v78 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v82 = (((v43.wrapping_add((((v44 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v78 >= v82)) {
				return;
			} else {
				v87 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v92 = (((v43.wrapping_add((((v44.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v87 >= v92)) {
					return;
				} else {
					v96 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v101 = (((v43.wrapping_add((((v44.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v96 >= v101)) {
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
	v106 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v107 = iota(cx.lid0);
	v108 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v109 = (cx.fp as u64 + 16896);
	v110 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v15, v16, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42);
	v112 = (cx.fp as u64 + 71168);
	{ let f = [(v112 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v110 as u64) as *mut u8, 176); }
	{ let f = [(v110 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v109 as u64) as *mut u8, 176); }
	v115 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v15, v21, v19, v106);
	if ((v115 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v119 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v15, v21, v19, v115);
			v123 = v17.wrapping_add((((v115.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v126 = v18.wrapping_add(((v115.wrapping_mul(v74) as u64)));
			v132 = ((v115.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v133 = v20.wrapping_add(v132);
			v134 = v21.wrapping_add(v132);
			v135 = v106.wrapping_sub(v119);
			v137 = ceq_r(v107, splat(0u32 as u32));
			v138 = any(&v137);
			if v138 {
				'b17: {
					v140 = v49.wrapping_add(0u64);
					v145 = (((v133.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v146 = (v135 >= v145);
					if v146 {
						v160 = splat(if v146 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v157 = (((v134.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v158 = (v157 != 0u32);
							if v158 {
								v169 = splat(if v158 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v165 = (((v134.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v167 = bsl_r(v137, splat(if ((v165 != 0u32)) { u32::MAX } else { 0 }), splat(if v158 { u32::MAX } else { 0 }));
								v169 = v167;
								break 'b24;
							}
						}
						v171 = (words1(and_r(v169, splat(1)))[first(&v137)] as i32);
						v173 = bsl_r(v137, splat(if ((v171 != 0)) { u32::MAX } else { 0 }), splat(if v146 { u32::MAX } else { 0 }));
						v160 = v173;
						break 'b17;
					}
				}
				'b26: {
					v161 = (words1(v160)[first(&v137)] != 0);
					if v161 {
						v177 = 1u32;
						break 'b26;
					} else {
						v177 = 0u32;
						break 'b26;
					}
				}
				(((v140 as u64)) as *mut u32).write_unaligned(v177);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v150 = v49.wrapping_add(0u64);
		v151 = (((v150 as u64)) as *const u32).read_unaligned();
		v152 = (v151 != 0u32);
		if v152 {
			return;
		} else {
			v181 = fla(cx.fp as u64 + 29184, 168);
			v182 = fla(cx.fp as u64 + 34560, 168);
			id28df7c057ab27bd(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v15, v109, v123, v126);
			v184 = fla(cx.fp as u64 + 67072, 168);
			cpy(at((cx.fp as u64 + 34560), iota(0), 168), at((cx.fp as u64 + 67072), iota(0), 168), &v15, 168);
			cpy(at((cx.fp as u64 + 29184), iota(0), 168), at((cx.fp as u64 + 34560), iota(0), 168), &v15, 168);
			v187 = (cx.fp as u64 + 39936);
			v189 = (((v123.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v190 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v15, v109, v189);
			v191 = (cx.fp as u64 + 54528);
			core::ptr::write_bytes((v191 as u64) as *mut u8, 0, 16);
			(((v191 as u64)) as *mut u64).write_unaligned(v190);
			v194 = (cx.fp as u64 + 54536);
			v196 = (((v190.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v194 as u64)) as *mut u32).write_unaligned(v196);
			v198 = (cx.fp as u64 + 55296);
			{ let f = [(v191 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v198 as u64) as *mut u8, 16); }
			v200 = (cx.fp as u64 + 40448);
			{ let f = [(v198 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v200 as u64) as *mut u8, 16); }
			{ let f = [(v200 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v187 as u64) as *mut u8, 16); }
			v204 = (((v123.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v205 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v15, v109, v204);
			v207 = (((v123.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v208 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v15, v109, v207);
			v209 = fla(cx.fp as u64 + 29208, 168);
			v210 = ld_u64(((cx.fp as u64 + 29208)) as *const u8, iota(0), 168);
			v211 = (((cx.fp as u64 + 29208).wrapping_add(first(&v15) as u64 * 168)) as *const u64).read_unaligned();
			v213 = (((v211.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			v216 = ld_u32(((cx.fp as u64 + 29184).wrapping_add(32u64).wrapping_add(4u64)) as *const u8, iota(0), 168);
			v217 = (((cx.fp as u64 + 29184).wrapping_add(32u64).wrapping_add(4u64).wrapping_add(first(&v15) as u64 * 168)) as *const u32).read_unaligned();
			v218 = (cx.fp as u64 + 41984);
			v219 = ld_u64(((cx.fp as u64 + 29208)) as *const u8, iota(0), 168);
			v220 = (((cx.fp as u64 + 29208).wrapping_add(first(&v15) as u64 * 168)) as *const u64).read_unaligned();
			v221 = v213.wrapping_sub(1u32);
			v222 = (cx.fp as u64 + 42752);
			i1d2663e648eaa1c0(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v15, v220, v221);
			v224 = (cx.fp as u64 + 56832);
			{ let f = [(v224 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v222 as u64) as *mut u8, 24); }
			{ let f = [(v222 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v218 as u64) as *mut u8, 24); }
			v227 = i0f43869b8a0800c4(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v15, v218);
			v228 = i65df8b304bc17801(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v15, v187, v218, v227);
			v230 = ceq_r(v228, splat(4294967295u32 as u32));
			v231 = bic_r(v15, v230);
			v232 = bsl_r(v231, splat(0u32 as u32), splat(v213 as u32));
			v233 = add_r(v232, splat(2u32 as u32));
			v235 = add_r(v233, splat(2u32.wrapping_mul(v217) as u32));
			v236 = fla(cx.fp as u64 + 54272, 16);
			cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v187 as u64); 16], &v15, 16);
			v238 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
			v239 = (((cx.fp as u64 + 54272).wrapping_add(first(&v15) as u64 * 16)) as *const u64).read_unaligned();
			v240 = fla(cx.fp as u64 + 54280, 16);
			v241 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
			v242 = (((cx.fp as u64 + 54280).wrapping_add(first(&v15) as u64 * 16)) as *const u32).read_unaligned();
			v246 = (((v239.wrapping_add(((v242.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v187 as u64); 16], &v15, 16);
			v248 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
			v249 = (((cx.fp as u64 + 54272).wrapping_add(first(&v15) as u64 * 16)) as *const u64).read_unaligned();
			v250 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
			v251 = (((cx.fp as u64 + 54280).wrapping_add(first(&v15) as u64 * 16)) as *const u32).read_unaligned();
			v255 = (((v249.wrapping_add(((v251.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
			cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v187 as u64); 16], &v15, 16);
			v257 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
			v258 = (((cx.fp as u64 + 54272).wrapping_add(first(&v15) as u64 * 16)) as *const u64).read_unaligned();
			v259 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
			v260 = (((cx.fp as u64 + 54280).wrapping_add(first(&v15) as u64 * 16)) as *const u32).read_unaligned();
			v264 = (((v258.wrapping_add(((v260.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v187 as u64); 16], &v15, 16);
			v266 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
			v267 = (((cx.fp as u64 + 54272).wrapping_add(first(&v15) as u64 * 16)) as *const u64).read_unaligned();
			v268 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
			v269 = (((cx.fp as u64 + 54280).wrapping_add(first(&v15) as u64 * 16)) as *const u32).read_unaligned();
			v273 = (((v267.wrapping_add(((v269.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
			v276 = v273.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
			v280 = v50.wrapping_add((((2u32.wrapping_mul(v108) as u64)).wrapping_mul(4u64)));
			v284 = v50.wrapping_add((((3u32.wrapping_mul(v108) as u64)).wrapping_mul(4u64)));
			(v286, v287, v288) = (v15, splat(0u32 as u32), splat(v59 as u32));
			'l25: loop {
				'b31: {
					v289 = any(&v286);
					if v289 {
						v293 = clt_r(v287, v235);
						v294 = and_r(v286, v293);
						v295 = any(&v294);
						if v295 {
							'b36: {
								v298 = (words1(v287)[first(&v294)] as u32);
								v299 = and_r(v294, v137);
								v300 = any(&v299);
								if v300 {
									(((v150 as u64)) as *mut u32).write_unaligned(v298);
									break 'b36;
								} else {
									break 'b36;
								}
							}
							'b39: {
								v307 = (((v150 as u64)) as *const u32).read_unaligned();
								if v300 {
									(((v150 as u64)) as *mut u32).write_unaligned((words1(v235)[last(&v299)] as u32));
									break 'b39;
								} else {
									break 'b39;
								}
							}
							'b44: {
								v314 = (((v150 as u64)) as *const u32).read_unaligned();
								if v295 {
									'b45: {
										v356 = (0u32 < v108);
										if v356 {
											v360 = bsl_r(v294, splat(if ((v307 < v314)) { u32::MAX } else { 0 }), splat(if v356 { u32::MAX } else { 0 }));
											v363 = v360;
											break 'b45;
										} else {
											v363 = splat(if v356 { u32::MAX } else { 0 });
											break 'b45;
										}
									}
									v365 = (words1(and_r(v363, splat(1)))[first(&v294)] as i32);
									if ((v365 != 0)) {
										(v317, v318) = (v307, 0u32);
										'l53: loop {
											'b60: {
												v319 = add_r(splat(v317 as u32), v107);
												v320 = clt_r(v319, v235);
												v321 = v320;
												v322 = and_r(v294, v321);
												v323 = any(&v322);
												if v323 {
													v370 = i9f58cef3fa178238(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v322, v181, v205, v232, v319);
													v371 = bsl_r(v322, v370, v320);
													v374 = v371;
													break 'b60;
												} else {
													v374 = v320;
													break 'b60;
												}
											}
											'b75: {
												v375 = fla(cx.fp as u64 + 57856, 8);
												v376 = v374;
												v377 = bic_r(v294, v376);
												v378 = bsl_r(v377, splat(0u32 as u32), splat(1u32 as u32));
												v379 = and_r(v107, splat(15));
												v380 = R(core::array::from_fn(|r| vshlq_u32(v107.0[r], vdupq_n_s32(-4))));
												v381 = v108.checked_div(16u32).unwrap_or(0);
												v382 = (v381 <= 1u32);
												if v382 {
													'b72: {
														v384 = fla(cx.fp as u64 + 61440, 4);
														{ let i = words1(iota(0)); stj_u32(v294, splat(0u32 as u32), |j| (((cx.fp as u64 + 61440)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														if v295 {
															(v388, v389) = (v378, 1u32);
															'l71: loop {
																v390 = { let v = words1(v388); let l = words1(splat(v389 as u32)); let b = bits(&v294); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v391 = iota(cx.lid0 % 32);
																v393 = cge_r(v391, splat(v389 as u32));
																v394 = bic_r(v294, v393);
																v395 = bsl_r(v394, v388, v390);
																v397 = cge_r(v379, splat(v389 as u32));
																v398 = and_r(v294, v397);
																v400 = bsl_r(v398, add_r(v388, v395), v388);
																if v295 {
																	v417 = v389.wrapping_shl(1u32 as u32);
																	if v295 {
																		if ((v417 < 16u32)) {
																			(v388, v389) = (v400, v417);
																			continue 'l71;
																		} else {
																			v402 = v400;
																			break 'b72;
																		}
																	} else {
																		v402 = v400;
																		break 'b72;
																	}
																} else {
																	v402 = v400;
																	break 'b72;
																}
															}
														} else {
															v402 = v378;
															break 'b72;
														}
													}
													v403 = { let v = words1(v402); let l = words1(splat(15u32 as u32)); let b = bits(&v294); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													{ let i = words1(iota(0)); stj_u32(v294, v403, |j| (((cx.fp as u64 + 61440)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v405 = fla(cx.fp as u64 + 61184, 8);
													{ let i = words1(iota(0)); stj_u32(v294, sub_r(v402, v378), |j| (((cx.fp as u64 + 61184)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v408 = fla(cx.fp as u64 + 61188, 8);
													v409 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61440)) as *const u32).add(16 * r))));
													v410 = (((cx.fp as u64 + 61440).wrapping_add(first(&v294) as u64 * 4)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stj_u32(v294, splat(v410 as u32), |j| (((cx.fp as u64 + 61188)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v412 = fla(cx.fp as u64 + 62464, 8);
													cpy(at((cx.fp as u64 + 62464), iota(0), 8), at((cx.fp as u64 + 61184), iota(0), 8), &v294, 8);
													break 'b75;
												} else {
													if v295 {
														'b81: {
															v438 = fla(cx.fp as u64 + 61440, 4);
															if v295 {
																(v441, v442) = (v378, 1u32);
																'l80: loop {
																	v443 = { let v = words1(v441); let l = words1(splat(v442 as u32)); let b = bits(&v294); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v444 = iota(cx.lid0 % 32);
																	v446 = cge_r(v444, splat(v442 as u32));
																	v447 = bic_r(v294, v446);
																	v448 = bsl_r(v447, v441, v443);
																	v450 = cge_r(v379, splat(v442 as u32));
																	v451 = and_r(v294, v450);
																	v453 = bsl_r(v451, add_r(v441, v448), v441);
																	if v295 {
																		v464 = v442.wrapping_shl(1u32 as u32);
																		if v295 {
																			if ((v464 < 16u32)) {
																				(v441, v442) = (v453, v464);
																				continue 'l80;
																			} else {
																				v455 = v453;
																				break 'b81;
																			}
																		} else {
																			v455 = v453;
																			break 'b81;
																		}
																	} else {
																		v455 = v453;
																		break 'b81;
																	}
																}
															} else {
																v455 = v378;
																break 'b81;
															}
														}
														'b102: {
															{ let i = words1(iota(0)); stj_u32(v294, v455, |j| (((cx.fp as u64 + 61440)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v458 = ceq_r(v379, splat(15u32 as u32));
															v459 = and_r(v294, v458);
															v460 = any(&v459);
															if v460 {
																v474 = add64(splat64(v49 as u64), mul64(cat_w(v380, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v475 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61440)) as *const u32).add(16 * r))));
																{ let i = words1(v380); stj_u32(v459, v475, |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																break 'b102;
															} else {
																break 'b102;
															}
														}
														'b152: {
															if ((v381 <= 16u32)) {
																'b134: {
																	v483 = clt_r(v379, splat(v381 as u32));
																	v484 = and_r(v294, v483);
																	v485 = bic_r(v294, v483);
																	v489 = ld_u32(base_on(&v484, 0u64.wrapping_add((v49 as u64))), ix_on(v484, v379), 4);
																	v490 = bsl_r(v485, splat(0u32 as u32), v489);
																	if v295 {
																		(v498, v499) = (v490, 1u32);
																		'l133: loop {
																			v500 = { let v = words1(v498); let l = words1(splat(v499 as u32)); let b = bits(&v294); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																			v501 = iota(cx.lid0 % 32);
																			v503 = cge_r(v501, splat(v499 as u32));
																			v504 = bic_r(v294, v503);
																			v505 = bsl_r(v504, v498, v500);
																			v507 = cge_r(v379, splat(v499 as u32));
																			v508 = and_r(v294, v507);
																			v510 = bsl_r(v508, add_r(v498, v505), v498);
																			if v295 {
																				v527 = v499.wrapping_shl(1u32 as u32);
																				if v295 {
																					if ((v527 < 16u32)) {
																						(v498, v499) = (v510, v527);
																						continue 'l133;
																					} else {
																						v512 = v510;
																						break 'b134;
																					}
																				} else {
																					v512 = v510;
																					break 'b134;
																				}
																			} else {
																				v512 = v510;
																				break 'b134;
																			}
																		}
																	} else {
																		v512 = v490;
																		break 'b134;
																	}
																}
																v513 = fla(cx.fp as u64 + 61184, 8);
																v514 = sub_r(v512, v490);
																v516 = { let v = words1(v514); let l = words1(and_r(v380, splat(15u32 as u32))); let b = bits(&v294); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v517 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61440)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stj_u32(v294, sub_r(add_r(v516, v517), v378), |j| (((cx.fp as u64 + 61184)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v521 = fla(cx.fp as u64 + 61188, 8);
																v522 = { let v = words1(v512); let l = words1(splat(15u32 as u32)); let b = bits(&v294); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stj_u32(v294, v522, |j| (((cx.fp as u64 + 61188)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																break 'b152;
															} else {
																'b137: {
																	if v300 {
																		'b155: {
																			if v300 {
																				if ((0u32 < v381)) {
																					(v554, v555) = (0u32, 0u32);
																					'l167: loop {
																						v558 = v49.wrapping_add((((v554 as u64)).wrapping_mul(4u64)));
																						v559 = (((v558 as u64)) as *const u32).read_unaligned();
																						(((v558 as u64)) as *mut u32).write_unaligned(v555);
																						v561 = v555.wrapping_add(v559);
																						if v300 {
																							v574 = v554.wrapping_add(1u32);
																							if v300 {
																								if ((v574 < v381)) {
																									(v554, v555) = (v574, v561);
																									continue 'l167;
																								} else {
																									v563 = v561;
																									break 'b155;
																								}
																							} else {
																								v563 = v561;
																								break 'b155;
																							}
																						} else {
																							v563 = v561;
																							break 'b155;
																						}
																					}
																				} else {
																					v563 = 0u32;
																					break 'b155;
																				}
																			} else {
																				v563 = 0u32;
																				break 'b155;
																			}
																		}
																		(((v49.wrapping_add((((v381 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v563);
																		break 'b137;
																	} else {
																		break 'b137;
																	}
																}
																v538 = fla(cx.fp as u64 + 61184, 8);
																v542 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v294, v380), 4);
																v543 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61440)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stj_u32(v294, sub_r(add_r(v542, v543), v378), |j| (((cx.fp as u64 + 61184)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v547 = fla(cx.fp as u64 + 61188, 8);
																v551 = (((v49.wrapping_add((((v381 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																{ let i = words1(iota(0)); stj_u32(v294, splat(v551 as u32), |j| (((cx.fp as u64 + 61188)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																break 'b152;
															}
														}
														v494 = fla(cx.fp as u64 + 61184, 8);
														v495 = fla(cx.fp as u64 + 62464, 8);
														cpy(at((cx.fp as u64 + 62464), iota(0), 8), at((cx.fp as u64 + 61184), iota(0), 8), &v294, 8);
														break 'b75;
													} else {
														break 'b75;
													}
												}
											}
											'b93: {
												v425 = fla(cx.fp as u64 + 62464, 8);
												v426 = fla(cx.fp as u64 + 58112, 8);
												cpy(at((cx.fp as u64 + 58112), iota(0), 8), at((cx.fp as u64 + 62464), iota(0), 8), &v294, 8);
												cpy(at((cx.fp as u64 + 57856), iota(0), 8), at((cx.fp as u64 + 58112), iota(0), 8), &v294, 8);
												v429 = and_r(v294, v376);
												v430 = ld_u32(((cx.fp as u64 + 57856)) as *const u8, iota(0), 8);
												v434 = and_r(v374, clt_r(add_r(splat(v318 as u32), v430), splat(v108 as u32)));
												v435 = and_r(v294, v434);
												v436 = any(&v435);
												if v436 {
													v582 = ld_u32(((cx.fp as u64 + 57856)) as *const u8, iota(0), 8);
													v583 = add_r(splat(v318 as u32), v582);
													{ let i = words1(v583); stj_u32(v435, v319, |j| ((0u64.wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b93;
												} else {
													break 'b93;
												}
											}
											'b111: {
												v590 = ld_u32(((cx.fp as u64 + 57856)) as *const u8, iota(0), 8);
												v594 = and_r(v374, cge_r(add_r(splat(v318 as u32), v590), splat(v108 as u32)));
												v595 = bic_r(v294, v594);
												v596 = bsl_r(v595, splat(4294967295u32 as u32), v319);
												if v382 {
													v598 = { let v = words1(v596); let b = bits(&v294); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
													v601 = v598;
													break 'b111;
												} else {
													if v295 {
														'b141: {
															v604 = { let v = words1(v596); let b = bits(&v294); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
															v606 = ceq_r(v379, splat(0u32 as u32));
															v607 = and_r(v294, v606);
															v608 = any(&v607);
															if v608 {
																{ let i = words1(v380); stj_u32(v607, splat(v604 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																break 'b141;
															} else {
																break 'b141;
															}
														}
														v618 = fla(cx.fp as u64 + 61440, 4);
														{ let i = words1(iota(0)); stj_u32(v294, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 61440)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														(v621, v622) = (v294, v379);
														'l158: loop {
															'b189: {
																v623 = any(&v621);
																if v623 {
																	v630 = clt_r(v622, splat(v381 as u32));
																	v631 = and_r(v621, v630);
																	v632 = any(&v631);
																	if v632 {
																		v637 = add64(splat64(v49 as u64), mul64(cat_w(v622, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v638 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v631, v622), 4);
																		v639 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61440)) as *const u32).add(16 * r))));
																		v641 = clt_r(v638, v639);
																		v642 = and_r(v631, v641);
																		v643 = bic_r(v631, v641);
																		v644 = ld_u32(base_on(&v642, 0u64.wrapping_add((v49 as u64))), ix_on(v642, v622), 4);
																		v645 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61440)) as *const u32).add(16 * r))));
																		{ let i = words1(iota(0)); stj_u32(v631, bsl_r(v643, v645, v644), |j| (((cx.fp as u64 + 61440)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		if v632 {
																			v651 = bsl_r(v631, add_r(v622, splat(16u32 as u32)), v622);
																			(v621, v622) = (v631, v651);
																			continue 'l158;
																		} else {
																			break 'b189;
																		}
																	} else {
																		break 'b189;
																	}
																} else {
																	break 'b189;
																}
															}
															v625 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61440)) as *const u32).add(16 * r))));
															v626 = { let v = words1(v625); let b = bits(&v294); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
															v601 = v626;
															break 'b111;
														}
													} else {
														v601 = v59;
														break 'b111;
													}
												}
											}
											'b138: {
												if ((v601 != 4294967295u32)) {
													v658 = v601;
													break 'b138;
												} else {
													v655 = v317.wrapping_add(v108);
													if ((v655 < v314)) {
														v658 = v655;
														break 'b138;
													} else {
														v658 = v314;
														break 'b138;
													}
												}
											}
											'b168: {
												if v300 {
													(((v150 as u64)) as *mut u32).write_unaligned(v658);
													break 'b168;
												} else {
													break 'b168;
												}
											}
											'b202: {
												v666 = (((v150 as u64)) as *const u32).read_unaligned();
												v668 = fla(cx.fp as u64 + 57860, 8);
												v669 = ld_u32(((cx.fp as u64 + 57860)) as *const u8, iota(0), 8);
												v670 = (((cx.fp as u64 + 57860).wrapping_add(first(&v294) as u64 * 8)) as *const u32).read_unaligned();
												if ((v318.wrapping_add(v670) < v108)) {
													v674 = ld_u32(((cx.fp as u64 + 57860)) as *const u8, iota(0), 8);
													v675 = (((cx.fp as u64 + 57860).wrapping_add(first(&v294) as u64 * 8)) as *const u32).read_unaligned();
													v676 = v318.wrapping_add(v675);
													v679 = v676;
													break 'b202;
												} else {
													v679 = v108;
													break 'b202;
												}
											}
											'b231: {
												if v300 {
													(((v150 as u64)) as *mut u32).write_unaligned(v679);
													break 'b231;
												} else {
													break 'b231;
												}
											}
											v685 = (((v150 as u64)) as *const u32).read_unaligned();
											if v295 {
												'b278: {
													v688 = (v685 < v108);
													if v688 {
														v692 = bsl_r(v294, splat(if ((v666 < v314)) { u32::MAX } else { 0 }), splat(if v688 { u32::MAX } else { 0 }));
														v695 = v692;
														break 'b278;
													} else {
														v695 = splat(if v688 { u32::MAX } else { 0 });
														break 'b278;
													}
												}
												v697 = (words1(and_r(v695, splat(1)))[first(&v294)] as i32);
												if ((v697 != 0)) {
													(v317, v318) = (v666, v685);
													continue 'l53;
												} else {
													(v325, v326) = (v666, v685);
													break 'b44;
												}
											} else {
												(v325, v326) = (v666, v685);
												break 'b44;
											}
										}
									} else {
										(v325, v326) = (v307, 0u32);
										break 'b44;
									}
								} else {
									(v325, v326) = (v307, 0u32);
									break 'b44;
								}
							}
							'b52: {
								v329 = ((v325 as u64)).wrapping_shl(32u64 as u32);
								v331 = (v329 | ((v326 as u64)));
								v334 = bsl_r(v294, splat(((v331.wrapping_shr(32u64 as u32) as u32)) as u32), v287);
								v337 = clt_r(v107, splat(((v331 as u32)) as u32));
								v338 = and_r(v294, v337);
								v339 = bic_r(v294, v337);
								v341 = mul64(cat_w(v107, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v343 = ld_u32(base_on(&v338, 0u64.wrapping_add((v284 as u64))), ix_on(v338, v107), 4);
								v344 = bsl_r(v339, splat(4294967295u32 as u32), v343);
								v345 = fla(cx.fp as u64 + 46360, 32);
								{ let i = words1(iota(0)); stj_u8(v294, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 46360)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v347 = fla(cx.fp as u64 + 46361, 32);
								{ let i = words1(iota(0)); stj_u8(v294, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 46361)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v349 = fla(cx.fp as u64 + 46364, 32);
								{ let i = words1(iota(0)); stj_u32(v294, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 46364)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v352 = cne_r(v344, splat(4294967295u32 as u32));
								v353 = and_r(v294, v352);
								v354 = any(&v353);
								if v354 {
									'b54: {
										v702 = fla(cx.fp as u64 + 46336, 32);
										v703 = fla(cx.fp as u64 + 47360, 32);
										v704 = (l64(v181)[first(&v353)] as u64);
										v706 = eq64(v181, splat64(v704 as u64));
										v707 = bic_r(v353, v706);
										v708 = any(&v707);
										if v708 {
											ic9ffadb37d4df564(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v353, v181, v205, v208, v232, v344);
											v718 = fla(cx.fp as u64 + 61952, 32);
											cpy(at((cx.fp as u64 + 47360), iota(0), 32), at((cx.fp as u64 + 61952), iota(0), 32), &v353, 32);
											break 'b54;
										} else {
											ic5667f6410cb018e(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v353, v704, v205, v208, v232, v344);
											v722 = fla(cx.fp as u64 + 61952, 32);
											cpy(at((cx.fp as u64 + 47360), iota(0), 32), at((cx.fp as u64 + 61952), iota(0), 32), &v353, 32);
											break 'b54;
										}
									}
									cpy(at((cx.fp as u64 + 46336), iota(0), 32), at((cx.fp as u64 + 47360), iota(0), 32), &v353, 32);
									break 'b52;
								} else {
									break 'b52;
								}
							}
							'b59: {
								v711 = cne_r(ld_u8(((cx.fp as u64 + 46360)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
								v712 = v711;
								v713 = and_r(v294, v712);
								v714 = bic_r(v294, v712);
								v715 = any(&v713);
								if v715 {
									v727 = fla(cx.fp as u64 + 46336, 32);
									v728 = i14f4ed4cb11a3809(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v713, v727);
									v731 = v728;
									break 'b59;
								} else {
									v731 = splat64(v65 as u64);
									break 'b59;
								}
							}
							'b65: {
								v732 = bsl_w(v714, splat64(0u64 as u64), v731);
								v733 = cne_r(ld_u8(((cx.fp as u64 + 46360)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
								v734 = v733;
								v735 = and_r(v294, v734);
								v736 = bic_r(v294, v734);
								v737 = any(&v735);
								if v737 {
									v739 = fla(cx.fp as u64 + 46336, 32);
									v740 = i9936b924d78bad13(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v735, splat64(v187 as u64), v739, v732);
									v743 = v740;
									break 'b65;
								} else {
									v743 = splat(v59 as u32);
									break 'b65;
								}
							}
							v744 = bsl_r(v736, splat(4294967295u32 as u32), v743);
							v745 = cne_r(ld_u8(((cx.fp as u64 + 46360)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
							v746 = v745;
							v747 = and_r(v294, v746);
							v748 = cne_r(ld_u8(((cx.fp as u64 + 46361)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
							v749 = and_r(v745, v748);
							v750 = ceq_r(v744, splat(4294967295u32 as u32));
							v751 = and_r(v749, v750);
							v752 = mul_r(splat(2u32 as u32), v107);
							v755 = add64(splat64(v50 as u64), mul64(cat_w(v752, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v756 = v751;
							v757 = bic_r(v294, v756);
							{ let i = words1(v752); stj_u32(v294, bsl_r(v757, splat(4294967295u32 as u32), v344), |j| ((0u64.wrapping_add((v50 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v760 = add_r(v752, splat(1u32 as u32));
							v763 = add64(splat64(v50 as u64), mul64(cat_w(v760, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v764 = lo::<1, 2>(v732);
							{ let i = words1(v760); stj_u32(v294, v764, |j| ((0u64.wrapping_add((v50 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v768, v769, v770) = (v294, splat(0u32 as u32), splat(4294967295u32 as u32));
							'l70: loop {
								'b86: {
									v771 = any(&v768);
									if v771 {
										v782 = and_r(v751, clt_r(v769, v107));
										v785 = and_r(v782, ceq_r(v770, splat(4294967295u32 as u32)));
										v786 = and_r(v768, v785);
										v787 = any(&v786);
										if v787 {
											'b105: {
												v790 = (words1(v769)[first(&v786)] as u32);
												v791 = 2u32.wrapping_mul(v790);
												v795 = (((v50.wrapping_add((((v791 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v796 = (v795 != 4294967295u32);
												if v796 {
													v803 = (((v50.wrapping_add((((v791.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v805 = bsl_r(v786, ceq_r(splat(v803 as u32), v764), splat(if v796 { u32::MAX } else { 0 }));
													v808 = v805;
													break 'b105;
												} else {
													v808 = splat(if v796 { u32::MAX } else { 0 });
													break 'b105;
												}
											}
											'b128: {
												v809 = v808;
												v810 = and_r(v786, v809);
												v811 = any(&v810);
												if v811 {
													'b142: {
														v813 = (words1(v769)[first(&v810)] as u32);
														v818 = (((v50.wrapping_add((((2u32.wrapping_mul(v813) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v819 = fla(cx.fp as u64 + 49664, 32);
														v820 = (l64(v181)[first(&v810)] as u64);
														v822 = eq64(v181, splat64(v820 as u64));
														v823 = bic_r(v810, v822);
														v824 = any(&v823);
														if v824 {
															ic9ffadb37d4df564(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v810, v181, v205, v208, v232, splat(v818 as u32));
															v834 = fla(cx.fp as u64 + 61952, 32);
															cpy(at((cx.fp as u64 + 49664), iota(0), 32), at((cx.fp as u64 + 61952), iota(0), 32), &v810, 32);
															break 'b142;
														} else {
															iaa1e8a3d9a925ed4(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v810, v820, v205, v208, v232, v818);
															v838 = fla(cx.fp as u64 + 61952, 32);
															cpy(at((cx.fp as u64 + 49664), iota(0), 32), at((cx.fp as u64 + 61952), iota(0), 32), &v810, 32);
															break 'b142;
														}
													}
													v841 = fla(cx.fp as u64 + 46336, 32);
													v842 = i0e8c735320e43d28(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v810, v819, v841);
													v843 = bsl_r(v810, v842, v808);
													v827 = v843;
													break 'b128;
												} else {
													v827 = v808;
													break 'b128;
												}
											}
											v828 = v827;
											v829 = and_r(v786, v828);
											v830 = (words1(v769)[first(&v829)] as u32);
											v831 = bsl_r(v829, splat(v830 as u32), v770);
											if v787 {
												v846 = bsl_r(v786, add_r(v769, splat(1u32 as u32)), v769);
												(v768, v769, v770) = (v786, v846, v831);
												continue 'l70;
											} else {
												v773 = v831;
												break 'b86;
											}
										} else {
											v773 = v770;
											break 'b86;
										}
									} else {
										v773 = v770;
										break 'b86;
									}
								}
								'b106: {
									v775 = and_r(v751, ceq_r(v773, splat(4294967295u32 as u32)));
									v776 = v775;
									v777 = and_r(v294, v776);
									v778 = bic_r(v294, v776);
									v779 = any(&v777);
									if v779 {
										v849 = fla(cx.fp as u64 + 46336, 32);
										v850 = i69190d45ee3b2c49(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v777, v849);
										v853 = v850;
										break 'b106;
									} else {
										v853 = splat(v59 as u32);
										break 'b106;
									}
								}
								'b149: {
									v854 = bsl_r(v778, splat(0u32 as u32), v853);
									v855 = fla(cx.fp as u64 + 49920, 8);
									v856 = bsl_r(v778, splat(0u32 as u32), splat(1u32 as u32));
									v857 = and_r(v107, splat(15));
									v858 = R(core::array::from_fn(|r| vshlq_u32(v107.0[r], vdupq_n_s32(-4))));
									v859 = v108.checked_div(16u32).unwrap_or(0);
									v860 = (v859 <= 1u32);
									if v860 {
										'b146: {
											v862 = fla(cx.fp as u64 + 56320, 4);
											{ let i = words1(iota(0)); stj_u32(v294, splat(0u32 as u32), |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v295 {
												(v866, v867) = (v856, 1u32);
												'l145: loop {
													v868 = { let v = words1(v866); let l = words1(splat(v867 as u32)); let b = bits(&v294); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v869 = iota(cx.lid0 % 32);
													v871 = cge_r(v869, splat(v867 as u32));
													v872 = bic_r(v294, v871);
													v873 = bsl_r(v872, v866, v868);
													v875 = cge_r(v857, splat(v867 as u32));
													v876 = and_r(v294, v875);
													v878 = bsl_r(v876, add_r(v866, v873), v866);
													if v295 {
														v895 = v867.wrapping_shl(1u32 as u32);
														if v295 {
															if ((v895 < 16u32)) {
																(v866, v867) = (v878, v895);
																continue 'l145;
															} else {
																v880 = v878;
																break 'b146;
															}
														} else {
															v880 = v878;
															break 'b146;
														}
													} else {
														v880 = v878;
														break 'b146;
													}
												}
											} else {
												v880 = v856;
												break 'b146;
											}
										}
										v881 = { let v = words1(v880); let l = words1(splat(15u32 as u32)); let b = bits(&v294); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let i = words1(iota(0)); stj_u32(v294, v881, |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v883 = fla(cx.fp as u64 + 56064, 8);
										{ let i = words1(iota(0)); stj_u32(v294, sub_r(v880, v856), |j| (((cx.fp as u64 + 56064)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v886 = fla(cx.fp as u64 + 56068, 8);
										v887 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
										v888 = (((cx.fp as u64 + 56320).wrapping_add(first(&v294) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stj_u32(v294, splat(v888 as u32), |j| (((cx.fp as u64 + 56068)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v890 = fla(cx.fp as u64 + 57344, 8);
										cpy(at((cx.fp as u64 + 57344), iota(0), 8), at((cx.fp as u64 + 56064), iota(0), 8), &v294, 8);
										break 'b149;
									} else {
										if v295 {
											'b162: {
												v909 = fla(cx.fp as u64 + 56320, 4);
												if v295 {
													(v912, v913) = (v856, 1u32);
													'l161: loop {
														v914 = { let v = words1(v912); let l = words1(splat(v913 as u32)); let b = bits(&v294); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v915 = iota(cx.lid0 % 32);
														v917 = cge_r(v915, splat(v913 as u32));
														v918 = bic_r(v294, v917);
														v919 = bsl_r(v918, v912, v914);
														v921 = cge_r(v857, splat(v913 as u32));
														v922 = and_r(v294, v921);
														v924 = bsl_r(v922, add_r(v912, v919), v912);
														if v295 {
															v935 = v913.wrapping_shl(1u32 as u32);
															if v295 {
																if ((v935 < 16u32)) {
																	(v912, v913) = (v924, v935);
																	continue 'l161;
																} else {
																	v926 = v924;
																	break 'b162;
																}
															} else {
																v926 = v924;
																break 'b162;
															}
														} else {
															v926 = v924;
															break 'b162;
														}
													}
												} else {
													v926 = v856;
													break 'b162;
												}
											}
											'b194: {
												{ let i = words1(iota(0)); stj_u32(v294, v926, |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v929 = ceq_r(v857, splat(15u32 as u32));
												v930 = and_r(v294, v929);
												v931 = any(&v930);
												if v931 {
													v945 = add64(splat64(v49 as u64), mul64(cat_w(v858, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v946 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
													{ let i = words1(v858); stj_u32(v930, v946, |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b194;
												} else {
													break 'b194;
												}
											}
											'b250: {
												if ((v859 <= 16u32)) {
													'b233: {
														v954 = clt_r(v857, splat(v859 as u32));
														v955 = and_r(v294, v954);
														v956 = bic_r(v294, v954);
														v960 = ld_u32(base_on(&v955, 0u64.wrapping_add((v49 as u64))), ix_on(v955, v857), 4);
														v961 = bsl_r(v956, splat(0u32 as u32), v960);
														if v295 {
															(v969, v970) = (v961, 1u32);
															'l232: loop {
																v971 = { let v = words1(v969); let l = words1(splat(v970 as u32)); let b = bits(&v294); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v972 = iota(cx.lid0 % 32);
																v974 = cge_r(v972, splat(v970 as u32));
																v975 = bic_r(v294, v974);
																v976 = bsl_r(v975, v969, v971);
																v978 = cge_r(v857, splat(v970 as u32));
																v979 = and_r(v294, v978);
																v981 = bsl_r(v979, add_r(v969, v976), v969);
																if v295 {
																	v998 = v970.wrapping_shl(1u32 as u32);
																	if v295 {
																		if ((v998 < 16u32)) {
																			(v969, v970) = (v981, v998);
																			continue 'l232;
																		} else {
																			v983 = v981;
																			break 'b233;
																		}
																	} else {
																		v983 = v981;
																		break 'b233;
																	}
																} else {
																	v983 = v981;
																	break 'b233;
																}
															}
														} else {
															v983 = v961;
															break 'b233;
														}
													}
													v984 = fla(cx.fp as u64 + 56064, 8);
													v985 = sub_r(v983, v961);
													v987 = { let v = words1(v985); let l = words1(and_r(v858, splat(15u32 as u32))); let b = bits(&v294); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v988 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stj_u32(v294, sub_r(add_r(v987, v988), v856), |j| (((cx.fp as u64 + 56064)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v992 = fla(cx.fp as u64 + 56068, 8);
													v993 = { let v = words1(v983); let l = words1(splat(15u32 as u32)); let b = bits(&v294); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													{ let i = words1(iota(0)); stj_u32(v294, v993, |j| (((cx.fp as u64 + 56068)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													break 'b250;
												} else {
													'b236: {
														if v300 {
															'b253: {
																if v300 {
																	if ((0u32 < v859)) {
																		(v1025, v1026) = (0u32, 0u32);
																		'l268: loop {
																			v1029 = v49.wrapping_add((((v1025 as u64)).wrapping_mul(4u64)));
																			v1030 = (((v1029 as u64)) as *const u32).read_unaligned();
																			(((v1029 as u64)) as *mut u32).write_unaligned(v1026);
																			v1032 = v1026.wrapping_add(v1030);
																			if v300 {
																				v1045 = v1025.wrapping_add(1u32);
																				if v300 {
																					if ((v1045 < v859)) {
																						(v1025, v1026) = (v1045, v1032);
																						continue 'l268;
																					} else {
																						v1034 = v1032;
																						break 'b253;
																					}
																				} else {
																					v1034 = v1032;
																					break 'b253;
																				}
																			} else {
																				v1034 = v1032;
																				break 'b253;
																			}
																		}
																	} else {
																		v1034 = 0u32;
																		break 'b253;
																	}
																} else {
																	v1034 = 0u32;
																	break 'b253;
																}
															}
															(((v49.wrapping_add((((v859 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1034);
															break 'b236;
														} else {
															break 'b236;
														}
													}
													v1009 = fla(cx.fp as u64 + 56064, 8);
													v1013 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v294, v858), 4);
													v1014 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stj_u32(v294, sub_r(add_r(v1013, v1014), v856), |j| (((cx.fp as u64 + 56064)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1018 = fla(cx.fp as u64 + 56068, 8);
													v1022 = (((v49.wrapping_add((((v859 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stj_u32(v294, splat(v1022 as u32), |j| (((cx.fp as u64 + 56068)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													break 'b250;
												}
											}
											v965 = fla(cx.fp as u64 + 56064, 8);
											v966 = fla(cx.fp as u64 + 57344, 8);
											cpy(at((cx.fp as u64 + 57344), iota(0), 8), at((cx.fp as u64 + 56064), iota(0), 8), &v294, 8);
											break 'b149;
										} else {
											break 'b149;
										}
									}
								}
								'b199: {
									v903 = fla(cx.fp as u64 + 57344, 8);
									v904 = fla(cx.fp as u64 + 50176, 8);
									cpy(at((cx.fp as u64 + 50176), iota(0), 8), at((cx.fp as u64 + 57344), iota(0), 8), &v294, 8);
									cpy(at((cx.fp as u64 + 49920), iota(0), 8), at((cx.fp as u64 + 50176), iota(0), 8), &v294, 8);
									v907 = fla(cx.fp as u64 + 50432, 8);
									if v860 {
										'b196: {
											v1053 = fla(cx.fp as u64 + 56320, 4);
											{ let i = words1(iota(0)); stj_u32(v294, splat(0u32 as u32), |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v295 {
												(v1057, v1058) = (v854, 1u32);
												'l195: loop {
													v1059 = { let v = words1(v1057); let l = words1(splat(v1058 as u32)); let b = bits(&v294); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1060 = iota(cx.lid0 % 32);
													v1062 = cge_r(v1060, splat(v1058 as u32));
													v1063 = bic_r(v294, v1062);
													v1064 = bsl_r(v1063, v1057, v1059);
													v1066 = cge_r(v857, splat(v1058 as u32));
													v1067 = and_r(v294, v1066);
													v1069 = bsl_r(v1067, add_r(v1057, v1064), v1057);
													if v295 {
														v1085 = v1058.wrapping_shl(1u32 as u32);
														if v295 {
															if ((v1085 < 16u32)) {
																(v1057, v1058) = (v1069, v1085);
																continue 'l195;
															} else {
																v1071 = v1069;
																break 'b196;
															}
														} else {
															v1071 = v1069;
															break 'b196;
														}
													} else {
														v1071 = v1069;
														break 'b196;
													}
												}
											} else {
												v1071 = v854;
												break 'b196;
											}
										}
										v1072 = { let v = words1(v1071); let l = words1(splat(15u32 as u32)); let b = bits(&v294); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let i = words1(iota(0)); stj_u32(v294, v1072, |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v1074 = fla(cx.fp as u64 + 56064, 8);
										{ let i = words1(iota(0)); stj_u32(v294, sub_r(v1071, v854), |j| (((cx.fp as u64 + 56064)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1077 = fla(cx.fp as u64 + 56068, 8);
										v1078 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
										v1079 = (((cx.fp as u64 + 56320).wrapping_add(first(&v294) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stj_u32(v294, splat(v1079 as u32), |j| (((cx.fp as u64 + 56068)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 57344), iota(0), 8), at((cx.fp as u64 + 56064), iota(0), 8), &v294, 8);
										break 'b199;
									} else {
										if v295 {
											'b212: {
												v1144 = fla(cx.fp as u64 + 56320, 4);
												if v295 {
													(v1147, v1148) = (v854, 1u32);
													'l211: loop {
														v1149 = { let v = words1(v1147); let l = words1(splat(v1148 as u32)); let b = bits(&v294); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1150 = iota(cx.lid0 % 32);
														v1152 = cge_r(v1150, splat(v1148 as u32));
														v1153 = bic_r(v294, v1152);
														v1154 = bsl_r(v1153, v1147, v1149);
														v1156 = cge_r(v857, splat(v1148 as u32));
														v1157 = and_r(v294, v1156);
														v1159 = bsl_r(v1157, add_r(v1147, v1154), v1147);
														if v295 {
															v1170 = v1148.wrapping_shl(1u32 as u32);
															if v295 {
																if ((v1170 < 16u32)) {
																	(v1147, v1148) = (v1159, v1170);
																	continue 'l211;
																} else {
																	v1161 = v1159;
																	break 'b212;
																}
															} else {
																v1161 = v1159;
																break 'b212;
															}
														} else {
															v1161 = v1159;
															break 'b212;
														}
													}
												} else {
													v1161 = v854;
													break 'b212;
												}
											}
											'b241: {
												{ let i = words1(iota(0)); stj_u32(v294, v1161, |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v1164 = ceq_r(v857, splat(15u32 as u32));
												v1165 = and_r(v294, v1164);
												v1166 = any(&v1165);
												if v1166 {
													v1180 = add64(splat64(v49 as u64), mul64(cat_w(v858, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v1181 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
													{ let i = words1(v858); stj_u32(v1165, v1181, |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b241;
												} else {
													break 'b241;
												}
											}
											'b300: {
												if ((v859 <= 16u32)) {
													'b284: {
														v1189 = clt_r(v857, splat(v859 as u32));
														v1190 = and_r(v294, v1189);
														v1191 = bic_r(v294, v1189);
														v1195 = ld_u32(base_on(&v1190, 0u64.wrapping_add((v49 as u64))), ix_on(v1190, v857), 4);
														v1196 = bsl_r(v1191, splat(0u32 as u32), v1195);
														if v295 {
															(v1203, v1204) = (v1196, 1u32);
															'l283: loop {
																v1205 = { let v = words1(v1203); let l = words1(splat(v1204 as u32)); let b = bits(&v294); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v1206 = iota(cx.lid0 % 32);
																v1208 = cge_r(v1206, splat(v1204 as u32));
																v1209 = bic_r(v294, v1208);
																v1210 = bsl_r(v1209, v1203, v1205);
																v1212 = cge_r(v857, splat(v1204 as u32));
																v1213 = and_r(v294, v1212);
																v1215 = bsl_r(v1213, add_r(v1203, v1210), v1203);
																if v295 {
																	v1232 = v1204.wrapping_shl(1u32 as u32);
																	if v295 {
																		if ((v1232 < 16u32)) {
																			(v1203, v1204) = (v1215, v1232);
																			continue 'l283;
																		} else {
																			v1217 = v1215;
																			break 'b284;
																		}
																	} else {
																		v1217 = v1215;
																		break 'b284;
																	}
																} else {
																	v1217 = v1215;
																	break 'b284;
																}
															}
														} else {
															v1217 = v1196;
															break 'b284;
														}
													}
													v1218 = fla(cx.fp as u64 + 56064, 8);
													v1219 = sub_r(v1217, v1196);
													v1221 = { let v = words1(v1219); let l = words1(and_r(v858, splat(15u32 as u32))); let b = bits(&v294); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v1222 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stj_u32(v294, sub_r(add_r(v1221, v1222), v854), |j| (((cx.fp as u64 + 56064)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1226 = fla(cx.fp as u64 + 56068, 8);
													v1227 = { let v = words1(v1217); let l = words1(splat(15u32 as u32)); let b = bits(&v294); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													{ let i = words1(iota(0)); stj_u32(v294, v1227, |j| (((cx.fp as u64 + 56068)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													break 'b300;
												} else {
													'b287: {
														if v300 {
															'b303: {
																if v300 {
																	if ((0u32 < v859)) {
																		(v1259, v1260) = (0u32, 0u32);
																		'l315: loop {
																			v1263 = v49.wrapping_add((((v1259 as u64)).wrapping_mul(4u64)));
																			v1264 = (((v1263 as u64)) as *const u32).read_unaligned();
																			(((v1263 as u64)) as *mut u32).write_unaligned(v1260);
																			v1266 = v1260.wrapping_add(v1264);
																			if v300 {
																				v1279 = v1259.wrapping_add(1u32);
																				if v300 {
																					if ((v1279 < v859)) {
																						(v1259, v1260) = (v1279, v1266);
																						continue 'l315;
																					} else {
																						v1268 = v1266;
																						break 'b303;
																					}
																				} else {
																					v1268 = v1266;
																					break 'b303;
																				}
																			} else {
																				v1268 = v1266;
																				break 'b303;
																			}
																		}
																	} else {
																		v1268 = 0u32;
																		break 'b303;
																	}
																} else {
																	v1268 = 0u32;
																	break 'b303;
																}
															}
															(((v49.wrapping_add((((v859 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1268);
															break 'b287;
														} else {
															break 'b287;
														}
													}
													v1243 = fla(cx.fp as u64 + 56064, 8);
													v1247 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v294, v858), 4);
													v1248 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stj_u32(v294, sub_r(add_r(v1247, v1248), v854), |j| (((cx.fp as u64 + 56064)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1252 = fla(cx.fp as u64 + 56068, 8);
													v1256 = (((v49.wrapping_add((((v859 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stj_u32(v294, splat(v1256 as u32), |j| (((cx.fp as u64 + 56068)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													break 'b300;
												}
											}
											v1200 = fla(cx.fp as u64 + 56064, 8);
											cpy(at((cx.fp as u64 + 57344), iota(0), 8), at((cx.fp as u64 + 56064), iota(0), 8), &v294, 8);
											break 'b199;
										} else {
											break 'b199;
										}
									}
								}
								'b230: {
									v1093 = fla(cx.fp as u64 + 50688, 8);
									cpy(at((cx.fp as u64 + 50688), iota(0), 8), at((cx.fp as u64 + 57344), iota(0), 8), &v294, 8);
									cpy(at((cx.fp as u64 + 50432), iota(0), 8), at((cx.fp as u64 + 50688), iota(0), 8), &v294, 8);
									cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v187 as u64); 16], &v294, 16);
									v1097 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
									v1098 = (((cx.fp as u64 + 54272).wrapping_add(first(&v294) as u64 * 16)) as *const u64).read_unaligned();
									v1099 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
									v1100 = (((cx.fp as u64 + 54280).wrapping_add(first(&v294) as u64 * 16)) as *const u32).read_unaligned();
									v1104 = (((v1098.wrapping_add(((v1100.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
									cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v187 as u64); 16], &v294, 16);
									v1106 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
									v1107 = (((cx.fp as u64 + 54272).wrapping_add(first(&v294) as u64 * 16)) as *const u64).read_unaligned();
									v1108 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
									v1109 = (((cx.fp as u64 + 54280).wrapping_add(first(&v294) as u64 * 16)) as *const u32).read_unaligned();
									v1113 = (((v1107.wrapping_add(((v1109.wrapping_add(40u32) as u64))) as u64)) as *const u32).read_unaligned();
									cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v187 as u64); 16], &v294, 16);
									v1115 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
									v1116 = (((cx.fp as u64 + 54272).wrapping_add(first(&v294) as u64 * 16)) as *const u64).read_unaligned();
									v1117 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
									v1118 = (((cx.fp as u64 + 54280).wrapping_add(first(&v294) as u64 * 16)) as *const u32).read_unaligned();
									v1122 = (((v1116.wrapping_add(((v1118.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
									v1123 = ld_u32(((cx.fp as u64 + 49920)) as *const u8, iota(0), 8);
									v1126 = and_r(v775, clt_r(add_r(splat(v1104 as u32), v1123), splat(v255 as u32)));
									v1127 = v1126;
									v1128 = and_r(v294, v1127);
									v1129 = ld_u32(((cx.fp as u64 + 50432)) as *const u8, iota(0), 8);
									v1133 = and_r(v1126, cle_r(add_r(add_r(splat(v1113 as u32), v1129), v854), splat(v264 as u32)));
									v1134 = v1133;
									v1135 = and_r(v294, v1134);
									v1136 = ld_u32(((cx.fp as u64 + 49920)) as *const u8, iota(0), 8);
									v1140 = and_r(v1133, clt_r(add_r(splat(v1122 as u32), v1136), splat(v276 as u32)));
									v1141 = and_r(v294, v1140);
									v1142 = any(&v1141);
									if v1142 {
										cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v187 as u64); 16], &v1141, 16);
										v1288 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
										v1289 = (((cx.fp as u64 + 54280).wrapping_add(first(&v1141) as u64 * 16)) as *const u32).read_unaligned();
										v1290 = v1289.wrapping_add(88u32);
										v1293 = (((v1290 & ((!0u32)))) as i32);
										v1294 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
										v1295 = (((cx.fp as u64 + 54272).wrapping_add(first(&v1141) as u64 * 16)) as *const u64).read_unaligned();
										v1298 = (((v1295.wrapping_add(((v1290 as u64))) as u64)) as *const i32).read_unaligned();
										v1302 = ((v1293.wrapping_add(v1298.wrapping_mul((1i64 as i32))) as u32)).wrapping_add(v1113);
										v1303 = ld_u32(((cx.fp as u64 + 50432)) as *const u8, iota(0), 8);
										v1304 = add_r(splat(v1302 as u32), v1303);
										v1305 = fla(cx.fp as u64 + 52480, 4);
										v1306 = fla(cx.fp as u64 + 46344, 32);
										v1307 = ld_u32(((cx.fp as u64 + 46344)) as *const u8, iota(0), 32);
										{ let i = words1(iota(0)); stj_u32(v1141, v1307, |j| (((cx.fp as u64 + 52480)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										(v1318, v1319, v1320) = (v1141, v288, v1304);
										'l229: loop {
											'b260: {
												v1321 = any(&v1318);
												if v1321 {
													v1378 = fla(cx.fp as u64 + 46336, 32);
													v1379 = fla(cx.fp as u64 + 52736, 4);
													v1380 = ia9381834a034c3d2(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v1318, v1378, v1305, v1379);
													v1381 = bsl_r(v1318, v1380, v1319);
													v1382 = cne_r(v1380, splat(0u32 as u32));
													v1385 = and_r(v1382, cne_r(v1381, splat(4294967295u32 as u32)));
													v1386 = and_r(v1318, v1385);
													v1387 = any(&v1386);
													if v1387 {
														(v1392, v1393, v1394) = (v1386, splat(0u32 as u32), v1320);
														'l273: loop {
															v1395 = any(&v1392);
															if v1395 {
																v1398 = clt_r(v1393, v1381);
																v1399 = and_r(v1392, v1398);
																v1400 = any(&v1399);
																if v1400 {
																	v1403 = (((v187 as u64)) as *const u64).read_unaligned();
																	v1405 = bsl_r(v1399, add_r(v1394, splat(1u32 as u32)), v1394);
																	v1407 = add64(splat64(v1403 as u64), cat_w(v1394, R([vdupq_n_u32(0); 1])));
																	v1408 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 52736)) as *const u32).add(16 * r))));
																	{ let i = words1(v1394); stj_u8(v1399, and_r(R(core::array::from_fn(|r| vshlq_u32(v1408.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v1393).0[r], vdupq_n_u32(31))))))), splat(0xff)), |j| ((0u64.wrapping_add((v1403 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v1400 {
																		v1416 = bsl_r(v1399, add_r(v1393, splat(1u32 as u32)), v1393);
																		(v1392, v1393, v1394) = (v1399, v1416, v1405);
																		continue 'l273;
																	} else {
																		(v1318, v1319, v1320) = (v1386, v1381, v1405);
																		continue 'l229;
																	}
																} else {
																	(v1318, v1319, v1320) = (v1386, v1381, v1394);
																	continue 'l229;
																}
															} else {
																(v1318, v1319, v1320) = (v1386, v1381, v1394);
																continue 'l229;
															}
														}
													} else {
														v1323 = v1381;
														break 'b260;
													}
												} else {
													v1323 = v1319;
													break 'b260;
												}
											}
											v1324 = (((v187 as u64)) as *const u64).read_unaligned();
											cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v187 as u64); 16], &v1141, 16);
											v1326 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
											v1327 = (((cx.fp as u64 + 54280).wrapping_add(first(&v1141) as u64 * 16)) as *const u32).read_unaligned();
											v1328 = v1327.wrapping_add(64u32);
											v1329 = (!7u32);
											v1331 = (((v1328 & v1329)) as i32);
											v1332 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
											v1333 = (((cx.fp as u64 + 54272).wrapping_add(first(&v1141) as u64 * 16)) as *const u64).read_unaligned();
											v1336 = (((v1333.wrapping_add(((v1328 as u64))) as u64)) as *const i32).read_unaligned();
											v1338 = v1331.wrapping_add(v1336.wrapping_mul((8i64 as i32)));
											v1339 = (v1338 as u32);
											v1340 = ld_u32(((cx.fp as u64 + 49920)) as *const u8, iota(0), 8);
											v1343 = add_r(splat(v1339 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1104 as u32), v1340)));
											v1345 = add64(splat64(v1324 as u64), cat_w(v1343, R([vdupq_n_u32(0); 1])));
											v1346 = ld_u32(((cx.fp as u64 + 50432)) as *const u8, iota(0), 8);
											{ let i = words1(v1343); stj_u64(v1141, cat_w(add_r(add_r(splat(v1113 as u32), v1346), v854), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v1324 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v1351 = (((v187 as u64)) as *const u64).read_unaligned();
											cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v187 as u64); 16], &v1141, 16);
											v1353 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
											v1354 = (((cx.fp as u64 + 54280).wrapping_add(first(&v1141) as u64 * 16)) as *const u32).read_unaligned();
											v1355 = v1354.wrapping_add(72u32);
											v1357 = (((v1355 & v1329)) as i32);
											v1358 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
											v1359 = (((cx.fp as u64 + 54272).wrapping_add(first(&v1141) as u64 * 16)) as *const u64).read_unaligned();
											v1362 = (((v1359.wrapping_add(((v1355 as u64))) as u64)) as *const i32).read_unaligned();
											v1364 = v1357.wrapping_add(v1362.wrapping_mul((8i64 as i32)));
											v1365 = (v1364 as u32);
											v1366 = ld_u32(((cx.fp as u64 + 49920)) as *const u8, iota(0), 8);
											v1369 = add_r(splat(v1365 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1104 as u32), v1366)));
											{ let i = words1(v1369); stj_u64(v1141, v732, |j| ((0u64.wrapping_add((v1351 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v1373 = v246.wrapping_add(v1104);
											v1374 = ld_u32(((cx.fp as u64 + 49920)) as *const u8, iota(0), 8);
											v1376 = bsl_r(v1141, add_r(splat(v1373 as u32), v1374), splat(4294967295u32 as u32));
											(v1311, v1312) = (v1376, v1323);
											break 'b230;
										}
									} else {
										(v1311, v1312) = (splat(4294967295u32 as u32), v288);
										break 'b230;
									}
								}
								'b261: {
									stj_u32(v294, v1311, |j| ((0u64.wrapping_add((v280 as u64))).wrapping_add(((((cx.lid0 as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
									v1315 = bic_r(v294, v1140);
									v1316 = bsl_r(v1315, splat(0u32 as u32), splat(1u32 as u32));
									if v860 {
										v1419 = { let v = words1(v1316); let b = bits(&v294); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
										v1422 = v1419;
										break 'b261;
									} else {
										if v295 {
											'b293: {
												v1426 = { let v = words1(v1316); let b = bits(&v294); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v1428 = ceq_r(v857, splat(0u32 as u32));
												v1429 = and_r(v294, v1428);
												v1430 = any(&v1429);
												if v1430 {
													{ let i = words1(v858); stj_u32(v1429, splat(v1426 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b293;
												} else {
													break 'b293;
												}
											}
											v1440 = fla(cx.fp as u64 + 56320, 4);
											{ let i = words1(iota(0)); stj_u32(v294, splat(0u32 as u32), |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											(v1443, v1444) = (v294, v857);
											'l310: loop {
												'b331: {
													v1445 = any(&v1443);
													if v1445 {
														v1452 = clt_r(v1444, splat(v859 as u32));
														v1453 = and_r(v1443, v1452);
														v1454 = any(&v1453);
														if v1454 {
															v1460 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v1453, v1444), 4);
															v1461 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stj_u32(v1453, add_r(v1461, v1460), |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v1454 {
																v1467 = bsl_r(v1453, add_r(v1444, splat(16u32 as u32)), v1444);
																(v1443, v1444) = (v1453, v1467);
																continue 'l310;
															} else {
																break 'b331;
															}
														} else {
															break 'b331;
														}
													} else {
														break 'b331;
													}
												}
												v1447 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
												v1448 = { let v = words1(v1447); let b = bits(&v294); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v1422 = v1448;
												break 'b261;
											}
										} else {
											v1422 = v59;
											break 'b261;
										}
									}
								}
								'b290: {
									v1423 = fla(cx.fp as u64 + 52480, 4);
									v1424 = bsl_r(v1315, splat(0u32 as u32), v854);
									if v860 {
										v1470 = { let v = words1(v1424); let b = bits(&v294); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
										v1473 = v1470;
										break 'b290;
									} else {
										if v295 {
											'b319: {
												v1477 = { let v = words1(v1424); let b = bits(&v294); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v1479 = ceq_r(v857, splat(0u32 as u32));
												v1480 = and_r(v294, v1479);
												v1481 = any(&v1480);
												if v1481 {
													{ let i = words1(v858); stj_u32(v1480, splat(v1477 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b319;
												} else {
													break 'b319;
												}
											}
											v1491 = fla(cx.fp as u64 + 56320, 4);
											{ let i = words1(iota(0)); stj_u32(v294, splat(0u32 as u32), |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											(v1494, v1495) = (v294, v857);
											'l328: loop {
												'b346: {
													v1496 = any(&v1494);
													if v1496 {
														v1503 = clt_r(v1495, splat(v859 as u32));
														v1504 = and_r(v1494, v1503);
														v1505 = any(&v1504);
														if v1505 {
															v1511 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v1504, v1495), 4);
															v1512 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stj_u32(v1504, add_r(v1512, v1511), |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v1505 {
																v1518 = bsl_r(v1504, add_r(v1495, splat(16u32 as u32)), v1495);
																(v1494, v1495) = (v1504, v1518);
																continue 'l328;
															} else {
																break 'b346;
															}
														} else {
															break 'b346;
														}
													} else {
														break 'b346;
													}
												}
												v1498 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
												v1499 = { let v = words1(v1498); let b = bits(&v294); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v1473 = v1499;
												break 'b290;
											}
										} else {
											v1473 = v59;
											break 'b290;
										}
									}
								}
								'b318: {
									{ let i = words1(iota(0)); stj_u32(v294, splat(v1473 as u32), |j| (((cx.fp as u64 + 52480)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									if v300 {
										v1521 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 52480)) as *const u32).add(16 * r))));
										v1522 = (((cx.fp as u64 + 52480).wrapping_add(first(&v299) as u64 * 4)) as *const u32).read_unaligned();
										i9db8667517b8b784(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v299, v187, v246, v1104, v1422, v1122, v1113, v1522);
										break 'b318;
									} else {
										break 'b318;
									}
								}
								'b336: {
									v1527 = cne_r(ld_u8(((cx.fp as u64 + 46360)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
									v1528 = v1527;
									v1529 = and_r(v294, v1528);
									v1530 = ld_u32(((cx.fp as u64 + 46364)) as *const u8, iota(0), 32);
									v1533 = and_r(v1527, cne_r(v1530, splat(4294967295u32 as u32)));
									v1534 = and_r(v294, v1533);
									v1535 = any(&v1534);
									if v1535 {
										'b343: {
											v1537 = fla(cx.fp as u64 + 52736, 4);
											{ let i = words1(iota(0)); stj_u32(v1534, v744, |j| (((cx.fp as u64 + 52736)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v1539 = cne_r(ld_u8(((cx.fp as u64 + 46361)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
											v1542 = and_r(ceq_r(v1539, R([vdupq_n_u32(0); 1])), v750);
											v1543 = and_r(v1534, v1542);
											v1544 = bic_r(v1534, v1542);
											v1545 = any(&v1543);
											if v1545 {
												v1551 = fla(cx.fp as u64 + 46336, 32);
												v1552 = i9936b924d78bad13(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v1543, splat64(v187 as u64), v1551, v732);
												v1553 = cne_r(v1552, splat(4294967295u32 as u32));
												v1554 = v1553;
												v1555 = and_r(v1543, v1554);
												v1556 = v246.wrapping_add(v1104);
												v1557 = ld_u32(((cx.fp as u64 + 49920)) as *const u8, iota(0), 8);
												v1561 = and_r(v1553, clt_r(v1552, add_r(splat(v1556 as u32), v1557)));
												v1562 = bic_r(v1543, v1561);
												{ let i = words1(iota(0)); stj_u32(v1543, bsl_r(v1562, splat(0u32 as u32), v1552), |j| (((cx.fp as u64 + 52736)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v1567 = v1552;
												break 'b343;
											} else {
												v1567 = v1312;
												break 'b343;
											}
										}
										v1568 = and_r(v1544, v776);
										v1569 = bic_r(v1544, v776);
										{ let i = words1(iota(0)); stj_u32(v1568, v1311, |j| (((cx.fp as u64 + 52736)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v1571 = and_r(v1569, v756);
										v1575 = ld_u32(base_on(&v1571, 0u64.wrapping_add((v280 as u64))), ix_on(v1571, v773), 4);
										{ let i = words1(iota(0)); stj_u32(v1571, v1575, |j| (((cx.fp as u64 + 52736)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v1577 = ld_u32(((cx.fp as u64 + 46364)) as *const u8, iota(0), 32);
										v1579 = add64(splat64(v205 as u64), cat_w(v1577, R([vdupq_n_u32(0); 1])));
										v1580 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 52736)) as *const u32).add(16 * r))));
										{ let i = words1(v1577); stj_u32(v1534, v1580, |j| ((0u64.wrapping_add((v205 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1548 = v1567;
										break 'b336;
									} else {
										v1548 = v1312;
										break 'b336;
									}
								}
								(v286, v287, v288) = (v294, v334, v1548);
								continue 'l25;
							}
						} else {
							break 'b31;
						}
					} else {
						break 'b31;
					}
				}
				if v138 {
					v1583 = v134.wrapping_add(380u64);
					(((v1583 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v217)));
					return;
				} else {
					return;
				}
			}
		}
	}
}

